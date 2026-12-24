//! A source's sidecar cursor (runtime-design §5): read once per barrier by stage 0, committed as
//! `slab_write_offset`, handed back to the source at restore after the sinks are truncated.
mod common;
use common::storage::{MemStorage, Recording};
use common::*;
use nc_core::nc_abi::{bytemuck, layout, profile, status, OpCtx, SavepointHeader, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::*;
use nc_core::NcError;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// One call the pipeline made on the source or a sink.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
    Seek(u64),
    /// `pull` with a buffer of `buf` records returned records `first .. first + n`.
    Pull { buf: usize, first: u64, n: usize },
    SidecarOffset(u64),
    RestoreSidecar(u64),
    Truncate(&'static str, u64),
    Push(&'static str, usize),
}

type Log = Arc<Mutex<Vec<Ev>>>;

/// A source over `recs` that logs every call. With `cut`, a `pull` returns no record after a
/// CHECKPOINT (NC-CORE-RT-074), and the sidecar cursor is `1000 + 17 × records returned`.
struct EventSource {
    recs: Vec<WireRecord>,
    pos: u64,
    cut: bool,
    log: Log,
    fail_restore: Option<NcError>,
}

fn sidecar_of(pos: u64) -> u64 {
    1000 + 17 * pos
}

impl Source for EventSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let first = self.pos;
        let mut n = 0;
        while n < buf.len() && (self.pos as usize) < self.recs.len() {
            buf[n] = self.recs[self.pos as usize];
            self.pos += 1;
            n += 1;
            if self.cut && buf[n - 1].status_flag == status::CHECKPOINT {
                break;
            }
        }
        self.log.lock().unwrap().push(Ev::Pull { buf: buf.len(), first, n });
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.log.lock().unwrap().push(Ev::Seek(record_index));
        self.pos = record_index;
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        Some(self.recs.len() as u64)
    }
    fn sidecar_offset(&self) -> u64 {
        let v = if self.cut { sidecar_of(self.pos) } else { 0 };
        self.log.lock().unwrap().push(Ev::SidecarOffset(v));
        v
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.log.lock().unwrap().push(Ev::RestoreSidecar(committed));
        match self.fail_restore.take() {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

/// A file sink that logs its pushes and truncations.
struct EventSink {
    inner: FileSink,
    name: &'static str,
    log: Log,
}

impl Sink for EventSink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        if !recs.is_empty() {
            self.log.lock().unwrap().push(Ev::Push(self.name, recs.len()));
        }
        self.inner.push(recs)
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.inner.sync()
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.log.lock().unwrap().push(Ev::Truncate(self.name, record_count));
        self.inner.truncate(record_count)
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.inner.len_records()
    }
}

/// Operator `k` adds 1 to its `u64` at slot bytes `8k..8k+7`; the last of `n` emits.
struct Add {
    k: u32,
    n: u32,
}

impl Operator for Add {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "sidecar.add",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: 0xFFu64 << (8 * self.k),
            owned_scratch_bytes: 1 << self.k,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _c: &OpCtx, _r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
        let off = 8 * self.k as usize;
        s.set_u64(off, s.get_u64(off) + 1);
        if self.k + 1 == self.n {
            EMIT
        } else {
            PASS
        }
    }
}

fn chain() -> Vec<Box<dyn Operator>> {
    (0..3).map(|k| Box::new(Add { k, n: 3 }) as Box<dyn Operator>).collect()
}

struct Run<'a> {
    partition: &'a [usize],
    batch: usize,
    ring: usize,
    stop_at: Option<u64>,
}

const ONE: Run = Run { partition: &[3], batch: 4096, ring: 1024, stop_at: None };

fn source(recs: &[WireRecord], cut: bool, log: &Log) -> EventSource {
    EventSource { recs: recs.to_vec(), pos: 0, cut, log: log.clone(), fail_restore: None }
}

