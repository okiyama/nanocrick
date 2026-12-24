mod common;
use common::*;
use nc_core::nc_abi::{bytemuck, dlq, layout, profile, status, OpCtx, SavepointHeader, WireRecord};
use nc_core::pipeline::{FileSink, FileSource, OpInfo, Operator, Pipeline, Sink, SlotRef, Source, EMIT};
use nc_core::restore::{check_ingress, prepare_sinks};
use nc_core::savepoint::{validate_bytes, Expect, Invalid, Store, Which};
use nc_core::state::StateTable;
use nc_core::NcError;
use std::path::Path;

fn open(base: &Path) -> Result<(Store, Option<nc_core::savepoint::Restored>), nc_core::NcError> {
    Store::open(base, &expect(3000), &StateTable::new(3000))
}

fn reseal(bytes: &mut [u8]) {
    let crc = oracle_crc32(&bytes[..124]);
    bytes[124..128].copy_from_slice(&crc.to_le_bytes());
}

fn set_header(bytes: &mut [u8], f: impl FnOnce(&mut SavepointHeader)) {
    let mut h: SavepointHeader = bytemuck::pod_read_unaligned(&bytes[..128]);
    f(&mut h);
    bytes[..128].copy_from_slice(bytemuck::bytes_of(&h));
}

// @spec NC-CORE-STATE-030
#[test]
fn fresh_start_deletes_stale_tmp_and_sets_all_pages_dirty() {
    let dir = tmpdir("fresh");
    let base = dir.join("sp");
    std::fs::write(tmp_of(&file_a(&base)), b"partial").unwrap();
    std::fs::write(tmp_of(&file_b(&base)), b"partial").unwrap();
    let (store, restored) = open(&base).unwrap();
    assert!(restored.is_none());
    assert!(!tmp_of(&file_a(&base)).exists() && !tmp_of(&file_b(&base)).exists());
    let all = (1u64 << 47) - 1;
    assert_eq!((store.da(), store.db()), (&[all][..], &[all][..]));

    // Sinks: created when missing, truncated to 0 when present.
    let (out, dlqp) = (dir.join("out.bin"), dir.join("dlq.bin"));
    std::fs::write(&out, vec![1u8; 256]).unwrap();
    prepare(&out, &dlqp, None).unwrap();
    assert_eq!(std::fs::metadata(&out).unwrap().len(), 0);
    assert_eq!(std::fs::metadata(&dlqp).unwrap().len(), 0);
}

// @spec NC-CORE-STATE-031
#[test]
fn validation_reports_the_first_failing_check_in_order() {
    let dir = tmpdir("order");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 1);
    let good = std::fs::read(file_a(&base)).unwrap();
    assert!(validate_bytes(&good).is_ok());

    let case = |f: &dyn Fn(&mut Vec<u8>)| {
        let mut b = good.clone();
        f(&mut b);
        validate_bytes(&b).err()
    };
    // Each check alone.
    assert_eq!(case(&|b| b.truncate(4095)), Some(Invalid::TooShort));
    assert_eq!(case(&|b| b[0] = b'X'), Some(Invalid::Magic));
    assert_eq!(case(&|b| set_header(b, |h| h.layout_version = 2)), Some(Invalid::LayoutVersion));
    assert_eq!(case(&|b| set_header(b, |h| h.header_size = 64)), Some(Invalid::HeaderSize));
    assert_eq!(case(&|b| set_header(b, |h| h.slot_size = 32)), Some(Invalid::SlotSize));
    assert_eq!(case(&|b| set_header(b, |h| h.chunk_size = 4096)), Some(Invalid::ChunkSize));
    assert_eq!(case(&|b| set_header(b, |h| h.slot_count = 0)), Some(Invalid::SlotCount));
    assert_eq!(case(&|b| set_header(b, |h| h.slot_count = (1u64 << 32) + 1)), Some(Invalid::SlotCount), "bound checked before size arithmetic");
    assert_eq!(case(&|b| set_header(b, |h| h.slot_count = u64::MAX)), Some(Invalid::SlotCount));
    assert_eq!(case(&|b| set_header(b, |h| h.chunk_count = 4)), Some(Invalid::ChunkCount));
    assert_eq!(case(&|b| b[124] ^= 1), Some(Invalid::HeaderCrc));
    assert_eq!(case(&|b| b.extend_from_slice(&[0; 4096])), Some(Invalid::FileSize));
    assert_eq!(case(&|b| b[4096 + 10] ^= 1), Some(Invalid::Leaf(0)));
    assert_eq!(case(&|b| { let n = b.len(); b[n - 4096] ^= 1 }), Some(Invalid::Leaf(0)), "a stored leaf that does not match its chunk");
    assert_eq!(case(&|b| { b[64] ^= 1; reseal(b) }), Some(Invalid::Root));
    // Pairs: the earlier check wins.
    assert_eq!(case(&|b| { b[0] = b'X'; b[124] ^= 1 }), Some(Invalid::Magic));
    assert_eq!(case(&|b| { b[124] ^= 1; b.extend_from_slice(&[0; 4096]) }), Some(Invalid::HeaderCrc));
    assert_eq!(case(&|b| { b[4096 + 10] ^= 1; b.extend_from_slice(&[0; 4096]) }), Some(Invalid::FileSize));
    assert_eq!(case(&|b| { set_header(b, |h| h.slot_count = 0); b[124] ^= 1 }), Some(Invalid::SlotCount));
}

