// lane: settle
//! Settlement at rules version 2 (`rules-design.md` §6.5): the credit of payments, the minimum payment, the due
//! test and the past-due mark, with the harness of `settle.rs`. At version 2 a table starts with a statement cut
//! by an earlier step where a test needs one; `Run::cut` writes it as settlement would.
//!
//! `SETTLE` and `STMT` ids are `NC-GYM-CARD-RULES`, `TICK` ids are `NC-GYM-CARD-ENGINE`.

use super::*;

const LIMIT: u32 = 50_000;

/// The minimum payment of `rules-design.md` §6.5. The table of STMT-039 below holds it to literal values.
fn minimum(balance: i128) -> i128 {
    if balance <= 0 {
        0
    } else {
        (balance / 100).max(2_500).min(balance).min(99_999_999)
    }
}

impl Run {
    /// The same table in a run that follows rules version `version`.
    pub(super) fn at_version(mut self, version: u32) -> Run {
        let params = RunParams { rules_version: version, ..*self.constants.params() };
        self.constants = RunConstants::new(&params).expect("accepted parameters");
        self
    }
    /// `accounts` accounts, January and February 2028, two statements and four approvals each, at version 2.
    fn paying(accounts: u32) -> Run {
        Run::new(accounts, JAN_1, 60, 4).at_version(2)
    }
    /// The same table and constants a second time.
    pub(super) fn copy(&self) -> Run {
        let r = Run { table: StateTable::new(self.table.slot_count()), ..*self };
        r.load(&self.bytes());
        r
    }
    /// The last effective TICK before the test.
    fn settled_at(&self, timestamp_ns: u64) {
        self.set(WORLD, "last_settle_ns", timestamp_ns);
    }
    /// What an accepted `PAYMENT` leaves (§5.6).
    fn pay(&self, a: u32, number: u32, amount: u64) {
        let l = self.ledger(a);
        if number as i128 >= self.get(l, "payment_next") {
            self.set(l, "payments_window", self.get(l, "payments_window") + amount as i128);
            self.set(l, "payment_next", number as i128 + 1);
        }
    }
    /// An account that owes `balance` since an earlier step cut its statement `c` over it.
    fn cut(&self, a: u32, c: u32, balance: i64, minimum_due: u32, due_day: u32) {
        let (t, l, s) = (self.statement(a, c), self.ledger(a), self.auth(a));
        self.set_all(&[(t, "status", 1), (t, "cycle_index", c.into()), (t, "new_balance", balance.into())]);
        self.set_all(&[(t, "minimum_due", minimum_due.into()), (t, "due_day", due_day.into())]);
        self.set_all(&[(l, "cycles_closed", (c + 1).into()), (l, "posted_balance", balance.into())]);
        let left = self.get(s, "credit_limit") - balance as i128 - self.get(l, "confirmed_holds");
        self.set(s, "open_to_buy", left);
    }
}

