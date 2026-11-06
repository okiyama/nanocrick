mod common;
use common::*;
use nc_core::nc_abi::{dlq, layout, profile, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::*;
use nc_core::state::StateTable;
use nc_core::NcError;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;

/// One `apply` call as seen by a test operator.
#[derive(Clone, Debug)]
struct Seen {
    k: u32,
    seq: u64,
    thread: ThreadId,
    epoch: u64,
}

type Log = Arc<Mutex<Vec<Seen>>>;

#[derive(Clone, Copy)]
enum Act {
    Pass,
    Emit,
    /// Returns `v` for sequence_id `seq`, `default` otherwise.
    On { seq: u64, v: Verdict, default: Verdict },
    /// Writes `total_spend_cents` (bytes 0..7, not owned by this operator) on `seq`.
    WriteForeign { seq: u64, default: Verdict },
    /// Writes its own `tx_count`, then returns REJECT, on `seq`.
    WriteThenReject { seq: u64 },
    Panic { seq: u64, default: Verdict },
    /// Increments its own `tx_count` (operator 0 only) and returns `v`.
    Tally(Verdict),
}

/// Operator `k` owns slot bytes `8 + 8k .. 16 + 8k` (so operator 0 owns `tx_count`) and scratch byte `k`.
struct Op {
    k: u32,
    act: Act,
    log: Log,
    slot_mask: Option<u64>,
    scratch_mask: Option<u32>,
}

fn op(k: u32, act: Act, log: &Log) -> Box<dyn Operator> {
    Box::new(Op { k, act, log: log.clone(), slot_mask: None, scratch_mask: None })
}

impl Operator for Op {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "rt.op",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: self.slot_mask.unwrap_or_else(|| 0xFFu64 << (8 + 8 * self.k)),
            owned_scratch_bytes: self.scratch_mask.unwrap_or_else(|| 1 << self.k),
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        self.log.lock().unwrap().push(Seen { k: self.k, seq: rec.sequence_id, thread: std::thread::current().id(), epoch: ctx.epoch_id });
        match self.act {
            Act::Pass => PASS,
            Act::Emit => EMIT,
            Act::On { seq, v, default } => if rec.sequence_id == seq { v } else { default },
            Act::WriteForeign { seq, default } => {
                if rec.sequence_id == seq {
                    // Deliberately outside the owned mask: `--verify-ownership` must catch it, so
                    // lift the debug-build setter assertion (NC-CORE-RT-032) for this write only.
                    slot.with_owned(u64::MAX).account().set_total_spend_cents(42);
                }
                default
            }
            Act::WriteThenReject { seq } => {
                if rec.sequence_id == seq {
                    let a = slot.account();
                    a.set_tx_count(a.tx_count() + 1);
                    return REJECT;
                }
                PASS
            }
            Act::Panic { seq, default } => {
                if rec.sequence_id == seq {
                    panic!("rt test panic");
                }
                default
            }
            Act::Tally(v) => {
                let a = slot.account();
                a.set_tx_count(a.tx_count() + 1);
                v
            }
        }
    }
}

struct Cfg<'a> {
    partition: &'a [usize],
    batch: usize,
    stop_at: Option<u64>,
    verify: bool,
    ring: usize,
}

const DEFAULT: Cfg = Cfg { partition: &[], batch: 4096, stop_at: None, verify: false, ring: 1024 };

