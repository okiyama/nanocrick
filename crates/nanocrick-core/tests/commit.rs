mod common;
use common::*;
use nc_core::pipeline::{FileSink, FileSource, Pipeline};
use nc_core::savepoint::{file_size, validate_bytes, Store, Which};
use nc_core::state::{DirtyBitmap, StateTable};

// @spec NC-CORE-STATE-020
#[test]
fn target_alternates_away_from_the_latest_valid_epoch() {
    let dir = tmpdir("target");
    let base = dir.join("sp");
    let state = StateTable::new(3000);
    let (mut store, _) = Store::open(&base, &expect(3000), &state).unwrap();
    let targets: Vec<Which> = (1..=4).map(|e| store.commit(&state, &header(e, e, 0, 0)).unwrap().target).collect();
    assert_eq!(targets, vec![Which::A, Which::B, Which::A, Which::B]);
    assert_eq!(read_header(&file_a(&base)).epoch_id, 3);
    assert_eq!(read_header(&file_b(&base)).epoch_id, 4);
}

// @spec NC-CORE-STATE-021
#[test]
fn a_damaged_target_is_replaced_by_a_whole_image_of_the_exact_size() {
    let dir = tmpdir("full-write");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 2); // B.a = epoch 1, B.b = epoch 2
    // Corrupt B.a and make it oversized: it fails validation at open.
    let mut a = std::fs::read(file_a(&base)).unwrap();
    a.extend_from_slice(&[0xAA; 9000]);
    a[3000] = 0x55; // non-zero header padding
    std::fs::write(file_a(&base), &a).unwrap();
    let state = StateTable::new(3000);
    let (mut store, restored) = Store::open(&base, &expect(3000), &state).unwrap();
    assert_eq!(restored.unwrap().which, Which::B);
    let stats = store.commit(&state, &header(3, 30, 3, 0)).unwrap();
    assert_eq!(stats.target, Which::A);
    assert!(stats.created, "a target that failed validation at open is replaced through its .tmp");
    assert_eq!(stats.slot_pages_written, 47, "every page is written");
    let bytes = std::fs::read(file_a(&base)).unwrap();
    assert_eq!(bytes.len() as u64, file_size(3000), "the exact size");
    assert_eq!(validate_bytes(&bytes).unwrap().epoch_id, 3);
}

// @spec NC-CORE-STATE-023
#[test]
fn creation_commit_goes_through_tmp_and_rename() {
    let dir = tmpdir("create");
    let base = dir.join("sp");
    let state = StateTable::new(3000);
    let (mut store, _) = Store::open(&base, &expect(3000), &state).unwrap();
    let s = store.commit(&state, &header(1, 5, 2, 1)).unwrap();
    assert!(s.created);
    assert_eq!(s.target, Which::A);
    assert!(!tmp_of(&file_a(&base)).exists(), "no .tmp left after the rename");
    let h = validate_bytes(&std::fs::read(file_a(&base)).unwrap()).unwrap();
    assert_eq!((h.epoch_id, h.ingress_record_offset, h.egress_record_offset, h.dlq_record_offset), (1, 5, 2, 1));
    assert_eq!(h.barrier_timestamp_ns, 1_700_000_000_000_000_001);
}

// @spec NC-CORE-STATE-023
#[test]
fn in_place_commit_writes_only_dirty_pages_and_their_trailer_pages() {
    let dir = tmpdir("in-place");
    let base = dir.join("sp");
    let state = StateTable::new(3000);
    let (mut store, _) = Store::open(&base, &expect(3000), &state).unwrap();
    store.commit(&state, &header(1, 1, 0, 0)).unwrap();
    store.commit(&state, &header(2, 2, 0, 0)).unwrap();
    // Two dirty pages in two different chunks (pages 1 and 20 -> chunks 0 and 1).
    let mut slot = [0u8; 64];
    slot[0] = 0xEE;
    state.write_slot(64, &slot);
    state.write_slot(64 * 20, &slot);
    let mut bm = DirtyBitmap::new(3000);
    bm.mark(64);
    bm.mark(64 * 20);
    store.merge_barrier(std::slice::from_mut(&mut bm));
    let s = store.commit(&state, &header(3, 3, 0, 0)).unwrap();
    assert_eq!(s.target, Which::A);
    assert!(!s.created);
    assert_eq!(s.slot_pages_written, 2);
    assert_eq!(s.trailer_pages_written, 1, "both leaves live in trailer page 0");
    let bytes = std::fs::read(file_a(&base)).unwrap();
    let h = validate_bytes(&bytes).unwrap();
    assert_eq!(h.epoch_id, 3);
    assert_eq!(bytes[4096 + 64 * 64], 0xEE);
    assert_eq!(bytes[4096 + 64 * 20 * 64], 0xEE);
}

