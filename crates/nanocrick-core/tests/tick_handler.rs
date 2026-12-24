//! A tick handler registered on the pipeline (runtime-design §4 TICK): the TICK drains every
//! stage, the handler runs once on the terminal stage over the whole table, and its writes
//! reach the next savepoint.
mod common;
use common::*;
use nc_core::nc_abi::{layout, profile, status, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::*;
use nc_core::state::StateTable;
use nc_core::NcError;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;

/// Operator `k` (0..3) adds 1 to its own `u64` at slot bytes `8k..8k+7`; the last one emits.
struct Count {
    k: u32,
    thread: Arc<Mutex<Option<ThreadId>>>,
}

impl Operator for Count {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "tick.count",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: 0xFFu64 << (8 * self.k),
            owned_scratch_bytes: 1 << self.k,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let a = slot.account();
        match self.k {
            0 => a.set_total_spend_cents(a.total_spend_cents() + 1),
            1 => a.set_tx_count(a.tx_count() + 1),
            _ => {
                a.set_last_timestamp_ns(a.last_timestamp_ns() + 1);
                *self.thread.lock().unwrap() = Some(std::thread::current().id());
                return EMIT;
            }
        }
        PASS
    }
}

/// One `on_tick` call: tick id, timestamp, the sum of the three counters over every slot, thread.
type Call = (u64, u64, u64, ThreadId);

/// The slot a handler call for tick `t` writes: on the last page, which no data record touches.
fn tick_slot(t: u64) -> u32 {
    (SLOTS - 1 - t) as u32
}

/// Sums every counter, logs the call, and writes the sum into bytes 40..47 of `tick_slot(t)`.
fn handler(log: &Arc<Mutex<Vec<Call>>>) -> impl TickHandler {
    let log = log.clone();
    move |t: u64, ts: u64, state: &StateTable| {
        let mut sum = 0u64;
        for d in 0..SLOTS as u32 {
            let s = state.read_slot(d);
            for k in 0..3 {
                sum += u64::from_le_bytes(s[8 * k..8 * k + 8].try_into().unwrap());
            }
        }
        let mut s = state.read_slot(tick_slot(t));
        s[40..48].copy_from_slice(&sum.to_le_bytes());
        state.write_slot(tick_slot(t), &s);
        log.lock().unwrap().push((t, ts, sum, std::thread::current().id()));
    }
}

fn tick(t: u64) -> WireRecord {
    let mut r = control(status::TICK, t);
    r.timestamp_ns = 1_000 * t;
    r
}

/// Three epochs of 12 data records (domains spread below 1000), a TICK after every 4th data
/// record, a CHECKPOINT closing each epoch, then END_OF_STREAM.
fn ingress() -> Vec<WireRecord> {
    let mut v = Vec::new();
    let mut seq = 0;
    let mut t = 0;
    for epoch in 1..=3 {
        for _ in 0..12 {
            seq += 1;
            v.push(data(seq, ((seq * 37) % 1000) as u32));
            if seq % 4 == 0 {
                t += 1;
                v.push(tick(t));
            }
        }
        v.push(checkpoint(epoch));
    }
    v.push(eos());
    v
}

struct Run {
    rep: RunReport,
    calls: Vec<Call>,
    terminal: ThreadId,
}

fn run(dir: &Path, partition: &[usize], batch: usize, ring: usize, stop_at: Option<u64>) -> Result<Run, NcError> {
    let log = Arc::new(Mutex::new(Vec::new()));
    let thread = Arc::new(Mutex::new(None));
    let ops: Vec<Box<dyn Operator>> = (0..3).map(|k| Box::new(Count { k, thread: thread.clone() }) as Box<dyn Operator>).collect();
    let mut b = Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(ops)
        .partition(partition)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .batch_size(batch)
        .ring_capacity(ring)
        .tick_handler(handler(&log));
    if let Some(e) = stop_at {
        b = b.stop_at_epoch(e);
    }
    let rep = b.build()?.run()?;
    let calls = log.lock().unwrap().clone();
    let terminal = thread.lock().unwrap().expect("the last operator ran");
    Ok(Run { rep, calls, terminal })
}

