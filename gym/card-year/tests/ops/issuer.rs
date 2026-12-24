// lane: ops
//! `card.issuer` called directly (`engine-design.md` §3.3), with slots no run would reach and records
//! `card.edge` would have rejected. `intake.rs` has the rules' cases one by one; here the slot writes are
//! compared, byte for byte, with §5.1 to §5.5 written down once more over the bytes of the slot.

use crate::support::*;
use nanocrick::{Verdict, WireRecord};
use nc_datagen::SplitMix64;

const APPROVED: u8 = 1;
const FUNDS: u8 = 2;
const NOT_OPEN: u8 = 3;
const NO_ROUTE: u8 = 4;

/// A decision leg with the route result `card.network` would leave.
fn decision(w: &World, a: u32, n: u32, x: i64, route: u8) -> WireRecord {
    let mut r = w.leg(AUTH_DECIDE, a, n, x);
    r.op_scratch[1] = route;
    r
}

/// §5.2 and §5.3 over the bytes of an AUTH slot. `None` for the code: the leg reached no decision.
fn decided(slot: &[u8; 64], n: u32, x: i64, route: u8) -> ([u8; 64], Verdict, Option<u8>) {
    let auth = Auth::read(slot);
    let mut after = *slot;
    let i = i128::from(n) - i128::from(auth.window_base);
    if i < 0 {
        return (after, DROP, None);
    }
    let next = u32::from(auth.window_next).max(n + 1) as u16;
    if i >= 16 {
        after[4..6].copy_from_slice(&next.to_le_bytes());
        return (after, DROP, None);
    }
    if auth.decision_log >> (4 * i) & 0xF != 0 {
        return (after, DROP, None);
    }
    let left = i128::from(auth.open_to_buy) - i128::from(auth.holds_window);
    let code = if route != 1 {
        NO_ROUTE
    } else if auth.status != 1 {
        NOT_OPEN
    } else if i128::from(x) > left {
        FUNDS
    } else {
        APPROVED
    };
    after[4..6].copy_from_slice(&next.to_le_bytes());
    after[16..24].copy_from_slice(&(auth.decision_log | u64::from(code) << (4 * i)).to_le_bytes());
    if code == APPROVED {
        let holds = (i128::from(auth.holds_window) + i128::from(x)).rem_euclid(1 << 32) as u32;
        after[28..32].copy_from_slice(&holds.to_le_bytes());
        return (after, EMIT, Some(code));
    }
    (after, DROP, Some(code))
}