fn builder(dir: &Path, ops: Vec<Box<dyn Operator>>, c: &Cfg, source: impl Source + 'static) -> PipelineBuilder {
    let n = ops.len();
    let part: Vec<usize> = if c.partition.is_empty() { vec![n] } else { c.partition.to_vec() };
    let mut b = Pipeline::builder()
        .source(source)
        .sink(FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(ops)
        .partition(&part)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .batch_size(c.batch)
        .verify_ownership(c.verify)
        .ring_capacity(c.ring);
    if let Some(e) = c.stop_at {
        b = b.stop_at_epoch(e);
    }
    b
}

fn run_in(dir: &Path, ops: Vec<Box<dyn Operator>>, c: &Cfg) -> Result<RunReport, NcError> {
    let src = FileSource::open(&dir.join("in.bin")).unwrap();
    builder(dir, ops, c, src).build().and_then(Pipeline::run)
}

fn fresh(name: &str, ingress: &[WireRecord]) -> PathBuf {
    let d = tmpdir(name);
    write_records(&d.join("in.bin"), ingress);
    d
}

fn seqs(recs: &[WireRecord]) -> Vec<u64> {
    recs.iter().map(|r| r.sequence_id).collect()
}

fn new_log() -> Log {
    Arc::new(Mutex::new(vec![]))
}

fn build_err(ops: Vec<Box<dyn Operator>>, c: &Cfg) -> NcError {
    let d = fresh("build", &[data(1, 1), eos()]);
    let src = FileSource::open(&d.join("in.bin")).unwrap();
    builder(&d, ops, c, src).build().err().expect("construction must fail")
}

/// Ingress used by most tests: data 1..=3, CHECKPOINT 1, data 4..=6, CHECKPOINT 2, EOS.
fn ingress() -> Vec<WireRecord> {
    vec![data(1, 1), data(2, 2), data(3, 3), checkpoint(1), data(4, 4), data(5, 5), data(6, 6), checkpoint(2), eos()]
}

// @spec NC-CORE-RT-001
#[test]
fn overlapping_ownership_or_too_long_chains_fail_construction() {
    let l = new_log();
    let cases: Vec<Vec<Box<dyn Operator>>> = vec![
        // slot masks overlap
        vec![Box::new(Op { k: 0, act: Act::Pass, log: l.clone(), slot_mask: Some(0xFF00), scratch_mask: None }), Box::new(Op { k: 1, act: Act::Emit, log: l.clone(), slot_mask: Some(0x0FF0), scratch_mask: None })],
        // scratch masks overlap / operator 1 claims scratch byte 0
        vec![op(0, Act::Pass, &l), Box::new(Op { k: 1, act: Act::Emit, log: l.clone(), slot_mask: None, scratch_mask: Some(0b11) })],
        vec![op(0, Act::Pass, &l), Box::new(Op { k: 1, act: Act::Emit, log: l.clone(), slot_mask: None, scratch_mask: Some(0b100) })],
        // 17 operators
        (0..17).map(|k| Box::new(Op { k, act: if k == 16 { Act::Emit } else { Act::Pass }, log: l.clone(), slot_mask: Some(1u64 << (k % 64)), scratch_mask: Some(if k < 16 { 1 << k } else { 0 }) }) as Box<dyn Operator>).collect(),
    ];
    for (i, ops) in cases.into_iter().enumerate() {
        let e = build_err(ops, &DEFAULT);
        assert_eq!((e.code, e.exit_code), ("NC-E-OWNERSHIP-OVERLAP", 78), "case {i}");
    }
}

// @spec NC-CORE-RT-003
#[test]
fn bad_partitions_fail_construction() {
    let l = new_log();
    for part in [&[0usize, 2][..], &[1][..], &[3][..], &[1, 1, 1][..]] {
        let e = build_err(vec![op(0, Act::Pass, &l), op(1, Act::Emit, &l)], &Cfg { partition: part, ..DEFAULT });
        assert_eq!((e.code, e.exit_code), ("NC-E-PARTITION", 78), "{part:?}");
    }
}

// @spec NC-CORE-RT-004
#[test]
fn zero_or_malformed_sizes_are_usage_errors() {
    let l = new_log();
    let one = || vec![op(0, Act::Emit, &l)];
    let checks: Vec<Box<dyn Fn(PipelineBuilder) -> PipelineBuilder>> = vec![
        Box::new(|b| b.slot_count(0)),
        Box::new(|b| b.slot_count((1 << 32) + 1)),
        Box::new(|b| b.ring_capacity(0)),
        Box::new(|b| b.ring_capacity(3)),
        Box::new(|b| b.ring_capacity(1 << 21)),
        Box::new(|b| b.batch_size(0)),
        Box::new(|b| b.batch_size((1 << 20) + 1)),
        Box::new(|b| b.stop_at_epoch(0)),
    ];
    for (i, f) in checks.iter().enumerate() {
        let d = fresh("usage", &ingress());
        let src = FileSource::open(&d.join("in.bin")).unwrap();
        let e = f(builder(&d, one(), &DEFAULT, src)).build().and_then(Pipeline::run).err().expect("usage error");
        assert_eq!((e.code, e.exit_code), ("NC-E-USAGE", 64), "case {i}");
    }
    // 2^32 slots, a ring of 2^20 and a batch of 2^20 are the largest valid values.
    let at_bound: Vec<Box<dyn Fn(PipelineBuilder) -> PipelineBuilder>> = vec![
        Box::new(|b| b.slot_count(1 << 32)),
        Box::new(|b| b.ring_capacity(1 << 20)),
        Box::new(|b| b.batch_size(1 << 20)),
    ];
    for (i, f) in at_bound.iter().enumerate() {
        let d = fresh("usage-bound", &ingress());
        let src = FileSource::open(&d.join("in.bin")).unwrap();
        assert!(f(builder(&d, one(), &DEFAULT, src)).build().is_ok(), "bound {i}");
    }
    // E <= restored epoch is a usage error evaluated after restore.
    let d = fresh("usage-restored", &ingress());
    run_in(&d, one(), &Cfg { stop_at: Some(1), ..DEFAULT }).unwrap();
    for e in [1, 0] {
        let err = run_in(&d, one(), &Cfg { stop_at: Some(e), ..DEFAULT }).err().expect("E <= restored epoch");
        assert_eq!((err.code, err.exit_code), ("NC-E-USAGE", 64));
    }
}

// @spec NC-CORE-RT-010
#[test]
fn each_stage_runs_on_its_own_thread() {
    let l = new_log();
    let d = fresh("threads", &ingress());
    run_in(&d, vec![op(0, Act::Pass, &l), op(1, Act::Pass, &l), op(2, Act::Emit, &l)], &Cfg { partition: &[1, 2], ..DEFAULT }).unwrap();
    let log = l.lock().unwrap();
    let t = |k| log.iter().filter(|s| s.k == k).map(|s| s.thread).collect::<std::collections::HashSet<_>>();
    let (t0, t1, t2) = (t(0), t(1), t(2));
    assert_eq!((t0.len(), t1.len(), t2.len()), (1, 1, 1), "a stage keeps its thread");
    assert_ne!(t0, t1, "stages 0 and 1 run on different threads");
    assert_eq!(t1, t2, "operators 1 and 2 share stage 1");
    assert!(!t0.contains(&std::thread::current().id()) && !t1.contains(&std::thread::current().id()));
}

// @spec NC-CORE-RT-011, NC-CORE-RT-014
#[test]
fn dropped_and_rejected_records_skip_later_operators() {
    for part in [&[3usize][..], &[1, 2][..], &[1, 1, 1][..]] {
        let l = new_log();
        let mut recs = ingress();
        recs[1].timestamp_ns = 0; // seq 2: operator 0 rejects it below
        let first = Act::On { seq: 5, v: DROP, default: PASS };
        let d = fresh("skip", &recs);
        let ops: Vec<Box<dyn Operator>> = vec![
            Box::new(RejectZeroTs(op(0, first, &l))),
            op(1, Act::Pass, &l),
            op(2, Act::Emit, &l),
        ];
        run_in(&d, ops, &Cfg { partition: part, ..DEFAULT }).unwrap();
        let log = l.lock().unwrap();
        let later: Vec<u64> = log.iter().filter(|s| s.k > 0).map(|s| s.seq).collect();
        assert!(!later.contains(&2) && !later.contains(&5), "{part:?}: later operators saw {later:?}");
        assert_eq!(seqs(&read_records(&d.join("out.bin"))), vec![1, 3, 4, 6], "{part:?}");
        assert_eq!(seqs(&read_records(&d.join("dlq.bin"))), vec![2], "{part:?}");
    }
}

/// Wraps operator 0: REJECT before any write when `timestamp_ns == 0`.
struct RejectZeroTs(Box<dyn Operator>);
impl Operator for RejectZeroTs {
    fn info(&self) -> OpInfo {
        self.0.info()
    }
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        if rec.timestamp_ns == 0 {
            return REJECT;
        }
        self.0.apply(ctx, rec, slot)
    }
}