// ---------------------------------------------------------------------------------------------------------
// The credit
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-060, NC-GYM-CARD-RULES-SETTLE-061, NC-GYM-CARD-RULES-SETTLE-062, NC-GYM-CARD-RULES-SETTLE-063, NC-GYM-CARD-RULES-SETTLE-066
#[test]
fn a_step_credits_the_payments_of_its_window_once_and_a_credit_balance_raises_the_open_to_buy_above_the_limit() {
    // Balance, credits of the cycle so far, hold, the window's payments; then balance and open-to-buy.
    for (owed, credited, hold, paid, balance, left) in [
        (30_000, 0, 0, 10_000, 20_000, 30_000),
        (30_000, 500, 20_000, 10_000, 20_000, 10_000),
        (10_000, 7, 0, 10_000, 0, 50_000),
        (100, 7, 0, 10_000, -9_900, 59_900),
        (100, 0, 20_000, 10_000, -9_900, 39_900),
        (-50, 90, 0, 1, -51, 50_051),
        (0, 0, 0, 99_999_999, -99_999_999, 100_049_999),
    ] {
        let r = Run::paying(2);
        r.open(1, LIMIT, 9);
        if hold > 0 {
            r.hold(1, 0, hold);
        }
        let (l, s) = (r.ledger(1), r.auth(1));
        r.set_all(&[(l, "posted_balance", owed), (l, "cycle_payments", credited)]);
        r.set(s, "open_to_buy", LIMIT as i128 - owed - hold as i128);
        // Number 7: `payment_next` 8 outlives the step.
        r.pay(1, 7, paid);
        r.settles(
            at(JAN_1, 5),
            &[
                (l, "posted_balance", balance),
                (l, "cycle_payments", credited + paid as i128),
                (l, "payments_window", 0),
                (s, "open_to_buy", left),
            ],
        );
        assert_eq!(r.get(l, "payment_next"), 8);
        r.settles(at(JAN_1, 6), &[]);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-064
#[test]
fn a_payment_is_credited_whatever_the_status_the_balance_and_the_number_of_statements() {
    for status in [0, 1, 2, 255] {
        for owed in [-700, 0, 1, 90_000] {
            for cut in [0, 1, 2] {
                let r = Run::paying(2);
                let (l, s) = (r.ledger(0), r.auth(0));
                r.set_all(&[(s, "status", status), (s, "cycle_day", 9), (l, "posted_balance", owed), (l, "cycles_closed", cut)]);
                r.pay(0, 0, 400);
                r.settles(
                    at(JAN_1, 5),
                    &[
                        (l, "posted_balance", owed - 400),
                        (l, "cycle_payments", 400),
                        (l, "payments_window", 0),
                        (s, "open_to_buy", 400 - owed),
                    ],
                );
            }
        }
    }
}

/// The table is loaded, as at a restore, so no record of this process has addressed the slots.
// @spec NC-GYM-CARD-ENGINE-TICK-020, NC-GYM-CARD-ENGINE-TICK-021, NC-GYM-CARD-RULES-SETTLE-060, NC-GYM-CARD-RULES-SETTLE-061, NC-GYM-CARD-RULES-SETTLE-062
#[test]
fn every_account_of_a_loaded_table_is_credited_with_all_48_bits_of_its_payments() {
    let written = Run::paying(5);
    let sums: [u64; 5] = [4_299_999_957, 1 << 32, 1, (1 << 48) - 1, 0];
    for (a, &sum) in (0..).zip(&sums) {
        // The neighbour of the six bytes is full: neither its bits nor a carry may cross.
        written.set_all(&[(written.ledger(a), "payments_window", sum.into()), (written.ledger(a), "payment_next", 65_535)]);
    }
    let r = Run::paying(5);
    r.load(&written.bytes());
    let mut changes = Vec::new();
    for (a, &sum) in (0..).zip(&sums) {
        let (l, sum) = (r.ledger(a), i128::from(sum));
        changes.extend([(l, "posted_balance", -sum), (l, "cycle_payments", sum), (l, "payments_window", 0), (r.auth(a), "open_to_buy", sum)]);
    }
    r.settles(at(JAN_1, 1), &changes);
}

/// The last of the 65,535 payments an account can make, each of the greatest amount, with nothing ever bought.
// @spec NC-GYM-CARD-RULES-WIRE-023, NC-GYM-CARD-RULES-WIRE-126
#[test]
fn the_credit_of_the_last_payment_an_account_can_make_reaches_the_bounds_of_balance_and_credits_exactly() {
    let r = Run::paying(2);
    let (l, before, bound) = (r.ledger(1), 6_553_399_934_466, 6_553_499_934_465);
    assert_eq!([before, bound], [65_534 * 99_999_999, 65_535 * 99_999_999]);
    r.open(1, LIMIT, 9);
    r.set_all(&[(l, "posted_balance", -before), (l, "cycle_payments", before), (l, "payment_next", 65_534)]);
    r.pay(1, 65_534, 99_999_999);
    r.settles(
        at(JAN_1, 1),
        &[
            (l, "posted_balance", -bound),
            (l, "cycle_payments", bound),
            (l, "payments_window", 0),
            (r.auth(1), "open_to_buy", LIMIT as i128 + bound),
        ],
    );
    assert_eq!(r.get(l, "payment_next"), 65_535);
}

// @spec NC-GYM-CARD-ENGINE-TICK-016
#[test]
fn the_credited_sums_wrap_at_the_width_of_their_fields() {
    let r = Run::paying(2);
    let (l, max, min) = (r.ledger(0), i64::MAX as i128, i64::MIN as i128);
    r.set_all(&[(l, "posted_balance", min + 2), (l, "cycle_payments", max), (l, "payments_window", 5)]);
    r.settles(
        at(JAN_1, 1),
        &[
            (l, "posted_balance", max - 2),
            (l, "cycle_payments", min + 4),
            (l, "payments_window", 0),
            (r.auth(0), "open_to_buy", min + 3),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-ENGINE-TICK-001, NC-GYM-CARD-RULES-STMT-036, NC-GYM-CARD-RULES-STMT-038, NC-GYM-CARD-RULES-STMT-048
#[test]
fn one_midnight_step_posts_credits_tests_the_due_day_cuts_the_statement_and_then_derives_the_open_to_buy() {
    let r = Run::paying(3);
    let feb = |day| date(2028, 2, day);
    r.settled_at(at(feb(1), 23));
    // Account 0 closes its cycle on 1 February. Due since 24 January and marked.
    r.open(0, LIMIT, 1);
    r.cut(0, 0, 30_000, 2_500, date(2028, 1, 24));
    r.set_all(&[(r.ledger(0), "posted_balance", 29_000), (r.ledger(0), "cycle_payments", 1_000), (r.ledger(0), "past_due", 1)]);
    r.clear(0, 0, 8_000);
    r.pay(0, 0, 34_501);
    // Accounts 1 and 2 are due on 1 February; the window brings one the whole minimum, the other a cent less.
    for (a, paid) in [(1, 2_500), (2, 2_499)] {
        r.open(a, LIMIT, 6);
        r.cut(a, 0, 9_000, 2_500, feb(1));
        r.pay(a, 0, paid);
    }
    let (l, t, s) = (r.ledger(0), r.statement(0, 1), r.approval(0, 0));
    r.settles(
        at(feb(2), 0),
        &[
            (WORLD, "days_closed", 1),
            (r.auth(0), "open_to_buy", 47_501),
            (l, "posted_balance", 2_499),
            (l, "cycles_closed", 2),
            (l, "payments_window", 0),
            (l, "cycle_payments", 0),
            (l, "past_due", 0),
            (t, "previous_balance", 30_000),
            (t, "purchases", 8_000),
            (t, "purchase_count", 1),
            (t, "payments", 35_501),
            (t, "new_balance", 2_499),
            (t, "minimum_due", 2_499),
            (t, "flags", 1),
            (t, "closing_day", 21_215),
            (t, "cut_day", 21_216),
            (t, "due_day", 21_238),
            (t, "cycle_index", 1),
            (t, "status", 1),
            (s, "state", 2),
            (s, "flags", 1),
            (s, "posted", 8_000),
            (s, "settled_s", 33 * 86_400),
            (r.auth(1), "open_to_buy", 43_500),
            (r.ledger(1), "posted_balance", 6_500),
            (r.ledger(1), "cycle_payments", 2_500),
            (r.ledger(1), "payments_window", 0),
            (r.auth(2), "open_to_buy", 43_499),
            (r.ledger(2), "posted_balance", 6_501),
            (r.ledger(2), "cycle_payments", 2_499),
            (r.ledger(2), "payments_window", 0),
            (r.ledger(2), "past_due", 1),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-058, NC-GYM-CARD-RULES-STMT-047
#[test]
fn a_ledger_without_payments_postings_closes_and_due_day_keeps_every_byte() {
    // The step closes 5 to 7 January. The last statement was due before, falls due after, or was never cut.
    for (cut, due) in [(1, JAN_1 + 3), (1, JAN_1 + 7), (0, JAN_1 + 5)] {
        for mark in [0, 1] {
            let r = Run::paying(2);
            r.settled_at(at(JAN_1 + 4, 1));
            r.open(0, LIMIT, 20);
            r.cut(0, 0, 9_000, 2_500, due);
            let l = r.ledger(0);
            r.set_all(&[(l, "cycles_closed", cut), (l, "cycle_payments", 77), (l, "payment_next", 3), (l, "past_due", mark)]);
            r.set_all(&[(l, "cycle_purchases", 12), (l, "cycle_purchase_count", 2)]);
            r.settles(at(JAN_1 + 7, 0), &[(WORLD, "days_closed", 3)]);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------
// The statement
// ---------------------------------------------------------------------------------------------------------

/// Cuts the first statement over `balance` and returns the run after the step.
fn first_statement_over(balance: i64) -> Run {
    let r = Run::paying(1);
    r.open(0, LIMIT, 1);
    r.set(r.ledger(0), "posted_balance", balance);
    // What a statement slot never holds before its close: the close writes the field also when the minimum is 0.
    r.set(r.statement(0, 0), "minimum_due", 77);
    r.tick(at(JAN_1 + 1, 0));
    assert_eq!(r.get(r.statement(0, 0), "new_balance"), balance.into(), "the statement is cut");
    r
}

// @spec NC-GYM-CARD-RULES-STMT-038, NC-GYM-CARD-RULES-STMT-039
#[test]
fn the_minimum_payment_is_one_percent_but_at_least_2500_cents_and_at_most_the_balance_and_the_greatest_amount() {
    for (balance, due) in [
        (i64::MIN, 0),
        (-250_100, 0),
        (-1, 0),
        (0, 0),
        (1, 1),
        (99, 99),
        (2_499, 2_499),
        (2_500, 2_500),
        (2_501, 2_500),
        (249_999, 2_500),
        (250_000, 2_500),
        (250_099, 2_500),
        (250_100, 2_501),
        (250_199, 2_501),
        (250_200, 2_502),
        (1_000_000, 10_000),
        // Above 32 bits: 2^32 + 1, 2^32 × 100 and the bound of one payment.
        (4_294_967_297, 42_949_672),
        (9_999_999_899, 99_999_998),
        (9_999_999_900, 99_999_999),
        (9_999_999_999, 99_999_999),
        (10_000_000_000, 99_999_999),
        (429_496_729_600, 99_999_999),
        (i64::MAX, 99_999_999),
    ] {
        let r = first_statement_over(balance);
        assert_eq!(r.get(r.statement(0, 0), "minimum_due"), due, "minimum payment of {balance}");
        assert_eq!(minimum(balance.into()), due, "the tests' own minimum of {balance}");
    }
}

// @spec NC-GYM-CARD-RULES-STMT-036, NC-GYM-CARD-RULES-STMT-037, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041, NC-GYM-CARD-RULES-SETTLE-057, NC-GYM-CARD-ENGINE-TICK-018
#[test]
fn a_close_moves_the_credits_and_the_mark_from_the_ledger_onto_the_statement() {
    // Only the value 1 is the mark; no stream leaves another value but 0.
    for (mark, flags) in [(0, 0), (1, 1), (2, 0), (255, 0)] {
        for credited in [0, 1, 700_000, 1 << 40, -3] {
            let r = Run::paying(2);
            r.open(1, LIMIT, 1);
            let (l, t) = (r.ledger(1), r.statement(1, 0));
            r.set_all(&[(l, "posted_balance", 300_000), (l, "cycle_payments", credited), (l, "past_due", mark), (l, "payment_next", 4)]);
            // Every byte of the slot is set before: the named fields are overwritten, the reserved bytes are not.
            r.table.write_slot(t, &[0xEE; 64]);
            r.settles(
                at(JAN_1 + 1, 0),
                &[
                    (r.auth(1), "open_to_buy", -250_000),
                    (l, "cycles_closed", 1),
                    (l, "cycle_payments", 0),
                    (l, "past_due", 0),
                    (t, "previous_balance", 0),
                    (t, "purchases", 0),
                    (t, "purchase_count", 0),
                    (t, "new_balance", 300_000),
                    (t, "closing_day", 21_184),
                    (t, "cut_day", 21_185),
                    (t, "due_day", 21_207),
                    (t, "cycle_index", 0),
                    (t, "status", 1),
                    (t, "payments", credited),
                    (t, "minimum_due", 3_000),
                    (t, "flags", flags),
                ],
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-042, NC-GYM-CARD-RULES-STMT-043, NC-GYM-CARD-RULES-STMT-048, NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-041
#[test]
fn a_step_that_closes_a_due_day_and_two_cycles_puts_its_payments_and_the_mark_on_the_first_statement_alone() {
    // The payment arrives after the due day and after both closing days, and one step credits it.
    for (paid, flag) in [(2_499, 1), (2_500, 0)] {
        let r = Run::new(1, JAN_1, 91, 4).at_version(2);
        assert_eq!(r.statements, 3);
        r.settled_at(at(JAN_1 + 1, 0));
        r.open(0, LIMIT, 1);
        r.cut(0, 0, 30_000, 2_500, date(2028, 1, 24));
        r.clear(0, 0, 100);
        r.pay(0, 0, paid);
        let (l, s, day) = (r.ledger(0), r.approval(0, 0), date(2028, 3, 2));
        let balance = 30_100 - paid as i128;
        let mut changes = vec![
            (r.auth(0), "open_to_buy", 50_000 - balance),
            (l, "posted_balance", balance),
            (l, "cycles_closed", 3),
            (l, "payments_window", 0),
            (s, "state", 2),
            (s, "flags", 1),
            (s, "posted", 100),
            (s, "settled_s", 62 * 86_400),
        ];
        for (c, first) in [(1, true), (2, false)] {
            let t = r.statement(0, c);
            changes.extend([
                (t, "previous_balance", if first { 30_000 } else { balance }),
                (t, "purchases", if first { 100 } else { 0 }),
                (t, "purchase_count", first.into()),
                (t, "payments", if first { paid.into() } else { 0 }),
                (t, "flags", if first { flag } else { 0 }),
                (t, "new_balance", balance),
                (t, "minimum_due", 2_500),
                (t, "closing_day", date(2028, c + 1, 1).into()),
                (t, "cut_day", day.into()),
                (t, "due_day", date(2028, 3, 24).into()),
                (t, "cycle_index", c.into()),
                (t, "status", 1),
            ]);
        }
        r.settles(at(day, 0), &changes);
    }
}

// @spec NC-GYM-CARD-RULES-STMT-043, NC-GYM-CARD-RULES-STMT-044
#[test]
fn each_statement_carries_the_payments_credited_since_the_one_before_and_later_ones_stay_on_the_ledger() {
    let r = Run::paying(1);
    r.open(0, LIMIT, 10);
    r.set(r.ledger(0), "posted_balance", 90_000);
    let (l, first, second) = (r.ledger(0), r.statement(0, 0), r.statement(0, 1));
    // Day of 2028, amount; one step at 12:00 and one at the end of each day.
    let payments = [(3, 1_000), (3, 20), (10, 300), (11, 4_000), (40, 50_000), (42, 600_000), (59, 7_000_000)];
    let mut number = 0;
    for day in 1..=60 {
        for hour in [12, 24] {
            // The second payment of a day comes after its first step.
            for &(_, amount) in payments.iter().filter(|p| p.0 == day).skip((hour == 24) as usize).take(1) {
                r.pay(0, number, amount);
                number += 1;
            }
            r.tick(at(JAN_1 - 1 + day, hour));
        }
    }
    assert_eq!(number, 7);
    // Closing days are 10 January and 10 February, the 41st day.
    assert_eq!([r.get(first, "payments"), r.get(first, "new_balance")], [1_320, 88_680]);
    assert_eq!([r.get(second, "payments"), r.get(second, "new_balance")], [54_000, 34_680]);
    assert_eq!([r.get(l, "cycle_payments"), r.get(l, "posted_balance")], [7_600_000, 34_680 - 7_600_000]);
}

// ---------------------------------------------------------------------------------------------------------
// The due test
// ---------------------------------------------------------------------------------------------------------

/// The table before a step that closes `due`, the due day of the last statement of account 1, and no cycle.
fn due_table(due: u32, status: u8, cut: u32, minimum_due: u32) -> Run {
    let r = Run::paying(2);
    r.settled_at(at(due, 23));
    r.open(1, LIMIT, 28);
    r.set(r.auth(1), "status", status);
    r.cut(1, cut - 1, 9_000, minimum_due, due);
    r
}

// @spec NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-046, NC-GYM-CARD-RULES-STMT-048, NC-GYM-CARD-RULES-SETTLE-061, NC-GYM-CARD-ENGINE-TICK-023
#[test]
fn an_account_is_marked_exactly_when_the_credits_up_to_the_end_of_the_due_day_are_below_the_minimum() {
    let due = JAN_1 + 23;
    // Minimum, credits of earlier steps, payments of this window, whether the mark is set.
    for (minimum_due, credited, paid, fails) in [
        (2_500, 0, 0, true),
        (2_500, 2_499, 0, true),
        (2_500, 2_500, 0, false),
        (2_500, 2_501, 0, false),
        (2_500, 0, 2_499, true),
        (2_500, 0, 2_500, false),
        (2_500, 2_000, 499, true),
        (2_500, 2_000, 500, false),
        (0, 0, 0, false),
        (1, 0, 0, true),
        (1, 0, 1, false),
        (99_999_999, 99_999_998, 0, true),
        (99_999_999, 0, 99_999_999, false),
        // Cut to 32 bits these credits would read 0, 2,499 and 0.
        (2_500, 4_294_967_296, 0, false),
        (2_500, 4_294_967_296, 2_499, false),
        (2_500, 0, 4_294_967_296i64, false),
        // Tables of no stream: negative credits, and a minimum that is negative as an `i32`.
        (0, -1, 0, true),
        (2_500, -4_294_967_296, 0, true),
        (4_000_000_000, 3_999_999_999, 0, true),
        (4_000_000_000, 4_000_000_000, 0, false),
    ] {
        // The account need not be open, and the statement may be the last of the range.
        for (status, cut) in [(1, 1), (1, 2), (0, 1)] {
            for mark in [0, 1] {
                let r = due_table(due, status, cut, minimum_due);
                let (l, paid) = (r.ledger(1), i128::from(paid));
                r.set_all(&[(l, "cycle_payments", credited), (l, "payments_window", paid), (l, "past_due", mark)]);
                r.settles(
                    at(due + 1, 0),
                    &[
                        (l, "posted_balance", 9_000 - paid),
                        (l, "cycle_payments", credited + paid),
                        (l, "payments_window", 0),
                        // A test that is passed does not take an earlier mark away.
                        (l, "past_due", if fails { 1 } else { mark }),
                        (r.auth(1), "open_to_buy", 41_000 + paid),
                    ],
                );
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-047
#[test]
fn only_the_step_that_closes_the_due_day_tests_it() {
    let due = JAN_1 + 23;
    // Last step, this step, whether it closes the due day.
    for (last, now, closes) in [
        (at(due, 0), at(due + 1, 0), true),
        (at(due, 23), at(due + 1, 0), true),
        (at(due + 1, 0) - 1, at(due + 1, 0), true),
        (at(due, 23), at(due + 1, 7), true),
        (at(due - 9, 4), at(due + 3, 4), true),
        (0, at(due + 1, 0), true),
        (at(due, 5), at(due, 23), false),
        (at(due, 5), at(due + 1, 0) - 1, false),
        (at(due - 1, 0), at(due, 0), false),
        (at(due + 1, 0), at(due + 2, 0), false),
        (at(due + 1, 0), at(due + 1, 1), false),
        (at(due + 2, 3), at(due + 9, 0), false),
        (0, at(due, 23), false),
    ] {
        let r = due_table(due, 0, 1, 2_500);
        r.settled_at(last);
        let mark = [(r.ledger(1), "past_due", 1)];
        r.settles(now, if closes { &mark } else { &[] });
    }
}

// @spec NC-GYM-CARD-RULES-STMT-049, NC-GYM-CARD-RULES-STMT-052
#[test]
fn no_statement_but_the_last_is_tested_and_an_account_without_one_is_not() {
    let day = JAN_1 + 40;
    // Every statement slot of the table is due on the closed day with a minimum nobody paid, except the last ones.
    let table = |cut: [u32; 3]| {
        let r = Run::paying(3);
        r.settled_at(at(day, 0));
        for (a, &cut) in (0..).zip(&cut) {
            for c in 0..2 {
                r.cut(a, c, 0, 2_500, if c + 1 == cut { day + 9 } else { day });
            }
            r.set(r.ledger(a), "cycles_closed", cut);
        }
        r
    };
    for cut in [[0, 0, 0], [1, 0, 2], [2, 1, 0], [2, 0, 1]] {
        let r = table(cut);
        r.settles(at(day + 1, 0), &[]);
        // Of the same table the step of the ninth day after tests the last ones.
        let marks: Vec<Change> = (0..).zip(&cut).filter(|(_, &cut)| cut > 0).map(|(a, _)| (r.ledger(a), "past_due", 1)).collect();
        r.settled_at(at(day + 9, 0));
        r.settles(at(day + 10, 0), &marks);
    }
}

// @spec NC-GYM-CARD-RULES-STMT-049
#[test]
fn a_statement_whose_due_day_follows_the_next_close_is_not_tested_also_when_one_step_closes_both_days() {
    // Statement 0 was cut late: due on 24 February, after the close of 1 February.
    let r = Run::paying(1);
    r.settled_at(at(JAN_1 + 4, 0));
    r.open(0, LIMIT, 1);
    r.cut(0, 0, 30_000, 2_500, date(2028, 2, 24));
    let t = r.statement(0, 1);
    r.settles(
        at(date(2028, 2, 25), 0),
        &[
            (r.ledger(0), "cycles_closed", 2),
            (t, "previous_balance", 30_000),
            (t, "new_balance", 30_000),
            (t, "minimum_due", 2_500),
            (t, "closing_day", 21_215),
            (t, "cut_day", 21_239),
            // At least 21 days after 25 February, on a 24th.
            (t, "due_day", date(2028, 3, 24).into()),
            (t, "cycle_index", 1),
            (t, "status", 1),
        ],
    );
}

// @spec NC-GYM-CARD-ENGINE-TICK-022, NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041
#[test]
fn on_a_day_that_is_due_day_and_closing_day_the_due_test_comes_first_and_the_new_statement_carries_the_mark() {
    let day = date(2028, 2, 1);
    let r = Run::paying(2);
    r.settled_at(at(day, 0));
    r.open(0, LIMIT, 1);
    r.cut(0, 0, 30_000, 2_500, day);
    let (l, t) = (r.ledger(0), r.statement(0, 1));
    r.settles(
        at(day + 1, 0),
        &[
            (l, "cycles_closed", 2),
            (t, "previous_balance", 30_000),
            (t, "new_balance", 30_000),
            (t, "minimum_due", 2_500),
            (t, "flags", 1),
            (t, "closing_day", 21_215),
            (t, "cut_day", 21_216),
            (t, "due_day", 21_238),
            (t, "cycle_index", 1),
            (t, "status", 1),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-STMT-050, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041
#[test]
fn a_mark_outlives_the_payment_that_follows_it_and_ends_at_the_next_close() {
    let due = date(2028, 1, 24);
    let r = due_table(due, 1, 1, 2_500);
    r.set(r.auth(1), "cycle_day", 1);
    let (l, t) = (r.ledger(1), r.statement(1, 1));
    r.settles(at(due + 1, 0), &[(l, "past_due", 1)]);
    r.pay(1, 0, 9_000);
    for hour in 1..=7 * 24 {
        let credit =
            [(l, "posted_balance", 0), (l, "cycle_payments", 9_000), (l, "payments_window", 0), (r.auth(1), "open_to_buy", 50_000)];
        r.settles(at(due + 1, hour), if hour == 1 { &credit } else { &[] });
        assert_eq!(r.get(l, "past_due"), 1);
    }
    for hour in 1..=24 {
        r.tick(at(date(2028, 2, 1), hour));
        assert_eq!([r.get(l, "past_due"), r.get(t, "flags")], if hour < 24 { [1, 0] } else { [0, 1] });
    }
    assert_eq!([r.get(t, "payments"), r.get(t, "new_balance"), r.get(t, "minimum_due")], [9_000, 0, 0]);
}

/// The bytes of a table with `LEDGER.past_due` and `STATEMENT.flags` cleared.
fn without_marks(r: &Run, table: &[u8]) -> Vec<u8> {
    let mut bytes = table.to_vec();
    for (slot, b) in (0..).zip(bytes.chunks_mut(64)) {
        match r.kind(slot) {
            SlotKind::Ledger => b[56] = 0,
            SlotKind::Statement => b[41] = 0,
            _ => {}
        }
    }
    bytes
}

/// STMT-051 on tables. The stream of `a_payment_on_either_side_of_the_due_step_...` adds egress and dead letters.
// @spec NC-GYM-CARD-RULES-STMT-051
#[test]
fn a_payment_credited_a_step_after_the_due_day_changes_nothing_but_the_mark() {
    let due = date(2028, 1, 24);
    let [early, late] = [0, 1].map(|_| {
        let r = due_table(due, 1, 1, 2_500);
        r.set(r.auth(1), "cycle_day", 1);
        r
    });
    early.pay(1, 0, 3_000);
    for r in [&early, &late] {
        r.tick(at(due + 1, 0));
    }
    late.pay(1, 0, 3_000);
    for hour in 1..=24 * 33 {
        for r in [&early, &late] {
            r.tick(at(due + 1, hour));
        }
        assert!(without_marks(&early, &early.bytes()) == without_marks(&late, &late.bytes()), "{hour} hours after the due day");
        if hour == 1 {
            assert_eq!([&early, &late].map(|r| r.get(r.ledger(1), "past_due")), [0, 1]);
        }
    }
    let t = early.statement(1, 1);
    assert_eq!([&early, &late].map(|r| [r.get(t, "payments"), r.get(t, "minimum_due"), r.get(t, "flags")]), [[3_000, 2_500, 0], [3_000, 2_500, 1]]);
}

// ---------------------------------------------------------------------------------------------------------
// Both versions on random tables
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-ENGINE-TICK-019, NC-GYM-CARD-ENGINE-TICK-010, NC-GYM-CARD-RULES-SETTLE-057
#[test]
fn at_version_1_a_closed_due_day_with_a_minimum_that_nobody_paid_marks_nothing() {
    let due = JAN_1 + 23;
    due_table(due, 1, 1, 2_500).at_version(1).settles(at(due + 1, 0), &[]);
    // The same table at version 2.
    let r = due_table(due, 1, 1, 2_500);
    r.settles(at(due + 1, 0), &[(r.ledger(1), "past_due", 1)]);
}

// @spec NC-GYM-CARD-ENGINE-TICK-019, NC-GYM-CARD-ENGINE-TICK-010, NC-GYM-CARD-RULES-SETTLE-057
#[test]
fn at_version_1_the_bytes_of_version_2_are_neither_read_nor_written() {
    let mut rng = SplitMix64::new(0x19_0001);
    let mut settled = 0;
    for case in 0..300 {
        let r = random_table(&mut rng);
        for a in 0..3 {
            // Within the bounds: this test is about steps that end.
            r.set_all(&[(r.auth(a), "window_base", 1), (r.auth(a), "window_next", 3), (r.ledger(a), "cycles_closed", (rng.next() % 3).into())]);
        }
        let ts = at(JAN_1, 0) + rng.next() % (60 * DAY_NS);
        settled += (ts > r.get(WORLD, "last_settle_ns") as u64) as u32;
        let other = r.copy();
        let mut bytes = r.bytes();
        for (slot, b) in (0..).zip(bytes.chunks_mut(64)) {
            let from = match r.kind(slot) {
                SlotKind::Ledger => 28,
                SlotKind::Statement => 41,
                _ => 64,
            };
            b[from..].iter_mut().for_each(|x| *x = rng.next() as u8);
        }
        other.load(&bytes);
        let before = [r.bytes(), bytes];
        r.tick(ts);
        other.tick(ts);
        let after = [r.bytes(), other.bytes()];
        for i in 0..after[0].len() {
            let version_2 = match r.kind((i / 64) as u32) {
                SlotKind::Ledger => i % 64 >= 28,
                SlotKind::Statement => i % 64 >= 41,
                _ => false,
            };
            if version_2 {
                assert_eq!([after[0][i], after[1][i]], [before[0][i], before[1][i]], "case {case}: byte {} of slot {}", i % 64, i / 64);
            } else {
                assert_eq!(after[0][i], after[1][i], "case {case}: byte {} of slot {}", i % 64, i / 64);
            }
        }
    }
    assert!(settled >= 100, "steps that settle: {settled}");
}

/// What §6.5 makes of a step, given the table `before` it and what version 1 makes of the same table. `days` are
/// the closed days. Returns the table and the numbers of marks set by a due test and of statements that carry one.
fn with_payments(before: &Run, version_1: &Run, days: std::ops::Range<u32>) -> (Vec<u8>, [u32; 2]) {
    let (want, mut seen) = (version_1.copy(), [0; 2]);
    for a in 0..before.accounts {
        let (l, s) = (before.ledger(a), before.auth(a));
        let paid = before.get(l, "payments_window") as i64;
        let less_paid = |v: i128| i128::from((v as i64).wrapping_sub(paid));
        want.set(l, "posted_balance", less_paid(want.get(l, "posted_balance")));
        want.set(s, "open_to_buy", (want.get(s, "open_to_buy") as i64).wrapping_add(paid));
        let mut credits = i128::from((before.get(l, "cycle_payments") as i64).wrapping_add(paid));
        let mut mark = before.get(l, "past_due");
        let (first, end) = (before.get(l, "cycles_closed") as u32, want.get(l, "cycles_closed") as u32);
        let mut cut = first;
        for day in days.clone() {
            if cut > 0 {
                let last = want.statement(a, cut - 1);
                if want.get(last, "due_day") == day.into() && want.get(last, "minimum_due") > credits {
                    mark = 1;
                    seen[0] += 1;
                }
            }
            if cut < end && want.get(want.statement(a, cut), "closing_day") == day.into() {
                let t = want.statement(a, cut);
                if cut > first {
                    want.set(t, "previous_balance", less_paid(want.get(t, "previous_balance")));
                }
                let balance = less_paid(want.get(t, "new_balance"));
                let flag = (mark == 1) as i128;
                seen[1] += flag as u32;
                want.set_all(&[(t, "new_balance", balance), (t, "minimum_due", minimum(balance)), (t, "payments", credits), (t, "flags", flag)]);
                (credits, mark, cut) = (0, 0, cut + 1);
            }
        }
        assert_eq!(cut, end, "every close of version 1 lies on a closed day");
        want.set_all(&[(l, "payments_window", 0), (l, "cycle_payments", credits), (l, "past_due", mark)]);
    }
    (want.bytes(), seen)
}

// @spec NC-GYM-CARD-ENGINE-TICK-001, NC-GYM-CARD-ENGINE-TICK-006, NC-GYM-CARD-ENGINE-TICK-007, NC-GYM-CARD-ENGINE-TICK-014, NC-GYM-CARD-ENGINE-TICK-015, NC-GYM-CARD-ENGINE-TICK-018, NC-GYM-CARD-RULES-SETTLE-057
#[test]
fn on_random_tables_version_2_adds_the_payments_to_the_step_of_version_1_and_writes_only_the_bytes_the_rules_name() {
    let mut rng = SplitMix64::new(0x9A1D_0002);
    let end = JAN_1 + 60;
    let mut used = Settlement::new(Run::new(3, JAN_1, 60, 5).at_version(2).constants);
    let (mut seen, mut marks) = ([0; 3], [0; 2]);
    for case in 0..900 {
        let r = random_table(&mut rng).at_version(2);
        let last = r.get(WORLD, "last_settle_ns") as u64;
        let first = if last == 0 { JAN_1 } else { (last / DAY_NS).min(end.into()) as u32 };
        // Bring due days, minimums and credits near one another; a quarter of the fields stays random.
        for a in 0..3 {
            let (l, least) = (r.ledger(a), rng.next() % 5_000);
            for c in 0..2 {
                let t = r.statement(a, c);
                if rng.next() % 4 > 0 {
                    r.set_all(&[(t, "due_day", (u64::from(first) + rng.next() % 12).into()), (t, "minimum_due", least.into())]);
                }
            }
            if rng.next() % 4 > 0 {
                let paid = rng.next() % (least + 1);
                r.set(l, "payments_window", paid);
                r.set(l, "cycle_payments", (least - paid) as i128 + (rng.next() % 3) as i128 - 1);
            }
            if rng.next() % 4 > 0 {
                r.set(l, "past_due", rng.next() % 2);
            }
        }
        let ts = match rng.next() % 16 {
            0 => rng.next(),
            1 => at(end, 0),
            _ => at(JAN_1, 0) - DAY_NS + rng.next() % (62 * DAY_NS),
        };
        let effective = (at(JAN_1, 0)..=at(end, 0)).contains(&ts) && ts > last;
        let days = first..if effective { (ts / DAY_NS) as u32 } else { first };
        let panics = effective
            && (0..3).any(|a| {
                let (base, next) = (r.get(r.auth(a), "window_base"), r.get(r.auth(a), "window_next"));
                !(base <= next && next <= 5) || r.get(r.ledger(a), "cycles_closed") > 2
            });
        seen[if panics { 2 } else { effective as usize }] += 1;

        let (before, version_1) = (r.bytes(), r.copy().at_version(1));
        let call = catch_unwind(AssertUnwindSafe(|| r.tick(ts)));
        assert_eq!(call.is_err(), panics, "case {case}: TICK at {ts} after {last}");
        if panics {
            assert!(r.bytes() == before, "case {case}: the panic must leave the table as it was");
            continue;
        }
        let start = r.copy();
        start.load(&before);
        version_1.tick(ts);
        let want = if effective {
            let (want, n) = with_payments(&start, &version_1, days);
            marks = [marks[0] + n[0], marks[1] + n[1]];
            want
        } else {
            version_1.bytes()
        };
        let after = r.bytes();
        for (i, (b, x)) in before.iter().zip(&after).enumerate().filter(|(_, (b, x))| b != x) {
            let (slot, byte) = ((i / 64) as u32, i % 64);
            let named = match r.kind(slot) {
                SlotKind::World => byte < 32,
                SlotKind::Auth => matches!(byte, 2..=3 | 8..=23 | 28..=31),
                SlotKind::Ledger => matches!(byte, 0..=27 | 32..=37 | 48..=56),
                SlotKind::Statement => matches!(byte, 0..=41 | 44..=55),
                SlotKind::Approval => matches!(byte, 48..=50 | 52..=63),
            };
            assert!(named, "case {case}: byte {byte} of slot {slot} ({}) went from {b} to {x}", r.kind(slot).name());
        }
        if after != want {
            let model = r.copy();
            model.load(&want);
            let kinds = (0..r.table.slot_count() as u32).flat_map(|s| fields(r.kind(s), 2).iter().map(move |f| (s, f.name)));
            let wrong: Vec<_> = kinds.filter(|&(s, f)| r.get(s, f) != model.get(s, f)).collect();
            panic!("case {case}: TICK at {ts} after {last}: fields {wrong:?} are not as expected");
        }
        // Neither the TICK's number nor what the handler settled before counts.
        used.on_tick(rng.next(), ts, &start.table);
        assert!(start.bytes() == after, "case {case}: a used handler leaves another table");
    }
    assert!(seen.iter().all(|&n| n >= 40) && marks.iter().all(|&n| n >= 40), "every case occurs: {seen:?}, {marks:?}");
}

// ---------------------------------------------------------------------------------------------------------
// The worked example of §10.2
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-067, NC-GYM-CARD-RULES-SETTLE-068, NC-GYM-CARD-RULES-STMT-053, NC-GYM-CARD-RULES-STMT-054, NC-GYM-CARD-RULES-STMT-055, NC-GYM-CARD-RULES-STMT-056, NC-GYM-CARD-ENGINE-TICK-001
#[test]
fn the_worked_example_with_a_payment_settles_hour_by_hour_on_a_table_filled_as_intake_fills_it() {
    let r = Run::paying(2);
    assert_eq!([r.ledger(0), r.statement(0, 0), r.statement(0, 1), r.approval(0, 0), r.approval(0, 1)], [3, 5, 6, 9, 10]);
    r.open(0, 50_000, 1);
    // Hours since 1 January; every TICK that is not listed changes WORLD alone.
    let hours = |day: u32| u64::from(day - JAN_1) * 24;
    let steps: [(u64, Vec<Change>); 6] = [
        (
            10,
            vec![
                (1, "window_base", 2),
                (1, "open_to_buy", 20_000),
                (1, "decision_log", 0),
                (1, "holds_window", 0),
                (3, "confirmed_holds", 30_000),
                (9, "response", 1),
                (9, "state", 1),
                (9, "hold", 30_000),
                (9, "settled_s", 122_400),
                (10, "response", 2),
                (10, "state", 3),
                (10, "settled_s", 122_400),
            ],
        ),
        (
            16,
            vec![
                (3, "posted_balance", 30_000),
                (3, "confirmed_holds", 0),
                (3, "cycle_purchases", 30_000),
                (3, "cycle_purchase_count", 1),
                (9, "state", 2),
                (9, "hold", 0),
                (9, "posted", 30_000),
                (9, "settled_s", 144_000),
            ],
        ),
        (
            24,
            vec![
                (3, "cycle_purchases", 0),
                (3, "cycle_purchase_count", 0),
                (3, "cycles_closed", 1),
                (5, "purchases", 30_000),
                (5, "new_balance", 30_000),
                (5, "minimum_due", 2_500),
                (5, "closing_day", 21_184),
                (5, "cut_day", 21_185),
                (5, "due_day", 21_207),
                (5, "purchase_count", 1),
                (5, "status", 1),
            ],
        ),
        (
            hours(21_207) + 19,
            vec![(3, "posted_balance", 20_000), (3, "cycle_payments", 10_000), (3, "payments_window", 0), (1, "open_to_buy", 30_000)],
        ),
        (
            hours(21_216),
            vec![
                (3, "cycle_payments", 0),
                (3, "cycles_closed", 2),
                (6, "previous_balance", 30_000),
                (6, "payments", 10_000),
                (6, "new_balance", 20_000),
                (6, "minimum_due", 2_500),
                (6, "closing_day", 21_215),
                (6, "cut_day", 21_216),
                (6, "due_day", 21_238),
                (6, "cycle_index", 1),
                (6, "status", 1),
            ],
        ),
        (hours(21_239), vec![(3, "past_due", 1)]),
    ];
    for hour in 0..=hours(21_239) {
        if hour == 10 {
            r.decide(0, 0, response::APPROVED, 30_000);
            r.record(0, 0, 30_000);
            r.decide(0, 1, response::DECLINED_FUNDS, 25_000);
            r.record(0, 1, 25_000);
        }
        if hour == 16 {
            r.clear(0, 0, 30_000);
        }
        if hour == hours(21_207) + 19 || hour == hours(21_207) + 21 {
            r.pay(0, 0, 10_000);
        }
        let changes = steps.iter().find(|s| s.0 == hour).map_or(&[][..], |s| &s.1);
        r.settles(at(JAN_1, hour), changes);
    }
}

/// The stream of §10.2 with other payments or further records: TICKs at every hour from 1 January to 00:00 on
/// 25 February, a CHECKPOINT after each one at 00:00. An extra record is given with the hour of the TICK it
/// stands beside and whether it stands before it.
fn paying_stream(extra: &[(u64, bool, WireRecord)]) -> (Vec<WireRecord>, Vec<u64>) {
    let leg = |sequence_id, minute: u64, approval_slot, amount| Leg {
        sequence_id,
        timestamp_ns: at(JAN_1, 0) + minute * 60 * SECOND_NS,
        amount,
        account_slot: 1,
        approval_slot,
        merchant: 77,
        mcc: 5_411,
        issuer: 1,
    };
    let (mut v, mut epochs) = (vec![wire::record::account_open(1, at(JAN_1 - 1, 23), 1, 50_000, 1)], Vec::new());
    let beside = |v: &mut Vec<WireRecord>, hour, before| v.extend(extra.iter().filter(|e| (e.0, e.1) == (hour, before)).map(|e| e.2));
    for hour in 0..=55 * 24 {
        if hour == 10 {
            let (first, second) = (leg(2, 570, 9, 30_000), leg(3, 580, 10, 25_000));
            v.extend([first.auth_decide(), first.auth_record(), second.auth_decide(), second.auth_record()]);
        }
        if hour == 16 {
            v.push(leg(4, 915, 9, 30_000).clearing());
        }
        beside(&mut v, hour, true);
        v.push(wire::record::tick(hour + 1, at(JAN_1, hour)));
        beside(&mut v, hour, false);
        if hour % 24 == 0 {
            epochs.push(hour / 24 + 1);
            v.push(wire::record::checkpoint(hour / 24 + 1, at(JAN_1, hour)));
        }
    }
    v.push(wire::record::end_of_stream(at(JAN_1, 55 * 24)));
    (v, epochs)
}

/// Payment number 0 of account 0, of 10,000 cents, at a minute of 24 January.
fn payment_at(sequence_id: u64, minute: u64) -> WireRecord {
    wire::record::payment(sequence_id, at(21_207, 0) + minute * 60 * SECOND_NS, 3, 1, 0, 10_000)
}

/// The hours between 1 January and `hour` o'clock on an epoch day.
fn hour_of(day: u32, hour: u64) -> u64 {
    u64::from(day - JAN_1) * 24 + hour
}

fn step_at(steps: &[Step], hour: u64) -> &Step {
    steps.iter().find(|s| s.timestamp_ns == at(JAN_1, hour)).expect("a TICK at every hour")
}

pub(super) fn assert_holds(r: &Run, table: &[u8], want: &[Change]) {
    for &(slot, name, value) in want {
        let got = read(&table[slot as usize * 64..][..64], field_of(r.kind(slot), name));
        assert_eq!(got, value, "slot {slot} {name}");
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-065, NC-GYM-CARD-RULES-SETTLE-067, NC-GYM-CARD-RULES-SETTLE-068, NC-GYM-CARD-RULES-STMT-053, NC-GYM-CARD-RULES-STMT-054, NC-GYM-CARD-RULES-STMT-055, NC-GYM-CARD-RULES-STMT-056
#[test]
fn the_worked_example_with_a_payment_as_a_stream_through_the_engine_holds_the_values_of_the_rules_at_each_step() {
    let paid = hour_of(21_207, 19);
    let once = (paid, true, payment_at(5, 18 * 60 + 30));
    let again = (paid + 2, true, payment_at(6, 20 * 60 + 30));
    for (version, extra) in [(2, vec![once]), (2, vec![once, again]), (3, vec![once]), (3, vec![once, again])] {
        let r = Run::paying(2).at_version(version);
        let (stream, epochs) = paying_stream(&extra);
        let (steps, egress) = run_stream(&r, stream, epochs);
        assert_eq!((steps.len(), egress.len()), (55 * 24 + 1, 1));
        let after = |day, hour| &step_at(&steps, hour_of(day, hour)).after[..];
        assert_holds(&r, after(21_185, 0), &[(5, "new_balance", 30_000), (5, "due_day", 21_207), (5, "minimum_due", 2_500), (5, "payments", 0), (5, "flags", 0)]);
        // The payment has arrived and shows in the two fields of intake alone.
        let arrived = &step_at(&steps, paid).before;
        assert_holds(&r, arrived, &[(3, "payments_window", 10_000), (3, "payment_next", 1), (3, "cycle_payments", 0), (3, "posted_balance", 30_000)]);
        assert_holds(&r, arrived, &[(1, "open_to_buy", 20_000)]);
        for hour in [19, 21] {
            assert_holds(&r, after(21_207, hour), &[(3, "payments_window", 0), (3, "payment_next", 1), (3, "cycle_payments", 10_000)]);
            assert_holds(&r, after(21_207, hour), &[(3, "posted_balance", 20_000), (3, "past_due", 0), (1, "open_to_buy", 30_000)]);
        }
        assert_holds(&r, after(21_208, 0), &[(3, "past_due", 0)]);
        let second = after(21_216, 0);
        assert_holds(&r, second, &[(6, "previous_balance", 30_000), (6, "purchases", 0), (6, "payments", 10_000), (6, "new_balance", 20_000)]);
        assert_holds(&r, second, &[(6, "minimum_due", 2_500), (6, "closing_day", 21_215), (6, "cut_day", 21_216), (6, "due_day", 21_238)]);
        assert_holds(&r, second, &[(6, "purchase_count", 0), (6, "cycle_index", 1), (6, "status", 1), (6, "flags", 0)]);
        assert_holds(&r, second, &[(3, "cycle_payments", 0), (3, "cycles_closed", 2)]);
        assert_holds(&r, after(21_238, 23), &[(3, "past_due", 0)]);
        assert_holds(&r, after(21_239, 0), &[(3, "past_due", 1), (3, "posted_balance", 20_000), (3, "cycle_payments", 0), (1, "open_to_buy", 30_000)]);
    }
}

// @spec NC-GYM-CARD-RULES-STMT-051
#[test]
fn a_payment_on_either_side_of_the_due_step_leaves_equal_egress_and_from_the_next_step_on_equal_slots_but_the_mark() {
    for r in [Run::paying(2), Run::paying(2).at_version(3)] {
        let due_step = hour_of(21_208, 0);
        // A request after the next step that only the freed open-to-buy covers.
        let request = Leg {
            sequence_id: 6,
            timestamp_ns: at(21_208, 1) + 1,
            amount: 28_000,
            account_slot: 1,
            approval_slot: 11,
            merchant: 77,
            mcc: 5_411,
            issuer: 1,
        };
        let [(early, egress_early), (late, egress_late)] = [true, false].map(|before| {
            let extra = [
                (due_step, before, payment_at(5, 23 * 60 + 30)),
                (due_step + 2, true, request.auth_decide()),
                (due_step + 2, true, request.auth_record()),
            ];
            let (stream, epochs) = paying_stream(&extra);
            run_stream(&r, stream, epochs)
        });
        assert_eq!(egress_early.len(), 2, "both requests are approved");
        assert!(egress_early.iter().map(wire::record::to_bytes).eq(egress_late.iter().map(wire::record::to_bytes)));
        for (a, b) in early.iter().zip(&late).skip(due_step as usize + 1) {
            assert!(without_marks(&r, &a.after) == without_marks(&r, &b.after), "TICK at {}", a.timestamp_ns);
        }
        assert_holds(&r, &step_at(&early, due_step + 1).after, &[(3, "past_due", 0), (3, "posted_balance", 20_000)]);
        assert_holds(&r, &step_at(&late, due_step + 1).after, &[(3, "past_due", 1), (3, "posted_balance", 20_000)]);
    }
}