fn run(d: &Path, src: EventSource, r: &Run, log: &Log) -> Result<RunReport, NcError> {
    let sink = |name, file: &str| EventSink { inner: FileSink::open_lazy(&d.join(file)).unwrap(), name, log: log.clone() };
    let mut b = Pipeline::builder()
        .source(src)
        .sink(sink("egress", "out.bin"))
        .dlq(sink("dlq", "dlq.bin"))
        .savepoint(d.join("sp"))
        .operators(chain())
        .partition(r.partition)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .batch_size(r.batch)
        .ring_capacity(r.ring);
    if let Some(e) = r.stop_at {
        b = b.stop_at_epoch(e);
    }
    b.build().and_then(Pipeline::run)
}

/// Three epochs with an out-of-order CHECKPOINT (`BARRIER_REGRESSION`) and a malformed one
/// (`MALFORMED_CONTROL`) between them, then END_OF_STREAM.
fn stream() -> Vec<WireRecord> {
    let mut malformed = checkpoint(2);
    malformed.domain_id = 5;
    vec![
        data(1, 1),
        data(2, 2),
        checkpoint(1),
        data(3, 3),
        checkpoint(1),
        data(4, 1),
        malformed,
        data(5, 70),
        checkpoint(2),
        data(6, 2),
        data(7, 2),
        checkpoint(3),
        data(8, 9),
        eos(),
    ]
}

/// Indexes of the valid CHECKPOINTs of `stream()`.
const VALID: [u64; 3] = [2, 8, 11];

const PARTITIONS: [&[usize]; 3] = [&[3], &[2, 1], &[1, 1, 1]];

fn new_log() -> Log {
    Arc::new(Mutex::new(Vec::new()))
}

/// A source that implements only `pull`, `seek` and `len_records` keeps the defaults.
// @spec NC-CORE-RT-069
#[test]
fn a_source_implementing_only_pull_seek_and_len_keeps_the_default_sidecar_methods() {
    struct Plain;
    impl Source for Plain {
        fn pull(&mut self, _buf: &mut [WireRecord]) -> Result<usize, NcError> {
            Ok(0)
        }
        fn seek(&mut self, _record_index: u64) -> Result<(), NcError> {
            Ok(())
        }
        fn len_records(&self) -> Option<u64> {
            Some(0)
        }
    }
    let mut p = Plain;
    assert_eq!(p.sidecar_offset(), 0);
    assert!(p.restore_sidecar(12345).is_ok());
    let mut f = FileSource::open(&{
        let d = tmpdir("plain");
        write_records(&d.join("in.bin"), &[eos()]);
        d.join("in.bin")
    })
    .unwrap();
    assert_eq!(f.sidecar_offset(), 0);
    assert!(f.restore_sidecar(7).is_ok());
}

/// Stage 0 calls `sidecar_offset` exactly once for each valid CHECKPOINT it takes from the source,
/// after the `pull` that returned it and before the next `pull`, and never for an invalid one.
// @spec NC-CORE-RT-064
#[test]
fn stage_0_reads_the_sidecar_cursor_once_per_valid_checkpoint_before_the_next_pull() {
    for partition in PARTITIONS {
        for batch in [1, 7, 4096] {
            for cut in [false, true] {
                let cell = format!("{partition:?} batch {batch} cut {cut}");
                let (d, log) = (tmpdir("cursor-once"), new_log());
                let rep = run(&d, source(&stream(), cut, &log), &Run { partition, batch, ring: 2, stop_at: None }, &log).unwrap();
                assert_eq!((rep.epochs_committed, rep.records_dlq), (3, 2), "{cell}");
                let mut pending: Vec<u64> = Vec::new();
                let mut reads = 0;
                for ev in log.lock().unwrap().iter() {
                    match ev {
                        Ev::Pull { first, n, .. } => {
                            assert!(pending.is_empty(), "{cell}: a pull before the cursor of CHECKPOINT {pending:?} was read");
                            pending.extend(VALID.iter().filter(|&&i| i >= *first && i < first + *n as u64));
                        }
                        Ev::SidecarOffset(_) => {
                            assert!(!pending.is_empty(), "{cell}: a cursor read without a valid CHECKPOINT");
                            pending.remove(0);
                            reads += 1;
                        }
                        _ => {}
                    }
                }
                assert!(pending.is_empty() && reads == 3, "{cell}: {reads} cursor reads");
            }
        }
    }
}

