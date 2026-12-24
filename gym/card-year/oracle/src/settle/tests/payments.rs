// lane: oracle-settle
//! Rules version 2 at a TICK: the credit of payments, the minimum payment and the payments on a
//! statement, the due test and the past-due mark (`rules-design.md` §6.5), on hand-built tables with
//! the helpers of the tests of version 1.

use super::*;
use crate::settle::last_statement;
use crate::LastStatement;

// LEDGER
const PAYMENTS_WINDOW: Field = u(32, 6);
const PAYMENT_NEXT: Field = u(38, 2);
const CYCLE_PAYMENTS: Field = i(48);
const PAST_DUE: Field = u(56, 1);
// STATEMENT
const MARK: Field = u(41, 1);
const MINIMUM_DUE: Field = u(44, 4);
const PAYMENTS: Field = i(48);

/// The 24th of January 2028: the due day of a cycle that closed on the 1st and was cut on the 2nd.
const JAN_24: u64 = 21_207;

fn version_2(accounts: u32, approvals: u32, start_day: u64, days: u32) -> Table {
    let mut t = Table::new(accounts, approvals, start_day, days);
    t.params.rules_version = 2;
    t
}

/// January and February 2028: `C = 2`.
fn two_months(accounts: u32, approvals: u32) -> Table {
    let t = version_2(accounts, approvals, JAN_1, 60);
    assert_eq!(t.cycles, 2);
    t
}

/// What an accepted and taken `PAYMENT` leaves on the LEDGER slot.
fn pay(t: &mut Table, a: u64, amount: i128) {
    let ledger = t.ledger(a);
    t.add(ledger, PAYMENTS_WINDOW, amount);
    t.add(ledger, PAYMENT_NEXT, 1);
}

/// Gives account `a` `cycles_closed` cycles, the last with this due day and minimum, for a balance of
/// `balance` that is all on that statement.
fn billed(
    t: &mut Table,
    a: u64,
    cycles_closed: u64,
    due_day: u64,
    minimum_due: i128,
    balance: i128,
) {
    t.put(
        t.ledger(a),
        &[
            (POSTED_BALANCE, balance),
            (CYCLES_CLOSED, cycles_closed.into()),
        ],
    );
    t.put(
        t.statement(a, cycles_closed - 1),
        &[
            (NEW_BALANCE, balance),
            (DUE_DAY, due_day.into()),
            (CYCLE_INDEX, i128::from(cycles_closed) - 1),
            (CUT, 1),
            (MINIMUM_DUE, minimum_due),
        ],
    );
}

// ---------------------------------------------------------------------------------------------
// The credit of payments
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-060, NC-GYM-CARD-RULES-SETTLE-061, NC-GYM-CARD-RULES-SETTLE-062, NC-GYM-CARD-RULES-SETTLE-063, NC-GYM-CARD-RULES-SETTLE-064, NC-GYM-CARD-RULES-SETTLE-066, NC-GYM-CARD-RULES-WIRE-023, NC-GYM-CARD-RULES-WIRE-126, NC-GYM-CARD-RULES-WIRE-138
#[test]
fn a_step_credits_the_window_of_every_account_in_full_whatever_the_account_owes() {
    struct Row {
        label: &'static str,
        /// `credit_limit` of an open account, 0 for one that is not open.
        limit: i128,
        /// `posted_balance`, `confirmed_holds`, `cycle_payments`, `cycles_closed`, before the step.
        before: [i128; 4],
        window: i128,
        next: i128,
        /// `posted_balance`, `cycle_payments`, `open_to_buy`, after it.
        after: [i128; 3],
    }
    let most = 65_535 * MAX_AMOUNT;
    let row = |label, limit, before, window, next, after| Row {
        label,
        limit,
        before,
        window,
        next,
        after,
    };
    let rows = [
        row(
            "a part",
            50_000,
            [30_000, 0, 0, 1],
            10_000,
            1,
            [20_000, 10_000, 30_000],
        ),
        row(
            "one cent, after others",
            50_000,
            [30_000, 700, 99, 1],
            1,
            9,
            [29_999, 100, 19_301],
        ),
        row(
            "all that is owed",
            1_000,
            [900, 0, 0, 0],
            900,
            1,
            [0, 900, 1_000],
        ),
        row(
            "more than is owed",
            1_000,
            [900, 200, 0, 0],
            950,
            2,
            [-50, 950, 850],
        ),
        row(
            "on top of a credit",
            1_000,
            [-50, 0, 7, 1],
            60,
            3,
            [-110, 67, 1_110],
        ),
        row(
            "not open, nothing owed",
            0,
            [0, 0, 0, 0],
            700,
            1,
            [-700, 700, 700],
        ),
        row(
            "not open, a clearing owed",
            0,
            [300, 0, 0, 0],
            100,
            1,
            [200, 100, -200],
        ),
        row(
            "a sum above 32 bits",
            5_000,
            [1, 0, 0, 2],
            4_299_999_957,
            43,
            [-4_299_999_956, 4_299_999_957, 4_300_004_956],
        ),
        row(
            "all an account can pay",
            MAX_AMOUNT,
            [0; 4],
            most,
            65_535,
            [-most, most, MAX_AMOUNT + most],
        ),
        row(
            "no payment",
            1_000,
            [400, 100, 55, 1],
            0,
            12,
            [400, 55, 500],
        ),
    ];
    let s = JAN_1 * DAY + HOUR;
    let mut got = two_months(rows.len() as u32, 1);
    for (a, r) in rows.iter().enumerate() {
        if r.limit > 0 {
            got.open_account(a as u64, 20, r.limit);
        }
        got.put(
            got.ledger(a as u64),
            &[
                (POSTED_BALANCE, r.before[0]),
                (CONFIRMED_HOLDS, r.before[1]),
                (CYCLE_PAYMENTS, r.before[2]),
                (CYCLES_CLOSED, r.before[3]),
                (PAYMENTS_WINDOW, r.window),
                (PAYMENT_NEXT, r.next),
            ],
        );
    }
    let mut want = got.clone();
    got.tick(s);
    for (a, r) in rows.iter().enumerate() {
        want.put(
            want.ledger(a as u64),
            &[
                (POSTED_BALANCE, r.after[0]),
                (CYCLE_PAYMENTS, r.after[1]),
                (PAYMENTS_WINDOW, 0),
            ],
        );
    }
    want.finish(s, 0);
    for (a, r) in rows.iter().enumerate() {
        assert_eq!(
            want.get(want.auth(a as u64), OPEN_TO_BUY),
            r.after[2],
            "{}",
            r.label
        );
    }
    assert_table(&got, &want, "ten accounts");
}

