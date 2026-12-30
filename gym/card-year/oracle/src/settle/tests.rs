// lane: oracle-settle
//! Settlement tests on hand-built tables. Offsets, slot ids and dates are written out here a second
//! time, from `rules-design.md`, and share nothing with the code under test. Nearly every test builds
//! the whole table it expects and compares every byte.

use super::apply_tick;
use crate::Params;

mod approval_life;
mod late_fee;
mod overtaken;
mod payments;
mod request_limit;

// ---------------------------------------------------------------------------------------------
// Time and calendar of the tests
// ---------------------------------------------------------------------------------------------

const SECOND: u64 = 1_000_000_000;
const MINUTE: u64 = 60 * SECOND;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

/// 2028-01-01.
const JAN_1: u64 = 21_184;
const TAG: u64 = 0x1122_3344_5566_7788;
const MAX_AMOUNT: i128 = 99_999_999;

fn year_length(y: u64) -> u64 {
    if y % 400 == 0 || (y % 4 == 0 && y % 100 != 0) {
        366
    } else {
        365
    }
}

fn month_length(y: u64, m: u64) -> u64 {
    match m {
        2 => year_length(y) - 337,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The epoch day of a date, by counting the days of every year and month since 1970.
fn date(y: u64, m: u64, d: u64) -> u64 {
    (1970..y).map(year_length).sum::<u64>() + (1..m).map(|k| month_length(y, k)).sum::<u64>() + d
        - 1
}

/// (year, month, day of the month) of an epoch day, by the same counting.
fn calendar(day: u64) -> (u64, u64, u64) {
    let (mut rest, mut y, mut m) = (day, 1970, 1);
    while rest >= year_length(y) {
        rest -= year_length(y);
        y += 1;
    }
    while rest >= month_length(y, m) {
        rest -= month_length(y, m);
        m += 1;
    }
    (y, m, rest + 1)
}

fn months_touched(params: &Params) -> u64 {
    let first = calendar(u64::from(params.start_day));
    let last = calendar(u64::from(params.start_day) + u64::from(params.days) - 1);
    (last.0 * 12 + last.1) - (first.0 * 12 + first.1) + 1
}

/// The due date of `rules-design.md` §6.4, by trying one day after the other.
fn due_by_search(cycle_day: u64, cut_day: u64) -> u64 {
    let e = if cycle_day <= 5 {
        cycle_day + 23
    } else {
        cycle_day - 5
    };
    (cut_day + 21..).find(|&u| calendar(u).2 == e).unwrap()
}

#[test]
fn the_calendar_of_these_tests_agrees_with_dates_known_by_hand() {
    assert_eq!(calendar(0), (1970, 1, 1));
    assert_eq!(date(2000, 2, 29), 11_016);
    assert_eq!(calendar(11_017), (2000, 3, 1));
    assert_eq!(date(2028, 1, 1), JAN_1);
    assert_eq!(calendar(21_243), (2028, 2, 29));
    assert_eq!(calendar(21_244), (2028, 3, 1));
    assert_eq!(date(2100, 3, 1), date(2100, 2, 28) + 1);
    assert_eq!(due_by_search(1, 21_185), 21_207);
}

// ---------------------------------------------------------------------------------------------
// Fields and tables of the tests
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Field {
    off: usize,
    width: usize,
    signed: bool,
}

const fn u(off: usize, width: usize) -> Field {
    Field {
        off,
        width,
        signed: false,
    }
}

const fn i(off: usize) -> Field {
    Field {
        off,
        width: 8,
        signed: true,
    }
}

// WORLD
const RUN_TAG: Field = u(0, 8);
const LAST_SETTLE_NS: Field = u(8, 8);
const WINDOWS_SETTLED: Field = u(16, 4);
const DAYS_CLOSED: Field = u(20, 4);
const TICKS_IGNORED: Field = u(24, 4);
const RECON_BREAKS: Field = u(28, 4);
// AUTH
const STATUS: Field = u(0, 1);
const CYCLE_DAY: Field = u(1, 1);
const WINDOW_BASE: Field = u(2, 2);
const WINDOW_NEXT: Field = u(4, 2);
const OPEN_TO_BUY: Field = i(8);
const DECISION_LOG: Field = u(16, 8);
const CREDIT_LIMIT: Field = u(24, 4);
const HOLDS_WINDOW: Field = u(28, 4);
// LEDGER
const POSTED_BALANCE: Field = i(0);
const CONFIRMED_HOLDS: Field = i(8);
const CYCLE_PURCHASES: Field = i(16);
const CYCLES_CLOSED: Field = u(24, 2);
const CYCLE_PURCHASE_COUNT: Field = u(26, 2);
// STATEMENT
const PREVIOUS_BALANCE: Field = i(0);
const PURCHASES: Field = i(8);
const NEW_BALANCE: Field = i(16);
const CLOSING_DAY: Field = u(24, 4);
const CUT_DAY: Field = u(28, 4);
const DUE_DAY: Field = u(32, 4);
const PURCHASE_COUNT: Field = u(36, 2);
const CYCLE_INDEX: Field = u(38, 2);
const CUT: Field = u(40, 1);
// APPROVAL
const LEGS: Field = u(0, 1);
const MCC: Field = u(2, 2);
const REQUEST_AMOUNT: Field = u(4, 4);
const REQUEST_S: Field = u(8, 4);
const MERCHANT: Field = u(12, 4);
const CLEARING_AMOUNT: Field = u(16, 4);
const CLEARING_S: Field = u(20, 4);
const STATE: Field = u(48, 1);
const RESPONSE: Field = u(49, 1);
const FLAGS: Field = u(50, 1);
const HOLD: Field = u(52, 4);
const POSTED: Field = u(56, 4);
const SETTLED_S: Field = u(60, 4);

const PENDING: i128 = 0;
const OPEN: i128 = 1;
const CLEARED: i128 = 2;
const DECLINED: i128 = 3;
const NO_APPROVAL: i128 = 1;
const OVER_CLEARED: i128 = 2;

#[derive(Clone)]
struct Table {
    params: Params,
    cycles: u64,
    bytes: Vec<u8>,
}

impl Table {
    fn new(accounts: u32, approvals: u32, start_day: u64, days: u32) -> Table {
        let params = Params {
            accounts,
            start_day: start_day as u32,
            days,
            approvals,
            issuers: 4,
            rules_version: 1,
            run_tag: TAG,
            late_fee_first: 3_000,
            late_fee_repeat: 4_100,
            hold_days: 7,
        };
        let cycles = months_touched(&params);
        let slots = 1 + u64::from(accounts) * (2 + cycles + u64::from(approvals));
        Table {
            params,
            cycles,
            bytes: vec![0; 64 * slots as usize],
        }
    }

    fn auth(&self, a: u64) -> u64 {
        1 + a
    }
    fn ledger(&self, a: u64) -> u64 {
        1 + u64::from(self.params.accounts) + a
    }
    fn statement(&self, a: u64, c: u64) -> u64 {
        1 + 2 * u64::from(self.params.accounts) + a * self.cycles + c
    }
    fn approval(&self, a: u64, n: u64) -> u64 {
        1 + u64::from(self.params.accounts) * (2 + self.cycles)
            + a * u64::from(self.params.approvals)
            + n
    }

    fn get(&self, slot: u64, f: Field) -> i128 {
        let at = 64 * slot as usize + f.off;
        let mut raw = [0u8; 8];
        raw[..f.width].copy_from_slice(&self.bytes[at..at + f.width]);
        let v = u64::from_le_bytes(raw);
        if f.signed {
            i128::from(v as i64)
        } else {
            i128::from(v)
        }
    }

    /// Writes a field; a value that does not fit it is an error of the test.
    fn set(&mut self, slot: u64, f: Field, v: i128) {
        let at = 64 * slot as usize + f.off;
        self.bytes[at..at + f.width].copy_from_slice(&(v as u64).to_le_bytes()[..f.width]);
        assert_eq!(
            self.get(slot, f),
            v,
            "the test wrote a value that does not fit its field"
        );
    }

    fn put(&mut self, slot: u64, fields: &[(Field, i128)]) {
        for &(f, v) in fields {
            self.set(slot, f, v);
        }
    }

    fn add(&mut self, slot: u64, f: Field, v: i128) {
        let sum = self.get(slot, f) + v;
        self.set(slot, f, sum);
    }

    /// What an accepted `ACCOUNT_OPEN` leaves on a fresh account.
    fn open_account(&mut self, a: u64, cycle_day: u64, limit: i128) {
        let slot = self.auth(a);
        self.put(
            slot,
            &[
                (STATUS, 1),
                (CYCLE_DAY, cycle_day.into()),
                (CREDIT_LIMIT, limit),
                (OPEN_TO_BUY, limit),
            ],
        );
    }

    /// What an accepted `CLEARING` leaves on an approval.
    fn clearing(&mut self, a: u64, n: u64, amount: i128) {
        let slot = self.approval(a, n);
        let legs = self.get(slot, LEGS) | 2;
        self.put(slot, &[(LEGS, legs), (CLEARING_AMOUNT, amount)]);
    }

    fn tick(&mut self, s: u64) {
        apply_tick(&mut self.bytes, &self.params, s);
    }

    /// On an EXPECTED table whose approvals, ledgers and statements are already as they should be:
    /// adds what every effective TICK leaves on WORLD and on every AUTH slot.
    fn finish(&mut self, s: u64, days_closed: i128) {
        self.put(
            0,
            &[
                (RUN_TAG, self.params.run_tag.into()),
                (LAST_SETTLE_NS, s.into()),
            ],
        );
        self.add(0, WINDOWS_SETTLED, 1);
        self.add(0, DAYS_CLOSED, days_closed);
        for a in 0..u64::from(self.params.accounts) {
            let (auth, ledger) = (self.auth(a), self.ledger(a));
            let next = self.get(auth, WINDOW_NEXT);
            let left = self.get(auth, CREDIT_LIMIT)
                - self.get(ledger, POSTED_BALANCE)
                - self.get(ledger, CONFIRMED_HOLDS);
            self.put(
                auth,
                &[
                    (WINDOW_BASE, next),
                    (DECISION_LOG, 0),
                    (HOLDS_WINDOW, 0),
                    (OPEN_TO_BUY, left),
                ],
            );
        }
    }

    fn kind(&self, slot: u64) -> String {
        let accounts = u64::from(self.params.accounts);
        if slot == 0 {
            "WORLD".into()
        } else if slot < self.ledger(0) {
            format!("AUTH({})", slot - 1)
        } else if slot < self.statement(0, 0) {
            format!("LEDGER({})", slot - self.ledger(0))
        } else if slot < self.approval(0, 0) {
            let k = slot - self.statement(0, 0);
            format!("STATEMENT({},{})", k / self.cycles, k % self.cycles)
        } else {
            let k = slot - self.approval(0, 0);
            let n = u64::from(self.params.approvals);
            assert!(k / n < accounts);
            format!("APPROVAL({},{})", k / n, k % n)
        }
    }

    /// The (slot, byte) pairs in which two tables differ.
    fn differences(&self, other: &Table) -> Vec<(u64, usize)> {
        assert_eq!(self.bytes.len(), other.bytes.len());
        (0..self.bytes.len())
            .filter(|&k| self.bytes[k] != other.bytes[k])
            .map(|k| ((k / 64) as u64, k % 64))
            .collect()
    }
}

#[track_caller]
fn assert_table(got: &Table, want: &Table, label: &str) {
    let lines: Vec<String> = got
        .differences(want)
        .iter()
        .take(24)
        .map(|&(s, b)| {
            let k = 64 * s as usize + b;
            format!(
                "{} byte {b}: got {}, want {}",
                got.kind(s),
                got.bytes[k],
                want.bytes[k]
            )
        })
        .collect();
    assert!(lines.is_empty(), "{label}:\n{}", lines.join("\n"));
}

/// The slice's January, `A` accounts, `N` approvals each.
fn january(accounts: u32, approvals: u32) -> Table {
    Table::new(accounts, approvals, JAN_1, 31)
}

fn log_of(entries: &[u64]) -> i128 {
    entries
        .iter()
        .enumerate()
        .map(|(k, &code)| i128::from(code) << (4 * k))
        .sum()
}

// ---------------------------------------------------------------------------------------------
// Effective and ignored TICKs
// ---------------------------------------------------------------------------------------------

/// A table on which an effective step has work of every kind: two decisions to confirm, a clearing to
/// post, a cycle that closes on 1 January, a stale open-to-buy and a break to count.
fn table_with_work(last_settle_ns: u64) -> Table {
    let mut t = january(2, 4);
    t.put(
        0,
        &[
            (LAST_SETTLE_NS, last_settle_ns.into()),
            (WINDOWS_SETTLED, 5),
            (TICKS_IGNORED, 9),
            (RECON_BREAKS, 2),
        ],
    );
    t.open_account(0, 1, 50_000);
    t.put(
        t.auth(0),
        &[
            (WINDOW_NEXT, 2),
            (DECISION_LOG, 0x21),
            (HOLDS_WINDOW, 29_999),
        ],
    );
    t.put(
        t.approval(0, 0),
        &[
            (LEGS, 3),
            (REQUEST_AMOUNT, 30_000),
            (CLEARING_AMOUNT, 30_000),
        ],
    );
    t.put(t.approval(0, 1), &[(LEGS, 1), (REQUEST_AMOUNT, 25_000)]);
    t.put(t.approval(1, 3), &[(LEGS, 2), (CLEARING_AMOUNT, 700)]);
    t
}

// @spec NC-GYM-CARD-RULES-SETTLE-002, NC-GYM-CARD-RULES-SETTLE-004, NC-GYM-CARD-RULES-SETTLE-005, NC-GYM-CARD-RULES-SETTLE-001
#[test]
fn a_tick_outside_the_range_or_not_after_the_last_one_changes_only_the_tag_and_the_count_of_ignored_ticks(
) {
    let (start, end) = (JAN_1 * DAY, (JAN_1 + 31) * DAY);
    let middle = start + 10 * DAY + 5 * HOUR;
    for (label, last, s) in [
        ("time zero, nothing settled", 0, 0),
        ("in the day of openings", 0, start - HOUR),
        ("one nanosecond before the range", 0, start - 1),
        ("one nanosecond after the range", 0, end + 1),
        ("after the range, later than the last", middle, end + 1),
        ("the greatest timestamp", 0, u64::MAX),
        (
            "the greatest timestamp, later than the last",
            middle,
            u64::MAX,
        ),
        ("a repeat of the first possible one", start, start),
        ("a repeat", middle, middle),
        ("one nanosecond back", middle, middle - 1),
        ("days back", middle, start + DAY),
        ("a repeat of the last possible one", end, end),
        (
            "a last step that is greater only as an unsigned integer",
            1 << 63,
            middle,
        ),
        ("the greatest last step", u64::MAX, middle),
    ] {
        let before = table_with_work(last);
        let mut got = before.clone();
        got.tick(s);
        let mut want = before;
        want.put(0, &[(RUN_TAG, TAG.into()), (TICKS_IGNORED, 10)]);
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-002, NC-GYM-CARD-RULES-SETTLE-001, NC-GYM-CARD-RULES-SETTLE-006, NC-GYM-CARD-RULES-SETTLE-007, NC-GYM-CARD-RULES-SETTLE-008
#[test]
fn a_tick_in_the_range_and_after_the_last_one_is_effective_and_counts_as_a_settled_window() {
    let (start, end) = (JAN_1 * DAY, (JAN_1 + 31) * DAY);
    let middle = start + 10 * DAY + 5 * HOUR;
    for (label, last, s) in [
        ("the first instant of the range", 0, start),
        ("the last instant of the range", 0, end),
        (
            "the last instant, after one a nanosecond before",
            end - 1,
            end,
        ),
        ("one nanosecond after the start", start, start + 1),
        ("one nanosecond after the last", middle, middle + 1),
        ("days after the last", middle, end - 1),
    ] {
        let mut t = table_with_work(last);
        t.tick(s);
        assert_eq!(t.get(0, RUN_TAG), TAG.into(), "{label}");
        assert_eq!(t.get(0, LAST_SETTLE_NS), s.into(), "{label}");
        assert_eq!(t.get(0, WINDOWS_SETTLED), 6, "{label}");
        assert_eq!(t.get(0, TICKS_IGNORED), 9, "{label}");
        assert_eq!(t.get(0, RECON_BREAKS), 3, "{label}: the window was closed");
        assert_eq!(
            t.get(t.approval(0, 0), STATE),
            CLEARED,
            "{label}: the approvals were settled"
        );
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-003
#[test]
fn two_ticks_one_nanosecond_apart_are_both_effective_and_each_settles_its_own_window() {
    let s = JAN_1 * DAY + 7 * HOUR;
    let mut got = january(1, 2);
    let mut want = got.clone();
    got.clearing(0, 0, 100);
    got.tick(s);
    got.clearing(0, 1, 250);
    got.tick(s + 1);
    for (n, amount) in [(0, 100), (1, 250)] {
        want.clearing(0, n, amount);
        want.put(
            want.approval(0, n),
            &[
                (STATE, CLEARED),
                (FLAGS, NO_APPROVAL),
                (POSTED, amount),
                (SETTLED_S, 86_400 + 7 * 3_600),
            ],
        );
    }
    want.put(
        want.ledger(0),
        &[
            (POSTED_BALANCE, 350),
            (CYCLE_PURCHASES, 350),
            (CYCLE_PURCHASE_COUNT, 2),
        ],
    );
    want.finish(s, 0);
    want.finish(s + 1, 0);
    assert_table(&got, &want, "two steps");
}

// @spec NC-GYM-CARD-RULES-SETTLE-001
#[test]
fn every_accepted_tick_writes_the_run_tag_over_whatever_is_there() {
    let s = JAN_1 * DAY + HOUR;
    for tag in [1, TAG, u64::MAX] {
        for old in [0, 77, u64::MAX] {
            for (kind, at) in [("effective", s), ("ignored", s - 2 * HOUR)] {
                let mut t = january(1, 1);
                t.params.run_tag = tag;
                t.set(0, RUN_TAG, old.into());
                t.tick(at);
                assert_eq!(t.get(0, RUN_TAG), tag.into(), "{kind} TICK over {old}");
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-012
#[test]
fn the_run_tag_changes_no_byte_but_the_first_eight_of_the_world_slot() {
    let mut one = table_with_work(0);
    let mut other = one.clone();
    one.params.run_tag = 1;
    other.params.run_tag = u64::MAX;
    for s in [JAN_1 * DAY, JAN_1 * DAY - 1, (JAN_1 + 1) * DAY] {
        one.tick(s);
        other.tick(s);
        let bytes: Vec<(u64, usize)> = (0..8).map(|b| (0, b)).collect();
        assert_eq!(one.differences(&other), bytes);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-004, NC-GYM-CARD-RULES-SETTLE-008, NC-GYM-CARD-RULES-WIRE-021
#[test]
fn the_two_counts_of_ticks_go_from_their_greatest_value_to_zero() {
    let s = JAN_1 * DAY + HOUR;
    let full = i128::from(u32::MAX);
    let mut t = january(1, 1);
    t.put(
        0,
        &[
            (WINDOWS_SETTLED, full),
            (TICKS_IGNORED, full),
            (DAYS_CLOSED, 3),
            (RECON_BREAKS, 4),
        ],
    );
    t.tick(s);
    assert_eq!(
        (t.get(0, WINDOWS_SETTLED), t.get(0, TICKS_IGNORED)),
        (0, full)
    );
    t.tick(s);
    assert_eq!((t.get(0, WINDOWS_SETTLED), t.get(0, TICKS_IGNORED)), (0, 0));
    assert_eq!(
        (t.get(0, DAYS_CLOSED), t.get(0, RECON_BREAKS)),
        (3, 4),
        "no carry into a neighbour"
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-005, NC-GYM-CARD-RULES-SETTLE-011
#[test]
fn an_ignored_tick_leaves_the_window_open_for_the_next_effective_one() {
    let s = (JAN_1 + 1) * DAY;
    let mut plain = table_with_work(0);
    let mut disturbed = plain.clone();
    disturbed.tick(JAN_1 * DAY - 1);
    disturbed.tick(u64::MAX);
    assert_eq!(
        disturbed.get(disturbed.ledger(1), POSTED_BALANCE),
        0,
        "nothing is posted before the step"
    );
    assert_eq!(disturbed.get(disturbed.auth(0), OPEN_TO_BUY), 50_000);
    plain.tick(s);
    disturbed.tick(s);
    plain.set(0, TICKS_IGNORED, 11);
    assert_table(&disturbed, &plain, "after the effective TICK");
}

// @spec NC-GYM-CARD-RULES-SETTLE-010, NC-GYM-CARD-RULES-WIRE-017
#[test]
fn a_step_settles_a_leg_whatever_time_is_stored_for_it() {
    let s = JAN_1 * DAY + 12 * HOUR;
    let settled = |request_s: i128, clearing_s: i128| {
        let mut t = table_with_work(JAN_1 * DAY);
        for slot in [t.approval(0, 0), t.approval(0, 1), t.approval(1, 3)] {
            t.put(slot, &[(REQUEST_S, request_s), (CLEARING_S, clearing_s)]);
        }
        t.tick(s);
        for slot in [t.approval(0, 0), t.approval(0, 1), t.approval(1, 3)] {
            assert_eq!(
                (t.get(slot, REQUEST_S), t.get(slot, CLEARING_S)),
                (request_s, clearing_s)
            );
            t.put(slot, &[(REQUEST_S, 0), (CLEARING_S, 0)]);
        }
        t
    };
    let plain = settled(0, 0);
    assert_eq!(plain.get(plain.ledger(0), POSTED_BALANCE), 30_000);
    assert_eq!(plain.get(plain.ledger(1), POSTED_BALANCE), 700);
    assert_table(
        &settled(32 * 86_400 - 1, 32 * 86_400 - 1),
        &plain,
        "stamped at the end of the range",
    );
    assert_table(
        &settled(86_400 + 12 * 3_600, 5),
        &plain,
        "stamped at the step, and before the range",
    );
}

// ---------------------------------------------------------------------------------------------
// Slot ids and derived parameters
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-WIRE-025, NC-GYM-CARD-RULES-WIRE-026, NC-GYM-CARD-RULES-WIRE-027, NC-GYM-CARD-RULES-WIRE-028, NC-GYM-CARD-RULES-WIRE-029, NC-GYM-CARD-RULES-WIRE-030, NC-GYM-CARD-RULES-WIRE-031, NC-GYM-CARD-RULES-WIRE-123
#[test]
fn every_kind_of_slot_is_found_at_its_literal_id() {
    // A = 3, C = 2 (January and February 2028), N = 5: AUTH 1..=3, LEDGER 4..=6, STATEMENT 7..=12,
    // APPROVAL 13..=27.
    let mut got = Table::new(3, 5, JAN_1, 60);
    assert_eq!(got.bytes.len(), 28 * 64);
    for (auth, cycle_day) in [(1, 3), (2, 4), (3, 5)] {
        got.put(
            auth,
            &[(STATUS, 1), (CYCLE_DAY, cycle_day), (CREDIT_LIMIT, 1_000)],
        );
    }
    // One clearing per approval slot, each a power of two, so that every sum names its slots.
    for h in 13..=27u64 {
        got.put(h, &[(LEGS, 2), (CLEARING_AMOUNT, 1 << (h - 13))]);
    }
    let mut want = got.clone();
    let cut = date(2028, 2, 6);
    got.tick(cut * DAY);

    for h in 13..=27u64 {
        let posted = 1 << (h - 13);
        let settled_s = i128::from(cut - JAN_1 + 1) * 86_400;
        want.put(
            h,
            &[
                (STATE, CLEARED),
                (FLAGS, NO_APPROVAL),
                (POSTED, posted),
                (SETTLED_S, settled_s),
            ],
        );
    }
    for (a, posted, due_day) in [
        (0, 0b11111, date(2028, 3, 26)),
        (1, 0b11111 << 5, date(2028, 2, 27)),
        (2, 0b11111 << 10, date(2028, 2, 28)),
    ] {
        let (ledger, first, second) = (4 + a, 7 + 2 * a, 8 + 2 * a);
        want.put(ledger, &[(POSTED_BALANCE, posted), (CYCLES_CLOSED, 2)]);
        for (slot, index, month, previous, purchases, count) in
            [(first, 0, 1, 0, posted, 5), (second, 1, 2, posted, 0, 0)]
        {
            want.put(
                slot,
                &[
                    (PREVIOUS_BALANCE, previous),
                    (PURCHASES, purchases),
                    (NEW_BALANCE, posted),
                    (CLOSING_DAY, date(2028, month, 3 + a).into()),
                    (CUT_DAY, cut.into()),
                    (DUE_DAY, due_day.into()),
                    (PURCHASE_COUNT, count),
                    (CYCLE_INDEX, index),
                    (CUT, 1),
                ],
            );
        }
        want.set(1 + a, OPEN_TO_BUY, 1_000 - posted);
    }
    want.put(
        0,
        &[
            (RUN_TAG, TAG.into()),
            (LAST_SETTLE_NS, (cut * DAY).into()),
            (WINDOWS_SETTLED, 1),
            (DAYS_CLOSED, (cut - JAN_1).into()),
        ],
    );
    assert_table(&got, &want, "28 slots");
}

// @spec NC-GYM-CARD-RULES-WIRE-010
#[test]
fn the_number_of_statement_slots_is_the_number_of_calendar_months_the_range_touches() {
    for (label, start_day, days, cycles) in [
        ("January 2028", 21_184, 31, 1),
        ("January 2028 and one day", 21_184, 32, 2),
        ("31 January 2028 alone", 21_214, 1, 1),
        ("31 January and 1 February 2028", 21_214, 2, 2),
        ("29 February 2028 alone", 21_243, 1, 1),
        ("29 February and 1 March 2028", 21_243, 2, 2),
        ("the year 2028", 21_184, 366, 12),
        ("a year from the middle of a month", 21_199, 366, 13),
        ("28 February and 1 March 2100", 47_540, 2, 2),
        ("the earliest and longest range", 1, 3_660, 121),
        ("the latest and longest range", 60_000, 3_660, 121),
    ] {
        // Two accounts, one approval each: the second account's approval is the last slot of
        // 1 + 2 × (2 + C + 1), and a clearing on it is found only with the right C.
        let mut t = Table::new(2, 1, start_day, days);
        t.bytes = vec![0; 64 * (7 + 2 * cycles)];
        let last = 6 + 2 * cycles as u64;
        t.put(last, &[(LEGS, 2), (CLEARING_AMOUNT, 4_321)]);
        t.tick(start_day * DAY);
        assert_eq!(t.get(last, POSTED), 4_321, "{label}");
        assert_eq!(t.get(4, POSTED_BALANCE), 4_321, "{label}");
        assert_eq!(t.get(3, POSTED_BALANCE), 0, "{label}");
    }
}

// ---------------------------------------------------------------------------------------------
// Window close
// ---------------------------------------------------------------------------------------------

/// Closes one window of account 1 of 3 and returns the responses of all its approvals.
fn responses_after(base: u64, next: u64, log: &[u64], approvals: u32) -> Vec<i128> {
    let mut got = january(3, approvals);
    got.put(
        got.auth(1),
        &[
            (WINDOW_BASE, base.into()),
            (WINDOW_NEXT, next.into()),
            (DECISION_LOG, log_of(log)),
        ],
    );
    // Requests decided in earlier windows carry a response the step must not touch.
    for n in 0..base {
        got.set(got.approval(1, n), RESPONSE, 2 + i128::from(n % 3));
    }
    let mut want = got.clone();
    let s = JAN_1 * DAY + HOUR;
    got.tick(s);
    let responses: Vec<i128> = (0..u64::from(approvals))
        .map(|n| got.get(got.approval(1, n), RESPONSE))
        .collect();
    // No leg has arrived: the responses are all that changes on any approval.
    for (n, &r) in responses.iter().enumerate() {
        want.set(want.approval(1, n as u64), RESPONSE, r);
    }
    want.finish(s, 0);
    assert_table(&got, &want, "beside the responses");
    responses
}

// @spec NC-GYM-CARD-RULES-SETTLE-012, NC-GYM-CARD-RULES-SETTLE-013, NC-GYM-CARD-RULES-SETTLE-014, NC-GYM-CARD-RULES-SETTLE-016, NC-GYM-CARD-RULES-WIRE-107, NC-GYM-CARD-RULES-WIRE-109
#[test]
fn a_window_close_gives_each_request_its_log_entry_or_fifteen_and_leaves_the_others_alone() {
    assert_eq!(
        responses_after(0, 0, &[], 4),
        [0, 0, 0, 0],
        "no request offered"
    );
    assert_eq!(
        responses_after(2, 2, &[], 4),
        [2, 3, 0, 0],
        "no request offered in a later window"
    );
    assert_eq!(
        responses_after(0, 4, &[4, 3, 2, 1], 4),
        [4, 3, 2, 1],
        "every code, to the last slot"
    );
    assert_eq!(
        responses_after(1, 4, &[1, 0, 2], 5),
        [2, 1, 15, 2, 0],
        "a gap in the log"
    );
    assert_eq!(
        responses_after(1, 3, &[0, 0], 4),
        [2, 15, 15, 0],
        "an empty log"
    );

    let full = [1, 2, 3, 4, 4, 3, 2, 1, 1, 1, 2, 2, 3, 3, 4, 1];
    let mut want: Vec<i128> = vec![2, 3, 4];
    want.extend(full.map(i128::from));
    want.extend([0, 0]);
    assert_eq!(
        responses_after(3, 19, &full, 21),
        want,
        "all sixteen entries"
    );

    want[19] = 15;
    want[20] = 15;
    assert_eq!(
        responses_after(3, 21, &full, 21),
        want,
        "beyond the sixteen entries"
    );

    let mut far: Vec<i128> = vec![15; 40];
    far[0] = 1;
    far[15] = 2;
    let mut log = [0; 16];
    log[0] = 1;
    log[15] = 2;
    assert_eq!(
        responses_after(0, 40, &log, 40),
        far,
        "the log does not repeat after 16 entries"
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-117, NC-GYM-CARD-RULES-SETTLE-012, NC-GYM-CARD-RULES-SETTLE-014, NC-GYM-CARD-RULES-SETTLE-021
#[test]
fn request_numbers_near_the_end_of_sixteen_bits_do_not_wrap() {
    let s = JAN_1 * DAY + HOUR;
    // window_base + 16 would be 10 in 16 bits.
    let mut got = january(1, 65_535);
    got.put(
        got.auth(0),
        &[
            (WINDOW_BASE, 65_530),
            (WINDOW_NEXT, 65_535),
            (DECISION_LOG, 0x40321),
        ],
    );
    let mut want = got.clone();
    got.tick(s);
    for (n, r) in [
        (65_530, 1),
        (65_531, 2),
        (65_532, 3),
        (65_533, 15),
        (65_534, 4),
    ] {
        want.set(want.approval(0, n), RESPONSE, r);
    }
    want.finish(s, 0);
    assert_table(&got, &want, "base 65,530");

    // A window that passes over every request an account can have.
    let mut got = january(1, 65_535);
    got.put(got.auth(0), &[(WINDOW_NEXT, 65_535), (DECISION_LOG, 0x2)]);
    let mut want = got.clone();
    got.tick(s);
    for n in 0..65_535 {
        want.set(want.approval(0, n), RESPONSE, if n == 0 { 2 } else { 15 });
    }
    want.finish(s, 0);
    assert_table(&got, &want, "base 0, next 65,535");
}

// @spec NC-GYM-CARD-RULES-SETTLE-015, NC-GYM-CARD-RULES-SETTLE-048
#[test]
fn a_response_is_written_whatever_the_legs_and_the_state_and_does_not_count_as_settling() {
    let s = JAN_1 * DAY + 3 * HOUR;
    for code in [0u64, 1, 2, 3, 4] {
        for (label, fields) in [
            ("no record ever addressed the slot", vec![]),
            (
                "posted before its decision",
                vec![
                    (LEGS, 2),
                    (STATE, CLEARED),
                    (CLEARING_AMOUNT, 8),
                    (POSTED, 8),
                    (FLAGS, NO_APPROVAL),
                ],
            ),
            (
                "posted before its decision, both legs there",
                vec![
                    (LEGS, 3),
                    (STATE, CLEARED),
                    (CLEARING_AMOUNT, 8),
                    (POSTED, 8),
                    (FLAGS, NO_APPROVAL),
                ],
            ),
            ("open", vec![(LEGS, 1), (STATE, OPEN)]),
            ("declined", vec![(LEGS, 1), (STATE, DECLINED)]),
        ] {
            let mut got = january(1, 2);
            got.put(
                got.auth(0),
                &[
                    (WINDOW_BASE, 1),
                    (WINDOW_NEXT, 2),
                    (DECISION_LOG, code.into()),
                ],
            );
            got.put(got.approval(0, 1), &fields);
            got.set(got.approval(0, 1), SETTLED_S, 1_234);
            let mut want = got.clone();
            got.tick(s);
            want.set(
                want.approval(0, 1),
                RESPONSE,
                if code == 0 { 15 } else { code.into() },
            );
            want.finish(s, 0);
            assert_table(&got, &want, &format!("{label}, entry {code}"));
        }
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-017, NC-GYM-CARD-RULES-SETTLE-018
#[test]
fn a_break_is_counted_once_for_each_account_whose_provisional_holds_differ_from_its_recorded_requests(
) {
    // Entries: (log code, legs, request_amount).
    let rows: Vec<(&str, Vec<(u64, i128, i128)>, i128, i128)> = vec![
        ("an empty window", vec![], 0, 0),
        ("one approved request, equal", vec![(1, 1, 500)], 500, 0),
        (
            "one approved request, recorded one cent higher",
            vec![(1, 1, 501)],
            500,
            1,
        ),
        (
            "one approved request, recorded one cent lower",
            vec![(1, 1, 499)],
            500,
            1,
        ),
        ("the record leg is missing", vec![(1, 0, 0)], 500, 1),
        ("only a clearing has arrived", vec![(1, 2, 0)], 500, 1),
        (
            "the record and the clearing are there",
            vec![(1, 3, 500)],
            500,
            0,
        ),
        (
            "two disagreements that cancel",
            vec![(1, 1, 600), (1, 1, 400)],
            1_000,
            0,
        ),
        (
            "two disagreements count once",
            vec![(1, 1, 600), (1, 1, 600)],
            1_000,
            1,
        ),
        (
            "declined requests do not count",
            vec![(2, 1, 70), (3, 1, 80), (4, 1, 90), (1, 1, 5)],
            5,
            0,
        ),
        (
            "a request without an entry does not count",
            vec![(0, 1, 70), (1, 1, 5)],
            5,
            0,
        ),
        (
            "sixteen approvals of the greatest amount",
            vec![(1, 1, MAX_AMOUNT); 16],
            16 * MAX_AMOUNT,
            0,
        ),
        ("the sixteenth entry counts", vec![(1, 1, 3); 16], 45, 1),
        (
            "a request beyond the log does not count",
            [vec![(1, 1, 3); 16], vec![(0, 1, 1_000)]].concat(),
            48,
            0,
        ),
        (
            "a disagreement in a window longer than the log counts",
            [vec![(1, 1, 3); 16], vec![(0, 1, 1_000)]].concat(),
            47,
            1,
        ),
    ];
    let s = JAN_1 * DAY + HOUR;
    for (label, requests, holds_window, breaks) in rows {
        for base in [0u64, 3] {
            let mut t = january(3, 20);
            t.set(0, RECON_BREAKS, 40);
            // The window is that of account 1. Account 0 agrees, account 2 never does.
            let next = base + requests.len() as u64;
            let log: Vec<u64> = requests.iter().take(16).map(|r| r.0).collect();
            t.put(
                t.auth(1),
                &[
                    (WINDOW_BASE, base.into()),
                    (WINDOW_NEXT, next.into()),
                    (DECISION_LOG, log_of(&log)),
                    (HOLDS_WINDOW, holds_window),
                ],
            );
            for (k, &(_, legs, amount)) in requests.iter().enumerate() {
                t.put(
                    t.approval(1, base + k as u64),
                    &[
                        (LEGS, legs),
                        (REQUEST_AMOUNT, amount),
                        (CLEARING_AMOUNT, (legs >> 1) * 9),
                    ],
                );
            }
            // An approval of an earlier window, still open, is no part of this one.
            for n in 0..base {
                t.put(
                    t.approval(1, n),
                    &[
                        (LEGS, 1),
                        (REQUEST_AMOUNT, 7),
                        (HOLD, 7),
                        (STATE, OPEN),
                        (RESPONSE, 1),
                    ],
                );
                t.add(t.ledger(1), CONFIRMED_HOLDS, 7);
            }
            t.put(
                t.auth(2),
                &[(WINDOW_NEXT, 1), (DECISION_LOG, 1), (HOLDS_WINDOW, 1)],
            );
            t.tick(s);
            assert_eq!(t.get(0, RECON_BREAKS), 41 + breaks, "{label}, base {base}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-017, NC-GYM-CARD-RULES-SETTLE-018, NC-GYM-CARD-RULES-SETTLE-012, NC-GYM-CARD-RULES-SETTLE-014, NC-GYM-CARD-RULES-SETTLE-059
#[test]
fn the_sum_runs_over_all_sixteen_entries_and_a_request_number_beyond_the_account_is_skipped() {
    // No stream reaches these tables: entries at or beyond `window_next`, and request numbers at or
    // beyond N = 4, whose slot ids would be those of the next account or lie outside the table.
    let s = JAN_1 * DAY + HOUR;
    for (label, next, responses) in [
        ("the window ends before request 3", 3, [1, 0]),
        ("the window ends beyond N", 40, [1, 1]),
    ] {
        let mut got = january(2, 4);
        for a in 0..2 {
            got.put(
                got.auth(a),
                &[
                    (WINDOW_BASE, 2),
                    (WINDOW_NEXT, next),
                    (DECISION_LOG, log_of(&[1; 16])),
                    (HOLDS_WINDOW, 12),
                ],
            );
            for (n, amount) in [(0, 100), (1, 100), (2, 5), (3, 7)] {
                got.put(got.approval(a, n), &[(LEGS, 1), (REQUEST_AMOUNT, amount)]);
            }
        }
        let mut want = got.clone();
        got.tick(s);
        for a in 0..2 {
            for (n, amount, response) in [(2, 5, responses[0]), (3, 7, responses[1])] {
                if response == 1 {
                    want.put(
                        want.approval(a, n),
                        &[
                            (RESPONSE, 1),
                            (STATE, OPEN),
                            (HOLD, amount),
                            (SETTLED_S, 90_000),
                        ],
                    );
                    want.add(want.ledger(a), CONFIRMED_HOLDS, amount);
                }
            }
        }
        want.finish(s, 0);
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-017, NC-GYM-CARD-RULES-WIRE-021
#[test]
fn the_count_of_breaks_wraps_at_the_width_of_its_field() {
    let mut t = january(3, 1);
    t.set(0, RECON_BREAKS, i128::from(u32::MAX) - 1);
    for a in 0..3 {
        t.put(
            t.auth(a),
            &[(WINDOW_NEXT, 1), (DECISION_LOG, 1), (HOLDS_WINDOW, 1)],
        );
    }
    t.tick(JAN_1 * DAY);
    assert_eq!(t.get(0, RECON_BREAKS), 1);
}

// @spec NC-GYM-CARD-RULES-SETTLE-019, NC-GYM-CARD-RULES-SETTLE-020, NC-GYM-CARD-RULES-SETTLE-021, NC-GYM-CARD-RULES-SETTLE-022
#[test]
fn a_window_close_empties_the_log_and_the_provisional_holds_of_every_account_and_moves_its_base() {
    let mut t = january(4, 30);
    t.open_account(0, 9, 10_000);
    t.open_account(2, 28, MAX_AMOUNT);
    for (a, base, next, log, holds) in [
        (0, 0, 16, u64::MAX / 15, 1_600),
        (1, 3, 4, 3, 0),
        (2, 7, 30, 0x1, i128::from(u32::MAX)),
        (3, 5, 5, 0, 0),
    ] {
        t.put(
            t.auth(a),
            &[
                (WINDOW_BASE, base),
                (WINDOW_NEXT, next),
                (DECISION_LOG, log.into()),
                (HOLDS_WINDOW, holds),
            ],
        );
    }
    t.tick(JAN_1 * DAY + HOUR);
    for (a, status, cycle_day, next, limit) in [
        (0, 1, 9, 16, 10_000),
        (1, 0, 0, 4, 0),
        (2, 1, 28, 30, MAX_AMOUNT),
        (3, 0, 0, 5, 0),
    ] {
        let auth = t.auth(a);
        assert_eq!(t.get(auth, DECISION_LOG), 0, "account {a}");
        assert_eq!(t.get(auth, HOLDS_WINDOW), 0, "account {a}");
        assert_eq!(t.get(auth, WINDOW_BASE), next, "account {a}");
        assert_eq!(t.get(auth, WINDOW_NEXT), next, "account {a}");
        assert_eq!(t.get(auth, STATUS), status, "account {a}");
        assert_eq!(t.get(auth, CYCLE_DAY), cycle_day, "account {a}");
        assert_eq!(t.get(auth, CREDIT_LIMIT), limit, "account {a}");
    }
}

// ---------------------------------------------------------------------------------------------
// The confirm rule and the post rule
// ---------------------------------------------------------------------------------------------

/// An approval before a step: state, legs, response, request, clearing, hold, posted, flags.
type Before = [i128; 8];
/// What the step makes of it: state, hold, posted, flags; and whether a rule applied.
type After = ([i128; 4], bool);

/// Settles one approval, request 2 of account 1 of 3, whose response is already written, and compares
/// the whole table. The account's holds move with the approval's `hold`, its balance and purchases with
/// `posted`, and the count of purchases by one when it is posted. Its neighbours are at rest.
fn settle_one(label: &str, before: Before, (after, applied): After) {
    let s = JAN_1 * DAY + 2 * HOUR + 5 * SECOND + 999_999_999;
    for opened in [true, false] {
        let mut got = january(3, 4);
        got.set(0, LAST_SETTLE_NS, (JAN_1 * DAY + HOUR).into());
        if opened {
            got.open_account(1, 20, 90_000);
        }
        let [state, legs, response, request, clearing, hold, posted, flags] = before;
        let base = if response == 0 { 2 } else { 3 };
        got.put(got.auth(1), &[(WINDOW_BASE, base), (WINDOW_NEXT, base)]);
        got.put(
            got.approval(1, 0),
            &[
                (LEGS, 1),
                (REQUEST_AMOUNT, 60),
                (STATE, OPEN),
                (RESPONSE, 1),
                (HOLD, 60),
                (SETTLED_S, 9),
            ],
        );
        got.put(
            got.approval(1, 1),
            &[(LEGS, 1), (STATE, DECLINED), (RESPONSE, 15), (SETTLED_S, 8)],
        );
        got.put(
            got.ledger(1),
            &[
                (POSTED_BALANCE, 1_000 + posted),
                (CONFIRMED_HOLDS, 60 + hold),
                (CYCLE_PURCHASES, 400 + posted),
                (CYCLE_PURCHASE_COUNT, 3),
            ],
        );
        let slot = got.approval(1, 2);
        got.put(
            slot,
            &[
                (LEGS, legs),
                (MCC, 5_411),
                (REQUEST_AMOUNT, request),
                (REQUEST_S, 11),
                (MERCHANT, 77),
                (CLEARING_AMOUNT, clearing),
                (CLEARING_S, 12),
                (STATE, state),
                (RESPONSE, response),
                (FLAGS, flags),
                (HOLD, hold),
                (POSTED, posted),
                (SETTLED_S, 7),
            ],
        );
        let mut want = got.clone();
        got.tick(s);

        want.put(
            slot,
            &[
                (STATE, after[0]),
                (HOLD, after[1]),
                (POSTED, after[2]),
                (FLAGS, after[3]),
            ],
        );
        if applied {
            want.set(slot, SETTLED_S, 86_400 + 7_205);
        }
        let ledger = want.ledger(1);
        want.add(ledger, CONFIRMED_HOLDS, after[1] - hold);
        want.add(ledger, POSTED_BALANCE, after[2] - posted);
        want.add(ledger, CYCLE_PURCHASES, after[2] - posted);
        want.add(ledger, CYCLE_PURCHASE_COUNT, i128::from(after[2] != posted));
        want.finish(s, 0);
        assert_table(&got, &want, &format!("{label} (account opened: {opened})"));
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-023, NC-GYM-CARD-RULES-SETTLE-024, NC-GYM-CARD-RULES-SETTLE-025, NC-GYM-CARD-RULES-SETTLE-030, NC-GYM-CARD-RULES-SETTLE-047, NC-GYM-CARD-RULES-WIRE-108
#[test]
fn a_recorded_and_approved_request_becomes_open_and_holds_its_whole_amount() {
    settle_one(
        "one cent",
        [PENDING, 1, 1, 1, 0, 0, 0, 0],
        ([OPEN, 1, 0, 0], true),
    );
    settle_one(
        "ordinary",
        [PENDING, 1, 1, 5_000, 0, 0, 0, 0],
        ([OPEN, 5_000, 0, 0], true),
    );
    // More than the account has left: the hold is not compared with open-to-buy.
    settle_one(
        "the greatest amount",
        [PENDING, 1, 1, MAX_AMOUNT, 0, 0, 0, 0],
        ([OPEN, MAX_AMOUNT, 0, 0], true),
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-026, NC-GYM-CARD-RULES-SETTLE-027, NC-GYM-CARD-RULES-SETTLE-047, NC-GYM-CARD-RULES-WIRE-109
#[test]
fn a_recorded_request_with_any_other_code_becomes_declined_and_holds_nothing() {
    // No stream produces 5 to 14; they are declined like the others.
    for code in 2..=15 {
        settle_one(
            &format!("code {code}"),
            [PENDING, 1, code, 5_000, 0, 0, 0, 0],
            ([DECLINED, 0, 0, 0], true),
        );
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-028, NC-GYM-CARD-RULES-SETTLE-029, NC-GYM-CARD-RULES-SETTLE-048, NC-GYM-CARD-RULES-SETTLE-058
#[test]
fn a_request_without_its_record_or_without_a_response_stays_pending() {
    for code in [0, 1, 2, 3, 4, 15] {
        settle_one(
            &format!("no leg, response {code}"),
            [PENDING, 0, code, 0, 0, 0, 0, 0],
            ([PENDING, 0, 0, 0], false),
        );
    }
    settle_one(
        "a record, no response",
        [PENDING, 1, 0, 5_000, 0, 0, 0, 0],
        ([PENDING, 0, 0, 0], false),
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-032, NC-GYM-CARD-RULES-SETTLE-033, NC-GYM-CARD-RULES-SETTLE-034, NC-GYM-CARD-RULES-SETTLE-035, NC-GYM-CARD-RULES-SETTLE-036, NC-GYM-CARD-RULES-SETTLE-037, NC-GYM-CARD-RULES-SETTLE-038, NC-GYM-CARD-RULES-SETTLE-039, NC-GYM-CARD-RULES-SETTLE-040, NC-GYM-CARD-RULES-SETTLE-047, NC-GYM-CARD-RULES-SETTLE-056, NC-GYM-CARD-RULES-WIRE-111
#[test]
fn a_clearing_of_an_open_approval_is_posted_in_full_and_releases_the_whole_hold() {
    for (label, clearing, flags) in [
        ("one cent", 1, 0),
        ("below the hold", 4_999, 0),
        ("equal to the hold", 5_000, 0),
        ("one cent above the hold", 5_001, OVER_CLEARED),
        ("the greatest amount", MAX_AMOUNT, OVER_CLEARED),
    ] {
        settle_one(
            label,
            [OPEN, 3, 1, 5_000, clearing, 5_000, 0, 0],
            ([CLEARED, 0, clearing, flags], true),
        );
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-023, NC-GYM-CARD-RULES-SETTLE-024, NC-GYM-CARD-RULES-SETTLE-025, NC-GYM-CARD-RULES-SETTLE-030, NC-GYM-CARD-RULES-SETTLE-036, NC-GYM-CARD-RULES-SETTLE-038, NC-GYM-CARD-RULES-SETTLE-039, NC-GYM-CARD-RULES-SETTLE-040, NC-GYM-CARD-RULES-SETTLE-056
#[test]
fn an_approved_request_and_its_clearing_are_confirmed_and_cleared_in_one_step() {
    for (label, clearing, flags) in [
        ("below", 4_999, 0),
        ("equal", 5_000, 0),
        ("above", 5_001, OVER_CLEARED),
    ] {
        settle_one(
            label,
            [PENDING, 3, 1, 5_000, clearing, 0, 0, 0],
            ([CLEARED, 0, clearing, flags], true),
        );
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-028, NC-GYM-CARD-RULES-SETTLE-029, NC-GYM-CARD-RULES-SETTLE-032, NC-GYM-CARD-RULES-SETTLE-033, NC-GYM-CARD-RULES-SETTLE-034, NC-GYM-CARD-RULES-SETTLE-035, NC-GYM-CARD-RULES-SETTLE-041, NC-GYM-CARD-RULES-SETTLE-042, NC-GYM-CARD-RULES-SETTLE-045, NC-GYM-CARD-RULES-SETTLE-056
#[test]
fn a_clearing_of_a_pending_request_is_posted_as_cleared_without_approval() {
    for code in [0, 1, 2, 3, 4, 15] {
        settle_one(
            &format!("no record, response {code}"),
            [PENDING, 2, code, 0, 5_000, 0, 0, 0],
            ([CLEARED, 0, 5_000, NO_APPROVAL], true),
        );
    }
    for clearing in [4_999, 5_000, 5_001] {
        settle_one(
            &format!("a record, no response, clearing {clearing}"),
            [PENDING, 3, 0, 5_000, clearing, 0, 0, 0],
            ([CLEARED, 0, clearing, NO_APPROVAL], true),
        );
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-026, NC-GYM-CARD-RULES-SETTLE-032, NC-GYM-CARD-RULES-SETTLE-033, NC-GYM-CARD-RULES-SETTLE-034, NC-GYM-CARD-RULES-SETTLE-035, NC-GYM-CARD-RULES-SETTLE-043, NC-GYM-CARD-RULES-SETTLE-044, NC-GYM-CARD-RULES-SETTLE-045, NC-GYM-CARD-RULES-SETTLE-056
#[test]
fn a_clearing_of_a_declined_request_is_posted_and_flagged_and_the_request_stays_declined() {
    for state in [PENDING, DECLINED] {
        for code in [2, 3, 4, 15] {
            for clearing in [4_999, 5_000, 5_001] {
                settle_one(
                    &format!("state {state}, code {code}, clearing {clearing}"),
                    [state, 3, code, 5_000, clearing, 0, 0, 0],
                    ([DECLINED, 0, clearing, NO_APPROVAL], true),
                );
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-031, NC-GYM-CARD-RULES-SETTLE-046, NC-GYM-CARD-RULES-SETTLE-048, NC-GYM-CARD-RULES-SETTLE-058
#[test]
fn an_approval_at_rest_is_left_alone_and_nothing_is_posted_twice() {
    for (label, before) in [
        ("open, not cleared yet", [OPEN, 1, 1, 5_000, 0, 5_000, 0, 0]),
        ("declined, no clearing", [DECLINED, 1, 2, 5_000, 0, 0, 0, 0]),
        ("cleared", [CLEARED, 3, 1, 5_000, 5_000, 0, 5_000, 0]),
        (
            "cleared above the amount",
            [CLEARED, 3, 1, 5_000, 5_001, 0, 5_001, OVER_CLEARED],
        ),
        (
            "cleared without approval",
            [CLEARED, 2, 0, 0, 5_000, 0, 5_000, NO_APPROVAL],
        ),
        (
            "the record arrived since",
            [CLEARED, 3, 0, 5_000, 5_000, 0, 5_000, NO_APPROVAL],
        ),
        (
            "the approval arrived since",
            [CLEARED, 2, 1, 0, 5_000, 0, 5_000, NO_APPROVAL],
        ),
        (
            "record and approval arrived since",
            [CLEARED, 3, 1, 4_000, 5_000, 0, 5_000, NO_APPROVAL],
        ),
        (
            "record and decline arrived since",
            [CLEARED, 3, 2, 4_000, 5_000, 0, 5_000, NO_APPROVAL],
        ),
        (
            "declined and posted",
            [DECLINED, 3, 15, 5_000, 5_000, 0, 5_000, NO_APPROVAL],
        ),
    ] {
        settle_one(
            label,
            before,
            ([before[0], before[5], before[6], before[7]], false),
        );
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-030, NC-GYM-CARD-RULES-SETTLE-031, NC-GYM-CARD-RULES-SETTLE-046
#[test]
fn legs_that_arrive_windows_apart_are_settled_one_step_at_a_time() {
    let at = |k: u64| JAN_1 * DAY + k * HOUR;
    let mut t = january(1, 3);
    t.open_account(0, 28, 10_000);
    let (first, second) = (t.approval(0, 0), t.approval(0, 1));
    let view =
        |t: &Table, slot| [STATE, RESPONSE, HOLD, POSTED, FLAGS, SETTLED_S].map(|f| t.get(slot, f));

    // Window 1: both decisions, approved for 9,000 and 500; no record. Request 1 is cleared already.
    t.put(
        t.auth(0),
        &[
            (WINDOW_NEXT, 2),
            (DECISION_LOG, 0x11),
            (HOLDS_WINDOW, 9_500),
        ],
    );
    t.clearing(0, 1, 500);
    t.tick(at(1));
    assert_eq!(view(&t, first), [PENDING, 1, 0, 0, 0, 0]);
    assert_eq!(view(&t, second), [CLEARED, 1, 0, 500, NO_APPROVAL, 90_000]);
    assert_eq!(
        t.get(t.auth(0), OPEN_TO_BUY),
        9_500,
        "an approval without a record holds nothing"
    );
    assert_eq!(t.get(0, RECON_BREAKS), 1);

    // Window 2: both records, the first for more than the account has left.
    t.put(first, &[(LEGS, 1), (REQUEST_AMOUNT, 12_000)]);
    t.put(second, &[(LEGS, 3), (REQUEST_AMOUNT, 500)]);
    t.tick(at(2));
    assert_eq!(view(&t, first), [OPEN, 1, 12_000, 0, 0, 93_600]);
    assert_eq!(view(&t, second), [CLEARED, 1, 0, 500, NO_APPROVAL, 90_000]);
    assert_eq!(t.get(t.ledger(0), CONFIRMED_HOLDS), 12_000);
    assert_eq!(t.get(t.auth(0), OPEN_TO_BUY), -2_500);
    assert_eq!(t.get(0, RECON_BREAKS), 1);

    // Window 3: the clearing of the first.
    t.clearing(0, 0, 11_000);
    t.tick(at(3));
    assert_eq!(view(&t, first), [CLEARED, 1, 0, 11_000, 0, 97_200]);
    let ledger = t.ledger(0);
    assert_eq!(t.get(ledger, CONFIRMED_HOLDS), 0);
    assert_eq!(t.get(ledger, POSTED_BALANCE), 11_500);
    assert_eq!(t.get(ledger, CYCLE_PURCHASE_COUNT), 2);
    assert_eq!(t.get(t.auth(0), OPEN_TO_BUY), -1_500);

    // Window 4: nothing.
    let mut want = t.clone();
    t.tick(at(4));
    want.finish(at(4), 0);
    assert_table(&t, &want, "a window without records");
}

// @spec NC-GYM-CARD-RULES-WIRE-016, NC-GYM-CARD-RULES-WIRE-014, NC-GYM-CARD-RULES-WIRE-022, NC-GYM-CARD-RULES-SETTLE-047
#[test]
fn the_stored_second_of_a_step_counts_from_one_day_before_the_range_and_is_truncated() {
    for (label, start_day, days, after_start, settled_s) in [
        ("the start of the range", JAN_1, 31, 0, 86_400),
        (
            "the last nanosecond of a second",
            JAN_1,
            31,
            SECOND - 1,
            86_400,
        ),
        ("a whole second", JAN_1, 31, SECOND, 86_401),
        ("the end of January", JAN_1, 31, 31 * DAY, 32 * 86_400),
        ("the earliest range", 1, 1, 0, 86_400),
        (
            "the end of the longest early range",
            1,
            3_660,
            3_660 * DAY,
            316_310_400,
        ),
        (
            "the end of the longest late range",
            60_000,
            3_660,
            3_660 * DAY,
            316_310_400,
        ),
        (
            "just before it",
            60_000,
            3_660,
            3_660 * DAY - 1,
            316_310_399,
        ),
    ] {
        let mut t = Table::new(1, 1, start_day, days);
        t.clearing(0, 0, 10);
        t.tick(start_day * DAY + after_start);
        assert_eq!(t.get(t.approval(0, 0), SETTLED_S), settled_s, "{label}");
        assert_eq!(t.get(0, DAYS_CLOSED), (after_start / DAY).into(), "{label}");
    }
}

// ---------------------------------------------------------------------------------------------
// Open-to-buy, bounds and wrapping
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-050, NC-GYM-CARD-RULES-SETTLE-033
#[test]
fn the_open_to_buy_of_every_account_is_derived_again_at_every_step() {
    let mut t = january(4, 2);
    t.open_account(0, 5, 10_000);
    t.open_account(1, 5, 10_000);
    t.open_account(3, 5, 10_000);
    t.set(t.auth(0), OPEN_TO_BUY, -77); // stale, and nothing else to do for the account
    t.clearing(1, 0, 25_000); // over the limit
    t.clearing(2, 1, 300); // an account that is not open
    t.put(
        t.auth(3),
        &[(WINDOW_NEXT, 1), (DECISION_LOG, 1), (HOLDS_WINDOW, 4_000)],
    );
    t.put(t.approval(3, 0), &[(LEGS, 1), (REQUEST_AMOUNT, 4_000)]);
    t.tick(JAN_1 * DAY + HOUR);
    for (a, want) in [(0, 10_000), (1, -15_000), (2, -300), (3, 6_000)] {
        assert_eq!(t.get(t.auth(a), OPEN_TO_BUY), want, "account {a}");
    }
    assert_eq!(t.get(t.auth(2), STATUS), 0);
    assert_eq!(t.get(t.ledger(2), POSTED_BALANCE), 300);
}

// @spec NC-GYM-CARD-RULES-WIRE-023, NC-GYM-CARD-RULES-WIRE-024, NC-GYM-CARD-RULES-SETTLE-025, NC-GYM-CARD-RULES-SETTLE-035
#[test]
fn an_account_can_hold_and_then_post_the_greatest_amount_on_every_request_it_can_have() {
    let all = 65_535 * MAX_AMOUNT;
    let mut t = january(1, 65_535);
    t.open_account(0, 1, MAX_AMOUNT);
    t.put(t.auth(0), &[(WINDOW_BASE, 65_535), (WINDOW_NEXT, 65_535)]);
    for n in 0..65_535 {
        t.put(
            t.approval(0, n),
            &[(LEGS, 1), (REQUEST_AMOUNT, MAX_AMOUNT), (RESPONSE, 1)],
        );
    }
    let ledger = t.ledger(0);
    t.tick(JAN_1 * DAY + HOUR);
    assert_eq!(
        (
            t.get(ledger, CONFIRMED_HOLDS),
            t.get(ledger, POSTED_BALANCE)
        ),
        (all, 0)
    );
    assert_eq!(t.get(t.auth(0), OPEN_TO_BUY), MAX_AMOUNT - all);
    assert_eq!(t.get(t.auth(0), HOLDS_WINDOW), 0);

    for n in 0..65_535 {
        t.clearing(0, n, MAX_AMOUNT);
    }
    t.tick(JAN_1 * DAY + 2 * HOUR);
    assert_eq!(
        (
            t.get(ledger, CONFIRMED_HOLDS),
            t.get(ledger, POSTED_BALANCE)
        ),
        (0, all)
    );
    assert_eq!(t.get(ledger, CYCLE_PURCHASES), all);
    assert_eq!(t.get(ledger, CYCLE_PURCHASE_COUNT), 65_535);
    assert_eq!(t.get(t.auth(0), OPEN_TO_BUY), MAX_AMOUNT - all);

    t.tick((JAN_1 + 1) * DAY);
    let statement = t.statement(0, 0);
    assert_eq!(
        (t.get(statement, PURCHASES), t.get(statement, NEW_BALANCE)),
        (all, all)
    );
    assert_eq!(t.get(statement, PURCHASE_COUNT), 65_535);
}

// @spec NC-GYM-CARD-RULES-WIRE-021
#[test]
fn sums_wrap_at_the_width_of_the_field_they_are_stored_in() {
    // No stream reaches these values; the rule for them is stated all the same.
    let (low, high) = (i128::from(i64::MIN), i128::from(i64::MAX));
    let mut t = january(1, 2);
    t.set(t.auth(0), CREDIT_LIMIT, 5);
    let ledger = t.ledger(0);
    t.put(
        ledger,
        &[
            (POSTED_BALANCE, high),
            (CONFIRMED_HOLDS, high - 1),
            (CYCLE_PURCHASES, high - 2),
            (CYCLE_PURCHASE_COUNT, 65_535),
            (CYCLES_CLOSED, 0),
        ],
    );
    t.clearing(0, 0, 10);
    t.put(t.auth(0), &[(WINDOW_BASE, 2), (WINDOW_NEXT, 2)]);
    t.put(t.approval(0, 0), &[(RESPONSE, 1)]);
    t.put(
        t.approval(0, 1),
        &[(RESPONSE, 1), (LEGS, 1), (REQUEST_AMOUNT, 4)],
    );
    t.tick(JAN_1 * DAY);
    assert_eq!(t.get(ledger, POSTED_BALANCE), low + 9);
    assert_eq!(t.get(ledger, CONFIRMED_HOLDS), low + 2);
    assert_eq!(t.get(ledger, CYCLE_PURCHASES), low + 7);
    assert_eq!(t.get(ledger, CYCLE_PURCHASE_COUNT), 0);
    assert_eq!(t.get(ledger, CYCLES_CLOSED), 0, "no carry into a neighbour");
    // 5 − (low + 9) − (low + 2) = −6 − 2 low, and 2 low is 0 modulo 2^64.
    assert_eq!(t.get(t.auth(0), OPEN_TO_BUY), -6);
}

// ---------------------------------------------------------------------------------------------
// The whole step: order and untouched bytes
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-STMT-025, NC-GYM-CARD-RULES-STMT-035
#[test]
fn one_step_closes_the_window_then_confirms_then_posts_then_cuts_the_statement_then_derives_open_to_buy(
) {
    let s = (JAN_1 + 1) * DAY;
    let mut got = january(2, 4);
    got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
    got.open_account(1, 1, 50_000);
    // Approved and cleared in this window; approved and open; declined and cleared all the same.
    got.put(
        got.auth(1),
        &[
            (WINDOW_NEXT, 3),
            (DECISION_LOG, 0x211),
            (HOLDS_WINDOW, 30_000),
        ],
    );
    for (n, legs, request, clearing) in [
        (0, 3, 20_000, 21_000),
        (1, 1, 10_000, 0),
        (2, 3, 40_000, 500),
    ] {
        got.put(
            got.approval(1, n),
            &[
                (LEGS, legs),
                (REQUEST_AMOUNT, request),
                (CLEARING_AMOUNT, clearing),
            ],
        );
    }
    let mut want = got.clone();
    got.tick(s);
    for (n, state, response, flags, hold, posted) in [
        (0, CLEARED, 1, OVER_CLEARED, 0, 21_000),
        (1, OPEN, 1, 0, 10_000, 0),
        (2, DECLINED, 2, NO_APPROVAL, 0, 500),
    ] {
        want.put(
            want.approval(1, n),
            &[
                (STATE, state),
                (RESPONSE, response),
                (FLAGS, flags),
                (HOLD, hold),
                (POSTED, posted),
                (SETTLED_S, 172_800),
            ],
        );
    }
    want.put(
        want.ledger(1),
        &[
            (POSTED_BALANCE, 21_500),
            (CONFIRMED_HOLDS, 10_000),
            (CYCLES_CLOSED, 1),
        ],
    );
    want.put(
        want.statement(1, 0),
        &[
            (PURCHASES, 21_500),
            (NEW_BALANCE, 21_500),
            (CLOSING_DAY, 21_184),
            (CUT_DAY, 21_185),
            (DUE_DAY, 21_207),
            (PURCHASE_COUNT, 2),
            (CUT, 1),
        ],
    );
    want.finish(s, 1);
    assert_eq!(want.get(want.auth(1), OPEN_TO_BUY), 18_500);
    assert_table(&got, &want, "the step at midnight");
}

/// Fills every byte that no step may write, reserved bytes included, with a pattern.
fn fill_untouchable(t: &mut Table) {
    let slots = (t.bytes.len() / 64) as u64;
    for slot in 0..slots {
        let bytes: Vec<usize> = match t.kind(slot).split('(').next().unwrap() {
            "WORLD" => (32..64).collect(),
            "AUTH" => (6..8).chain(32..64).collect(),
            "LEDGER" => (28..64).collect(),
            "STATEMENT" => (41..64).collect(),
            _ => (1..4).chain(8..16).chain(20..48).chain(51..52).collect(),
        };
        for b in bytes {
            t.bytes[64 * slot as usize + b] = 0x80 | (b as u8) ^ (slot as u8 & 0x3F);
        }
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-049, NC-GYM-CARD-RULES-SETTLE-057, NC-GYM-CARD-RULES-SETTLE-058, NC-GYM-CARD-RULES-SETTLE-022, NC-GYM-CARD-RULES-WIRE-102, NC-GYM-CARD-RULES-WIRE-103, NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-WIRE-106, NC-GYM-CARD-RULES-WIRE-110
#[test]
fn a_step_changes_no_byte_outside_the_fields_that_settlement_owns() {
    // January to March: C = 3. The step closes 1 January only, for accounts 0 and 1.
    let mut before = Table::new(4, 4, JAN_1, 90);
    for a in 0..2 {
        before.open_account(a, 1, 50_000);
    }
    before.open_account(2, 2, 50_000);
    for a in 0..3 {
        before.put(
            before.auth(a),
            &[(WINDOW_NEXT, 3), (DECISION_LOG, 0x121), (HOLDS_WINDOW, 1)],
        );
        for (n, legs) in [(0, 3), (1, 3), (2, 1), (3, 2)] {
            before.put(
                before.approval(a, n),
                &[
                    (LEGS, legs),
                    (REQUEST_AMOUNT, 900),
                    (CLEARING_AMOUNT, 1_000),
                ],
            );
        }
    }
    // Account 3 has nothing to settle, but odd values on its ledger.
    before.put(
        before.ledger(3),
        &[
            (POSTED_BALANCE, 5),
            (CONFIRMED_HOLDS, 6),
            (CYCLE_PURCHASES, 4),
            (CYCLE_PURCHASE_COUNT, 1),
        ],
    );
    fill_untouchable(&mut before);
    let mut after = before.clone();
    after.tick((JAN_1 + 1) * DAY);

    let cut = [before.statement(0, 0), before.statement(1, 0)];
    for (slot, b) in before.differences(&after) {
        let kind = before.kind(slot);
        let allowed = match kind.split('(').next().unwrap() {
            "WORLD" => b < 24 || (28..32).contains(&b),
            "AUTH" => (2..4).contains(&b) || (8..24).contains(&b) || (28..32).contains(&b),
            "LEDGER" => b < 28 && slot != before.ledger(3),
            "STATEMENT" => b <= 40 && cut.contains(&slot),
            _ => (48..51).contains(&b) || (52..64).contains(&b),
        };
        assert!(allowed, "{kind} byte {b} changed");
    }
    // The step did its work beside the pattern.
    for a in 0..3 {
        assert_eq!(after.get(after.ledger(a), POSTED_BALANCE), 3_000);
        assert_eq!(after.get(after.ledger(a), CONFIRMED_HOLDS), 900);
    }
    for slot in cut {
        assert_eq!(
            (after.get(slot, CUT), after.get(slot, PURCHASES)),
            (1, 3_000)
        );
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-058
#[test]
fn an_account_with_nothing_to_settle_keeps_its_ledger_while_its_neighbours_settle() {
    let s = JAN_1 * DAY + HOUR;
    let mut got = january(3, 2);
    got.put(
        got.ledger(1),
        &[
            (POSTED_BALANCE, 123),
            (CONFIRMED_HOLDS, 45),
            (CYCLE_PURCHASES, 67),
            (CYCLES_CLOSED, 1),
            (CYCLE_PURCHASE_COUNT, 2),
        ],
    );
    // A window passes over a request of account 1 of which no leg has arrived.
    got.put(got.auth(1), &[(WINDOW_NEXT, 1)]);
    got.clearing(0, 1, 10);
    got.clearing(2, 0, 20);
    let before = got.clone();
    got.tick(s);
    let ledger = 64 * got.ledger(1) as usize;
    assert_eq!(
        got.bytes[ledger..ledger + 64],
        before.bytes[ledger..ledger + 64]
    );
    assert_eq!(got.get(got.ledger(0), POSTED_BALANCE), 10);
    assert_eq!(got.get(got.ledger(2), POSTED_BALANCE), 20);
}

// ---------------------------------------------------------------------------------------------
// The day boundary: closed days and cycle closes
// ---------------------------------------------------------------------------------------------

/// 28 open accounts, account `a` with cycle day `a + 1`, one approval each.
fn one_account_per_cycle_day(start_day: u64, days: u32) -> Table {
    let mut t = Table::new(28, 1, start_day, days);
    for a in 0..28 {
        t.open_account(a, a + 1, 1_000);
    }
    t
}

// @spec NC-GYM-CARD-RULES-STMT-001, NC-GYM-CARD-RULES-STMT-002, NC-GYM-CARD-RULES-STMT-003, NC-GYM-CARD-RULES-STMT-005, NC-GYM-CARD-RULES-STMT-007, NC-GYM-CARD-RULES-WIRE-014
#[test]
fn a_step_closes_exactly_the_days_between_the_last_step_and_its_own_day() {
    let start = JAN_1 * DAY;
    // `closed`: the closed days as days of January, first and one past the last.
    for (label, last, s, closed) in [
        ("the first step at the start", 0, start, 1..1),
        (
            "the first step late on the first day",
            0,
            start + DAY - 1,
            1..1,
        ),
        ("the first step a day late", 0, start + DAY, 1..2),
        (
            "the first step in the middle of the fourth day",
            0,
            start + 3 * DAY + 5 * HOUR,
            1..4,
        ),
        (
            "within a day",
            start + 9 * DAY,
            start + 9 * DAY + HOUR,
            10..10,
        ),
        (
            "up to the last nanosecond of a day",
            start + 9 * DAY,
            start + 10 * DAY - 1,
            10..10,
        ),
        (
            "to midnight, from the hour before",
            start + 10 * DAY - HOUR,
            start + 10 * DAY,
            10..11,
        ),
        (
            "to midnight, from the nanosecond before",
            start + 10 * DAY - 1,
            start + 10 * DAY,
            10..11,
        ),
        (
            "from midnight to midnight",
            start + 9 * DAY,
            start + 10 * DAY,
            10..11,
        ),
        (
            "past midnight",
            start + 10 * DAY - HOUR,
            start + 10 * DAY + HOUR,
            10..11,
        ),
        (
            "several days",
            start + 9 * DAY + HOUR,
            start + 14 * DAY + 1,
            10..15,
        ),
        (
            "days that no cycle ends on",
            start + 28 * DAY,
            start + 30 * DAY,
            29..31,
        ),
        (
            "the last hour of the range",
            start + 31 * DAY - HOUR,
            start + 31 * DAY,
            31..32,
        ),
        ("the whole range at once", 0, start + 31 * DAY, 1..32),
    ] {
        let mut got = one_account_per_cycle_day(JAN_1, 31);
        got.put(0, &[(LAST_SETTLE_NS, last.into()), (DAYS_CLOSED, 100)]);
        let mut want = got.clone();
        got.tick(s);
        for dom in closed.clone().filter(|&dom| dom <= 28) {
            let cut_day = s / DAY;
            want.set(want.ledger(dom - 1), CYCLES_CLOSED, 1);
            want.put(
                want.statement(dom - 1, 0),
                &[
                    (CLOSING_DAY, (JAN_1 + dom - 1).into()),
                    (CUT_DAY, cut_day.into()),
                    (DUE_DAY, due_by_search(dom, cut_day).into()),
                    (CUT, 1),
                ],
            );
        }
        want.finish(s, (closed.end - closed.start).into());
        assert_table(&got, &want, label);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-015, NC-GYM-CARD-RULES-STMT-005, NC-GYM-CARD-RULES-STMT-007, NC-GYM-CARD-RULES-STMT-010, NC-GYM-CARD-RULES-STMT-011, NC-GYM-CARD-RULES-STMT-021, NC-GYM-CARD-RULES-STMT-031, NC-GYM-CARD-RULES-STMT-032
#[test]
fn every_cycle_day_closes_once_in_every_month_also_in_leap_years_and_in_the_year_2100() {
    for (first, past_the_last) in [
        (date(1970, 2, 1), date(1973, 4, 1)),
        (date(1999, 12, 1), date(2001, 4, 1)),
        (date(2027, 1, 1), date(2029, 1, 1)),
        (date(2099, 12, 1), date(2101, 1, 1)),
        (date(2134, 1, 1), date(2134, 4, 1)),
    ] {
        let mut t = one_account_per_cycle_day(first, (past_the_last - first) as u32);
        let mut cut = 0;
        for day in first..past_the_last {
            t.tick((day + 1) * DAY);
            cut += i128::from(calendar(day).2 <= 28);
            let closed: i128 = (0..28).map(|a| t.get(t.ledger(a), CYCLES_CLOSED)).sum();
            assert_eq!(closed, cut, "cycles closed up to {:?}", calendar(day));
        }
        let (y0, m0, _) = calendar(first);
        for a in 0..28 {
            assert_eq!(t.get(t.ledger(a), CYCLES_CLOSED), t.cycles.into());
            for c in 0..t.cycles {
                let months = m0 - 1 + c;
                let closing_day = date(y0 + months / 12, months % 12 + 1, a + 1);
                let slot = t.statement(a, c);
                let at = calendar(closing_day);
                assert_eq!(t.get(slot, CUT), 1, "{at:?}");
                assert_eq!(t.get(slot, CYCLE_INDEX), c.into(), "{at:?}");
                assert_eq!(t.get(slot, CLOSING_DAY), closing_day.into(), "{at:?}");
                assert_eq!(t.get(slot, CUT_DAY), i128::from(closing_day) + 1, "{at:?}");
                let due_day = t.get(slot, DUE_DAY);
                assert_eq!(
                    due_day,
                    due_by_search(a + 1, closing_day + 1).into(),
                    "{at:?}"
                );
                let distance = due_day - i128::from(closing_day);
                assert!(
                    (23..=26).contains(&distance),
                    "{at:?}: due after {distance} days"
                );
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-010, NC-GYM-CARD-RULES-STMT-005
#[test]
fn a_range_that_cuts_two_months_closes_each_account_once_and_leaves_its_second_statement_empty() {
    // 16 January to 15 February 2028: C = 2, one close per account.
    let start_day = JAN_1 + 15;
    for one_step in [true, false] {
        let mut t = one_account_per_cycle_day(start_day, 31);
        assert_eq!(t.cycles, 2);
        for day in start_day..start_day + 31 {
            if !one_step || day == start_day + 30 {
                t.tick((day + 1) * DAY);
            }
        }
        for a in 0..28 {
            assert_eq!(t.get(t.ledger(a), CYCLES_CLOSED), 1);
            let month = if a + 1 >= 16 { 1 } else { 2 };
            assert_eq!(
                t.get(t.statement(a, 0), CLOSING_DAY),
                date(2028, month, a + 1).into()
            );
            let second = 64 * t.statement(a, 1) as usize;
            assert!(t.bytes[second..second + 64].iter().all(|&b| b == 0));
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-010
#[test]
fn an_account_that_has_cut_all_its_statements_closes_no_further_cycle() {
    // No stream reaches this table: C = 1 and one cycle closed already. The step closes 10 January,
    // the account's cycle day.
    let s = (JAN_1 + 10) * DAY;
    let mut got = january(2, 1);
    got.open_account(0, 10, 1_000);
    got.set(0, LAST_SETTLE_NS, (s - HOUR).into());
    got.put(
        got.ledger(0),
        &[
            (CYCLES_CLOSED, 1),
            (POSTED_BALANCE, 50),
            (CYCLE_PURCHASES, 50),
        ],
    );
    let mut want = got.clone();
    got.tick(s);
    want.finish(s, 1);
    assert_table(&got, &want, "cycles_closed = C");
}

// @spec NC-GYM-CARD-RULES-STMT-006, NC-GYM-CARD-RULES-STMT-008
#[test]
fn a_cycle_closes_for_an_account_that_is_open_at_the_step_and_for_no_other() {
    // One step closes 1 to 20 January. An opening leaves no trace of its time: an account opened in
    // this window takes part in every closed day.
    let s = (JAN_1 + 20) * DAY;
    let mut t = january(3, 1);
    t.open_account(0, 4, 1_000);
    t.set(t.auth(1), CYCLE_DAY, 4); // not open
    t.clearing(1, 0, 600);
    t.open_account(2, 21, 1_000);
    t.tick(s);
    assert_eq!(
        [0, 1, 2].map(|a| t.get(t.ledger(a), CYCLES_CLOSED)),
        [1, 0, 0]
    );
    assert_eq!(t.get(t.statement(0, 0), CLOSING_DAY), i128::from(JAN_1) + 3);
    for slot in [t.statement(1, 0), t.statement(2, 0)] {
        let at = 64 * slot as usize;
        assert!(t.bytes[at..at + 64].iter().all(|&b| b == 0));
    }
    assert_eq!(
        t.get(t.ledger(1), CYCLE_PURCHASES),
        600,
        "kept for the first statement"
    );
}

// @spec NC-GYM-CARD-RULES-STMT-009, NC-GYM-CARD-RULES-STMT-012, NC-GYM-CARD-RULES-STMT-013, NC-GYM-CARD-RULES-STMT-014, NC-GYM-CARD-RULES-STMT-015, NC-GYM-CARD-RULES-STMT-016, NC-GYM-CARD-RULES-STMT-017, NC-GYM-CARD-RULES-STMT-018, NC-GYM-CARD-RULES-STMT-019, NC-GYM-CARD-RULES-STMT-020, NC-GYM-CARD-RULES-STMT-021, NC-GYM-CARD-RULES-STMT-022, NC-GYM-CARD-RULES-STMT-023, NC-GYM-CARD-RULES-STMT-024
#[test]
fn a_cycle_close_copies_the_ledger_to_the_next_statement_and_empties_the_cycle() {
    // March 2028 of a year: account 1 closes its cycle `c` on the 10th; the step is at 13:00 on the 12th.
    let closing_day = date(2028, 3, 10);
    let s = date(2028, 3, 12) * DAY + 13 * HOUR;
    for (c, previous) in [(0u64, 0), (1, 777), (2, -5), (11, 1 << 42)] {
        let mut got = Table::new(3, 2, JAN_1, 366);
        got.set(0, LAST_SETTLE_NS, (closing_day * DAY + HOUR).into());
        got.open_account(1, 10, 50_000);
        got.put(
            got.ledger(1),
            &[
                (POSTED_BALANCE, 9_000),
                (CONFIRMED_HOLDS, 250),
                (CYCLE_PURCHASES, 1_234),
                (CYCLES_CLOSED, c.into()),
                (CYCLE_PURCHASE_COUNT, 6),
            ],
        );
        if c > 0 {
            // Deliberately not `posted_balance − cycle_purchases`: the value is read from the slot.
            got.put(
                got.statement(1, c - 1),
                &[(NEW_BALANCE, previous), (PREVIOUS_BALANCE, 31), (CUT, 1)],
            );
        } else {
            // The slot before `statement(1, 0)` belongs to another account.
            got.put(got.statement(0, 11), &[(NEW_BALANCE, 55_555), (CUT, 1)]);
        }
        let mut want = got.clone();
        got.tick(s);
        want.put(
            want.ledger(1),
            &[
                (CYCLE_PURCHASES, 0),
                (CYCLE_PURCHASE_COUNT, 0),
                (CYCLES_CLOSED, i128::from(c) + 1),
            ],
        );
        want.put(
            want.statement(1, c),
            &[
                (PREVIOUS_BALANCE, previous),
                (PURCHASES, 1_234),
                (NEW_BALANCE, 9_000),
                (CLOSING_DAY, closing_day.into()),
                (CUT_DAY, i128::from(closing_day) + 2),
                (DUE_DAY, date(2028, 4, 5).into()),
                (PURCHASE_COUNT, 6),
                (CYCLE_INDEX, c.into()),
                (CUT, 1),
            ],
        );
        want.finish(s, 2);
        assert_table(&got, &want, &format!("cycle {c}"));
    }
}

// @spec NC-GYM-CARD-RULES-STMT-011, NC-GYM-CARD-RULES-STMT-006
#[test]
fn a_statement_is_cut_for_an_open_account_with_nothing_on_it() {
    let s = (JAN_1 + 1) * DAY;
    let mut got = january(2, 1);
    got.open_account(0, 1, 1_000);
    got.set(got.auth(1), CYCLE_DAY, 1);
    let mut want = got.clone();
    got.tick(s);
    want.set(want.ledger(0), CYCLES_CLOSED, 1);
    want.put(
        want.statement(0, 0),
        &[
            (CLOSING_DAY, 21_184),
            (CUT_DAY, 21_185),
            (DUE_DAY, 21_207),
            (CUT, 1),
        ],
    );
    want.finish(s, 1);
    assert_table(&got, &want, "a zero balance");
}

// @spec NC-GYM-CARD-RULES-STMT-004, NC-GYM-CARD-RULES-STMT-005, NC-GYM-CARD-RULES-STMT-008, NC-GYM-CARD-RULES-STMT-017, NC-GYM-CARD-RULES-STMT-022, NC-GYM-CARD-RULES-STMT-025, NC-GYM-CARD-RULES-STMT-026, NC-GYM-CARD-RULES-STMT-035
#[test]
fn a_step_that_closes_several_cycles_puts_its_postings_on_the_first_statement_and_the_balance_on_all(
) {
    // 1 January to 9 April 2028, C = 4, settled by one TICK at 03:00 on 2 April.
    let s = date(2028, 4, 2) * DAY + 3 * HOUR;
    let mut got = Table::new(3, 3, JAN_1, 100);
    assert_eq!(got.cycles, 4);
    got.open_account(0, 1, 50_000); // closes four times
    got.open_account(1, 28, 50_000); // closes three times
    got.open_account(2, 1, 50_000); // shares its cycle day with account 0
    for a in 0..3 {
        got.clearing(a, 0, 1_000);
        got.clearing(a, 2, 70);
        // Stamped after every closed day.
        got.set(got.approval(a, 2), CLEARING_S, 93 * 86_400 + 100);
    }
    let mut want = got.clone();
    got.tick(s);
    for (a, closes, due_day) in [
        (0, 4, date(2028, 4, 24)),
        (1, 3, date(2028, 4, 23)),
        (2, 4, date(2028, 4, 24)),
    ] {
        for (n, posted) in [(0, 1_000), (2, 70)] {
            want.put(
                want.approval(a, n),
                &[
                    (STATE, CLEARED),
                    (FLAGS, NO_APPROVAL),
                    (POSTED, posted),
                    (SETTLED_S, 93 * 86_400 + 10_800),
                ],
            );
        }
        want.put(
            want.ledger(a),
            &[(POSTED_BALANCE, 1_070), (CYCLES_CLOSED, closes)],
        );
        for c in 0..closes as u64 {
            let (previous, purchases, count) = if c == 0 { (0, 1_070, 2) } else { (1_070, 0, 0) };
            want.put(
                want.statement(a, c),
                &[
                    (PREVIOUS_BALANCE, previous),
                    (PURCHASES, purchases),
                    (NEW_BALANCE, 1_070),
                    (
                        CLOSING_DAY,
                        date(2028, c + 1, if a == 1 { 28 } else { 1 }).into(),
                    ),
                    (CUT_DAY, date(2028, 4, 2).into()),
                    (DUE_DAY, due_day.into()),
                    (PURCHASE_COUNT, count),
                    (CYCLE_INDEX, c.into()),
                    (CUT, 1),
                ],
            );
        }
    }
    want.finish(s, 92);
    assert_table(&got, &want, "four months in one step");
}

// @spec NC-GYM-CARD-RULES-STMT-027, NC-GYM-CARD-RULES-STMT-028, NC-GYM-CARD-RULES-STMT-012, NC-GYM-CARD-RULES-STMT-013
#[test]
fn each_statement_lists_what_was_posted_since_the_one_before_and_later_purchases_stay_on_the_ledger(
) {
    // January and February 2028, cycle day 10. Each amount is a different power of two.
    let mut t = Table::new(1, 6, JAN_1, 60);
    t.open_account(0, 10, 50_000);
    let at = |m, d, h| date(2028, m, d) * DAY + h * HOUR;
    let mut first_cut = Vec::new();
    for (n, amount, s) in [
        (0, 100, at(1, 5, 7)),
        (1, 200, at(1, 11, 0)), // the step that cuts the first statement
        (2, 400, at(1, 11, 1)),
        (3, 800, at(2, 11, 0)), // the step that cuts the second
        (4, 1_600, at(2, 20, 5)),
        (5, 3_200, at(3, 1, 0)), // the end of the range
    ] {
        t.clearing(0, n, amount);
        t.tick(s);
        let slot = 64 * t.statement(0, 0) as usize;
        if n == 1 {
            first_cut = t.bytes[slot..slot + 64].to_vec();
        } else if n > 1 {
            assert_eq!(
                t.bytes[slot..slot + 64],
                first_cut[..],
                "a cut statement does not change"
            );
        }
    }
    let view =
        |slot| [PREVIOUS_BALANCE, PURCHASES, NEW_BALANCE, PURCHASE_COUNT].map(|f| t.get(slot, f));
    assert_eq!(view(t.statement(0, 0)), [0, 300, 300, 2]);
    assert_eq!(view(t.statement(0, 1)), [300, 1_200, 1_500, 2]);
    let ledger = t.ledger(0);
    assert_eq!(t.get(ledger, CYCLES_CLOSED), 2);
    assert_eq!(t.get(ledger, CYCLE_PURCHASES), 4_800);
    assert_eq!(t.get(ledger, CYCLE_PURCHASE_COUNT), 2);
    assert_eq!(t.get(ledger, POSTED_BALANCE), 6_300);
    assert_eq!(t.get(0, DAYS_CLOSED), 60);
    assert_eq!(t.get(0, WINDOWS_SETTLED), 6);
}

// ---------------------------------------------------------------------------------------------
// The due date
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-STMT-031, NC-GYM-CARD-RULES-STMT-032
#[test]
fn the_due_date_is_the_first_fixed_day_of_the_month_at_least_21_days_after_the_cut() {
    // (cycle day, closing day, cut day, due day), as epoch days worked out by hand.
    for (label, cycle_day, closing_day, cut_day, due_day) in [
        ("1 January 2028, due on the 24th", 1, 21_184, 21_185, 21_207),
        ("5 January 2028, due on the 28th", 5, 21_188, 21_189, 21_211),
        (
            "6 January 2028, due on 1 February",
            6,
            21_189,
            21_190,
            21_215,
        ),
        (
            "7 January 2028, due on 2 February",
            7,
            21_190,
            21_191,
            21_216,
        ),
        (
            "28 January 2028, due on 23 February",
            28,
            21_211,
            21_212,
            21_237,
        ),
        (
            "5 February 2028, due on the 28th",
            5,
            21_219,
            21_220,
            21_242,
        ),
        ("6 February 2028, due on 1 March", 6, 21_220, 21_221, 21_244),
        (
            "28 February 2028, cut on the 29th, due on 23 March",
            28,
            21_242,
            21_243,
            21_266,
        ),
        ("6 February 2027, due on 1 March", 6, 20_855, 20_856, 20_878),
        (
            "28 February 2027, cut on 1 March, due on the 23rd",
            28,
            20_877,
            20_878,
            20_900,
        ),
        ("6 February 2100, due on 1 March", 6, 47_518, 47_519, 47_541),
        (
            "cut late, exactly 21 days before the 24th",
            1,
            21_184,
            21_186,
            21_207,
        ),
        (
            "cut late, 20 days before the 24th",
            1,
            21_184,
            21_187,
            21_238,
        ),
        (
            "cut late, 21 days before 28 February 2028",
            5,
            21_219,
            21_221,
            21_242,
        ),
        (
            "cut late, 21 days before 29 February 2028",
            5,
            21_219,
            21_222,
            21_271,
        ),
        (
            "cut late, 21 days before 5 January 2029",
            10,
            21_528,
            21_533,
            21_554,
        ),
        (
            "cut late, 21 days before 6 January 2029",
            10,
            21_528,
            21_534,
            21_585,
        ),
    ] {
        for (time, into_the_day, days) in [("00:00", 0, 0), ("23:59", 24 * HOUR - 1, 1)] {
            let mut t = Table::new(1, 1, closing_day, (cut_day - closing_day + days) as u32);
            t.open_account(0, cycle_day, 1_000);
            t.tick(cut_day * DAY + into_the_day);
            let slot = t.statement(0, 0);
            assert_eq!(
                [CLOSING_DAY, CUT_DAY, DUE_DAY].map(|f| t.get(slot, f)),
                [closing_day, cut_day, due_day].map(i128::from),
                "{label}, cut at {time}"
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-031
#[test]
fn the_due_date_follows_the_cut_day_for_every_cycle_day_and_every_delay_of_the_cut() {
    // Closed in February 2028 and cut 1 to 28 days later, across the leap day.
    for cycle_day in 1..=28 {
        let closing_day = date(2028, 2, cycle_day);
        for delay in 1..=28 {
            let cut_day = closing_day + delay;
            let mut t = Table::new(1, 1, closing_day, delay as u32);
            t.open_account(0, cycle_day, 1_000);
            t.tick(cut_day * DAY);
            assert_eq!(
                t.get(t.statement(0, 0), DUE_DAY),
                due_by_search(cycle_day, cut_day).into(),
                "cycle day {cycle_day}, cut {delay} days after closing"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The worked example, with its records written into the slots by hand
// ---------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-051, NC-GYM-CARD-RULES-SETTLE-053, NC-GYM-CARD-RULES-SETTLE-055, NC-GYM-CARD-RULES-STMT-033, NC-GYM-CARD-RULES-STMT-034
#[test]
fn the_settlement_steps_of_the_worked_example_leave_the_stated_table() {
    let start = JAN_1 * DAY;
    let mut t = january(2, 4);
    assert_eq!(t.bytes.len(), 15 * 64);
    t.put(
        1,
        &[
            (STATUS, 1),
            (CYCLE_DAY, 1),
            (CREDIT_LIMIT, 50_000),
            (OPEN_TO_BUY, 50_000),
        ],
    );
    for hour in 0..=9 {
        t.tick(start + hour * HOUR);
    }
    assert_eq!(t.get(1, OPEN_TO_BUY), 50_000);

    // 09:30 and 09:40.
    t.put(
        1,
        &[
            (WINDOW_NEXT, 2),
            (DECISION_LOG, 0x21),
            (HOLDS_WINDOW, 30_000),
        ],
    );
    t.put(
        7,
        &[(LEGS, 1), (REQUEST_AMOUNT, 30_000), (REQUEST_S, 120_600)],
    );
    t.put(
        8,
        &[(LEGS, 1), (REQUEST_AMOUNT, 25_000), (REQUEST_S, 121_200)],
    );
    t.tick(start + 10 * HOUR);
    let approval = [STATE, RESPONSE, FLAGS, HOLD, POSTED, SETTLED_S];
    assert_eq!(approval.map(|f| t.get(7, f)), [1, 1, 0, 30_000, 0, 122_400]);
    assert_eq!(approval.map(|f| t.get(8, f)), [3, 2, 0, 0, 0, 122_400]);
    assert_eq!(
        [CONFIRMED_HOLDS, POSTED_BALANCE].map(|f| t.get(3, f)),
        [30_000, 0]
    );
    let auth = [
        DECISION_LOG,
        WINDOW_BASE,
        WINDOW_NEXT,
        HOLDS_WINDOW,
        OPEN_TO_BUY,
    ];
    assert_eq!(auth.map(|f| t.get(1, f)), [0, 2, 2, 0, 20_000]);

    for hour in 11..=15 {
        t.tick(start + hour * HOUR);
    }
    // 15:15.
    t.put(
        7,
        &[(LEGS, 3), (CLEARING_AMOUNT, 30_000), (CLEARING_S, 141_300)],
    );
    t.tick(start + 16 * HOUR);
    assert_eq!(approval.map(|f| t.get(7, f)), [2, 1, 0, 0, 30_000, 144_000]);
    let ledger = [
        POSTED_BALANCE,
        CONFIRMED_HOLDS,
        CYCLE_PURCHASES,
        CYCLE_PURCHASE_COUNT,
        CYCLES_CLOSED,
    ];
    assert_eq!(ledger.map(|f| t.get(3, f)), [30_000, 0, 30_000, 1, 0]);
    assert_eq!(t.get(1, OPEN_TO_BUY), 20_000);

    let mut want = t.clone();
    for hour in 17..=24 {
        t.tick(start + hour * HOUR);
    }
    want.put(
        3,
        &[
            (CYCLE_PURCHASES, 0),
            (CYCLE_PURCHASE_COUNT, 0),
            (CYCLES_CLOSED, 1),
        ],
    );
    want.put(
        5,
        &[
            (PREVIOUS_BALANCE, 0),
            (PURCHASES, 30_000),
            (NEW_BALANCE, 30_000),
            (CLOSING_DAY, 21_184),
            (CUT_DAY, 21_185),
            (DUE_DAY, 21_207),
            (PURCHASE_COUNT, 1),
            (CYCLE_INDEX, 0),
            (CUT, 1),
        ],
    );
    want.put(
        0,
        &[
            (LAST_SETTLE_NS, (start + DAY).into()),
            (WINDOWS_SETTLED, 25),
            (DAYS_CLOSED, 1),
            (TICKS_IGNORED, 0),
            (RECON_BREAKS, 0),
        ],
    );
    assert_table(&t, &want, "after the TICK of 2 January, 00:00");
}
