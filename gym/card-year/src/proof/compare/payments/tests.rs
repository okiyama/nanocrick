// lane: proof-compare
//! The values below are entered from `proof-design.md` §9.3 a second time, and read here from raw bytes, so that
//! neither a slip in the attack's own table nor one in the slot layouts can go unseen.

use super::calendar::{calendar, due_days, mark_failures, Payer, PAYERS};
use super::*;
use crate::proof::digest::sha256;
use crate::proof::fixtures;
use crate::proof::scale::Scale;
use crate::wire::record::{is_sealed, to_bytes};
use crate::world::{Derivation, Kind};
use nc_gym_card_oracle::{Model, Outcome, Params};
use std::sync::Mutex;

mod expiry;
mod limit;
mod worked;

const TICK: u8 = 0xFC;
const END: u8 = 0xFE;
const CHECKPOINT: u8 = 0xFF;
const HOUR: u64 = 3_600_000_000_000;
const DAY: u64 = 24 * HOUR;
/// 2028-01-01, which is day 1 below; 1 February is day 32.
const FIRST: u64 = 21_184;

/// Slots of the payment cases: `A = 2`, `C = 2`, `N = 4`.
const AUTH: u32 = 1;
const LEDGER: u32 = 3;
const STATEMENT_0: u32 = 5;
const STATEMENT_1: u32 = 6;

fn at(day: u64, hour: u64, minute: u64) -> u64 {
    (FIRST + day - 1) * DAY + hour * HOUR + minute * HOUR / 60
}

/// Offset and width of the fields the cases state.
fn place(slot: u32, field: &str) -> (usize, usize) {
    match (slot, field) {
        (1..=2, "open_to_buy") => (8, 8),
        (3..=4, "posted_balance") => (0, 8),
        (3..=4, "payments_window") => (32, 6),
        (3..=4, "payment_next") => (38, 2),
        (3..=4, "cycle_payments") => (48, 8),
        (3..=4, "past_due") => (56, 1),
        (5..=8, "new_balance") => (16, 8),
        (5..=8, "flags") => (41, 1),
        (5..=8, "minimum_due") => (44, 4),
        (5..=8, "payments") => (48, 8),
        (9..=16, "response") => (49, 1),
        _ => panic!("slot {slot} has no field {field} that a case states"),
    }
}

fn number(bytes: &[u8]) -> i64 {
    let mut wide = [0; 8];
    wide[..bytes.len()].copy_from_slice(bytes);
    i64::from_le_bytes(wide)
}

fn value(outputs: &Outputs, epoch: u64, slot: u32, field: &str) -> i64 {
    let (offset, width) = place(slot, field);
    number(&outputs.tables[&epoch][slot as usize * 64 + offset..][..width])
}

fn put(outputs: &mut Outputs, epoch: u64, slot: u32, field: &str, value: i64) {
    let (offset, width) = place(slot, field);
    outputs.tables.get_mut(&epoch).unwrap()[slot as usize * 64 + offset..][..width].copy_from_slice(&value.to_le_bytes()[..width]);
}

fn model(stream: &EdgeStream) -> Model {
    model_of(stream, 1)
}

fn model_of(stream: &EdgeStream, run_tag: u64) -> Model {
    let EdgeStream { accounts, start_day, days, approvals, issuers, rules_version, late_fees: [late_fee_first, late_fee_repeat], hold_days, .. } = *stream;
    Model::new(&Params { accounts, start_day, days, approvals, issuers, rules_version, run_tag, late_fee_first, late_fee_repeat, hold_days }).unwrap()
}

/// The oracle's outputs. The tests of the attack ask for the same streams many times, so each stream is run once.
fn oracle(stream: &EdgeStream) -> Outputs {
    static MADE: Mutex<BTreeMap<[u8; 32], Outputs>> = Mutex::new(BTreeMap::new());
    let EdgeStream { accounts, start_day, days, approvals, issuers, rules_version, late_fees: [first, repeat], hold_days, .. } = *stream;
    let parameters = [accounts, start_day, days, approvals, issuers, rules_version, first, repeat, hold_days];
    let mut bytes: Vec<u8> = parameters.iter().flat_map(|p| p.to_le_bytes()).collect();
    stream.records.iter().for_each(|r| bytes.extend(to_bytes(r)));
    let key = sha256(&bytes);
    let made = MADE.lock().unwrap().get(&key).cloned();
    made.unwrap_or_else(|| {
        let outputs = run_oracle(model(stream), stream);
        MADE.lock().unwrap().insert(key, outputs.clone());
        outputs
    })
}

/// A run of the oracle, by a loop of this file.
fn run_oracle(mut model: Model, stream: &EdgeStream) -> Outputs {
    let mut out = Outputs::default();
    for record in &stream.records {
        let outcome = model.push(to_bytes(record));
        let mut written = *to_bytes(record);
        if outcome.egress {
            written[22] = 0x02;
            let crc = nc_gym_card_oracle::record_crc(&written);
            written[40..44].copy_from_slice(&crc.to_le_bytes());
            out.egress.extend(written);
        }
        if let Some(dead) = outcome.dead_letter {
            written[45] = dead.op_index;
            written[46..48].copy_from_slice(&dead.reason.to_le_bytes());
            out.dlq.extend(written);
        }
        if outcome.checkpoint {
            out.tables.insert(record.sequence_id, model.slots());
        }
    }
    out
}

fn case(id: &str) -> PaymentCase {
    payment_cases().into_iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no case {id}"))
}

/// The case states exactly these values, and the oracle gives them.
fn holds(id: &str, egress: u64, stated: &[(u64, u32, &str, i64)]) {
    let case = case(id);
    let mut found: Vec<(u64, u32, &str, i64)> = case.stated.iter().map(|s| (s.epoch_id, s.slot, s.field, s.value)).collect();
    let mut required = stated.to_vec();
    found.sort_unstable();
    required.sort_unstable();
    assert_eq!(found, required, "{id}: the values the case states");
    assert_eq!(case.egress, egress);

    let outputs = oracle(&case.stream);
    for &(epoch, slot, field, required) in stated {
        assert_eq!(value(&outputs, epoch, slot, field), required, "{id}, epoch {epoch}, slot {slot}, {field}");
    }
    assert_eq!((outputs.egress.len() as u64, outputs.dlq.len()), (egress * 128, 0), "{id}");
    // The first is the first request of the stream, approved.
    let request = case.stream.records.iter().find(|r| r.category_code == 2).unwrap();
    assert_eq!((&outputs.egress[..8], &outputs.egress[16..22], outputs.egress[22]), (&to_bytes(request)[..8], &to_bytes(request)[16..22], 0x02), "{id}");
    assert_eq!(stated_failures(&case, "oracle", &outputs), Vec::<String>::new());
}

