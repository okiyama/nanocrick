mod common;
use common::*;
use nc_core::savepoint::Store;
use nc_core::state::{DirtyBitmap, StateTable};

/// 4 KiB pages of `a` and `b` that differ.
fn changed_pages(a: &[u8], b: &[u8]) -> Vec<usize> {
    assert_eq!(a.len(), b.len());
    (0..a.len() / 4096).filter(|&p| a[p * 4096..(p + 1) * 4096] != b[p * 4096..(p + 1) * 4096]).collect()
}

// @spec NC-LIB-CONF-022
#[test]
fn c5_in_place_commit_rewrites_only_dirty_pages_their_trailer_page_and_the_header() {
    let slots = 200_000u64; // 3,125 slot pages, 196 chunks, 2 trailer pages
    let dir = tmpdir("c5");
    let base = dir.join("sp");
    let state = StateTable::new(slots);
    let (mut store, _) = Store::open(&base, &expect(slots), &state).unwrap();
    store.commit(&state, &header(1, 1, 0, 0)).unwrap(); // B.a
    store.commit(&state, &header(2, 2, 0, 0)).unwrap(); // B.b
    let before = std::fs::read(file_a(&base)).unwrap();

    // Dirty slot pages 5 and 3000 (chunks 0 and 187; leaves on trailer pages 0 and 1).
    let mut slot = [0u8; 64];
    slot[7] = 0x5A;
    let mut bm = DirtyBitmap::new(slots);
    for d in [5 * 64u32, 3000 * 64] {
        state.write_slot(d, &slot);
        bm.mark(d);
    }
    store.merge_barrier(std::slice::from_mut(&mut bm));
    let stats = store.commit(&state, &header(3, 3, 0, 0)).unwrap();
    let after = std::fs::read(file_a(&base)).unwrap();

    let slot_page = |p: usize| 1 + p; // file page index of slot page p
    let trailer0 = 1 + (slots as usize * 64).div_ceil(4096);
    assert_eq!(changed_pages(&before, &after), vec![0, slot_page(5), slot_page(3000), trailer0, trailer0 + 1]);
    assert_eq!((stats.slot_pages_written, stats.trailer_pages_written), (2, 2));
    let written = 4096 * (stats.slot_pages_written + stats.trailer_pages_written + 1);
    assert_eq!(written, 4096 * 5, "commit bytes = 4096 * |D pages| + 4096 * |trailer pages| + 4096");
}