fn fresh(name: &str, recs: &[WireRecord]) -> PathBuf {
    let d = tmpdir(name);
    write_records(&d.join("in.bin"), recs);
    d
}

/// (egress, DLQ, savepoint export) bytes of a finished run in `dir`.
fn outputs(dir: &Path) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let export = dir.join("export.bin");
    nc_core::savepoint::export(&dir.join("sp"), &export).unwrap();
    (std::fs::read(dir.join("out.bin")).unwrap(), std::fs::read(dir.join("dlq.bin")).unwrap(), std::fs::read(export).unwrap())
}

/// Bytes 40..47 of slot `d` in the slot region of a savepoint file image.
fn tick_word(file: &[u8], d: u32) -> u64 {
    let off = 4096 + d as usize * 64 + 40;
    u64::from_le_bytes(file[off..off + 8].try_into().unwrap())
}

// @spec NC-CORE-RT-027
#[test]
fn a_tick_drains_every_stage_then_runs_the_handler_once_on_the_terminal_stage() {
    let recs = ingress();
    // Tick t follows data record 4t; each data record adds 1 to each of three counters.
    let want: Vec<(u64, u64, u64)> = (1..=9).map(|t| (t, 1_000 * t, 3 * 4 * t)).collect();
    let mut first: Option<(Vec<u8>, Vec<u8>, Vec<u8>)> = None;
    for part in [&[3usize][..], &[2, 1][..], &[1, 1, 1][..]] {
        for batch in [1, 7, 4096] {
            for ring in [2, 1024] {
                let label = format!("{part:?}/batch {batch}/ring {ring}");
                let d = fresh("drain", &recs);
                let r = run(&d, part, batch, ring, None).unwrap();
                let got: Vec<(u64, u64, u64)> = r.calls.iter().map(|c| (c.0, c.1, c.2)).collect();
                assert_eq!(got, want, "{label}: one call per TICK, seeing exactly the records before it");
                assert!(r.calls.iter().all(|c| c.3 == r.terminal), "{label}: the handler runs on the terminal stage");
                // 36 data + 9 TICK + 3 CHECKPOINT + END_OF_STREAM.
                assert_eq!((r.rep.records_in, r.rep.records_control, r.rep.records_out), (49, 13, 36), "{label}");
                // B.a holds epoch 3, whose barrier is the next-to-last record: its cursor counts the TICKs.
                let a = read_header(&file_a(&d.join("sp")));
                assert_eq!((a.epoch_id, a.ingress_record_offset), (3, recs.len() as u64 - 1), "{label}");
                let out = outputs(&d);
                match &first {
                    None => first = Some(out),
                    Some(f) => assert!(*f == out, "{label}: egress, DLQ and export equal the first configuration's"),
                }
            }
        }
    }
}

// @spec NC-CORE-RT-027, NC-CORE-RT-085, NC-CORE-STATE-006
#[test]
fn handler_writes_reach_in_place_commits_and_survive_a_restore() {
    let recs = ingress();
    let whole = fresh("whole", &recs);
    run(&whole, &[2, 1], 7, 2, None).unwrap();
    let export = outputs(&whole).2;
    nc_core::savepoint::validate_bytes(&export).unwrap();
    // Epoch 3 is an in-place commit to B.a; ticks 7..=9 wrote the last page, which no data
    // record dirties, so only the whole-table dirty request puts their words in the file.
    for t in 1..=9 {
        assert_eq!(tick_word(&export, tick_slot(t)), 12 * t, "tick {t}");
    }

    let split = fresh("split", &recs);
    let first = run(&split, &[2, 1], 7, 2, Some(1)).unwrap();
    assert_eq!(first.calls.iter().map(|c| c.0).collect::<Vec<_>>(), vec![1, 2, 3]);
    let second = run(&split, &[1, 1, 1], 4096, 1024, None).unwrap();
    assert_eq!(second.calls.iter().map(|c| (c.0, c.2)).collect::<Vec<_>>(), (4..=9).map(|t| (t, 12 * t)).collect::<Vec<_>>(), "restored ticks see the restored state");
    assert!(outputs(&whole) == outputs(&split), "a restored run repeats the uninterrupted one");
}

