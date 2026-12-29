// lane: v4-oracle
//! Rules version 4 at a TICK: when a hold ends, what that changes, and the clearing that comes after it
//! (`approval-life-design.md` §5), on hand-built tables with the helpers of the tests of version 1. The
//! worked examples run as whole streams in `tests/approval_life.rs`.

use super::*;

const EXPIRED: i128 = 4;
const AFTER_END: i128 = 4;

// LEDGER
const PAYMENTS_WINDOW: Field = u(32, 6);
const CYCLE_PAYMENTS: Field = i(48);
const PAST_DUE: Field = u(56, 1);
// STATEMENT
const MINIMUM_DUE: Field = u(44, 4);

/// Seconds of a day and of the usual term.
const DAY_S: i128 = 86_400;
const WEEK_S: i128 = 604_800;

fn version_4(accounts: u32, approvals: u32, hold_days: u32) -> Table {
    let mut t = january(accounts, approvals);
    t.params.rules_version = 4;
    t.params.hold_days = hold_days;
    t
}

/// The nanosecond at `second` of the day `n` of January.
fn jan(n: u64, second: u64) -> u64 {
    (JAN_1 + n - 1) * DAY + second * SECOND
}

/// The stored second of a timestamp.
fn stored(at: u64) -> i128 {
    i128::from((at - (JAN_1 - 1) * DAY) / SECOND)
}

/// Gives account `a` an approval that was confirmed at the stored second `settled_s`, with its hold.
fn held(t: &mut Table, a: u64, n: u64, amount: i128, settled_s: i128) {
    let (slot, auth, ledger) = (t.approval(a, n), t.auth(a), t.ledger(a));
    t.put(
        slot,
        &[
            (LEGS, 1),
            (REQUEST_AMOUNT, amount),
            (STATE, OPEN),
            (RESPONSE, 1),
            (HOLD, amount),
            (SETTLED_S, settled_s),
        ],
    );
    t.add(ledger, CONFIRMED_HOLDS, amount);
    let next = i128::from(n + 1).max(t.get(auth, WINDOW_NEXT));
    t.put(auth, &[(WINDOW_BASE, next), (WINDOW_NEXT, next)]);
}

/// On an EXPECTED table: what an expiry at the stored second `now` leaves of an approval that `held`
/// made.
fn ended(t: &mut Table, a: u64, n: u64, now: i128) {
    let (slot, ledger) = (t.approval(a, n), t.ledger(a));
    let hold = t.get(slot, HOLD);
    t.add(ledger, CONFIRMED_HOLDS, -hold);
    t.put(slot, &[(STATE, EXPIRED), (HOLD, 0), (SETTLED_S, now)]);
}

/// On an EXPECTED table: what posting `amount` adds to the ledger, apart from the holds.
fn purchase(t: &mut Table, a: u64, amount: i128) {
    let ledger = t.ledger(a);
    t.add(ledger, POSTED_BALANCE, amount);
    t.add(ledger, CYCLE_PURCHASES, amount);
    t.add(ledger, CYCLE_PURCHASE_COUNT, 1);
}

