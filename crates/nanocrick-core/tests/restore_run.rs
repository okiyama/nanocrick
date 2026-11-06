//! `Pipeline::run` restores the ingress cursor and the sinks before it processes a record:
//! the end-to-end counterpart of the helper-level tests in `restore.rs`.
mod common;
use common::*;
use nc_core::nc_abi::{bytemuck, layout, profile, OpCtx, WireRecord};
use nc_core::pipeline::{FileSink, FileSource, OpInfo, Operator, Pipeline, RunReport, SlotRef, StopReason, EMIT};
use nc_core::NcError;
use std::io::Write;
use std::path::{Path, PathBuf};

struct Emit;
impl Operator for Emit {
    fn info(&self) -> OpInfo {
        OpInfo { name: "emit", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF00, owned_scratch_bytes: 1, algebra: Default::default() }
    }
    fn apply(&mut self, _c: &OpCtx, _r: &mut WireRecord, _s: SlotRef<'_>) -> u8 {
        EMIT
    }
}

/// One run of the `Emit` chain over `dir/in.bin`, restoring from the savepoint `dir/sp` if any.
fn run(dir: &Path, stop_at: Option<u64>) -> Result<RunReport, NcError> {
    let mut b = Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(vec![Box::new(Emit)])
        .partition(&[1])
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS);
    if let Some(e) = stop_at {
        b = b.stop_at_epoch(e);
    }
    b.build()?.run()
}

/// Ingress whose record 9 is the CHECKPOINT of epoch 1, so the cursor after it is 10.
fn ingress_with_barrier_at_9() -> Vec<WireRecord> {
    let mut v: Vec<WireRecord> = (1..=9).map(|i| data(i, i as u32)).collect();
    v.extend([checkpoint(1), data(11, 11), eos()]);
    v
}

/// A directory with `ingress` and the committed epoch-1 savepoint of `make_savepoints`
/// (ingress cursor 10, egress offset 1, DLQ offset 0).
fn committed(name: &str, ingress: &[WireRecord]) -> PathBuf {
    let d = tmpdir(name);
    write_records(&d.join("in.bin"), ingress);
    make_savepoints(&d.join("sp"), SLOTS, 1);
    d
}

/// Runs with the egress sink holding its committed record, so only the ingress can fail the restore.
fn run_with_egress(d: &Path) -> NcError {
    write_records(&d.join("out.bin"), &[data(1, 1)]);
    run(d, None).expect_err("restore must fail")
}

// @spec NC-CORE-STATE-036
#[test]
fn run_fails_when_the_ingress_is_shorter_than_the_committed_cursor() {
    for len in [0, 9] {
        let d = committed("short-ingress", &ingress_with_barrier_at_9()[..len]);
        let e = run_with_egress(&d);
        assert_eq!((e.code, e.exit_code), ("NC-E-INPUT-MISMATCH", 65), "{len} records, cursor 10");
    }
}

// @spec NC-CORE-STATE-036
#[test]
fn run_fails_when_the_record_before_the_cursor_is_not_the_committed_barrier() {
    for (what, bad) in [("a data record", data(10, 10)), ("the CHECKPOINT of another epoch", checkpoint(7))] {
        let mut recs = ingress_with_barrier_at_9();
        recs[9] = bad;
        let d = committed("bad-barrier", &recs);
        let e = run_with_egress(&d);
        assert_eq!((e.code, e.exit_code), ("NC-E-INPUT-MISMATCH", 65), "record 9 is {what}");
    }
}

// @spec NC-CORE-STATE-037
#[test]
fn run_fails_when_the_egress_is_shorter_than_its_committed_offset() {
    for len in [0usize, 127] {
        let d = committed("short-egress", &ingress_with_barrier_at_9());
        std::fs::write(d.join("out.bin"), vec![7u8; len]).unwrap(); // committed offset 1 needs 128 bytes
        let e = run(&d, None).expect_err("restore must fail");
        assert_eq!((e.code, e.exit_code), ("NC-E-SINK-SHORT", 65), "{len} bytes, committed offset is 1 record");
    }
}

fn append(path: &Path, bytes: &[u8]) {
    std::fs::OpenOptions::new().append(true).open(path).unwrap().write_all(bytes).unwrap();
}

// @spec NC-CORE-STATE-037
#[test]
fn run_truncates_the_sinks_to_the_committed_offsets_before_it_resumes() {
    let (mut poison3, mut poison6) = (data(3, 3), data(6, 6));
    poison3.status_flag = 0xEE;
    poison6.status_flag = 0xEE;
    let recs = [data(1, 1), data(2, 2), poison3, checkpoint(1), data(5, 5), poison6, data(7, 7), checkpoint(2), data(9, 9), eos()];

    let whole = tmpdir("sinks-uninterrupted");
    write_records(&whole.join("in.bin"), &recs);
    assert_eq!(run(&whole, None).unwrap().stop, StopReason::EndOfStream);

    // Stop after epoch 1 (egress offset 2, DLQ offset 1), then leave uncommitted bytes behind
    // the committed offsets, as a crash between two barriers would.
    let d = tmpdir("sinks-resumed");
    write_records(&d.join("in.bin"), &recs);
    assert_eq!(run(&d, Some(1)).unwrap().stop, StopReason::StopAtEpoch(1));
    let junk: Vec<u8> = (0..3).flat_map(|i| bytemuck::bytes_of(&data(900 + i, 1)).to_vec()).collect();
    append(&d.join("out.bin"), &junk); // three whole records after the committed two
    append(&d.join("dlq.bin"), &junk[..2 * 128 + 40]); // two whole records and a partial one after the committed one
    assert_eq!(std::fs::metadata(d.join("out.bin")).unwrap().len(), (2 + 3) * 128);
    assert_eq!(std::fs::metadata(d.join("dlq.bin")).unwrap().len(), 128 + 2 * 128 + 40);

    let rep = run(&d, None).unwrap();
    assert_eq!((rep.stop, rep.last_epoch), (StopReason::EndOfStream, 2));
    for f in ["out.bin", "dlq.bin"] {
        assert!(std::fs::read(d.join(f)).unwrap() == std::fs::read(whole.join(f)).unwrap(), "{f} differs from the uninterrupted run");
    }
    assert_eq!(std::fs::metadata(d.join("out.bin")).unwrap().len(), 5 * 128);
    assert_eq!(std::fs::metadata(d.join("dlq.bin")).unwrap().len(), 2 * 128);
}
