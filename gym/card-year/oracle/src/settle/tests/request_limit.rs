// lane: v5-oracle
//! Rules version 5 at a TICK: the cycle close starts the count of requests again, nothing else in a
//! step touches the claimed bytes, and code 5 is settled like every decline
//! (`mid-year-rule-design.md` §6). On hand-built tables with the helpers of the tests of version 1.

use super::*;

// AUTH
const REQUEST_LIMIT: Field = u(40, 2);
const CYCLE_REQUESTS: Field = u(42, 2);
const LIMIT_NEXT: Field = u(44, 2);
// LEDGER
const CYCLE_PAYMENTS: Field = i(48);
const PAST_DUE: Field = u(56, 1);
// STATEMENT
const MINIMUM_DUE: Field = u(44, 4);

/// 10 February 2028, whose end closes the second cycle of an account with cycle day 10.
const FEB_10: u64 = JAN_1 + 40;

/// January and February, version 5: `C` is 2.
fn version_5(accounts: u32, approvals: u32) -> Table {
    let mut t = Table::new(accounts, approvals, JAN_1, 60);
    t.params.rules_version = 5;
    t
}

/// The three fields of the limit on account `a`, and a mark in the two reserved bytes behind them.
fn limited(t: &mut Table, a: u64, limit: i128, count: i128, next: i128) {
    let auth = t.auth(a);
    t.put(
        auth,
        &[
            (REQUEST_LIMIT, limit),
            (CYCLE_REQUESTS, count),
            (LIMIT_NEXT, next),
            (u(46, 2), 0x6B6B),
        ],
    );
}

/// Applies the step at `s` at versions 4 and 5. Version 5 has to give the table of version 4 with
/// `cycle_requests` 0 on the accounts `reset`, and no other byte apart from it.
fn assert_resets(before: &Table, s: u64, reset: &[u64], label: &str) -> Table {
    let mut want = before.clone();
    want.params.rules_version = 4;
    want.tick(s);
    for a in 0..u64::from(before.params.accounts) {
        let claimed =
            |t: &Table| [REQUEST_LIMIT, CYCLE_REQUESTS, LIMIT_NEXT].map(|f| t.get(1 + a, f));
        assert_eq!(claimed(&want), claimed(before), "{label}: at version 4");
    }
    for &a in reset {
        assert!(before.get(before.auth(a), CYCLE_REQUESTS) > 0, "{label}");
        want.set(want.auth(a), CYCLE_REQUESTS, 0);
    }
    let mut got = before.clone();
    got.tick(s);
    assert_table(&got, &want, label);
    got
}

// @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-040, NC-GYM-CARD-RULES-LIMIT-042
#[test]
fn a_cycle_close_starts_the_count_of_its_account_again_and_of_no_other() {
    // The step that ends 10 February.
    let s = (FEB_10 + 1) * DAY;
    let mut t = version_5(8, 2);
    t.set(0, LAST_SETTLE_NS, (s - HOUR).into());
    for (a, cycle_day) in [(0, 10), (1, 10), (2, 11), (3, 9), (5, 10), (6, 5), (7, 10)] {
        t.open_account(a, cycle_day, 50_000);
    }
    // Every byte of the two counters tells: 0x0103 requests of 0x0204, next 0x0506.
    for a in 0..8 {
        limited(&mut t, a, 0x0204, 0x0103, 0x0506);
        t.set(t.ledger(a), CYCLES_CLOSED, 1);
    }
    // No limit and a count, which no stream produces: the close does not ask.
    limited(&mut t, 1, 0, 0x0103, 0x0506);
    // Account 4 has the cycle day and is not open.
    t.set(t.auth(4), CYCLE_DAY, 10);
    // Account 5 has cut both its statements.
    t.set(t.ledger(5), CYCLES_CLOSED, 2);
    // Account 6 misses a due day that is another account's cycle day, and is charged a late fee.
    t.put(
        t.statement(6, 0),
        &[(DUE_DAY, FEB_10.into()), (MINIMUM_DUE, 2_500), (CUT, 1)],
    );
    // Account 7 has the greatest limit, used up.
    limited(&mut t, 7, 65_535, 65_535, 65_535);
    let after = assert_resets(&t, s, &[0, 1, 7], "10 February");
    assert_eq!(after.get(after.ledger(6), PAST_DUE), 1);
    assert_eq!(after.get(after.ledger(0), CYCLES_CLOSED), 2);
    assert_eq!(after.get(after.ledger(5), CYCLES_CLOSED), 2);
}

// @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-041
#[test]
fn a_step_that_closes_several_days_resets_the_accounts_whose_cycle_day_is_among_them() {
    // The first step after 10 January 21:00 comes on 12 February 00:00 (K24).
    let last = (JAN_1 + 9) * DAY + 21 * HOUR;
    let mut t = version_5(28, 1);
    t.set(0, LAST_SETTLE_NS, last.into());
    for a in 0..28 {
        t.open_account(a, a + 1, 50_000);
        limited(&mut t, a, 3, 2, 7);
    }
    let everyone: Vec<u64> = (0..28).collect();
    let after = assert_resets(&t, (FEB_10 + 2) * DAY, &everyone, "33 days");
    let closed = |a| after.get(after.ledger(a), CYCLES_CLOSED);
    assert_eq!([closed(8), closed(9), closed(10), closed(11)], [1, 2, 2, 1]);
    // From 10 January 21:00 to 15 January 13:00: the 10th to the 14th.
    let s = (JAN_1 + 14) * DAY + 13 * HOUR;
    assert_resets(&t, s, &[9, 10, 11, 12, 13], "five days");
}

