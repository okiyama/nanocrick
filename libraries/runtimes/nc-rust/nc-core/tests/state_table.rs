mod common;
use common::*;
use nc_core::savepoint::Store;
use nc_core::state::{page_count, DirtyBitmap, StateTable};

// @spec NC-LIB-STATE-001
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

// @spec NC-LIB-STATE-002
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

// @spec NC-LIB-STATE-003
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

// @spec NC-LIB-STATE-004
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
