mod common;
use common::*;
use nc_core::savepoint::Store;
use nc_core::state::{page_count, DirtyBitmap, StateTable};

// @spec NC-CORE-STATE-001
#[test]
fn live_table_is_zeroed_64_byte_aligned_and_padded_to_4096() {
    for (slots, len) in [(1u64, 4096usize), (64, 4096), (65, 8192), (3000, 192_512)] {
        let t = StateTable::new(slots);
        let b = t.as_bytes();
        assert_eq!(b.len(), len, "slot_count {slots}");
        assert_eq!(b.as_ptr() as usize % 64, 0);
        assert!(b.iter().all(|&x| x == 0));
        assert_eq!(t.slot_count(), slots);
    }
}

// @spec NC-CORE-STATE-002
#[test]
fn private_bitmap_has_one_bit_per_page_and_zero_tail_bits() {
    assert_eq!(page_count(1), 1);
    assert_eq!(page_count(64), 1);
    assert_eq!(page_count(65), 2);
    assert_eq!(page_count(3000), 47);
    assert_eq!(page_count(1_000_000), 15_625);
    let b = DirtyBitmap::new(3000);
    assert_eq!(b.words().len(), 1, "ceil(47 / 64) words");
    assert!(b.words().iter().all(|&w| w == 0));
    let b = DirtyBitmap::new(1_000_000);
    assert_eq!(b.words().len(), 245);
}

// @spec NC-CORE-STATE-003
#[test]
fn mark_sets_bit_p_mod_64_in_word_p_div_64() {
    let mut b = DirtyBitmap::new(1_000_000);
    b.mark(0); // page 0
    b.mark(63); // page 0 again
    b.mark(64 * 70 + 5); // page 70: word 1, bit 6
    b.mark(999_999); // page 15624: word 244, bit 8
    let w = b.words();
    assert_eq!(w[0], 1);
    assert_eq!(w[1], 1 << 6);
    assert_eq!(w[244], 1 << 8);
    assert_eq!(w.iter().map(|x| x.count_ones()).sum::<u32>(), 3);
}

// @spec NC-CORE-STATE-004
#[test]
fn barrier_merge_ors_privates_into_d_then_da_db_and_clears() {
    let dir = tmpdir("merge");
    let state = StateTable::new(3000);
    let (mut store, _) = Store::open(&dir.join("sp"), &expect(3000), &state).unwrap();
    let all = (1u64 << 47) - 1; // fresh start: DA = DB = all page bits
    assert_eq!(store.da(), &[all]);
    assert_eq!(store.db(), &[all]);
    store.commit(&state, &header(1, 1, 0, 0)).unwrap(); // clears DA (target B.a)
    assert_eq!(store.da(), &[0]);
    let mut p1 = DirtyBitmap::new(3000);
    let mut p2 = DirtyBitmap::new(3000);
    p1.mark(0);
    p2.mark(64 * 46);
    store.merge_barrier(&mut [p1, p2][..]);
    assert_eq!(store.d(), &[0], "D is cleared after folding into DA and DB");
    assert_eq!(store.da(), &[1 | 1 << 46]);
    assert_eq!(store.db(), &[all], "DB keeps its earlier pages");
}

#[test]
fn barrier_merge_clears_private_bitmaps() {
    let dir = tmpdir("merge-clear");
    let state = StateTable::new(3000);
    let (mut store, _) = Store::open(&dir.join("sp"), &expect(3000), &state).unwrap();
    let mut privs = vec![DirtyBitmap::new(3000)];
    privs[0].mark(5);
    store.merge_barrier(&mut privs);
    assert_eq!(privs[0].words(), &[0]);
}

/// Commits one barrier through `store` with no private dirty pages and returns the stats.
fn barrier(store: &mut Store, state: &StateTable, epoch: u64) -> nc_core::savepoint::CommitStats {
    store.merge_barrier(&mut [DirtyBitmap::new(state.slot_count())]);
    store.commit(state, &header(epoch, epoch * 10, 0, 0)).unwrap()
}

// @spec NC-CORE-STATE-006
#[test]
fn mark_all_dirty_makes_the_next_barriers_rewrite_every_page_as_a_fresh_image() {
    use nc_core::nc_abi::profile;
    use nc_core::savepoint::{image, Which};
    let dir = tmpdir("mark-all-dirty");
    let base = dir.join("sp");
    let state = StateTable::new(SLOTS);
    let pages = page_count(SLOTS);
    let (mut store, _) = Store::open(&base, &expect(SLOTS), &state).unwrap();
    // Epochs 1 (B.a) and 2 (B.b) create both files; each later commit is in place.
    for e in 1..=2 {
        let mut bm = DirtyBitmap::new(SLOTS);
        state.write_slot(e as u32, &[e as u8; 64]);
        bm.mark(e as u32);
        store.merge_barrier(&mut [bm]);
        store.commit(&state, &header(e, e * 10, 0, 0)).unwrap();
    }
    // A write outside operator dispatch: no private bitmap sees it.
    state.write_slot(2000, &[0x5A; 64]);
    state.write_slot(1, &[0x11; 64]);
    state.mark_all_dirty();

    let s3 = barrier(&mut store, &state, 3);
    assert_eq!((s3.target, s3.created), (Which::A, false));
    assert_eq!(s3.slot_pages_written, pages, "every slot page is rewritten");
    assert_eq!(store.d(), &[0], "D is folded into DA and DB and cleared");
    let full = (1u64 << pages) - 1;
    assert_eq!(store.db(), &[full], "the other file is owed every page too");
    let a = std::fs::read(file_a(&base)).unwrap();
    assert!(a == image(&state, profile::ACCOUNT, &header(3, 30, 0, 0)), "B.a equals a from-scratch image");

    let s4 = barrier(&mut store, &state, 4);
    assert_eq!((s4.target, s4.slot_pages_written), (Which::B, pages));
    let b = std::fs::read(file_b(&base)).unwrap();
    assert!(b == image(&state, profile::ACCOUNT, &header(4, 40, 0, 0)), "B.b equals a from-scratch image");

    let s5 = barrier(&mut store, &state, 5);
    assert_eq!(s5.slot_pages_written, 0, "the request is consumed by the barrier that honours it");
}