/// The committer writes the value `sidecar_offset` returned for a CHECKPOINT into that commit's
/// header, under every partition, batch size and ring capacity.
// @spec NC-CORE-RT-065, NC-CORE-STATE-057, NC-CORE-RT-022
#[test]
fn each_commit_carries_the_sidecar_cursor_read_for_its_barrier() {
    for partition in PARTITIONS {
        for batch in [1, 7, 4096] {
            for ring in [2, 1024] {
                let cell = format!("{partition:?} batch {batch} ring {ring}");
                let (d, log) = (tmpdir("cursor-commit"), new_log());
                run(&d, source(&stream(), true, &log), &Run { partition, batch, ring, stop_at: Some(1) }, &log).unwrap();
                let sp = d.join("sp");
                assert_eq!(read_header(&file_a(&sp)).slab_write_offset, sidecar_of(VALID[0] + 1), "{cell}: epoch 1");
                run(&d, source(&stream(), true, &log), &Run { partition, batch, ring, stop_at: None }, &log).unwrap();
                let (a, b) = (read_header(&file_a(&sp)), read_header(&file_b(&sp)));
                assert_eq!((a.epoch_id, a.slab_write_offset), (3, sidecar_of(VALID[2] + 1)), "{cell}: epoch 3");
                assert_eq!((b.epoch_id, b.slab_write_offset), (2, sidecar_of(VALID[1] + 1)), "{cell}: epoch 2");
                nc_core::savepoint::verify(&file_a(&sp)).unwrap();
            }
        }
    }
}

/// A source that keeps the default `sidecar_offset` commits `slab_write_offset = 0` in every
/// header, creation and in-place commits alike.
// @spec NC-CORE-STATE-056
#[test]
fn a_source_without_a_sidecar_commits_a_zero_cursor() {
    for partition in PARTITIONS {
        let d = tmpdir("cursor-zero");
        write_records(&d.join("in.bin"), &stream());
        for stop in [Some(1), Some(2), None] {
            let mut b = Pipeline::builder()
                .source(FileSource::open(&d.join("in.bin")).unwrap())
                .sink(FileSink::open(&d.join("out.bin")).unwrap())
                .dlq(FileSink::open(&d.join("dlq.bin")).unwrap())
                .savepoint(d.join("sp"))
                .operators(chain())
                .partition(partition)
                .profile(profile::ACCOUNT)
                .layout(layout::FRAUD_AUTH)
                .slot_count(SLOTS);
            if let Some(e) = stop {
                b = b.stop_at_epoch(e);
            }
            b.build().unwrap().run().unwrap();
            for f in [file_a(&d.join("sp")), file_b(&d.join("sp"))].iter().filter(|f| f.exists()) {
                let bytes = std::fs::read(f).unwrap();
                assert_eq!(&bytes[104..112], &[0u8; 8], "{partition:?} stop {stop:?}: {}", f.display());
            }
        }
    }
}

/// The events of `log` up to the first `pull` that stage 0 makes to process records (the barrier
/// re-read of a restore is a `pull` with a one-record buffer).
fn before_processing(log: &[Ev], batch: usize) -> Vec<Ev> {
    log.iter().take_while(|e| !matches!(e, Ev::Pull { buf, .. } if *buf == batch)).cloned().collect()
}