// @spec NC-CORE-RT-012
#[test]
fn terminal_stage_writes_egress_and_dlq_in_ingress_order() {
    for part in [&[2usize][..], &[1, 1][..]] {
        for batch in [1, 3, 4096] {
            let l = new_log();
            let mut recs = vec![];
            for i in 1..=60u64 {
                let mut r = data(i, (i % 50) as u32);
                if i % 7 == 0 {
                    r.status_flag = 0xEE; // host-validation DLQ at stage 0
                }
                if i % 11 == 0 {
                    r.timestamp_ns = 0; // operator-0 REJECT
                }
                recs.push(r);
                if i % 20 == 0 {
                    recs.push(checkpoint(i / 20));
                }
            }
            recs.push(eos());
            let d = fresh("order", &recs);
            let ops: Vec<Box<dyn Operator>> = vec![Box::new(RejectZeroTs(op(0, Act::Pass, &l))), op(1, Act::Emit, &l)];
            run_in(&d, ops, &Cfg { partition: part, batch, ..DEFAULT }).unwrap();
            let out = seqs(&read_records(&d.join("out.bin")));
            let dl = read_records(&d.join("dlq.bin"));
            assert!(out.windows(2).all(|w| w[0] < w[1]), "egress order {part:?}/{batch}");
            assert!(dl.windows(2).all(|w| w[0].sequence_id < w[1].sequence_id), "DLQ order {part:?}/{batch}");
            let want_dlq: Vec<u64> = (1..=60).filter(|i| i % 7 == 0 || i % 11 == 0).collect();
            assert_eq!(seqs(&dl), want_dlq);
            assert!(dl.iter().all(|r| (r.dlq_reason == dlq::POISON_MARKED) == (r.sequence_id % 7 == 0)));
        }
    }
}

// @spec NC-CORE-RT-013
#[test]
fn ownership_assertion_halts_on_foreign_writes() {
    // S == 1: a write outside the operator's owned bytes.
    let l = new_log();
    let d = fresh("own-s1", &ingress());
    let e = run_in(&d, vec![op(0, Act::Pass, &l), op(1, Act::WriteForeign { seq: 5, default: EMIT }, &l)], &Cfg { verify: true, ..DEFAULT }).unwrap_err();
    assert_eq!((e.code, e.exit_code, e.violation, e.op_index, e.sequence_id), ("NC-E-OPERATOR-PROTOCOL", 70, Some("ownership"), Some(1), Some(5)));
    // S >= 2: bytes 0..7 are owned by no operator here, so the write is still detected.
    let l = new_log();
    let d = fresh("own-s2", &ingress());
    let e = run_in(&d, vec![op(0, Act::Pass, &l), op(1, Act::WriteForeign { seq: 5, default: EMIT }, &l)], &Cfg { verify: true, partition: &[1, 1], ..DEFAULT }).unwrap_err();
    assert_eq!(e.violation, Some("ownership"));
    // A write before REJECT at operator 0.
    let l = new_log();
    let d = fresh("own-reject", &ingress());
    let e = run_in(&d, vec![op(0, Act::WriteThenReject { seq: 2 }, &l), op(1, Act::Emit, &l)], &Cfg { verify: true, ..DEFAULT }).unwrap_err();
    assert_eq!((e.violation, e.op_index, e.sequence_id), (Some("write_before_reject"), Some(0), Some(2)));
    assert!(read_records(&d.join("dlq.bin")).is_empty());
}

/// Records the length of every batch call; follows the default batch contract otherwise.
struct BatchProbe {
    lens: Arc<Mutex<Vec<usize>>>,
}
impl Operator for BatchProbe {
    fn info(&self) -> OpInfo {
        OpInfo { name: "probe", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF00, owned_scratch_bytes: 1, algebra: Algebra::default() }
    }
    fn apply(&mut self, _c: &OpCtx, _r: &mut WireRecord, _s: SlotRef<'_>) -> Verdict {
        EMIT
    }
    fn apply_batch(&mut self, _ctx: &OpCtx, recs: &mut [WireRecord], _state: &StateTable, verdicts: &mut [Verdict]) -> usize {
        self.lens.lock().unwrap().push(recs.len());
        verdicts.iter_mut().for_each(|v| *v = EMIT);
        recs.len()
    }
}

// @spec NC-CORE-RT-016
#[test]
fn verify_ownership_calls_operators_one_record_at_a_time() {
    let recs: Vec<WireRecord> = (1..=40).map(|i| data(i, i as u32)).chain([eos()]).collect();
    for (verify, want_one) in [(true, true), (false, false)] {
        let lens = Arc::new(Mutex::new(vec![]));
        let d = fresh("n1", &recs);
        run_in(&d, vec![Box::new(BatchProbe { lens: lens.clone() })], &Cfg { verify, batch: 16, ..DEFAULT }).unwrap();
        let lens = lens.lock().unwrap();
        assert_eq!(lens.iter().sum::<usize>(), 40);
        assert_eq!(lens.iter().all(|&n| n == 1), want_one, "verify = {verify}: {lens:?}");
    }
}

// @spec NC-CORE-RT-017
#[test]
fn pass_at_the_last_operator_and_drop_count_as_dropped() {
    let l = new_log();
    let d = fresh("dropped", &ingress());
    let rep = run_in(&d, vec![op(0, Act::On { seq: 1, v: DROP, default: PASS }, &l), op(1, Act::On { seq: 4, v: EMIT, default: PASS }, &l)], &DEFAULT).unwrap();
    assert_eq!((rep.records_out, rep.records_dropped, rep.records_dlq, rep.records_control), (1, 5, 0, 3));
    assert_eq!(rep.records_in, rep.records_out + rep.records_dlq + rep.records_dropped + rep.records_control);
}

// @spec NC-CORE-RT-020, NC-CORE-RT-021, NC-CORE-RT-022
#[test]
fn records_after_a_barrier_run_only_after_it_commits() {
    for part in [&[2usize][..], &[1, 1][..]] {
        for batch in [1, 4096] {
            let l = new_log();
            let d = fresh("barrier", &ingress());
            run_in(&d, vec![op(0, Act::Pass, &l), op(1, Act::Emit, &l)], &Cfg { partition: part, batch, ..DEFAULT }).unwrap();
            for s in l.lock().unwrap().iter() {
                let want = if s.seq <= 3 { 0 } else { 1 };
                assert_eq!(s.epoch, want, "{part:?}/{batch}: operator {} saw seq {} at epoch {}", s.k, s.seq, s.epoch);
            }
            let a = read_header(&file_a(&d.join("sp")));
            let b = read_header(&file_b(&d.join("sp")));
            let recs = ingress();
            assert_eq!((a.epoch_id, a.ingress_record_offset, a.egress_record_offset, a.barrier_timestamp_ns), (1, 4, 3, recs[3].timestamp_ns));
            assert_eq!((b.epoch_id, b.ingress_record_offset, b.egress_record_offset, b.barrier_timestamp_ns), (2, 8, 6, recs[7].timestamp_ns));
        }
    }
}

