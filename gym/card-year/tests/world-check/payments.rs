// lane: world-check
//! `world::check` on streams with payments, at rules version 2 and by `check_bytes` at the later ones, and on streams of a version it does not know
//! (`world-design.md` §7).
//!
//! The clean stream: 3 accounts, the 5 days from 2028-02-28, a TICK every 12 hours, 4 approvals per
//! account. `T` is 00:00 UTC of the first day; `a0 p1` is payment 1 of account 0. The cycle days are 1, 2
//! and 15. So account 0 closes on 1 March, the third day, and can pay after TICK 7; account 1 closes a day
//! later and can pay after TICK 9; account 2 closes on no day of the range.
//!
//! | Position | Record | Time | Message |
//! |---|---|---|---|
//! | 0, 1, 2 | openings of a0, a1, a2 | T − 12 h | 1, 2, 3 |
//! | 3, 4 | TICK 1, CHECKPOINT 1 | T | |
//! | 5, 6 | request a0 n0 | T + 100 s | 4 |
//! | 7 | TICK 2 | T + 12 h | |
//! | 8, 9 | TICK 3, CHECKPOINT 2 | T + 1 d | |
//! | 10 | TICK 4 | T + 1 d 12 h | |
//! | 11, 12 | TICK 5, CHECKPOINT 3 | T + 2 d | |
//! | 13 | TICK 6 | T + 2 d 12 h | |
//! | 14, 15 | TICK 7, CHECKPOINT 4 | T + 3 d | |
//! | 16 | clearing of a0 n0 | T + 3 d 10 s | 5 |
//! | 17 | a0 p0 | T + 3 d 10 s | 6 |
//! | 18 | TICK 8 | T + 3 d 12 h | |
//! | 19, 20 | TICK 9, CHECKPOINT 5 | T + 4 d | |
//! | 21, 22, 23 | a0 p1, a1 p0, a1 p1 | T + 4 d | 7, 8, 9 |
//! | 24 | TICK 10 | T + 4 d 12 h | |
//! | 25 | a0 p2 | T + 4 d 12 h 5 s | 10 |
//! | 26, 27, 28 | TICK 11, CHECKPOINT 6, END_OF_STREAM | T + 5 d | |

use super::*;
use nc_gym_card::wire::PaymentPayload;
use nc_gym_card::world::{Behaviour, PayerClass, PaymentParams};

const FIRST_DAY: u32 = 21_242;
const T: u64 = FIRST_DAY as u64 * DAY_NS;

fn version_2() -> Rules {
    Rules::V2(PaymentParams {
        payer_classes: vec![PayerClass { behaviour: Behaviour::Full, weight: 1 }],
        payment_lead_weights: vec![1],
        payment_late_max_days: 10,
        payment_stop_max: 6,
        payment_over_max: 20_000,
        payment_split_permille: 100,
        payment_edge_permille: 100,
    })
}

/// Rules version 3 with the payment settings of [`version_2`].
fn version_3() -> Rules {
    let Rules::V2(payments) = version_2() else { unreachable!() };
    Rules::V3(payments, LateFeeParams { late_fee_first: 65_535, late_fee_repeat: 0 })
}

/// Rules version 4 with this term and the payment settings of [`version_2`].
pub(super) fn version_4(hold_days: u32) -> Rules {
    let Rules::V2(payments) = version_2() else { unreachable!() };
    Rules::V4(payments, LateFeeParams { late_fee_first: 65_535, late_fee_repeat: 0 }, HoldParams { hold_days, uncleared_permille: 0 })
}

/// Rules version 5 with this range of the request limits, over [`version_4`].
pub(super) fn version_5(hold_days: u32, request_limit_min: u32, request_limit_max: u32) -> Rules {
    let Rules::V4(payments, fees, holds) = version_4(hold_days) else { unreachable!() };
    let limits = LimitParams {
        request_limit_permille: 500,
        request_limit_min,
        request_limit_max,
        request_limit_first_day: 14,
        request_limit_spread_days: 14,
    };
    Rules::V5(payments, fees, holds, limits)
}

/// Every kind of version that has no payments.
fn other_versions() -> [Rules; 4] {
    [Rules::V1, Rules::of(0), Rules::of(6), Rules::of(u32::MAX)]
}

fn pay_params(rules: Rules) -> WorldParams {
    WorldParams { rules, start_date: FIRST_DAY, end_date: FIRST_DAY + 4, cycle_day_min: 1, cycle_day_max: 28, ..params() }
}

