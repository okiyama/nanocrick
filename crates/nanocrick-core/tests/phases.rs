//! The `restore` phase timer (runtime-design §5.1). One test per binary: the counters are
//! process-wide.
mod common;
use common::storage::{MemStorage, Recording};
use common::*;
use nc_core::nc_abi::{layout, profile, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::phases::{self, Phase, PHASES};
use nc_core::pipeline::*;
use nc_core::NcError;
use std::path::Path;
use std::time::Duration;

const NAP: Duration = Duration::from_millis(40);

/// A file source whose `restore_sidecar` takes `NAP`.
struct SlowSidecar(FileSource);
impl Source for SlowSidecar {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.0.pull(buf)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.0.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.0.len_records()
    }
    fn restore_sidecar(&mut self, _committed: u64) -> Result<(), NcError> {
        std::thread::sleep(NAP);
        Ok(())
    }
}

/// A file sink whose `truncate` takes `NAP`.
struct SlowTruncate(FileSink);
impl Sink for SlowTruncate {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.0.push(recs)
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.0.sync()
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        std::thread::sleep(NAP);
        self.0.truncate(record_count)
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.0.len_records()
    }
}

/// Emits every record after `NAP / 4` of work.
struct Slow;
impl Operator for Slow {
    fn info(&self) -> OpInfo {
        OpInfo { name: "slow", abi_version: NC_ABI_VERSION, layout_id: layout::FRAUD_AUTH, profile_id: profile::ACCOUNT, owned_slot_bytes: 0xFF, owned_scratch_bytes: 1, algebra: Algebra::default() }
    }
    fn apply(&mut self, _c: &OpCtx, _r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
        std::thread::sleep(NAP / 4);
        s.set_u8(0, s.get_u8(0).wrapping_add(1));
        EMIT
    }
}

fn run(d: &Path, mem: &MemStorage, slow_reads: bool) -> u64 {
    let (rec, ctl) = Recording::new(mem.clone());
    ctl.lock().unwrap().slow_reads = slow_reads.then_some(NAP);
    phases::reset();
    Pipeline::builder()
        .source(SlowSidecar(FileSource::open(&d.join("in.bin")).unwrap()))
        .sink(SlowTruncate(FileSink::open(&d.join("out.bin")).unwrap()))
        .dlq(SlowTruncate(FileSink::open(&d.join("dlq.bin")).unwrap()))
        .savepoint(d.join("sp"))
        .storage(rec)
        .operators(vec![Box::new(Slow)])
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .build()
        .unwrap()
        .run()
        .unwrap();
    phases::snapshot().iter().find(|(p, _)| *p == Phase::Restore).unwrap().1
}

/// `restore` is the fourteenth and last phase, and it measures the restore protocol of
/// state-design §6 steps 1–10 (image reads, sink truncation, `restore_sidecar`), or its fresh-start
/// branch, and none of the processing after it.
// @spec NC-CORE-RT-073
#[test]
fn the_restore_phase_measures_the_restore_protocol() {
    assert_eq!(PHASES.len(), 14);
    assert_eq!(PHASES.last().map(|p| (*p, p.name())), Some((Phase::Restore, "restore")));
    phases::enable();
    let d = tmpdir("restore-phase");
    let recs: Vec<WireRecord> = (1..=8).map(|s| data(s, s as u32)).chain([checkpoint(1)]).collect();
    write_records(&d.join("in.bin"), &recs);
    let mem = MemStorage::default();
    // Fresh start: two sink truncations and restore_sidecar; the operator's 2 × NAP is excluded.
    let fresh = run(&d, &mem, true);
    assert!(fresh >= 3 * NAP.as_nanos() as u64, "fresh start: {fresh} ns");
    assert!(fresh < 3 * NAP.as_nanos() as u64 + (NAP.as_nanos() as u64) * 3 / 2, "fresh start measures no processing: {fresh} ns");
    // Restore of B.a: one slow image read as well.
    let more: Vec<WireRecord> = recs.iter().copied().chain((9..=12).map(|s| data(s, s as u32))).chain([checkpoint(2)]).collect();
    write_records(&d.join("in.bin"), &more);
    let restored = run(&d, &mem, true);
    assert!(restored >= 4 * NAP.as_nanos() as u64, "restore: {restored} ns");
    assert!(restored < 4 * NAP.as_nanos() as u64 + (NAP.as_nanos() as u64) * 3 / 2, "restore measures no processing: {restored} ns");
}
