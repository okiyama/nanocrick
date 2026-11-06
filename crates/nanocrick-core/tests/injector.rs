mod common;
use common::*;
use nc_core::cadence::{BarrierInjector, Clock, CommitWindow, InjectorConfig};
use nc_core::nc_abi::{bytemuck, layout, status, SavepointHeader, WireRecord};
use nc_core::pipeline::{FileSink, FileSource};
use nc_core::restore::check_ingress;
use nc_core::savepoint::{file_size, Store};
use nc_core::state::StateTable;
use nc_core::validate::{validate, ValidationCtx};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

const SLOTS: u64 = 3000;
const BUDGET: u64 = 1_000_000_000; // bytes per day
const NS_PER_DAY: u128 = 86_400 * 1_000_000_000;

/// A clock the test sets by hand.
#[derive(Clone)]
struct TestClock(Arc<AtomicU64>);

impl TestClock {
    fn at(ns: u64) -> TestClock {
        TestClock(Arc::new(AtomicU64::new(ns)))
    }
    fn set(&self, ns: u64) {
        self.0.store(ns, Ordering::SeqCst)
    }
}

impl Clock for TestClock {
    fn now_ns(&mut self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// `min_interval` in ns for a mean commit size of `bytes` under `BUDGET`.
fn min_interval(bytes: u64) -> u64 {
    (bytes as u128 * NS_PER_DAY / BUDGET as u128) as u64
}

fn config(period_ns: u64, next_epoch: u64) -> InjectorConfig {
    InjectorConfig { slot_count: SLOTS, write_budget_bytes_per_day: BUDGET, period_ns, next_epoch }
}

/// The window starts as 16 full-size commits, its mean truncates, and each reported commit
/// replaces the oldest entry.
// @spec NC-CORE-STATE-052
#[test]
fn budget_window_starts_full_and_rolls_over_16_commits() {
    let full = file_size(SLOTS);
    assert_eq!(full, 200_704);
    let mut w = CommitWindow::new(SLOTS);
    assert_eq!(w.expected_commit_bytes(), full);
    assert_eq!(w.min_interval_ns(BUDGET), min_interval(full));
    for _ in 0..8 {
        w.record(8192);
    }
    assert_eq!(w.expected_commit_bytes(), (8 * full + 8 * 8192) / 16);
    for _ in 0..7 {
        w.record(8192);
    }
    w.record(8193);
    assert_eq!(w.expected_commit_bytes(), 8192, "15 x 8192 + 8193 over 16 truncates");
    w.record(8192 + 16 * 4096);
    assert_eq!(w.expected_commit_bytes(), 8192 + 4096, "the 17th commit replaces the oldest");
    assert_eq!(w.min_interval_ns(BUDGET), min_interval(8192 + 4096));
    // 128-bit arithmetic: a 2^32-slot file under a 1-byte budget saturates instead of wrapping.
    let huge = CommitWindow::new(1 << 32);
    assert_eq!(huge.min_interval_ns(1), u64::MAX);
}

/// A barrier is due only once `max(period, min_interval)` has elapsed since the previous
/// injection (or creation), and the bytes of reported commits move `min_interval`.
// @spec NC-CORE-STATE-052
#[test]
fn barriers_are_injected_no_sooner_than_the_budget_allows() {
    let dir = tmpdir("injector-timing");
    let t0 = 5_000;
    let clock = TestClock::at(t0);
    let mut inj = BarrierInjector::new(FileSink::open(&dir.join("log")).unwrap(), clock.clone(), config(0, 1));
    let m = min_interval(file_size(SLOTS));
    assert_eq!(inj.min_interval_ns(), m);
    clock.set(t0 + m - 1);
    assert_eq!(inj.poll().unwrap(), None);
    clock.set(t0 + m);
    assert_eq!(inj.poll().unwrap(), Some(1));
    assert_eq!(inj.poll().unwrap(), None, "the interval restarts at the injection");
    // Sixteen small commits shrink the interval to their mean.
    for _ in 0..16 {
        inj.record_commit(3 * 4096);
    }
    let small = min_interval(3 * 4096);
    assert_eq!(inj.min_interval_ns(), small);
    clock.set(t0 + m + small - 1);
    assert_eq!(inj.poll().unwrap(), None);
    clock.set(t0 + m + small);
    assert_eq!(inj.poll().unwrap(), Some(2));

    // A configured period longer than min_interval governs.
    let clock = TestClock::at(0);
    let period = min_interval(file_size(SLOTS)) * 3;
    let mut inj = BarrierInjector::new(FileSink::open(&dir.join("log2")).unwrap(), clock.clone(), config(period, 7));
    clock.set(period - 1);
    assert_eq!(inj.poll().unwrap(), None);
    clock.set(period);
    assert_eq!(inj.poll().unwrap(), Some(7));
    assert_eq!(read_records(&dir.join("log2")).len(), 1);
}

/// Each injected CHECKPOINT lands in the ingress log after the records already appended, with
/// the next epoch as `sequence_id` and the last appended record's `timestamp_ns`; it passes
/// host validation, and restore accepts it as the barrier before `ingress_record_offset`.
// @spec NC-CORE-STATE-040
#[test]
fn injected_checkpoints_are_recorded_in_the_ingress_log() {
    let dir = tmpdir("injector-log");
    let log = dir.join("ingress.bin");
    let clock = TestClock::at(0);
    let m = min_interval(file_size(SLOTS));
    let mut inj = BarrierInjector::new(FileSink::open(&log).unwrap(), clock.clone(), config(0, 5));
    clock.set(m);
    assert_eq!(inj.poll().unwrap(), Some(5), "nothing appended yet");
    let (d1, d2) = (data(100, 3), data(101, 4));
    inj.append(&[d1, d2]).unwrap();
    clock.set(2 * m);
    assert_eq!(inj.poll().unwrap(), Some(6));
    inj.append(&[data(102, 5)]).unwrap();
    inj.sync().unwrap();

    let recs = read_records(&log);
    assert_eq!(recs.len(), 5);
    let mut cp: WireRecord = bytemuck::Zeroable::zeroed();
    cp.status_flag = status::CHECKPOINT;
    cp.sequence_id = 5;
    assert_eq!(recs[0], cp, "first barrier: timestamp 0, every other field zero, no CRC");
    cp.sequence_id = 6;
    cp.timestamp_ns = d2.timestamp_ns;
    assert_eq!((recs[1], recs[2], recs[3]), (d1, d2, cp));
    assert_eq!(recs[4], data(102, 5));
    let ctx = ValidationCtx { layout_id: layout::FRAUD_AUTH, slot_count: SLOTS, last_committed_epoch: 5 };
    assert_eq!(validate(&recs[3], &ctx), Ok(()));

    // Restore at epoch 6 names the injected barrier at index ingress_record_offset - 1 = 3.
    let mut h: SavepointHeader = bytemuck::Zeroable::zeroed();
    h.epoch_id = 6;
    h.ingress_record_offset = 4;
    let mut src = FileSource::open(&log).unwrap();
    assert_eq!(check_ingress(&mut src, Some(&h)).unwrap(), 4);
}

/// The bytes a commit reports to the window follow state-design §8: a creation commit writes the
/// full file, an in-place commit `4096 * (slot pages + trailer pages + 1)`.
// @spec NC-CORE-STATE-052
#[test]
fn commit_stats_report_the_bytes_of_a_commit() {
    let dir = tmpdir("injector-bytes");
    let base = dir.join("sp");
    let state = StateTable::new(SLOTS);
    let (mut store, _) = Store::open(&base, &expect(SLOTS), &state).unwrap();
    let created = store.commit(&state, &header(1, 1, 0, 0)).unwrap();
    assert_eq!(created.bytes(), file_size(SLOTS));
    store.commit(&state, &header(2, 2, 0, 0)).unwrap();
    let mut bm = nc_core::state::DirtyBitmap::new(SLOTS);
    bm.mark(70);
    store.merge_barrier(std::slice::from_mut(&mut bm));
    let in_place = store.commit(&state, &header(3, 3, 0, 0)).unwrap();
    assert_eq!(in_place.bytes(), 4096 * 3);
}