/// Restore calls `restore_sidecar` exactly once, after the sinks are truncated and before stage 0
/// pulls its first record, with the selected header's `slab_write_offset` (`0` on a fresh start).
// @spec NC-CORE-RT-066, NC-CORE-RT-067
#[test]
fn restore_hands_the_selected_cursor_back_once_after_truncating_the_sinks() {
    for partition in PARTITIONS {
        let (d, log) = (tmpdir("restore-sidecar"), new_log());
        run(&d, source(&stream(), true, &log), &Run { partition, stop_at: Some(2), ..ONE }, &log).unwrap();
        let fresh = log.lock().unwrap().clone();
        assert_eq!(before_processing(&fresh, 4096), [Ev::Seek(0), Ev::Truncate("egress", 0), Ev::Truncate("dlq", 0), Ev::RestoreSidecar(0)], "{partition:?}: fresh start");
        assert_eq!(fresh.iter().filter(|e| matches!(e, Ev::RestoreSidecar(_))).count(), 1);

        let h = read_header(&file_b(&d.join("sp")));
        assert_eq!(h.epoch_id, 2);
        assert_eq!(read_header(&file_a(&d.join("sp"))).epoch_id, 1);
        let log = new_log();
        run(&d, source(&stream(), true, &log), &Run { partition, ..ONE }, &log).unwrap();
        let restored = log.lock().unwrap().clone();
        let off = h.ingress_record_offset;
        assert_eq!(
            before_processing(&restored, 4096),
            [
                Ev::Seek(off - 1),
                Ev::Pull { buf: 1, first: off - 1, n: 1 },
                Ev::Seek(off),
                Ev::Truncate("egress", h.egress_record_offset),
                Ev::Truncate("dlq", h.dlq_record_offset),
                Ev::RestoreSidecar(sidecar_of(VALID[1] + 1)),
            ],
            "{partition:?}: restore of epoch 2"
        );
        assert_eq!(h.slab_write_offset, sidecar_of(VALID[1] + 1));
        assert_eq!(restored.iter().filter(|e| matches!(e, Ev::RestoreSidecar(_))).count(), 1);
    }
}

/// After a savepoint is selected: the ingress check, the sink truncation, `restore_sidecar`, then
/// the `--stop-at-epoch E <= restored epoch` check; a failure of an earlier step skips the later ones.
// @spec NC-CORE-RT-075
#[test]
fn restore_runs_ingress_check_truncation_sidecar_then_the_stop_at_epoch_check() {
    let (d, log) = (tmpdir("restore-order"), new_log());
    run(&d, source(&stream(), true, &log), &Run { stop_at: Some(2), ..ONE }, &log).unwrap();
    let h = read_header(&file_b(&d.join("sp")));
    // --stop-at-epoch 2 <= restored epoch 2: rejected only after restore_sidecar.
    let log = new_log();
    let e = run(&d, source(&stream(), true, &log), &Run { stop_at: Some(2), ..ONE }, &log).unwrap_err();
    assert_eq!((e.code, e.exit_code), ("NC-E-USAGE", 64));
    let evs = log.lock().unwrap().clone();
    let tail: Vec<Ev> = evs[3..].to_vec();
    assert_eq!(tail, [Ev::Truncate("egress", h.egress_record_offset), Ev::Truncate("dlq", h.dlq_record_offset), Ev::RestoreSidecar(h.slab_write_offset)], "{evs:?}");
    // The ingress check fails: nothing is truncated and the sidecar is not restored.
    let mut other = stream();
    other[VALID[1] as usize].sequence_id = 9;
    let log = new_log();
    let e = run(&d, source(&other, true, &log), &ONE, &log).unwrap_err();
    assert_eq!(e.code, "NC-E-INPUT-MISMATCH");
    assert!(log.lock().unwrap().iter().all(|e| matches!(e, Ev::Seek(_) | Ev::Pull { .. })), "{:?}", log.lock().unwrap());
    // A short sink fails the truncation step: no sink is cut and the sidecar is not restored.
    std::fs::write(d.join("out.bin"), b"").unwrap();
    let log = new_log();
    let e = run(&d, source(&stream(), true, &log), &ONE, &log).unwrap_err();
    assert_eq!(e.code, "NC-E-SINK-SHORT");
    assert!(log.lock().unwrap().iter().all(|e| matches!(e, Ev::Seek(_) | Ev::Pull { .. })), "{:?}", log.lock().unwrap());
}