// @spec NC-CORE-RT-023
#[test]
fn stop_at_epoch_stops_after_the_commit_or_runs_to_the_end() {
    let l = new_log();
    let d = fresh("stop", &ingress());
    let rep = run_in(&d, vec![op(0, Act::Emit, &l)], &Cfg { stop_at: Some(1), ..DEFAULT }).unwrap();
    assert_eq!((rep.stop, rep.records_in, rep.epochs_committed), (StopReason::StopAtEpoch(1), 4, 1));
    assert_eq!(seqs(&read_records(&d.join("out.bin"))), vec![1, 2, 3]);
    assert!(l.lock().unwrap().iter().all(|s| s.seq <= 3), "nothing after the barrier is processed");
    let rep = run_in(&d, vec![op(0, Act::Emit, &l)], &Cfg { stop_at: Some(9), ..DEFAULT }).unwrap();
    assert_eq!((rep.stop, rep.last_epoch), (StopReason::EndOfStream, 2));
}

// @spec NC-CORE-RT-023
#[test]
fn stop_at_epoch_stops_at_the_first_committed_epoch_at_or_above_it() {
    let l = new_log();
    // Barriers 1, 3, 4: epoch 2 is skipped.
    let recs = vec![data(1, 1), checkpoint(1), data(2, 2), checkpoint(3), data(3, 3), checkpoint(4), eos()];
    let d = fresh("stop-skip", &recs);
    let rep = run_in(&d, vec![op(0, Act::Emit, &l)], &Cfg { stop_at: Some(2), ..DEFAULT }).unwrap();
    assert_eq!((rep.stop, rep.last_epoch, rep.epochs_committed, rep.records_in), (StopReason::StopAtEpoch(3), 3, 2, 4));
    assert_eq!(seqs(&read_records(&d.join("out.bin"))), vec![1, 2]);
    assert!(l.lock().unwrap().iter().all(|s| s.seq <= 2), "nothing after the barrier is processed");
}

// @spec NC-CORE-RT-024
#[test]
fn ticks_are_counted_but_never_reach_operators() {
    use nc_core::nc_abi::status;
    let l = new_log();
    let d = fresh("tick", &[data(1, 1), control(status::TICK, 1), data(2, 2), control(status::TICK, 2), eos()]);
    let rep = run_in(&d, vec![op(0, Act::Emit, &l)], &DEFAULT).unwrap();
    assert_eq!((rep.records_in, rep.records_control, rep.records_out), (5, 3, 2));
    assert_eq!(l.lock().unwrap().iter().map(|s| s.seq).collect::<Vec<_>>(), vec![1, 2]);
}

// @spec NC-CORE-RT-025
#[test]
fn bytes_after_end_of_stream_are_ignored() {
    let l = new_log();
    let d = fresh("eos", &[data(1, 1), eos(), data(2, 2)]);
    let mut bytes = std::fs::read(d.join("in.bin")).unwrap();
    bytes.extend_from_slice(&[0xAB; 77]);
    std::fs::write(d.join("in.bin"), bytes).unwrap();
    let rep = run_in(&d, vec![op(0, Act::Emit, &l)], &DEFAULT).unwrap();
    assert_eq!((rep.stop, rep.records_in, rep.epochs_committed), (StopReason::EndOfStream, 2, 0));
    assert!(!file_a(&d.join("sp")).exists());
}

/// What the terminal stage did with the egress sink.
#[derive(Debug, PartialEq)]
enum SinkEvent {
    Push(usize),
    /// `sync` returned this many durable records.
    Sync(u64),
}

/// Wraps a `FileSink` and logs its non-empty pushes and its syncs.
struct SyncProbe {
    inner: FileSink,
    log: Arc<Mutex<Vec<SinkEvent>>>,
}
impl Sink for SyncProbe {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        if !recs.is_empty() {
            self.log.lock().unwrap().push(SinkEvent::Push(recs.len()));
        }
        self.inner.push(recs)
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        let n = self.inner.sync()?;
        self.log.lock().unwrap().push(SinkEvent::Sync(n));
        Ok(n)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.inner.truncate(record_count)
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.inner.len_records()
    }
}

// @spec NC-CORE-STATE-024, NC-CORE-RT-025
#[test]
fn end_of_input_at_a_record_boundary_stops_without_a_commit() {
    // (ingress without END_OF_STREAM, last committed epoch, egress sequence_ids)
    let cases: Vec<(Vec<WireRecord>, u64, Vec<u64>)> = vec![
        (vec![data(1, 1), data(2, 2), data(3, 3)], 0, vec![1, 2, 3]),
        (vec![data(1, 1), data(2, 2), checkpoint(1), data(3, 3), data(4, 4)], 1, vec![1, 2, 3, 4]),
    ];
    for part in [&[2usize][..], &[1, 1][..]] {
        for (i, (recs, epoch, want)) in cases.iter().enumerate() {
            let what = format!("{part:?} case {i}");
            let l = new_log();
            let d = fresh("end-of-input", recs);
            let log = Arc::new(Mutex::new(vec![]));
            let probe = SyncProbe { inner: FileSink::open(&d.join("out.bin")).unwrap(), log: log.clone() };
            let ops = vec![op(0, Act::Pass, &l), op(1, Act::Emit, &l)];
            let src = FileSource::open(&d.join("in.bin")).unwrap();
            let rep = builder(&d, ops, &Cfg { partition: part, ..DEFAULT }, src).sink(probe).build().unwrap().run().unwrap();

            assert_eq!(rep.stop, StopReason::EndOfInput, "{what}");
            assert_eq!((rep.records_in, rep.epochs_committed, rep.last_epoch), (recs.len() as u64, *epoch, *epoch), "{what}");
            // Nothing is committed for the records after the last CHECKPOINT (or at all without one).
            assert_eq!(file_a(&d.join("sp")).exists(), *epoch == 1, "{what}");
            assert!(!file_b(&d.join("sp")).exists(), "{what}");
            if *epoch == 1 {
                let h = read_header(&file_a(&d.join("sp")));
                assert_eq!((h.epoch_id, h.ingress_record_offset, h.egress_record_offset), (1, 3, 2), "{what}");
            }
            // Every emitted record reached the egress file, and the last thing done to the sink is a sync.
            assert_eq!(seqs(&read_records(&d.join("out.bin"))), *want, "{what}");
            assert_eq!(log.lock().unwrap().last(), Some(&SinkEvent::Sync(want.len() as u64)), "{what}: egress synced after the last push");
        }
    }
}

/// The savepoint files `B.a`, `B.b`, `B.a.tmp`, `B.b.tmp` (absent: `None`) at one instant.
type Snap = [Option<Vec<u8>>; 4];

fn snap(base: &Path) -> Snap {
    [file_a(base), file_b(base), tmp_of(&file_a(base)), tmp_of(&file_b(base))].map(|p| std::fs::read(p).ok())
}

