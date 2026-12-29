// lane: a6-oracle
//! Rules version 3 at a TICK: the late fee, its place on the ledger, on the statement and in the
//! minimum payment (`rules-design.md` §6.4 to §6.6), on hand-built tables with the helpers of the tests
//! of version 1. The worked cases of §10.3 run as whole streams in `tests/late_fee.rs`.

use super::*;

#[path = "../../../tests/support/mod.rs"]
mod support;
use support::SplitMix64;

// LEDGER
const PAYMENTS_WINDOW: Field = u(32, 6);
const PAYMENT_NEXT: Field = u(38, 2);
const CYCLE_PAYMENTS: Field = i(48);
const PAST_DUE: Field = u(56, 1);
const CYCLE_LATE_FEE: Field = u(58, 2);
// STATEMENT
const MARK: Field = u(41, 1);
const LATE_FEE: Field = u(42, 2);
const MINIMUM_DUE: Field = u(44, 4);
const PAYMENTS: Field = i(48);

/// The 24th of January 2028.
const JAN_24: u64 = 21_207;

fn version_3(accounts: u32, approvals: u32, start_day: u64, days: u32) -> Table {
    let mut t = Table::new(accounts, approvals, start_day, days);
    t.params.rules_version = 3;
    t
}

/// The same table in a run of another version or with other amounts.
fn as_run(t: &Table, rules_version: u32, [first, repeat]: [u32; 2]) -> Table {
    let mut t = t.clone();
    t.params.rules_version = rules_version;
    t.params.late_fee_first = first;
    t.params.late_fee_repeat = repeat;
    t
}

/// Gives account `a` `cycles_closed` cut statements. The last has this due day and minimum, for a
/// balance of `balance` that is all on it.
fn billed(t: &mut Table, a: u64, cycles_closed: u64, due_day: u64, minimum: i128, balance: i128) {
    let ledger = t.ledger(a);
    t.put(
        ledger,
        &[
            (POSTED_BALANCE, balance),
            (CYCLES_CLOSED, cycles_closed.into()),
        ],
    );
    for c in 0..cycles_closed {
        t.put(t.statement(a, c), &[(CYCLE_INDEX, c.into()), (CUT, 1)]);
    }
    t.put(
        t.statement(a, cycles_closed - 1),
        &[
            (NEW_BALANCE, balance),
            (DUE_DAY, due_day.into()),
            (MINIMUM_DUE, minimum),
        ],
    );
}

// ---------------------------------------------------------------------------------------------
// How much
// ---------------------------------------------------------------------------------------------

/// A failed due test: cycles closed before it, (cycle, late fee) of earlier statements, whether every
/// earlier statement is marked, the minimum missed, the two amounts, the late fee to come.
type Missed<'a> = (&'a str, u64, &'a [(u64, i128)], bool, i128, [u32; 2], i128);