// @spec NC-CORE-STATE-032
#[test]
fn no_valid_file_fails_with_savepoint_invalid() {
    let dir = tmpdir("invalid");
    let base = dir.join("sp");
    std::fs::write(file_a(&base), vec![0u8; 8192]).unwrap();
    let e = open(&base).err().expect("must fail");
    assert_eq!((e.code, e.exit_code), ("NC-E-SAVEPOINT-INVALID", 65));
    std::fs::write(file_b(&base), vec![0u8; 8192]).unwrap();
    let e = open(&base).err().expect("must fail");
    assert_eq!((e.code, e.exit_code), ("NC-E-SAVEPOINT-INVALID", 65));
}

// @spec NC-CORE-STATE-033
#[test]
fn two_valid_files_with_equal_epochs_is_an_invariant_failure() {
    let dir = tmpdir("equal");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 1);
    std::fs::copy(file_a(&base), file_b(&base)).unwrap();
    let e = open(&base).err().expect("must fail");
    assert_eq!((e.code, e.exit_code), ("NC-E-INVARIANT", 70));
}

// @spec NC-CORE-STATE-034
#[test]
fn selects_greatest_epoch_then_checks_config() {
    let dir = tmpdir("select");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 3); // A = 3, B = 2
    let (_, r) = open(&base).unwrap();
    let r = r.unwrap();
    assert_eq!((r.which, r.header.epoch_id), (Which::A, 3));
    for exp in [Expect { slot_count: 3001, profile_id: profile::ACCOUNT }, Expect { slot_count: 3000, profile_id: profile::ENTITY }] {
        let e = Store::open(&base, &exp, &StateTable::new(exp.slot_count)).err().expect("config mismatch");
        assert_eq!((e.code, e.exit_code), ("NC-E-SAVEPOINT-CONFIG", 78));
    }
}

// @spec NC-CORE-STATE-035
#[test]
fn restore_loads_slots_and_resets_dirty_sets() {
    let dir = tmpdir("load");
    let base = dir.join("sp");
    let written = make_savepoints(&base, 3000, 2); // B selected (epoch 2)
    let state = StateTable::new(3000);
    let (store, r) = Store::open(&base, &expect(3000), &state).unwrap();
    assert_eq!(r.unwrap().which, Which::B);
    assert_eq!(&state.as_bytes()[..3000 * 64], &written.as_bytes()[..3000 * 64]);
    assert_eq!(store.db(), &[0], "D_selected is empty");
    assert_eq!(store.da(), &[(1u64 << 47) - 1], "D_other is every page");
}