/// Wraps a `FileSink`; every `sync` logs the durable record count it returned and the
/// savepoint files as they were on disk right after the `fdatasync`.
struct CommitOrderProbe {
    inner: FileSink,
    base: PathBuf,
    log: Arc<Mutex<Vec<(u64, Snap)>>>,
}
impl Sink for CommitOrderProbe {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.inner.push(recs)
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        let n = self.inner.sync()?;
        self.log.lock().unwrap().push((n, snap(&self.base)));
        Ok(n)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.inner.truncate(record_count)
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.inner.len_records()
    }
}

fn header_epoch(file: &[u8]) -> u64 {
    u64::from_le_bytes(file[32..40].try_into().unwrap())
}

/// On every CHECKPOINT, egress and DLQ are flushed and synced while the commit's target file is
/// still exactly as the previous commits left it (absent, with no `.tmp`, for a creation commit).
// @spec NC-CORE-STATE-022
#[test]
fn checkpoint_syncs_egress_and_dlq_before_writing_the_target_savepoint() {
    const EPOCHS: u64 = 4;
    const DATA: u64 = 300; // data records per epoch, spread over every page of the table
    let mut recs = vec![];
    let mut seq = 0;
    for e in 1..=EPOCHS {
        for _ in 0..DATA {
            seq += 1;
            recs.push(data(seq, ((seq * 11) % SLOTS) as u32));
        }
        seq += 1;
        let mut poison = data(seq, 5);
        poison.status_flag = nc_core::nc_abi::status::POISON;
        recs.push(poison);
        recs.push(checkpoint(e));
    }
    recs.push(eos());
    for (part, batch) in [(&[2usize][..], 4096), (&[1, 1][..], 4096), (&[1, 1][..], 7)] {
        let what = format!("partition {part:?} batch {batch}");
        let l = new_log();
        let d = fresh("commit-order", &recs);
        let base = d.join("sp");
        let (out_log, dlq_log) = (Arc::new(Mutex::new(vec![])), Arc::new(Mutex::new(vec![])));
        let out = CommitOrderProbe { inner: FileSink::open(&d.join("out.bin")).unwrap(), base: base.clone(), log: out_log.clone() };
        let dlq = CommitOrderProbe { inner: FileSink::open(&d.join("dlq.bin")).unwrap(), base: base.clone(), log: dlq_log.clone() };
        let ops = vec![op(0, Act::Tally(PASS), &l), op(1, Act::Emit, &l)];
        let src = FileSource::open(&d.join("in.bin")).unwrap();
        let rep = builder(&d, ops, &Cfg { partition: part, batch, ..DEFAULT }, src).sink(out).dlq(dlq).build().unwrap().run().unwrap();
        assert_eq!((rep.stop, rep.epochs_committed), (StopReason::EndOfStream, EPOCHS), "{what}");

        let (out_log, dlq_log) = (out_log.lock().unwrap(), dlq_log.lock().unwrap());
        // One sync of each sink per CHECKPOINT, then one at END_OF_STREAM.
        assert_eq!((out_log.len(), dlq_log.len()), (EPOCHS as usize + 1, EPOCHS as usize + 1), "{what}");
        for e in 1..=EPOCHS {
            let i = e as usize - 1;
            let ((egress, at_out), (dead, at_dlq)) = (&out_log[i], &dlq_log[i]);
            // Flushed: every record before the barrier is durable in its sink.
            assert_eq!((*egress, *dead), (e * DATA, e), "{what}: epoch {e} sink counts");
            for (sink, at) in [("egress", at_out), ("DLQ", at_dlq)] {
                let ctx = format!("{what}: {sink} sync for epoch {e}");
                // No savepoint file holds epoch e yet.
                for f in at.iter().flatten() {
                    assert!(f.len() < 128 || header_epoch(f) < e, "{ctx}: epoch {e} was committed before the sync");
                }
                let (target, tmp) = if e % 2 == 1 { (0, 2) } else { (1, 3) };
                assert!(at[tmp].is_none(), "{ctx}: the target's .tmp already exists");
                if e <= 2 {
                    assert!(at[target].is_none(), "{ctx}: the creation target already exists");
                } else {
                    // The previous commit (epoch e - 1) wrote the other file, so the target is
                    // unchanged since the previous barrier's syncs.
                    let before = &out_log[i - 1].1[target];
                    assert!(at[target].is_some() && at[target] == *before, "{ctx}: the in-place target was written before the sync");
                    assert_eq!(header_epoch(at[target].as_ref().unwrap()), e - 2, "{ctx}");
                }
            }
        }
        assert_eq!((header_epoch(&std::fs::read(file_a(&base)).unwrap()), header_epoch(&std::fs::read(file_b(&base)).unwrap())), (3, 4), "{what}");
    }
}

// @spec NC-CORE-RT-026
#[test]
fn truncated_tail_fails_after_processing_every_complete_record() {
    for batch in [1, 4096] {
        let l = new_log();
        let d = fresh("trunc", &[data(1, 1), checkpoint(1), data(2, 2), data(3, 3)]);
        let mut bytes = std::fs::read(d.join("in.bin")).unwrap();
        bytes.extend_from_slice(&[0x01; 50]);
        std::fs::write(d.join("in.bin"), bytes).unwrap();
        let e = run_in(&d, vec![op(0, Act::Emit, &l)], &Cfg { batch, ..DEFAULT }).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("NC-E-INPUT-TRUNCATED", 65), "batch {batch}");
        assert_eq!(seqs(&read_records(&d.join("out.bin"))), vec![1, 2, 3], "batch {batch}");
        assert_eq!(read_header(&file_a(&d.join("sp"))).epoch_id, 1);
        assert!(!file_b(&d.join("sp")).exists(), "no commit after the tail");
    }
}

// @spec NC-CORE-RT-030
#[test]
fn counters_wrap_at_their_declared_width() {
    let d = fresh("wrap", &[data(1, 9), checkpoint(1), eos()]);
    struct Wrap;
    impl Operator for Wrap {
        fn info(&self) -> OpInfo {
            OpInfo { name: "wrap", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFFFF, owned_scratch_bytes: 1, algebra: Algebra::default() }
        }
        fn apply(&mut self, _c: &OpCtx, _r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
            let a = s.account();
            a.set_total_spend_cents(i64::MAX);
            a.set_total_spend_cents(a.total_spend_cents().wrapping_add(1));
            a.set_tx_count(0u64.wrapping_sub(1));
            EMIT
        }
    }
    run_in(&d, vec![Box::new(Wrap)], &DEFAULT).unwrap();
    let f = std::fs::read(file_a(&d.join("sp"))).unwrap();
    let slot = &f[4096 + 9 * 64..4096 + 10 * 64];
    assert_eq!(i64::from_le_bytes(slot[0..8].try_into().unwrap()), i64::MIN);
    assert_eq!(u64::from_le_bytes(slot[8..16].try_into().unwrap()), u64::MAX);
}