// @spec NC-CORE-RT-027
#[test]
fn an_invalid_tick_is_dead_lettered_and_never_reaches_the_handler() {
    let mut bad = tick(2);
    bad.domain_id = 1;
    let d = fresh("bad-tick", &[data(1, 1), tick(1), data(2, 2), bad, eos()]);
    let r = run(&d, &[1, 1, 1], 4096, 1024, None).unwrap();
    assert_eq!(r.calls.iter().map(|c| c.0).collect::<Vec<_>>(), vec![1]);
    assert_eq!((r.rep.records_dlq, r.rep.records_control), (1, 2));
    assert_eq!(read_records(&d.join("dlq.bin"))[0].sequence_id, 2);
}

// @spec NC-CORE-RT-028
#[test]
fn a_panicking_tick_handler_halts_with_invariant_and_no_commit() {
    for part in [&[3usize][..], &[1, 1, 1][..]] {
        let d = fresh("tick-panic", &[data(1, 1), checkpoint(1), data(2, 2), tick(1), data(3, 3), checkpoint(2), eos()]);
        let thread = Arc::new(Mutex::new(None));
        let ops: Vec<Box<dyn Operator>> = (0..3).map(|k| Box::new(Count { k, thread: thread.clone() }) as Box<dyn Operator>).collect();
        let err = Pipeline::builder()
            .source(FileSource::open(&d.join("in.bin")).unwrap())
            .sink(FileSink::open(&d.join("out.bin")).unwrap())
            .dlq(FileSink::open(&d.join("dlq.bin")).unwrap())
            .savepoint(d.join("sp"))
            .operators(ops)
            .partition(part)
            .profile(profile::ACCOUNT)
            .layout(layout::FRAUD_AUTH)
            .slot_count(SLOTS)
            .tick_handler(|_t: u64, _ts: u64, _s: &StateTable| panic!("tick handler test panic"))
            .build()
            .unwrap()
            .run()
            .expect_err("a handler panic halts the run");
        assert_eq!((err.code, err.exit_code), ("NC-E-INVARIANT", 70), "{part:?}");
        let rep = err.report.expect("counters up to the halt");
        assert_eq!((rep.records_in, rep.epochs_committed, rep.records_dlq), (4, 1, 0), "{part:?}: counted through the TICK");
        assert_eq!(read_header(&file_a(&d.join("sp"))).epoch_id, 1);
        assert!(!file_b(&d.join("sp")).exists(), "{part:?}: no commit after the halt");
    }
}

fn run_with(dir: &Path, partition: &[usize], batch: usize, ring: usize, stop_at: Option<u64>, h: impl TickHandler) -> Result<RunReport, NcError> {
    let thread = Arc::new(Mutex::new(None));
    let ops: Vec<Box<dyn Operator>> = (0..3).map(|k| Box::new(Count { k, thread: thread.clone() }) as Box<dyn Operator>).collect();
    let mut b = Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(ops)
        .partition(partition)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .batch_size(batch)
        .ring_capacity(ring)
        .tick_handler(h);
    if let Some(e) = stop_at {
        b = b.stop_at_epoch(e);
    }
    b.build()?.run()
}

