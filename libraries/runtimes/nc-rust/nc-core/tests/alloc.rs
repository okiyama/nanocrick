//! Steady-state allocation count (own test binary: it installs a counting global allocator).
mod common;
use common::*;
use nc_core::nc_abi::{layout, profile, OpCtx, WireRecord};
use nc_core::pipeline::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};

struct Counting;
static ALLOCS: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static A: Counting = Counting;

struct Count;
impl Operator for Count {
    fn info(&self) -> OpInfo {
        OpInfo { name: "count", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF00, owned_scratch_bytes: 1, algebra: Algebra::default() }
    }
    fn apply(&mut self, _c: &OpCtx, r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
        let a = s.account();
        a.set_tx_count(a.tx_count().wrapping_add(1));
        let _ = r;
        PASS
    }
}

struct Last;
impl Operator for Last {
    fn info(&self) -> OpInfo {
        OpInfo { name: "last", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF0000, owned_scratch_bytes: 2, algebra: Algebra::default() }
    }
    fn apply(&mut self, _c: &OpCtx, r: &mut WireRecord, _s: SlotRef<'_>) -> Verdict {
        if r.sequence_id % 3 == 0 { EMIT } else { PASS }
    }
}

/// Allocations made by one run over `n` data records (one barrier at the end).
fn allocs_for(n: u64, partition: &[usize]) -> u64 {
    let dir = tmpdir("alloc");
    let mut recs: Vec<WireRecord> = (1..=n).map(|i| data(i, (i % 3000) as u32)).collect();
    recs.push(checkpoint(1));
    recs.push(eos());
    write_records(&dir.join("in.bin"), &recs);
    drop(recs);
    let ops: Vec<Box<dyn Operator>> = vec![Box::new(Count), Box::new(Last)];
    let b = Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(ops)
        .partition(partition)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(3000)
        .batch_size(256)
        .ring_capacity(64);
    let p = b.build().unwrap();
    let before = ALLOCS.load(Ordering::Relaxed);
    p.run().unwrap();
    ALLOCS.load(Ordering::Relaxed) - before
}

// @spec NC-LIB-RT-033
#[test]
fn steady_state_processing_does_not_allocate_per_record() {
    for partition in [&[2usize][..], &[1, 1][..]] {
        let small = allocs_for(10_000, partition);
        let large = allocs_for(100_000, partition);
        let extra = large.saturating_sub(small);
        assert!(extra < 1_000, "{partition:?}: 90,000 more records caused {extra} more allocations ({small} vs {large})");
    }
}