/// A Source that records which ingress indexes it hands out.
struct CountingSource {
    inner: FileSource,
    pos: u64,
    handed: Arc<Mutex<Vec<u64>>>,
}
impl Source for CountingSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let n = self.inner.pull(buf)?;
        let mut h = self.handed.lock().unwrap();
        for i in 0..n as u64 {
            h.push(self.pos + i);
        }
        self.pos += n as u64;
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.pos = record_index;
        self.inner.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.inner.len_records()
    }
}

// @spec NC-DST-CONF-022
#[test]
fn c4_restore_reads_only_the_verified_barrier_before_the_cursor() {
    let l = new_log();
    let d = fresh("c4", &ingress());
    run_in(&d, vec![op(0, Act::Emit, &l)], &Cfg { stop_at: Some(1), ..DEFAULT }).unwrap();
    let handed = Arc::new(Mutex::new(vec![]));
    let src = CountingSource { inner: FileSource::open(&d.join("in.bin")).unwrap(), pos: 0, handed: handed.clone() };
    builder(&d, vec![op(0, Act::Emit, &l)], &DEFAULT, src).build().unwrap().run().unwrap();
    let h = handed.lock().unwrap();
    let before: Vec<u64> = h.iter().copied().filter(|&i| i < 4).collect();
    assert_eq!(before, vec![3], "only the barrier at cursor - 1 is read: {h:?}");
}

// @spec NC-DST-CONF-022
#[test]
fn c7_dead_lettered_records_never_change_state() {
    let clean = vec![data(1, 1), data(2, 2), data(3, 1), checkpoint(1), eos()];
    let mut dirty = vec![];
    for (i, r) in clean.iter().enumerate() {
        if i == 1 {
            let mut p = data(90, 1);
            p.status_flag = 0xEE;
            dirty.push(p);
            let mut z = data(91, 1);
            z.timestamp_ns = 0; // operator-0 REJECT before any write
            dirty.push(z);
            dirty.push(data(92, 99_999)); // DOMAIN_OUT_OF_RANGE
        }
        dirty.push(*r);
    }
    let mut roots = vec![];
    for (name, recs) in [("clean", &clean), ("dirty", &dirty)] {
        let l = new_log();
        let d = fresh(name, recs);
        let ops: Vec<Box<dyn Operator>> = vec![Box::new(RejectZeroTs(Box::new(Counting))), op(1, Act::Emit, &l)];
        run_in(&d, ops, &DEFAULT).unwrap();
        let f = std::fs::read(file_a(&d.join("sp"))).unwrap();
        roots.push((f[4096..4096 + 3000 * 64].to_vec(), f[64..96].to_vec()));
    }
    assert!(roots[0] == roots[1], "slot region and state_root are identical with and without the bad records");
}

/// Operator 0 that counts into `tx_count`.
struct Counting;
impl Operator for Counting {
    fn info(&self) -> OpInfo {
        OpInfo { name: "count", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF00, owned_scratch_bytes: 1, algebra: Algebra::default() }
    }
    fn apply(&mut self, _c: &OpCtx, _r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
        let a = s.account();
        a.set_tx_count(a.tx_count() + 1);
        PASS
    }
}

// @spec NC-DST-CONF-024
#[test]
fn misbehaving_operators_halt_with_exit_70_in_every_partition() {
    let three = |a0: Act, a1: Act, a2: Act, l: &Log| vec![op(0, a0, l), op(1, a1, l), op(2, a2, l)];
    for part in [&[3usize][..], &[2, 1][..], &[1, 1, 1][..]] {
        let cases: Vec<(Act, Act, Act, &str, &str, u32)> = vec![
            (Act::Pass, Act::Pass, Act::On { seq: 5, v: 200, default: EMIT }, "NC-E-OPERATOR-PROTOCOL", "bad_verdict", 2),
            (Act::Pass, Act::On { seq: 5, v: REJECT, default: PASS }, Act::Emit, "NC-E-OPERATOR-PROTOCOL", "misplaced_reject", 1),
            (Act::Pass, Act::On { seq: 5, v: EMIT, default: PASS }, Act::Emit, "NC-E-OPERATOR-PROTOCOL", "misplaced_emit", 1),
            (Act::Pass, Act::Panic { seq: 5, default: PASS }, Act::Emit, "NC-E-OPERATOR-TRAP", "panic", 1),
        ];
        for (a0, a1, a2, code, violation, k) in cases {
            let l = new_log();
            let d = fresh("misbehave", &ingress());
            let e = run_in(&d, three(a0, a1, a2, &l), &Cfg { partition: part, ..DEFAULT }).unwrap_err();
            assert_eq!((e.code, e.exit_code, e.violation, e.op_index), (code, 70, Some(violation), Some(k)), "{part:?} {violation}");
            assert!(read_records(&d.join("dlq.bin")).is_empty(), "{part:?} {violation}: no DLQ record");
            assert!(!file_b(&d.join("sp")).exists(), "{part:?} {violation}: no commit after the halt");
        }
    }
    // Write-based violations: partition 3 with --verify-ownership.
    let l = new_log();
    let d = fresh("misbehave-write", &ingress());
    let e = run_in(&d, three(Act::Pass, Act::WriteForeign { seq: 5, default: PASS }, Act::Emit, &l), &Cfg { verify: true, ..DEFAULT }).unwrap_err();
    assert_eq!((e.exit_code, e.violation), (70, Some("ownership")));
    let l = new_log();
    let d = fresh("misbehave-reject", &ingress());
    let e = run_in(&d, three(Act::WriteThenReject { seq: 5 }, Act::Pass, Act::Emit, &l), &Cfg { verify: true, ..DEFAULT }).unwrap_err();
    assert_eq!((e.exit_code, e.violation), (70, Some("write_before_reject")));
}

/// A Source that hands out its records, then fails with an I/O error (a fault without a record index).
struct FailingSource {
    recs: Vec<WireRecord>,
    pos: usize,
}
impl Source for FailingSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        if self.pos >= self.recs.len() {
            return Err(NcError::new("NC-E-IO", "injected source failure"));
        }
        let n = buf.len().min(self.recs.len() - self.pos);
        buf[..n].copy_from_slice(&self.recs[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.pos = record_index as usize;
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        None
    }
}