// @spec NC-CORE-RT-078
#[test]
fn a_tick_handler_dividing_by_zero_halts_as_a_handler_panic() {
    for part in [&[3usize][..], &[1, 1, 1][..]] {
        let d = fresh("tick-div0", &[data(1, 1), checkpoint(1), data(2, 2), tick(1), data(3, 3), checkpoint(2), eos()]);
        let h = |t: u64, ts: u64, s: &StateTable| {
            let q = std::hint::black_box(ts as i64 - 1_000 * t as i64);
            let mut slot = s.read_slot(1);
            slot[40..48].copy_from_slice(&((t as i64) / q).to_le_bytes());
            s.write_slot(1, &slot);
        };
        let e = run_with(&d, part, 4096, 1024, None, h).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("NC-E-INVARIANT", 70), "{part:?}");
        assert_eq!(e.report.map(|r| (r.records_in, r.epochs_committed)), Some((4, 1)), "{part:?}");
        assert!(!file_b(&d.join("sp")).exists(), "{part:?}: no commit after the halt");
    }
}

/// A handler that keeps scratch memory it rebuilds from the table on every call, takes a snapshot
/// of the table at ticks 1, 4, 7 and loads it back at ticks 3, 6, 9 (a rewind). Its writes depend
/// only on the TICK, the table and its own snapshots.
struct Rewind {
    grid: Vec<u64>,
    snap: Option<Vec<u8>>,
}

impl Rewind {
    fn new() -> Rewind {
        Rewind { grid: Vec::with_capacity(SLOTS as usize), snap: None }
    }
}

impl TickHandler for Rewind {
    fn on_tick(&mut self, t: u64, ts: u64, state: &StateTable) {
        self.grid.clear();
        for d in 0..SLOTS as u32 {
            let s = state.read_slot(d);
            self.grid.push((0..3).map(|k| u64::from_le_bytes(s[8 * k..8 * k + 8].try_into().unwrap())).sum());
        }
        match t % 3 {
            1 => self.snap = Some(state.as_bytes()[..SLOTS as usize * 64].to_vec()),
            0 => state.load(self.snap.as_ref().expect("a snapshot from an earlier call")),
            _ => {}
        }
        let total: u64 = self.grid.iter().sum();
        let mut s = state.read_slot(tick_slot(t));
        s[40..48].copy_from_slice(&(total.wrapping_mul(31) ^ ts).to_le_bytes());
        state.write_slot(tick_slot(t), &s);
    }
}

/// The handler's inputs, and so its writes, are the same in every partition, batch size and ring
/// capacity and after a restore: the outputs of every run are byte-identical.
// @spec NC-CORE-RT-083
#[test]
fn tick_handler_writes_depend_only_on_the_tick_the_table_and_its_own_snapshots() {
    let recs = ingress();
    let base = fresh("rewind-base", &recs);
    run_with(&base, &[3], 4096, 1024, None, Rewind::new()).unwrap();
    let want = outputs(&base);
    // The rewinds took effect: ticks 3, 6, 9 restored the counters of ticks 1, 4, 7.
    let ex = &want.2;
    let counter = |d: u32| u64::from_le_bytes(ex[4096 + d as usize * 64..4096 + d as usize * 64 + 8].try_into().unwrap());
    let total: u64 = (0..SLOTS as u32).map(counter).sum();
    assert!(total < 36, "the rewinds removed records from the counters: {total}");
    assert_ne!(tick_word(ex, tick_slot(9)), 0);
    for part in [&[3usize][..], &[2, 1][..], &[1, 1, 1][..]] {
        for batch in [1, 7, 4096] {
            for ring in [2, 1024] {
                let d = fresh("rewind", &recs);
                run_with(&d, part, batch, ring, None, Rewind::new()).unwrap();
                assert!(outputs(&d) == want, "{part:?} batch {batch} ring {ring}");
            }
        }
    }
    for e in [1, 2] {
        let d = fresh("rewind-restore", &recs);
        run_with(&d, &[2, 1], 7, 2, Some(e), Rewind::new()).unwrap();
        run_with(&d, &[1, 1, 1], 1, 1024, None, Rewind::new()).unwrap();
        assert!(outputs(&d) == want, "restored after epoch {e}");
    }
}
