//! The two-level live bitmap, the touched set and the seed-hint buffer (petri-design §4.5, §4.6).
use nc_petri::bitmap::{LiveBitmap, SeedHints, Touched, SEED_HINTS};
use nc_petri::prng::SplitMix64;

fn reference(bits: &[bool]) -> Vec<u32> {
    bits.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i as u32).collect()
}

#[test]
fn set_clear_and_ascending_iteration_match_a_plain_set_with_an_exact_summary() {
    let n = 3 * 4096 + 1000;
    let mut b = LiveBitmap::new(n);
    let mut plain = vec![false; n as usize];
    let mut r = SplitMix64(3);
    for _ in 0..20_000 {
        let i = (r.next() % n) as u32;
        let on = !r.next().is_multiple_of(3);
        b.assign(i, on);
        plain[i as usize] = on;
    }
    assert_eq!(b.ones(), reference(&plain));
    for (w, word) in b.words().iter().enumerate() {
        assert_eq!(b.summary()[w >> 6] >> (w & 63) & 1 == 1, *word != 0, "summary bit of word {w}");
    }
    // Consuming with pop_lowest while clearing bits ahead of the cursor (placements).
    let mut a = LiveBitmap::new(n);
    a.copy_from(&b);
    let mut cur = 0;
    let mut seen = Vec::new();
    while let Some(i) = a.pop_lowest(&mut cur) {
        seen.push(i);
        let ahead = i + 1 + (r.next() % 200) as u32;
        if (ahead as u64) < n && a.get(ahead) {
            a.clear(ahead);
            plain[ahead as usize] = false;
        }
    }
    let mut expect = reference(&plain);
    expect.retain(|i| seen.contains(i));
    assert_eq!(seen, expect, "ascending, each bit once");
    assert_eq!(a.count(), 0);
}

#[test]
fn rebuild_reads_the_kind_byte_of_every_cell() {
    let sc = 2048u64;
    let mut region = vec![0u8; sc as usize * 64];
    for i in [0usize, 63, 64, 1000, 1999] {
        region[i * 64] = 1;
    }
    region[5 * 64] = 2; // REMAINS is not live
    region[2000 * 64] = 1; // beyond the cells: ignored
    let mut b = LiveBitmap::new(sc);
    b.set(7);
    b.rebuild(&region, 2000);
    assert_eq!(b.ones(), vec![0, 63, 64, 1000, 1999]);
}

#[test]
fn touched_lists_each_index_once_in_order_of_first_touch() {
    let mut t = Touched::new(1024);
    for i in [5, 3, 5, 900, 3, 0] {
        t.touch(i);
    }
    assert_eq!(t.list(), &[5, 3, 900, 0]);
    t.reset();
    assert!(t.list().is_empty());
    t.touch(5);
    assert_eq!(t.list(), &[5]);
}

#[test]
fn the_seed_hint_buffer_holds_64_and_then_overflows() {
    let h = SeedHints::new();
    for i in 0..SEED_HINTS as u32 {
        h.push(i);
    }
    assert_eq!(h.snapshot(), ((0..64).collect(), false));
    h.push(99);
    assert!(h.snapshot().1, "a 65th hint sets the overflow flag");
    h.drain(|idx, ovf| assert!(ovf && idx.len() == 64));
    assert_eq!(h.snapshot(), (vec![], false), "drain empties the buffer");
}

// @spec NC-ZOO-PETRI-SIM-032
#[test]
fn clearing_the_only_bit_of_a_word_clears_its_summary_bit_and_iteration_skips_the_word() {
    let mut b = LiveBitmap::new(3 * 4096);
    b.set(64 * 70 + 5); // word 70, summary word 1 bit 6
    b.set(9000);
    b.clear(64 * 70 + 5);
    assert_eq!(b.words()[70], 0);
    assert_eq!(b.summary()[1] >> 6 & 1, 0, "the summary bit of the emptied word is 0");
    let mut cur = 0;
    assert_eq!(b.pop_lowest(&mut cur), Some(9000), "the emptied word is skipped");
    assert_eq!(b.pop_lowest(&mut cur), None);
}