fn ledger(a: u32) -> u32 {
    4 + a
}

fn pay(message: u64, offset_ns: u64, a: u32, number: u16, amount: i64) -> WireRecord {
    record::payment(message, T + offset_ns, ledger(a), auth(a), number, amount)
}

/// The opening of account `a`, stamped one period before the range.
fn opening(message: u64, a: u32, cycle_day: u8) -> WireRecord {
    record::account_open(message, T - HALF_DAY, auth(a), 50_000, cycle_day)
}

fn clean_payments() -> Vec<WireRecord> {
    let purchase = |message, offset_ns| Leg { timestamp_ns: T + offset_ns, approval_slot: 13, ..leg(message, 0, 0, 0, 1_000, 0) };
    let tick = |k: u64| record::tick(k + 1, T + k * HALF_DAY);
    let checkpoint = |day: u64| record::checkpoint(day + 1, T + day * DAY_NS);
    let mut r = vec![opening(1, 0, 1), opening(2, 1, 2), opening(3, 2, 15), tick(0), checkpoint(0)];
    r.extend(request(purchase(4, 100 * SEC)));
    r.extend([tick(1), tick(2), checkpoint(1), tick(3), tick(4), checkpoint(2), tick(5), tick(6), checkpoint(3)]);
    r.push(purchase(5, 3 * DAY_NS + 10 * SEC).clearing());
    r.push(pay(6, 3 * DAY_NS + 10 * SEC, 0, 0, 1_000));
    r.extend([tick(7), tick(8), checkpoint(4)]);
    r.extend([pay(7, 4 * DAY_NS, 0, 1, 200), pay(8, 4 * DAY_NS, 1, 0, 300), pay(9, 4 * DAY_NS, 1, 1, 301)]);
    r.extend([tick(9), pay(10, 4 * DAY_NS + HALF_DAY + 5 * SEC, 0, 2, MAX_AMOUNT)]);
    r.extend([tick(10), checkpoint(5), record::end_of_stream(T + 5 * DAY_NS)]);
    assert_eq!(r.len(), 29);
    r
}

/// The clean stream after `edit`. Every CRC is made valid again and no other byte is touched.
fn paid(edit: impl FnOnce(&mut Vec<WireRecord>)) -> Vec<WireRecord> {
    let mut r = clean_payments();
    edit(&mut r);
    r.iter_mut().for_each(record::reseal);
    r
}

/// As [`paid`], with the messages numbered again.
fn paid_renumbered(edit: impl FnOnce(&mut Vec<WireRecord>)) -> Vec<WireRecord> {
    paid(|r| {
        edit(r);
        renumber(r);
    })
}

fn set_number(r: &mut WireRecord, number: u16) {
    PaymentPayload(&mut r.payload).set_payment_number(number);
}

fn set_account_slot(r: &mut WireRecord, slot: u32) {
    PaymentPayload(&mut r.payload).set_account_slot(slot);
}

/// A manifest of `rules` that describes `records` truthfully. Version 1 knows no payments.
fn pay_manifest(rules: Rules, bytes: &[u8], records: &[WireRecord]) -> Manifest {
    let mut c = counts(records);
    if [2, 3, 4, 5].contains(&rules.version()) {
        c.payment = records.iter().filter(|r| !is_control(r.status_flag) && r.category_code == 5).count() as u64;
        c.other -= c.payment;
    }
    let mut m = manifest(bytes, c);
    m.world.payments = m.records.payment;
    m.params = pay_params(rules);
    (m.statements_per_account, m.slot_count) = (2, 25);
    m
}

fn findings_under(rules: Rules, records: &[WireRecord]) -> Vec<Finding> {
    let bytes = file_bytes(records);
    check_bytes("payments", &bytes, &pay_manifest(rules, &bytes, records))
}

/// What `check` finds in `records` under a truthful manifest of rules version 2, and under the same one at versions 3 to 5.
fn found(records: &[WireRecord]) -> Vec<Finding> {
    findings_under(version_2(), records)
}

/// What `check` finds in the clean stream under a manifest changed by `edit`.
fn found_with(rules: Rules, edit: impl FnOnce(&mut Manifest)) -> Vec<Finding> {
    let records = clean_payments();
    let bytes = file_bytes(&records);
    let mut m = pay_manifest(rules, &bytes, &records);
    edit(&mut m);
    check_bytes("payments", &bytes, &m)
}