/// An error from `restore_sidecar` is the run's error: no record is processed and nothing is
/// committed; it is reported after every restore error and before the `--stop-at-epoch` check.
// @spec NC-CORE-RT-068, NC-CORE-RT-043
#[test]
fn a_restore_sidecar_error_fails_the_run_before_any_record() {
    for restored in [false, true] {
        for stop_at in [None, Some(1)] {
            let what = format!("restored {restored}, stop_at {stop_at:?}");
            let (d, log) = (tmpdir("sidecar-error"), new_log());
            if restored {
                run(&d, source(&stream(), true, &log), &Run { stop_at: Some(1), ..ONE }, &log).unwrap();
            }
            let sp_before: Vec<Option<Vec<u8>>> = [file_a(&d.join("sp")), file_b(&d.join("sp"))].iter().map(|f| std::fs::read(f).ok()).collect();
            let log = new_log();
            let mut src = source(&stream(), true, &log);
            src.fail_restore = Some(NcError::new("NC-E-IO", "slab.bin: injected"));
            let e = run(&d, src, &Run { stop_at, ..ONE }, &log).unwrap_err();
            assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74), "{what}");
            assert!(e.detail.contains("slab.bin: injected"), "{what}: {}", e.detail);
            let evs = log.lock().unwrap().clone();
            let at = evs.iter().position(|e| matches!(e, Ev::RestoreSidecar(_))).unwrap();
            assert!(evs[at + 1..].is_empty(), "{what}: nothing after restore_sidecar: {evs:?}");
            let sp_after: Vec<Option<Vec<u8>>> = [file_a(&d.join("sp")), file_b(&d.join("sp"))].iter().map(|f| std::fs::read(f).ok()).collect();
            assert!(sp_after == sp_before, "{what}: no commit");
        }
    }
}

/// Restore touches no sink and no sidecar before an image is selected or a fresh start decided:
/// a restore that fails before that leaves the sinks' bytes as they were.
// @spec NC-CORE-STATE-076
#[test]
fn a_restore_failing_before_selection_leaves_the_sinks_and_sidecar_untouched() {
    let setups: [(&str, &str, fn(&Path)); 4] = [
        ("no valid image", "NC-E-SAVEPOINT-INVALID", |sp| {
            let mut a = std::fs::read(file_a(sp)).unwrap();
            a[4096 + 64] ^= 1;
            std::fs::write(file_a(sp), &a).unwrap();
            std::fs::write(file_b(sp), b"short").unwrap();
        }),
        ("equal epochs", "NC-E-INVARIANT", |sp| {
            std::fs::copy(file_a(sp), file_b(sp)).unwrap();
        }),
        ("other slot count", "NC-E-SAVEPOINT-CONFIG", |sp| {
            std::fs::remove_file(file_b(sp)).unwrap();
            let image = nc_core::savepoint::image(&nc_core::state::StateTable::new(100), profile::ACCOUNT, &header(1, 3, 2, 0));
            std::fs::write(file_a(sp), image).unwrap();
        }),
        ("unreadable image", "NC-E-IO", |sp| {
            std::fs::remove_file(file_a(sp)).unwrap();
            std::fs::create_dir(file_a(sp)).unwrap();
        }),
    ];
    for (what, code, spoil) in setups {
        let (d, log) = (tmpdir("untouched"), new_log());
        run(&d, source(&stream(), true, &log), &Run { stop_at: Some(2), ..ONE }, &log).unwrap();
        std::fs::write(d.join("out.bin"), vec![7u8; 128 * 9]).unwrap();
        std::fs::write(d.join("dlq.bin"), vec![9u8; 128 * 4]).unwrap();
        spoil(&d.join("sp"));
        let log = new_log();
        let e = run(&d, source(&stream(), true, &log), &ONE, &log).unwrap_err();
        assert_eq!(e.code, code, "{what}: {e}");
        assert!(log.lock().unwrap().is_empty(), "{what}: {:?}", log.lock().unwrap());
        assert_eq!(std::fs::read(d.join("out.bin")).unwrap(), vec![7u8; 128 * 9], "{what}");
        assert_eq!(std::fs::read(d.join("dlq.bin")).unwrap(), vec![9u8; 128 * 4], "{what}");
    }
    // A storage error of the restore (NC-CORE-STATE-074) leaves them untouched as well.
    let (d, log) = (tmpdir("untouched-io"), new_log());
    std::fs::write(d.join("out.bin"), vec![7u8; 128 * 2]).unwrap();
    let (rec, ctl) = Recording::new(MemStorage::default());
    ctl.lock().unwrap().fail_at = Some((0, ErrorKind::PermissionDenied));
    let e = Pipeline::builder()
        .source(source(&stream(), true, &log))
        .sink(EventSink { inner: FileSink::open_lazy(&d.join("out.bin")).unwrap(), name: "egress", log: log.clone() })
        .dlq(EventSink { inner: FileSink::open_lazy(&d.join("dlq.bin")).unwrap(), name: "dlq", log: log.clone() })
        .savepoint(d.join("sp"))
        .storage(rec)
        .operators(chain())
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .build()
        .and_then(Pipeline::run)
        .unwrap_err();
    assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74));
    assert!(log.lock().unwrap().is_empty(), "{:?}", log.lock().unwrap());
    assert_eq!(std::fs::read(d.join("out.bin")).unwrap(), vec![7u8; 128 * 2]);
    assert!(!d.join("dlq.bin").exists());
}