// ---- the payment cases ----

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p0_without_a_payment_the_account_is_marked_and_the_mark_moves_onto_the_next_statement() {
    holds("P0", 1, &[
        (25, LEDGER, "past_due", 1),
        (33, STATEMENT_1, "flags", 1),
        (33, STATEMENT_1, "minimum_due", 2_500),
        (33, LEDGER, "past_due", 0),
    ]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p1_a_payment_directly_before_the_tick_that_closes_the_due_day_is_in_time() {
    holds("P1", 1, &[(25, LEDGER, "past_due", 0), (25, LEDGER, "cycle_payments", 2_500), (33, STATEMENT_1, "flags", 0)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p2_the_same_payment_directly_after_that_tick_is_late_and_waits_in_the_image_of_the_checkpoint() {
    holds("P2", 1, &[
        (25, LEDGER, "past_due", 1),
        (25, LEDGER, "payments_window", 2_500),
        (25, LEDGER, "payment_next", 1),
        (25, LEDGER, "cycle_payments", 0),
        (26, LEDGER, "past_due", 1),
        (26, LEDGER, "cycle_payments", 2_500),
        (33, STATEMENT_1, "payments", 2_500),
        (33, STATEMENT_1, "new_balance", 27_500),
        (33, STATEMENT_1, "flags", 1),
    ]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p3_one_cent_less_than_the_minimum_is_not_enough() {
    holds("P3", 1, &[(25, LEDGER, "past_due", 1)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p4_two_halves_in_different_windows_add_up_to_the_minimum() {
    holds("P4", 1, &[(25, LEDGER, "past_due", 0)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p5_the_window_decides_and_not_the_timestamp_of_the_payment() {
    holds("P5", 1, &[(25, LEDGER, "past_due", 0), (25, LEDGER, "cycle_payments", 2_500), (33, STATEMENT_1, "flags", 0)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p6_a_payment_in_the_window_of_the_cut_is_on_that_statement_and_not_in_the_next_cycle() {
    holds("P6", 1, &[
        (33, STATEMENT_1, "payments", 2_500),
        (33, STATEMENT_1, "new_balance", 27_500),
        (33, STATEMENT_1, "flags", 1),
        (33, LEDGER, "cycle_payments", 0),
    ]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p7_a_payment_in_the_window_after_the_cut_belongs_to_the_next_cycle() {
    holds("P7", 1, &[
        (33, STATEMENT_1, "payments", 0),
        (33, STATEMENT_1, "new_balance", 30_000),
        (33, STATEMENT_1, "flags", 1),
        (34, LEDGER, "cycle_payments", 2_500),
    ]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p8_a_step_that_closes_two_days_at_once_counts_what_it_credits_for_the_first() {
    holds("P8", 1, &[(26, LEDGER, "past_due", 0)]);
    // The twin of P8, which pays one cent less: P8 alone also passes when such a step makes no due test at all.
    let mut twin = case("P8").stream;
    let paid = twin.records.iter_mut().find(|r| r.category_code == 5).unwrap();
    paid.primary_value = 2_499;
    crate::wire::record::reseal(paid);
    let outputs = oracle(&twin);
    assert_eq!((value(&outputs, 25, LEDGER, "past_due"), value(&outputs, 26, LEDGER, "past_due")), (0, 1), "the twin of P8 with 2,499");
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p9_an_overpayment_leaves_a_credit_balance_that_asks_for_nothing() {
    holds("P9", 1, &[
        (11, LEDGER, "posted_balance", -10_000),
        (11, AUTH, "open_to_buy", 60_000),
        (33, STATEMENT_1, "new_balance", -10_000),
        (33, STATEMENT_1, "minimum_due", 0),
        (56, LEDGER, "past_due", 0),
    ]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p10_a_repeated_payment_counts_once_in_its_own_window_and_a_day_later() {
    holds("P10", 1, &[(12, LEDGER, "cycle_payments", 2_500), (12, LEDGER, "payment_next", 1)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p11_a_payment_overtaken_by_a_higher_number_is_not_taken() {
    holds("P11", 1, &[(11, LEDGER, "cycle_payments", 2_500), (11, LEDGER, "payment_next", 6)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p12_the_highest_number_is_taken_once_and_fills_the_counter() {
    holds("P12", 1, &[(11, LEDGER, "cycle_payments", 2_500), (11, LEDGER, "payment_next", 65_535)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p13_an_account_that_never_opens_keeps_the_credit() {
    holds("P13", 1, &[(11, 4, "posted_balance", -1_000), (11, 4, "cycle_payments", 1_000)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p14_the_payments_of_one_window_add_up_beyond_32_bits() {
    holds("P14", 1, &[
        (11, LEDGER, "cycle_payments", 4_299_999_957),
        (11, LEDGER, "posted_balance", -4_299_969_957),
        (11, LEDGER, "payment_next", 43),
    ]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p15_one_percent_of_a_large_balance_is_the_minimum_and_paying_it_is_enough() {
    holds("P15", 1, &[(2, STATEMENT_0, "new_balance", 250_100), (2, STATEMENT_0, "minimum_due", 2_501), (25, LEDGER, "past_due", 0)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p16_the_floor_is_not_enough_for_a_large_balance() {
    holds("P16", 1, &[(25, LEDGER, "past_due", 1)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p17_a_balance_below_the_floor_is_due_in_full_and_paying_it_is_enough() {
    holds("P17", 1, &[(2, STATEMENT_0, "new_balance", 1_000), (2, STATEMENT_0, "minimum_due", 1_000), (25, LEDGER, "past_due", 0)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p18_one_cent_less_than_a_small_balance_is_not_enough() {
    holds("P18", 1, &[(25, LEDGER, "past_due", 1)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p19_a_credit_balance_can_be_spent_beyond_the_credit_limit() {
    holds("P19", 2, &[(12, 11, "response", 1), (12, AUTH, "open_to_buy", 5_000)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p20_payments_stamped_with_the_first_and_the_last_accepted_nanosecond_are_taken() {
    holds("P20", 1, &[(11, LEDGER, "cycle_payments", 2), (11, LEDGER, "payment_next", 2)]);
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn p21_a_payment_is_committed_although_nothing_else_happened_since_the_last_barrier() {
    holds("P21", 1, &[
        (12, LEDGER, "payments_window", 2_500),
        (12, LEDGER, "payment_next", 1),
        (12, LEDGER, "cycle_payments", 0),
        (13, LEDGER, "cycle_payments", 2_500),
    ]);
}

// ---- the streams of the payment cases ----

/// When a payment is stamped: exactly, or anywhere in the hour that ends then.
#[derive(Clone, Copy)]
enum When {
    Stamp(u64),
    Hour(u64),
    /// Anywhere on this day.
    OnDay(u64),
}
use When::{Hour, OnDay, Stamp};

/// A payment in place: when, the next control record behind it, slot, account slot, number, amount.
type Paid = (When, (u8, Option<u64>), u32, u32, u16, i64);

fn to_account_0(when: When, next: (u8, Option<u64>), number: u16, amount: i64) -> Paid {
    (when, next, LEDGER, 1, number, amount)
}

fn payments_of(id: &str) -> Vec<Paid> {
    let tick = |ns| (TICK, Some(ns));
    let due = tick(at(25, 0, 0));
    let some_day = (TICK, None);
    let one = |when, next, amount| vec![to_account_0(when, next, 0, amount)];
    match id {
        "P0" => vec![],
        "P1" => one(Stamp(at(24, 23, 30)), due, 2_500),
        "P2" => one(Stamp(at(24, 23, 30)), (CHECKPOINT, Some(at(25, 0, 0))), 2_500),
        "P3" => one(Hour(at(25, 0, 0)), due, 2_499),
        "P4" => vec![to_account_0(Hour(at(24, 12, 0)), tick(at(24, 12, 0)), 0, 1_250), to_account_0(Hour(at(25, 0, 0)), due, 1, 1_250)],
        "P5" => one(Stamp(at(25, 0, 30)), due, 2_500),
        "P6" => one(Hour(at(33, 0, 0)), tick(at(33, 0, 0)), 2_500),
        "P7" => one(Hour(at(33, 1, 0)), tick(at(33, 1, 0)), 2_500),
        // The TICK of 26 January is the next one; the CHECKPOINT of the 25th stands before the payment.
        "P8" => one(Stamp(at(25, 12, 0)), tick(at(26, 0, 0)), 2_500),
        "P9" => one(OnDay(10), some_day, 40_000),
        "P10" => vec![
            to_account_0(OnDay(10), some_day, 0, 2_500),
            to_account_0(OnDay(10), some_day, 0, 2_500),
            // The same record, so with the stamp of the day before.
            (OnDay(10), (TICK, None), LEDGER, 1, 0, 2_500),
        ],
        "P11" => [(5, 2_500), (3, 1_000), (4, 1_000)].map(|(n, amount)| to_account_0(OnDay(10), some_day, n, amount)).into(),
        "P12" => [(65_534, 2_500), (65_534, 1_000)].map(|(n, amount)| to_account_0(OnDay(10), some_day, n, amount)).into(),
        "P13" => vec![(OnDay(10), some_day, 4, 2, 0, 1_000)],
        "P14" => (0..43).map(|n| to_account_0(OnDay(10), some_day, n, 99_999_999)).collect(),
        "P15" => one(Hour(at(25, 0, 0)), due, 2_501),
        "P16" => one(Hour(at(25, 0, 0)), due, 2_500),
        "P17" => one(Hour(at(25, 0, 0)), due, 1_000),
        "P18" => one(Hour(at(25, 0, 0)), due, 999),
        "P19" => one(OnDay(10), some_day, 40_000),
        "P20" => vec![
            to_account_0(Stamp((FIRST - 1) * DAY), some_day, 0, 1),
            to_account_0(Stamp((FIRST + 60) * DAY - 1), some_day, 1, 1),
        ],
        "P21" => one(Stamp(at(11, 12, 0)), (CHECKPOINT, Some(at(12, 0, 0))), 2_500),
        _ => panic!("{id}"),
    }
}

const IDS: [&str; 22] = [
    "P0", "P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8", "P9", "P10", "P11", "P12", "P13", "P14", "P15", "P16", "P17", "P18", "P19", "P20", "P21",
];

fn is_control(record: &WireRecord) -> bool {
    [TICK, CHECKPOINT, END].contains(&record.status_flag)
}

// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-608
#[test]
fn every_payment_stands_where_the_table_says_with_the_bytes_of_the_rules() {
    assert_eq!(payment_cases().iter().map(|c| c.id).collect::<Vec<_>>(), IDS);
    for case in payment_cases() {
        let records = &case.stream.records;
        let paid: Vec<usize> = (0..records.len()).filter(|&i| records[i].category_code == 5).collect();
        let required = payments_of(case.id);
        assert_eq!(paid.len(), required.len(), "{}", case.id);
        for (&i, (when, (status, time), slot, account_slot, number, amount)) in paid.iter().zip(required) {
            let (record, id) = (&records[i], case.id);
            let next = records[i..].iter().find(|r| is_control(r)).unwrap();
            assert_eq!(next.status_flag, status, "{id}");
            assert!(time.is_none_or(|t| t == next.timestamp_ns), "{id}: before the control record of {}", next.timestamp_ns);
            let hour = |end: u64| end - HOUR..end;
            assert!(
                match when {
                    Stamp(ns) => record.timestamp_ns == ns,
                    Hour(end) => hour(end).contains(&record.timestamp_ns),
                    OnDay(day) => record.timestamp_ns / DAY == FIRST + day - 1,
                },
                "{id}: stamped {}",
                record.timestamp_ns
            );
            // The bytes of rules §3.6, field by field.
            let mut bytes = [0u8; 128];
            bytes[..8].copy_from_slice(&record.sequence_id.to_le_bytes());
            bytes[8..16].copy_from_slice(&record.timestamp_ns.to_le_bytes());
            bytes[16..20].copy_from_slice(&slot.to_le_bytes());
            bytes[20..24].copy_from_slice(&[5, 0, 0x01, 0xA0]);
            bytes[24..32].copy_from_slice(&amount.to_le_bytes());
            bytes[44] = 1;
            bytes[64..68].copy_from_slice(&account_slot.to_le_bytes());
            bytes[68..70].copy_from_slice(&number.to_le_bytes());
            let crc = nc_gym_card_oracle::record_crc(&bytes);
            bytes[40..44].copy_from_slice(&crc.to_le_bytes());
            assert_eq!(to_bytes(record), &bytes, "{id}");
        }
    }
}

/// The positions of the payments of a case, each with the TICKs before it.
fn windows(id: &str) -> Vec<usize> {
    let records = case(id).stream.records;
    let ticks_before = |i: usize| records[..i].iter().filter(|r| r.status_flag == TICK).count();
    (0..records.len()).filter(|&i| records[i].category_code == 5).map(ticks_before).collect()
}

// @spec NC-GYM-CARD-PROOF-607
#[test]
fn the_payments_the_table_puts_into_one_window_stand_in_one() {
    for id in ["P9", "P11", "P12", "P13", "P14", "P19", "P20"] {
        let windows = windows(id);
        assert!(!windows.is_empty() && windows.iter().all(|w| *w == windows[0]), "{id}: {windows:?}");
        // One TICK an hour from 1 January on: the windows of 10 January follow the TICKs 217 to 240.
        assert!((217..=240).contains(&windows[0]), "{id}: {windows:?}");
    }
    let p10 = windows("P10");
    assert!((217..=240).contains(&p10[0]), "{p10:?}");
    assert_eq!((p10[1], p10[2]), (p10[0], p10[0] + 24));
    let records = case("P10").stream.records;
    let paid: Vec<_> = records.iter().filter(|r| r.category_code == 5).map(to_bytes).collect();
    assert!(paid.windows(2).all(|two| two[0] == two[1]), "the same record");
}

/// A record that is no payment: time, category, slot, amount, the payload bytes 0 to 7 and 14 to 15, and the time of
/// the TICK behind it.
type Purchase = (u64, u16, u32, i64, [u8; 8], [u8; 2], u64);

fn purchases(stream: &EdgeStream) -> Vec<Purchase> {
    let (mut found, records) = (vec![], &stream.records);
    for (i, r) in records.iter().enumerate().filter(|(_, r)| !is_control(r) && r.category_code != 5) {
        let tick = records[i..].iter().find(|r| r.status_flag == TICK).unwrap().timestamp_ns;
        found.push((r.timestamp_ns, r.category_code, r.domain_id, r.primary_value, r.payload[..8].try_into().unwrap(), [r.payload[14], r.payload[15]], tick));
    }
    found
}

// @spec NC-GYM-CARD-PROOF-607
#[test]
fn every_case_is_the_stream_of_the_worked_example_but_for_what_the_table_names() {
    // Cycle day 1; account slot 1 and issuer 1 on every leg.
    let opened = |limit| ((FIRST - 1) * DAY + 23 * HOUR, 1, 1, limit, [1, 0, 0, 0, 0, 0, 0, 0], [0, 0], at(1, 0, 0));
    let leg = |time, kind, slot, amount, approval, tick| (time, kind, slot, amount, [1, 0, 0, 0, approval, 0, 0, 0], [1, 0], tick);
    let first = |amount| [leg(at(1, 9, 30), 2, 1, amount, 9, at(1, 10, 0)), leg(at(1, 9, 30), 3, 9, amount, 9, at(1, 10, 0))];
    let second = [leg(at(1, 9, 40), 2, 1, 25_000, 10, at(1, 10, 0)), leg(at(1, 9, 40), 3, 10, 25_000, 10, at(1, 10, 0))];
    let cleared = |amount| leg(at(1, 15, 15), 4, 9, amount, 9, at(1, 16, 0));
    for case in payment_cases() {
        let stream = &case.stream;
        let mut required = vec![];
        match case.id {
            "P15" | "P16" => {
                required.push(opened(500_000));
                required.extend(first(250_100));
                required.push(cleared(250_100));
            }
            "P17" | "P18" => {
                required.push(opened(50_000));
                required.extend(first(1_000));
                required.push(cleared(1_000));
            }
            id => {
                required.push(opened(50_000));
                required.extend(first(30_000));
                required.extend(second);
                required.push(cleared(30_000));
                if id == "P19" {
                    required.extend([(2, 1), (3, 11)].map(|(kind, slot)| leg(at(11, 9, 30), kind, slot, 55_000, 11, at(11, 10, 0))));
                }
            }
        }
        assert_eq!(purchases(stream), required, "{}", case.id);
        assert_eq!((stream.accounts, stream.start_day, stream.days, stream.approvals, stream.issuers), (2, 21_184, 60, 4, 4));
        assert_eq!((stream.rules_version, stream.period_s), (2, 3_600));
        assert!(stream.records.iter().all(is_sealed), "{}", case.id);
    }
}

// @spec NC-GYM-CARD-PROOF-607
#[test]
fn every_case_has_an_hourly_tick_and_a_checkpoint_a_day_but_for_the_ticks_p8_and_p21_leave_out() {
    for case in payment_cases() {
        let left_out = match case.id {
            "P8" => at(25, 0, 0)..=at(25, 23, 0),
            "P21" => at(10, 1, 0)..=at(12, 0, 0),
            _ => 1..=0,
        };
        let of = |status: u8| -> Vec<u64> { case.stream.records.iter().filter(|r| r.status_flag == status).map(|r| r.timestamp_ns).collect() };
        let ticks: Vec<u64> = (0..=60 * 24).map(|hour| at(1, 0, 0) + hour * HOUR).filter(|ns| !left_out.contains(ns)).collect();
        assert_eq!(of(TICK), ticks, "{}", case.id);
        let days: Vec<u64> = (1..=61).map(|day| at(day, 0, 0)).collect();
        assert_eq!(of(CHECKPOINT), days, "{}", case.id);
        let control: Vec<&WireRecord> = case.stream.records.iter().filter(|r| is_control(r)).collect();
        assert_eq!(control.iter().filter(|r| r.status_flag == CHECKPOINT).map(|r| r.sequence_id).collect::<Vec<_>>(), (1..=61).collect::<Vec<u64>>());
        // A CHECKPOINT stands behind the TICK of its instant, and END_OF_STREAM behind everything.
        assert!(control.windows(2).all(|two| (two[0].timestamp_ns, two[0].status_flag) < (two[1].timestamp_ns, two[1].status_flag) || two[1].status_flag == END));
        assert_eq!(case.stream.records.last().unwrap().status_flag, END);
        assert_eq!(of(END).len(), 1);
    }
}

// ---- the judge of the stated values ----

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn a_program_that_misses_one_stated_value_or_count_fails_the_case_by_name() {
    for case in payment_cases() {
        let sound = oracle(&case.stream);
        for s in &case.stated {
            let mut outputs = sound.clone();
            put(&mut outputs, s.epoch_id, s.slot, s.field, s.value ^ 1);
            let found = stated_failures(&case, "pipeline", &outputs);
            assert_eq!(found.len(), 1, "{}: {found:?}", case.id);
            for word in ["pipeline", s.field, &format!("epoch {}", s.epoch_id), &format!("required {}", s.value), &format!("found {}", s.value ^ 1)] {
                assert!(found[0].contains(word), "{}: {word} in {}", case.id, found[0]);
            }
        }
    }
    let case = case("P3");
    let sound = oracle(&case.stream);
    let mut outputs = sound.clone();
    outputs.egress.extend(outputs.egress.clone());
    assert_eq!(stated_failures(&case, "oracle", &outputs).len(), 1);
    let mut outputs = sound.clone();
    outputs.dlq.extend([0; 128]);
    assert_eq!(stated_failures(&case, "oracle", &outputs).len(), 1);
    // A barrier that is not there holds no value.
    let mut outputs = sound;
    outputs.tables.remove(&25);
    assert_eq!(stated_failures(&case, "oracle", &outputs).len(), 1);
}

// ---- the rejected cases ----

/// The bytes the list of §9.3 changes in a payment of 2,500 with number 1 to slot 3 with account slot 1.
fn rejected() -> Vec<(&'static str, Vec<(usize, Vec<u8>)>)> {
    let ts = |ns: u64| vec![(8, ns.to_le_bytes().to_vec())];
    let amount = |cents: i64| vec![(24, cents.to_le_bytes().to_vec())];
    vec![
        ("P1-number-65535", vec![(68, vec![0xFF, 0xFF])]),
        ("P1-account-slot-2", vec![(64, vec![2])]),
        ("P1-domain-1", vec![(16, vec![1])]),
        ("P1-statement-slot", vec![(16, vec![5]), (64, vec![3])]),
        ("P1-auth-slot", vec![(16, vec![2]), (64, vec![0])]),
        ("P1-byte-70", vec![(70, vec![1])]),
        ("P1-byte-127", vec![(127, vec![1])]),
        ("P1-amount-0", amount(0)),
        ("P1-amount-minus-1", amount(-1)),
        ("P1-amount-100000000", amount(100_000_000)),
        ("P1-secondary-1", vec![(32, vec![1])]),
        ("P1-before-the-opening-day", ts((FIRST - 1) * DAY - 1)),
        ("P1-at-the-end", ts((FIRST + 60) * DAY)),
        ("P1-without-crc", vec![(40, vec![0; 5])]),
    ]
}

// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-609, NC-GYM-CARD-PROOF-610
#[test]
fn each_rejected_case_adds_one_record_to_p1_with_the_change_the_list_names() {
    let (cases, list) = (rejected_cases(), rejected());
    assert_eq!(cases.iter().map(|c| c.id).collect::<Vec<_>>(), list.iter().map(|l| l.0).chain(["P1-at-version-1"]).collect::<Vec<_>>());
    let p1 = case("P1").stream;
    for (case, (id, changes)) in cases.iter().zip(&list) {
        assert_eq!(case.without, p1, "{id}");
        let added = case.stream.records.iter().zip(&p1.records).position(|(a, b)| a != b).expect("a record that P1 does not have");
        let mut rest = case.stream.clone();
        let record = rest.records.remove(added);
        assert_eq!(rest, p1, "{id}: one record is added and nothing else");
        // It stands in a window of 10 January.
        let ticks = p1.records[..added].iter().filter(|r| r.status_flag == TICK).count();
        assert!((217..=240).contains(&ticks), "{id}: {ticks}");

        let mut required = *to_bytes(&record);
        required[8..16].copy_from_slice(&at(10, 9, 30).to_le_bytes());
        required[16..40].fill(0);
        required[16] = 3;
        required[20..24].copy_from_slice(&[5, 0, 0x01, 0xA0]);
        required[24..32].copy_from_slice(&2_500i64.to_le_bytes());
        required[44] = 1;
        required[45..].fill(0);
        required[64] = 1;
        required[68] = 1;
        for (from, bytes) in changes {
            required[*from..][..bytes.len()].copy_from_slice(bytes);
        }
        if *id != "P1-without-crc" {
            let crc = nc_gym_card_oracle::record_crc(&required);
            required[40..44].copy_from_slice(&crc.to_le_bytes());
        }
        assert_eq!(to_bytes(&record), &required, "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-609, NC-GYM-CARD-PROOF-610
#[test]
fn the_oracle_rejects_each_of_them_with_reason_11_and_leaves_every_slot_as_without_it() {
    let cases = rejected_cases();
    assert_eq!(cases.len(), 15);
    for case in cases {
        let (outputs, without) = (oracle(&case.stream), oracle(&case.without));
        assert_eq!(outputs.dlq.len(), 128, "{}", case.id);
        assert_eq!((outputs.dlq[45], number(&outputs.dlq[46..48])), (0, 11), "{}", case.id);
        assert!(without.dlq.is_empty() && without.tables.len() == 61);
        assert!(outputs.tables == without.tables && outputs.egress == without.egress, "{}", case.id);
        let constants = case.stream.constants(1).unwrap();
        assert_eq!(rejected_failures("oracle", &constants, &outputs, &without), Vec::<String>::new(), "{}", case.id);
    }
}

// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-610
#[test]
fn at_rules_version_1_the_payment_of_p1_is_the_rejected_record() {
    let case = rejected_cases().pop().unwrap();
    assert_eq!(case.id, "P1-at-version-1");
    assert_eq!(case.stream, EdgeStream { rules_version: 1, ..self::case("P1").stream });
    assert_eq!(case.without, EdgeStream { rules_version: 1, ..self::case("P0").stream });
}

// @spec NC-GYM-CARD-PROOF-609, NC-GYM-CARD-PROOF-610
#[test]
fn a_program_that_takes_rejects_otherwise_or_applies_a_rejected_payment_fails_the_case() {
    let case = rejected_cases().remove(0);
    let constants = case.stream.constants(1).unwrap();
    let (sound, without) = (oracle(&case.stream), oracle(&case.without));
    let damages: [(&str, fn(&mut Outputs)); 7] = [
        ("no dead letter", |o| o.dlq.clear()),
        ("a second dead letter", |o| o.dlq.extend(o.dlq.clone())),
        ("another reason", |o| o.dlq[46] = 10),
        ("another operator", |o| o.dlq[45] = 0xFF),
        ("a slot", |o| o.tables.get_mut(&11).unwrap()[LEDGER as usize * 64 + 38] = 2),
        ("the egress", |o| o.egress[0] ^= 1),
        ("a barrier too few", |o| drop(o.tables.remove(&61))),
    ];
    for (what, damage) in damages {
        let mut outputs = sound.clone();
        damage(&mut outputs);
        let found = rejected_failures("pipeline", &constants, &outputs, &without);
        assert!(!found.is_empty() && found.iter().all(|f| f.starts_with("pipeline")), "{what}: {found:?}");
    }
    // The tag comes from the manifest, so two streams have two.
    let mut outputs = sound;
    outputs.tables.values_mut().for_each(|table| table[..8].fill(9));
    assert_eq!(rejected_failures("pipeline", &constants, &outputs, &without), Vec::<String>::new());
}

// ---- two runs that may differ in named fields ----

// @spec NC-GYM-CARD-PROOF-610, NC-GYM-CARD-PROOF-616, NC-GYM-CARD-PROOF-650
#[test]
fn a_difference_outside_the_named_fields_and_from_the_named_barrier_on_is_found_and_no_other() {
    let stream = case("P1").stream;
    let (constants, sound) = (stream.constants(1).unwrap(), oracle(&stream));
    let but = [(SlotKind::World, "run_tag"), (SlotKind::Ledger, "past_due")];
    let differ = |damage: &dyn Fn(&mut Outputs), from| {
        let mut other = sound.clone();
        damage(&mut other);
        assert_eq!(
            difference_but_for(&constants, &sound, &other, from, &but).is_some(),
            difference_but_for(&constants, &other, &sound, from, &but).is_some()
        );
        difference_but_for(&constants, &sound, &other, from, &but)
    };
    assert_eq!(differ(&|_| {}, 1), None);
    // Every byte of every slot counts, but for bytes 0..8 of WORLD and byte 56 of a LEDGER slot.
    for slot in 0..17usize {
        for byte in 0..64 {
            let named = (slot == 0 && byte < 8) || ((3..=4).contains(&slot) && byte == 56);
            let found = differ(&|o| o.tables.get_mut(&30).unwrap()[slot * 64 + byte] ^= 1, 26);
            assert_eq!(found.is_none(), named, "slot {slot}, byte {byte}: {found:?}");
            if let Some(what) = found {
                assert!(what.contains("epoch 30") && what.contains(&format!("slot {slot}")), "{what}");
            }
        }
    }
    let early: &dyn Fn(&mut Outputs) = &|o| o.tables.get_mut(&25).unwrap()[200] ^= 1;
    assert!(differ(early, 26).is_none() && differ(early, 25).is_some());
    assert!(differ(&|o| drop(o.tables.remove(&40)), 26).is_some(), "a barrier one of them does not have");
    assert!(differ(&|o| o.egress[127] ^= 1, 26).is_some());
    assert!(differ(&|o| o.dlq.extend([0; 128]), 26).is_some());
}

// @spec NC-GYM-CARD-PROOF-650
#[test]
fn from_26_january_on_p1_and_p2_differ_in_the_mark_alone() {
    let (one, two) = (case("P1").stream, case("P2").stream);
    let constants = one.constants(1).unwrap();
    let (a, b) = (oracle(&one), oracle(&two));
    let but = [(SlotKind::World, "run_tag"), (SlotKind::Ledger, "past_due"), (SlotKind::Statement, "flags")];
    assert_eq!(difference_but_for(&constants, &a, &b, 26, &but), None);
    assert!(difference_but_for(&constants, &a, &b, 25, &but).is_some(), "at the barrier of the 25th the payment of P2 waits");
    assert!(difference_but_for(&constants, &a, &b, 26, &but[..2]).is_some(), "and the mark is on the statement");
}

// ---- rules versions 1 and 2 ----

/// A model that damages what another answers: outcomes by position, and one byte of every table.
struct Damaged {
    model: Model,
    seen: u64,
    outcome: fn(u64, &mut Outcome),
    byte: Option<usize>,
}

impl PaymentModel for Damaged {
    fn push(&mut self, record: &[u8; 128]) -> Outcome {
        let mut outcome = self.model.push(record);
        (self.outcome)(self.seen, &mut outcome);
        self.seen += 1;
        outcome
    }
    fn slot_count(&self) -> u64 {
        self.model.slot_count()
    }
    fn slots(&self) -> Vec<u8> {
        let mut slots = self.model.slots();
        if let Some(byte) = self.byte {
            slots[byte] ^= 1;
        }
        slots
    }
}

/// The records of `golden` with its parameters.
fn golden() -> EdgeStream {
    fixture("golden")
}

/// The records of a fixture of version 1 with its parameters.
fn fixture(name: &str) -> EdgeStream {
    let dir = scratch(name);
    let stream = fixtures::Stream::load(name, &dir).unwrap();
    let p = &stream.manifest.params;
    EdgeStream {
        accounts: p.accounts,
        start_day: p.start_date,
        days: p.days(),
        approvals: p.approvals_per_account,
        issuers: p.issuers,
        rules_version: 1,
        late_fees: [0, 0],
        hold_days: 0,
        period_s: p.settlement_period_s,
        records: stream.records.to_vec(),
    }
}

// @spec NC-GYM-CARD-PROOF-649
#[test]
fn two_models_of_the_oracle_run_golden_and_p0_alike_under_both_versions_but_for_minimum_and_marks() {
    for stream in [golden(), case("P0").stream] {
        let constants = stream.constants(1).unwrap();
        let (mut one, mut two) = (model(&stream.at_version(1)), model(&stream.at_version(2)));
        assert_eq!(version_difference(&constants, &stream.records, &mut one, &mut two), None);
    }
    // With a payment they do not.
    let stream = case("P1").stream;
    let (mut one, mut two) = (model(&stream.at_version(1)), model(&stream.at_version(2)));
    assert!(version_difference(&stream.constants(1).unwrap(), &stream.records, &mut one, &mut two).is_some());
}

// @spec NC-GYM-CARD-PROOF-649
#[test]
fn a_model_that_differs_between_the_versions_in_an_outcome_or_another_field_is_found() {
    let stream = case("P0").stream;
    let constants = stream.constants(1).unwrap();
    let run = |outcome: fn(u64, &mut Outcome), byte: Option<u32>| {
        let mut two = Damaged { model: model(&stream.at_version(2)), seen: 0, outcome, byte: byte.map(|b| b as usize) };
        version_difference(&constants, &stream.records, &mut model(&stream.at_version(1)), &mut two)
    };
    assert_eq!(run(|_, _| {}, None), None);
    assert!(run(|i, o| o.egress ^= i == 40, None).is_some_and(|w| w.contains("record 40")));
    assert!(run(|i, o| o.checkpoint &= i < 500, None).is_some(), "a barrier that one of them does not accept");
    // LEDGER cycle_payments, and a byte beside each field that may differ.
    for byte in [LEDGER * 64 + 48, LEDGER * 64 + 57, STATEMENT_0 * 64 + 40, STATEMENT_0 * 64 + 42, STATEMENT_0 * 64 + 48, 0] {
        assert!(run(|_, _| {}, Some(byte)).is_some(), "byte {byte}");
    }
    for byte in [LEDGER * 64 + 56, STATEMENT_0 * 64 + 41, STATEMENT_0 * 64 + 44, STATEMENT_0 * 64 + 47] {
        assert_eq!(run(|_, _| {}, Some(byte)), None, "byte {byte}");
    }
}

/// What the pipeline makes of a stream under the run tag 1, which no manifest can give to both versions: its chain and
/// its settlement over files in memory, stopped once at each barrier for the table and run once whole for the sinks.
fn pipeline_with_tag_1(stream: &EdgeStream) -> Outputs {
    use nc_dst::scenario::{bytes_of, export, BASE};
    use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
    let constants = stream.constants(1).unwrap();
    let run = |stop_at: Option<u64>| {
        let world = SimWorld::new();
        let source = SimSource::new(&world, stream.records.clone().into());
        let (source, settlement) = crate::settle::Settlement::with_source(constants, source);
        let mut builder = nanocrick::Pipeline::builder()
            .layout(crate::wire::LAYOUT_ID)
            .profile(crate::wire::PROFILE_ID)
            .slot_count(constants.slot_count())
            .operators(crate::ops::chain(&constants))
            .tick_handler(settlement)
            .source(source)
            .sink(SimSink::new(&world, SinkKind::Egress))
            .dlq(SimSink::new(&world, SinkKind::Dlq))
            .storage(SimStorage::new(&world))
            .savepoint(BASE);
        if let Some(epoch) = stop_at {
            builder = builder.stop_at_epoch(epoch);
        }
        builder.build().unwrap().run().unwrap();
        world
    };
    let mut outputs = Outputs::default();
    for barrier in stream.records.iter().filter(|r| r.status_flag == CHECKPOINT) {
        let image = Image::from_bytes(&export(&run(Some(barrier.sequence_id))).unwrap().0).unwrap();
        // A hostile stream has a CHECKPOINT that commits nothing; the run then stops at the next one that does.
        assert!(image.header.epoch_id >= barrier.sequence_id);
        outputs.tables.insert(image.header.epoch_id, image.slots);
    }
    let world = run(None);
    let whole = world.lock();
    (outputs.egress, outputs.dlq) = (bytes_of(&whole.egress), bytes_of(&whole.dlq));
    outputs
}

// @spec NC-GYM-CARD-RULES-WIRE-125
#[test]
fn the_pipeline_runs_a_stream_without_payments_alike_under_both_versions_with_the_same_run_tag() {
    // `short` ends before a due day, so of the three fields only the minimum can differ in it; P0 has both marks.
    let streams = [("short", fixture("short"), 1), ("hostile-short", fixture("hostile-short"), 1), ("P0", case("P0").stream, 3)];
    for (name, stream, fields_that_differ) in streams {
        assert!(stream.records.iter().all(|r| is_control(r) || r.category_code != 5), "{name} has a payment");
        let constants = stream.constants(1).unwrap();
        let (one, two) = (pipeline_with_tag_1(&stream.at_version(1)), pipeline_with_tag_1(&stream.at_version(2)));
        assert!(one.tables.len() > 1 && !one.egress.is_empty(), "{name}");
        assert_eq!(one.dlq.is_empty(), name != "hostile-short", "{name}");
        let but = [(SlotKind::Statement, "flags"), (SlotKind::Statement, "minimum_due"), (SlotKind::Ledger, "past_due")];
        assert_eq!(difference_but_for(&constants, &one, &two, 0, &but), None, "{name}");
        // Without leave for one of them the runs differ, so these are two runs and not one.
        let needed = (0..3).filter(|&i| {
            let others: Vec<_> = but.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, field)| *field).collect();
            difference_but_for(&constants, &one, &two, 0, &others).is_some()
        });
        assert_eq!(needed.count(), fields_that_differ, "{name}");
    }
}

// ---- calendar ----

/// Epoch days: 2027-12-01 and the first days of the months after it.
const DECEMBER: u32 = 21_153;
const JANUARY: u32 = DECEMBER + 31;
const FEBRUARY: u32 = JANUARY + 31;
const MARCH: u32 = FEBRUARY + 29;

// @spec NC-GYM-CARD-PROOF-615
#[test]
fn the_due_days_of_the_calendar_follow_its_own_table_of_months() {
    let day = |month: u32, dom: u32| month + dom - 1;
    for (cycle_day, dom) in [(1, 24), (5, 28)] {
        assert_eq!(due_days(cycle_day), [DECEMBER, JANUARY, FEBRUARY, MARCH].map(|m| day(m, dom)), "cycle day {cycle_day}");
    }
    for (cycle_day, dom) in [(6, 1), (24, 19), (28, 23)] {
        assert_eq!(due_days(cycle_day), [JANUARY, FEBRUARY, MARCH].map(|m| day(m, dom)), "cycle day {cycle_day}");
    }
    assert_eq!((1..=28).map(|c| due_days(c).len()).sum::<usize>(), 5 * 4 + 23 * 3);
    let source = include_str!("calendar.rs");
    for word in ["last_statement", "nc_gym_card_oracle", "wire::", "day_of", "civil", "epoch_day(", "months_touched", "crate::settle"] {
        assert!(!source.contains(word), "{word}");
    }
}

fn calendar_field(outputs: &Outputs, epoch: u64, slot: u32, offset: usize, width: usize) -> i64 {
    number(&outputs.tables[&epoch][slot as usize * 64 + offset..][..width])
}

// @spec NC-GYM-CARD-PROOF-612
#[test]
fn the_calendar_has_four_accounts_for_each_cycle_day_and_two_ticks_a_day() {
    let stream = calendar();
    assert_eq!((stream.accounts, stream.start_day, stream.days, stream.rules_version, stream.period_s), (112, DECEMBER, 122, 2, 43_200));
    let of = |status: u8| -> Vec<u64> { stream.records.iter().filter(|r| r.status_flag == status).map(|r| r.timestamp_ns).collect() };
    let start = u64::from(DECEMBER) * DAY;
    assert_eq!(of(TICK), (0..=244).map(|half| start + half * 12 * HOUR).collect::<Vec<_>>());
    assert_eq!(of(CHECKPOINT), (0..=122).map(|day| start + day * DAY).collect::<Vec<_>>());
    assert_eq!((stream.records.last().unwrap().status_flag, of(END).len()), (END, 1));
    assert!(stream.records.iter().all(is_sealed));
    let opened: Vec<(u32, u8)> = stream.records.iter().filter(|r| r.category_code == 1).map(|r| (r.domain_id, r.payload[0])).collect();
    assert_eq!(opened, (0..112).map(|a| (1 + a, (a / 4 + 1) as u8)).collect::<Vec<_>>());
    for kind in [2, 3, 4] {
        let amounts: Vec<i64> = stream.records.iter().filter(|r| r.category_code == kind).map(|r| r.primary_value).collect();
        assert_eq!(amounts, vec![100_000; 112], "kind {kind}");
    }
    assert_eq!(PAYERS, [Payer::OnTime, Payer::InParts, Payer::Late, Payer::Short]);
}

// @spec NC-GYM-CARD-PROOF-612, NC-GYM-CARD-PROOF-615
#[test]
fn every_account_of_the_calendar_pays_in_the_windows_its_kind_names() {
    let stream = calendar();
    for account in 0..112u32 {
        let cycle_day = account / 4 + 1;
        // The payment and the TICK that ends its window, in half days after the start of the due day.
        let kind: &[(i64, u64)] = [&[(2_500, 2)][..], &[(1_000, 0), (1_500, 2)], &[(2_500, 3)], &[(2_499, 2)]][account as usize % 4];
        let mut required = vec![];
        for due in due_days(cycle_day) {
            required.extend(kind.iter().map(|&(amount, half)| (amount, u64::from(due) * DAY + half * 12 * HOUR)));
        }
        let mut found = vec![];
        for (i, record) in stream.records.iter().enumerate().filter(|(_, r)| r.category_code == 5 && r.domain_id == 1 + 112 + account) {
            let tick = stream.records[i..].iter().find(|r| r.status_flag == TICK).unwrap().timestamp_ns;
            assert!((tick - 12 * HOUR..tick).contains(&record.timestamp_ns), "account {account}: stamped in its window");
            assert_eq!(number(&record.payload[..4]), i64::from(1 + account));
            assert_eq!(number(&record.payload[4..6]), found.len() as i64, "account {account}: numbered from 0");
            found.push((record.primary_value, tick));
        }
        assert_eq!(found, required, "account {account}");
    }
}

// @spec NC-GYM-CARD-PROOF-613, NC-GYM-CARD-PROOF-614
#[test]
fn the_oracle_marks_the_accounts_of_the_calendar_exactly_for_the_due_days_they_miss() {
    let outputs = oracle(&calendar());
    assert_eq!(mark_failures("oracle", &outputs), Vec::<String>::new());
    assert!(outputs.dlq.is_empty() && outputs.egress.len() == 112 * 128);
    // Counted here without the judge: marks on the four statements, and the one still in the ledger.
    let (last, statement) = (123, |account: u32, cycle: u32| 1 + 2 * 112 + account * 4 + cycle);
    for account in 0..112 {
        let on_statements: i64 = (0..4).map(|c| calendar_field(&outputs, last, statement(account, c), 41, 1)).sum();
        let marks = on_statements + calendar_field(&outputs, last, 1 + 112 + account, 56, 1);
        let cycle_day = account / 4 + 1;
        let missed = if account % 4 < 2 { 0 } else if cycle_day <= 5 { 4 } else { 3 };
        assert_eq!(marks, missed, "account {account}");
        for cycle in 0..4 {
            assert_eq!(calendar_field(&outputs, last, statement(account, cycle), 44, 4), 2_500, "account {account}: every minimum is 2,500");
        }
        // The table of the attack agrees with the due days the oracle writes.
        let due: Vec<u32> = (0..4).map(|c| calendar_field(&outputs, last, statement(account, c), 32, 4) as u32).filter(|d| *d < DECEMBER + 122).collect();
        assert_eq!(due, due_days(cycle_day), "account {account}");
    }
}

// @spec NC-GYM-CARD-PROOF-613, NC-GYM-CARD-PROOF-614
#[test]
fn a_mark_too_many_too_few_or_on_another_day_fails_the_calendar() {
    let sound = oracle(&calendar());
    let ledger = |account: usize| (1 + 112 + account) * 64 + 56;
    let flags = |account: usize, cycle: usize| (1 + 2 * 112 + account * 4 + cycle) * 64 + 41;
    // Cycle day 1: due on 24 January, which is closed at the barrier of the 25th, epoch 56.
    let damages: [(&str, usize, &dyn Fn(&mut BTreeMap<u64, Vec<u8>>)); 6] = [
        ("the on-time account marked once in its ledger", 0, &|t| t.get_mut(&56).unwrap()[ledger(0)] = 1),
        ("the account that pays in parts marked on a statement", 1, &|t| t.values_mut().skip(70).for_each(|t| t[flags(1, 2)] = 1)),
        ("the late account never marked for 24 January", 2, &|t| t.range_mut(56..=63).for_each(|(_, t)| t[ledger(2)] = 0)),
        ("the late account marked a day late", 2, &|t| t.get_mut(&56).unwrap()[ledger(2)] = 0),
        ("the short account without a mark on a statement", 3, &|t| t.values_mut().for_each(|t| t[flags(3, 1)] = 0)),
        ("the short account of cycle day 28 not marked at the end", 111, &|t| t.values_mut().for_each(|t| t[flags(111, 3)] = 0)),
    ];
    for (what, account, damage) in damages {
        let mut outputs = sound.clone();
        damage(&mut outputs.tables);
        assert!(outputs != sound, "{what}: the damage changes nothing");
        let found = mark_failures("pipeline", &outputs);
        assert!(found.iter().any(|f| f.starts_with("pipeline") && f.contains(&format!("account {account}"))), "{what}: {found:?}");
    }
    assert!(!mark_failures("pipeline", &Outputs::default()).is_empty(), "nothing judged is no pass");
}

// ---- a model's outputs, and the files of a stream ----

// @spec NC-GYM-CARD-PROOF-607
#[test]
fn the_outputs_of_a_model_have_the_output_forms_of_the_rules_and_a_table_at_every_barrier() {
    for stream in [case("P19").stream, rejected_cases().remove(0).stream] {
        assert_eq!(outputs_of(&mut model(&stream), &stream.records), oracle(&stream));
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp").join(format!("proof-compare-payments-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn written(name: &str, stream: &EdgeStream) {
    let dir = scratch(name);
    let manifest = stream.write(&dir, name).unwrap();
    let bytes = std::fs::read(dir.join("ingress.bin")).unwrap();
    assert_eq!(bytes, stream.records.iter().flat_map(to_bytes).copied().collect::<Vec<u8>>());
    assert_eq!((manifest.kind(), manifest.rules_version()), (Kind::Edited, stream.rules_version));
    assert!(matches!(&manifest.derivation, Derivation::Edited { label, .. } if label == name));
    let p = &manifest.params;
    assert_eq!((p.accounts, p.start_date, p.days(), p.approvals_per_account, p.issuers), (stream.accounts, stream.start_day, stream.days, stream.approvals, stream.issuers));
    assert_eq!(p.settlement_period_s, stream.period_s);
    assert_eq!((manifest.records.checkpoint, manifest.records.tick), (61, 1_441), "the counts of the file");
    // The start checks of a run accept the directory.
    assert_eq!(crate::run::check_inputs(&dir, &crate::run::Options::default()).unwrap(), manifest);
}

// @spec NC-GYM-CARD-PROOF-607
#[test]
fn a_stream_is_written_with_a_manifest_of_kind_edited_that_the_start_checks_accept() {
    written("version-1", &case("P0").stream.at_version(1));
}

// @spec NC-GYM-CARD-PROOF-607
#[test]
fn a_stream_with_payments_is_written_with_a_manifest_of_rules_version_2() {
    written("version-2", &case("P1").stream);
}

/// F0 with fee amounts and a term that no default has.
fn at_version_4() -> EdgeStream {
    EdgeStream { late_fees: [2_000, 2_900], ..stream_of_f0() }.with_hold_days(9)
}

fn stream_of_f0() -> EdgeStream {
    super::worked::fee_cases().into_iter().find(|c| c.id == "F0").expect("a fee case").stream
}

// @spec NC-GYM-CARD-PROOF-1208
#[test]
fn a_stream_of_version_4_is_written_with_its_amounts_and_its_term_and_no_share_of_uncleared_purchases() {
    let stream = at_version_4();
    let dir = scratch("version-4");
    let manifest = stream.write(&dir, "version-4").unwrap();
    assert_eq!((manifest.kind(), manifest.rules_version()), (Kind::Edited, 4));
    let text = std::fs::read_to_string(dir.join(files::MANIFEST)).unwrap();
    for (name, value) in [("late_fee_first", "2000"), ("late_fee_repeat", "2900"), ("hold_days", "9"), ("uncleared_permille", "0")] {
        let line = text.lines().find(|line| line.split_whitespace().next() == Some(name)).unwrap_or_else(|| panic!("no line {name}: {text}"));
        assert_eq!(line.split_whitespace().last(), Some(value), "{line}");
    }
    assert_eq!(crate::run::check_inputs(&dir, &crate::run::Options::default()).unwrap(), manifest);
}

// @spec NC-GYM-CARD-PROOF-1208
#[test]
fn the_run_constants_of_a_stream_of_version_4_have_its_amounts_and_its_term() {
    let constants = at_version_4().constants(1).unwrap();
    let p = constants.params();
    assert_eq!((p.rules_version, p.late_fee_first, p.late_fee_repeat, p.hold_days), (4, 2_000, 2_900, 9));
}

// @spec NC-GYM-CARD-PROOF-1208
#[test]
fn a_stream_with_other_amounts_of_the_late_fee_stays_at_version_4_and_rises_to_3_from_below() {
    for (stream, version) in [(calendar(), 3), (stream_of_f0(), 3), (at_version_4(), 4)] {
        assert_eq!(stream.with_late_fees([1, 2]), EdgeStream { rules_version: version, late_fees: [1, 2], ..stream.clone() });
    }
}

/// Two tables that differ in one bit, and the name the difference has. The bytes 37, 58 and 42 are reserved or part of
/// another field at version 2.
fn a_difference_has_the_name_of_version_3(stream: &EdgeStream) {
    let constants = stream.constants(1).unwrap();
    let sound = oracle(stream);
    let epoch = *sound.tables.keys().next_back().unwrap();
    for (slot, byte, bit, name) in [(LEDGER, 37, 3, "payments_owed"), (LEDGER, 58, 0, "cycle_late_fee"), (STATEMENT_0, 42, 0, "late_fee")] {
        let mut other = sound.clone();
        other.tables.get_mut(&epoch).unwrap()[slot as usize * 64 + byte] ^= 1 << bit;
        let found = difference_but_for(&constants, &sound, &other, 0, &[]).expect("a difference");
        assert!(found.starts_with(&format!("epoch {epoch}, slot {slot}, ")) && found.contains(&format!("byte {byte} ({name}): ")), "{found}");
    }
}

// @spec NC-GYM-CARD-PROOF-1081, NC-GYM-CARD-PROOF-1184
#[test]
fn a_difference_between_two_runs_of_version_3_is_named_by_the_fields_of_version_3() {
    a_difference_has_the_name_of_version_3(&stream_of_f0());
    // As the failure of a case of `attack oracle` prints it.
    let damaged = Twin { resumed: |_, resumed| resumed.outputs.tables.values_mut().last().unwrap()[LEDGER as usize * 64 + 58] ^= 1, ..SOUND };
    let report = attacked("named-by-version", Some("T8"), &damaged);
    assert!(!report.passed() && report.failures.iter().any(|f| f.contains("byte 58 (cycle_late_fee): ")), "{:?}", report.failures);
}

// @spec NC-GYM-CARD-PROOF-1208
#[test]
fn a_difference_between_two_runs_of_version_4_is_named_by_the_fields_of_version_4() {
    a_difference_has_the_name_of_version_3(&at_version_4());
}

// ---- the attack over all cases ----

/// The oracle in the place of both programs, each damaged on demand.
struct Twin {
    pipeline: fn(&str, &mut Ran),
    stopped: fn(&str, &mut Outputs),
    resumed: fn(&str, &mut Resumed),
    oracle: fn(&EdgeStream, &mut Outputs),
    /// A byte of every table that a model of rules version 2 gets wrong.
    model: Option<usize>,
}

/// The text of `report statements` over the last table of a run at rules version 3 or higher.
fn printed(stream: &EdgeStream, outputs: &Outputs) -> String {
    let mut text = String::new();
    if stream.rules_version >= 3 {
        let slots = outputs.tables.last_key_value().expect("a barrier").1.clone();
        let image = Image { header: nanocrick::abi::bytemuck::Zeroable::zeroed(), slots };
        let constants = stream.constants(1).unwrap();
        (0..stream.accounts).for_each(|account| crate::proof::report_cmd::statements(&image, &constants, account, &mut text));
    }
    text
}

/// The digest of every run of [`Twin`].
const SAME: &str = "the digest";

const SOUND: Twin = Twin { pipeline: |_, _| {}, stopped: |_, _| {}, resumed: |_, _| {}, oracle: |_, _| {}, model: None };

impl Programs for Twin {
    fn pipeline(&self, name: &str, stream: &EdgeStream) -> Result<Ran, ProofError> {
        let outputs = oracle(stream);
        let comparison = Comparison { compared: outputs.tables.keys().copied().collect(), sinks_whole: Some(true), ..Comparison::default() };
        let (checked, statements) = (outputs.tables.len(), printed(stream, &outputs));
        let mut ran = Ran { outputs, comparison, violations: vec![], checked, statements, digest: SAME.to_owned() };
        (self.pipeline)(name, &mut ran);
        Ok(ran)
    }
    fn stopped(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Outputs, ProofError> {
        assert_eq!(epoch_id, 25, "{name}");
        let mut outputs = oracle(stream);
        let last = outputs.tables.pop_last().expect("a barrier");
        outputs.tables = BTreeMap::from([last]);
        (self.stopped)(name, &mut outputs);
        Ok(outputs)
    }
    fn resumed(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Resumed, ProofError> {
        let required = if name == "L30" { 2 } else if expiry::EXPIRY_IDS.contains(&name) { 5 } else { 11 };
        assert_eq!(epoch_id, required, "{name}");
        let mut outputs = oracle(stream);
        outputs.tables.retain(|epoch, _| *epoch >= epoch_id);
        let mut resumed = Resumed { outputs, digest: SAME.to_owned() };
        (self.resumed)(name, &mut resumed);
        Ok(resumed)
    }
    fn oracle(&self, stream: &EdgeStream) -> Result<Outputs, ProofError> {
        let mut outputs = oracle(stream);
        (self.oracle)(stream, &mut outputs);
        Ok(outputs)
    }
    fn oracle_with_tag(&self, stream: &EdgeStream, run_tag: u64) -> Result<Outputs, ProofError> {
        let mut outputs = run_oracle(model_of(stream, run_tag), stream);
        (self.oracle)(stream, &mut outputs);
        Ok(outputs)
    }
    fn model(&self, stream: &EdgeStream) -> Result<Box<dyn PaymentModel>, ProofError> {
        Ok(Box::new(Damaged { model: model(stream), seen: 0, outcome: |_, _| {}, byte: self.model.filter(|_| stream.rules_version == 2) }))
    }
}

fn attacked(name: &str, case: Option<&str>, programs: &dyn Programs) -> SuiteReport {
    let scratch = scratch(name);
    std::fs::create_dir_all(&scratch).unwrap();
    let context = SuiteContext { scale: Scale::Fast, binary: "no-such-binary".into(), scratch, case: case.map(str::to_owned) };
    attack(&context, programs).unwrap()
}

// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-608, NC-GYM-CARD-PROOF-609, NC-GYM-CARD-PROOF-610, NC-GYM-CARD-PROOF-611, NC-GYM-CARD-PROOF-612, NC-GYM-CARD-PROOF-616, NC-GYM-CARD-PROOF-649, NC-GYM-CARD-PROOF-650, NC-GYM-CARD-PROOF-662
#[test]
fn the_attack_runs_every_case_and_counts_each_assertion_as_often_as_it_applies() {
    let ids = case_ids();
    let rejected = rejected();
    let required: Vec<&str> = IDS
        .into_iter()
        .chain(rejected.iter().map(|r| r.0))
        .chain(["P1-at-version-1", "calendar", "golden-versions", "P0-versions", "P1-and-P2"])
        .chain(worked::FEE_IDS)
        .chain(["calendar-fees", "F8-versions-2-3", "P0-versions-2-3"])
        .chain(worked::OVERTAKEN_IDS)
        .chain(expiry::EXPIRY_IDS)
        .chain(["L1-versions-3-4", "F0-versions-3-4"])
        .chain(limit::LIMIT_IDS)
        .chain(["expiry-versions-4-5", "L1-versions-4-5"])
        .collect();
    assert_eq!(ids, required);
    let report = attacked("all", None, &SOUND);
    assert!(report.passed(), "{}", report.render());
    assert_eq!((report.cases_passed, report.cases_failed), (41 + 28 + 3 + 17 + 33 + 2 + 42 + 2, 0));
    // Every case is compared barrier by barrier.
    for (name, times) in [
        (super::super::AGREES, 22 + 15 + 1 + 3 + 28 + 3 + 17 + 33 + 2 + 42 + 2),
        (assertion::PIPELINE, 22),
        (assertion::ORACLE, 22),
        (assertion::STOPPED, 22),
        (assertion::INVARIANTS, 22),
        (assertion::REJECTED, 15),
        (assertion::MARKS, 1),
        (assertion::VERSIONS, 2),
        (assertion::SIDES, 1),
        (assertion::FEE_PIPELINE, 28),
        (assertion::FEE_ORACLE, 28),
        (assertion::FEE_STREAMS, 1),
        (assertion::FEE_INVARIANTS, 28),
        (assertion::YEAR_TOTALS, 7),
        (assertion::FEE_LINES, 3),
        (assertion::OVERTAKEN_INVARIANTS, 17),
        (assertion::CALENDAR_FEES, 1),
        (assertion::VERSIONS_2_AND_3, 2),
        (assertion::OVERTAKEN_PIPELINE, 17),
        (assertion::OVERTAKEN_ORACLE, 17),
        (assertion::OVERTAKEN_STREAMS, 1),
        (assertion::RESUMED, 17),
        (assertion::SAVEPOINT, 1),
        (assertion::EXPIRY_PIPELINE, 33),
        (assertion::EXPIRY_ORACLE, 33),
        (assertion::EXPIRY_INVARIANTS, 33),
        (assertion::EXPIRY_RESUMED, 33),
        (assertion::EXPIRY_STREAMS, 1),
        (assertion::VERSIONS_3_AND_4, 2),
        (assertion::LIMIT_PIPELINE, 42),
        (assertion::LIMIT_ORACLE, 42),
        (assertion::LIMIT_INVARIANTS, 42),
        (assertion::LIMIT_STREAMS, 1),
        (assertion::TABLES_PIPELINE, 2),
        (assertion::TABLES_ORACLE, 2),
        (assertion::VERSIONS_4_AND_5, 2),
    ] {
        let count = report.assertions.get(name).unwrap_or_else(|| panic!("no assertion {name:?}"));
        assert_eq!((count.evaluated, count.floor, count.failed), (times, times, 0), "{name}");
    }
}

// @spec NC-GYM-CARD-PROOF-933, NC-GYM-CARD-PROOF-1047
#[test]
fn every_case_prints_how_many_savepoints_it_compared() {
    let report = attacked("counts", None, &SOUND);
    for id in case_ids() {
        let line = report.notes.iter().find_map(|n| n.strip_prefix(&format!("{id}: "))?.strip_suffix(" epochs compared"));
        let line = line.unwrap_or_else(|| panic!("{id}: {:?}", report.notes));
        // 60 days and the start. A case of two runs that each meet the oracle names both and no sum; of a rejected case
        // only the run with the rejected record is held to the oracle.
        let required = match id.as_str() {
            "P0-versions" | "P1-and-P2" | "F8-versions-2-3" | "P0-versions-2-3" => "2 x 61".to_owned(),
            "F0-versions-3-4" => "2 x 92".to_owned(),
            "L1-versions-3-4" | "L1-versions-4-5" => "2 x 32".to_owned(),
            "expiry-versions-4-5" => "2 x 71".to_owned(),
            "golden-versions" => "2 x 32".to_owned(),
            "calendar" | "calendar-fees" => calendar().records.iter().filter(|r| r.status_flag == CHECKPOINT).count().to_string(),
            id => worked::savepoints(id).or_else(|| expiry::savepoints(id)).or_else(|| limit::savepoints(id)).unwrap_or(61).to_string(),
        };
        assert_eq!(line, required, "{id}");
    }
    // Of a comparison that ended early, what it reached.
    let early = Twin {
        pipeline: |_, ran| {
            ran.comparison.compared.truncate(7);
            ran.comparison.difference = Some(crate::proof::compare::Difference::StateRoot { epoch_id: 7 });
        },
        ..SOUND
    };
    let report = attacked("counts-early", Some("P0"), &early);
    assert!(!report.passed() && report.notes.iter().any(|n| n == "P0: 7 epochs compared"), "{}", report.render());
    // When only one of two runs ended early.
    let one = Twin { pipeline: |name, ran| ran.comparison.compared.truncate(if name.ends_with("-2") { 7 } else { 61 }), ..SOUND };
    let report = attacked("counts-one-early", Some("P0-versions"), &one);
    assert!(!report.passed() && report.notes.iter().any(|n| n == "P0-versions: 61 and 7 epochs compared"), "{}", report.render());
}

/// The failures of one case under a damaged program. Each names the case and the command that runs it alone.
fn failures(id: &str, programs: &Twin) -> Vec<String> {
    // Tests run at once, so each run gets a directory of its own.
    static RUNS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let run = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let report = attacked(&format!("one-{id}-{run}"), Some(id), programs);
    assert!(!report.passed(), "{id}: {}", report.render());
    assert_eq!((report.cases_passed, report.cases_failed), (0, 1), "{id}");
    let again = format!("card-year attack oracle --scale fast --case {id}");
    assert!(!report.failures.is_empty() && report.failures.iter().all(|f| f.contains(&format!("case {id}")) && f.contains(&again)), "{:?}", report.failures);
    let failed: Vec<String> = report.assertions.iter().filter(|(_, count)| count.failed > 0).map(|(name, _)| name.clone()).collect();
    assert!(!failed.is_empty());
    failed
}

fn mark(o: &mut Outputs) {
    o.tables.get_mut(&25).unwrap()[LEDGER as usize * 64 + 56] ^= 1;
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn each_program_is_held_to_the_stated_values_by_itself() {
    assert_eq!(failures("P3", &Twin { pipeline: |_, ran| mark(&mut ran.outputs), ..SOUND }), [assertion::PIPELINE]);
    assert_eq!(failures("P3", &Twin { oracle: |_, o| mark(o), ..SOUND }), [assertion::ORACLE]);
    // Both wrong in the same way, which no comparison of the two can show.
    let both = Twin { pipeline: |_, ran| mark(&mut ran.outputs), oracle: |_, o| mark(o), ..SOUND };
    assert_eq!(failures("P3", &both).len(), 2);
}

// @spec NC-GYM-CARD-PROOF-607
#[test]
fn a_run_that_differs_from_the_oracle_fails_its_payment_case_its_rejected_case_and_the_calendar() {
    let differs = Twin { pipeline: |_, ran| ran.comparison.difference = Some(super::super::Difference::StateRoot { epoch_id: 7 }), ..SOUND };
    for id in ["P9", "P1-byte-70", "calendar"] {
        assert_eq!(failures(id, &differs), [super::super::AGREES], "{id}");
    }
    // A run compared at fewer barriers than its stream has.
    let fewer = Twin { pipeline: |_, ran| { ran.comparison.compared.pop(); }, ..SOUND };
    assert_eq!(failures("P9", &fewer), [super::super::AGREES]);
}

// @spec NC-GYM-CARD-PROOF-611
#[test]
fn a_stopped_run_that_ends_otherwise_fails_its_case() {
    let damages: [fn(&str, &mut Outputs); 3] = [
        |_, o| o.egress.clear(),
        |_, o| o.dlq.extend([0; 128]),
        |_, o| o.tables.values_mut().for_each(|t| t[LEDGER as usize * 64 + 48] ^= 1),
    ];
    for stopped in damages {
        assert_eq!(failures("P2", &Twin { stopped, ..SOUND }), [assertion::STOPPED]);
    }
}

// @spec NC-GYM-CARD-PROOF-662
#[test]
fn a_violated_invariant_fails_a_payment_case() {
    let violated = Twin { pipeline: |_, ran| ran.violations.push("V19: epoch 25".into()), ..SOUND };
    assert_eq!(failures("P2", &violated), [assertion::INVARIANTS]);
}

/// A checker that was not asked, or stopped early, reports nothing either.
// @spec NC-GYM-CARD-PROOF-662, NC-GYM-CARD-PROOF-1073, NC-GYM-CARD-PROOF-1183
#[test]
fn a_run_whose_barriers_were_not_all_judged_by_the_checker_fails_its_case() {
    let one_less = Twin { pipeline: |_, ran| ran.checked -= 1, ..SOUND };
    for (id, assertion) in [("P2", assertion::INVARIANTS), ("F0", assertion::FEE_INVARIANTS), ("T4", assertion::OVERTAKEN_INVARIANTS)] {
        assert_eq!(failures(id, &one_less), [assertion], "{id}");
    }
    for id in ["P1-byte-127", "calendar", "P0-versions", "P1-and-P2", "calendar-fees", "F8-versions-2-3"] {
        let report = attacked(&format!("unjudged-{id}"), Some(id), &one_less);
        assert_eq!((report.cases_passed, report.cases_failed), (0, 1), "{id}");
        assert!(report.failures.iter().any(|f| f.contains("judged")), "{id}: {:?}", report.failures);
    }
}

#[test]
fn a_violated_invariant_in_a_run_of_any_other_case_fails_that_case_too() {
    let violated = Twin { pipeline: |_, ran| ran.violations.push("V19: epoch 25".into()), ..SOUND };
    for id in ["P1-byte-127", "calendar", "P0-versions", "P1-and-P2"] {
        let report = attacked(&format!("violated-{id}"), Some(id), &violated);
        assert_eq!((report.cases_passed, report.cases_failed), (0, 1), "{id}");
        assert!(!report.passed() && report.failures.iter().any(|f| f.contains("V19: epoch 25")), "{id}: {:?}", report.failures);
    }
}

// @spec NC-GYM-CARD-PROOF-609, NC-GYM-CARD-PROOF-610
#[test]
fn each_program_is_held_to_the_rejection_by_itself() {
    assert_eq!(failures("P1-byte-127", &Twin { pipeline: |_, ran| ran.outputs.dlq.clear(), ..SOUND }), [assertion::REJECTED]);
    assert_eq!(failures("P1-byte-127", &Twin { oracle: |_, o| o.dlq.clear(), ..SOUND }), [assertion::REJECTED]);
}

// @spec NC-GYM-CARD-PROOF-613, NC-GYM-CARD-PROOF-614
#[test]
fn each_program_is_held_to_the_marks_of_the_calendar_by_itself() {
    fn unmark(o: &mut Outputs) {
        o.tables.values_mut().for_each(|t| t[(1 + 112 + 2) * 64 + 56] = 0);
    }
    assert_eq!(failures("calendar", &Twin { pipeline: |_, ran| unmark(&mut ran.outputs), ..SOUND }), [assertion::MARKS]);
    assert_eq!(failures("calendar", &Twin { oracle: |_, o| unmark(o), ..SOUND }), [assertion::MARKS]);
}

// @spec NC-GYM-CARD-PROOF-616
#[test]
fn a_pipeline_that_runs_a_stream_without_payments_otherwise_at_version_2_fails_the_case() {
    let damaged = Twin {
        pipeline: |name, ran| {
            if name == "P0-versions-2" {
                // LEDGER cycle_purchases.
                ran.outputs.tables.get_mut(&40).unwrap()[LEDGER as usize * 64 + 16] ^= 1;
            }
        },
        ..SOUND
    };
    assert_eq!(failures("P0-versions", &damaged), [assertion::VERSIONS]);
    let egress = Twin { pipeline: |name, ran| if name == "golden-versions-1" { ran.outputs.egress.clear() }, ..SOUND };
    assert_eq!(failures("golden-versions", &egress), [assertion::VERSIONS]);
}

// A case that compares two runs with each other must not pass because neither has a table.
// @spec NC-GYM-CARD-PROOF-616, NC-GYM-CARD-PROOF-650
#[test]
fn a_case_of_two_runs_fails_when_tables_are_missing_from_both_or_a_run_disagrees_with_the_oracle() {
    let damages: [fn(&str, &mut Ran); 4] = [
        |_, ran| ran.outputs.tables.clear(),
        |_, ran| drop(ran.outputs.tables.pop_first()),
        |name, ran| if name.ends_with('2') { ran.comparison.compared.pop(); },
        |name, ran| if !name.ends_with('2') { ran.comparison.sinks_whole = None; },
    ];
    for id in ["golden-versions", "P0-versions", "P1-and-P2"] {
        for (i, pipeline) in damages.into_iter().enumerate() {
            assert_eq!(failures(id, &Twin { pipeline, ..SOUND }), [super::super::AGREES], "{id}, damage {i}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-649
#[test]
fn a_model_of_the_oracle_that_runs_a_stream_otherwise_at_version_2_fails_the_same_cases() {
    for id in ["golden-versions", "P0-versions"] {
        // AUTH open_to_buy.
        assert_eq!(failures(id, &Twin { model: Some(64 + 8), ..SOUND }), [assertion::VERSIONS], "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-650
#[test]
fn a_mark_that_influences_anything_else_fails_the_case_of_the_two_sides() {
    fn influence(o: &mut Outputs) {
        o.tables.get_mut(&26).unwrap()[STATEMENT_0 as usize * 64 + 44] ^= 1;
    }
    let pipeline = Twin { pipeline: |name, ran| if name == "P1-and-P2-P2" { influence(&mut ran.outputs) }, ..SOUND };
    assert_eq!(failures("P1-and-P2", &pipeline), [assertion::SIDES]);
    // P2 alone has a mark at the barrier of the 25th.
    let oracle = Twin { oracle: |_, o| if value(o, 25, LEDGER, "past_due") == 1 { influence(o) }, ..SOUND };
    assert_eq!(failures("P1-and-P2", &oracle), [assertion::SIDES]);
}

/// Programs that cannot run one stream.
struct Failing;

impl Programs for Failing {
    fn pipeline(&self, name: &str, stream: &EdgeStream) -> Result<Ran, ProofError> {
        if name == "P5" {
            return Err(ProofError::new(74, "a disk is full"));
        }
        SOUND.pipeline(name, stream)
    }
    fn stopped(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Outputs, ProofError> {
        SOUND.stopped(name, stream, epoch_id)
    }
    fn resumed(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Resumed, ProofError> {
        SOUND.resumed(name, stream, epoch_id)
    }
    fn oracle(&self, stream: &EdgeStream) -> Result<Outputs, ProofError> {
        SOUND.oracle(stream)
    }
    fn oracle_with_tag(&self, stream: &EdgeStream, run_tag: u64) -> Result<Outputs, ProofError> {
        SOUND.oracle_with_tag(stream, run_tag)
    }
    fn model(&self, stream: &EdgeStream) -> Result<Box<dyn PaymentModel>, ProofError> {
        SOUND.model(stream)
    }
}

// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-738
#[test]
fn a_case_that_ends_with_an_error_is_a_failed_case_and_the_others_still_run() {
    let report = attacked("error", None, &Failing);
    assert!(!report.passed());
    assert_eq!((report.cases_passed, report.cases_failed), (123 + 44, 1));
    assert!(report.failures.len() == 1 && report.failures[0].contains("case P5") && report.failures[0].contains("a disk is full"), "{:?}", report.failures);
    let count = &report.assertions[assertion::PIPELINE];
    assert_eq!((count.evaluated, count.floor), (21, 22));
}

/// Programs of which one panics over one stream.
struct Panicking;

impl Programs for Panicking {
    fn pipeline(&self, name: &str, stream: &EdgeStream) -> Result<Ran, ProofError> {
        assert_ne!(name, "P5", "an offset out of range");
        SOUND.pipeline(name, stream)
    }
    fn stopped(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Outputs, ProofError> {
        SOUND.stopped(name, stream, epoch_id)
    }
    fn resumed(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Resumed, ProofError> {
        SOUND.resumed(name, stream, epoch_id)
    }
    fn oracle(&self, stream: &EdgeStream) -> Result<Outputs, ProofError> {
        SOUND.oracle(stream)
    }
    fn oracle_with_tag(&self, stream: &EdgeStream, run_tag: u64) -> Result<Outputs, ProofError> {
        SOUND.oracle_with_tag(stream, run_tag)
    }
    fn model(&self, stream: &EdgeStream) -> Result<Box<dyn PaymentModel>, ProofError> {
        SOUND.model(stream)
    }
}

// @spec NC-GYM-CARD-PROOF-821
#[test]
fn a_case_that_panics_is_a_failed_case_with_the_message_and_the_others_still_run() {
    let report = attacked("panic", None, &Panicking);
    assert!(!report.passed());
    assert_eq!((report.cases_passed, report.cases_failed), (123 + 44, 1));
    let [failure] = report.failures.as_slice() else { panic!("{:?}", report.failures) };
    assert!(failure.contains("case P5") && failure.contains("panicked") && failure.contains("an offset out of range"), "{failure}");
}
