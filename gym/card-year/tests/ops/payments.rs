// lane: ops
//! Rules version 2, and versions 3 and 4 where they do the same (what they do otherwise is in `overtaken.rs`): a `PAYMENT` in `card.edge` (`rules-design.md` §3.4), in `card.network` (§5.6 there),
//! in `card.issuer`, in the chain and in the engine, and what version 1 makes of `category_code` 5.
//! Records and slots are built by hand (`support.rs`), nothing here comes out of `wire`.

use crate::obligations::{records, NAMES};
use crate::pipeline::{as_dead, as_egress, mixed, run, Shape, SHAPES};
use crate::support::*;
use nanocrick::WireRecord;
use nc_datagen::SplitMix64;

const MAX: i64 = 99_999_999;

/// Five accounts at version 2: AUTH 1 to 5, LEDGER 6 to 10, STATEMENT 11 to 20, APPROVAL 21 to 220.
fn small() -> World {
    World::small().at(2)
}
/// The same accounts at the versions that have a `PAYMENT`: where a requirement speaks of version 2 or higher.
fn from_2_on() -> [World; 3] {
    [small(), small().at(3), small().at(4)]
}
/// Close to the greatest number of accounts the id plan holds: AUTH from 1, LEDGER from 2^30, both to
/// `2A` = 2,147,483,646.
fn crowded() -> World {
    World::new((1 << 30) - 1, 21_184, 31, 1, 1, 1).at(2)
}

fn addressed(w: &World, domain: u32, account_slot: u32) -> WireRecord {
    edited(&w.payment(2, 7, 12_345), |r| {
        r.domain_id = domain;
        set_u32(r, 0, account_slot);
    })
}

/// Payments that each fail an application check of §3.4 and pass the host checks.
fn failing(w: &World) -> Vec<(String, WireRecord)> {
    let good = w.payment(2, 7, 12_345);
    let mut all = Vec::new();
    let mut unsealed = good;
    unsealed.record_flags = 0;
    all.push(("no CRC_PRESENT".to_string(), unsealed));
    for ts in [0, w.open_ns() - 1, w.end_ns(), u64::MAX] {
        all.push((format!("time {ts}"), edited(&good, |r| r.timestamp_ns = ts)));
    }
    for v in [0, -1, -MAX, i64::MIN, MAX + 1, i64::MAX, (1 << 32) + 1, i64::MIN + 5] {
        all.push((format!("primary_value {v}"), edited(&good, |r| r.primary_value = v)));
    }
    for bit in 0..64 {
        all.push((format!("secondary_value bit {bit}"), edited(&good, |r| r.secondary_value = 1 << bit)));
    }
    for domain in (0..221).filter(|d| !(6..=10).contains(d)) {
        all.push((format!("domain {domain}, account_slot 3"), addressed(w, domain, 3)));
        let agreeing = domain.wrapping_sub(5);
        all.push((format!("domain {domain}, account_slot {agreeing}"), addressed(w, domain, agreeing)));
    }
    for account_slot in (0..=221).filter(|s| *s != 3).chain([3 | 1 << 16, 3 | 1 << 31, u32::MAX - 4, u32::MAX]) {
        all.push((format!("domain 8, account_slot {account_slot}"), addressed(w, 8, account_slot)));
    }
    all.push(("payment_number 65,535".to_string(), edited(&good, |r| set_u16(r, 4, 65_535))));
    for at in 6..64 {
        for bit in 0..8 {
            all.push((format!("payload byte {at} bit {bit}"), edited(&good, |r| r.payload[at] = 1 << bit)));
        }
    }
    all
}

/// §5.6 over the bytes of a LEDGER slot.
fn taken_in(slot: &[u8; 64], m: u16, x: i64) -> [u8; 64] {
    let (window, next) = payments_of(slot);
    if m < next {
        return *slot;
    }
    with_payments(slot, (window + x as u64) % (1 << 48), (u32::from(m) + 1) as u16)
}

// ---- the inputs themselves ----

// @spec NC-GYM-CARD-RULES-WIRE-134, NC-GYM-CARD-ENGINE-OPS-007
#[test]
fn the_known_payment_record_is_what_these_tests_build_and_card_edge_accepts_it() {
    let known = from_hex(
        "09000000000000000090b0dce3d16d19 03000000050001a01027000000000000 0000000000000000efcdb29701000000 00000000000000000000000000000000
         01000000000000000000000000000000 00000000000000000000000000000000 00000000000000000000000000000000 00000000000000000000000000000000",
    );
    let w = World::new(2, 21_184, 31, 256, 4, 1).at(2);
    let built = edited(&w.payment(0, 0, 10_000), |r| (r.sequence_id, r.timestamp_ns) = (9, 1_832_351_400_000_000_000));
    assert!(bytes(&built) == bytes(&known), "the builder of these tests differs from the rules' record");
    assert_eq!(Bench::edge(&w).verdict(&known), PASS);
}

// ---- card.edge ----