fn restored_header(epoch: u64, ingress: u64, egress: u64, dlq_off: u64) -> SavepointHeader {
    let mut h: SavepointHeader = bytemuck::Zeroable::zeroed();
    h.epoch_id = epoch;
    h.ingress_record_offset = ingress;
    h.egress_record_offset = egress;
    h.dlq_record_offset = dlq_off;
    h
}

/// `check_ingress` over the file `p`, read through a `FileSource`.
fn check(p: &Path, h: Option<&SavepointHeader>) -> Result<u64, NcError> {
    check_ingress(&mut FileSource::open(p).unwrap(), h)
}

/// `prepare_sinks` over the files `out` and `dlqp`, held by `FileSink`s.
fn prepare(out: &Path, dlqp: &Path, h: Option<&SavepointHeader>) -> Result<(), NcError> {
    let (mut s, mut d) = (FileSink::open(out)?, FileSink::open(dlqp)?);
    prepare_sinks(&mut s, &mut d, h)
}

// @spec NC-CORE-STATE-036
#[test]
fn ingress_reread_checks_crc_status_zero_fields_and_epoch_only() {
    let dir = tmpdir("ingress");
    let p = dir.join("in.bin");
    let h = restored_header(2, 4, 0, 0);
    let cases: Vec<(WireRecord, bool)> = vec![
        (checkpoint(2), true),            // sequence_id == epoch passes; no BARRIER_REGRESSION check
        (with_crc(checkpoint(2)), true),
        (checkpoint(3), false),           // sequence_id != epoch
        (data(4, 1), false),              // not a CHECKPOINT
        (control(status::TICK, 2), false),
        ({ let mut r = with_crc(checkpoint(2)); r.record_crc32 ^= 1; r }, false),
        ({ let mut r = checkpoint(2); r.domain_id = 1; r }, false), // control zero-list
        ({ let mut r = checkpoint(2); r.payload[0] = 1; r }, false),
    ];
    for (i, (barrier, ok)) in cases.into_iter().enumerate() {
        write_records(&p, &[data(1, 1), data(2, 2), checkpoint(1), barrier, data(5, 5)]);
        match check(&p, Some(&h)) {
            Ok(idx) => {
                assert!(ok, "case {i} must fail");
                assert_eq!(idx, 4, "case {i}");
            }
            Err(e) => {
                assert!(!ok, "case {i} must pass");
                assert_eq!((e.code, e.exit_code), ("NC-E-INPUT-MISMATCH", 65), "case {i}");
            }
        }
    }
    write_records(&p, &[data(1, 1), data(2, 2), checkpoint(1)]); // shorter than the cursor
    let e = check(&p, Some(&h)).expect_err("short ingress");
    assert_eq!((e.code, e.exit_code), ("NC-E-INPUT-MISMATCH", 65));
    let e = check(&p, Some(&restored_header(2, 0, 0, 0))).expect_err("epoch > 0 with offset 0");
    assert_eq!((e.code, e.exit_code), ("NC-E-INPUT-MISMATCH", 65));
    // A missing ingress file is reported when the source is opened.
    let Err(e) = FileSource::open(&dir.join("absent.bin")) else { panic!("a missing ingress file must fail") };
    assert_eq!((e.code, e.exit_code), ("NC-E-INPUT-MISSING", 66));
}