// @spec NC-GYM-CARD-RULES-SETTLE-069, NC-GYM-CARD-RULES-SETTLE-070, NC-GYM-CARD-RULES-SETTLE-071, NC-GYM-CARD-RULES-SETTLE-076, NC-GYM-CARD-RULES-SETTLE-091, NC-GYM-CARD-RULES-STMT-045
#[test]
fn a_missed_minimum_costs_the_first_or_the_repeat_amount_or_the_minimum_if_that_is_less() {
    const USUAL: [u32; 2] = [3_000, 4_100];
    let old: Vec<(u64, i128)> = (0..=5).map(|j| (j, 4_100)).collect();
    let all: Vec<(u64, i128)> = (0..=11).map(|j| (j, 4_100)).collect();
    let cases: &[Missed] = &[
        // Which amount: `j` runs from max(0, v - 6) to v - 1.
        ("the first cycle", 1, &[], false, 9_000, USUAL, 3_000),
        ("no fee before", 5, &[], false, 9_000, USUAL, 3_000),
        (
            "a fee on the statement missed",
            2,
            &[(1, 3_000)],
            false,
            9_000,
            USUAL,
            4_100,
        ),
        (
            "a fee two cycles ago",
            5,
            &[(3, 3_000)],
            false,
            9_000,
            USUAL,
            4_100,
        ),
        (
            "six cycles ago, the first statement",
            6,
            &[(0, 3_000)],
            false,
            9_000,
            USUAL,
            4_100,
        ),
        (
            "six cycles ago",
            7,
            &[(1, 3_000)],
            false,
            9_000,
            USUAL,
            4_100,
        ),
        (
            "seven cycles ago",
            7,
            &[(0, 3_000)],
            false,
            9_000,
            USUAL,
            3_000,
        ),
        (
            "six cycles ago, later",
            12,
            &[(6, 3_000)],
            false,
            9_000,
            USUAL,
            4_100,
        ),
        (
            "seven cycles ago, later",
            12,
            &[(5, 3_000)],
            false,
            9_000,
            USUAL,
            3_000,
        ),
        (
            "six and seven cycles ago",
            8,
            &[(1, 3_000), (2, 1)],
            false,
            9_000,
            USUAL,
            4_100,
        ),
        (
            "fees in every cycle but the last six",
            12,
            &old,
            false,
            9_000,
            USUAL,
            3_000,
        ),
        ("fees in every cycle", 12, &all, false, 9_000, USUAL, 4_100),
        // What counts as a fee before.
        (
            "a fee of one cent",
            3,
            &[(1, 1)],
            false,
            9_000,
            USUAL,
            4_100,
        ),
        ("a repeat fee", 8, &[(3, 4_100)], false, 9_000, USUAL, 4_100),
        (
            "a fee of 256 cents",
            3,
            &[(2, 256)],
            false,
            9_000,
            USUAL,
            4_100,
        ),
        (
            "the greatest fee",
            3,
            &[(0, 65_535)],
            false,
            9_000,
            USUAL,
            4_100,
        ),
        ("marks without a fee", 6, &[], true, 9_000, USUAL, 3_000),
        // The cap.
        (
            "a minimum below the first amount",
            1,
            &[],
            false,
            2_999,
            USUAL,
            2_999,
        ),
        (
            "a minimum of the first amount",
            1,
            &[],
            false,
            3_000,
            USUAL,
            3_000,
        ),
        (
            "a minimum above the first amount",
            1,
            &[],
            false,
            3_001,
            USUAL,
            3_000,
        ),
        (
            "a minimum below the repeat amount",
            2,
            &[(1, 9)],
            false,
            4_099,
            USUAL,
            4_099,
        ),
        (
            "a minimum of the repeat amount",
            2,
            &[(1, 9)],
            false,
            4_100,
            USUAL,
            4_100,
        ),
        (
            "a minimum above the repeat amount",
            2,
            &[(1, 9)],
            false,
            4_101,
            USUAL,
            4_100,
        ),
        ("a minimum of one cent", 1, &[], false, 1, USUAL, 1),
        (
            "a minimum of 65,536 and more",
            1,
            &[],
            false,
            65_537,
            USUAL,
            3_000,
        ),
        (
            "the greatest minimum",
            2,
            &[(0, 9)],
            false,
            99_999_999,
            USUAL,
            4_100,
        ),
        // Other amounts.
        (
            "the greatest first",
            1,
            &[],
            false,
            99_999_999,
            [65_535, 1],
            65_535,
        ),
        (
            "the greatest repeat",
            2,
            &[(0, 9)],
            false,
            99_999_999,
            [1, 65_535],
            65_535,
        ),
        (
            "capped just below",
            1,
            &[],
            false,
            65_534,
            [65_535, 1],
            65_534,
        ),
        (
            "a repeat below the first",
            2,
            &[(1, 9)],
            false,
            9_000,
            [3_000, 800],
            800,
        ),
        ("a first of 0", 1, &[], false, 9_000, [0, 4_100], 0),
        (
            "a first of 0 after marks",
            4,
            &[],
            true,
            9_000,
            [0, 4_100],
            0,
        ),
        (
            "a first of 0 seven cycles later",
            7,
            &[(0, 9)],
            false,
            9_000,
            [0, 4_100],
            0,
        ),
        ("a repeat of 0", 2, &[(1, 9)], false, 9_000, [3_000, 0], 0),
        (
            "a repeat of 0 without a fee before",
            4,
            &[],
            true,
            9_000,
            [3_000, 0],
            3_000,
        ),
        ("both 0", 3, &[(1, 9)], false, 9_000, [0, 0], 0),
    ];
    // The year 2028, C = 12. Account 1 misses its minimum on 24 August; accounts 0 and 2, whose slots
    // lie around its own, have a fee on every statement and are due another day.
    let due_day = date(2028, 8, 24);
    let s = (due_day + 1) * DAY;
    for &(label, cycles_closed, earlier, marked, minimum, amounts, fee) in cases {
        let mut got = as_run(&version_3(3, 1, JAN_1, 366), 3, amounts);
        assert_eq!(got.cycles, 12);
        got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
        for a in 0..3 {
            got.open_account(a, 1, 5_000);
        }
        for a in [0, 2] {
            billed(&mut got, a, 12, due_day + 1, 9_000, 900_000);
            for c in 0..12 {
                got.set(got.statement(a, c), LATE_FEE, 3_000);
            }
        }
        billed(&mut got, 1, cycles_closed, due_day, minimum, 900_000);
        for c in 0..cycles_closed {
            got.set(got.statement(1, c), MARK, marked.into());
        }
        for &(c, earlier_fee) in earlier {
            got.set(got.statement(1, c), LATE_FEE, earlier_fee);
        }
        let ledger = got.ledger(1);
        got.put(ledger, &[(CYCLE_PURCHASES, 70), (CYCLE_PURCHASE_COUNT, 2)]);
        let mut want = got.clone();
        got.tick(s);
        want.put(
            ledger,
            &[
                (POSTED_BALANCE, 900_000 + fee),
                (PAST_DUE, 1),
                (CYCLE_LATE_FEE, fee),
            ],
        );
        // Open-to-buy, here far below 0, is lower by the fee.
        want.finish(s, 1);
        assert_table(&got, &want, label);
    }
}

