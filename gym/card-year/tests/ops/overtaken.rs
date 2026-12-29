// lane: ops
//! `card.network` at rules version 3 (`rules-design.md` §5.6): a payment that a higher number has overtaken, and the
//! numbers owed, which lie above `payments_window` in the same six bytes. What the operator leaves is held against
//! a list of the numbers that have come. The three operators are held against version 2 where the two agree.

use crate::obligations::{records, NAMES};
use crate::pipeline::{mixed, run, Shape};
use crate::support::*;
use nanocrick::WireRecord;
use nc_datagen::SplitMix64;
use std::collections::BTreeSet;

const MAX: i64 = 99_999_999;
/// What `payments_window` wraps at.
const WINDOW: u64 = 1 << 43;

fn small() -> World {
    World::small().at(3)
}

/// The slot with `payments_window` (bits 0 to 42 from byte 32), `payments_owed` (bits 43 to 47) and `payment_next`.
fn with_owed(slot: &[u8; 64], window: u64, owed: u8, next: u16) -> [u8; 64] {
    assert!(window < WINDOW && owed < 32);
    with_payments(slot, window | u64::from(owed) << 43, next)
}
/// The three back.
fn owed_of(slot: &[u8; 64]) -> (u64, u8, u16) {
    let (six, next) = payments_of(slot);
    (six % WINDOW, (six >> 43) as u8, next)
}

/// An account as the rules speak of it: the numbers of the payments that have come, and the cents taken.
#[derive(Clone, Default)]
struct History {
    came: BTreeSet<u16>,
    window: u64,
}

impl History {
    /// §5.6: a number that came before is a repeat, and one more than 5 below the highest is lost. Any other is taken.
    fn take(&mut self, m: u16, cents: i64) {
        let lost = self.came.last().is_some_and(|&high| u32::from(m) + 5 < u32::from(high));
        if self.came.insert(m) && !lost {
            self.window += cents as u64;
        }
    }
    fn slot(&self) -> [u8; 64] {
        let Some(&high) = self.came.last() else { return [0; 64] };
        let owed = (0..5).filter(|&k| high > k && !self.came.contains(&(high - 1 - k))).map(|k| 1 << k).sum();
        with_owed(&[0; 64], self.window, owed, high + 1)
    }
}

/// Every order of five payments with numbers of 0 to 8, repeats included, from an account without a payment.
// @spec NC-GYM-CARD-RULES-AUTH-055, NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-057, NC-GYM-CARD-RULES-AUTH-073, NC-GYM-CARD-RULES-AUTH-074, NC-GYM-CARD-RULES-WIRE-149
#[test]
fn every_sequence_of_five_low_numbers_leaves_what_a_list_of_the_numbers_says() {
    let w = small();
    let mut b = Bench::network(&w);
    // Amounts by place, so that a sum tells which payments are in it.
    fn go(w: &World, b: &mut Bench, told: &History, sequence: &mut Vec<u16>) -> u32 {
        if sequence.len() == 5 {
            return 1;
        }
        let mut n = 0;
        for m in 0..9 {
            let mut next = told.clone();
            let cents = 10i64.pow(sequence.len() as u32);
            next.take(m, cents);
            sequence.push(m);
            let did = b.call(&w.payment(1, m, cents), &told.slot());
            assert_eq!((did.verdict, owed_of(&did.slot)), (PASS, owed_of(&next.slot())), "numbers {sequence:?}");
            assert_eq!(did.slot, next.slot());
            n += go(w, b, &next, sequence);
            sequence.pop();
        }
        n
    }
    assert_eq!(go(&w, &mut b, &History::default(), &mut Vec::new()), 9u32.pow(5));
}