/// The valid image `file` with its header changed by `f` and resealed; no slot byte changes.
fn reheader(file: &Path, f: impl FnOnce(&mut SavepointHeader)) {
    let mut b = std::fs::read(file).unwrap();
    let mut h: SavepointHeader = bytemuck::pod_read_unaligned(&b[..128]);
    f(&mut h);
    b[..128].copy_from_slice(bytemuck::bytes_of(&h));
    let crc = oracle_crc32(&b[..124]);
    b[124..128].copy_from_slice(&crc.to_le_bytes());
    let read = nc_core::savepoint::validate_bytes(&b).expect("a changed header under a new CRC is a valid image");
    assert_eq!((read.epoch_id, read.ingress_record_offset), (h.epoch_id, h.ingress_record_offset));
    std::fs::write(file, b).unwrap();
}

/// A run directory whose only image is that of epoch 2 of `stream()`.
fn only_epoch_2(name: &str) -> PathBuf {
    let (d, log) = (tmpdir(name), new_log());
    run(&d, source(&stream(), true, &log), &Run { stop_at: Some(2), ..ONE }, &log).unwrap();
    std::fs::remove_file(file_a(&d.join("sp"))).unwrap();
    assert_eq!(read_header(&file_b(&d.join("sp"))).epoch_id, 2);
    d
}