// ---------------------------------------------------------------------------------------------
// When
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-072, NC-GYM-CARD-RULES-SETTLE-073, NC-GYM-CARD-RULES-STMT-046, NC-GYM-CARD-RULES-STMT-048, NC-GYM-CARD-RULES-SETTLE-060, NC-GYM-CARD-RULES-SETTLE-061, NC-GYM-CARD-RULES-SETTLE-062
#[test]
fn a_fee_is_due_when_less_than_the_minimum_was_credited_and_is_never_reduced_by_what_was_paid() {
    let s = (JAN_24 + 1) * DAY;
    // `cycle_payments` and `payments_window` before the step, `minimum_due`, the fee; None: test held.
    for (label, credited, window, minimum, fee) in [
        ("nothing paid", 0, 0, 2_500, Some(2_500)),
        ("one cent paid", 1, 0, 2_500, Some(2_500)),
        ("one cent short", 2_499, 0, 2_500, Some(2_500)),
        ("exactly the minimum", 2_500, 0, 2_500, None),
        ("one cent more", 2_501, 0, 2_500, None),
        (
            "one cent short with this step",
            2_000,
            499,
            2_500,
            Some(2_500),
        ),
        ("exactly, with this step", 2_000, 500, 2_500, None),
        ("all of it in this step", 0, 2_500, 2_500, None),
        ("one cent short of much", 89_999, 0, 90_000, Some(3_000)),
        ("nothing asked, nothing paid", 0, 0, 0, None),
        ("nothing asked, something paid", 7, 0, 0, None),
        ("payments above 32 bits", (1 << 32) + 1, 0, 2_500, None),
    ] {
        let mut got = version_3(2, 1, JAN_1, 60);
        got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
        got.open_account(0, 1, 50_000);
        billed(&mut got, 0, 1, JAN_24, minimum, 30_000);
        // Account 1 is not open; the rule does not ask.
        billed(&mut got, 1, 1, JAN_24, 2_600, 30_000);
        got.put(
            got.ledger(0),
            &[(CYCLE_PAYMENTS, credited), (PAYMENTS_WINDOW, window)],
        );
        let mut want = got.clone();
        got.tick(s);
        want.put(
            want.ledger(0),
            &[
                (POSTED_BALANCE, 30_000 - window + fee.unwrap_or(0)),
                (CYCLE_PAYMENTS, credited + window),
                (PAYMENTS_WINDOW, 0),
                (PAST_DUE, fee.is_some().into()),
                (CYCLE_LATE_FEE, fee.unwrap_or(0)),
            ],
        );
        want.put(
            want.ledger(1),
            &[
                (POSTED_BALANCE, 32_600),
                (PAST_DUE, 1),
                (CYCLE_LATE_FEE, 2_600),
            ],
        );
        want.finish(s, 1);
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-073, NC-GYM-CARD-RULES-SETTLE-058, NC-GYM-CARD-RULES-STMT-047, NC-GYM-CARD-RULES-STMT-050, NC-GYM-CARD-RULES-STMT-052
#[test]
fn a_step_without_a_failed_test_leaves_a_fee_that_is_there_and_charges_none() {
    // A step at 00:00 of 25 January. The due day, cycles closed, payments credited.
    let s = (JAN_24 + 1) * DAY;
    for (label, last, due_day, cycles_closed, credited) in [
        ("due the day before", s - HOUR, JAN_24 - 1, 1, 0),
        ("due the day after", s - HOUR, JAN_24 + 1, 1, 0),
        ("due today, paid", s - HOUR, JAN_24, 1, 2_500),
        (
            "due on a day that is long closed",
            s - 3 * DAY,
            JAN_24 - 4,
            1,
            0,
        ),
        ("no statement yet", s - HOUR, JAN_24, 0, 0),
    ] {
        let mut got = version_3(1, 1, JAN_1, 60);
        got.set(0, LAST_SETTLE_NS, last.into());
        got.open_account(0, 1, 50_000);
        billed(&mut got, 0, 1, due_day, 2_500, 32_500);
        got.put(
            got.ledger(0),
            &[
                (CYCLES_CLOSED, cycles_closed),
                (CYCLE_PAYMENTS, credited),
                (PAST_DUE, 1),
                (CYCLE_LATE_FEE, 2_500),
            ],
        );
        let mut want = got.clone();
        got.tick(s);
        want.finish(s, (s / DAY - last / DAY).into());
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-074, NC-GYM-CARD-RULES-SETTLE-075, NC-GYM-CARD-RULES-SETTLE-076, NC-GYM-CARD-RULES-STMT-050, NC-GYM-CARD-RULES-STMT-057, NC-GYM-CARD-RULES-STMT-058
#[test]
fn a_fee_stays_as_it_is_until_the_next_cycle_close_whatever_is_paid_or_bought() {
    let mut t = version_3(1, 2, JAN_1, 60);
    t.open_account(0, 1, 50_000);
    let ledger = t.ledger(0);
    let fields = [
        POSTED_BALANCE,
        CYCLE_PURCHASES,
        CYCLE_PURCHASE_COUNT,
        CYCLE_PAYMENTS,
        PAST_DUE,
        CYCLE_LATE_FEE,
    ];
    t.set(ledger, POSTED_BALANCE, 30_000);
    // Hourly steps from 1 January to 2 February 00:00. A purchase is posted in the step that charges.
    for hour in 1..=32 * 24 {
        if hour == 24 * 24 {
            t.clearing(0, 0, 1_000);
        }
        if hour == 25 * 24 + 5 {
            t.set(ledger, PAYMENTS_WINDOW, 40_000);
        }
        if hour == 28 * 24 {
            t.clearing(0, 1, 200);
        }
        t.tick(JAN_1 * DAY + hour * HOUR);
        let want = match hour {
            0..=575 => [30_000, 0, 0, 0, 0, 0],
            576..=604 => [33_500, 1_000, 1, 0, 1, 2_500],
            605..=671 => [-6_500, 1_000, 1, 40_000, 1, 2_500],
            672..=767 => [-6_300, 1_200, 2, 40_000, 1, 2_500],
            _ => [-6_300, 0, 0, 0, 0, 0],
        };
        assert_eq!(fields.map(|f| t.get(ledger, f)), want, "hour {hour}");
    }
    let second = [
        LATE_FEE,
        NEW_BALANCE,
        PURCHASES,
        PAYMENTS,
        MINIMUM_DUE,
        MARK,
    ];
    assert_eq!(
        second.map(|f| t.get(t.statement(0, 1), f)),
        [2_500, -6_300, 1_200, 40_000, 0, 1]
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-SETTLE-071, NC-GYM-CARD-RULES-STMT-057, NC-GYM-CARD-RULES-STMT-058, NC-GYM-CARD-RULES-STMT-059
#[test]
fn on_a_day_that_is_both_the_fee_is_charged_before_the_cycle_closes() {
    // No stream makes a due day a cycle day. The cycle day is 24.
    let s = (JAN_24 + 1) * DAY;
    for (label, cycles_closed, credited, fee) in [
        ("unpaid", 1, 2_499, 2_500),
        ("paid", 1, 2_500, 0),
        ("unpaid, and the close is skipped at C", 2, 2_499, 2_500),
    ] {
        let mut got = version_3(1, 1, JAN_1, 60);
        got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
        got.open_account(0, 24, 50_000);
        billed(&mut got, 0, cycles_closed, JAN_24, 2_500, 30_000);
        let ledger = got.ledger(0);
        got.set(ledger, CYCLE_PAYMENTS, credited);
        let mut want = got.clone();
        got.tick(s);
        let new_balance = 30_000 + fee;
        want.set(ledger, POSTED_BALANCE, new_balance);
        if cycles_closed == 1 {
            want.put(ledger, &[(CYCLES_CLOSED, 2), (CYCLE_PAYMENTS, 0)]);
            want.put(
                want.statement(0, 1),
                &[
                    (PREVIOUS_BALANCE, 30_000),
                    (NEW_BALANCE, new_balance),
                    (CLOSING_DAY, JAN_24.into()),
                    (CUT_DAY, i128::from(JAN_24) + 1),
                    (DUE_DAY, date(2028, 2, 19).into()),
                    (CYCLE_INDEX, 1),
                    (CUT, 1),
                    (MARK, (fee > 0).into()),
                    (LATE_FEE, fee),
                    (MINIMUM_DUE, if fee > 0 { 2_825 } else { 2_500 }),
                    (PAYMENTS, credited),
                ],
            );
        } else {
            want.put(ledger, &[(PAST_DUE, 1), (CYCLE_LATE_FEE, fee)]);
        }
        want.finish(s, 1);
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-074, NC-GYM-CARD-RULES-SETTLE-069, NC-GYM-CARD-RULES-SETTLE-070, NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-057
#[test]
fn every_cycle_day_brings_one_fee_a_month_on_the_day_after_the_due_day_also_over_the_new_year() {
    // September 2027 to December 2028, daily steps. Account `a` has cycle day `a + 1`, owes 10,000,000
    // from the start and pays nothing, so that no minimum caps a fee.
    let start = date(2027, 9, 1);
    let days = date(2029, 1, 1) - start;
    let mut t = version_3(28, 1, start, days as u32);
    for a in 0..28 {
        t.open_account(a, a + 1, 1_000);
        t.set(t.ledger(a), POSTED_BALANCE, 10_000_000);
    }
    let mut fees = [0; 28];
    let mut owed = [10_000_000; 28];
    for closed in start..start + days {
        t.tick((closed + 1) * DAY);
        for a in 0..28 {
            let (_, _, day_of_month) = calendar(closed);
            let cycle_day = a + 1;
            let due = if cycle_day <= 5 {
                cycle_day + 23
            } else {
                cycle_day - 5
            };
            let k = a as usize;
            // The first statement closes in September 2027. Cycle days above 5 are due a month later.
            let first_due = date(2027, if cycle_day <= 5 { 9 } else { 10 }, due);
            let ledger = t.ledger(a);
            if day_of_month == due && closed >= first_due {
                fees[k] += 1;
                let fee = if fees[k] == 1 { 3_000 } else { 4_100 };
                owed[k] += fee;
                assert_eq!(t.get(ledger, CYCLE_LATE_FEE), fee, "day {closed}, {a}");
            }
            assert_eq!(t.get(ledger, POSTED_BALANCE), owed[k], "day {closed}, {a}");
            if day_of_month == cycle_day {
                assert_eq!(t.get(ledger, CYCLE_LATE_FEE), 0, "day {closed}, {a}");
            }
        }
    }
    for a in 0..28 {
        assert_eq!(fees[a as usize], if a < 5 { 16 } else { 15 }, "account {a}");
        for c in 0..16 {
            let fee = [0, 3_000, 4_100][c.min(2) as usize];
            assert_eq!(t.get(t.statement(a, c), LATE_FEE), fee, "S{c} of {a}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The statement
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-STMT-057, NC-GYM-CARD-RULES-STMT-058, NC-GYM-CARD-RULES-STMT-059, NC-GYM-CARD-RULES-STMT-060, NC-GYM-CARD-RULES-STMT-038, NC-GYM-CARD-RULES-WIRE-147
#[test]
fn the_minimum_payment_adds_the_fee_to_the_one_percent_and_to_nothing_else() {
    // `new_balance`, `late_fee`, `minimum_due` at version 3, and at version 2, which has no fee.
    for (balance, fee, minimum, without) in [
        (-1, 2_500, 0, 0),
        (0, 3_000, 0, 0),
        (1, 3_000, 1, 1),
        (100, 2_500, 100, 100),
        (5_000, 2_500, 2_550, 2_500),
        (32_500, 2_500, 2_825, 2_500),
        (249_999, 1, 2_500, 2_500),
        (250_000, 1, 2_501, 2_500),
        (250_100, 0, 2_501, 2_501),
        (603_000, 3_000, 9_030, 6_030),
        (9_999_999_900, 4_100, 99_999_999, 99_999_999),
        // Not in the line of the values, but in the rule.
        (2_500, 2_500, 2_500, 2_500),
        (2_600, 2_474, 2_500, 2_500),
        (2_600, 2_475, 2_501, 2_500),
        (2_600, 65_535, 2_600, 2_500),
        (9_993_446_400, 65_534, 99_999_998, 99_934_464),
        (9_993_446_400, 65_535, 99_999_999, 99_934_464),
        (9_993_446_500, 65_535, 99_999_999, 99_934_465),
        (i128::from(i64::MAX), 65_535, 99_999_999, 99_999_999),
        (i128::from(i64::MIN), 65_535, 0, 0),
    ] {
        let mut before = version_3(1, 1, JAN_1, 31);
        before.open_account(0, 1, 0);
        let ledger = before.ledger(0);
        let slot = before.statement(0, 0);
        before.put(
            ledger,
            &[
                (POSTED_BALANCE, balance),
                (PAST_DUE, 1),
                (CYCLE_LATE_FEE, fee),
            ],
        );
        for (version, minimum, on_statement, left) in [(3, minimum, fee, 0), (2, without, 0, fee)] {
            let mut t = as_run(&before, version, [3_000, 4_100]);
            t.tick((JAN_1 + 1) * DAY);
            let fields = [NEW_BALANCE, MINIMUM_DUE, LATE_FEE, MARK];
            assert_eq!(
                fields.map(|f| t.get(slot, f)),
                [balance, minimum, on_statement, 1],
                "{balance} cents and a fee of {fee}, version {version}"
            );
            // At version 2 the two bytes are reserved: no stream fills them and no step reads them.
            assert_eq!(t.get(ledger, CYCLE_LATE_FEE), left, "version {version}");
            assert_eq!(t.get(ledger, POSTED_BALANCE), balance);
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-061, NC-GYM-CARD-RULES-STMT-062, NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041, NC-GYM-CARD-RULES-STMT-042
#[test]
fn a_step_that_closes_three_cycles_shows_the_fee_on_the_first_and_owes_it_on_all() {
    // One step from 10 January to 2 April 2028, C = 4. The cycle day is 1; S0 is due on 24 January.
    let s = date(2028, 4, 2) * DAY;
    let mut got = version_3(1, 1, JAN_1, 100);
    got.set(0, LAST_SETTLE_NS, (date(2028, 1, 10) * DAY).into());
    got.open_account(0, 1, 1_000_000);
    billed(&mut got, 0, 1, JAN_24, 6_000, 600_000);
    got.set(got.ledger(0), PAYMENTS_WINDOW, 5_999);
    let mut want = got.clone();
    got.tick(s);
    want.put(
        want.ledger(0),
        &[
            (POSTED_BALANCE, 597_001),
            (CYCLES_CLOSED, 4),
            (PAYMENTS_WINDOW, 0),
        ],
    );
    for (c, month, previous, fee, minimum) in [
        (1, 2, 600_000, 3_000, 8_970),
        (2, 3, 597_001, 0, 5_970),
        (3, 4, 597_001, 0, 5_970),
    ] {
        want.put(
            want.statement(0, c),
            &[
                (PREVIOUS_BALANCE, previous),
                (NEW_BALANCE, 597_001),
                (CLOSING_DAY, date(2028, month, 1).into()),
                (CUT_DAY, date(2028, 4, 2).into()),
                (DUE_DAY, date(2028, 4, 24).into()),
                (CYCLE_INDEX, c.into()),
                (CUT, 1),
                (MARK, (fee > 0).into()),
                (LATE_FEE, fee),
                (MINIMUM_DUE, minimum),
                (PAYMENTS, if c == 1 { 5_999 } else { 0 }),
            ],
        );
    }
    want.finish(s, (date(2028, 4, 2) - date(2028, 1, 10)).into());
    assert_table(&got, &want, "three closes");
}

// @spec NC-GYM-CARD-RULES-WIRE-023, NC-GYM-CARD-RULES-SETTLE-070, NC-GYM-CARD-RULES-SETTLE-069
#[test]
fn the_greatest_purchases_and_a_greatest_fee_for_every_statement_reach_the_greatest_balance() {
    // The year 2028, cycle day 1: the twelve statements are due on the 24th of their own months.
    let mut t = as_run(&version_3(1, 2, JAN_1, 366), 3, [65_535, 65_535]);
    t.open_account(0, 1, 1);
    for n in 0..2 {
        t.clearing(0, n, MAX_AMOUNT);
    }
    for day in 0..=366 {
        t.tick((JAN_1 + day) * DAY);
    }
    assert_eq!(
        t.get(t.ledger(0), POSTED_BALANCE),
        2 * 99_999_999 + 12 * 65_535
    );
    assert_eq!(t.get(t.ledger(0), CYCLE_LATE_FEE), 65_535);
}

// ---------------------------------------------------------------------------------------------
// Bytes a step may write
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-057, NC-GYM-CARD-RULES-SETTLE-058, NC-GYM-CARD-RULES-SETTLE-063, NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105
#[test]
fn a_step_of_version_3_changes_no_byte_outside_the_fields_that_settlement_owns() {
    // Account 0 misses its minimum, account 1 misses it and closes a cycle on the same day (which no
    // stream produces), account 2 closes its first cycle with a fee, account 3 has nothing to do.
    let mut before = version_3(4, 2, JAN_1, 90);
    before.set(0, LAST_SETTLE_NS, (JAN_24 * DAY + HOUR).into());
    for (a, cycle_day) in [(0, 1), (1, 24), (2, 24), (3, 1)] {
        before.open_account(a, cycle_day, 50_000);
        before.set(before.ledger(a), PAYMENT_NEXT, 0xABCD);
    }
    billed(&mut before, 0, 1, JAN_24, 2_500, 30_000);
    billed(&mut before, 1, 1, JAN_24, 2_500, 30_000);
    before.put(before.ledger(2), &[(PAST_DUE, 1), (CYCLE_LATE_FEE, 700)]);
    billed(&mut before, 3, 1, JAN_24 + 1, 2_500, 7_000);
    before.put(before.ledger(3), &[(PAST_DUE, 1), (CYCLE_LATE_FEE, 0x1234)]);
    for slot in 0..(before.bytes.len() / 64) as u64 {
        let reserved: Vec<usize> = match before.kind(slot).split('(').next().unwrap() {
            "WORLD" => (32..64).collect(),
            "AUTH" => (6..8).chain(32..64).collect(),
            "LEDGER" => (28..32).chain(40..48).chain(57..58).chain(60..64).collect(),
            "STATEMENT" => (56..64).collect(),
            _ => (1..2).chain(24..48).chain(51..52).collect(),
        };
        for b in reserved {
            before.bytes[64 * slot as usize + b] = 0x80 | (b as u8) ^ (slot as u8 & 0x3F);
        }
    }
    let mut after = before.clone();
    after.tick((JAN_24 + 1) * DAY);
    let cut = [before.statement(1, 1), before.statement(2, 0)];
    for (slot, b) in before.differences(&after) {
        let kind = before.kind(slot);
        let allowed = match kind.split('(').next().unwrap() {
            "WORLD" => b < 24,
            "AUTH" => (8..16).contains(&b),
            "LEDGER" => {
                let owned = b < 28 || [32..38, 48..57, 58..60].iter().any(|r| r.contains(&b));
                owned && slot != before.ledger(3)
            }
            "STATEMENT" => cut.contains(&slot) && b < 56,
            _ => false,
        };
        assert!(allowed, "{kind} byte {b} changed");
    }
    // The step did its work beside the pattern.
    let ledger = [POSTED_BALANCE, CYCLES_CLOSED, PAST_DUE, CYCLE_LATE_FEE];
    for (a, want) in [
        (0, [32_500, 1, 1, 2_500]),
        (1, [32_500, 2, 0, 0]),
        (2, [0, 1, 0, 0]),
        (3, [7_000, 1, 1, 0x1234]),
    ] {
        let got = ledger.map(|f| after.get(after.ledger(a), f));
        assert_eq!(got, want, "account {a}");
    }
    let statement = [CUT, MARK, LATE_FEE, NEW_BALANCE, MINIMUM_DUE];
    let got = cut.map(|slot| statement.map(|f| after.get(slot, f)));
    assert_eq!(got, [[1, 1, 2_500, 32_500, 2_825], [1, 1, 700, 0, 0]]);
}

// ---------------------------------------------------------------------------------------------
// Version 3 beside version 2 on pseudo-random tables
// ---------------------------------------------------------------------------------------------

/// A table as a stream without late fees can leave it whose payments came in order with none left out,
/// so that no number is owed, and the time of a step that closes 1 to 20 days. With `all_paid`, every minimum that falls due is met. Also returns how many accounts have a
/// due day in the step, and for each account whether it misses a minimum there.
fn random_table(mix: &mut SplitMix64, all_paid: bool) -> (Table, u64, u32, Vec<bool>) {
    let start = 15_000 + mix.below(30_000);
    let accounts = 1 + mix.below(4) as u32;
    let mut t = version_3(accounts, 3, start, 120 + mix.below(300) as u32);
    let last = start + 40 + mix.below(50);
    let today = last + 1 + mix.below(20);
    t.set(0, LAST_SETTLE_NS, (last * DAY + mix.below(DAY)).into());
    let (mut tested, mut missing) = (0, Vec::new());
    for a in 0..u64::from(accounts) {
        let falls_due = !mix.one_in(4);
        // Due in a closed day or soon after. No due day of the month is above 28.
        let (due_day, due_day_of_month) = loop {
            let day = if falls_due {
                last + mix.below(today - last)
            } else {
                today + 1 + mix.below(10)
            };
            let (_, _, day_of_month) = calendar(day);
            if day_of_month <= 28 {
                break (day, day_of_month);
            }
            if falls_due && today - last <= 3 {
                break (today + 5, 28); // every closed day may be a 29th, 30th or 31st
            }
        };
        tested += u32::from(due_day < today);
        // The inverse of the due day of the month: the next cycle day comes after the due day, and a
        // step of 20 days cannot reach a cycle day before it.
        let cycle_day = if due_day_of_month >= 24 {
            due_day_of_month - 23
        } else {
            due_day_of_month + 5
        };
        if !mix.one_in(8) {
            t.open_account(a, cycle_day, 500_000);
        }
        let balance = i128::from(1 + mix.below(5_000_000));
        let minimum = balance.min((balance / 100).max(2_500));
        let cycles_closed = 1 + mix.below(t.cycles);
        billed(&mut t, a, cycles_closed, due_day, minimum, balance);
        let paid = match mix.below(4) + if all_paid { 4 } else { 0 } {
            0 => 0,
            1 => minimum - 1,
            2 | 4 | 5 => minimum,
            _ => minimum + i128::from(mix.below(1_000_000)),
        };
        missing.push(due_day < today && paid < minimum);
        let before = i128::from(mix.next()).rem_euclid(paid + 1);
        let ledger = t.ledger(a);
        t.add(ledger, POSTED_BALANCE, -before);
        t.put(
            ledger,
            &[
                (CYCLE_PAYMENTS, before),
                (PAYMENTS_WINDOW, paid - before),
                (PAYMENT_NEXT, 2), // numbers 0 and 1
            ],
        );
        for n in 0..mix.below(4) {
            t.clearing(a, n, i128::from(1 + mix.below(90_000)));
        }
    }
    (t, today * DAY + mix.below(2) * HOUR, tested, missing)
}

// @spec NC-GYM-CARD-RULES-WIRE-145, NC-GYM-CARD-RULES-WIRE-146, NC-GYM-CARD-RULES-SETTLE-070, NC-GYM-CARD-RULES-SETTLE-071
#[test]
fn on_pseudo_random_tables_version_3_is_version_2_without_a_missed_minimum_or_without_amounts() {
    let mix = &mut SplitMix64(0x6A6F);
    let (mut met, mut missed) = (0, 0);
    for round in 0..4_000 {
        let (before, s, tested, missing) = random_table(mix, round % 2 == 0);
        let amounts = [1 + mix.below(9_000) as u32, 1 + mix.below(9_000) as u32];
        let mut two = as_run(&before, 2, amounts);
        let mut free = as_run(&before, 3, [0, 0]);
        let mut three = as_run(&before, 3, amounts);
        for t in [&mut two, &mut free, &mut three] {
            t.tick(s);
        }
        assert_table(&free, &two, &format!("round {round}, amounts of 0"));
        // An account is marked on its ledger, or on the statement cut after the test.
        let accounts = 0..u64::from(before.params.accounts);
        let marked = |t: &Table, a: u64| {
            t.get(t.ledger(a), PAST_DUE) == 1
                || (0..t.cycles).any(|c| t.get(t.statement(a, c), MARK) == 1)
        };
        let mut marks = 0;
        for a in accounts {
            let last = before.get(before.ledger(a), CYCLES_CLOSED) as u64 - 1;
            let minimum = before.get(before.statement(a, last), MINIMUM_DUE);
            // Known from how the table was made, not from a run of the code under test.
            let missed_it = missing[a as usize];
            for (version, t) in [(2, &two), (3, &three)] {
                let label = format!("round {round}, account {a}, version {version}");
                assert_eq!(marked(t, a), missed_it, "{label}");
            }
            let fee = if missed_it {
                marks += 1;
                minimum.min(amounts[0].into())
            } else {
                0
            };
            let balances = [&three, &two].map(|t| t.get(t.ledger(a), POSTED_BALANCE));
            assert_eq!(balances[0] - balances[1], fee, "round {round}, account {a}");
        }
        if marks == 0 {
            assert_table(&three, &two, &format!("round {round}, nothing missed"));
            met += u32::from(tested > 0);
        } else {
            missed += 1;
        }
    }
    // Settlements with a due test that held, and with one that failed and brought a fee.
    println!("WIRE-145 and 146, tables: 4,000 settlements, {met} met, {missed} charged a fee");
    assert!(met >= 1_000, "{met} settlements met their minimums");
    assert!(missed >= 1_000, "{missed} settlements charged a fee");
}