/// A header of epoch 0 is refused whatever it names: record 0, a record after data, the record after
/// a CHECKPOINT of `sequence_id` 0 (which every run dead-letters) or one past the end of the ingress.
// @spec NC-CORE-STATE-098
#[test]
fn check_ingress_refuses_every_header_of_epoch_0_without_reading_the_source() {
    /// A source over records that counts the calls of `seek` and `pull`.
    struct Counting(Vec<WireRecord>, u64, u32);
    impl Source for Counting {
        fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
            self.2 += 1;
            let rest = self.0.get(self.1 as usize..).unwrap_or(&[]);
            let n = rest.len().min(buf.len());
            buf[..n].copy_from_slice(&rest[..n]);
            self.1 += n as u64;
            Ok(n)
        }
        fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
            self.2 += 1;
            self.1 = record_index;
            Ok(())
        }
        fn len_records(&self) -> Option<u64> {
            Some(self.0.len() as u64)
        }
    }
    let recs = vec![data(1, 1), data(2, 2), checkpoint(0), data(3, 3), checkpoint(1)];
    let mut wrong = vec![];
    for offset in [0, 1, 2, 3, 4, 5, 6, u64::MAX] {
        let mut src = Counting(recs.clone(), 0, 0);
        let got = check_ingress(&mut src, Some(&restored_header(0, offset, 0, 0))).map_err(|e| (e.code, e.exit_code));
        if got != Err(("NC-E-INPUT-MISMATCH", 65)) || src.2 != 0 {
            wrong.push(format!("offset {offset}: {got:?} after {} calls", src.2));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    // Without a header it is a fresh start, which is not epoch 0 of an image.
    assert_eq!(check_ingress(&mut Counting(recs, 0, 0), None).unwrap(), 0);
}

// @spec NC-CORE-STATE-037
#[test]
fn sinks_are_checked_against_committed_offsets_and_truncated() {
    let dir = tmpdir("sinks");
    let (out, dlqp) = (dir.join("out.bin"), dir.join("dlq.bin"));
    let h = restored_header(1, 10, 2, 1);
    std::fs::write(&out, vec![7u8; 5 * 128 + 40]).unwrap(); // longer and unaligned
    std::fs::write(&dlqp, vec![7u8; 128]).unwrap();
    prepare(&out, &dlqp, Some(&h)).unwrap();
    assert_eq!(std::fs::metadata(&out).unwrap().len(), 256);
    assert_eq!(std::fs::metadata(&dlqp).unwrap().len(), 128);

    std::fs::write(&out, vec![7u8; 255]).unwrap(); // shorter than 2 * 128
    let e = prepare(&out, &dlqp, Some(&h)).expect_err("short sink");
    assert_eq!((e.code, e.exit_code), ("NC-E-SINK-SHORT", 65));

    std::fs::remove_file(&dlqp).unwrap(); // missing counts as length 0 < 1 * 128
    std::fs::write(&out, vec![7u8; 256]).unwrap();
    let e = prepare(&out, &dlqp, Some(&h)).expect_err("missing DLQ with offset 1");
    assert_eq!((e.code, e.exit_code), ("NC-E-SINK-SHORT", 65));

    let h0 = restored_header(1, 10, 2, 0); // missing DLQ with offset 0 is fine
    prepare(&out, &dlqp, Some(&h0)).unwrap();
    assert_eq!(std::fs::metadata(&dlqp).map(|m| m.len()).unwrap_or(0), 0);
}

// @spec NC-CORE-STATE-039
#[test]
fn ingress_index_resumes_at_the_absolute_cursor() {
    let dir = tmpdir("index");
    let p = dir.join("in.bin");
    write_records(&p, &[data(1, 1), data(2, 2), data(3, 3), checkpoint(7), data(5, 5)]);
    let mut src = FileSource::open(&p).unwrap();
    let mut one = [data(0, 0)];
    assert_eq!(check_ingress(&mut src, Some(&restored_header(7, 4, 0, 0))).unwrap(), 4);
    assert_eq!((src.pull(&mut one).unwrap(), one[0].sequence_id), (1, 5), "the source is positioned at the cursor");
    assert_eq!(check_ingress(&mut src, None).unwrap(), 0);
    assert_eq!((src.pull(&mut one).unwrap(), one[0].sequence_id), (1, 1), "a fresh start reads from record 0");
}

struct Emit;
impl Operator for Emit {
    fn info(&self) -> OpInfo {
        OpInfo { name: "emit", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF00, owned_scratch_bytes: 1, algebra: Default::default() }
    }
    fn apply(&mut self, _c: &OpCtx, _r: &mut WireRecord, _s: SlotRef<'_>) -> u8 {
        EMIT
    }
}

fn run_pipeline(dir: &Path, stop_at: Option<u64>) -> Result<nc_core::pipeline::RunReport, nc_core::NcError> {
    let mut b = Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(vec![Box::new(Emit)])
        .partition(&[1])
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(3000);
    if let Some(e) = stop_at {
        b = b.stop_at_epoch(e);
    }
    b.build()?.run()
}

// @spec NC-CORE-STATE-043
#[test]
fn restored_epoch_is_the_last_committed_epoch_for_barrier_regression() {
    let dir = tmpdir("regression");
    write_records(&dir.join("in.bin"), &[data(1, 1), checkpoint(1), data(2, 2), checkpoint(2), checkpoint(2), data(3, 3), checkpoint(3), eos()]);
    run_pipeline(&dir, Some(2)).unwrap();
    let rep = run_pipeline(&dir, None).unwrap();
    let dlq_recs = read_records(&dir.join("dlq.bin"));
    assert_eq!(dlq_recs.len(), 1);
    assert_eq!((dlq_recs[0].sequence_id, dlq_recs[0].dlq_reason), (2, dlq::BARRIER_REGRESSION));
    assert_eq!(rep.last_epoch, 3);
}

// @spec NC-CORE-RT-043, NC-CORE-STATE-037
#[test]
fn a_lazy_sink_is_created_by_the_restore_that_truncates_it() {
    let dir = tmpdir("lazy");
    let (out, dlqp) = (dir.join("out.bin"), dir.join("dlq.bin"));
    let (mut s, mut d) = (FileSink::open_lazy(&out).unwrap(), FileSink::open_lazy(&dlqp).unwrap());
    assert!(!out.exists() && !dlqp.exists(), "opening creates nothing");
    assert_eq!((s.len_records().unwrap(), d.len_records().unwrap()), (0, 0), "a missing file holds 0 records");

    // A restore that fails its checks creates nothing; a missing sink is short of any committed record.
    let e = prepare_sinks(&mut s, &mut d, Some(&restored_header(1, 10, 1, 0))).expect_err("egress short");
    assert_eq!((e.code, e.exit_code), ("NC-E-SINK-SHORT", 65));
    assert!(!out.exists() && !dlqp.exists());

    // Committed offsets of 0 are met by missing sinks: the restore creates them empty.
    prepare_sinks(&mut s, &mut d, Some(&restored_header(1, 10, 0, 0))).unwrap();
    assert_eq!((std::fs::metadata(&out).unwrap().len(), std::fs::metadata(&dlqp).unwrap().len()), (0, 0));
    s.push(&[data(1, 1), data(2, 2)]).unwrap();
    assert_eq!(s.sync().unwrap(), 2);
    assert_eq!(std::fs::metadata(&out).unwrap().len(), 256);

    // Opening an existing file keeps its records: appends follow them and sync counts them all.
    let mut again = FileSink::open_lazy(&out).unwrap();
    assert_eq!(again.len_records().unwrap(), 2);
    again.push(&[data(3, 3)]).unwrap();
    assert_eq!(again.sync().unwrap(), 3);
    assert_eq!(std::fs::metadata(&out).unwrap().len(), 384);

    // The parent directory is checked when the sink is opened, not when it is first used.
    let missing = dir.join("absent").join("out.bin");
    let Err(e) = FileSink::open_lazy(&missing) else { panic!("a missing parent directory must fail") };
    assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74));
}

// @spec NC-CORE-STATE-044
#[test]
fn missing_sink_parent_directory_is_an_io_error() {
    let dir = tmpdir("no-parent");
    for p in [dir.join("absent").join("out.bin"), dir.join("absent").join("dlq.bin")] {
        let Err(e) = FileSink::open(&p) else { panic!("{}: a missing parent directory must fail", p.display()) };
        assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74));
        assert!(!p.exists() && !p.parent().unwrap().exists());
    }
}