// @spec NC-GYM-CARD-RULES-WIRE-138, NC-GYM-CARD-RULES-SETTLE-062, NC-GYM-CARD-RULES-SETTLE-063, NC-GYM-CARD-RULES-WIRE-021
#[test]
fn the_sum_of_a_window_is_six_bytes_and_the_payment_number_beside_it_is_no_part_of_it() {
    let (low, high) = (i128::from(i64::MIN), i128::from(i64::MAX));
    let widest = (1i128 << 48) - 1;
    for next in [0, 1, 0x8000, 0xFFFF] {
        for window in [0, 1, 1 << 32, 1 << 47, widest] {
            let mut t = two_months(1, 1);
            let ledger = t.ledger(0);
            t.put(ledger, &[(PAYMENTS_WINDOW, window), (PAYMENT_NEXT, next)]);
            t.tick(JAN_1 * DAY);
            assert_eq!(
                [
                    POSTED_BALANCE,
                    CYCLE_PAYMENTS,
                    PAYMENTS_WINDOW,
                    PAYMENT_NEXT
                ]
                .map(|f| t.get(ledger, f)),
                [-window, window, 0, next]
            );
        }
    }
    // No stream reaches these values; what is stored wraps all the same.
    let mut t = two_months(1, 1);
    let ledger = t.ledger(0);
    t.put(
        ledger,
        &[
            (POSTED_BALANCE, low + 5),
            (CYCLE_PAYMENTS, high - 3),
            (PAYMENTS_WINDOW, 10),
        ],
    );
    t.tick(JAN_1 * DAY);
    assert_eq!(t.get(ledger, POSTED_BALANCE), high - 4);
    assert_eq!(t.get(ledger, CYCLE_PAYMENTS), low + 6);
    assert_eq!(t.get(ledger, PAST_DUE), 0, "no carry into a neighbour");
}

// @spec NC-GYM-CARD-RULES-SETTLE-065, NC-GYM-CARD-RULES-SETTLE-005
#[test]
fn an_ignored_tick_credits_nothing_and_tests_nothing() {
    let mut got = two_months(1, 1);
    got.open_account(0, 1, 50_000);
    billed(&mut got, 0, 1, JAN_24, 2_500, 30_000);
    got.set(0, LAST_SETTLE_NS, (JAN_24 * DAY + 23 * HOUR).into());
    pay(&mut got, 0, 100);
    let mut want = got.clone();
    for s in [
        JAN_24 * DAY + 23 * HOUR,
        JAN_1 * DAY,
        (JAN_1 + 60) * DAY + 1,
    ] {
        got.tick(s);
    }
    want.put(0, &[(RUN_TAG, TAG.into()), (TICKS_IGNORED, 3)]);
    assert_table(&got, &want, "three ignored TICKs");
}

// @spec NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-SETTLE-061, NC-GYM-CARD-RULES-SETTLE-066, NC-GYM-CARD-RULES-STMT-036, NC-GYM-CARD-RULES-STMT-037, NC-GYM-CARD-RULES-STMT-038, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041, NC-GYM-CARD-RULES-STMT-042
#[test]
fn one_step_posts_and_credits_then_cuts_the_statement_then_derives_open_to_buy() {
    // The step of 2 February closes the second cycle of account 1. Its window holds a request, its
    // clearing, and payments of 40,000 on a balance of 29,000.
    let s = 21_216 * DAY;
    let mut got = two_months(2, 4);
    got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
    got.open_account(1, 1, 50_000);
    billed(&mut got, 1, 1, JAN_24, 2_500, 30_000);
    got.put(
        got.ledger(1),
        &[
            (POSTED_BALANCE, 29_000),
            (CYCLE_PAYMENTS, 1_000),
            (PAST_DUE, 1),
            (PAYMENTS_WINDOW, 40_000),
            (PAYMENT_NEXT, 3),
        ],
    );
    got.put(
        got.auth(1),
        &[(WINDOW_NEXT, 1), (DECISION_LOG, 1), (HOLDS_WINDOW, 8_000)],
    );
    got.put(
        got.approval(1, 0),
        &[(LEGS, 3), (REQUEST_AMOUNT, 8_000), (CLEARING_AMOUNT, 8_000)],
    );
    let mut want = got.clone();
    got.tick(s);
    want.put(
        want.approval(1, 0),
        &[
            (STATE, CLEARED),
            (RESPONSE, 1),
            (POSTED, 8_000),
            (SETTLED_S, 33 * 86_400),
        ],
    );
    want.put(
        want.ledger(1),
        &[
            (POSTED_BALANCE, -3_000),
            (CYCLES_CLOSED, 2),
            (CYCLE_PAYMENTS, 0),
            (PAST_DUE, 0),
            (PAYMENTS_WINDOW, 0),
        ],
    );
    want.put(
        want.statement(1, 1),
        &[
            (PREVIOUS_BALANCE, 30_000),
            (PURCHASES, 8_000),
            (NEW_BALANCE, -3_000),
            (CLOSING_DAY, 21_215),
            (CUT_DAY, 21_216),
            (DUE_DAY, 21_238),
            (PURCHASE_COUNT, 1),
            (CYCLE_INDEX, 1),
            (CUT, 1),
            (MARK, 1),
            (MINIMUM_DUE, 0),
            (PAYMENTS, 41_000),
        ],
    );
    want.finish(s, 1);
    assert_eq!(want.get(want.auth(1), OPEN_TO_BUY), 53_000);
    assert_table(&got, &want, "the step of 2 February");
}