fn plain_stream() -> Vec<WireRecord> {
    let mut v: Vec<WireRecord> = (1..=12).map(|s| data(s, s as u32)).collect();
    v.push(eos());
    v
}

// @spec NC-CORE-ABI-062, NC-CORE-RT-043
#[test]
fn the_fault_with_the_smallest_ingress_index_wins_in_every_partition_batch_and_ring() {
    let bad = |seq| Act::On { seq, v: 200, default: PASS };
    // (operator 1 faults at, operator 2 faults at) -> expected (op_index, sequence_id)
    for (s1, s2, want) in [(10u64, 5u64, (2u32, 5u64)), (5, 10, (1, 5))] {
        for part in [&[3usize][..], &[2, 1][..], &[1, 1, 1][..]] {
            for batch in [1usize, 7, 4096] {
                for ring in [2usize, 1024] {
                    for verify in [false, true] {
                        let l = new_log();
                        let d = fresh("fault-min", &plain_stream());
                        let ops = vec![op(0, Act::Pass, &l), op(1, bad(s1), &l), op(2, Act::On { seq: s2, v: 200, default: EMIT }, &l)];
                        let e = run_in(&d, ops, &Cfg { partition: part, batch, ring, verify, ..DEFAULT }).unwrap_err();
                        let cell = format!("{part:?} batch {batch} ring {ring} verify {verify} ({s1},{s2})");
                        assert_eq!((e.exit_code, e.violation, e.op_index, e.sequence_id), (70, Some("bad_verdict"), Some(want.0), Some(want.1)), "{cell}");
                        assert_eq!(e.report.as_ref().map(|r| r.records_in), Some(5), "{cell}");
                        assert!(!file_b(&d.join("sp")).exists(), "{cell}: no commit after the halt");
                    }
                }
            }
        }
    }
}

// @spec NC-CORE-ABI-062, NC-CORE-RT-043
#[test]
fn a_source_io_error_never_outranks_a_buffered_record_fault() {
    for part in [&[3usize][..], &[2, 1][..], &[1, 1, 1][..]] {
        for batch in [1usize, 7, 4096] {
            for ring in [2usize, 1024] {
                let l = new_log();
                let d = fresh("fault-io", &[]);
                let src = FailingSource { recs: plain_stream()[..8].to_vec(), pos: 0 };
                let ops = vec![op(0, Act::Pass, &l), op(1, Act::Pass, &l), op(2, Act::On { seq: 5, v: 200, default: EMIT }, &l)];
                let e = builder(&d, ops, &Cfg { partition: part, batch, ring, ..DEFAULT }, src).build().and_then(Pipeline::run).unwrap_err();
                let cell = format!("{part:?} batch {batch} ring {ring}");
                assert_eq!((e.exit_code, e.violation, e.op_index, e.sequence_id), (70, Some("bad_verdict"), Some(2), Some(5)), "{cell}");
            }
        }
    }
}

/// Truncating division at the operand's width, `MIN / -1 == MIN`, in an operator's state arithmetic.
// @spec NC-CORE-RT-076
#[test]
fn division_truncates_toward_zero_and_min_over_minus_one_is_min() {
    struct Div;
    impl Operator for Div {
        fn info(&self) -> OpInfo {
            OpInfo { name: "div", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: u64::MAX, owned_scratch_bytes: 1, algebra: Algebra::default() }
        }
        fn apply(&mut self, _c: &OpCtx, r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
            // Operands come from the record, so nothing is folded at compile time.
            let (p, q) = (r.primary_value, -(r.secondary_value as i64));
            s.set_i64(0, p.wrapping_div(q));
            s.set_i64(8, i64::MIN.wrapping_div(q / 7));
            s.set_i32(16, (p as i32).wrapping_div(-2));
            s.set_i32(20, i32::MIN.wrapping_div((q / 7) as i32));
            s.set_u64(24, (p as u64).wrapping_div(r.secondary_value));
            s.set_i64(32, p.wrapping_rem(q));
            EMIT
        }
    }
    let mut r = data(1, 9);
    r.primary_value = 100;
    r.secondary_value = 7;
    let d = fresh("div", &[r, checkpoint(1), eos()]);
    run_in(&d, vec![Box::new(Div)], &DEFAULT).unwrap();
    let f = std::fs::read(file_a(&d.join("sp"))).unwrap();
    let slot = &f[4096 + 9 * 64..4096 + 10 * 64];
    let i64_at = |o: usize| i64::from_le_bytes(slot[o..o + 8].try_into().unwrap());
    let i32_at = |o: usize| i32::from_le_bytes(slot[o..o + 4].try_into().unwrap());
    assert_eq!(i64_at(0), -14, "100 / -7 truncates toward zero");
    assert_eq!(i64_at(8), i64::MIN, "i64::MIN / -1");
    assert_eq!(i32_at(16), -50);
    assert_eq!(i32_at(20), i32::MIN, "i32::MIN / -1");
    assert_eq!(u64::from_le_bytes(slot[24..32].try_into().unwrap()), 14);
    assert_eq!(i64_at(32), 2, "the remainder takes the dividend's sign");
}

/// A native operator that divides by zero halts the run as an operator panic.
// @spec NC-CORE-RT-077
#[test]
fn an_operator_dividing_by_zero_is_an_operator_trap() {
    struct DivZero;
    impl Operator for DivZero {
        fn info(&self) -> OpInfo {
            OpInfo { name: "div0", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF, owned_scratch_bytes: 1, algebra: Algebra::default() }
        }
        fn apply(&mut self, _c: &OpCtx, r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
            s.set_i64(0, r.primary_value / std::hint::black_box(r.secondary_value as i64));
            EMIT
        }
    }
    for part_batch in [(1usize, 4096usize), (1, 1)] {
        let mut zero = data(3, 3);
        zero.secondary_value = 0;
        let d = fresh("div0", &[data(1, 1), checkpoint(1), data(2, 2), zero, data(4, 4), eos()]);
        let e = run_in(&d, vec![Box::new(DivZero)], &Cfg { batch: part_batch.1, ..DEFAULT }).unwrap_err();
        assert_eq!((e.code, e.exit_code, e.violation, e.op_index, e.sequence_id), ("NC-E-OPERATOR-TRAP", 70, Some("panic"), Some(0), Some(3)));
        assert!(!file_b(&d.join("sp")).exists(), "no commit after the trap");
        assert!(read_records(&d.join("dlq.bin")).is_empty(), "no DLQ record");
    }
}