/// Long lives of an account through the chain: numbers near the highest one, jumps, repeats, the last numbers there
/// are, and steps that credit the window.
// @spec NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050, NC-GYM-CARD-RULES-AUTH-052, NC-GYM-CARD-RULES-AUTH-053, NC-GYM-CARD-ENGINE-OPS-039
// @spec NC-GYM-CARD-RULES-AUTH-055, NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-057, NC-GYM-CARD-RULES-AUTH-073, NC-GYM-CARD-RULES-AUTH-074, NC-GYM-CARD-RULES-WIRE-149, NC-GYM-CARD-ENGINE-OPS-051
#[test]
fn long_streams_of_numbers_near_the_highest_leave_what_a_list_of_the_numbers_says() {
    let mut rng = SplitMix64::new(0x55);
    let (mut late, mut lost, mut repeats) = (0, 0, 0);
    for life in 0..200 {
        let mut rig = Rig::new(small());
        let w = rig.world;
        let mut told = History::default();
        let mut high = i64::from(pick(&mut rng, &[0u16, 0, 3, 255, 32_767, 65_400, 65_520]));
        for _ in 0..150 {
            let m = (high + pick(&mut rng, &[1, 1, 1, 2, 3, 5, 6, 7, 40, 0, -1, -1, -2, -2, -3, -4, -5, -5, -6, -7, -60])).clamp(0, 65_534) as u16;
            let cents = 1 + i64::from(below(&mut rng, MAX as u32));
            if let Some(&top) = told.came.last() {
                match (told.came.contains(&m), i64::from(top) - i64::from(m)) {
                    (true, _) => repeats += 1,
                    (_, 1..=5) => late += 1,
                    (_, 6..) => lost += 1,
                    _ => {}
                }
            }
            told.take(m, cents);
            high = high.max(i64::from(m));
            assert_eq!(rig.apply(&w.payment(3, m, cents)), Fate::Dropped, "life {life}: no egress and no dead letter");
            let slot = rig.table.read_slot(w.ledger(3));
            assert_eq!(owed_of(&slot), owed_of(&told.slot()), "life {life}, number {m}");
            assert_eq!(slot, told.slot());
            if rng.next() % 8 == 0 {
                told.window = 0;
                rig.table.write_slot(w.ledger(3), &told.slot());
            }
        }
    }
    assert!(late > 1_000 && lost > 500 && repeats > 1_000, "{late} late, {lost} lost, {repeats} repeats");
}

/// A number below 0 is never owed, from every start of an account.
// @spec NC-GYM-CARD-RULES-AUTH-055, NC-GYM-CARD-RULES-WIRE-149
#[test]
fn a_first_payment_owes_the_numbers_from_0_on_and_none_below() {
    let w = small();
    let mut b = Bench::network(&w);
    for (m, owed) in [(0, 0), (1, 1), (2, 3), (3, 7), (4, 15), (5, 31), (6, 31), (255, 31), (32_768, 31), (65_533, 31)] {
        assert_eq!(b.call(&w.payment(0, m, 1_000), &[0; 64]).slot, with_owed(&[0; 64], 1_000, owed, m + 1), "number {m}");
    }
}