// @spec NC-CORE-STATE-024
#[test]
fn end_of_stream_without_checkpoint_commits_nothing() {
    use nc_core::nc_abi::{layout, profile};
    let dir = tmpdir("no-commit");
    write_records(&dir.join("in.bin"), &[data(1, 1), data(2, 2), eos()]);
    struct Pass;
    impl nc_core::pipeline::Operator for Pass {
        fn info(&self) -> nc_core::pipeline::OpInfo {
            nc_core::pipeline::OpInfo { name: "pass", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF00, owned_scratch_bytes: 1, algebra: Default::default() }
        }
        fn apply(&mut self, _c: &nc_core::nc_abi::OpCtx, _r: &mut nc_core::nc_abi::WireRecord, _s: nc_core::pipeline::SlotRef<'_>) -> u8 {
            nc_core::pipeline::EMIT
        }
    }
    let report = Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(vec![Box::new(Pass)])
        .partition(&[1])
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(3000)
        .build()
        .unwrap()
        .run()
        .unwrap();
    assert_eq!(report.epochs_committed, 0);
    assert_eq!(read_records(&dir.join("out.bin")).len(), 2, "egress is still drained");
    assert!(!file_a(&dir.join("sp")).exists() && !file_b(&dir.join("sp")).exists());
    assert!(!tmp_of(&file_a(&dir.join("sp"))).exists());
}

// @spec NC-CORE-STATE-021, NC-CORE-STATE-023
#[test]
fn a_full_rewrite_of_a_target_this_process_committed_is_in_place() {
    let dir = tmpdir("full-no-truncate");
    let base = dir.join("sp");
    let state = StateTable::new(3000);
    let (mut store, _) = Store::open(&base, &expect(3000), &state).unwrap();
    store.commit(&state, &header(1, 1, 0, 0)).unwrap();
    store.commit(&state, &header(2, 2, 0, 0)).unwrap();
    // Every page dirty, by ordinary dirtying and then by a whole-table request.
    for round in 0..2u8 {
        let mut slot = [0u8; 64];
        slot[0] = 0x40 + round;
        let mut bm = DirtyBitmap::new(3000);
        for d in 0..3000u32 {
            state.write_slot(d, &slot);
            bm.mark(d);
        }
        if round == 1 {
            state.mark_all_dirty();
        }
        store.merge_barrier(std::slice::from_mut(&mut bm));
        let epoch = 3 + round as u64;
        let s = store.commit(&state, &header(epoch, epoch, 0, 0)).unwrap();
        assert!(!s.created, "round {round}: {s:?}");
        assert_eq!(s.slot_pages_written, 47, "round {round}: every page is rewritten");
        let file = if s.target == Which::A { file_a(&base) } else { file_b(&base) };
        let bytes = std::fs::read(&file).unwrap();
        assert_eq!(bytes.len() as u64, file_size(3000));
        assert_eq!(validate_bytes(&bytes).unwrap().epoch_id, epoch);
        assert!(bytes[4096..4096 + 3000 * 64].chunks(64).all(|c| c[0] == 0x40 + round));
    }
}

/// The replaced image is a new file: a reader that holds the old one open stays on it, and the path
/// leads to the new one.
// @spec NC-CORE-STATE-021, NC-CORE-STATE-023
#[test]
fn the_first_commit_after_a_restore_replaces_the_other_file() {
    let dir = tmpdir("restore-replace");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 2); // B.a = epoch 1, B.b = epoch 2
    let state = StateTable::new(3000);
    let (mut store, restored) = Store::open(&base, &expect(3000), &state).unwrap();
    assert_eq!(restored.unwrap().which, Which::B);
    let old = std::fs::File::open(file_a(&base)).unwrap();
    let held = || {
        let mut bytes = Vec::new();
        std::io::Seek::rewind(&mut &old).unwrap();
        std::io::Read::read_to_end(&mut &old, &mut bytes).unwrap();
        validate_bytes(&bytes).unwrap().epoch_id
    };
    let at_path = || validate_bytes(&std::fs::read(file_a(&base)).unwrap()).unwrap().epoch_id;
    assert_eq!((held(), at_path()), (1, 1));
    let s = store.commit(&state, &header(3, 3, 0, 0)).unwrap();
    assert_eq!(s.target, Which::A);
    assert!(s.created && s.slot_pages_written == 47, "{s:?}");
    assert_eq!((held(), at_path()), (1, 3));
    assert!(!tmp_of(&file_a(&base)).exists());
    // B.b is the file restored from: its next commit writes only dirty pages, in place.
    let s = store.commit(&state, &header(4, 4, 0, 0)).unwrap();
    assert_eq!(s.target, Which::B);
    assert!(!s.created && s.slot_pages_written == 0, "{s:?}");
    // Later commits in place reach the new file alone.
    store.commit(&state, &header(5, 5, 0, 0)).unwrap();
    assert_eq!((held(), at_path()), (1, 5));
}