// ---- the function as a whole ----

// @spec NC-GYM-CARD-WORLD-106
#[test]
fn the_clean_hand_written_stream_with_payments_breaks_no_property() {
    assert_eq!(found(&clean_payments()), vec![]);
}

// @spec NC-GYM-CARD-WORLD-106
#[test]
fn a_generated_stream_with_payments_breaks_no_property_at_version_2_to_5() {
    let at = |version| {
        let mut params = WorldParams::payments();
        params.set_rules_version(version).unwrap();
        params
    };
    for params in [WorldParams::payments(), at(3), at(4), WorldParams::expiry(), at(5), WorldParams::limits()] {
        let dir = scratch(&format!("generated-payments-{}-{}", params.rules.version(), params.accounts));
        let _ = std::fs::remove_dir_all(&dir);
        let m = world::generate(&params, &dir).unwrap();
        assert!(m.world.payments > 0, "a stream without payments shows little: {m:?}");
        assert_eq!(m.records.limit_set > 0, params.rules.version() == 5, "{m:?}");
        assert_eq!(world::check(&dir.join("ingress.bin"), &m).unwrap(), vec![]);
    }
}

// @spec NC-GYM-CARD-WORLD-108
#[test]
fn arbitrary_bytes_under_a_version_2_to_5_manifest_are_judged_without_a_panic() {
    let mut rng = SplitMix64::new(0x5748_4543_4B33);
    let last_days = |p: &mut WorldParams| (p.start_date, p.end_date, p.settlement_period_s) = (47_481 - 3_659, 47_481, 60);
    let many_accounts = |p: &mut WorldParams| (p.accounts, p.approvals_per_account) = (858_993_458, 1);
    let edits: [&dyn Fn(&mut WorldParams); 3] = [&|_| (), &last_days, &many_accounts];
    let mut seen = [false; 2];
    for round in 0..300 {
        let bytes = garbage(&mut rng, round * 17);
        let mut m = pay_manifest(version_2(), &bytes, &[]);
        edits[round % edits.len()](&mut m.params);
        let complete = bytes.len() as u64 / 128;
        let mut all = check_bytes("payments-garbage", &bytes, &m);
        let new = all.split_off(all.iter().position(|f| f.0 > 16).unwrap_or(all.len()));
        assert_answer_has_the_promised_form(&all, complete, &format!("round {round}"));
        assert!([&[][..], &[17], &[18], &[17, 18]].contains(&&new.iter().map(|f| f.0).collect::<Vec<u8>>()[..]), "round {round}: {new:?}");
        assert!(new.iter().all(|f| f.1.is_some_and(|p| p < complete)), "round {round}: a payment breaks these, by its place: {new:?}");
        new.iter().for_each(|f| seen[usize::from(f.0) - 17] = true);
    }
    assert_eq!(seen, [true; 2], "W17 and W18 are each broken by some round");
}

// @spec NC-GYM-CARD-WORLD-109
#[test]
fn a_stream_that_breaks_every_property_of_its_version_is_reported_with_all_of_them() {
    let mut r = paid(|r| {
        r[1].domain_id = auth(2); // W8, and W18 for account 1
        AccountOpenPayload(&mut r[2].payload).set_cycle_day(29); // W13
        r[3].payload[0] = 1; // W3
        r[6].primary_value += 1; // W9
        r[9].sequence_id = 7; // W6
        r[16].timestamp_ns = 0; // W4, W5, W14
        r.swap(21, 22); // W10, W15
        r[23].primary_value = 0; // W12
        r[25].domain_id = 0; // W11
        set_number(&mut r[25], 9); // W17
        r[28].sequence_id = 1; // W7
    });
    r[13].record_crc32 ^= 1; // W2
    let bytes = file_bytes(&r);
    let mut m = pay_manifest(version_2(), &bytes, &r);
    m.records.total += 1; // W1
    m.world.payments += 1; // W16
    let properties: Vec<u8> = check_bytes("payments", &bytes, &m).iter().map(|f| f.0).collect();
    assert_eq!(properties, (1..=18).collect::<Vec<u8>>());
    // The request at 5 is confirmed by TICK 2, so with a term of one day it expires at TICK 5, before its clearing at 16.
    m.params.rules = version_4(1);
    let properties: Vec<u8> = check_bytes("payments", &bytes, &m).iter().map(|f| f.0).collect();
    assert_eq!(properties, (1..=19).collect::<Vec<u8>>());
    // At version 5 with one limit more, below the lowest that the manifest allows: W20.
    r.insert(26, record::limit_set(1_000, r[25].timestamp_ns, auth(0), 8));
    let bytes = file_bytes(&r);
    let mut m = pay_manifest(version_5(1, 9, 41), &bytes, &r);
    m.records.total += 1;
    m.world.payments += 1;
    let properties: Vec<u8> = check_bytes("payments", &bytes, &m).iter().map(|f| f.0).collect();
    assert_eq!(properties, (1..=20).collect::<Vec<u8>>());
}