/// For each value of `payments_owed` and each number from seven below `payment_next` to seven above it.
// @spec NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-057, NC-GYM-CARD-ENGINE-OPS-051, NC-GYM-CARD-ENGINE-OPS-041, NC-GYM-CARD-ENGINE-OPS-053
#[test]
fn any_owed_marks_move_with_the_number_and_the_other_bytes_of_the_slot_count_for_nothing() {
    let w = small();
    let mut b = Bench::network(&w);
    let mut rng = SplitMix64::new(56);
    for owed in 0..32u8 {
        for m in 93..=107u16 {
            for window in [0, 1_000, WINDOW - 1] {
                // The five numbers below 99, the highest so far, from the nearest: true where owed.
                let mut marks: Vec<bool> = (0..5).map(|k| owed >> k & 1 == 1).collect();
                let (mut taken, mut next) = (true, 100);
                if m >= 100 {
                    // 99 has come, the numbers between have not.
                    marks.insert(0, false);
                    (100..m).for_each(|_| marks.insert(0, true));
                    next = m + 1;
                } else {
                    match marks.get_mut(98usize.wrapping_sub(m.into())) {
                        Some(mark) if *mark => *mark = false,
                        _ => taken = false,
                    }
                }
                let marks = (0..5).map(|k| u8::from(marks[k]) << k).sum();
                let sum = if taken { (window + 12_345) % WINDOW } else { window };
                for noise in [[0; 64], [0xFF; 64], any_slot(&mut rng)] {
                    let mut new = Bench::network(&w);
                    for b in [&mut b, &mut new] {
                        let did = b.call(&w.payment(2, m, 12_345), &with_owed(&noise, window, owed, 100));
                        assert_eq!(owed_of(&did.slot), (sum, marks, next), "owed {owed:05b}, number {m}, window {window}");
                        assert_eq!(did.slot, with_owed(&noise, sum, marks, next));
                    }
                }
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-053, NC-GYM-CARD-ENGINE-OPS-030
#[test]
fn a_full_window_wraps_at_43_bits_and_carries_nothing_into_the_owed_numbers() {
    let w = small();
    let mut b = Bench::network(&w);
    for (window, x, after) in [(WINDOW - 1, 1, 0), (WINDOW - 1, MAX, 99_999_998), (WINDOW - 10, 30, 20), (WINDOW - 2, 1, WINDOW - 1)] {
        let full = with_owed(&[0xA5; 64], window, 31, 50);
        // In turn: 49 has come, so the numbers owed move up and the farthest goes.
        assert_eq!(b.call(&w.payment(0, 50, x), &full).slot, with_owed(&full, after, 30, 51));
        // Out of turn, the nearest and the farthest.
        assert_eq!(b.call(&w.payment(0, 48, x), &full).slot, with_owed(&full, after, 30, 50));
        assert_eq!(b.call(&w.payment(0, 44, x), &full).slot, with_owed(&full, after, 15, 50));
        // With no number owed a carry would show as one.
        assert_eq!(b.call(&w.payment(0, 7, x), &with_owed(&full, window, 0, 7)).slot, with_owed(&full, after, 0, 8));
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-WIRE-148
#[test]
fn a_window_of_43_payments_of_the_greatest_amount_beside_owed_numbers_is_their_sum() {
    let w = small();
    let mut b = Bench::network(&w);
    let mut slot = [0; 64];
    // 0 to 4 never come before the end; the last of them is still in reach of 9 and no longer of 10.
    for m in 5..48 {
        slot = b.call(&w.payment(0, m, MAX), &slot).slot;
        let owed = [31, 30, 28, 24, 16].get(usize::from(m) - 5).copied().unwrap_or(0);
        assert_eq!(slot, with_owed(&[0; 64], (u64::from(m) - 4) * 99_999_999, owed, m + 1), "number {m}");
    }
    assert_eq!(owed_of(&slot).0, 4_299_999_957);
}

// @spec NC-GYM-CARD-ENGINE-OPS-052, NC-GYM-CARD-ENGINE-OPS-047
#[test]
fn the_greatest_numbers_neither_panic_nor_leave_the_eight_bytes_of_the_payments() {
    let w = small();
    let mut b = Bench::network(&w);
    assert_eq!(b.call(&w.payment(0, 65_534, 1_000), &[0; 64]).slot, with_owed(&[0; 64], 1_000, 31, 65_535));
    // `card.edge` rejects 65,535; a direct call may store the wrapped successor or nothing.
    for (owed, next) in [(0, 0), (31, 0), (0, 7), (31, 65_530), (0, 65_534), (31, 65_535)] {
        for m in [65_535, 65_534] {
            let before = with_owed(&[0x5A; 64], WINDOW - 1, owed, next);
            let did = b.call(&w.payment(0, m, MAX), &before);
            assert_eq!(did.verdict, PASS);
            assert!(m < 65_535 || [0, next].contains(&owed_of(&did.slot).2), "payment_next {next} became {}", owed_of(&did.slot).2);
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-054, NC-GYM-CARD-ENGINE-OPS-050
#[test]
fn numbers_in_order_never_set_a_mark_and_leave_the_bytes_of_version_2() {
    let (two, three) = (World::small().at(2), small());
    let (mut at_2, mut at_3) = (Bench::network(&two), Bench::network(&three));
    let mut slot = [0; 64];
    for m in 0..=65_534 {
        let x = if m < 60_000 { MAX } else { 1 };
        for r in [three.payment(4, m, x), three.payment(4, m, 7), three.payment(4, m / 2, 7)] {
            let did = at_3.call(&r, &slot);
            assert_eq!(did, at_2.call(&r, &slot), "number {m}");
            slot = did.slot;
        }
        assert_eq!((owed_of(&slot).1, owed_of(&slot).2), (0, m + 1));
    }
}

/// Every operator, any record, any slot: what version 2 does, but for a payment above `payment_next` and for a window
/// that reaches into the five high bits.
// @spec NC-GYM-CARD-ENGINE-OPS-050, NC-GYM-CARD-ENGINE-OPS-044, NC-GYM-CARD-ENGINE-OPS-014, NC-GYM-CARD-ENGINE-OPS-036, NC-GYM-CARD-ENGINE-OPS-042, NC-GYM-CARD-ENGINE-OPS-043
#[test]
fn the_operators_do_at_version_3_what_they_do_at_version_2_but_for_payments_out_of_turn() {
    let two = World::small().at(2);
    for three in [small(), World::small().with_fees(3, 3_000, 4_100), World::small().with_fees(3, 65_535, 65_535)] {
        for ((mut at_2, mut at_3), name) in Bench::all(&two).into_iter().zip(Bench::all(&three)).zip(NAMES) {
            let mut rng = SplitMix64::new(50);
            let mut payments = 0;
            for (r, mut slot) in records(&three, 50, 30_000) {
                if r.category_code == PAYMENT {
                    let m = u16::from_le_bytes([r.payload[4], r.payload[5]]);
                    // In turn, or a number below: a repeat, since no number is owed.
                    slot = with_payments(&slot, rng.next() % (WINDOW - 100_000_000), pick(&mut rng, &[m, m.saturating_add(1), u16::MAX]));
                    payments += 1;
                    if r.primary_value < 0 || r.primary_value > MAX {
                        continue;
                    }
                }
                assert_eq!(at_3.call(&r, &slot), at_2.call(&r, &slot), "{name}, category_code {}", r.category_code);
            }
            assert!(payments > 3_000);
            for code in 0..=u16::MAX {
                for base in [three.payment(2, 0, 100), three.leg(AUTH_DECIDE, 2, 7, 100)] {
                    let r = edited(&base, |r| r.category_code = code);
                    // As a payment, the leg has a number other than 0 too.
                    let slot = with_payments(&[0; 64], 0, u16::from_le_bytes([r.payload[4], r.payload[5]]));
                    assert_eq!(at_3.call(&r, &slot), at_2.call(&r, &slot), "{name}, category_code {code}");
                }
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-033, NC-GYM-CARD-ENGINE-OPS-047, NC-GYM-CARD-ENGINE-OPS-027, NC-GYM-CARD-ENGINE-OPS-028, NC-GYM-CARD-ENGINE-OPS-034, NC-GYM-CARD-ENGINE-OPS-051
#[test]
fn at_version_3_no_operator_panics_or_depends_on_the_epoch_or_on_earlier_records() {
    for (seed, w) in [(1, World::small()), (2, World::deep()), (3, World::wide()), (4, World::new(1, 1, 1, 1, 1, 1))] {
        let w = w.at(3);
        for k in 0..3 {
            let mut used = Bench::all(&w).into_iter().nth(k).unwrap();
            let allowed: &[u8] = [&[PASS, REJECT][..], &[PASS], &[EMIT, DROP]][k];
            for (r, slot) in records(&w, 90 + seed, 8_000) {
                let reference = Bench::all(&w).into_iter().nth(k).unwrap().call(&r, &slot);
                assert!(allowed.contains(&reference.verdict), "{} returned {}", NAMES[k], reference.verdict);
                for epoch in [0, 1, u64::MAX] {
                    assert_eq!(used.call_at(&r, &slot, epoch), reference, "{}, epoch {epoch}", NAMES[k]);
                }
            }
        }
    }
}

/// Late, repeated and lost payments of several accounts among other records, in every partition.
// @spec NC-GYM-CARD-ENGINE-OPS-032, NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-074
#[test]
fn in_the_engine_every_partition_leaves_the_table_of_the_rules_and_ownership_holds() {
    let w = small();
    for seed in 0..3 {
        let stream = mixed(&w, seed, 5_000);
        let mut told = vec![History::default(); 5];
        let mut edge = Bench::edge(&w);
        for r in stream.iter().filter(|r| r.category_code == PAYMENT && r.status_flag == 1) {
            if host_accepts(r) && edge.verdict(r) == PASS {
                told[(r.domain_id - w.ledger(0)) as usize].take(u16::from_le_bytes([r.payload[4], r.payload[5]]), r.primary_value);
            }
        }
        for (i, partition) in [&[3][..], &[2, 1], &[1, 2], &[1, 1, 1]].into_iter().enumerate() {
            let shape = Shape { partition, batch: 64, ring: 16, verify: true };
            let ran = run(&format!("overtaken-{seed}-{i}"), &w, &stream, shape);
            for (a, told) in (0..).zip(&told) {
                let slot: [u8; 64] = ran.table[w.ledger(a) as usize * 64..][..64].try_into().unwrap();
                assert_eq!(owed_of(&slot), owed_of(&told.slot()), "seed {seed}, {shape:?}, account {a}");
            }
        }
    }
}

/// Whether the CRC a record says it has is its own: `any_record` breaks some.
fn host_accepts(r: &WireRecord) -> bool {
    r.record_flags & 1 == 0 || r.record_crc32 == nc_abi::record_crc32(r)
}
