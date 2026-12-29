// lane: a6-oracle
//! The owed payment numbers of rules version 3 at a TICK (`rules-design.md` §4.4, §6.5): a step credits
//! the sum of the window, the 43 lower bits of the six bytes at 32, and leaves the five bits above it.

use super::*;

// LEDGER
/// `payments_window` and `payments_owed` as the one integer they are stored as.
const SIX_BYTES: Field = u(32, 6);
const PAYMENT_NEXT: Field = u(38, 2);
const CYCLE_PAYMENTS: Field = i(48);
const PAST_DUE: Field = u(56, 1);
const CYCLE_LATE_FEE: Field = u(58, 2);
// STATEMENT
const LATE_FEE: Field = u(42, 2);
const MINIMUM_DUE: Field = u(44, 4);
const PAYMENTS: Field = i(48);

/// The 24th of January 2028.
const JAN_24: u64 = 21_207;

/// The value of the lowest bit of `payments_owed`.
const OWED: i128 = 8_796_093_022_208;

fn version_3(accounts: u32, approvals: u32) -> Table {
    let mut t = Table::new(accounts, approvals, JAN_1, 60);
    t.params.rules_version = 3;
    t
}

// @spec NC-GYM-CARD-RULES-SETTLE-060, NC-GYM-CARD-RULES-SETTLE-061, NC-GYM-CARD-RULES-SETTLE-062
// @spec NC-GYM-CARD-RULES-SETTLE-063, NC-GYM-CARD-RULES-SETTLE-064, NC-GYM-CARD-RULES-SETTLE-092
// @spec NC-GYM-CARD-RULES-WIRE-148
#[test]
fn a_step_credits_the_sum_of_the_window_and_leaves_every_set_of_owed_numbers() {
    let greatest = 65_535 * MAX_AMOUNT;
    for window in [0, 1, 1_000, 4_299_999_957, 1 << 42, greatest, OWED - 1] {
        // One account for each set of owed numbers; every other one is open.
        let mut got = version_3(32, 1);
        for a in 0..32 {
            if a % 2 == 0 {
                got.open_account(a, 28, 50_000);
            }
            got.put(
                got.ledger(a),
                &[
                    (POSTED_BALANCE, 700),
                    (SIX_BYTES, window + i128::from(a) * OWED),
                    (PAYMENT_NEXT, 0xABCD),
                    (CYCLE_PAYMENTS, 40),
                ],
            );
        }
        let mut want = got.clone();
        let s = JAN_1 * DAY + HOUR;
        got.tick(s);
        for a in 0..32 {
            want.put(
                want.ledger(a),
                &[
                    (POSTED_BALANCE, 700 - window),
                    (SIX_BYTES, i128::from(a) * OWED),
                    (CYCLE_PAYMENTS, 40 + window),
                ],
            );
        }
        want.finish(s, 0);
        assert_table(&got, &want, &format!("a window of {window}"));
        // The next step has nothing to credit, and an ignored TICK does nothing.
        got.tick(s + HOUR);
        want.finish(s + HOUR, 0);
        assert_table(&got, &want, "the step after it");
        got.tick(s);
        want.add(0, TICKS_IGNORED, 1);
        assert_table(&got, &want, "an ignored TICK");
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-092, NC-GYM-CARD-RULES-SETTLE-073, NC-GYM-CARD-RULES-SETTLE-070
// @spec NC-GYM-CARD-RULES-SETTLE-063
// @spec NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-057
#[test]
fn owed_numbers_are_no_money_to_a_due_test_or_a_statement() {
    // A step that closes the due day, 24 January, and one that closes the cycle on 1 February.
    for owed in [0, 1, 16, 31] {
        for (window, past_due, late_fee) in [(2_499, 1, 2_500), (2_500, 0, 0)] {
            let label = format!("owed {owed}, window {window}");
            let mut t = version_3(1, 1);
            t.set(0, LAST_SETTLE_NS, (JAN_24 * DAY + HOUR).into());
            t.open_account(0, 1, 50_000);
            let (ledger, first, second) = (t.ledger(0), t.statement(0, 0), t.statement(0, 1));
            t.put(
                ledger,
                &[
                    (POSTED_BALANCE, 30_000),
                    (CYCLES_CLOSED, 1),
                    (SIX_BYTES, window + owed * OWED),
                    (PAYMENT_NEXT, 9),
                ],
            );
            t.put(
                first,
                &[
                    (NEW_BALANCE, 30_000),
                    (DUE_DAY, JAN_24.into()),
                    (CUT, 1),
                    (MINIMUM_DUE, 2_500),
                ],
            );
            t.tick((JAN_24 + 1) * DAY);
            let fields = [
                SIX_BYTES,
                PAYMENT_NEXT,
                CYCLE_PAYMENTS,
                PAST_DUE,
                CYCLE_LATE_FEE,
                POSTED_BALANCE,
            ];
            let balance = 30_000 - window + late_fee;
            assert_eq!(
                fields.map(|f| t.get(ledger, f)),
                [owed * OWED, 9, window, past_due, late_fee, balance],
                "{label}"
            );
            t.tick(date(2028, 2, 2) * DAY);
            assert_eq!(
                fields.map(|f| t.get(ledger, f)),
                [owed * OWED, 9, 0, 0, 0, balance],
                "{label}, after the cut"
            );
            assert_eq!(
                [NEW_BALANCE, PAYMENTS, LATE_FEE].map(|f| t.get(second, f)),
                [balance, window, late_fee],
                "{label}, on the statement"
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-058
#[test]
fn a_step_with_nothing_to_do_leaves_a_ledger_slot_that_has_owed_numbers() {
    let mut got = version_3(3, 1);
    for a in 0..3 {
        let ledger = got.ledger(a);
        for b in 0..64 {
            got.bytes[64 * ledger as usize + b] = 0x11 + b as u8;
        }
        got.put(ledger, &[(CYCLES_CLOSED, 0), (SIX_BYTES, 21 * OWED)]);
    }
    let mut want = got.clone();
    let s = (JAN_1 + 9) * DAY;
    got.tick(s);
    want.finish(s, 9);
    assert_table(&got, &want, "no payment, no posting, no cycle day");
}