// @spec NC-GYM-CARD-WORLD-110
#[test]
fn w17_and_w18_are_never_broken_by_a_stream_that_only_ends_too_early() {
    let all = clean_payments();
    for n in 0..all.len() {
        let mut expected = Vec::new();
        if n <= 26 {
            expected.push(at(5, n as u64));
        }
        if [4, 9, 12, 15, 20, 27].contains(&n) {
            expected.push(at(6, n as u64));
        }
        expected.push(at(7, n as u64));
        if n < 3 {
            expected.push(at(8, n as u64));
        }
        if n == 6 {
            expected.push(at(9, 6));
        }
        assert_eq!(found(&all[..n]), expected, "cut after {n} records");
    }
}

// ---- payments in the properties of version 1 ----

// @spec NC-GYM-CARD-WORLD-223, NC-GYM-CARD-WORLD-111
#[test]
fn a_data_record_of_category_5_is_counted_as_a_payment_at_versions_2_to_5_and_as_other_elsewhere() {
    let mut r = paid(|r| r[13].category_code = 5); // still a TICK
    r[17].record_crc32 ^= 1; // still a PAYMENT
    let bytes = file_bytes(&r);
    let right = RecordCounts {
        total: 29,
        account_open: 3,
        auth_decide: 1,
        auth_record: 1,
        clearing: 1,
        payment: 5,
        limit_set: 0,
        tick: 11,
        checkpoint: 6,
        end_of_stream: 1,
        other: 0,
    };
    let mut m = pay_manifest(version_2(), &bytes, &r);
    let rest = [at(2, 17), at(3, 13)];
    m.records = right.clone();
    assert_eq!(check_bytes("payments", &bytes, &m), rest);
    for wrong in [RecordCounts { payment: 4, ..right.clone() }, RecordCounts { payment: 0, other: 5, ..right.clone() }] {
        m.records = wrong;
        assert_eq!(check_bytes("payments", &bytes, &m), [&[W1][..], &rest].concat());
    }

    for rules in other_versions() {
        let mut m = pay_manifest(rules.clone(), &bytes, &r);
        m.records = RecordCounts { payment: 0, other: 5, ..right.clone() };
        assert_eq!(check_bytes("payments", &bytes, &m), vec![at(2, 17), at(3, 13), at(9, 17)], "{rules:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-113
#[test]
fn w3_is_reported_for_a_field_no_payment_has_and_below_version_5_for_a_category_above_5() {
    let edits: [(&str, fn(&mut WireRecord)); 7] = [
        ("status", |r| r.status_flag = 0x02),
        ("layout", |r| r.layout_id = 0x01),
        ("secondary_value", |r| r.secondary_value = 1),
        ("payload byte 6", |r| r.payload[6] = 1),
        ("payload byte 8, where other legs have the merchant", |r| r.payload[8] = 1),
        ("payload byte 15, where other legs have the issuer", |r| r.payload[15] = 1),
        ("payload byte 63", |r| r.payload[63] = 1),
    ];
    for (name, edit) in edits {
        assert_eq!(found(&paid(|r| edit(&mut r[25]))), vec![at(3, 25)], "{name}");
    }
    for category in [0, 6, 0x0105] {
        assert_eq!(found(&paid(|r| r[25].category_code = category)), vec![at(3, 25), at(9, 25)], "category {category}");
    }
}

// @spec NC-GYM-CARD-WORLD-115, NC-GYM-CARD-WORLD-117, NC-GYM-CARD-WORLD-122, NC-GYM-CARD-WORLD-124
#[test]
fn a_payment_is_judged_like_any_data_record_by_time_window_message_number_and_amount() {
    assert_eq!(found(&paid(|r| r[25].timestamp_ns = T + 4 * DAY_NS + HALF_DAY - 1)), vec![at(4, 25), at(5, 25)]);
    assert_eq!(found(&paid(|r| r[25].timestamp_ns = T + 5 * DAY_NS)), vec![at(5, 25), at(15, 26)]);
    assert_eq!(found(&paid(|r| r[25].sequence_id = 11)), vec![at(10, 25)]);
    for amount in [0, -1, MAX_AMOUNT + 1, i64::MIN, i64::MAX] {
        assert_eq!(found(&paid(|r| r[25].primary_value = amount)), vec![at(12, 25)], "{amount}");
    }
}

// @spec NC-GYM-CARD-WORLD-121
#[test]
fn w9_is_reported_for_a_payment_that_shares_its_message() {
    let two_payments = paid_renumbered(|r| r[23].sequence_id = r[22].sequence_id);
    assert_eq!(found(&two_payments), vec![at(9, 23)]);
    let with_a_clearing = paid_renumbered(|r| r[17].sequence_id = r[16].sequence_id);
    assert_eq!(found(&with_a_clearing), vec![at(9, 17)]);
    // A copy agrees with the first leg in everything and is still one leg too many.
    assert_eq!(found(&paid(|r| r.insert(26, r[25]))), vec![at(9, 26), at(17, 26)]);
}

// @spec NC-GYM-CARD-WORLD-123, NC-GYM-CARD-WORLD-281
#[test]
fn w11_is_reported_for_a_payment_whose_slots_are_not_the_ledger_and_auth_slots_of_one_account() {
    for slot in [0, auth(0), ledger(1), ledger(2), 7, 13, 25, u32::MAX] {
        assert_eq!(found(&paid(|r| r[25].domain_id = slot)), vec![at(11, 25)], "addressed to slot {slot}");
    }
    for slot in [0, ledger(0), 7, 25, u32::MAX] {
        assert_eq!(found(&paid(|r| set_account_slot(&mut r[25], slot))), vec![at(11, 25)], "account_slot {slot}");
    }
    // Account 1 has made two payments, so number 2 is its next: only the address is wrong.
    assert_eq!(found(&paid(|r| set_account_slot(&mut r[25], auth(1)))), vec![at(11, 25)]);
    // Slots `A` apart that are no pair of an AUTH and a LEDGER slot.
    for (domain, account) in [(3, 0), (7, 4), (25, 22)] {
        let r = paid(|r| {
            r[25].domain_id = domain;
            set_account_slot(&mut r[25], account);
        });
        assert_eq!(found(&r), vec![at(11, 25)], "slots {domain} and {account}");
    }
    // `account_slot + A` is `domain_id` in 32 bits, and is not when computed exactly.
    let wrapped = paid(|r| {
        r[25].domain_id = 1;
        set_account_slot(&mut r[25], u32::MAX - 1);
    });
    assert_eq!(found(&wrapped), vec![at(11, 25)]);
}

// @spec NC-GYM-CARD-WORLD-128
#[test]
fn w15_places_payments_after_clearings_and_before_the_end_by_account_slot_and_then_number() {
    assert_eq!(found(&paid_renumbered(|r| r.swap(16, 17))), vec![at(15, 17)], "a payment, then a clearing");
    let end_first = paid(|r| r.insert(25, record::end_of_stream(r[25].timestamp_ns)));
    assert_eq!(found(&end_first), vec![at(7, 25), at(15, 26)], "END_OF_STREAM, then a payment");
    assert_eq!(found(&paid_renumbered(|r| r.swap(21, 22))), vec![at(15, 22)], "account 1, then account 0 with the higher number");
    assert_eq!(found(&paid_renumbered(|r| r.swap(22, 23))), vec![at(15, 23), at(17, 22)], "number 1, then number 0");
    assert_eq!(found(&paid(|r| set_account_slot(&mut r[23], 0))), vec![at(11, 23), at(15, 23)], "account_slot is a number here");
    // The place is not judged by the address.
    assert_eq!(found(&paid(|r| r[23].domain_id = 0)), vec![at(11, 23)]);
}

// @spec NC-GYM-CARD-WORLD-128
#[test]
fn w15_takes_payments_with_equal_keys_as_in_order_and_compares_numbers_as_numbers() {
    assert_eq!(found(&paid(|r| set_number(&mut r[23], 0))), vec![at(17, 23)]);
    let r = paid(|r| {
        set_number(&mut r[22], 255);
        set_number(&mut r[23], 256);
    });
    assert_eq!(found(&r), vec![at(17, 22)]);
}

// @spec NC-GYM-CARD-WORLD-128
#[test]
fn w15_compares_payments_across_a_record_of_no_known_kind() {
    let r = paid_renumbered(|r| {
        r.swap(21, 22);
        r.insert(22, unknown(r[21], 1_000));
    });
    assert_eq!(found(&r), vec![at(3, 22), at(9, 22), at(15, 23)]);
}

// @spec NC-GYM-CARD-WORLD-225
#[test]
fn w11_w13_w14_w17_and_w18_pass_over_a_record_of_no_known_kind_at_versions_2_to_4() {
    let wild = paid(|r| {
        r[25].category_code = 6;
        r[25].domain_id = u32::MAX;
        r[25].payload = [0xFF; 64];
    });
    assert_eq!(found(&wild), vec![at(3, 25), at(9, 25)]);
    // It is no payment of the account it seems to name: a0 p2 is then one ahead.
    let r = paid(|r| r[21].category_code = 6);
    assert_eq!(found(&r), vec![at(3, 21), at(9, 21), at(17, 25)]);
    // Nor does one that seems to name an account break W18 by standing early.
    let r = paid_renumbered(|r| r.insert(5, unknown(pay(1_000, 50 * SEC, 1, 7, 100), 1_000)));
    assert_eq!(found(&r), vec![at(3, 5), at(9, 5)]);
}

// @spec NC-GYM-CARD-WORLD-282
#[test]
fn w16_is_reported_when_payments_is_not_the_number_of_payment_legs() {
    for payments in [0, 4, 6, u64::MAX] {
        assert_eq!(found_with(version_2(), |m| m.world.payments = payments), vec![W16], "{payments}");
    }
    for rules in [version_3(), version_4(3_660), version_5(3_660, 9, 41)] {
        assert_eq!(found_with(rules.clone(), |_| ()), vec![], "{rules:?}");
        for payments in [0, 4, 6, u64::MAX] {
            assert_eq!(found_with(rules.clone(), |m| m.world.payments = payments), vec![W16], "{payments} under {rules:?}");
        }
    }
    assert_eq!(found_with(version_2(), |m| m.world.payments_beyond_range = 99), vec![], "that line describes the world");
}

// ---- W17 ----

// @spec NC-GYM-CARD-WORLD-283
#[test]
fn w17_is_reported_for_a_payment_number_that_does_not_follow_in_its_account() {
    for number in [0, 1, 3, 65_535] {
        assert_eq!(found(&paid(|r| set_number(&mut r[25], number))), vec![at(17, 25)], "a0 p2 numbered {number}");
    }
    assert_eq!(found(&paid(|r| set_number(&mut r[17], 1))), vec![at(17, 17)], "the first payment is not number 0");
}

// @spec NC-GYM-CARD-WORLD-283
#[test]
fn w17_counts_every_leg_that_names_the_account_whatever_its_address_and_message() {
    // Addressed to another account's ledger, a0 p1 still is a payment of account 0.
    assert_eq!(found(&paid(|r| r[21].domain_id = ledger(1))), vec![at(11, 21)]);
    // One that names no account is none.
    assert_eq!(found(&paid(|r| set_account_slot(&mut r[21], 0))), vec![at(11, 21), at(17, 25)]);
    // The second leg of a message is judged like the first.
    let r = paid_renumbered(|r| {
        r[23].sequence_id = r[22].sequence_id;
        set_number(&mut r[23], 3);
    });
    assert_eq!(found(&r), vec![at(9, 23), at(17, 23)]);
}

// Every payment number is used once and account 0 pays again: no number follows 65,535.
// @spec NC-GYM-CARD-WORLD-283
#[test]
fn w17_does_not_start_again_at_0_when_the_numbers_are_used_up() {
    let r = paid_renumbered(|r| {
        let at_ = 4 * DAY_NS + HALF_DAY + 5 * SEC;
        let mut more: Vec<WireRecord> = (3..=u16::MAX).map(|n| pay(1_000 + u64::from(n), at_, 0, n, 1)).collect();
        more.push(pay(1, at_ + 1, 0, 0, 1));
        r.splice(26..26, more);
    });
    // a0 p2 stands at 25, so number n stands at 23 + n.
    assert_eq!(found(&r), vec![at(17, 23 + 65_536)]);
}

// ---- W18 ----

// @spec NC-GYM-CARD-WORLD-284
#[test]
fn w18_is_reported_for_a_payment_before_its_accounts_opening() {
    let r = paid_renumbered(|r| {
        let mut first = r.remove(17);
        first.timestamp_ns = T - HALF_DAY - 1;
        r.insert(0, first);
    });
    assert_eq!(found(&r), vec![at(8, 0), at(18, 0)]);

    // Account 1 opens between its two payments, both after the TICK that ends its closing day.
    let r = paid_renumbered(|r| {
        let mut late = r.remove(1);
        late.timestamp_ns = T + 4 * DAY_NS;
        r.insert(22, late);
    });
    assert_eq!(found(&r), vec![at(8, 1), at(15, 22), at(18, 21)]);
}

// @spec NC-GYM-CARD-WORLD-284
#[test]
fn w18_is_reported_for_a_payment_of_an_account_that_never_opens() {
    let r = paid_renumbered(|r| drop(r.drain(1..2)));
    assert_eq!(found(&r), vec![at(8, 1), at(18, 21)]);
}

/// The clean stream with one payment more, number 0 of account 2, at position `i`, and account 2's cycle day.
fn with_payment_of_account_2(i: usize, offset_ns: u64, cycle_day: u8) -> Vec<WireRecord> {
    paid_renumbered(|r| {
        AccountOpenPayload(&mut r[2].payload).set_cycle_day(cycle_day);
        r.insert(i, pay(1_000, offset_ns, 2, 0, 100));
    })
}

// @spec NC-GYM-CARD-WORLD-285
#[test]
fn w18_is_reported_for_a_payment_before_the_tick_that_ends_the_first_closing_day() {
    let moved = |i: usize, offset_ns: u64| {
        paid_renumbered(|r| {
            let mut first = r.remove(17);
            first.timestamp_ns = T + offset_ns;
            r.insert(i, first);
        })
    };
    assert_eq!(found(&moved(14, 2 * DAY_NS + HALF_DAY + 5 * SEC)), vec![at(18, 14)], "in the last window of the closing day");
    // Directly after the TICK is after it, though the CHECKPOINT is then out of place.
    assert_eq!(found(&moved(15, 3 * DAY_NS)), vec![at(6, 15), at(15, 16)]);

    // A closing day that is the first day of the range ends at TICK 3.
    assert_eq!(found(&with_payment_of_account_2(8, HALF_DAY + 5 * SEC, 28)), vec![at(18, 8)]);
    assert_eq!(found(&with_payment_of_account_2(10, DAY_NS + 5 * SEC, 28)), vec![]);
}

// @spec NC-GYM-CARD-WORLD-285
#[test]
fn w18_is_reported_for_a_payment_of_an_account_without_a_closing_day_in_the_range() {
    assert_eq!(found(&with_payment_of_account_2(24, 4 * DAY_NS + 5 * SEC, 15)), vec![at(18, 24)]);
    assert_eq!(found(&with_payment_of_account_2(24, 4 * DAY_NS + 5 * SEC, 4)), vec![at(18, 24)], "the day after the range");
    assert_eq!(found(&with_payment_of_account_2(24, 4 * DAY_NS + 5 * SEC, 27)), vec![at(18, 24)], "the day before the range");
}

// @spec NC-GYM-CARD-WORLD-285
#[test]
fn w18_finds_the_tick_by_its_number_in_the_file_and_not_by_its_stamp() {
    // TICK 7 has a wrong stamp and a wrong number of its own, and is still the seventh.
    let r = paid(|r| (r[14].timestamp_ns, r[14].sequence_id) = (T + 2 * DAY_NS + HALF_DAY + 1, 99));
    assert_eq!(found(&r), vec![at(5, 14), at(6, 15)]);
    // Without TICK 2 the one stamped at the end of the closing day is only the sixth.
    let r = paid(|r| drop(r.drain(7..8)));
    assert_eq!(found(&r), vec![at(5, 7), at(18, 16)]);
}

// @spec NC-GYM-CARD-WORLD-284, NC-GYM-CARD-WORLD-285
#[test]
fn w18_goes_by_the_cycle_day_of_the_accounts_first_opening() {
    // By the second opening account 1 would have no closing day in the range.
    let again = |a: u32, cycle_day: u8| {
        let mut r = opening(1_000, a, cycle_day);
        r.timestamp_ns = T + 50 * SEC;
        r
    };
    assert_eq!(found(&paid_renumbered(|r| r.insert(5, again(1, 15)))), vec![at(8, 5)]);
    // By the second opening account 2 would have closed on the first day.
    let r = paid_renumbered(|r| {
        r.insert(24, pay(1_001, 4 * DAY_NS + 5 * SEC, 2, 0, 100));
        r.insert(5, again(2, 28));
    });
    assert_eq!(found(&r), vec![at(8, 5), at(18, 25)]);
}

// 29 February is a day of the range, and still no closing day.
// @spec NC-GYM-CARD-WORLD-285
#[test]
fn w18_leaves_a_cycle_day_outside_1_to_28_to_w13() {
    for cycle_day in [0, 29, 31, 255] {
        let r = with_payment_of_account_2(5, 50 * SEC, cycle_day);
        assert_eq!(found(&r), vec![at(13, 2)], "cycle day {cycle_day}");
    }
    // The place after the opening counts all the same.
    let r = paid_renumbered(|r| {
        AccountOpenPayload(&mut r[2].payload).set_cycle_day(29);
        let mut early = pay(1_000, 0, 2, 0, 100);
        early.timestamp_ns = T - HALF_DAY - 1;
        r.insert(0, early);
    });
    assert_eq!(found(&r), vec![at(8, 0), at(13, 3), at(18, 0)]);
}

// 36 days from 2028-01-01, one TICK a day: 3 January and 3 February are both closing days of account 0.
// @spec NC-GYM-CARD-WORLD-285
#[test]
fn w18_goes_by_the_first_of_several_closing_days_in_the_range() {
    let found_after_tick = |paid_after: u64| {
        let mut r: Vec<WireRecord> = (0..3).map(|a| record::account_open(u64::from(a) + 1, S - DAY_NS, auth(a), 50_000, 3)).collect();
        for k in 0..=36 {
            r.extend([record::tick(k + 1, S + k * DAY_NS), record::checkpoint(k + 1, S + k * DAY_NS)]);
            if k == paid_after {
                r.push(record::payment(4, S + k * DAY_NS + SEC, ledger(0), auth(0), 0, 100));
            }
        }
        r.push(record::end_of_stream(S + 36 * DAY_NS));
        let bytes = file_bytes(&r);
        let mut m = pay_manifest(version_2(), &bytes, &r);
        (m.params.start_date, m.params.end_date, m.params.settlement_period_s) = (START_DAY, START_DAY + 35, 86_400);
        check_bytes("payments", &bytes, &m)
    };
    assert_eq!(found_after_tick(3), vec![], "4 January");
    assert_eq!(found_after_tick(2), vec![at(18, 9)], "3 January");
}

// ---- other rules versions ----

// @spec NC-GYM-CARD-WORLD-286
#[test]
fn w17_and_w18_are_reported_at_versions_2_to_5_only() {
    let r = paid(|r| {
        set_number(&mut r[17], 5);
        r[1].domain_id = 0;
    });
    let at_2 = found(&r);
    assert!(at_2.contains(&at(17, 17)) && at_2.contains(&at(18, 22)), "{at_2:?}");
    for rules in other_versions() {
        assert_eq!(findings_under(rules.clone(), &r), vec![at(3, 17), at(8, 1), at(9, 17), at(11, 1), at(15, 1)], "{rules:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-312, NC-GYM-CARD-WORLD-113, NC-GYM-CARD-WORLD-121
#[test]
fn a_payment_is_a_record_of_no_known_kind_at_every_version_but_2_to_5() {
    for rules in other_versions() {
        assert_eq!(findings_under(rules.clone(), &clean_payments()), vec![at(3, 17), at(9, 17)], "{rules:?}");
        // W15 passes over it, W11 and W16 do not look at it.
        let r = paid_renumbered(|r| {
            r.swap(16, 17);
            r[25].domain_id = 0;
        });
        assert_eq!(findings_under(rules.clone(), &r), vec![at(3, 16), at(9, 16)], "{rules:?}");
        assert_eq!(found_with(rules.clone(), |m| m.world.payments = 7), vec![at(3, 17), at(9, 17)], "{rules:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-312
#[test]
fn a_stream_of_an_unknown_rules_version_is_judged_as_one_of_version_1() {
    for version in [0, 6, u32::MAX] {
        assert_eq!(findings_with("unknown-version", |m| m.params.rules = Rules::of(version)), vec![], "version {version}");
        let plan = findings_with("unknown-version", |m| (m.params.rules, m.slot_count) = (Rules::of(version), 23));
        assert_eq!(plan, vec![W16], "version {version}");
    }
}