/// Source and sinks that count records in flight: returned by `pull` and not yet pushed to a sink.
struct Flight {
    pulled: Arc<std::sync::atomic::AtomicU64>,
    pushed: Arc<std::sync::atomic::AtomicU64>,
    max: Arc<std::sync::atomic::AtomicU64>,
}

impl Flight {
    fn new() -> Flight {
        Flight { pulled: Arc::default(), pushed: Arc::default(), max: Arc::default() }
    }
    fn clone_counters(&self) -> Flight {
        Flight { pulled: self.pulled.clone(), pushed: self.pushed.clone(), max: self.max.clone() }
    }
}

struct FlightSource {
    inner: FileSource,
    f: Flight,
}
impl Source for FlightSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        use std::sync::atomic::Ordering::SeqCst;
        let n = self.inner.pull(buf)? as u64;
        // `pushed` only grows, so reading it now over-counts what is held after this pull.
        let held = self.f.pulled.fetch_add(n, SeqCst) + n - self.f.pushed.load(SeqCst);
        self.f.max.fetch_max(held, SeqCst);
        Ok(n as usize)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.inner.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.inner.len_records()
    }
}

struct FlightSink {
    inner: FileSink,
    f: Flight,
    slow: bool,
}
impl Sink for FlightSink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        if self.slow && !recs.is_empty() {
            std::thread::sleep(std::time::Duration::from_micros(200));
        }
        self.inner.push(recs)?;
        self.f.pushed.fetch_add(recs.len() as u64, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.inner.sync()
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.inner.truncate(record_count)
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.inner.len_records()
    }
}

/// With `S` stages, ring capacity `R` and batch size `B`, at most `(S − 1) × R + S × B` records
/// are held at once, from the `pull` that returns a record until its egress or DLQ form is pushed
/// (every record of this stream is emitted or dead-lettered, so none is dropped or control).
// @spec NC-CORE-RT-082
#[test]
fn at_most_s_minus_1_rings_and_s_batches_of_records_are_in_flight() {
    let mut recs: Vec<WireRecord> = Vec::new();
    for s in 1..=6000u64 {
        let mut r = data(s, (s * 7 % SLOTS) as u32);
        if s % 5 == 0 {
            r.status_flag = 0xEE; // POISON_MARKED: the DLQ
        }
        recs.push(r);
    }
    for part in [&[3usize][..], &[2, 1][..], &[1, 1, 1][..]] {
        for batch in [1usize, 7, 4096] {
            for ring in [2usize, 1024] {
                let l = new_log();
                let d = fresh("in-flight", &recs);
                let f = Flight::new();
                let src = FlightSource { inner: FileSource::open(&d.join("in.bin")).unwrap(), f: f.clone_counters() };
                let ops = vec![op(0, Act::Pass, &l), op(1, Act::Pass, &l), op(2, Act::Emit, &l)];
                let n = part.len() as u64;
                let rep = Pipeline::builder()
                    .source(src)
                    .sink(FlightSink { inner: FileSink::open(&d.join("out.bin")).unwrap(), f: f.clone_counters(), slow: batch == 7 })
                    .dlq(FlightSink { inner: FileSink::open(&d.join("dlq.bin")).unwrap(), f: f.clone_counters(), slow: false })
                    .savepoint(d.join("sp"))
                    .operators(ops)
                    .partition(part)
                    .profile(profile::ACCOUNT)
                    .layout(layout::FRAUD_AUTH)
                    .slot_count(SLOTS)
                    .batch_size(batch)
                    .ring_capacity(ring)
                    .build()
                    .unwrap()
                    .run()
                    .unwrap();
                assert_eq!(rep.records_out + rep.records_dlq, 6000);
                let bound = (n - 1) * ring as u64 + n * batch as u64;
                let max = f.max.load(std::sync::atomic::Ordering::SeqCst);
                assert!(max <= bound, "{part:?} batch {batch} ring {ring}: {max} records held, bound {bound}");
            }
        }
    }
}

/// Every `pull` of stage 0 gets a buffer of exactly `batch_size` records, and comes only after
/// every record of the previous `pull` was handed to the stage's first operator (or dead-lettered
/// to its output).
// @spec NC-CORE-RT-084
#[test]
fn stage_0_pulls_batch_size_records_only_after_handing_on_the_previous_pull() {
    struct Pulls {
        inner: FileSource,
        pos: u64,
        seen: Log,
        bad: Arc<Mutex<Vec<String>>>,
        batch: usize,
        last: Vec<u64>,
    }
    impl Source for Pulls {
        fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
            if buf.len() != self.batch {
                self.bad.lock().unwrap().push(format!("buffer of {} records", buf.len()));
            }
            let seen: Vec<u64> = self.seen.lock().unwrap().iter().filter(|s| s.k == 0).map(|s| s.seq).collect();
            for want in &self.last {
                if !seen.contains(want) {
                    self.bad.lock().unwrap().push(format!("record {want} of the previous pull not handed on"));
                }
            }
            let n = self.inner.pull(buf)?;
            // Data records of this pull that are valid (sequence ids below 1000) reach operator 0.
            self.last = buf[..n].iter().filter(|r| r.status_flag == nc_core::nc_abi::status::NORMAL && r.sequence_id < 1000).map(|r| r.sequence_id).collect();
            self.pos += n as u64;
            Ok(n)
        }
        fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
            self.pos = record_index;
            self.inner.seek(record_index)
        }
        fn len_records(&self) -> Option<u64> {
            self.inner.len_records()
        }
    }
    let mut recs = Vec::new();
    for s in 1..=300u64 {
        recs.push(data(s, s as u32 % 64));
        if s % 41 == 0 {
            recs.push(checkpoint(s / 41));
        }
        if s % 13 == 0 {
            recs.push(data(1000 + s, 99_999)); // DOMAIN_OUT_OF_RANGE
        }
    }
    recs.push(eos());
    for part in [&[3usize][..], &[2, 1][..], &[1, 1, 1][..]] {
        for batch in [1usize, 7, 4096] {
            let l = new_log();
            let d = fresh("pulls", &recs);
            let bad = Arc::new(Mutex::new(Vec::new()));
            let src = Pulls { inner: FileSource::open(&d.join("in.bin")).unwrap(), pos: 0, seen: l.clone(), bad: bad.clone(), batch, last: Vec::new() };
            let ops = vec![op(0, Act::Pass, &l), op(1, Act::Pass, &l), op(2, Act::Emit, &l)];
            builder(&d, ops, &Cfg { partition: part, batch, ..DEFAULT }, src).build().unwrap().run().unwrap();
            assert!(bad.lock().unwrap().is_empty(), "{part:?} batch {batch}: {:?}", bad.lock().unwrap());
        }
    }
}