// @spec NC-GYM-CARD-RULES-LIMIT-042
#[test]
fn a_step_that_closes_no_day_and_an_ignored_tick_leave_the_count() {
    let mut t = version_5(3, 2);
    let last = (JAN_1 + 9) * DAY + 21 * HOUR;
    t.set(0, LAST_SETTLE_NS, last.into());
    for a in 0..3 {
        t.open_account(a, 9 + a, 50_000);
        limited(&mut t, a, 9, 9, 9);
    }
    assert_resets(&t, last + HOUR, &[], "at 22:00");
    assert_resets(&t, last + 3 * HOUR - 1, &[], "a nanosecond before midnight");
    assert_resets(&t, last + 3 * HOUR, &[1], "at midnight");
    for (s, label) in [
        (last, "the same TICK again"),
        (last - 21 * HOUR, "an earlier one"),
        ((JAN_1 + 60) * DAY + 1, "after the range"),
        (JAN_1 * DAY - 1, "before the range"),
    ] {
        assert_resets(&t, s, &[], label);
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-042, NC-GYM-CARD-RULES-LIMIT-015
#[test]
fn what_a_step_settles_beside_a_cycle_close_does_not_change_the_count() {
    // Noon of 20 January: the window, a confirmation, a clearing, an expiry and payments, and a day
    // that closes nobody's cycle.
    let s = (JAN_1 + 19) * DAY + 12 * HOUR;
    let mut t = version_5(1, 4);
    t.set(0, LAST_SETTLE_NS, (s - DAY).into());
    t.open_account(0, 10, 50_000);
    limited(&mut t, 0, 4, 3, 4);
    t.put(
        t.auth(0),
        &[
            (WINDOW_BASE, 2),
            (WINDOW_NEXT, 4),
            (DECISION_LOG, 0x51),
            (HOLDS_WINDOW, 300),
        ],
    );
    t.put(t.approval(0, 2), &[(LEGS, 1), (REQUEST_AMOUNT, 300)]);
    t.put(t.approval(0, 3), &[(LEGS, 1), (REQUEST_AMOUNT, 400)]);
    let held = [
        (LEGS, 1),
        (REQUEST_AMOUNT, 500),
        (STATE, OPEN),
        (RESPONSE, 1),
        (HOLD, 500),
        (SETTLED_S, 90_000),
    ];
    for n in [0, 1] {
        t.put(t.approval(0, n), &held);
        t.add(t.ledger(0), CONFIRMED_HOLDS, 500);
    }
    t.clearing(0, 1, 500);
    t.set(t.ledger(0), u(32, 6), 700);
    let after = assert_resets(&t, s, &[], "a busy step");
    let states: Vec<i128> = (0..4)
        .map(|n| after.get(after.approval(0, n), STATE))
        .collect();
    assert_eq!(states, [4, CLEARED, OPEN, DECLINED]);
    assert_eq!(after.get(after.ledger(0), CYCLE_PAYMENTS), 700);
}

// @spec NC-GYM-CARD-RULES-LIMIT-038, NC-GYM-CARD-RULES-LIMIT-013
#[test]
fn a_request_with_code_5_is_declined_holds_nothing_and_never_expires() {
    let s = (JAN_1 + 1) * DAY + 10 * HOUR;
    let second = |at: u64| i128::from((at - (JAN_1 - 1) * DAY) / SECOND);
    let mut got = version_5(1, 20);
    got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
    got.open_account(0, 10, 50_000);
    limited(&mut got, 0, 1, 1, 16);
    // The first and the last entry of the log; the second request has no record leg yet.
    got.put(
        got.auth(0),
        &[(WINDOW_NEXT, 16), (DECISION_LOG, log_of(&[5; 16]))],
    );
    for n in [0, 15] {
        got.put(got.approval(0, n), &[(LEGS, 1), (REQUEST_AMOUNT, 900)]);
    }
    let mut want = got.clone();
    got.tick(s);
    for n in 0..16 {
        want.set(want.approval(0, n), RESPONSE, 5);
    }
    for n in [0, 15] {
        want.put(
            want.approval(0, n),
            &[(STATE, DECLINED), (SETTLED_S, second(s))],
        );
    }
    want.finish(s, 0);
    assert_table(&got, &want, "the window closes");

    // The record leg of request 1 comes a window late, and a clearing for request 0.
    got.put(got.approval(0, 1), &[(LEGS, 1), (REQUEST_AMOUNT, 900)]);
    got.clearing(0, 0, 1_000);
    let mut want = got.clone();
    let s = s + HOUR;
    got.tick(s);
    want.put(
        want.approval(0, 1),
        &[(STATE, DECLINED), (SETTLED_S, second(s))],
    );
    want.put(
        want.approval(0, 0),
        &[
            (FLAGS, NO_APPROVAL),
            (POSTED, 1_000),
            (SETTLED_S, second(s)),
        ],
    );
    want.put(
        want.ledger(0),
        &[
            (POSTED_BALANCE, 1_000),
            (CYCLE_PURCHASES, 1_000),
            (CYCLE_PURCHASE_COUNT, 1),
        ],
    );
    want.finish(s, 0);
    assert_table(&got, &want, "a window later");

    // Eight days on, a term of seven days is over, and there is no hold to end.
    let mut want = got.clone();
    let s = (JAN_1 + 9) * DAY + 10 * HOUR;
    got.tick(s);
    want.finish(s, 8);
    assert_table(&got, &want, "after the term");
}