// ---------------------------------------------------------------------------------------------
// When
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-013
// @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-016, NC-GYM-CARD-RULES-LIFE-017
// @spec NC-GYM-CARD-RULES-LIFE-020
#[test]
fn a_hold_ends_at_the_first_step_that_stands_at_the_end_of_its_term_or_later_and_closes_a_day() {
    let nine = jan(9, 0);
    let noon = 12 * 3_600;
    // Label; last step; this step; days it closes; term in days; age of the hold in stored seconds;
    // whether it ends.
    type Case = (&'static str, u64, u64, i128, u32, i128, bool);
    let cases: &[Case] = &[
        ("a second short", nine - HOUR, nine, 1, 7, WEEK_S - 1, false),
        ("to the second", nine - HOUR, nine, 1, 7, WEEK_S, true),
        ("a second over", nine - HOUR, nine, 1, 7, WEEK_S + 1, true),
        ("confirmed now", nine - HOUR, nine, 1, 7, 0, false),
        (
            "one nanosecond of a day",
            nine - 1,
            nine,
            1,
            7,
            WEEK_S,
            true,
        ),
        (
            "at noon, ended at noon",
            jan(8, 0),
            jan(9, noon),
            1,
            7,
            WEEK_S,
            true,
        ),
        (
            "at noon, a second short",
            jan(8, 0),
            jan(9, noon),
            1,
            7,
            WEEK_S - 1,
            false,
        ),
        // The day that this step closes ended before the term did.
        (
            "at noon, ended at ten",
            jan(8, 23 * 3_600),
            jan(9, noon),
            1,
            7,
            WEEK_S + 7_200,
            true,
        ),
        ("no day closes", nine, jan(9, 3_600), 0, 7, WEEK_S, false),
        (
            "no day closes, long over",
            nine,
            jan(9, 86_399),
            0,
            7,
            WEEK_S + DAY_S - 1,
            false,
        ),
        (
            "no day closes, one of a day",
            jan(9, 1),
            jan(9, 2),
            0,
            1,
            2 * DAY_S,
            false,
        ),
        ("several days", jan(3, 5), jan(9, 5), 6, 7, WEEK_S, true),
        (
            "several days, not over",
            jan(3, 5),
            jan(9, 5),
            6,
            7,
            WEEK_S - 1,
            false,
        ),
        (
            "the first step, a day late",
            0,
            jan(2, 0),
            1,
            1,
            DAY_S,
            true,
        ),
        ("the first step", 0, jan(1, 0), 0, 1, DAY_S, false),
        (
            "the first step, within the first day",
            0,
            jan(1, 86_399),
            0,
            1,
            DAY_S,
            false,
        ),
        ("one day", nine - HOUR, nine, 1, 1, DAY_S, true),
        (
            "one day, not over",
            nine - HOUR,
            nine,
            1,
            1,
            DAY_S - 1,
            false,
        ),
        ("eight days", nine - HOUR, nine, 1, 8, 8 * DAY_S, true),
        (
            "eight days, not over",
            nine - HOUR,
            nine,
            1,
            8,
            WEEK_S,
            false,
        ),
        (
            "the longest term",
            nine - HOUR,
            nine,
            1,
            3_660,
            9 * DAY_S,
            false,
        ),
        // Stored seconds are truncated: 0.9 s after midnight is midnight.
        (
            "a part of a second",
            nine - HOUR,
            nine + 900_000_000,
            1,
            7,
            WEEK_S,
            true,
        ),
        (
            "a second and a part short",
            nine - HOUR,
            nine + 900_000_000,
            1,
            7,
            WEEK_S - 1,
            false,
        ),
        (
            "the end of the range",
            jan(31, 86_399),
            jan(32, 0),
            1,
            7,
            WEEK_S,
            true,
        ),
    ];
    for &(label, last, s, closed, hold_days, age, ends) in cases {
        let mut got = version_4(2, 2, hold_days);
        got.set(0, LAST_SETTLE_NS, last.into());
        got.open_account(0, 28, 50_000);
        // The cycle day is the 28th, which no case closes.
        held(&mut got, 0, 0, 30_000, stored(s) - age);
        let mut want = got.clone();
        if ends {
            ended(&mut want, 0, 0, stored(s));
        }
        got.tick(s);
        want.finish(s, closed);
        assert_table(&got, &want, label);
        let left = if ends { 50_000 } else { 20_000 };
        assert_eq!(
            got.get(1, OPEN_TO_BUY),
            left,
            "{label}: the released credit"
        );
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-017
#[test]
fn a_hold_from_after_the_step_does_not_end() {
    // No stream leads here. The difference is exact, so it is negative and not a great number.
    let s = jan(9, 0);
    for settled_s in [stored(s) + 1, stored(s) + WEEK_S, u32::MAX.into()] {
        let mut got = version_4(1, 1, 1);
        got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
        held(&mut got, 0, 0, 700, settled_s);
        let mut want = got.clone();
        got.tick(s);
        want.finish(s, 1);
        assert_table(&got, &want, "from after the step");
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn the_longest_term_ends_to_the_second_in_the_longest_range() {
    // 3,660 days are 316,224,000 seconds. No request of the range is confirmed early enough for a step
    // to stand a second later.
    let end = (JAN_1 + 3_660) * DAY;
    for (settled_s, ends) in [(DAY_S, true), (DAY_S + 1, false)] {
        let mut got = Table::new(1, 1, JAN_1, 3_660);
        got.params.rules_version = 4;
        got.params.hold_days = 3_660;
        got.set(0, LAST_SETTLE_NS, (end - HOUR).into());
        held(&mut got, 0, 0, 30_000, settled_s);
        let mut want = got.clone();
        if ends {
            ended(&mut want, 0, 0, 316_310_400);
        }
        got.tick(end);
        want.finish(end, 1);
        assert_table(&got, &want, "ten years");
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-018
#[test]
fn a_step_that_confirms_an_approval_does_not_end_it_however_many_days_it_closes() {
    // The first step of the run comes on the last day, a month after the request, with a term of a day.
    let s = jan(31, 43_200);
    // The account is not open, which settlement does not ask, so no statement is cut.
    let mut got = version_4(1, 2, 1);
    got.put(
        got.auth(0),
        &[(WINDOW_NEXT, 1), (DECISION_LOG, 1), (HOLDS_WINDOW, 30_000)],
    );
    let slot = got.approval(0, 0);
    got.put(
        slot,
        &[(LEGS, 1), (REQUEST_AMOUNT, 30_000), (REQUEST_S, 60)],
    );
    let mut want = got.clone();
    got.tick(s);
    want.put(
        slot,
        &[
            (STATE, OPEN),
            (RESPONSE, 1),
            (HOLD, 30_000),
            (SETTLED_S, stored(s)),
        ],
    );
    want.set(want.ledger(0), CONFIRMED_HOLDS, 30_000);
    want.finish(s, 30);
    assert_table(&got, &want, "confirmed");
    // The next midnight is half a day later.
    let mut want = got.clone();
    got.tick(jan(32, 0));
    want.finish(jan(32, 0), 1);
    assert_table(&got, &want, "half a day later");
}

// ---------------------------------------------------------------------------------------------
// Which
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-013
// @spec NC-GYM-CARD-RULES-LIFE-017, NC-GYM-CARD-RULES-LIFE-020
#[test]
fn a_step_ends_every_hold_that_is_over_whatever_its_place_and_leaves_the_others() {
    let s = jan(20, 0);
    let now = stored(s);
    let over = now - WEEK_S;
    // Every choice of six holds, on the middle one of three accounts.
    for choice in 0..64_u64 {
        let mut got = version_4(3, 6, 7);
        got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
        for a in 0..3 {
            got.open_account(a, 5, 1_000_000);
            for n in 0..6 {
                let ends = a == 1 && choice >> n & 1 == 1;
                let settled_s = if ends {
                    over - i128::from(n)
                } else {
                    over + 1 + i128::from(n)
                };
                let amount = 1_000 * i128::from(a + 1) + i128::from(1_u64 << n);
                held(&mut got, a, n, amount, settled_s);
            }
        }
        let mut want = got.clone();
        got.tick(s);
        for n in (0..6).filter(|n| choice >> n & 1 == 1) {
            ended(&mut want, 1, n, now);
        }
        want.finish(s, 1);
        assert_table(&got, &want, &format!("choice {choice:06b}"));
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-010, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-013
#[test]
fn an_expiry_releases_the_hold_of_the_slot_and_not_the_request_amount() {
    // Only a hand-built table reaches this: the confirm rule sets the hold to the request amount, and
    // no rule changes either of them while the approval is open.
    let s = jan(20, 0);
    let request_amount = 30_000;
    for hold in [0, 1, 12_345, 29_999, 30_001, MAX_AMOUNT] {
        let mut got = version_4(1, 2, 7);
        got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
        got.open_account(0, 5, 50_000);
        held(&mut got, 0, 0, hold, 100_000);
        held(&mut got, 0, 1, 700, stored(s) - 5); // stays
        let slot = got.approval(0, 0);
        got.set(slot, REQUEST_AMOUNT, request_amount);
        let mut want = got.clone();
        got.tick(s);
        want.put(slot, &[(STATE, EXPIRED), (HOLD, 0), (SETTLED_S, stored(s))]);
        want.set(want.ledger(0), CONFIRMED_HOLDS, 700);
        want.finish(s, 1);
        assert_table(&got, &want, &format!("a hold of {hold} cents"));
        assert_eq!(got.get(1, OPEN_TO_BUY), 50_000 - 700);
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-019, NC-GYM-CARD-RULES-LIFE-015, NC-GYM-CARD-RULES-LIFE-025
#[test]
fn only_an_open_approval_ends_and_every_other_state_keeps_its_bytes() {
    let s = jan(20, 0);
    // legs, response, state, flags, posted: approvals as streams leave them, all settled long ago or
    // never.
    let cases: [(&str, i128, i128, i128, i128, i128, i128); 8] = [
        ("nothing yet", 0, 0, PENDING, 0, 0, 0),
        ("no record leg", 0, 1, PENDING, 0, 0, 0),
        ("no decision", 1, 0, PENDING, 0, 0, 0),
        ("cleared", 3, 1, CLEARED, 0, 400, 100_000),
        ("cleared alone", 2, 0, CLEARED, NO_APPROVAL, 400, 100_000),
        ("declined", 1, 2, DECLINED, 0, 0, 100_000),
        (
            "declined and cleared",
            3,
            2,
            DECLINED,
            NO_APPROVAL,
            400,
            100_000,
        ),
        ("expired", 1, 1, EXPIRED, 0, 0, 100_000),
    ];
    for (label, legs, response, state, flags, posted, settled_s) in cases {
        let mut got = version_4(1, 1, 1);
        got.set(0, LAST_SETTLE_NS, (s - DAY).into());
        got.open_account(0, 5, 50_000);
        got.put(got.auth(0), &[(WINDOW_BASE, 1), (WINDOW_NEXT, 1)]);
        got.put(
            got.approval(0, 0),
            &[
                (LEGS, legs),
                (REQUEST_AMOUNT, 500),
                (CLEARING_AMOUNT, posted),
                (STATE, state),
                (RESPONSE, response),
                (FLAGS, flags),
                (POSTED, posted),
                (SETTLED_S, settled_s),
            ],
        );
        got.set(got.ledger(0), POSTED_BALANCE, posted);
        let mut want = got.clone();
        got.tick(s);
        want.finish(s, 1);
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-010, NC-GYM-CARD-RULES-LIFE-019
#[test]
fn a_clearing_in_the_window_of_the_expiring_step_is_in_time_and_releases_the_hold_once() {
    let s = jan(20, 0);
    for (amount, flags) in [(1, 0), (30_000, 0), (30_001, OVER_CLEARED)] {
        let mut got = version_4(1, 2, 7);
        got.set(0, LAST_SETTLE_NS, (s - DAY).into());
        got.open_account(0, 5, 50_000);
        held(&mut got, 0, 0, 30_000, 90_000);
        held(&mut got, 0, 1, 200, 90_000);
        got.clearing(0, 0, amount);
        let mut want = got.clone();
        got.tick(s);
        ended(&mut want, 0, 0, stored(s));
        want.put(
            want.approval(0, 0),
            &[(STATE, CLEARED), (FLAGS, flags), (POSTED, amount)],
        );
        purchase(&mut want, 0, amount);
        ended(&mut want, 0, 1, stored(s));
        want.finish(s, 1);
        assert_table(&got, &want, &format!("{amount} cents"));
    }
}

// ---------------------------------------------------------------------------------------------
// The clearing after the expiry
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-022, NC-GYM-CARD-RULES-LIFE-023
// @spec NC-GYM-CARD-RULES-LIFE-024, NC-GYM-CARD-RULES-LIFE-008
#[test]
fn a_late_clearing_is_posted_in_full_marked_and_counted_and_the_approval_stays_expired() {
    for (label, last, s, closed) in [
        ("within a day", jan(9, 0), jan(9, 3_600), 0),
        ("at a day's end", jan(9, 3_600), jan(10, 0), 1),
        ("days later", jan(9, 0), jan(20, 7), 11),
    ] {
        for (amount, flags) in [
            (1, AFTER_END),
            (29_999, AFTER_END),
            (30_000, AFTER_END),
            (30_001, AFTER_END + OVER_CLEARED),
            (50_001, AFTER_END + OVER_CLEARED), // above the limit
            (MAX_AMOUNT, AFTER_END + OVER_CLEARED),
        ] {
            let mut got = version_4(2, 3, 7);
            got.set(0, LAST_SETTLE_NS, last.into());
            got.open_account(0, 5, 50_000);
            // A hold that is not over beside it, so that a hold released twice shows.
            held(&mut got, 0, 0, 30_000, 100_000);
            held(&mut got, 0, 1, 700, stored(s) - 5);
            ended(&mut got, 0, 0, stored(jan(9, 0)));
            got.clearing(0, 0, amount);
            let mut want = got.clone();
            got.tick(s);
            want.put(
                want.approval(0, 0),
                &[(FLAGS, flags), (POSTED, amount), (SETTLED_S, stored(s))],
            );
            purchase(&mut want, 0, amount);
            want.finish(s, closed);
            assert_table(&got, &want, &format!("{label}, {amount} cents"));
            assert_eq!(got.get(1, OPEN_TO_BUY), 50_000 - 700 - amount);

            // It is posted once, and nothing ends it again.
            let next = s + DAY;
            let mut want = got.clone();
            got.tick(next);
            want.finish(next, 1);
            assert_table(
                &got,
                &want,
                &format!("{label}, {amount} cents, a day later"),
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The place of the rule in the step
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-015, NC-GYM-CARD-RULES-LIFE-020
#[test]
fn the_expiry_stands_beside_the_payments_the_late_fee_and_the_cycle_close_of_its_step() {
    // The step closes 24 January: it is the due day of the last statement and, which no stream
    // produces, the cycle day as well.
    let s = jan(25, 0);
    let mut got = Table::new(1, 3, JAN_1, 60);
    got.params.rules_version = 4;
    got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
    got.open_account(0, 24, 100_000);
    let (ledger, first, second) = (got.ledger(0), got.statement(0, 0), got.statement(0, 1));
    got.put(
        ledger,
        &[
            (POSTED_BALANCE, 40_000),
            (CYCLES_CLOSED, 1),
            (PAYMENTS_WINDOW, 1_000),
        ],
    );
    got.put(
        first,
        &[
            (NEW_BALANCE, 40_000),
            (DUE_DAY, (JAN_1 + 23).into()),
            (MINIMUM_DUE, 2_500),
            (CUT, 1),
        ],
    );
    held(&mut got, 0, 0, 30_000, 100_000); // ends
    held(&mut got, 0, 1, 20_000, 100_000); // ended before, cleared now
    ended(&mut got, 0, 1, stored(jan(10, 0)));
    got.clearing(0, 1, 20_000);
    held(&mut got, 0, 2, 5_000, stored(s) - 60); // stays
    let mut want = got.clone();
    got.tick(s);
    ended(&mut want, 0, 0, stored(s));
    want.put(
        want.approval(0, 1),
        &[(FLAGS, AFTER_END), (POSTED, 20_000), (SETTLED_S, stored(s))],
    );
    // 40,000 and 20,000 of the late clearing, less 1,000 paid, and a fee of 3,000 capped at 2,500.
    want.put(
        ledger,
        &[
            (POSTED_BALANCE, 61_500),
            (CYCLES_CLOSED, 2),
            (PAYMENTS_WINDOW, 0),
            (CYCLE_PAYMENTS, 0),
            (PAST_DUE, 0),
        ],
    );
    want.put(
        second,
        &[
            (PREVIOUS_BALANCE, 40_000),
            (PURCHASES, 20_000),
            (NEW_BALANCE, 61_500),
            (CLOSING_DAY, (JAN_1 + 23).into()),
            (CUT_DAY, (JAN_1 + 24).into()),
            (DUE_DAY, date(2028, 2, 19).into()),
            (PURCHASE_COUNT, 1),
            (CYCLE_INDEX, 1),
            (CUT, 1),
            (u(41, 1), 1),
            (u(42, 2), 2_500),
            (MINIMUM_DUE, 615 + 2_500),
            (i(48), 1_000),
        ],
    );
    want.finish(s, 1);
    assert_table(&got, &want, "all in one step");
    assert_eq!(got.get(1, OPEN_TO_BUY), 100_000 - 61_500 - 5_000);
}

// ---------------------------------------------------------------------------------------------
// What does not change
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-LIFE-025
#[test]
fn a_response_that_arrives_alone_leaves_settled_s() {
    // Decided now, approved or declined: one approval without its record leg, one posted before.
    let s = jan(9, 0);
    for code in [1, 2] {
        let mut got = version_4(1, 2, 1);
        got.set(0, LAST_SETTLE_NS, (s - DAY).into());
        got.open_account(0, 5, 50_000);
        let log = log_of(&[code, code]);
        got.put(got.auth(0), &[(WINDOW_NEXT, 2), (DECISION_LOG, log)]);
        got.set(got.approval(0, 0), SETTLED_S, 77);
        got.put(
            got.approval(0, 1),
            &[
                (LEGS, 3),
                (REQUEST_AMOUNT, 500),
                (CLEARING_AMOUNT, 500),
                (STATE, CLEARED),
                (FLAGS, NO_APPROVAL),
                (POSTED, 500),
                (SETTLED_S, 100_000),
            ],
        );
        // Both holds of the window, so that no break is counted.
        let recorded = if code == 1 { 500 } else { 0 };
        got.set(got.auth(0), HOLDS_WINDOW, recorded);
        let mut want = got.clone();
        got.tick(s);
        for n in 0..2 {
            want.set(want.approval(0, n), RESPONSE, code.into());
        }
        want.finish(s, 1);
        assert_table(&got, &want, &format!("code {code}"));
    }
}

/// Fills the bytes that no rule of version 4 names with a pattern.
fn mark_reserved(t: &mut Table) {
    for slot in 0..(t.bytes.len() / 64) as u64 {
        let reserved: Vec<usize> = match t.kind(slot).split('(').next().unwrap() {
            "WORLD" => (32..64).collect(),
            "AUTH" => (6..8).chain(32..64).collect(),
            "LEDGER" => (28..32).chain(40..48).chain(57..58).chain(60..64).collect(),
            "STATEMENT" => (56..64).collect(),
            _ => (1..2).chain(24..48).chain(51..52).collect(),
        };
        for b in reserved {
            t.bytes[64 * slot as usize + b] = 0x80 | (b as u8) ^ (slot as u8 & 0x3F);
        }
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-057, NC-GYM-CARD-RULES-LIFE-015, NC-GYM-CARD-RULES-LIFE-026
#[test]
fn a_step_of_version_4_writes_no_byte_that_no_rule_names() {
    let s = jan(9, 0);
    let mut before = version_4(3, 3, 7);
    before.set(0, LAST_SETTLE_NS, (s - HOUR).into());
    for a in 0..3 {
        before.open_account(a, 5, 50_000);
    }
    // Account 0 has an expiry and a late clearing. Account 1 has a hold that is not over, a purchase
    // and an expired approval. Account 2 has nothing.
    held(&mut before, 0, 0, 30_000, 100_000);
    held(&mut before, 0, 1, 400, 90_000);
    ended(&mut before, 0, 1, stored(jan(8, 0)));
    before.clearing(0, 1, 400);
    held(&mut before, 1, 0, 9_000, stored(s) - WEEK_S + 1);
    held(&mut before, 1, 1, 300, 90_000);
    ended(&mut before, 1, 1, stored(jan(8, 0)));
    for a in 0..3 {
        let fields = [
            (POSTED_BALANCE, 1_234),
            (CYCLE_PURCHASES, 1_234),
            (CYCLE_PURCHASE_COUNT, 3),
            (PAST_DUE, 1),
            (u(58, 2), 0x1234),
            (u(38, 2), 0xABCD),
            // Owed payment numbers stand above the 43 bits of the window.
            (PAYMENTS_WINDOW, 0b10101 << 43),
        ];
        before.put(before.ledger(a), &fields);
    }
    mark_reserved(&mut before);
    let mut got = before.clone();
    got.tick(s);
    let mut want = before.clone();
    ended(&mut want, 0, 0, stored(s));
    want.put(
        want.approval(0, 1),
        &[(FLAGS, AFTER_END), (POSTED, 400), (SETTLED_S, stored(s))],
    );
    purchase(&mut want, 0, 400);
    want.finish(s, 1);
    assert_table(&got, &want, "beside the pattern");
    for a in [1, 2] {
        let ledger = before.ledger(a);
        let changed = before.differences(&got);
        assert!(changed.iter().all(|&(slot, _)| slot != ledger), "{a}");
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-005
#[test]
fn below_version_4_no_hold_ends_whatever_the_term_says() {
    let s = jan(20, 0);
    for rules_version in [1, 2, 3] {
        for hold_days in [0, 1, 7, 3_661, u32::MAX] {
            let mut got = version_4(1, 2, hold_days);
            got.params.rules_version = rules_version;
            got.set(0, LAST_SETTLE_NS, (s - DAY).into());
            got.open_account(0, 5, 50_000);
            held(&mut got, 0, 0, 30_000, 86_400);
            held(&mut got, 0, 1, 700, 86_400);
            got.clearing(0, 1, 700);
            let mut want = got.clone();
            got.tick(s);
            ended(&mut want, 0, 1, stored(s));
            want.put(want.approval(0, 1), &[(STATE, CLEARED), (POSTED, 700)]);
            purchase(&mut want, 0, 700);
            want.finish(s, 1);
            let label = format!("version {rules_version}, {hold_days} days");
            assert_table(&got, &want, &label);
        }
    }
}