// ---------------------------------------------------------------------------------------------
// Payments, the minimum payment and the mark on a statement
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-STMT-036, NC-GYM-CARD-RULES-STMT-037, NC-GYM-CARD-RULES-STMT-038, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041, NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-WIRE-139, NC-GYM-CARD-RULES-WIRE-140
#[test]
fn a_cycle_close_moves_the_payments_and_the_mark_to_the_statement_and_asks_for_a_minimum() {
    let closing_day = date(2028, 3, 10);
    let s = date(2028, 3, 12) * DAY + 13 * HOUR;
    for c in [0u64, 1, 11] {
        for past_due in [0, 1] {
            let mut got = version_2(3, 2, JAN_1, 366);
            got.set(0, LAST_SETTLE_NS, (closing_day * DAY + HOUR).into());
            got.open_account(1, 10, 50_000);
            if c > 0 {
                // Marked itself, with payments and a minimum of its own: none of it is copied.
                billed(&mut got, 1, c, date(2028, 3, 5), 55, 777);
                got.put(
                    got.statement(1, c - 1),
                    &[(MARK, 1 - past_due), (PAYMENTS, 66)],
                );
            }
            got.put(
                got.ledger(1),
                &[
                    (POSTED_BALANCE, 900_000),
                    (CYCLE_PURCHASES, 1_234),
                    (CYCLE_PURCHASE_COUNT, 6),
                    (CYCLE_PAYMENTS, (1 << 33) + 4_321),
                    (PAYMENTS_WINDOW, 79),
                    (PAYMENT_NEXT, 5),
                    (PAST_DUE, past_due),
                ],
            );
            let mut want = got.clone();
            got.tick(s);
            want.put(
                want.ledger(1),
                &[
                    (POSTED_BALANCE, 899_921),
                    (CYCLE_PURCHASES, 0),
                    (CYCLE_PURCHASE_COUNT, 0),
                    (CYCLES_CLOSED, i128::from(c) + 1),
                    (CYCLE_PAYMENTS, 0),
                    (PAYMENTS_WINDOW, 0),
                    (PAST_DUE, 0),
                ],
            );
            want.put(
                want.statement(1, c),
                &[
                    (PREVIOUS_BALANCE, if c == 0 { 0 } else { 777 }),
                    (PURCHASES, 1_234),
                    (NEW_BALANCE, 899_921),
                    (CLOSING_DAY, closing_day.into()),
                    (CUT_DAY, i128::from(closing_day) + 2),
                    (DUE_DAY, date(2028, 4, 5).into()),
                    (PURCHASE_COUNT, 6),
                    (CYCLE_INDEX, c.into()),
                    (CUT, 1),
                    (MARK, past_due),
                    (MINIMUM_DUE, 8_999),
                    (PAYMENTS, (1 << 33) + 4_400),
                ],
            );
            want.finish(s, 2);
            assert_table(&got, &want, &format!("cycle {c}, past due {past_due}"));
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-038, NC-GYM-CARD-RULES-STMT-039
#[test]
fn the_minimum_payment_is_one_percent_or_2_500_cents_but_never_above_the_balance_or_one_payment() {
    for (balance, minimum) in [
        (-1, 0),
        (0, 0),
        (1, 1),
        (2_499, 2_499),
        (2_500, 2_500),
        (250_000, 2_500),
        (250_099, 2_500),
        (250_100, 2_501),
        (9_999_999_900, 99_999_999),
        (9_999_999_999, 99_999_999),
        // Not in the line of the values, but in the rule.
        (2_501, 2_500),
        (30_000, 2_500),
        (9_999_999_899, 99_999_998),
        (10_000_000_000, 99_999_999),
        ((1 << 32) * 100 + 5, 99_999_999),
        (65_535 * MAX_AMOUNT, 99_999_999),
        (-65_535 * MAX_AMOUNT, 0),
        (i128::from(i64::MAX), 99_999_999),
        (i128::from(i64::MIN), 0),
    ] {
        for (rules_version, minimum) in [(2, minimum), (1, 0)] {
            let mut t = january(1, 1);
            t.params.rules_version = rules_version;
            t.open_account(0, 1, 1_000);
            t.set(t.ledger(0), POSTED_BALANCE, balance);
            t.tick((JAN_1 + 1) * DAY);
            let slot = t.statement(0, 0);
            assert_eq!(t.get(slot, NEW_BALANCE), balance);
            assert_eq!(
                t.get(slot, MINIMUM_DUE),
                minimum,
                "{balance} cents, version {rules_version}"
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-042, NC-GYM-CARD-RULES-STMT-043, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041, NC-GYM-CARD-RULES-STMT-038
#[test]
fn a_step_that_closes_several_cycles_puts_its_payments_and_the_mark_on_the_first_statement_alone() {
    // January to 9 April 2028, C = 4, one step from 1 January to 2 April. Accounts 0 and 2 share
    // cycle day 1 and close four times, account 1 closes on the 28th, three times.
    let s = date(2028, 4, 2) * DAY + 3 * HOUR;
    let mut got = version_2(3, 1, JAN_1, 100);
    for (a, cycle_day) in [(0, 1), (1, 28), (2, 1)] {
        got.open_account(a, cycle_day, 50_000);
        got.put(
            got.ledger(a),
            &[
                (POSTED_BALANCE, 400_000),
                (CYCLE_PURCHASES, 400_000),
                (CYCLE_PURCHASE_COUNT, 1),
            ],
        );
        // A mark before the first statement: no stream produces it, and it moves all the same.
        got.set(got.ledger(a), PAST_DUE, 1);
        pay(&mut got, a, 90_000);
        pay(&mut got, a, 10_000);
    }
    let mut want = got.clone();
    got.tick(s);
    for (a, closes, dom, due_day) in [
        (0, 4u64, 1, date(2028, 4, 24)),
        (1, 3, 28, date(2028, 4, 23)),
        (2, 4, 1, date(2028, 4, 24)),
    ] {
        want.put(
            want.ledger(a),
            &[
                (POSTED_BALANCE, 300_000),
                (CYCLE_PURCHASES, 0),
                (CYCLE_PURCHASE_COUNT, 0),
                (CYCLES_CLOSED, closes.into()),
                (PAYMENTS_WINDOW, 0),
                (PAST_DUE, 0),
            ],
        );
        for c in 0..closes {
            let first = i128::from(c == 0);
            want.put(
                want.statement(a, c),
                &[
                    (PREVIOUS_BALANCE, (1 - first) * 300_000),
                    (PURCHASES, first * 400_000),
                    (NEW_BALANCE, 300_000),
                    (CLOSING_DAY, date(2028, c + 1, dom).into()),
                    (CUT_DAY, date(2028, 4, 2).into()),
                    (DUE_DAY, due_day.into()),
                    (PURCHASE_COUNT, first),
                    (CYCLE_INDEX, c.into()),
                    (CUT, 1),
                    (MARK, first),
                    (MINIMUM_DUE, 3_000),
                    (PAYMENTS, first * 100_000),
                ],
            );
        }
    }
    want.finish(s, 92);
    assert_table(&got, &want, "four months in one step");
}

// @spec NC-GYM-CARD-RULES-STMT-043, NC-GYM-CARD-RULES-STMT-044, NC-GYM-CARD-RULES-STMT-037, NC-GYM-CARD-RULES-SETTLE-061
#[test]
fn each_statement_lists_the_payments_credited_since_the_one_before_and_later_ones_stay_on_the_ledger(
) {
    // Cycle day 10. Each amount is a different power of two times 100.
    let mut t = two_months(1, 1);
    t.open_account(0, 10, 50_000);
    let at = |m, d, h| date(2028, m, d) * DAY + h * HOUR;
    for (amount, s) in [
        (100, at(1, 5, 7)),
        (200, at(1, 11, 0)), // the step that cuts the first statement
        (400, at(1, 11, 1)),
        (800, at(2, 11, 0)), // the step that cuts the second
        (1_600, at(2, 20, 5)),
        (3_200, at(3, 1, 0)), // the end of the range
    ] {
        pay(&mut t, 0, amount);
        t.tick(s);
    }
    let view = |slot| [PREVIOUS_BALANCE, PURCHASES, PAYMENTS, NEW_BALANCE].map(|f| t.get(slot, f));
    assert_eq!(view(t.statement(0, 0)), [0, 0, 300, -300]);
    assert_eq!(view(t.statement(0, 1)), [-300, 0, 1_200, -1_500]);
    assert_eq!(
        [
            CYCLES_CLOSED,
            CYCLE_PAYMENTS,
            POSTED_BALANCE,
            PAYMENTS_WINDOW,
            PAYMENT_NEXT,
            PAST_DUE
        ]
        .map(|f| t.get(t.ledger(0), f)),
        [2, 4_800, -6_300, 0, 6, 0]
    );
    assert_eq!(t.get(t.auth(0), OPEN_TO_BUY), 56_300);
}

// ---------------------------------------------------------------------------------------------
// The due test
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-046, NC-GYM-CARD-RULES-STMT-047, NC-GYM-CARD-RULES-STMT-048, NC-GYM-CARD-RULES-STMT-050
#[test]
fn the_step_that_closes_the_due_day_marks_the_account_unless_the_minimum_has_been_credited() {
    let s = (JAN_24 + 1) * DAY;
    // `cycle_payments` and `payments_window` before the step, `minimum_due`; `past_due` before, after.
    for (label, credited, window, minimum, before, after) in [
        ("nothing paid", 0, 0, 2_500, 0, 1),
        ("one cent paid", 1, 0, 2_500, 0, 1),
        ("one cent short", 2_499, 0, 2_500, 0, 1),
        ("exactly the minimum", 2_500, 0, 2_500, 0, 0),
        ("one cent more", 2_501, 0, 2_500, 0, 0),
        (
            "exactly, with what this step credits",
            2_000,
            500,
            2_500,
            0,
            0,
        ),
        ("this step credits all of it", 0, 2_500, 2_500, 0, 0),
        (
            "one cent short with what this step credits",
            2_000,
            499,
            2_500,
            0,
            1,
        ),
        ("nothing asked, nothing paid", 0, 0, 0, 0, 0),
        ("nothing asked, something paid", 7, 0, 0, 0, 0),
        ("one cent asked, nothing paid", 0, 0, 1, 0, 1),
        (
            "the greatest minimum, one cent short",
            99_999_998,
            0,
            99_999_999,
            0,
            1,
        ),
        ("the greatest minimum", 99_999_999, 0, 99_999_999, 0, 0),
        ("payments above 32 bits", (1 << 32) + 1, 0, 2_500, 0, 0),
        (
            "payments above 32 bits, in this window",
            0,
            1 << 32,
            2_500,
            0,
            0,
        ),
        // Tables no stream produces.
        ("a mark that is already there, unpaid", 0, 0, 2_500, 1, 1),
        ("a mark that is already there, paid", 2_500, 0, 2_500, 1, 1),
        ("a negative sum of payments", -1, 0, 0, 0, 1),
        ("a minimum above 31 bits", 5, 0, u32::MAX.into(), 0, 1),
    ] {
        let mut got = two_months(3, 1);
        got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
        for a in [0, 1] {
            got.open_account(a, 1, 50_000);
        }
        // Account 0 is due a day later. Account 2 is due today, unpaid, and is not open.
        billed(&mut got, 0, 1, JAN_24 + 1, 2_500, 30_000);
        billed(&mut got, 1, 1, JAN_24, minimum, 30_000);
        billed(&mut got, 2, 1, JAN_24, 2_500, 30_000);
        // Payments on the statement itself were made before it and count for nothing.
        got.set(got.statement(1, 0), PAYMENTS, 99_999_999);
        got.put(
            got.ledger(1),
            &[
                (CYCLE_PAYMENTS, credited),
                (PAYMENTS_WINDOW, window),
                (PAST_DUE, before),
            ],
        );
        let mut want = got.clone();
        got.tick(s);
        want.put(
            want.ledger(1),
            &[
                (POSTED_BALANCE, 30_000 - window),
                (CYCLE_PAYMENTS, credited + window),
                (PAYMENTS_WINDOW, 0),
                (PAST_DUE, after),
            ],
        );
        want.set(want.ledger(2), PAST_DUE, 1);
        want.finish(s, 1);
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-047, NC-GYM-CARD-RULES-SETTLE-058
#[test]
fn only_a_step_that_closes_the_due_day_makes_the_due_test() {
    let due = JAN_24 * DAY;
    for (label, start_day, last, s, marked) in [
        ("on the day before", JAN_1, due - HOUR, due, 0),
        ("within the due day", JAN_1, due, due + DAY - 1, 0),
        (
            "from the last nanosecond of the due day",
            JAN_1,
            due + DAY - 1,
            due + DAY,
            1,
        ),
        ("from midnight to midnight", JAN_1, due, due + DAY, 1),
        (
            "from the hour before into the next day",
            JAN_1,
            due + 23 * HOUR,
            due + 30 * HOUR,
            1,
        ),
        ("the first of several days", JAN_1, due, due + 5 * DAY, 1),
        (
            "the last of several days",
            JAN_1,
            due - 9 * DAY,
            due + DAY,
            1,
        ),
        (
            "within several days",
            JAN_1,
            due - 9 * DAY,
            due + 6 * DAY + 1,
            1,
        ),
        (
            "just after the due day",
            JAN_1,
            due + DAY,
            due + DAY + HOUR,
            0,
        ),
        ("the days after it", JAN_1, due + DAY, due + 6 * DAY, 0),
        ("the first step of a run, on the due day", JAN_24, 0, due, 0),
        (
            "the first step of a run, a day later",
            JAN_24,
            0,
            due + DAY,
            1,
        ),
    ] {
        let mut got = version_2(2, 1, start_day, 32);
        assert_eq!(got.cycles, 2);
        got.set(0, LAST_SETTLE_NS, last.into());
        got.open_account(1, 1, 50_000);
        billed(&mut got, 1, 1, JAN_24, 2_500, 30_000);
        let mut want = got.clone();
        got.tick(s);
        want.set(want.ledger(1), PAST_DUE, marked);
        let since = if last == 0 { start_day } else { last / DAY };
        want.finish(s, (s / DAY - since).into());
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-049, NC-GYM-CARD-RULES-STMT-052
#[test]
fn the_due_test_looks_at_the_last_statement_of_the_account_and_at_no_other() {
    let s = (JAN_24 + 1) * DAY;
    // Which statement slots of accounts 0, 1 and 2 are due on the closed day, `cycles_closed` of
    // account 1, and whether it is marked. C = 2.
    let (own, other) = (1, 0);
    for (label, due_slots, cycles_closed, marked) in [
        ("the only one", vec![(own, 0)], 1, 1),
        ("the last of two, C", vec![(own, 1)], 2, 1),
        ("the one before the last", vec![(own, 0)], 2, 0),
        (
            "no statement: the slot before belongs to account 0",
            vec![(other, 1)],
            0,
            0,
        ),
        (
            "no statement, but bytes in its own slots",
            vec![(own, 0), (own, 1)],
            0,
            0,
        ),
        (
            "more than C: the slot after belongs to account 2",
            vec![(2, 0), (own, 1)],
            3,
            0,
        ),
        ("far more than C", vec![(own, 0), (own, 1)], 65_535, 0),
    ] {
        let mut got = two_months(3, 1);
        got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
        got.open_account(1, 28, 50_000);
        for (a, c) in due_slots {
            got.put(
                got.statement(a, c),
                &[(DUE_DAY, JAN_24.into()), (MINIMUM_DUE, 2_500), (CUT, 1)],
            );
        }
        got.set(got.ledger(1), CYCLES_CLOSED, cycles_closed);
        let mut want = got.clone();
        got.tick(s);
        want.set(want.ledger(1), PAST_DUE, marked);
        want.finish(s, 1);
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-046, NC-GYM-CARD-RULES-STMT-010
#[test]
fn the_due_test_of_a_day_comes_before_the_cycle_close_of_the_same_day() {
    // No stream makes a due day a cycle day. Account 0 has cycle day 24 and a statement due on the
    // 24th of January, which the step closes.
    let s = (JAN_24 + 1) * DAY;
    for (label, cycles_closed, credited, on_statement, on_ledger) in [
        ("unpaid", 1, 2_499, 1, 0),
        ("paid", 1, 2_500, 0, 0),
        ("unpaid, and the close is skipped at C", 2, 2_499, 0, 1),
    ] {
        let mut got = two_months(1, 1);
        got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
        got.open_account(0, 24, 50_000);
        billed(&mut got, 0, cycles_closed, JAN_24, 2_500, 30_000);
        let ledger = got.ledger(0);
        got.put(
            ledger,
            &[
                (CYCLE_PAYMENTS, credited),
                (POSTED_BALANCE, 30_000 - credited),
            ],
        );
        let mut want = got.clone();
        got.tick(s);
        want.set(ledger, PAST_DUE, on_ledger);
        if cycles_closed == 1 {
            want.put(ledger, &[(CYCLES_CLOSED, 2), (CYCLE_PAYMENTS, 0)]);
            want.put(
                want.statement(0, 1),
                &[
                    (PREVIOUS_BALANCE, 30_000),
                    (NEW_BALANCE, 30_000 - credited),
                    (CLOSING_DAY, JAN_24.into()),
                    (CUT_DAY, i128::from(JAN_24) + 1),
                    (DUE_DAY, date(2028, 2, 19).into()),
                    (CYCLE_INDEX, 1),
                    (CUT, 1),
                    (MARK, on_statement),
                    (MINIMUM_DUE, 2_500),
                    (PAYMENTS, credited),
                ],
            );
        }
        want.finish(s, 1);
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-STMT-004, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-047, NC-GYM-CARD-RULES-STMT-048, NC-GYM-CARD-RULES-STMT-049
#[test]
fn a_step_that_closes_several_days_makes_each_due_test_and_each_close_in_the_order_of_the_days() {
    // One step from 10 January, or from 25 January, to 26 February closes 1 February, the cycle day.
    let s = date(2028, 2, 26) * DAY;
    for (label, last, due_day, window, mark) in [
        // Due before the close: tested first, and the close finds the mark.
        (
            "due on 24 January, unpaid",
            date(2028, 1, 10),
            JAN_24,
            2_499,
            1,
        ),
        (
            "due on 24 January, paid in this step",
            date(2028, 1, 10),
            JAN_24,
            2_500,
            0,
        ),
        ("due on 31 January, unpaid", date(2028, 1, 10), 21_214, 0, 1),
        // Cut late, on 20 January, and due after the next close: never tested.
        (
            "due on 24 February, unpaid",
            date(2028, 1, 25),
            21_238,
            0,
            0,
        ),
        ("due on 2 February, unpaid", date(2028, 1, 25), 21_216, 0, 0),
    ] {
        let mut got = two_months(1, 1);
        got.set(0, LAST_SETTLE_NS, (last * DAY).into());
        got.open_account(0, 1, 50_000);
        billed(&mut got, 0, 1, due_day, 2_500, 30_000);
        got.set(got.ledger(0), PAYMENTS_WINDOW, window);
        let mut want = got.clone();
        got.tick(s);
        want.put(
            want.ledger(0),
            &[
                (POSTED_BALANCE, 30_000 - window),
                (CYCLES_CLOSED, 2),
                (PAYMENTS_WINDOW, 0),
            ],
        );
        want.put(
            want.statement(0, 1),
            &[
                (PREVIOUS_BALANCE, 30_000),
                (NEW_BALANCE, 30_000 - window),
                (CLOSING_DAY, 21_215),
                (CUT_DAY, date(2028, 2, 26).into()),
                (DUE_DAY, date(2028, 3, 24).into()),
                (CYCLE_INDEX, 1),
                (CUT, 1),
                (MARK, mark),
                (MINIMUM_DUE, 2_500),
                (PAYMENTS, window),
            ],
        );
        want.finish(s, (date(2028, 2, 26) - last).into());
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-046, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041, NC-GYM-CARD-RULES-STMT-049
#[test]
fn every_cycle_day_is_tested_on_its_own_due_day_by_daily_steps_and_by_one_long_step() {
    // 28 open accounts, account `a` with cycle day `a + 1`, each owing 100,000 from the start. After
    // the step of 24 January the accounts with cycle days 1 to 23 have a statement. Every third
    // account then pays its minimum, every third one cent less, every third nothing.
    let until = date(2028, 2, 24);
    for daily in [true, false] {
        let mut t = two_months(28, 1);
        for a in 0..28 {
            t.open_account(a, a + 1, 200_000);
            t.set(t.ledger(a), POSTED_BALANCE, 100_000);
        }
        for day in JAN_1 + 1..=JAN_24 {
            t.tick(day * DAY);
        }
        let paid = |a: u64| [2_500, 2_499, 0][a as usize % 3];
        for a in 0..23 {
            assert_eq!(t.get(t.ledger(a), CYCLES_CLOSED), 1);
            pay(&mut t, a, paid(a));
        }
        for day in JAN_24 + 1..=until {
            if daily || day == until {
                t.tick(day * DAY);
            }
            if daily {
                for a in 0..23 {
                    let due = due_by_search(a + 1, JAN_1 + a + 1);
                    let next_close = date(2028, 2, a + 1);
                    let marked = paid(a) < 2_500 && due < day && day <= next_close;
                    let past_due = t.get(t.ledger(a), PAST_DUE);
                    assert_eq!(
                        past_due,
                        marked.into(),
                        "cycle day {}, step of day {day}",
                        a + 1
                    );
                }
            }
        }
        for a in 0..28 {
            let (ledger, label) = (t.ledger(a), format!("cycle day {}, daily {daily}", a + 1));
            assert_eq!(t.get(t.statement(a, 0), MARK), 0, "{label}");
            // Cycle days 24 to 28 pay nothing: their first statement is cut in time for a due day up
            // to 23 February by the daily steps, and only on 24 February by the long one.
            let marked = a >= 23 && daily;
            assert_eq!(t.get(ledger, PAST_DUE), marked.into(), "{label}");
            if a < 23 {
                let second = t.statement(a, 1);
                assert_eq!(t.get(ledger, CYCLES_CLOSED), 2, "{label}");
                assert_eq!(t.get(second, PAYMENTS), paid(a), "{label}");
                assert_eq!(t.get(second, MARK), i128::from(paid(a) < 2_500), "{label}");
                assert_eq!(t.get(second, MINIMUM_DUE), 2_500, "{label}");
            } else {
                assert_eq!(t.get(ledger, CYCLES_CLOSED), 1, "{label}");
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-050, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041, NC-GYM-CARD-RULES-STMT-044
#[test]
fn a_mark_stays_until_the_next_cycle_close_also_when_the_account_pays_and_is_then_on_the_statement()
{
    let mut t = version_2(1, 1, JAN_1, 91);
    t.open_account(0, 1, 50_000);
    t.set(t.ledger(0), POSTED_BALANCE, 30_000);
    let ledger = t.ledger(0);
    t.tick((JAN_1 + 1) * DAY);
    t.tick(JAN_24 * DAY + 23 * HOUR);
    assert_eq!(t.get(ledger, PAST_DUE), 0, "the due day is not over");
    t.tick((JAN_24 + 1) * DAY);
    assert_eq!(t.get(ledger, PAST_DUE), 1);
    pay(&mut t, 0, 2_500);
    t.tick((JAN_24 + 1) * DAY + HOUR);
    assert_eq!(
        [PAST_DUE, CYCLE_PAYMENTS].map(|f| t.get(ledger, f)),
        [1, 2_500]
    );
    pay(&mut t, 0, 20_000);
    t.tick(date(2028, 2, 1) * DAY);
    assert_eq!(
        [PAST_DUE, CYCLE_PAYMENTS].map(|f| t.get(ledger, f)),
        [1, 22_500]
    );

    // The close of 1 February takes the mark away; the amount missed is not asked for again.
    t.tick(date(2028, 2, 2) * DAY);
    assert_eq!([PAST_DUE, CYCLE_PAYMENTS].map(|f| t.get(ledger, f)), [0, 0]);
    let view = |t: &Table, c| {
        [MARK, PAYMENTS, NEW_BALANCE, MINIMUM_DUE].map(|f| t.get(t.statement(0, c), f))
    };
    assert_eq!(
        view(&t, 0),
        [0, 0, 30_000, 2_500],
        "a cut statement does not change"
    );
    assert_eq!(view(&t, 1), [1, 22_500, 7_500, 2_500]);

    // Paid in time this month: the mark does not come back.
    pay(&mut t, 0, 2_500);
    t.tick(date(2028, 2, 25) * DAY);
    assert_eq!(t.get(ledger, PAST_DUE), 0);
    t.tick(date(2028, 3, 2) * DAY);
    assert_eq!(view(&t, 2), [0, 2_500, 5_000, 2_500]);

    // Nothing paid: marked at the end of 24 March, and no close follows in the range.
    t.tick(date(2028, 3, 31) * DAY);
    assert_eq!([PAST_DUE, CYCLES_CLOSED].map(|f| t.get(ledger, f)), [1, 3]);
}

// @spec NC-GYM-CARD-RULES-STMT-051
#[test]
fn a_payment_just_before_or_just_after_the_step_of_the_due_day_changes_the_mark_and_nothing_else() {
    let run = |in_time: bool, later: &[u64]| {
        let mut t = version_2(1, 2, JAN_1, 91);
        t.open_account(0, 1, 50_000);
        t.set(t.ledger(0), POSTED_BALANCE, 30_000);
        t.tick((JAN_1 + 1) * DAY);
        for before in [true, false] {
            if before == in_time {
                pay(&mut t, 0, 2_500);
            }
            if before {
                t.tick((JAN_24 + 1) * DAY);
            }
        }
        for &day in later {
            t.tick(day * DAY);
        }
        t
    };
    let (ledger, next_statement) = (2, 4);
    let next_step = JAN_24 + 2;
    for (label, later, difference) in [
        ("the next step", vec![next_step], (ledger, 56)),
        (
            "after the next close",
            vec![next_step, date(2028, 2, 2)],
            (next_statement, 41),
        ),
        (
            "after the close that follows",
            vec![
                next_step,
                date(2028, 2, 2),
                date(2028, 2, 25),
                date(2028, 3, 2),
            ],
            (next_statement, 41),
        ),
    ] {
        let (in_time, late) = (run(true, &later), run(false, &later));
        assert_eq!(in_time.differences(&late), [difference], "{label}");
        assert_eq!(
            late.bytes[64 * difference.0 as usize + difference.1],
            1,
            "{label}"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Untouched bytes, and version 1
// ---------------------------------------------------------------------------------------------

/// A table in which every rule of version 2 has work at the step that ends 24 January: a window to
/// credit and a due day missed on accounts 0 and 1, and a cycle to close on accounts 1 (which no
/// stream produces) and 2. Account 3 has nothing to do. Reserved bytes are filled with a pattern.
fn table_with_payments(rules_version: u32) -> Table {
    let mut t = version_2(4, 2, JAN_1, 90);
    t.params.rules_version = rules_version;
    t.set(0, LAST_SETTLE_NS, (JAN_24 * DAY + HOUR).into());
    for (a, cycle_day) in [(0, 1), (1, 24), (2, 24), (3, 1)] {
        t.open_account(a, cycle_day, 50_000);
    }
    for a in [0, 1] {
        billed(&mut t, a, 1, JAN_24, 2_500, 30_000);
        t.put(
            t.ledger(a),
            &[
                (CYCLE_PAYMENTS, 100),
                (PAYMENTS_WINDOW, 200),
                (PAYMENT_NEXT, 0xABCD),
            ],
        );
    }
    t.put(
        t.ledger(2),
        &[(PAYMENTS_WINDOW, 300), (PAYMENT_NEXT, 1), (PAST_DUE, 1)],
    );
    billed(&mut t, 3, 1, JAN_24 + 1, 2_500, 7_000);
    t.put(
        t.ledger(3),
        &[(CYCLE_PAYMENTS, 77), (PAST_DUE, 1), (PAYMENT_NEXT, 9)],
    );
    for slot in 0..(t.bytes.len() / 64) as u64 {
        let reserved: Vec<usize> = match t.kind(slot).split('(').next().unwrap() {
            "WORLD" => (32..64).collect(),
            "AUTH" => (6..8).chain(32..64).collect(),
            "LEDGER" => (28..32).chain(40..48).chain(57..64).collect(),
            "STATEMENT" => (42..44).chain(56..64).collect(),
            _ => (1..2).chain(24..48).chain(51..52).collect(),
        };
        for b in reserved {
            t.bytes[64 * slot as usize + b] = 0x80 | (b as u8) ^ (slot as u8 & 0x3F);
        }
    }
    t
}

// @spec NC-GYM-CARD-RULES-SETTLE-057, NC-GYM-CARD-RULES-SETTLE-058, NC-GYM-CARD-RULES-SETTLE-063, NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-WIRE-139, NC-GYM-CARD-RULES-WIRE-140
#[test]
fn a_step_of_version_2_changes_no_byte_outside_the_fields_that_settlement_owns() {
    let before = table_with_payments(2);
    let mut after = before.clone();
    after.tick((JAN_24 + 1) * DAY);
    let cut = [before.statement(1, 1), before.statement(2, 0)];
    for (slot, b) in before.differences(&after) {
        let kind = before.kind(slot);
        let allowed = match kind.split('(').next().unwrap() {
            "WORLD" => b < 24,
            "AUTH" => (8..16).contains(&b),
            "LEDGER" => {
                slot != before.ledger(3)
                    && (b < 28 || (32..38).contains(&b) || (48..57).contains(&b))
            }
            "STATEMENT" => cut.contains(&slot) && (b <= 41 || (44..56).contains(&b)),
            _ => false,
        };
        assert!(allowed, "{kind} byte {b} changed");
    }
    // The step did its work beside the pattern.
    let ledger = [
        POSTED_BALANCE,
        CYCLES_CLOSED,
        PAYMENTS_WINDOW,
        CYCLE_PAYMENTS,
        PAST_DUE,
    ];
    for (a, want) in [
        (0, [29_800, 1, 0, 300, 1]),
        (1, [29_800, 2, 0, 0, 0]),
        (2, [-300, 1, 0, 0, 0]),
    ] {
        assert_eq!(
            ledger.map(|f| after.get(after.ledger(a), f)),
            want,
            "account {a}"
        );
    }
    let statement = [CUT, MARK, NEW_BALANCE, MINIMUM_DUE, PAYMENTS];
    assert_eq!(
        statement.map(|f| after.get(cut[0], f)),
        [1, 1, 29_800, 2_500, 300]
    );
    assert_eq!(
        statement.map(|f| after.get(cut[1], f)),
        [1, 1, -300, 0, 300]
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-SETTLE-057, NC-GYM-CARD-RULES-SETTLE-058, NC-GYM-CARD-RULES-WIRE-137
#[test]
fn at_version_1_a_step_neither_reads_nor_writes_a_field_of_version_2() {
    // The same table: whatever stands in the bytes version 1 reserves, the step leaves it there, and
    // it moves no balance.
    let mut got = table_with_payments(1);
    let mut want = got.clone();
    let s = (JAN_24 + 1) * DAY;
    got.tick(s);
    for (a, c, previous) in [(1, 1, 30_000), (2, 0, 0)] {
        want.set(want.ledger(a), CYCLES_CLOSED, i128::from(c) + 1);
        want.put(
            want.statement(a, c),
            &[
                (PREVIOUS_BALANCE, previous),
                (NEW_BALANCE, previous),
                (CLOSING_DAY, JAN_24.into()),
                (CUT_DAY, i128::from(JAN_24) + 1),
                (DUE_DAY, date(2028, 2, 19).into()),
                (CYCLE_INDEX, c.into()),
                (CUT, 1),
            ],
        );
    }
    want.finish(s, 1);
    assert_table(&got, &want, "version 1");
}

// @spec NC-GYM-CARD-RULES-WIRE-125, NC-GYM-CARD-RULES-WIRE-137, NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-STMT-036, NC-GYM-CARD-RULES-STMT-040
#[test]
fn without_payments_the_two_versions_differ_in_the_minimum_the_flags_and_the_mark_alone() {
    let mut runs = [1, 2].map(|rules_version| {
        let mut t = version_2(28, 3, JAN_1, 91);
        t.params.rules_version = rules_version;
        for a in 0..28 {
            t.open_account(a, a + 1, 20_000);
        }
        t
    });
    let mut kinds = [0; 3];
    for day in JAN_1..JAN_1 + 91 {
        for t in &mut runs {
            // One clearing a day: accounts 0 to 27, three times over.
            let k = day - JAN_1;
            if k < 84 {
                t.clearing(k % 28, k / 28, 1_000 + i128::from(k) * 5_000);
            }
            t.tick((day + 1) * DAY);
        }
        let [one, two] = &runs;
        for (slot, b) in one.differences(two) {
            let kind = one.kind(slot);
            let field = match (kind.split('(').next().unwrap(), b) {
                ("STATEMENT", 41) => 0,
                ("STATEMENT", 44..=47) => 1,
                ("LEDGER", 56) => 2,
                _ => panic!("{kind} byte {b} differs after day {day}"),
            };
            kinds[field] += 1;
            assert_eq!(
                one.bytes[64 * slot as usize + b],
                0,
                "{kind} byte {b} at version 1"
            );
        }
    }
    assert!(
        kinds.iter().all(|&k| k > 0),
        "all three fields were in use: {kinds:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// The worked example of version 2, with its records written into the slots by hand
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-067, NC-GYM-CARD-RULES-SETTLE-068, NC-GYM-CARD-RULES-STMT-053, NC-GYM-CARD-RULES-STMT-054, NC-GYM-CARD-RULES-STMT-055, NC-GYM-CARD-RULES-STMT-056
#[test]
fn the_settlement_steps_of_the_payment_example_leave_the_stated_table() {
    let mut t = two_months(2, 4);
    assert_eq!(t.bytes.len(), 17 * 64);
    t.open_account(0, 1, 50_000);
    let at = |day: u64, hour: u64| day * DAY + hour * HOUR;
    let hourly = |t: &mut Table, from: u64, to: u64| {
        for hour in from / HOUR..=to / HOUR {
            t.tick(hour * HOUR);
        }
    };
    hourly(&mut t, at(JAN_1, 0), at(JAN_1, 9));
    t.put(
        1,
        &[
            (WINDOW_NEXT, 2),
            (DECISION_LOG, 0x21),
            (HOLDS_WINDOW, 30_000),
        ],
    );
    t.put(9, &[(LEGS, 1), (REQUEST_AMOUNT, 30_000)]);
    t.put(10, &[(LEGS, 1), (REQUEST_AMOUNT, 25_000)]);
    hourly(&mut t, at(JAN_1, 10), at(JAN_1, 15));
    t.put(9, &[(LEGS, 3), (CLEARING_AMOUNT, 30_000)]);
    hourly(&mut t, at(JAN_1, 16), at(JAN_1, 24));
    let first = [NEW_BALANCE, DUE_DAY, MINIMUM_DUE, PAYMENTS, MARK];
    assert_eq!(first.map(|f| t.get(5, f)), [30_000, 21_207, 2_500, 0, 0]);

    hourly(&mut t, at(JAN_1 + 1, 1), at(JAN_24, 18));
    pay(&mut t, 0, 10_000); // 18:30
    let ledger = [
        PAYMENTS_WINDOW,
        PAYMENT_NEXT,
        CYCLE_PAYMENTS,
        POSTED_BALANCE,
        PAST_DUE,
    ];
    assert_eq!(ledger.map(|f| t.get(3, f)), [10_000, 1, 0, 30_000, 0]);
    assert_eq!(t.get(1, OPEN_TO_BUY), 20_000);
    for hour in [19, 20, 21] {
        t.tick(at(JAN_24, hour)); // the repeat of 20:30 changes nothing at intake
        assert_eq!(ledger.map(|f| t.get(3, f)), [0, 1, 10_000, 20_000, 0]);
        assert_eq!(t.get(1, OPEN_TO_BUY), 30_000);
    }
    hourly(&mut t, at(JAN_24, 22), at(JAN_24, 24));
    assert_eq!(t.get(3, PAST_DUE), 0);

    hourly(&mut t, at(JAN_24 + 1, 1), at(21_216, 0));
    let second = [
        (PREVIOUS_BALANCE, 30_000),
        (PURCHASES, 0),
        (PAYMENTS, 10_000),
        (NEW_BALANCE, 20_000),
        (MINIMUM_DUE, 2_500),
        (CLOSING_DAY, 21_215),
        (CUT_DAY, 21_216),
        (DUE_DAY, 21_238),
        (PURCHASE_COUNT, 0),
        (CYCLE_INDEX, 1),
        (CUT, 1),
        (MARK, 0),
    ];
    for (f, want) in second {
        assert_eq!(t.get(6, f), want, "STATEMENT byte {}", f.off);
    }
    assert_eq!([CYCLE_PAYMENTS, CYCLES_CLOSED].map(|f| t.get(3, f)), [0, 2]);

    hourly(&mut t, at(21_216, 1), at(21_238, 23));
    assert_eq!(t.get(3, PAST_DUE), 0);
    t.tick(at(21_239, 0));
    assert_eq!(ledger.map(|f| t.get(3, f)), [0, 1, 0, 20_000, 1]);
    assert_eq!(t.get(1, OPEN_TO_BUY), 30_000);
}

// ---------------------------------------------------------------------------------------------
// The statement an account cut last
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-598, NC-GYM-CARD-PROOF-599, NC-GYM-CARD-PROOF-600
#[test]
fn the_last_statement_of_an_account_is_the_one_its_count_of_closed_cycles_points_at() {
    for rules_version in [1, 2] {
        let mut t = two_months(3, 1);
        t.params.rules_version = rules_version;
        t.open_account(0, 1, 50_000);
        t.open_account(2, 28, 50_000);
        t.set(t.ledger(0), POSTED_BALANCE, 300_000);
        t.set(t.ledger(2), POSTED_BALANCE, -5_000_000_000);
        let last =
            |t: &Table| [0, 1, 2, 3, u32::MAX].map(|a| last_statement(&t.bytes, &t.params, a));
        let minimum = |cents| if rules_version == 2 { cents } else { 0 };
        assert_eq!(last(&t), [None; 5], "before any step");

        t.tick((JAN_1 + 1) * DAY);
        let first = Some(LastStatement {
            cycle: 0,
            closing_day: 21_184,
            due_day: 21_207,
            new_balance: 300_000,
            minimum_due: minimum(3_000),
        });
        assert_eq!(last(&t), [first, None, None, None, None], "after 1 January");

        // Posted after the cut, so not on the statement.
        t.clearing(0, 0, 10_100);
        t.tick(date(2028, 2, 1) * DAY);
        let credit = Some(LastStatement {
            cycle: 0,
            closing_day: 21_211,
            due_day: date(2028, 2, 23) as u32,
            new_balance: -5_000_000_000,
            minimum_due: 0,
        });
        assert_eq!(
            last(&t),
            [first, None, credit, None, None],
            "after 31 January"
        );

        t.tick(date(2028, 2, 2) * DAY);
        let second = Some(LastStatement {
            cycle: 1,
            closing_day: 21_215,
            due_day: 21_238,
            new_balance: 310_100,
            minimum_due: minimum(3_101),
        });
        assert_eq!(
            last(&t),
            [second, None, credit, None, None],
            "after 1 February"
        );
    }
}

// @spec NC-GYM-CARD-PROOF-599
#[test]
fn an_account_with_more_closed_cycles_than_statement_slots_has_no_last_statement() {
    // No stream produces such a table; nothing in it is vouched for, and the next slots are those of
    // another account or of an approval.
    let mut t = two_months(2, 1);
    for (a, c) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        t.put(t.statement(a, c), &[(CUT, 1), (NEW_BALANCE, 5)]);
    }
    for (cycles_closed, some) in [(2, true), (3, false), (4, false), (65_535, false)] {
        for a in [0, 1] {
            t.set(t.ledger(a), CYCLES_CLOSED, cycles_closed);
            let last = last_statement(&t.bytes, &t.params, a as u32);
            assert_eq!(
                last.is_some(),
                some,
                "account {a}, {cycles_closed} cycles closed"
            );
        }
    }
}