// @spec NC-GYM-CARD-ENGINE-OPS-016
#[test]
#[ignore = "needs lane wire"]
fn an_opening_writes_status_cycle_day_limit_and_open_to_buy_of_a_closed_account_and_nothing_else() {
    let w = World::small();
    let mut b = Bench::issuer(&w);
    let mut rng = SplitMix64::new(16);
    for _ in 0..5_000 {
        let mut slot = any_slot(&mut rng);
        let limit = 1 + (rng.next() % 99_999_999) as i64;
        let day = 1 + (rng.next() % 28) as u8;
        let r = w.opening(below(&mut rng, 5), limit, day);

        slot[0] = 0;
        let mut expected = slot;
        expected[0] = 1;
        expected[1] = day;
        let sum = (u64_at(&slot, 8) as i64).wrapping_add(limit);
        expected[8..16].copy_from_slice(&sum.to_le_bytes());
        expected[24..28].copy_from_slice(&(limit as u32).to_le_bytes());
        assert_eq!(b.call(&r, &slot).slot, expected);

        slot[0] = 1;
        assert_eq!(b.call(&r, &slot).slot, slot, "a repeated opening changes nothing");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-017, NC-GYM-CARD-ENGINE-OPS-022, NC-GYM-CARD-ENGINE-OPS-023
#[test]
#[ignore = "needs lane wire"]
fn a_decision_leg_changes_the_slot_and_is_answered_as_the_two_tables_say_for_any_slot() {
    let w = World::small();
    let mut b = Bench::issuer(&w);
    let mut rng = SplitMix64::new(17);
    // How often each outcome came up: no decision, and codes 1 to 4.
    let mut seen = [0u32; 5];
    for _ in 0..60_000 {
        let n = below(&mut rng, 40);
        let x = pick(&mut rng, &[1, 500, 12_345, 99_999_999]);
        let holds = pick(&mut rng, &[0, 1, 700, 1_599_999_984, u32::MAX]);
        let edge_of_funds = x + i64::from(holds);
        let mut slot = any_slot(&mut rng);
        slot[0] = pick(&mut rng, &[0, 1, 1, 1, 2, u8::MAX]);
        let base = pick(&mut rng, &[0, n as u16, n.saturating_sub(15) as u16, n.saturating_sub(16) as u16, n as u16 + 1, 65_530, u16::MAX]);
        slot[2..4].copy_from_slice(&base.to_le_bytes());
        let next = pick(&mut rng, &[0, n as u16, n as u16 + 1, n as u16 + 2, u16::MAX]);
        slot[4..6].copy_from_slice(&next.to_le_bytes());
        let otb = pick(&mut rng, &[i64::MIN, -1, 0, edge_of_funds - 1, edge_of_funds, edge_of_funds + 1, i64::MAX]);
        slot[8..16].copy_from_slice(&otb.to_le_bytes());
        let log = pick(&mut rng, &[0, 0, u64::MAX, 0x1234_1234_1234_1234, 0x0F0F_0F0F_0F0F_0F0F, 0xF0F0_F0F0_F0F0_F0F0]);
        slot[16..24].copy_from_slice(&log.to_le_bytes());
        slot[28..32].copy_from_slice(&holds.to_le_bytes());
        let route = pick(&mut rng, &[1, 1, 1, 2]);

        let r = decision(&w, below(&mut rng, 5), n, x, route);
        let (expected, verdict, code) = decided(&slot, n, x, route);
        let did = b.call(&r, &slot);
        assert_eq!((did.slot, did.verdict), (expected, verdict), "n {n}, x {x}, route {route}, slot {:?}", Auth::read(&slot));
        seen[usize::from(code.unwrap_or(0))] += 1;
    }
    assert!(seen.iter().all(|&k| k > 500), "every outcome is exercised: {seen:?}");
}

// @spec NC-GYM-CARD-ENGINE-OPS-018
#[test]
#[ignore = "needs lane wire"]
fn the_routing_test_passes_on_scratch_value_1_and_fails_on_every_other() {
    let w = World::small();
    let mut b = Bench::issuer(&w);
    let slot = Auth::open(50_000).bytes();
    for route in 0..=u8::MAX {
        let did = b.call(&decision(&w, 0, 0, 100, route), &slot);
        let (code, verdict) = if route == 1 { (APPROVED, EMIT) } else { (NO_ROUTE, DROP) };
        assert_eq!((Auth::read(&did.slot).decision_log, did.verdict), (u64::from(code), verdict), "op_scratch[1] = {route}");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-019
#[test]
#[ignore = "needs lane wire"]
fn card_issuer_ignores_the_issuer_field_of_a_decision_leg() {
    let w = World::small();
    let mut b = Bench::issuer(&w);
    let slot = Auth::open(50_000).bytes();
    for route in [1, 2] {
        // Account 0 is held by issuer 1.
        let reference = b.call(&decision(&w, 0, 0, 100, route), &slot);
        for issuer in 0..=u16::MAX {
            let mut r = decision(&w, 0, 0, 100, route);
            set_u16(&mut r, 14, issuer);
            let did = b.call(&r, &slot);
            assert_eq!((did.verdict, did.slot), (reference.verdict, reference.slot), "issuer {issuer}, route {route}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-020
#[test]
#[ignore = "needs lane wire"]
fn a_record_leg_writes_its_five_fields_once_for_any_slot() {
    let w = World::small();
    let mut b = Bench::issuer(&w);
    let mut rng = SplitMix64::new(20);
    for _ in 0..5_000 {
        let x = 1 + (rng.next() % 99_999_999) as i64;
        let (merchant, mcc) = (rng.next() as u32, rng.next() as u16);
        let second = below(&mut rng, 61 * 86_400);
        let r = edited(&w.leg(AUTH_RECORD, below(&mut rng, 5), below(&mut rng, 40), x), |r| {
            set_u32(r, 8, merchant);
            set_u16(r, 12, mcc);
            r.timestamp_ns = w.open_ns() + u64::from(second) * SECOND + rng.next() % SECOND;
        });
        let mut slot = any_slot(&mut rng);

        slot[0] &= !1;
        let mut expected = slot;
        expected[0] |= 1;
        expected[2..4].copy_from_slice(&mcc.to_le_bytes());
        expected[4..8].copy_from_slice(&(x as u32).to_le_bytes());
        expected[8..12].copy_from_slice(&second.to_le_bytes());
        expected[12..16].copy_from_slice(&merchant.to_le_bytes());
        assert_eq!(b.call(&r, &slot).slot, expected);

        slot[0] |= 1;
        assert_eq!(b.call(&r, &slot).slot, slot, "a repeated record leg changes nothing");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-021
#[test]
#[ignore = "needs lane wire"]
fn a_clearing_writes_its_three_fields_once_for_any_slot() {
    let w = World::small();
    let mut b = Bench::issuer(&w);
    let mut rng = SplitMix64::new(21);
    for _ in 0..5_000 {
        let x = 1 + (rng.next() % 99_999_999) as i64;
        let second = below(&mut rng, 61 * 86_400);
        let r = edited(&w.leg(CLEARING, below(&mut rng, 5), below(&mut rng, 40), x), |r| {
            set_u32(r, 8, rng.next() as u32);
            r.timestamp_ns = w.open_ns() + u64::from(second) * SECOND + rng.next() % SECOND;
        });
        let mut slot = any_slot(&mut rng);

        slot[0] &= !2;
        let mut expected = slot;
        expected[0] |= 2;
        expected[16..20].copy_from_slice(&(x as u32).to_le_bytes());
        expected[20..24].copy_from_slice(&second.to_le_bytes());
        assert_eq!(b.call(&r, &slot).slot, expected);

        slot[0] |= 2;
        assert_eq!(b.call(&r, &slot).slot, slot, "a second presentment changes nothing");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-024
#[test]
#[ignore = "needs lane wire"]
fn openings_record_legs_and_clearings_are_dropped_whether_or_not_they_change_the_slot() {
    let w = World::small();
    let mut b = Bench::issuer(&w);
    let mut rng = SplitMix64::new(24);
    for (kind, bit) in [(ACCOUNT_OPEN, 1), (AUTH_RECORD, 1), (CLEARING, 2)] {
        let (mut changed, mut unchanged) = (0, 0);
        for _ in 0..2_000 {
            let mut slot = any_slot(&mut rng);
            slot[0] = pick(&mut rng, &[0, bit]);
            let did = b.call(&w.record(kind, 2, 7, 12_345), &slot);
            assert_eq!(did.verdict, DROP, "kind {kind}");
            if did.slot == slot {
                unchanged += 1;
            } else {
                changed += 1;
            }
        }
        assert!(changed > 500 && unchanged > 500, "kind {kind}: {changed} changed, {unchanged} did not");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-035, NC-GYM-CARD-ENGINE-OPS-036
#[test]
#[ignore = "needs lane wire"]
fn a_record_of_no_known_kind_is_dropped_and_changes_nothing() {
    let w = World::small();
    let mut b = Bench::issuer(&w);
    let mut rng = SplitMix64::new(35);
    for code in (0..=u16::MAX).filter(|c| !KINDS.contains(c)) {
        let base = decision(&w, 2, 7, 100, 1);
        let mut r = edited(&base, |r| r.category_code = code);
        r.op_scratch = base.op_scratch;
        for slot in [Auth::open(50_000).bytes(), any_slot(&mut rng)] {
            let did = b.call(&r, &slot);
            assert_eq!(did.verdict, DROP, "category_code {code}");
            assert_eq!(did.slot, slot, "category_code {code}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-025, NC-GYM-CARD-ENGINE-OPS-026, NC-GYM-CARD-RULES-WIRE-113
#[test]
#[ignore = "needs lane wire"]
fn slot_bytes_32_to_63_neither_matter_nor_change() {
    let w = World::small();
    let mut b = Bench::issuer(&w);
    let mut rng = SplitMix64::new(25);
    for _ in 0..10_000 {
        let mut r = w.any_record(&mut rng);
        r.op_scratch[1] = pick(&mut rng, &[1, 1, 2]);
        let mut slot = any_slot(&mut rng);
        slot[32..].fill(0);
        let quiet = b.call(&r, &slot);
        for fill in [0xFF, rng.next() as u8] {
            let mut noisy = slot;
            noisy[32..].fill(fill);
            let did = b.call(&r, &noisy);
            assert_eq!((did.verdict, &did.slot[..32]), (quiet.verdict, &quiet.slot[..32]));
            assert!(did.slot[32..].iter().all(|x| *x == fill), "bytes 32 to 63 changed");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-030, NC-GYM-CARD-RULES-WIRE-021
#[test]
#[ignore = "needs lane wire"]
fn sums_wrap_at_the_width_of_the_field_they_are_stored_in() {
    let w = World::small();
    let mut b = Bench::issuer(&w);

    // open_to_buy, i64: MAX - 9 + 50,000 is 49,990 past MIN.
    let slot = Auth { open_to_buy: i64::MAX - 9, ..Auth::default() };
    let did = b.call(&w.opening(0, 50_000, 15), &slot.bytes());
    assert_eq!(Auth::read(&did.slot), Auth { status: 1, cycle_day: 15, open_to_buy: i64::MIN + 49_990, credit_limit: 50_000, ..Auth::default() });

    // holds_window, u32: 2^32 - 10 + 30 is 20.
    let slot = Auth { open_to_buy: i64::MAX, holds_window: u32::MAX - 9, ..Auth::open(0) };
    let did = b.call(&decision(&w, 0, 0, 30, 1), &slot.bytes());
    assert_eq!(did.verdict, EMIT);
    assert_eq!(Auth::read(&did.slot), Auth { holds_window: 20, window_next: 1, decision_log: 1, ..slot });
}

// @spec NC-GYM-CARD-ENGINE-OPS-037, NC-GYM-CARD-RULES-WIRE-117
#[test]
#[ignore = "needs lane wire"]
fn the_window_of_the_decision_log_is_not_cut_off_where_window_base_plus_16_passes_65_535() {
    let w = World::deep();
    let mut b = Bench::issuer(&w);
    let slot = Auth { window_base: 65_530, window_next: 65_530, ..Auth::open(50_000) };
    // Entries 0 to 4 of the log, the last requests the account can make.
    for i in 0..5u32 {
        let did = b.call(&decision(&w, 0, 65_530 + i, 100, 1), &slot.bytes());
        assert_eq!(did.verdict, EMIT, "request {}", 65_530 + i);
        let expected = Auth { window_next: (65_531 + i) as u16, decision_log: 1 << (4 * i), holds_window: 100, ..slot };
        assert_eq!(Auth::read(&did.slot), expected);
    }
    // Lower numbers are late, also those a 16-bit difference would place in the log or beyond it.
    for n in [0, 5, 9, 10, 12, 30_000, 65_529] {
        let did = b.call(&decision(&w, 0, n, 100, 1), &slot.bytes());
        assert_eq!((did.verdict, did.slot), (DROP, slot.bytes()), "request {n}");
    }
}

/// Assumes the reading of `OPS-037`: the difference is exact, also where 64 bits cannot hold it.
/// `AUTH-029` says "as signed 64-bit integers"; the two differ only within 2^32 of `i64::MIN`.
// @spec NC-GYM-CARD-ENGINE-OPS-037, NC-GYM-CARD-RULES-AUTH-029
#[test]
#[ignore = "needs lane wire"]
fn what_is_left_is_an_exact_difference_even_next_to_the_least_open_to_buy() {
    let w = World::small();
    let mut b = Bench::issuer(&w);
    for open_to_buy in [i64::MIN, i64::MIN + 1, i64::MIN + 700, i64::from(u32::MAX) + i64::MIN] {
        for holds_window in [701, u32::MAX] {
            let slot = Auth { open_to_buy, holds_window, ..Auth::open(0) };
            let did = b.call(&decision(&w, 0, 0, 1, 1), &slot.bytes());
            assert_eq!(did.verdict, DROP, "open_to_buy {open_to_buy}, holds {holds_window}");
            assert_eq!(Auth::read(&did.slot), Auth { window_next: 1, decision_log: 2, ..slot });
        }
    }
}
