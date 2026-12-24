// lane: ops
//! `card.edge` (`engine-design.md` §3.1): the application checks of `rules-design.md` §3.4. Each test
//! starts from a record the operator accepts and breaks one check. `REJECT` at chain index 0 is what the
//! engine turns into a dead letter with reason 11 and `dlq_op_index` 0 (`pipeline.rs` shows it).

use crate::support::*;
use nanocrick::WireRecord;

/// The operator with a check that the starting record is accepted.
struct Edge {
    w: World,
    bench: Bench,
}

impl Edge {
    fn new(w: World) -> Edge {
        Edge { w, bench: Bench::edge(&w) }
    }
    fn small() -> Edge {
        Edge::new(World::small())
    }
    fn accepts(&mut self, r: &WireRecord, what: &str) {
        assert_eq!(self.bench.verdict(r), PASS, "should accept: {what}");
    }
    fn rejects(&mut self, r: &WireRecord, what: &str) {
        assert_eq!(self.bench.verdict(r), REJECT, "should reject: {what}");
    }
    /// The record of each given kind is accepted, and rejected once changed (and sealed again).
    fn rejects_each(&mut self, kinds: &[u16], what: &str, change: impl Fn(&mut WireRecord)) {
        for &kind in kinds {
            let good = self.w.record(kind, 2, 7, 12_345);
            self.accepts(&good, "the unchanged record");
            self.rejects(&edited(&good, &change), &format!("kind {kind}, {what}"));
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-083, NC-GYM-CARD-ENGINE-OPS-007
#[test]
fn a_well_addressed_record_is_accepted_at_every_bound_of_every_field() {
    let mut e = Edge::small();
    let w = e.w;
    for kind in KINDS {
        for a in 0..5 {
            for n in [0, 1, 38, 39] {
                for amount in [1, 2, 99_999_998, 99_999_999] {
                    for ts in [w.open_ns(), w.open_ns() + 1, w.end_ns() - 1] {
                        let r = edited(&w.record(kind, a, n, amount), |r| r.timestamp_ns = ts);
                        e.accepts(&r, &format!("kind {kind}, account {a}, request {n}, amount {amount}, time {ts}"));
                    }
                }
            }
        }
    }
    for day in 1..=28 {
        e.accepts(&w.opening(0, 50_000, day), &format!("cycle day {day}"));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-083, NC-GYM-CARD-ENGINE-OPS-007
#[test]
fn the_known_answer_record_is_accepted_in_the_world_of_the_slice() {
    let r = from_hex(
        "f00300000000000000f0191813a56619 2a000000020001a03930000000000000 000000000000000068c01b9801000000 00000000000000000000000000000000
         2a000000c03400004d00000023150200 00000000000000000000000000000000 00000000000000000000000000000000 00000000000000000000000000000000",
    );
    Edge::new(World::slice()).accepts(&r, "the known-answer record");
}

// @spec NC-GYM-CARD-RULES-WIRE-068, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_record_without_crc_present_is_rejected_whatever_its_crc_field_holds() {
    let mut e = Edge::small();
    for kind in KINDS {
        let good = e.w.record(kind, 2, 7, 12_345);
        e.accepts(&good, "the sealed record");
        for crc in [good.record_crc32, 0, u32::MAX] {
            let mut r = good;
            r.record_flags = 0;
            r.record_crc32 = crc;
            e.rejects(&r, &format!("kind {kind} without CRC_PRESENT, CRC field {crc:#x}"));
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-069, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_record_stamped_before_open_ns_or_from_end_ns_on_is_rejected() {
    let mut e = Edge::small();
    // 2027-12-31T00:00:00Z and 2028-03-01T00:00:00Z.
    let (open, end) = (1_830_211_200_000_000_000u64, 1_835_481_600_000_000_000u64);
    for ts in [0, 1, open - 1, end, end + 1, 1 << 63, u64::MAX] {
        e.rejects_each(&KINDS, &format!("time {ts}"), |r| r.timestamp_ns = ts);
    }
    for ts in [open, end - 1] {
        let r = edited(&e.w.leg(CLEARING, 0, 0, 1), |r| r.timestamp_ns = ts);
        e.accepts(&r, &format!("time {ts}"));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-069, NC-GYM-CARD-ENGINE-OPS-037
#[test]
fn the_time_bounds_hold_at_the_least_and_the_greatest_accepted_range() {
    // START_DAY 1: OPEN_NS is 0, so no timestamp is too early.
    let mut first = Edge::new(World::new(1, 1, 1, 1, 1, 1));
    let r = first.w.leg(AUTH_DECIDE, 0, 0, 1);
    for ts in [0, 2 * DAY - 1] {
        first.accepts(&edited(&r, |r| r.timestamp_ns = ts), &format!("time {ts}"));
    }
    first.rejects(&edited(&r, |r| r.timestamp_ns = 2 * DAY), "END_NS of a range of one day");
    // START_DAY 60,000 and 3,660 days: 2134-04-11 to 2144-04-17, 121 calendar months.
    let mut last = Edge::new(World::new(1, 60_000, 3_660, 1, 1, 121));
    let r = last.w.leg(AUTH_DECIDE, 0, 0, 1);
    for (ts, ok) in [(59_999 * DAY - 1, false), (59_999 * DAY, true), (63_660 * DAY - 1, true), (63_660 * DAY, false), (u64::MAX, false)] {
        let r = edited(&r, |r| r.timestamp_ns = ts);
        if ok {
            last.accepts(&r, &format!("time {ts}"));
        } else {
            last.rejects(&r, &format!("time {ts}"));
        }
    }
}

/// At version 1, where 5 is a code without a kind; `payments.rs` has the same at version 2.
// @spec NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-ENGINE-OPS-006, NC-GYM-CARD-RULES-WIRE-129, NC-GYM-CARD-ENGINE-OPS-038
#[test]
fn every_category_code_but_1_to_4_is_rejected() {
    let mut e = Edge::small();
    for base in KINDS {
        let good = e.w.record(base, 2, 7, 12_345);
        e.accepts(&good, "the unchanged record");
        for code in (0..=u16::MAX).filter(|c| !KINDS.contains(c)) {
            e.rejects(&edited(&good, |r| r.category_code = code), &format!("category_code {code}"));
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-071, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn an_opening_or_a_decision_leg_addressed_to_any_slot_that_is_no_auth_slot_is_rejected() {
    let mut e = Edge::small();
    for domain in (0..221).filter(|d| !(1..=5).contains(d)) {
        e.rejects_each(&[ACCOUNT_OPEN, AUTH_DECIDE], &format!("domain {domain}"), |r| r.domain_id = domain);
        e.rejects_each(&[AUTH_DECIDE], &format!("domain and account_slot {domain}"), |r| {
            r.domain_id = domain;
            set_u32(r, 0, domain);
        });
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-072, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_record_leg_or_a_clearing_addressed_to_any_slot_that_is_no_approval_slot_is_rejected() {
    let mut e = Edge::small();
    for domain in 0..21 {
        e.rejects_each(&[AUTH_RECORD, CLEARING], &format!("domain {domain}"), |r| r.domain_id = domain);
        e.rejects_each(&[AUTH_RECORD, CLEARING], &format!("domain and approval_slot {domain}"), |r| {
            r.domain_id = domain;
            set_u32(r, 4, domain);
        });
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-073, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn an_amount_or_limit_below_1_or_above_99_999_999_is_rejected() {
    let mut e = Edge::small();
    // The last three are in range only when the value is cut to 32 bits.
    for v in [0, -1, -99_999_999, i64::MIN, 100_000_000, i64::MAX, (1 << 32) + 1, 1 << 32 | 12_345, i64::MIN + 5] {
        e.rejects_each(&KINDS, &format!("primary_value {v}"), |r| r.primary_value = v);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-074, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn any_bit_in_secondary_value_is_rejected() {
    let mut e = Edge::small();
    for bit in 0..64 {
        e.rejects_each(&KINDS, &format!("secondary_value bit {bit}"), |r| r.secondary_value = 1 << bit);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-075, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn an_opening_with_a_cycle_day_of_0_or_above_28_is_rejected() {
    let mut e = Edge::small();
    for day in (0..=u8::MAX).filter(|d| !(1..=28).contains(d)) {
        e.rejects_each(&[ACCOUNT_OPEN], &format!("cycle_day {day}"), |r| r.payload[0] = day);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-076, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn an_opening_with_any_bit_set_in_record_bytes_65_to_127_is_rejected() {
    let mut e = Edge::small();
    for at in 1..64 {
        for bit in 0..8 {
            e.rejects_each(&[ACCOUNT_OPEN], &format!("payload byte {at} bit {bit}"), |r| r.payload[at] = 1 << bit);
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-077, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_payment_leg_whose_account_slot_is_no_auth_slot_is_rejected() {
    let mut e = Edge::small();
    for slot in (0..=221).filter(|s| !(1..=5).contains(s)).chain([1 << 16 | 3, 1 << 31, u32::MAX - 1, u32::MAX]) {
        e.rejects_each(&PAYMENT_KINDS, &format!("account_slot {slot}"), |r| set_u32(r, 0, slot));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-078, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_payment_leg_whose_approval_slot_is_no_approval_slot_is_rejected() {
    let mut e = Edge::small();
    for slot in (0..21).chain([221, 222, 1 << 16 | 108, 1 << 31, u32::MAX - 1, u32::MAX]) {
        e.rejects_each(&PAYMENT_KINDS, &format!("approval_slot {slot}"), |r| set_u32(r, 4, slot));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-079, NC-GYM-CARD-RULES-WIRE-083, NC-GYM-CARD-ENGINE-OPS-006, NC-GYM-CARD-ENGINE-OPS-007
#[test]
fn a_payment_leg_is_accepted_exactly_when_its_approval_slot_lies_in_the_block_of_its_account() {
    let mut e = Edge::small();
    let w = e.w;
    for kind in PAYMENT_KINDS {
        for a in 0..5u32 {
            for approval in 21..221u32 {
                let r = edited(&w.leg(kind, a, 0, 12_345), |r| {
                    set_u32(r, 4, approval);
                    if kind != AUTH_DECIDE {
                        r.domain_id = approval;
                    }
                });
                // Account 0 has 21 to 60, account 1 has 61 to 100, and so on.
                let what = format!("kind {kind}, account {a}, approval slot {approval}");
                if (approval - 21) / 40 == a {
                    e.accepts(&r, &what);
                } else {
                    e.rejects(&r, &what);
                }
            }
        }
    }
}

/// The three address fields move together, so that each of the range checks on `account_slot` and
/// `approval_slot` has records which nothing but that check refuses.
// @spec NC-GYM-CARD-RULES-WIRE-071, NC-GYM-CARD-RULES-WIRE-072, NC-GYM-CARD-RULES-WIRE-077, NC-GYM-CARD-RULES-WIRE-078, NC-GYM-CARD-RULES-WIRE-079, NC-GYM-CARD-RULES-WIRE-083
#[test]
fn a_payment_leg_whose_address_agrees_with_itself_is_accepted_only_on_real_auth_and_approval_slots() {
    let mut e = Edge::small();
    let w = e.w;
    for kind in PAYMENT_KINDS {
        let mut accepted = 0;
        // With 32-bit wrapping the block of account slot 2^29 + 3 would be that of account slot 3.
        for account_slot in (0..=221u32).chain([(1 << 29) + 3, u32::MAX]) {
            for approval_slot in 0..=260u32 {
                let r = edited(&w.leg(kind, 2, 7, 12_345), |r| {
                    set_u32(r, 0, account_slot);
                    set_u32(r, 4, approval_slot);
                    r.domain_id = if kind == AUTH_DECIDE { account_slot } else { approval_slot };
                });
                let what = format!("kind {kind}, account slot {account_slot}, approval slot {approval_slot}");
                let real = (1..=5).contains(&account_slot) && (21..=220).contains(&approval_slot);
                if real && (approval_slot - 21) / 40 == account_slot - 1 {
                    e.accepts(&r, &what);
                    accepted += 1;
                } else {
                    e.rejects(&r, &what);
                }
            }
        }
        assert_eq!(accepted, 200, "kind {kind}: one account slot per approval slot");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-080, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_decision_leg_addressed_to_another_account_than_it_names_is_rejected() {
    let mut e = Edge::small();
    for domain in [1, 2, 4, 5] {
        // The payload agrees with itself (account 2, request 7) and the address is an AUTH slot.
        e.rejects_each(&[AUTH_DECIDE], &format!("domain {domain}, account_slot 3"), |r| r.domain_id = domain);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-081, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_record_leg_or_a_clearing_addressed_to_another_approval_than_it_names_is_rejected() {
    let mut e = Edge::small();
    // The payload names slot 108 (account 2, request 7); every other approval slot is wrong.
    for domain in (21..221).filter(|d| *d != 108) {
        e.rejects_each(&[AUTH_RECORD, CLEARING], &format!("domain {domain}"), |r| r.domain_id = domain);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-082, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_payment_leg_with_any_bit_set_in_record_bytes_80_to_127_is_rejected() {
    let mut e = Edge::small();
    for at in 16..64 {
        for bit in 0..8 {
            e.rejects_each(&PAYMENT_KINDS, &format!("payload byte {at} bit {bit}"), |r| r.payload[at] = 1 << bit);
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-084
#[test]
fn no_merchant_and_no_merchant_category_is_a_reason_to_reject() {
    let mut e = Edge::small();
    for kind in PAYMENT_KINDS {
        let good = e.w.leg(kind, 2, 7, 12_345);
        for bit in 0..32 {
            e.accepts(&edited(&good, |r| set_u32(r, 8, 1 << bit)), &format!("merchant bit {bit}"));
        }
        for merchant in [0, u32::MAX] {
            e.accepts(&edited(&good, |r| set_u32(r, 8, merchant)), &format!("merchant {merchant}"));
        }
        for mcc in 0..=u16::MAX {
            e.accepts(&edited(&good, |r| set_u16(r, 12, mcc)), &format!("mcc {mcc}"));
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-085
#[test]
fn no_issuer_is_a_reason_to_reject() {
    let mut e = Edge::small();
    for kind in PAYMENT_KINDS {
        let good = e.w.leg(kind, 2, 7, 12_345);
        for issuer in 0..=u16::MAX {
            e.accepts(&edited(&good, |r| set_u16(r, 14, issuer)), &format!("kind {kind}, issuer {issuer}"));
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-037, NC-GYM-CARD-RULES-WIRE-078, NC-GYM-CARD-RULES-WIRE-079, NC-GYM-CARD-RULES-WIRE-083
#[test]
fn slot_ids_close_to_2_to_the_32_are_judged_without_a_wrap() {
    let mut e = Edge::new(World::wide());
    let w = e.w;
    let (last_account, last_request) = (65_535, 65_531);
    assert_eq!(w.approval(last_account, last_request), 4_294_901_760, "the last slot of the table");
    for kind in PAYMENT_KINDS {
        for (a, n) in [(last_account, last_request), (last_account, 0), (0, last_request), (32_768, 1)] {
            e.accepts(&w.leg(kind, a, n, 1), &format!("kind {kind}, account {a}, request {n}"));
        }
        let first_of_last = w.approval(last_account, 0);
        for approval in [0, 5, first_of_last - 1, 4_294_901_761, u32::MAX] {
            let r = edited(&w.leg(kind, last_account, 0, 1), |r| {
                set_u32(r, 4, approval);
                if kind != AUTH_DECIDE {
                    r.domain_id = approval;
                }
            });
            e.rejects(&r, &format!("kind {kind}, last account, approval slot {approval}"));
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-083, NC-GYM-CARD-RULES-WIRE-079
#[test]
fn the_smallest_world_has_one_acceptable_address_per_kind() {
    // A = N = I = 1, one day: WORLD 0, AUTH 1, LEDGER 2, STATEMENT 3, APPROVAL 4.
    let mut e = Edge::new(World::new(1, 21_184, 1, 1, 1, 1));
    for kind in KINDS {
        let good = e.w.record(kind, 0, 0, 1);
        for domain in 0..5 {
            let r = edited(&good, |r| r.domain_id = domain);
            if domain == good.domain_id {
                e.accepts(&r, &format!("kind {kind} at slot {domain}"));
            } else {
                e.rejects(&r, &format!("kind {kind} at slot {domain}"));
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-008, NC-GYM-CARD-RULES-WIRE-086
#[test]
fn card_edge_changes_no_byte_of_record_or_slot_whichever_verdict_it_returns() {
    let mut e = Edge::small();
    let mut rng = nc_datagen::SplitMix64::new(8);
    let (mut passed, mut rejected) = (0, 0);
    for _ in 0..20_000 {
        let (record, slot) = (e.w.any_record(&mut rng), any_slot(&mut rng));
        let did = e.bench.call(&record, &slot);
        assert!(bytes(&did.record) == bytes(&record), "the record changed");
        assert!(did.slot == slot, "the slot changed");
        match did.verdict {
            PASS => passed += 1,
            REJECT => rejected += 1,
            v => panic!("verdict {v}"),
        }
    }
    assert!(passed > 1_000 && rejected > 1_000, "both verdicts are exercised: {passed} and {rejected}");
}

// @spec NC-GYM-CARD-ENGINE-OPS-009
#[test]
fn the_verdict_of_card_edge_does_not_depend_on_the_slot() {
    let mut e = Edge::small();
    let mut rng = nc_datagen::SplitMix64::new(9);
    for _ in 0..5_000 {
        let record = e.w.any_record(&mut rng);
        let verdict = e.bench.verdict(&record);
        for _ in 0..4 {
            assert_eq!(e.bench.call(&record, &any_slot(&mut rng)).verdict, verdict);
        }
    }
}
