//! Steady-state allocation count (own test binary: it installs a counting global allocator that
//! counts the allocations of pipeline stage threads, and holds a single `#[test]`).
mod common;
use common::*;
use nc_core::nc_abi::{layout, profile, OpCtx, WireRecord};
use nc_core::pipeline::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

struct Counting;
/// Heap allocations (including reallocations) made by pipeline stage threads.
static ALLOCS: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// Set on a thread once it has run an operator: every stage thread runs at least one, and the
    /// test harness's own threads (which report slow tests) never do.
    static STAGE: Cell<bool> = const { Cell::new(false) };
}

fn count() {
    if STAGE.try_with(Cell::get).unwrap_or(false) {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
    }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        count();
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static A: Counting = Counting;

/// Records before the measured window: pipeline warm-up (buffers reach their working size).
const WARM: u64 = 20_000;
/// Records inside the measured window (`Characteristic C2`: 10^6 records after warm-up).
const WINDOW: u64 = 1_000_000;
/// Records after the window, so every stage is still in steady state when the last operator
/// reaches the window's end (more than every batch and ring buffer of every stage can hold).
const TAIL: u64 = 20_000;
const SLOTS: u64 = 3000;

/// `ALLOCS` when the last operator reaches the first and last record of the window.
static AT_START: AtomicU64 = AtomicU64::new(u64::MAX);
static AT_END: AtomicU64 = AtomicU64::new(u64::MAX);

/// A three-operator chain shaped like the fraud chain: operator `k` updates its own 8-byte field
/// and risk flag (disjoint slot bytes), and the last one emits every third record and reads the
/// allocation counter at the window's edges.
struct Op(u32);
impl Operator for Op {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "alloc.op",
            abi_version: 1,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: (0xFFu64 << (8 * self.0)) | (1u64 << (32 + self.0)),
            owned_scratch_bytes: 1 << self.0,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _c: &OpCtx, r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
        STAGE.with(|t| t.set(true));
        let a = s.account();
        let k = self.0 as usize;
        match k {
            0 => a.set_total_spend_cents(a.total_spend_cents().wrapping_add(r.primary_value)),
            1 => a.set_tx_count(a.tx_count().wrapping_add(1)),
            _ => a.set_last_timestamp_ns(r.timestamp_ns),
        }
        a.set_risk_flag(k, (r.sequence_id & 1) as u8);
        r.op_scratch[k] = 1;
        if k < 2 {
            return PASS;
        }
        if r.sequence_id == WARM + 1 {
            AT_START.store(ALLOCS.load(Ordering::SeqCst), Ordering::SeqCst);
        }
        if r.sequence_id == WARM + WINDOW {
            AT_END.store(ALLOCS.load(Ordering::SeqCst), Ordering::SeqCst);
        }
        if r.sequence_id % 3 == 0 { EMIT } else { PASS }
    }
}

/// Writes `WARM + WINDOW + TAIL` data records (sequence ids from 1), one CHECKPOINT and
/// END_OF_STREAM, streaming so the ingress is never held in memory.
fn write_ingress(path: &Path) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    for i in 1..=WARM + WINDOW + TAIL {
        f.write_all(nc_core::nc_abi::bytemuck::bytes_of(&data(i, (i * 7 % SLOTS) as u32))).unwrap();
    }
    for r in [checkpoint(1), eos()] {
        f.write_all(nc_core::nc_abi::bytemuck::bytes_of(&r)).unwrap();
    }
    f.flush().unwrap();
}

/// Allocations made by the stage threads while the last operator processes the `WINDOW` records.
fn window_allocs(ingress: &Path, partition: &[usize], batch: usize) -> u64 {
    let dir = tmpdir("alloc-run");
    let ops: Vec<Box<dyn Operator>> = vec![Box::new(Op(0)), Box::new(Op(1)), Box::new(Op(2))];
    AT_START.store(u64::MAX, Ordering::SeqCst);
    AT_END.store(u64::MAX, Ordering::SeqCst);
    let rep = Pipeline::builder()
        .source(FileSource::open(ingress).unwrap())
        .sink(FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(ops)
        .partition(partition)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .batch_size(batch)
        .ring_capacity(1024)
        .build()
        .unwrap()
        .run()
        .unwrap();
    assert_eq!((rep.records_in, rep.epochs_committed), (WARM + WINDOW + TAIL + 2, 1), "{partition:?} batch {batch}: the whole ingress ran");
    let _ = std::fs::remove_dir_all(&dir);
    let (start, end) = (AT_START.load(Ordering::SeqCst), AT_END.load(Ordering::SeqCst));
    assert!(start != u64::MAX && end != u64::MAX, "{partition:?} batch {batch}: the window was not observed");
    end - start
}

/// Characteristic C2: after warm-up, 10^6 records cost zero heap allocations in every topology
/// partition of a three-operator chain, at both batch-size extremes of the conformance matrix.
// @spec NC-CORE-RT-033
#[test]
fn steady_state_processing_does_not_allocate_per_record() {
    let ingress = tmpdir("alloc-ingress").join("in.bin");
    write_ingress(&ingress);
    let mut failures = vec![];
    for partition in [&[3usize][..], &[2, 1][..], &[1, 1, 1][..]] {
        for batch in [1, 4096] {
            let n = window_allocs(&ingress, partition, batch);
            if n != 0 {
                failures.push(format!("partition {partition:?} batch {batch}: {n} allocations over {WINDOW} records"));
            }
        }
    }
    let _ = std::fs::remove_file(&ingress);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