/// A run refuses an image of epoch 0 with one error, whatever else its header holds, and leaves the
/// sinks and the sidecar as they were.
// @spec NC-CORE-STATE-097, NC-CORE-RT-075
#[test]
fn a_run_refuses_every_image_of_epoch_0_before_it_touches_a_sink_or_the_sidecar() {
    fn set(h: &mut SavepointHeader, [ingress, egress, dlq, slab]: [u64; 4]) {
        h.ingress_record_offset = ingress;
        h.egress_record_offset = egress;
        h.dlq_record_offset = dlq;
        h.slab_write_offset = slab;
    }
    let after = VALID[1] + 1;
    let cases: [(&str, fn(&mut SavepointHeader)); 10] = [
        ("the offsets of epoch 2", |_| {}),
        ("a later ingress offset", |h| h.ingress_record_offset += 1),
        ("the offset after a CHECKPOINT of sequence_id 0", |h| h.ingress_record_offset += 2),
        ("every offset 0, the slots of epoch 2", |h| set(h, [0; 4])),
        ("every offset and the time 0", |h| {
            set(h, [0; 4]);
            h.barrier_timestamp_ns = 0;
        }),
        ("only a slab offset", |h| set(h, [0, 0, 0, 4096])),
        ("only an egress offset", |h| set(h, [0, 1, 0, 0])),
        ("only a DLQ offset", |h| set(h, [0, 0, 1, 0])),
        ("an egress offset above the sink's length", |h| set(h, [0, 1000, 0, 0])),
        ("an ingress offset past the end", |h| h.ingress_record_offset = 1000),
    ];
    // Record `after + 1` is a CHECKPOINT that every run dead-letters.
    let mut recs = stream();
    recs[after as usize + 1] = checkpoint(0);
    let mut wrong = vec![];
    for (what, change) in cases {
        for sinks_exist in [true, false] {
            let d = only_epoch_2("epoch-0");
            reheader(&file_b(&d.join("sp")), |h| {
                h.epoch_id = 0;
                change(h);
            });
            let files = [d.join("out.bin"), d.join("dlq.bin"), file_b(&d.join("sp"))];
            for f in &files[..2] {
                if sinks_exist {
                    std::fs::write(f, vec![7u8; 128 * 9]).unwrap();
                } else {
                    std::fs::remove_file(f).unwrap();
                }
            }
            let read = || files.each_ref().map(|f| std::fs::read(f).ok());
            let (before, log) = (read(), new_log());
            let got = run(&d, source(&recs, true, &log), &ONE, &log).map(|r| r.stop).map_err(|e| (e.code, e.exit_code));
            let touched: Vec<Ev> = log.lock().unwrap().iter().filter(|e| matches!(e, Ev::Truncate(..) | Ev::Push(..) | Ev::RestoreSidecar(_))).cloned().collect();
            if got != Err(("NC-E-INPUT-MISMATCH", 65)) || !touched.is_empty() || read() != before {
                wrong.push(format!("{what}, sinks exist {sinks_exist}: {got:?}, files unchanged {}, calls {touched:?}", read() == before));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of 20 cases: {wrong:#?}", wrong.len());
}

/// The checks before the ingress check name the error of an image of epoch 0 that they reject, and an
/// image of epoch 0 beside a valid one of a later epoch is not selected.
// @spec NC-CORE-STATE-033, NC-CORE-STATE-034
#[test]
fn selection_and_config_compare_come_before_the_refusal_of_epoch_0() {
    let log = new_log();
    let d = only_epoch_2("epoch-0-twice");
    let (a, b) = (file_a(&d.join("sp")), file_b(&d.join("sp")));
    reheader(&b, |h| h.epoch_id = 0);
    std::fs::copy(&b, &a).unwrap();
    let e = run(&d, source(&stream(), true, &log), &ONE, &log).unwrap_err();
    assert_eq!((e.code, e.exit_code), ("NC-E-INVARIANT", 70), "two images of epoch 0");
    std::fs::remove_file(&a).unwrap();
    reheader(&b, |h| h.profile_id = profile::ENTITY);
    let e = run(&d, source(&stream(), true, &log), &ONE, &log).unwrap_err();
    assert_eq!((e.code, e.exit_code), ("NC-E-SAVEPOINT-CONFIG", 78), "epoch 0 and another profile");

    let d = tmpdir("epoch-0-beside");
    run(&d, source(&stream(), true, &log), &Run { stop_at: Some(2), ..ONE }, &log).unwrap();
    reheader(&file_a(&d.join("sp")), |h| h.epoch_id = 0);
    let log = new_log();
    let r = run(&d, source(&stream(), true, &log), &ONE, &log).unwrap();
    assert_eq!((r.stop, r.last_epoch), (StopReason::EndOfStream, 3));
    assert_eq!(log.lock().unwrap()[0], Ev::Seek(VALID[1]), "the run resumed from epoch 2");
}

/// A host starts a stream from slots it prepared: an image of epoch 5 at ingress offset 1, and the
/// CHECKPOINT of epoch 5 at the head of the ingress.
// @spec NC-CORE-STATE-035, NC-CORE-STATE-036
#[test]
fn prepared_state_starts_a_stream_whose_first_record_is_its_checkpoint() {
    let (d, log) = (tmpdir("prepared"), new_log());
    let state = nc_core::state::StateTable::new(SLOTS);
    let mut slot = [0u8; 64];
    slot[0] = 100;
    state.write_slot(1, &slot);
    std::fs::write(file_a(&d.join("sp")), nc_core::savepoint::image(&state, profile::ACCOUNT, &header(5, 1, 0, 0))).unwrap();
    let recs = [checkpoint(5), data(1, 1), data(2, 1), checkpoint(6), eos()];
    let r = run(&d, source(&recs, false, &log), &ONE, &log).unwrap();
    assert_eq!((r.records_in, r.records_dlq, r.last_epoch, r.stop), (4, 0, 6, StopReason::EndOfStream));
    let out: Vec<u64> = read_records(&d.join("out.bin")).iter().map(|r| r.sequence_id).collect();
    assert_eq!(out, [1, 2]);
    assert_eq!(std::fs::read(file_b(&d.join("sp"))).unwrap()[4096 + 64], 102, "two records on the prepared 100");
}