// @spec NC-GYM-CARD-RULES-WIRE-134, NC-GYM-CARD-ENGINE-OPS-007, NC-GYM-CARD-ENGINE-OPS-009
#[test]
fn a_well_addressed_payment_is_accepted_at_every_bound_of_every_field_whatever_the_slot_holds() {
    for w in from_2_on() {
        let mut b = Bench::edge(&w);
        let mut rng = SplitMix64::new(134);
        for a in 0..5 {
            for m in [0, 1, 40, 32_768, 65_533, 65_534] {
                for amount in [1, 2, MAX - 1, MAX] {
                    for ts in [w.open_ns(), w.open_ns() + 1, w.end_ns() - 1] {
                        let r = edited(&w.payment(a, m, amount), |r| r.timestamp_ns = ts);
                        for slot in [[0; 64], [0xFF; 64], any_slot(&mut rng)] {
                            assert_eq!(b.call(&r, &slot).verdict, PASS, "account {a}, number {m}, amount {amount}, time {ts}");
                        }
                    }
                }
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-132, NC-GYM-CARD-RULES-WIRE-134
#[test]
fn payment_number_65_535_is_rejected_and_every_lower_one_is_accepted() {
    for w in from_2_on() {
        let mut b = Bench::edge(&w);
        for m in 0..=65_534 {
            assert_eq!(b.verdict(&w.payment(2, m, 12_345)), PASS, "payment_number {m}");
        }
        assert_eq!(b.verdict(&w.payment(2, 65_535, 12_345)), REJECT);
    }
}

/// Every payment here satisfies `account_slot + A = domain_id`, so that nothing but the range of
/// `domain_id` refuses it.
// @spec NC-GYM-CARD-RULES-WIRE-130, NC-GYM-CARD-ENGINE-OPS-049, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_payment_to_a_slot_that_is_no_ledger_slot_is_rejected_also_when_its_account_slot_agrees() {
    for version in [2, 3, 4] {
        for (w, a) in [(small().at(version), 5u32), (crowded().at(version), (1 << 30) - 1)] {
            let mut b = Bench::edge(&w);
            for domain in [a + 1, a + 2, 2 * a - 1, 2 * a] {
                assert_eq!(b.verdict(&addressed(&w, domain, domain - a)), PASS, "A {a}, LEDGER slot {domain}");
            }
            for domain in [a, 2 * a + 1, 2 * a + 2, 3 * a, 4 * a, u32::MAX - 1, u32::MAX] {
                assert_eq!(b.verdict(&addressed(&w, domain, domain - a)), REJECT, "A {a}, slot {domain}");
            }
        }
        let w = small().at(version);
        let mut b = Bench::edge(&w);
        for domain in 11..221 {
            assert_eq!(b.verdict(&addressed(&w, domain, domain - 5)), REJECT, "slot {domain}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-131, NC-GYM-CARD-ENGINE-OPS-046, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_payment_whose_account_slot_plus_a_is_not_its_domain_is_rejected_also_where_the_sum_passes_32_bits() {
    for version in [2, 3, 4] {
        let w = small().at(version);
        let mut b = Bench::edge(&w);
        for domain in 6..=10u32 {
            for account_slot in (0..=221u32).chain([1 << 16 | (domain - 5), 1 << 31 | (domain - 5), u32::MAX - 5, u32::MAX - 4, u32::MAX]) {
                let expected = if u64::from(account_slot) + 5 == u64::from(domain) { PASS } else { REJECT };
                assert_eq!(b.verdict(&addressed(&w, domain, account_slot)), expected, "domain {domain}, account_slot {account_slot}");
            }
        }
        // Below A the sum agrees only modulo 2^32: 2^32 - 5 + 5 is 0.
        for domain in 0..5u32 {
            assert_eq!(b.verdict(&addressed(&w, domain, domain.wrapping_sub(5))), REJECT, "domain {domain}");
        }
        let w = crowded().at(version);
        let mut b = Bench::edge(&w);
        let a = w.a;
        for (domain, account_slot, expected) in [
            (a + 1, 1, PASS),
            (2 * a, a, PASS),
            (2 * a, a - 1, REJECT),
            (a + 1, 0, REJECT),
            (a + 1, 2, REJECT),
            (2 * a, 2 * a, REJECT),
            (2 * a, u32::MAX, REJECT),
            (a + 1, u32::MAX - a, REJECT),
            (a - 1, u32::MAX, REJECT),
            (0, u32::MAX - a + 1, REJECT),
        ] {
            assert_eq!(b.verdict(&addressed(&w, domain, account_slot)), expected, "domain {domain}, account_slot {account_slot}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-130, NC-GYM-CARD-RULES-WIRE-131, NC-GYM-CARD-RULES-WIRE-134
#[test]
fn of_all_addresses_and_account_slots_exactly_one_pair_per_account_is_accepted() {
    for w in from_2_on() {
        let mut b = Bench::edge(&w);
        let mut accepted = Vec::new();
        for domain in 0..=230 {
            for account_slot in (0..=230).chain(u32::MAX - 6..=u32::MAX) {
                if b.verdict(&addressed(&w, domain, account_slot)) == PASS {
                    accepted.push((domain, account_slot));
                }
            }
        }
        assert_eq!(accepted, [(6, 1), (7, 2), (8, 3), (9, 4), (10, 5)]);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-133, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_payment_with_any_bit_set_in_record_bytes_70_to_127_is_rejected() {
    for w in from_2_on() {
        let mut b = Bench::edge(&w);
        let good = w.payment(2, 7, 12_345);
        assert_eq!(b.verdict(&good), PASS, "the unchanged record");
        for at in 6..64 {
            for bit in 0..8 {
                assert_eq!(b.verdict(&edited(&good, |r| r.payload[at] = 1 << bit)), REJECT, "payload byte {at} bit {bit}");
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-006, NC-GYM-CARD-RULES-WIRE-068, NC-GYM-CARD-RULES-WIRE-069, NC-GYM-CARD-RULES-WIRE-073, NC-GYM-CARD-RULES-WIRE-074, NC-GYM-CARD-RULES-WIRE-130, NC-GYM-CARD-RULES-WIRE-131, NC-GYM-CARD-RULES-WIRE-132, NC-GYM-CARD-RULES-WIRE-133
#[test]
fn a_payment_that_fails_any_one_check_is_rejected_though_the_unbroken_one_is_accepted() {
    for w in from_2_on() {
        let mut b = Bench::edge(&w);
        assert_eq!(b.verdict(&w.payment(2, 7, 12_345)), PASS, "the unbroken record");
        for (what, r) in failing(&w) {
            assert_eq!(b.verdict(&r), REJECT, "{what}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn every_category_code_but_1_to_5_is_rejected_at_version_2() {
    let w = small();
    let mut b = Bench::edge(&w);
    for base in KINDS_2 {
        let good = w.record(base, 2, 7, 12_345);
        assert_eq!(b.verdict(&good), PASS, "the unchanged record of kind {base}");
        for code in (0..=u16::MAX).filter(|c| !KINDS_2.contains(c)) {
            assert_eq!(b.verdict(&edited(&good, |r| r.category_code = code)), REJECT, "category_code {code}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-129, NC-GYM-CARD-ENGINE-OPS-038
#[test]
fn version_1_rejects_category_code_5_whatever_the_rest_of_the_record_holds() {
    let w = World::small();
    let mut b = Bench::edge(&w);
    for a in 0..5 {
        for m in [0, 1, 65_534, 65_535] {
            assert_eq!(b.verdict(&w.payment(a, m, 12_345)), REJECT, "what version 2 takes as payment {m} of account {a}");
        }
    }
    let mut rng = SplitMix64::new(129);
    for kind in KINDS {
        let r = edited(&w.record(kind, 2, 7, 12_345), |r| r.category_code = 5);
        assert_eq!(b.verdict(&r), REJECT, "the fields of kind {kind}");
    }
    for _ in 0..20_000 {
        let r = edited(&w.any_record(&mut rng), |r| r.category_code = 5);
        assert_eq!(b.call(&r, &any_slot(&mut rng)).verdict, REJECT);
    }
}

// ---- card.network ----

// @spec NC-GYM-CARD-ENGINE-OPS-039, NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050, NC-GYM-CARD-RULES-AUTH-051
#[test]
fn card_network_takes_a_payment_in_exactly_as_the_table_says_for_any_slot() {
    let w = small();
    let mut b = Bench::network(&w);
    let mut rng = SplitMix64::new(39);
    let (mut taken, mut left) = (0, 0);
    for _ in 0..40_000 {
        let m: u16 = pick(&mut rng, &[0, 1, 255, 256, 32_767, 32_768, 65_533, 65_534]);
        let next = pick(&mut rng, &[0, m.saturating_sub(1), m, m + 1, rng_u16(m), u16::MAX]);
        let window = pick(&mut rng, &[0, 1, MAX as u64, u64::from(u32::MAX), 1 << 32, 6_553_499_934_465]);
        let x = pick(&mut rng, &[1, 12_345, MAX]);
        let slot = with_payments(&any_slot(&mut rng), window, next);
        let did = b.call(&w.payment(below(&mut rng, 5), m, x), &slot);
        assert_eq!(did.slot, taken_in(&slot, m, x), "number {m}, amount {x}, window {window}, payment_next {next}");
        assert_eq!(did.verdict, PASS);
        if m < next {
            left += 1;
        } else {
            taken += 1;
        }
    }
    assert!(taken > 5_000 && left > 5_000, "both rows are exercised: {taken} and {left}");
}
/// A number unrelated to `m` in its low byte, for comparisons that look at one byte only.
fn rng_u16(m: u16) -> u16 {
    m.swap_bytes()
}

// @spec NC-GYM-CARD-RULES-AUTH-051, NC-GYM-CARD-ENGINE-OPS-039
#[test]
fn a_number_below_payment_next_changes_nothing_whatever_its_amount_and_the_number_itself_is_taken() {
    let mut rig = Rig::new(small());
    let w = rig.world;
    // Version 2 has no owed numbers: the high bits of a window that no stream reaches are money, too.
    for slot in [with_payments(&[0; 64], (1 << 48) - 1, 5), with_payments(&[0; 64], 777, 5)] {
        for m in 0..5 {
            for amount in [1, 777, MAX] {
                rig.table.write_slot(w.ledger(2), &slot);
                assert_eq!(rig.apply(&w.payment(2, m, amount)), Fate::Dropped);
                assert_eq!(rig.table.read_slot(w.ledger(2)), slot, "number {m}, amount {amount}");
            }
        }
    }
    rig.apply(&w.payment(2, 5, 1));
    assert_eq!(rig.table.read_slot(w.ledger(2)), with_payments(&[0; 64], 778, 6));
}

// @spec NC-GYM-CARD-ENGINE-OPS-041
#[test]
fn what_card_network_writes_for_a_payment_does_not_depend_on_the_other_bytes_of_the_slot() {
    let w = small();
    let mut b = Bench::network(&w);
    let mut rng = SplitMix64::new(41);
    for _ in 0..5_000 {
        let r = w.payment(below(&mut rng, 5), pick(&mut rng, &[0, 7, 8, 9]), 12_345);
        let quiet = with_payments(&[0; 64], rng.next() >> 20, 8);
        let reference = payments_of(&b.call(&r, &quiet).slot);
        let expected = payments_of(&taken_in(&quiet, u16::from_le_bytes([r.payload[4], r.payload[5]]), 12_345));
        assert_eq!(reference, expected);
        let (window, next) = payments_of(&quiet);
        for noise in [[0xFF; 64], any_slot(&mut rng), any_slot(&mut rng)] {
            assert_eq!(payments_of(&b.call(&r, &with_payments(&noise, window, next)).slot), reference);
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-045, NC-GYM-CARD-ENGINE-OPS-030
#[test]
fn forty_three_payments_of_the_greatest_amount_leave_their_sum_above_2_to_the_32() {
    for w in from_2_on() {
        let mut b = Bench::network(&w);
        let mut slot = [0; 64];
        for m in 0..43 {
            slot = b.call(&w.payment(0, m, MAX), &slot).slot;
        }
        assert_eq!(slot, with_payments(&[0; 64], 4_299_999_957, 43));
    }
}

/// So `payments_window` never exceeds 65,535 × 99,999,999, however long its window is.
// @spec NC-GYM-CARD-ENGINE-OPS-039, NC-GYM-CARD-RULES-AUTH-050, NC-GYM-CARD-RULES-AUTH-051, NC-GYM-CARD-RULES-WIRE-126
#[test]
fn an_account_can_make_65_535_payments_and_after_the_last_none_is_taken() {
    let w = small();
    let mut b = Bench::network(&w);
    let mut slot = [0; 64];
    for m in 0..=65_534 {
        slot = b.call(&w.payment(4, m, MAX), &slot).slot;
        if [0, 42, 43, 255, 256, 32_767, 32_768, 65_533].contains(&m) {
            assert_eq!(slot, with_payments(&[0; 64], (u64::from(m) + 1) * 99_999_999, m + 1), "after number {m}");
        }
    }
    let full = with_payments(&[0; 64], 6_553_499_934_465, 65_535);
    assert_eq!(slot, full);
    for m in [0, 1, 32_768, 65_534] {
        assert_eq!(b.call(&w.payment(4, m, 1), &full).slot, full, "number {m}");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-030
#[test]
fn the_sum_of_a_window_wraps_at_48_bits_and_leaves_the_number_beside_it_alone() {
    let w = small();
    let mut b = Bench::network(&w);
    let rest = [0xA5; 64];
    for (before, x, after) in [((1 << 48) - 10, 30, 20), ((1 << 48) - 1, 1, 0), ((1 << 48) - 1, MAX, 99_999_998), ((1 << 48) - 2, 1, (1 << 48) - 1)] {
        let did = b.call(&w.payment(0, 7, x), &with_payments(&rest, before, 3));
        assert_eq!(did.slot, with_payments(&rest, after, 8), "{before} and {x}");
    }
}

/// `card.edge` rejects number 65,535, so what a direct call leaves in the slot is open, except that a
/// stored `m + 1` wraps to 0 and does not stop at the greatest value.
// @spec NC-GYM-CARD-ENGINE-OPS-030, NC-GYM-CARD-ENGINE-OPS-047
#[test]
fn a_direct_call_with_number_65_535_neither_panics_nor_stores_a_saturated_successor() {
    let w = small();
    let mut b = Bench::network(&w);
    for next in [0, 7, 65_534] {
        let did = b.call(&w.payment(0, 65_535, 1), &with_payments(&[0; 64], 0, next));
        assert_eq!(did.verdict, PASS);
        let after = payments_of(&did.slot).1;
        assert!(after == 0 || after == next, "payment_next {next} became {after}");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-047, NC-GYM-CARD-ENGINE-OPS-013, NC-GYM-CARD-ENGINE-OPS-033
#[test]
fn a_direct_call_with_a_payment_that_fails_a_check_does_not_panic_and_stays_inside_bytes_32_to_39() {
    let w = small();
    let mut b = Bench::network(&w);
    let mut rng = SplitMix64::new(47);
    for (what, r) in failing(&w) {
        // The last is a window as full as it gets, with every payment number still to come.
        let full = with_payments(&[0xFF; 64], (1 << 48) - 1, 0);
        for slot in [[0; 64], [0xFF; 64], [0x7F; 64], any_slot(&mut rng), full] {
            let did = b.call(&r, &slot);
            assert_eq!(did.verdict, PASS, "{what}");
            assert!(did.slot[..32] == slot[..32] && did.slot[40..] == slot[40..], "{what}: a byte outside 32 to 39 changed");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-012, NC-GYM-CARD-ENGINE-OPS-013
#[test]
fn card_network_passes_a_payment_on_and_leaves_its_scratch_byte_as_it_was() {
    for w in from_2_on() {
        let mut b = Bench::network(&w);
        for m in [0, 1] {
            for found in 0..=u8::MAX {
                let mut r = w.payment(2, m, 1);
                r.op_scratch[1] = found;
                let did = b.call(&r, &with_payments(&[0; 64], 0, 1));
                assert_eq!((did.verdict, did.record.op_scratch[1]), (PASS, found), "number {m}");
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-014
#[test]
fn card_network_changes_no_slot_byte_for_any_category_code_but_5_at_version_2() {
    let w = small();
    let mut b = Bench::network(&w);
    let mut rng = SplitMix64::new(14);
    for code in (0..=u16::MAX).filter(|c| *c != PAYMENT) {
        // Everything but the code is a payment the empty slot would take.
        let r = edited(&w.payment(2, 7, 12_345), |r| r.category_code = code);
        assert_eq!(b.call(&r, &[0; 64]).slot, [0; 64], "category_code {code}");
    }
    for _ in 0..20_000 {
        let (r, slot) = (w.any_record(&mut rng), any_slot(&mut rng));
        if r.category_code != PAYMENT {
            assert!(b.call(&r, &slot).slot == slot, "category_code {}", r.category_code);
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-040
#[test]
fn at_version_1_card_network_called_directly_changes_no_slot_byte_for_category_code_5() {
    let w = World::small();
    let mut b = Bench::network(&w);
    let mut rng = SplitMix64::new(40);
    for m in [0, 7, 65_534, 65_535] {
        for slot in [[0; 64], [0xFF; 64], with_payments(&[0; 64], 1, m)] {
            let did = b.call(&w.payment(2, m, 12_345), &slot);
            assert_eq!((did.verdict, did.slot), (PASS, slot), "number {m}");
        }
    }
    for _ in 0..10_000 {
        let r = edited(&w.any_record(&mut rng), |r| r.category_code = 5);
        let slot = any_slot(&mut rng);
        assert!(b.call(&r, &slot).slot == slot);
    }
}

// ---- card.issuer ----

// @spec NC-GYM-CARD-ENGINE-OPS-042, NC-GYM-CARD-ENGINE-OPS-043
#[test]
fn card_issuer_drops_category_code_5_and_changes_no_slot_byte_at_either_version() {
    for r in [1, 2] {
        let w = World::small().at(r);
        let mut b = Bench::issuer(&w);
        let mut rng = SplitMix64::new(42);
        let mut inputs = vec![w.payment(0, 0, 1), w.payment(2, 7, MAX), w.payment(4, 65_535, 1)];
        // The fields of the other kinds, which the operator would act on under their own code.
        inputs.extend(KINDS.map(|kind| edited(&w.record(kind, 2, 7, 100), |r| r.category_code = 5)));
        inputs.extend((0..5_000).map(|_| edited(&w.any_record(&mut rng), |r| r.category_code = 5)));
        for mut record in inputs {
            record.op_scratch[1] = 1;
            for slot in [[0; 64], Auth::open(50_000).bytes(), any_slot(&mut rng)] {
                let did = b.call(&record, &slot);
                assert_eq!(did.verdict, DROP, "R = {r}");
                assert_eq!(did.slot, slot, "R = {r}");
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-035, NC-GYM-CARD-ENGINE-OPS-036
#[test]
fn a_record_of_no_known_kind_is_dropped_by_card_issuer_and_changes_nothing_at_version_2() {
    let w = small();
    let mut b = Bench::issuer(&w);
    let mut rng = SplitMix64::new(36);
    for code in (0..=u16::MAX).filter(|c| !KINDS_2.contains(c)) {
        for base in [w.leg(AUTH_DECIDE, 2, 7, 100), w.payment(2, 7, 100)] {
            let mut r = edited(&base, |r| r.category_code = code);
            r.op_scratch[1] = 1;
            for slot in [Auth::open(50_000).bytes(), any_slot(&mut rng)] {
                let did = b.call(&r, &slot);
                assert_eq!((did.verdict, did.slot), (DROP, slot), "category_code {code}");
            }
        }
    }
}

// ---- the chain ----

// @spec NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050, NC-GYM-CARD-RULES-AUTH-052, NC-GYM-CARD-RULES-AUTH-053
#[test]
fn payments_of_one_window_add_up_in_ascending_order_also_with_gaps_and_equal_timestamps() {
    let x = |m: u16| 1_000 + i64::from(m);
    // The builder gives every payment one timestamp.
    for (first_next, numbers, sum, next) in [
        (0, &[3, 4, 5][..], 3_012, 6),
        (0, &[5, 3, 4], 1_005, 6),
        (0, &[0, 0, 1, 1, 0], 2_001, 2),
        (0, &[9, 700, 65_534], 1_009 + 1_700 + 66_534, 65_535),
        (4, &[3, 4, 2, 6, 5], 2_010, 7),
        (6, &[3, 4, 5], 0, 6),
    ] {
        let mut rig = Rig::new(small());
        let w = rig.world;
        rig.table.write_slot(w.ledger(3), &with_payments(&[0; 64], 0, first_next));
        for &m in numbers {
            assert_eq!(rig.apply(&w.payment(3, m, x(m))), Fate::Dropped, "number {m}");
        }
        assert_eq!(rig.table.read_slot(w.ledger(3)), with_payments(&[0; 64], sum, next), "numbers {numbers:?} from {first_next}");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-053, NC-GYM-CARD-RULES-AUTH-049
#[test]
fn the_payment_counters_of_two_accounts_do_not_touch_each_other() {
    for w in from_2_on() {
        let mut rig = Rig::new(w);
        for m in 0..5u16 {
            for a in 0..5 {
                rig.apply(&w.payment(a, m, i64::from(a) + 1));
            }
        }
        for a in 0..5 {
            assert_eq!(rig.table.read_slot(w.ledger(a)), with_payments(&[0; 64], 5 * (u64::from(a) + 1), 5), "account {a}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-054, NC-GYM-CARD-RULES-WIRE-134
#[test]
fn a_payment_to_an_account_that_is_not_open_or_has_no_statement_is_taken_like_any_other() {
    for w in from_2_on() {
        for auth in [Auth::default(), Auth::open(50_000)] {
            for cycles_closed in [0u16, 1, 2] {
                let mut rig = Rig::new(w);
                rig.put_auth(1, auth);
                let mut slot = with_payments(&[0; 64], 100, 2);
                slot[24..26].copy_from_slice(&cycles_closed.to_le_bytes());
                rig.table.write_slot(w.ledger(1), &slot);
                for m in [2, 2, 3, 0] {
                    assert_eq!(rig.apply(&w.payment(1, m, 10)), Fate::Dropped, "status {}, {cycles_closed} statements", auth.status);
                }
                assert_eq!(rig.table.read_slot(w.ledger(1)), with_payments(&slot, 120, 4), "status {}, {cycles_closed} statements", auth.status);
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-048, NC-GYM-CARD-RULES-AUTH-052
#[test]
fn a_payment_changes_bytes_32_to_39_of_its_slot_and_no_others_and_is_never_emitted() {
    let mut rng = SplitMix64::new(48);
    for w in from_2_on() {
        let mut rig = Rig::new(w);
        let mut changed = 0u64;
        for _ in 0..20_000 {
            let r = edited(&w.payment(below(&mut rng, 5), below(&mut rng, 65_535) as u16, 1 + i64::from(below(&mut rng, 99_999_999))), |r| {
                r.timestamp_ns = w.open_ns() + rng.next() % (w.end_ns() - w.open_ns());
            });
            let mut slot = any_slot(&mut rng);
            if rng.next() % 4 == 0 {
                // A carry through all six bytes of the sum.
                slot = with_payments(&slot, (1 << 47) - 1, 0);
            }
            rig.table.write_slot(r.domain_id, &slot);
            let (fate, before, after) = rig.slots_around(&r);
            assert_eq!(fate, Fate::Dropped);
            for b in (0..64).filter(|&b| before[b] != after[b]) {
                changed |= 1 << b;
            }
        }
        assert_eq!(changed, 0x0000_00FF_0000_0000);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-114, NC-GYM-CARD-RULES-WIRE-112, NC-GYM-CARD-RULES-WIRE-113, NC-GYM-CARD-RULES-AUTH-048
#[test]
fn no_data_record_at_version_2_changes_what_only_a_tick_may_change() {
    // Bit b: byte b may change, by kind; the list of version 1 (`intake.rs`) and bytes 32 to 39 for a PAYMENT.
    let allowed: [u64; 5] = [0x0F00_FF03, 0xF0FF_0030, 0x0000_FFFD, 0x00FF_0001, 0x0000_00FF_0000_0000];
    let mut rng = SplitMix64::new(114);
    for w in from_2_on() {
        let mut rig = Rig::new(w);
        for slot in 0..w.slot_count() as u32 {
            rig.table.write_slot(slot, &any_slot(&mut rng));
        }
        for a in 0..5 {
            rig.table.write_slot(w.ledger(a), &with_payments(&any_slot(&mut rng), 0xFFFF_FFFF, 3));
        }
        let start: Vec<[u8; 64]> = (0..w.slot_count() as u32).map(|slot| rig.table.read_slot(slot)).collect();
        let mut changes = [0u32; 5];
        for _ in 0..30_000 {
            let r = w.any_record(&mut rng);
            // `slots_around` checks that no slot but the addressed one changes.
            let (fate, before, after) = rig.slots_around(&r);
            let changed = (0..64).filter(|&b| before[b] != after[b]).fold(0u64, |bits, b| bits | 1 << b);
            if fate == Fate::Rejected {
                assert_eq!(changed, 0);
            } else {
                let k = usize::from(r.category_code) - 1;
                assert_eq!(changed & !allowed[k], 0, "kind {} changed {changed:#x}", r.category_code);
                changes[k] += u32::from(changed != 0);
            }
        }
        assert!(changes.iter().all(|&n| n > 0), "every kind changed a slot: {changes:?}");
        // The same once more by slot kind, from the first record to the last.
        for (slot, before) in start.iter().enumerate() {
            let after = rig.table.read_slot(slot as u32);
            let kept: &[core::ops::Range<usize>] = match slot {
                0 | 11..=20 => &[0..64],
                1..=5 => &[32..64],
                6..=10 => &[0..32, 40..64],
                _ => &[32..64],
            };
            for range in kept {
                assert!(before[range.clone()] == after[range.clone()], "slot {slot} changed in bytes {range:?}");
            }
        }
    }
}

// ---- versions 1 and 2, all three operators ----

// @spec NC-GYM-CARD-ENGINE-OPS-044
#[test]
fn no_operator_treats_a_record_of_another_category_differently_at_version_2() {
    let (one, two) = (World::small(), small());
    // Noise seldom gives an approval, so 200 decision legs come on open accounts, every other one too large.
    let mut decisions = Vec::new();
    for a in 0..5 {
        for n in 0..40u16 {
            let mut r = one.leg(AUTH_DECIDE, a, u32::from(n), 50_000 + i64::from(n % 2));
            r.op_scratch[1] = 1;
            decisions.push((r, Auth { window_base: n, window_next: n, ..Auth::open(50_000) }.bytes()));
        }
    }
    for ((mut at_1, mut at_2), name) in Bench::all(&one).into_iter().zip(Bench::all(&two)).zip(NAMES) {
        for world in [&one, &two] {
            let mut verdicts = [0u32; 4];
            for (r, slot) in records(world, 44, 30_000).into_iter().chain(decisions.iter().copied()) {
                if r.category_code != PAYMENT {
                    let did = at_1.call(&r, &slot);
                    assert_eq!(at_2.call(&r, &slot), did, "{name}, category_code {}", r.category_code);
                    verdicts[usize::from(did.verdict)] += 1;
                }
            }
            let expected: &[u8] = match name {
                "card.edge" => &[PASS, REJECT],
                "card.network" => &[PASS],
                _ => &[EMIT, DROP],
            };
            assert!(expected.iter().all(|&v| verdicts[usize::from(v)] >= 100), "{name} gives each of its verdicts: {verdicts:?}");
        }
        for code in (0..=u16::MAX).filter(|c| *c != PAYMENT) {
            for base in [two.payment(2, 7, 100), two.leg(AUTH_DECIDE, 2, 7, 100)] {
                let r = edited(&base, |r| r.category_code = code);
                assert_eq!(at_2.call(&r, &[0; 64]), at_1.call(&r, &[0; 64]), "{name}, category_code {code}");
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-027, NC-GYM-CARD-ENGINE-OPS-028, NC-GYM-CARD-ENGINE-OPS-034
#[test]
fn at_version_2_no_operator_depends_on_the_epoch_or_on_earlier_records_or_changes_a_record() {
    let w = small();
    let inputs = records(&w, 27, 3_000);
    for k in 0..3 {
        let mut used = Bench::all(&w).into_iter().nth(k).unwrap();
        for (r, slot) in &inputs {
            let reference = Bench::all(&w).into_iter().nth(k).unwrap().call(r, slot);
            for epoch in [0, 1, u64::MAX] {
                assert_eq!(used.call_at(r, slot, epoch), reference, "{}, epoch {epoch}", NAMES[k]);
            }
            let (before, after) = (bytes(r), bytes(&reference.record));
            assert!((0..128).all(|b| before[b] == after[b] || (k == 1 && b == 49)), "{} changed the record", NAMES[k]);
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-033, NC-GYM-CARD-ENGINE-OPS-047
#[test]
fn no_operator_panics_on_any_record_and_any_slot_at_version_2() {
    let smallest = World::new(1, 1, 1, 1, 1, 1);
    for (seed, w) in [(1, World::small()), (2, World::deep()), (3, World::wide()), (4, smallest), (5, crowded())] {
        let w = w.at(2);
        for (mut b, name) in Bench::all(&w).into_iter().zip(NAMES) {
            let allowed: &[u8] = match name {
                "card.edge" => &[PASS, REJECT],
                "card.network" => &[PASS],
                _ => &[EMIT, DROP],
            };
            for (r, slot) in records(&w, 70 + seed, 30_000) {
                let verdict = b.call(&r, &slot).verdict;
                assert!(allowed.contains(&verdict), "{name} returned {verdict}");
            }
            for domain in [0, 1, w.a, w.a + 1, 2 * w.a, u32::MAX] {
                for account_slot in [0, 1, w.a, u32::MAX - w.a, u32::MAX] {
                    for m in [0, 65_534, 65_535] {
                        for (amount, ts) in [(i64::MIN, 0), (i64::MAX, u64::MAX), (0, 1), (-1, w.end_ns()), (1, w.open_ns())] {
                            for slot in [[0; 64], [0xFF; 64], [0x80; 64], [0x7F; 64]] {
                                let r = edited(&w.payment(0, m, amount), |r| {
                                    (r.domain_id, r.timestamp_ns) = (domain, ts);
                                    set_u32(r, 0, account_slot);
                                });
                                let verdict = b.call(&r, &slot).verdict;
                                assert!(allowed.contains(&verdict), "{name} returned {verdict}");
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---- in the engine ----

/// A stream with payments that are taken, repeated, overtaken and refused, the refused ones apart, and
/// the approved leg in its middle.
fn hand_made(w: &World) -> (Vec<WireRecord>, Vec<WireRecord>, WireRecord) {
    let approved = w.leg(AUTH_DECIDE, 0, 0, 30_000);
    let refused = vec![
        addressed(w, 3, 3),
        addressed(w, 5, 0),
        addressed(w, 11, 6),
        addressed(w, 9, 3),
        edited(&w.payment(0, 9, 1), |r| set_u16(r, 4, 65_535)),
        edited(&w.payment(0, 9, 1), |r| r.payload[63] = 1),
        w.payment(0, 9, 0),
    ];
    let mut stream = vec![
        w.payment(1, 0, 10_000),
        w.opening(0, 50_000, 15),
        w.payment(0, 0, 500),
        w.payment(0, 0, 500),
        w.payment(0, 3, MAX),
        approved,
        w.payment(0, 2, 1),
    ];
    for (i, r) in refused.iter().enumerate() {
        stream.insert(2 * i, *r);
    }
    for (k, r) in stream.iter_mut().enumerate() {
        *r = edited(r, |r| r.sequence_id = k as u64 + 1);
    }
    let refused = stream.iter().step_by(2).take(7).copied().collect();
    let approved = *stream.iter().find(|r| r.category_code == AUTH_DECIDE).unwrap();
    (stream, refused, approved)
}

fn image(w: &World, slots: &[(u32, [u8; 64])]) -> Vec<u8> {
    let mut image = vec![0u8; w.slot_count() as usize * 64];
    for (id, slot) in slots {
        image[*id as usize * 64..][..64].copy_from_slice(slot);
    }
    image
}

// @spec NC-GYM-CARD-RULES-AUTH-052, NC-GYM-CARD-RULES-WIRE-130, NC-GYM-CARD-RULES-WIRE-131, NC-GYM-CARD-RULES-WIRE-132, NC-GYM-CARD-RULES-WIRE-133, NC-GYM-CARD-RULES-WIRE-134, NC-GYM-CARD-ENGINE-OPS-039
#[test]
fn in_the_engine_a_payment_reaches_its_ledger_slot_or_the_dead_letters_with_reason_11_and_never_egress() {
    for w in from_2_on() {
        let (stream, refused, approved) = hand_made(&w);
        // Number 2 comes after 3 with one cent. Version 3 takes it, and 1 stays owed.
        let overtaken = if w.r == 2 { 100_000_499 } else { 100_000_500 | 2 << 43 };
        let dead: Vec<WireRecord> = refused.iter().map(|r| as_dead(r, 0, 11)).collect();
        let table = image(
            &w,
            &[
                (w.auth(0), Auth { window_next: 1, decision_log: 1, holds_window: 30_000, ..Auth::open(50_000) }.bytes()),
                (w.ledger(0), with_payments(&[0; 64], overtaken, 4)),
                (w.ledger(1), with_payments(&[0; 64], 10_000, 1)),
            ],
        );
        for (i, shape) in SHAPES.into_iter().enumerate() {
            let ran = run(&format!("payments-{}-{i}", w.r), &w, &stream, shape);
            assert_eq!(ran.egress, [as_egress(&approved)], "{shape:?}");
            assert_eq!(ran.dead, dead, "{shape:?}");
            assert!(ran.table[..table.len()] == table[..], "{shape:?}: the table differs");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-129, NC-GYM-CARD-ENGINE-OPS-038
#[test]
fn in_the_engine_at_version_1_every_payment_is_a_dead_letter_with_reason_11_and_no_ledger_slot_changes() {
    let w = World::small();
    let (stream, _, approved) = hand_made(&w);
    let dead: Vec<WireRecord> = stream.iter().filter(|r| r.category_code == PAYMENT).map(|r| as_dead(r, 0, 11)).collect();
    assert_eq!(dead.len(), 12);
    let table = image(&w, &[(w.auth(0), Auth { window_next: 1, decision_log: 1, holds_window: 30_000, ..Auth::open(50_000) }.bytes())]);
    for (i, shape) in SHAPES.into_iter().enumerate() {
        let ran = run(&format!("payments-at-1-{i}"), &w, &stream, shape);
        assert_eq!(ran.egress, [as_egress(&approved)], "{shape:?}");
        assert_eq!(ran.dead, dead, "{shape:?}");
        assert!(ran.table[..table.len()] == table[..], "{shape:?}: the table differs");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-032
#[test]
fn ownership_verification_reports_nothing_over_any_stream_with_payments_in_any_partition() {
    let w = small();
    for (i, partition) in [&[3][..], &[2, 1], &[1, 2], &[1, 1, 1]].into_iter().enumerate() {
        for seed in 0..4 {
            let shape = Shape { partition, batch: 64, ring: 16, verify: true };
            let ran = run(&format!("verify-payments-{i}-{seed}"), &w, &mixed(&w, seed, 5_000), shape);
            assert!(!ran.egress.is_empty() && !ran.dead.is_empty(), "the stream reaches both outputs");
            for a in 0..5 {
                let at = w.ledger(a) as usize * 64;
                assert_ne!(ran.table[at + 38..at + 40], [0, 0], "account {a} was paid");
            }
        }
    }
}
