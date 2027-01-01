// lane: proof-check
//! The checker at rules version 2: hand-built tables, and the oracle's tables over the payment cases of
//! `proof-design.md` §9.3. The checker itself never asks the oracle; here it only makes the tables that are judged.

use super::*;
use crate::proof::compare::{compare_core, Difference, Subject};
use crate::proof::epochs::{EpochLine, Epochs, Mark};
use crate::proof::args::EpochSelection;
use crate::wire::record::{end_of_stream, seal, tick as tick_record, Leg};
use crate::wire::{record as wire_record, PROFILE_ID};
use nanocrick::savepoint::{self, CommitHeader};
use nanocrick::StateTable;
use nc_gym_card_oracle::{Model, Params};

/// The version 2 fields of LEDGER.
pub(crate) mod ledger2 {
    use super::F;
    pub const WINDOW: F = F(32, 6);
    pub const NEXT: F = F(38, 2);
    pub const PAYMENTS: F = F(48, 8);
    pub const PAST_DUE: F = F(56, 1);
}
/// The version 2 fields of STATEMENT.
mod stmt2 {
    use super::F;
    pub const FLAGS: F = F(41, 1);
    pub const MINIMUM: F = F(44, 4);
    pub const PAYMENTS: F = F(48, 8);
}

/// The same table in a run of rules version 2.
fn version_2(mut t: Hand) -> Hand {
    t.constants = RunConstants::new(&RunParams { rules_version: 2, ..*t.constants.params() }).unwrap();
    t
}

/// [`irregular`] with payments, after the TICK of 3 February 00:00, a clean barrier. Account 0 paid 10,000 in time
/// for 24 January and 3,000 since its second statement; account 1 paid nothing and has until 15 February.
pub(crate) fn paying() -> Hand {
    let mut t = version_2(irregular());
    let (s0, s1, l) = (t.statement(0, 0), t.statement(0, 1), t.ledger(0));
    t.put(s0, stmt2::MINIMUM, 2_500);
    t.set(s1, &[(stmt::NEW, 26_000), (stmt2::PAYMENTS, 10_000), (stmt2::MINIMUM, 2_500)]);
    t.set(l, &[(ledger::POSTED, 24_500), (ledger2::PAYMENTS, 3_000), (ledger2::NEXT, 8)]);
    t.put(t.auth(0), auth::OTB, 21_500);
    t.put(t.statement(1, 0), stmt2::MINIMUM, 2_000);
    t
}

/// The accepted PAYMENTs behind [`paying`], from this position on: 4 and 7 are taken, a repeated 4 and a late 6 are not.
pub(crate) fn notes(from: u64) -> Vec<PaymentNote> {
    let note = |(at, (number, amount, taken))| PaymentNote { position: from + at, account: 0, number, amount, taken };
    (0..).zip([(4, 10_000, true), (4, 10_000, false), (7, 3_000, true), (6, 999, false)]).map(note).collect()
}

/// [`paying`] after the TICK of 16 February 00:00, the step that closed the due day of account 1, which paid nothing.
fn marked() -> Hand {
    let mut t = paying();
    t.set(0, &[(world::LAST_SETTLE, ((JAN_1 as u64 + 46) * DAY) as i64), (world::DAYS_CLOSED, 46), (world::WINDOWS, 1_105)]);
    t.put(t.ledger(1), ledger2::PAST_DUE, 1);
    t
}

/// Judged with the payments of its ingress, the image's CHECKPOINT at record 99.
fn stored(t: &Hand, clean: Option<bool>, payments: &[PaymentNote]) -> CheckReport {
    let mut header = t.header();
    header.ingress_record_offset = 100;
    let input = CheckInput {
        constants: &t.constants,
        well_formed: false,
        header: &header,
        slots: &t.slots,
        clean,
        egress: Some(&t.egress_bytes()),
        previous: None,
        notes: Some(&StreamNotes {
            payments: payments.to_vec(),
            ..StreamNotes::default()
        }),
    };
    check_image(&input)
}

fn is_skipped(report: &CheckReport, n: u8) -> bool {
    report.skipped.iter().any(|(i, why)| *i == v(n) && !why.is_empty())
}

// ---- What is evaluated ---------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-586, NC-GYM-CARD-RULES-INV-021
#[test]
fn one_version_2_table_is_enough_for_v1_to_v13_v19_and_v20_whether_or_not_the_stream_is_well_formed() {
    for t in [paying(), marked(), version_2(Hand::new(2, 60, 8))] {
        for well_formed in [false, true] {
            let input = CheckInput {
                constants: &t.constants,
                well_formed,
                header: &t.header(),
                slots: &t.slots,
                clean: None,
                egress: None,
                previous: None,
                notes: None,
            };
            let report = check_image(&input);
            // The approval flags of the hand-built stream are the only thing a well-formed one may not have.
            assert!(report.violations.iter().all(|x| x.invariant == Invariant::ApprovalFlags), "{:?}", report.violations);
            for n in (1..=13).chain([19, 20]) {
                assert!(report.evaluated.contains(&v(n)), "V{n}");
            }
            for n in (14..=18).chain(21..=23) {
                assert!(is_skipped(&report, n) && !report.evaluated.contains(&v(n)), "V{n}");
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-592, NC-GYM-CARD-RULES-INV-035
#[test]
fn at_version_1_none_of_v19_to_v23_is_evaluated_or_skipped() {
    let t = irregular();
    for clean in [Some(true), Some(false), None] {
        for report in [t.check(clean, false, None), t.check(clean, false, Some(&t)), stored(&t, clean, &notes(0))] {
            assert_eq!(report.violations, []);
            let named = report.evaluated.iter().chain(report.skipped.iter().map(|(i, _)| i));
            assert!(named.clone().all(|i| !(19..=23).any(|n| *i == v(n))), "{:?}", named.collect::<Vec<_>>());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-643, NC-GYM-CARD-PROOF-657, NC-GYM-CARD-RULES-INV-035, NC-GYM-CARD-RULES-INV-002, NC-GYM-CARD-RULES-INV-003, NC-GYM-CARD-RULES-INV-004
#[test]
fn at_version_1_a_byte_of_a_payment_field_breaks_v13_alone_and_is_named_as_reserved() {
    let t = irregular();
    let changes = [32, 38, 48, 56].map(|byte| (t.ledger(0), byte)).into_iter().chain([41, 44, 48].map(|byte| (t.statement(0, 0), byte)));
    for (slot, byte) in changes {
        let report = t.with(slot, F(byte, 1), 1).check(Some(true), false, None);
        let expected = Violation {
            invariant: v(13),
            epoch_id: 34,
            slot,
            field: "reserved",
            expected: "0".into(),
            found: format!("0x01 at byte {byte}"),
        };
        assert_eq!(report.violations, [expected]);
    }
    // V5 and V18 call them reserved as well.
    let uncut = t.statement(1, 1);
    assert_eq!(found(&t.with(uncut, F(44, 1), 1).check(None, false, None), v(5)), [(uncut, "reserved")]);
    let cut = t.statement(0, 0);
    assert_eq!(found(&t.with(cut, F(48, 1), 1).check(None, false, Some(&t)), v(18)), [(cut, "reserved")]);
}

// ---- V2 to V5, V13 and V18 at version 2 ----------------------------------------------------------

// @spec NC-GYM-CARD-RULES-INV-002, NC-GYM-CARD-PROOF-174
#[test]
fn v2_subtracts_the_payments_on_the_cut_statements_and_those_of_the_open_cycle() {
    let t = paying();
    let (l, s0, s1) = (t.ledger(0), t.statement(0, 0), t.statement(0, 1));
    let field = "posted_balance";
    let changes = [
        (l, ledger::POSTED, 37_500, l, field),
        (l, ledger2::PAYMENTS, 0, l, field),
        (l, ledger2::PAYMENTS, -3_000, l, field),
        (s0, stmt2::PAYMENTS, 1, l, field),
        (s1, stmt2::PAYMENTS, 0, l, field),
        (l, ledger::CLOSED, 1, l, field),
    ];
    holds_until_changed(&t, v(2), &changes);
    // A statement that is not cut does not count, and what has arrived but is not credited does not either.
    assert_eq!(found(&t.with(t.statement(1, 1), stmt2::PAYMENTS, 5).check(None, false, None), v(2)), []);
    assert_eq!(found(&t.with(l, ledger2::WINDOW, 5).check(None, false, None), v(2)), []);
}

/// Where `cycles_closed` exceeds `C`, only the `C` statements that exist are read.
// @spec NC-GYM-CARD-RULES-INV-002, NC-GYM-CARD-RULES-INV-003, NC-GYM-CARD-RULES-INV-004, NC-GYM-CARD-RULES-INV-030, NC-GYM-CARD-RULES-INV-031
#[test]
fn a_version_2_ledger_that_claims_more_statements_than_exist_breaks_v3_alone() {
    let t = paying();
    let l = t.ledger(0);
    for closed in [3, 0xFFFF] {
        let t = t.with(l, ledger::CLOSED, closed);
        assert_eq!(stored(&t, None, &notes(0)).violations.iter().map(|x| (x.invariant, x.slot, x.field)).collect::<Vec<_>>(), [(v(3), l, "cycles_closed")]);
        let s = t.statement(0, 1);
        assert_eq!(found(&t.with(s, stmt2::MINIMUM, 1).check(None, false, None), v(19)), [(s, "minimum_due")]);
        assert_eq!(found(&t.with(l, ledger2::PAST_DUE, 1).check(None, false, None), v(20)), [(l, "past_due")]);
    }
}

// @spec NC-GYM-CARD-RULES-INV-003, NC-GYM-CARD-PROOF-174
#[test]
fn v3_takes_the_payments_off_the_new_balance() {
    let t = paying();
    let (s0, s1) = (t.statement(0, 0), t.statement(0, 1));
    let changes = [
        (s1, stmt2::PAYMENTS, 9_999, s1, "new_balance"),
        (s1, stmt2::PAYMENTS, 0, s1, "new_balance"),
        (s0, stmt2::PAYMENTS, 1, s0, "new_balance"),
        (s1, stmt::NEW, 36_000, s1, "new_balance"),
    ];
    holds_until_changed(&t, v(3), &changes);
}

// @spec NC-GYM-CARD-RULES-INV-004, NC-GYM-CARD-PROOF-174
#[test]
fn v4_takes_the_payments_of_the_open_cycle_off_the_balance() {
    let t = paying();
    let (l, other) = (t.ledger(0), t.ledger(1));
    let changes = [
        (l, ledger2::PAYMENTS, 2_999, l, "posted_balance"),
        (l, ledger::POSTED, 27_500, l, "posted_balance"),
        (other, ledger2::PAYMENTS, 1, other, "posted_balance"),
    ];
    holds_until_changed(&t, v(4), &changes);
}

// @spec NC-GYM-CARD-RULES-INV-005
#[test]
fn v5_names_the_payment_fields_of_a_statement_that_is_not_cut_yet() {
    let t = paying();
    let s = t.statement(1, 1);
    let changes = [
        (s, stmt2::FLAGS, 1, s, "flags"),
        (s, stmt2::MINIMUM, 1, s, "minimum_due"),
        (s, stmt2::PAYMENTS, 1, s, "payments"),
        (s, F(42, 1), 1, s, "reserved"),
    ];
    holds_until_changed(&t, v(5), &changes);
}

// @spec NC-GYM-CARD-RULES-INV-013, NC-GYM-CARD-PROOF-174
#[test]
fn v13_leaves_the_payment_fields_out_at_version_2_and_reports_every_byte_that_is_still_reserved() {
    let t = paying();
    let kinds: [(u32, Vec<usize>); 5] = [
        (0, (32..64).collect()),
        (t.auth(1), (6..8).chain(32..64).collect()),
        (t.ledger(1), (28..32).chain(40..48).chain(57..64).collect()),
        (t.statement(0, 1), (42..44).chain(56..64).collect()),
        (t.approval(1, 7), [1, 51].into_iter().chain(24..48).collect()),
    ];
    for (slot, reserved) in kinds {
        for byte in 0..64 {
            let old = t.slots[slot as usize * 64 + byte] as i64;
            let got = found(&t.with(slot, F(byte, 1), old ^ 0x80).check(None, false, None), v(13));
            let expected: &[(u32, &str)] = if reserved.contains(&byte) { &[(slot, "reserved")] } else { &[] };
            assert_eq!(got, expected, "slot {slot} byte {byte}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-INV-018
#[test]
fn v18_names_the_payment_fields_of_a_statement_that_was_already_cut() {
    let t = paying();
    let s = t.statement(0, 0);
    for (f, name) in [(stmt2::FLAGS, "flags"), (stmt2::MINIMUM, "minimum_due"), (stmt2::PAYMENTS, "payments")] {
        assert_eq!(found(&t.with(s, f, 9).check(None, false, Some(&t)), v(18)), [(s, name)]);
    }
}

// ---- V19 -----------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-INV-030, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-586
#[test]
fn v19_reports_a_minimum_that_is_not_the_one_the_rules_give_for_the_new_balance() {
    let t = paying();
    let s = t.statement(0, 1);
    holds_until_changed(&t, v(19), &[(s, stmt2::MINIMUM, 2_499, s, "minimum_due"), (s, stmt::NEW, 2_499, s, "minimum_due")]);
    // Every cut statement of every account, not the last of the first alone.
    let (first, other) = (t.statement(0, 0), t.statement(1, 0));
    holds_until_changed(&t, v(19), &[(first, stmt2::MINIMUM, 2_499, first, "minimum_due"), (other, stmt2::MINIMUM, 2_500, other, "minimum_due")]);
    for (balance, minimum) in [
        (i64::MIN, 0),
        (-1, 0),
        (0, 0),
        (1, 1),
        (2_499, 2_499),
        (2_500, 2_500),
        (2_501, 2_500),
        (250_000, 2_500),
        (250_099, 2_500),
        (250_100, 2_501),
        (250_199, 2_501),
        (9_999_999_899, 99_999_998),
        (9_999_999_900, 99_999_999),
        (10_000_000_000, 99_999_999),
        (i64::MAX, 99_999_999),
    ] {
        let t = t.with(s, stmt::NEW, balance);
        let judged = |minimum| found(&t.with(s, stmt2::MINIMUM, minimum).check(None, false, None), v(19));
        assert_eq!(judged(minimum), [], "{balance}");
        assert_eq!(judged(minimum + 1), [(s, "minimum_due")], "{balance}");
        if minimum > 0 {
            assert_eq!(judged(minimum - 1), [(s, "minimum_due")], "{balance}");
        }
    }
    // Only cut statements are judged.
    assert_eq!(found(&t.with(t.statement(1, 1), stmt::NEW, 9_000).check(None, false, None), v(19)), []);
}

// ---- V20 -----------------------------------------------------------------------------------------

fn v20(t: &Hand) -> Vec<(u32, &'static str)> {
    assert!(t.check(None, false, None).evaluated.contains(&v(20)));
    found(&t.check(None, false, None), v(20))
}

/// The mark on a statement, for the statement before it.
// @spec NC-GYM-CARD-RULES-INV-031, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-586
#[test]
fn v20_judges_the_mark_on_a_statement_by_the_due_day_the_minimum_and_the_payments_between() {
    let t = paying();
    let (s0, s1) = (t.statement(0, 0), t.statement(0, 1));
    let (missed, untested) = ((s1, stmt2::PAYMENTS, 2_499), (s0, stmt::DUE, 21_215));
    let nothing_due = (s0, stmt2::MINIMUM, 0);
    // The changes, and whether a mark of 0 and one of 1 is right. 21,215 is the closing day of the next statement.
    let rows: [(&[(u32, F, i64)], bool, bool); 8] = [
        // Paid by the next closing, in time or not: the table cannot tell.
        (&[], true, true),
        (&[(s1, stmt2::PAYMENTS, 2_500)], true, true),
        (&[missed], false, true),
        (&[(s1, stmt2::PAYMENTS, -1)], false, true),
        (&[missed, (s0, stmt::DUE, 21_214)], false, true),
        (&[untested], true, false),
        (&[missed, untested], true, false),
        (&[missed, nothing_due], true, false),
    ];
    for (changes, none, mark) in rows {
        let mut t = t.clone();
        for &(slot, f, value) in changes {
            t.put(slot, f, value);
        }
        for (flags, right) in [(0, none), (1, mark), (2, false), (3, false), (0x80, false)] {
            let expected: &[(u32, &str)] = if right { &[] } else { &[(s1, "flags")] };
            assert_eq!(v20(&t.with(s1, stmt2::FLAGS, flags)), expected, "{:?} with flags {flags}", changes.iter().map(|c| (c.0, c.1 .0, c.2)).collect::<Vec<_>>());
        }
    }
    // Before the first statement nothing was due.
    assert_eq!(v20(&t.with(s0, stmt2::FLAGS, 1)), [(s0, "flags")]);
}

/// One account after the TICK of 2 March 00:00 with three cut statements. The minimum of the first was met, 2,499 of
/// the 2,500 of the second were paid.
fn three_statements() -> Hand {
    let mut t = version_2(Hand::new(1, 91, 4));
    let settled = JAN_1 as u64 + 61;
    t.set(0, &[(world::RUN_TAG, 7), (world::LAST_SETTLE, (settled * DAY) as i64), (world::DAYS_CLOSED, 61), (world::WINDOWS, 1_465)]);
    t.set(1, &[(auth::STATUS, 1), (auth::CYCLE_DAY, 1), (auth::BASE, 1), (auth::NEXT, 1), (auth::OTB, 24_999), (auth::LIMIT, 50_000)]);
    t.set(2, &[(ledger::POSTED, 25_001), (ledger::CLOSED, 3), (ledger2::NEXT, 2)]);
    // Previous balance, purchases, payments, closing day, due day, mark.
    let rows = [(0, 30_000, 0, 21_184, 21_207, 0), (30_000, 0, 2_500, 21_215, 21_238, 0), (27_500, 0, 2_499, 21_244, 21_267, 1)];
    for (c, (previous, purchases, payments, closing, due, mark)) in (0u32..).zip(rows) {
        let s = t.statement(0, c);
        t.set(s, &[(stmt::PREVIOUS, previous), (stmt::PURCHASES, purchases), (stmt::NEW, previous + purchases - payments)]);
        t.set(s, &[(stmt::CLOSING, closing), (stmt::CUT, closing + 1), (stmt::DUE, due), (stmt::INDEX, c.into()), (stmt::STATUS, 1)]);
        t.set(s, &[(stmt2::PAYMENTS, payments), (stmt2::MINIMUM, 2_500), (stmt2::FLAGS, mark)]);
    }
    let first = t.approval(0, 0);
    approval(&mut t, first, [3, 30_000, 30_000, 2, 1, 0, 0, 30_000]);
    t.egress = vec![first];
    t
}

// @spec NC-GYM-CARD-RULES-INV-031, NC-GYM-CARD-PROOF-201
#[test]
fn v20_judges_the_mark_on_every_statement_by_the_one_directly_before_it() {
    let t = three_statements();
    let (s1, s2) = (t.statement(0, 1), t.statement(0, 2));
    let changes = [
        (s2, stmt2::FLAGS, 0, s2, "flags"),
        // Each operand of the second pair is that of the second statement.
        (s1, stmt2::MINIMUM, 0, s2, "flags"),
        (s1, stmt::DUE, 21_244, s2, "flags"),
        (s1, stmt2::PAYMENTS, 2_499, s1, "flags"),
    ];
    holds_until_changed(&t, v(20), &changes);
}

/// The mark on the ledger, for the last statement.
// @spec NC-GYM-CARD-RULES-INV-031, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-586
#[test]
fn v20_judges_the_mark_on_the_ledger_exactly_after_the_due_day_and_by_what_the_table_shows_later() {
    let t = marked();
    let (l, s) = (t.ledger(1), t.statement(1, 0));
    assert_eq!(t.check(Some(true), false, None).violations, []);
    let settled = |day: u64, more: u64| (0, world::LAST_SETTLE, (day * DAY + more) as i64);
    let (hour, due) = (DAY / 24, 21_229u64);
    let paid = |cents| (l, ledger2::PAYMENTS, cents);
    let rows: [(&[(u32, F, i64)], bool, bool); 11] = [
        // The step that ended the due day was the last one: exact.
        (&[], false, true),
        (&[paid(1_999)], false, true),
        (&[paid(2_000)], true, false),
        (&[paid(2_001)], true, false),
        // An hour later, and a day later, a paid minimum may have come too late.
        (&[paid(2_000), settled(due + 1, hour)], true, true),
        (&[paid(1_999), settled(due + 1, hour)], false, true),
        (&[paid(-1), settled(due + 1, hour)], false, true),
        (&[paid(2_000), settled(due + 2, 0), (0, world::DAYS_CLOSED, 47)], true, true),
        // The due day is not over yet.
        (&[settled(due, 23 * hour), (0, world::DAYS_CLOSED, 45)], true, false),
        // Nothing was due.
        (&[(s, stmt2::MINIMUM, 0)], true, false),
        (&[(s, stmt2::MINIMUM, 0), settled(due + 1, hour)], true, false),
    ];
    for (row, (changes, none, mark)) in rows.into_iter().enumerate() {
        let mut t = t.clone();
        for &(slot, f, value) in changes {
            t.put(slot, f, value);
        }
        for (past_due, right) in [(0, none), (1, mark), (2, false), (0x81, false)] {
            let expected: &[(u32, &str)] = if right { &[] } else { &[(l, "past_due")] };
            assert_eq!(v20(&t.with(l, ledger2::PAST_DUE, past_due)), expected, "row {row}, past_due {past_due}");
        }
    }
    // An account without a statement owes nothing yet.
    let t = version_2(Hand::new(2, 60, 8));
    assert_eq!(v20(&t), []);
    assert_eq!(v20(&t.with(t.ledger(0), ledger2::PAST_DUE, 1)), [(t.ledger(0), "past_due")]);
}

/// Where a damaged table contradicts itself no mark is right, and the reason given has to be the true one.
// @spec NC-GYM-CARD-PROOF-187, NC-GYM-CARD-RULES-INV-031
#[test]
fn v20_says_that_no_mark_fits_when_the_table_contradicts_itself_and_names_no_cause_that_is_not_there() {
    let t = marked();
    let (l, s) = (t.ledger(1), t.statement(1, 0));
    // The last step ended the due day, and the count of closed days denies it; the minimum is 2,000.
    let denied = t.with(0, world::DAYS_CLOSED, 45);
    // Nothing was due, and less than nothing was paid.
    let mut nothing = t.with(s, stmt2::MINIMUM, 0);
    nothing.put(l, ledger2::PAYMENTS, -1);
    for t in [denied, nothing] {
        for mark in [0, 1] {
            let report = t.with(l, ledger2::PAST_DUE, mark).check(None, false, None);
            let v20: Vec<&Violation> = report.violations.iter().filter(|x| x.invariant == v(20)).collect();
            assert_eq!(v20.len(), 1, "{v20:?}");
            assert_eq!((v20[0].slot, v20[0].field, v20[0].found.as_str()), (l, "past_due", mark.to_string().as_str()));
            assert_eq!(v20[0].expected, "no value: the credits miss the minimum, and the table does not allow a mark");
        }
    }
}

/// The end of the greatest due day a slot can hold lies far beyond a `u64` of nanoseconds.
// @spec NC-GYM-CARD-RULES-INV-031
#[test]
fn a_version_2_table_of_arbitrary_bytes_is_reported_and_never_panics() {
    let t = paying();
    for fill in [0xFF, 0x80, 0x7F, 0x01] {
        let mut bad = t.clone();
        bad.slots.fill(fill);
        assert!(!stored(&bad, Some(true), &notes(0)).violations.is_empty());
        bad.check(Some(true), true, Some(&t));
        t.check(Some(true), true, Some(&bad));
        for a in 0..2 {
            bad.put(bad.ledger(a), ledger::CLOSED, 2);
        }
        for n in [19, 20, 22] {
            assert_ne!(found(&stored(&bad, Some(true), &notes(0)), v(n)), [], "V{n}, {fill:#x}");
        }
    }
}

// ---- V21 -----------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-INV-032, NC-GYM-CARD-RULES-INV-019, NC-GYM-CARD-RULES-INV-020, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-588
#[test]
fn v21_reports_a_payment_left_uncredited_at_a_clean_barrier_and_is_skipped_at_any_other() {
    let t = paying();
    let (l, other) = (t.ledger(0), t.ledger(1));
    // The first and the last of the six bytes.
    let changes = [(l, ledger2::WINDOW, 1, l, "payments_window"), (l, F(37, 1), 1, l, "payments_window"), (other, ledger2::WINDOW, 1, other, "payments_window")];
    holds_until_changed(&t, v(21), &changes);
    assert_eq!(found(&t.with(l, ledger2::NEXT, 0xFFFF).check(Some(true), false, None), v(21)), [], "payment_next is no part of it");
    let waiting = t.with(l, ledger2::WINDOW, 1);
    assert!(waiting.check(Some(true), false, None).evaluated.contains(&v(21)));
    for clean in [Some(false), None] {
        let report = waiting.check(clean, false, None);
        assert_eq!(report.violations, [], "{clean:?}");
        assert!(is_skipped(&report, 21) && !report.evaluated.contains(&v(21)), "{clean:?}");
    }
}

// ---- V22 -----------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-INV-033, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-589
#[test]
fn v22_compares_the_ledger_with_the_payments_taken_before_the_barrier() {
    let t = paying();
    let l = t.ledger(0);
    for clean in [Some(true), Some(false), None] {
        let report = stored(&t, clean, &notes(0));
        assert_eq!(report.violations, []);
        assert!(report.evaluated.contains(&v(22)), "{clean:?}");
    }
    let v22 = |t: &Hand, notes: &[PaymentNote]| found(&stored(t, None, notes), v(22));
    // The table changes.
    assert_eq!(v22(&t.with(l, ledger2::NEXT, 7), &notes(0)), [(l, "payment_next")]);
    assert_eq!(v22(&t.with(l, ledger2::NEXT, 0), &notes(0)), [(l, "payment_next")]);
    for (slot, f, value) in [(l, ledger2::WINDOW, 1), (l, ledger2::PAYMENTS, 2_999), (t.statement(0, 0), stmt2::PAYMENTS, 1), (t.statement(0, 1), stmt2::PAYMENTS, 9_999)] {
        assert_eq!(v22(&t.with(slot, f, value), &notes(0)), [(l, "payments_window")]);
    }
    // A statement that is not cut is no place for a payment.
    assert_eq!(v22(&t.with(t.statement(1, 1), stmt2::PAYMENTS, 9), &notes(0)), []);
    // A payment moved between the three places stays credited once.
    let mut waiting = t.with(l, ledger2::WINDOW, 3_000);
    waiting.put(l, ledger2::PAYMENTS, 0);
    assert_eq!(v22(&waiting, &notes(0)), []);
    // The payments change: the last one is gone, and one is of the other account.
    assert_eq!(v22(&t, &notes(0)[..1]), [(l, "payment_next"), (l, "payments_window")]);
    // An account nobody paid has taken nothing, whether or not the stream holds payments of others.
    assert_eq!(v22(&t, &[]), [(l, "payment_next"), (l, "payments_window")]);
    let unpaid = t.ledger(1);
    assert_eq!(v22(&t.with(unpaid, ledger2::NEXT, 1), &notes(0)), [(unpaid, "payment_next")]);
    assert_eq!(v22(&t.with(unpaid, ledger2::WINDOW, 1), &notes(0)), [(unpaid, "payments_window")]);
    let mut other = notes(0);
    other[2].account = 1;
    let both = [(l, "payment_next"), (l, "payments_window"), (t.ledger(1), "payment_next"), (t.ledger(1), "payments_window")];
    assert_eq!(v22(&t, &other), both);
    // Record 98 is the last before the CHECKPOINT at 99; one behind it is not in this image.
    let mut late = notes(0);
    late.push(PaymentNote { position: 100, account: 0, number: 8, amount: 5, taken: true });
    assert_eq!(v22(&t, &late), []);
    late[4].position = 98;
    assert_eq!(v22(&t, &late), [(l, "payment_next"), (l, "payments_window")]);
}

/// The greatest payment number makes `payment_next` 65,535, and a sum may need more than 32 bits.
// @spec NC-GYM-CARD-RULES-INV-033
#[test]
fn v22_holds_at_the_ends_of_the_ranges() {
    let t = version_2(Hand::new(2, 60, 8));
    let l = t.ledger(1);
    let mut t = t.with(l, ledger2::NEXT, 65_535);
    t.put(l, ledger2::WINDOW, 43 * 99_999_999);
    let last = |n: u16| 65_534 - 42 + n;
    let notes: Vec<_> = (0..43).map(|n| PaymentNote { position: n.into(), account: 1, number: last(n), amount: 99_999_999, taken: true }).collect();
    let report = stored(&t, Some(false), &notes);
    assert_eq!(report.violations, []);
    assert!(report.evaluated.contains(&v(22)));
}

// ---- V23 -----------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-INV-034, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-644
#[test]
fn v23_reports_a_mark_that_is_gone_while_no_cycle_closed() {
    let t = marked();
    let l = t.ledger(1);
    let v23 = |now: &Hand, before: &Hand| {
        let report = now.check(None, false, Some(before));
        assert!(report.evaluated.contains(&v(23)));
        found(&report, v(23))
    };
    assert_eq!(v23(&t, &t), []);
    let gone = t.with(l, ledger2::PAST_DUE, 0);
    assert_eq!(v23(&gone, &t), [(l, "past_due")]);
    assert_eq!(v23(&t, &gone), [], "a mark may appear");
    assert_eq!(v23(&gone, &gone), []);
    // The next cycle close takes the mark with it.
    assert_eq!(v23(&gone.with(l, ledger::CLOSED, 2), &t), []);
    assert!(is_skipped(&t.check(None, false, None), 23));
}

// ---- The names -----------------------------------------------------------------------------------

/// Slot and field are those on the left of the formula, for the values too.
// @spec NC-GYM-CARD-PROOF-187
#[test]
fn violations_of_v19_to_v23_carry_the_value_required_and_the_value_found() {
    let t = marked();
    let (l0, l1, s1) = (t.ledger(0), t.ledger(1), t.statement(0, 1));
    let line = |report: CheckReport, n: u8| report.violations.iter().find(|x| x.invariant == v(n)).unwrap_or_else(|| panic!("V{n}")).to_string();
    let changed = |slot, f, value| stored(&t.with(slot, f, value), Some(true), &notes(0));
    let epoch = "epoch 34, slot";
    assert_eq!(line(changed(s1, stmt2::MINIMUM, 7), 19), format!("V19: {epoch} {s1}, field minimum_due: expected 2500, found 7"));
    let v20 = line(changed(l1, ledger2::PAST_DUE, 0), 20);
    assert!(v20.starts_with(&format!("V20: {epoch} {l1}, field past_due: expected 1")) && v20.ends_with("found 0"), "{v20}");
    assert_eq!(line(changed(l0, ledger2::WINDOW, 7), 21), format!("V21: {epoch} {l0}, field payments_window: expected 0, found 7"));
    assert_eq!(line(changed(l0, ledger2::NEXT, 7), 22), format!("V22: {epoch} {l0}, field payment_next: expected 8, found 7"));
    // For the sum: what `payments_window` holds, and what it would have to hold beside the other two.
    let sum = |slot, f, value| line(changed(slot, f, value), 22);
    let window = format!("V22: {epoch} {l0}, field payments_window: expected");
    assert_eq!(sum(l0, ledger2::WINDOW, 7), format!("{window} 0, found 7"));
    assert_eq!(sum(l0, ledger2::PAYMENTS, 2_999), format!("{window} 1, found 0"));
    assert_eq!(sum(s1, stmt2::PAYMENTS, 10_001), format!("{window} -1, found 0"));
    let v23 = line(t.with(l1, ledger2::PAST_DUE, 0).check(None, false, Some(&t)), 23);
    assert!(v23.starts_with(&format!("V23: {epoch} {l1}, field past_due: expected 1")) && v23.ends_with("found 0"), "{v23}");
}

// ---- Which payments are accepted -----------------------------------------------------------------

const RANGE: u64 = 60 * DAY;

/// The run parameters of `rules-design.md` §10.2.
fn parameters(rules_version: u32) -> RunParams {
    RunParams { accounts: 2, start_day: JAN_1, days: 60, approvals: 4, issuers: 4, rules_version, late_fee_first: 0, late_fee_repeat: 0, hold_days: if rules_version >= 4 { 7 } else { 0 }, run_tag: 7 }
}
fn oracle(rules_version: u32) -> Model {
    let RunParams { accounts, start_day, days, approvals, issuers, rules_version, run_tag, hold_days, .. } = parameters(rules_version);
    Model::new(&Params { accounts, start_day, days, approvals, issuers, rules_version, run_tag, late_fee_first: 0, late_fee_repeat: 0, hold_days }).unwrap()
}

/// A PAYMENT, written byte by byte from §3.1 and §3.2, to the ledger of an account.
fn pay(account: u32, number: u16, amount: i64, timestamp_ns: u64) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = 77;
    r.timestamp_ns = timestamp_ns;
    r.domain_id = 3 + account;
    r.category_code = 5;
    r.status_flag = 0x01;
    r.layout_id = 0xA0;
    r.primary_value = amount;
    r.payload[..4].copy_from_slice(&(1 + account).to_le_bytes());
    r.payload[4..6].copy_from_slice(&number.to_le_bytes());
    seal(&mut r);
    r
}
fn bytes_of(records: &[WireRecord]) -> Vec<u8> {
    records.iter().flat_map(|r| *wire_record::to_bytes(r)).collect()
}
fn noted(records: &[WireRecord], rules_version: u32) -> StreamNotes {
    stream_notes(&mut &bytes_of(records)[..], &RunConstants::new(&parameters(rules_version)).unwrap()).unwrap()
}

/// Every host check of §3.3 and every application check of §3.4 that a PAYMENT can fail, one at a time. The oracle
/// must refuse the same records, which shows that this list is right.
// @spec NC-GYM-CARD-PROOF-590
#[test]
fn a_payment_that_fails_any_check_of_the_host_or_the_application_is_not_accepted() {
    let base = || pay(0, 1, 2_500, START + DAY);
    type Edit = fn(&mut WireRecord);
    let edits: [(&str, Edit); 33] = [
        ("status ALERT", |r| r.status_flag = 0x02),
        ("status POISON", |r| r.status_flag = 0xEE),
        ("status 0", |r| r.status_flag = 0),
        ("status unknown", |r| r.status_flag = 0x77),
        ("a control record", |r| r.status_flag = 0xFC),
        ("dlq_op_index", |r| r.dlq_op_index = 1),
        ("dlq_reason", |r| r.dlq_reason = 1),
        ("op_scratch", |r| r.op_scratch[15] = 1),
        ("layout 0", |r| r.layout_id = 0),
        ("layout 1", |r| r.layout_id = 1),
        ("layout 0xA1", |r| r.layout_id = 0xA1),
        ("a slot past the table", |r| r.domain_id = 17),
        ("before OPEN_NS", |r| r.timestamp_ns = START - DAY - 1),
        ("at END_NS", |r| r.timestamp_ns = START + RANGE),
        ("category 0", |r| r.category_code = 0),
        ("category 4", |r| r.category_code = 4),
        ("category 6", |r| r.category_code = 6),
        ("category 5 + 256", |r| r.category_code = 0x0105),
        ("to its AUTH slot", |r| r.domain_id = 1),
        ("to an AUTH slot, the sum right", |r| {
            r.domain_id = 2;
            r.payload[0] = 0;
        }),
        ("to a STATEMENT slot, the sum right", |r| {
            r.domain_id = 5;
            r.payload[0] = 3;
        }),
        ("account_slot of the other account", |r| r.payload[0] = 2),
        ("the ledger of the other account", |r| r.domain_id = 4),
        ("account_slot above a byte", |r| r.payload[3] = 1),
        ("amount 0", |r| r.primary_value = 0),
        ("amount -1", |r| r.primary_value = -1),
        ("amount above MAX_AMOUNT", |r| r.primary_value = 100_000_000),
        ("amount above 32 bits", |r| r.primary_value = (1 << 32) + 1),
        ("secondary_value", |r| r.secondary_value = 1),
        ("number 65,535", |r| r.payload[4..6].fill(0xFF)),
        ("record byte 70", |r| r.payload[6] = 1),
        ("record byte 127", |r| r.payload[63] = 1),
        ("both high bits", |r| r.primary_value = i64::MIN),
    ];
    let mut bad: Vec<(&str, WireRecord)> = edits
        .into_iter()
        .map(|(what, edit)| {
            let mut r = base();
            edit(&mut r);
            seal(&mut r);
            (what, r)
        })
        .collect();
    // Every byte and bit that has to be zero, not only the first and the last.
    let mut with = |what, edit: &dyn Fn(&mut WireRecord)| {
        let mut r = base();
        edit(&mut r);
        r.record_crc32 = record_crc32(&r);
        bad.push((what, r));
    };
    for at in 0..16 {
        with("a byte of op_scratch", &|r| r.op_scratch[at] = 1);
    }
    for at in 6..64 {
        with("a payload byte behind the number", &|r| r.payload[at] = 1);
    }
    for bit in 1..8 {
        with("a bit of record_flags", &|r| r.record_flags |= 1 << bit);
    }
    bad.push(("a wrong CRC", stale(base())));
    let mut unsealed = base();
    (unsealed.record_flags, unsealed.record_crc32) = (0, 0);
    bad.push(("no CRC", unsealed));
    let good = pay(0, 1, 2_500, START + DAY);
    for ((what, record), rules_version) in bad.iter().flat_map(|bad| [2, 3, 4, 5].map(|version| (bad, version))) {
        assert!(oracle(rules_version).push(wire_record::to_bytes(record)).dead_letter.is_some(), "{what}: the oracle accepts it at version {rules_version}");
        // The refused one does not take the number from the one that follows.
        let expected = [PaymentNote { position: 1, account: 0, number: 1, amount: 2_500, taken: true }];
        assert_eq!(noted(&[*record, good], rules_version).payments, expected, "{what}, version {rules_version}");
    }
}

// @spec NC-GYM-CARD-PROOF-590, NC-GYM-CARD-RULES-INV-033
#[test]
fn payments_at_the_ends_of_every_range_are_accepted_and_taken_by_their_numbers() {
    let at = START + DAY;
    let records = [
        pay(0, 0, 1, START - DAY),
        pay(0, 5, 99_999_999, START + RANGE - 1),
        // Of 5, 3, 4 and 5 again version 2 takes the first alone, later versions all but the repeat; the other account
        // counts by itself.
        pay(0, 3, 10, at),
        pay(1, 3, 11, at),
        pay(0, 4, 12, at),
        pay(0, 5, 13, at),
        pay(1, 65_534, 14, at),
        pay(1, 65_534, 15, at),
        pay(0, 6, 16, at),
    ];
    for (rules_version, out_of_turn) in [(2, false), (3, true), (4, true), (5, true)] {
        let mut model = oracle(rules_version);
        assert!(records.iter().all(|r| model.push(wire_record::to_bytes(r)).dead_letter.is_none()));
        let note = |(position, (account, number, amount, taken))| PaymentNote { position, account, number, amount, taken };
        let expected: Vec<_> = (0..)
            .zip([
                (0, 0, 1, true),
                (0, 5, 99_999_999, true),
                (0, 3, 10, out_of_turn),
                (1, 3, 11, true),
                (0, 4, 12, out_of_turn),
                (0, 5, 13, false),
                (1, 65_534, 14, true),
                (1, 65_534, 15, false),
                (0, 6, 16, true),
            ])
            .map(note)
            .collect();
        assert_eq!(noted(&records, rules_version).payments, expected, "version {rules_version}");
    }
}

// @spec NC-GYM-CARD-PROOF-590
#[test]
fn a_payment_counts_until_the_first_accepted_end_of_stream() {
    let (pay, end) = (|n| pay(0, n, 100, START + DAY), end_of_stream(START + RANGE));
    let mut partial = bytes_of(&[pay(0), stale(end), pay(1), end, pay(2), end, pay(3)]);
    let numbers = |bytes: &[u8], rules_version| {
        let constants = RunConstants::new(&parameters(rules_version)).unwrap();
        stream_notes(&mut &*bytes, &constants).unwrap().payments.iter().map(|p| (p.position, p.number)).collect::<Vec<_>>()
    };
    for rules_version in [2, 3, 4, 5] {
        assert_eq!(numbers(&partial, rules_version), [(0, 0), (2, 1)]);
    }
    // The bytes of a partial record are no payment.
    partial.truncate(2 * 128 + 127);
    for rules_version in [2, 3, 4, 5] {
        assert_eq!(numbers(&partial, rules_version), [(0, 0)]);
    }
}

/// The barriers of the notes are those of [`clean_barriers`], and a payment after the TICK makes one unclean.
// @spec NC-GYM-CARD-PROOF-177, NC-GYM-CARD-PROOF-588
#[test]
fn the_notes_hold_the_barriers_as_well_and_version_1_has_no_payment() {
    let paid = pay(0, 0, 100, START);
    let records = [paid, tick(START), checkpoint(1), paid, checkpoint(2)];
    for rules_version in [1, 2, 3] {
        let notes = noted(&records, rules_version);
        let barrier = |epoch_id, clean| Barrier { epoch_id, clean };
        assert_eq!(notes.barriers, BTreeMap::from([(2, barrier(1, true)), (4, barrier(2, false))]));
        assert_eq!(notes.payments.len(), if rules_version == 1 { 0 } else { 2 });
    }
}

// ---- The payment cases of §9.3 -------------------------------------------------------------------

/// One payment of a case.
#[derive(Clone, Copy)]
struct Paid {
    /// The TICK that ends its window, in hours since the start.
    window: u64,
    /// Whether it stands directly after that TICK and before its CHECKPOINT, instead of before the TICK.
    after: bool,
    account: u32,
    number: u16,
    amount: i64,
}
/// A payment of account 0 in the window that ends at this hour.
fn paid(window: u64, number: u16, amount: i64) -> Paid {
    Paid { window, after: false, account: 0, number, amount }
}
/// "The due window" and "the cut window".
const DUE: u64 = 24 * 24;
const CUT: u64 = 32 * 24;

/// The stream of `rules-design.md` §10.2 with these payments.
fn stream(payments: &[Paid]) -> Vec<WireRecord> {
    let hour = DAY / 24;
    let leg = |amount, approval_slot, minutes: u64| Leg {
        sequence_id: 1,
        timestamp_ns: START + minutes * hour / 60,
        amount,
        account_slot: 1,
        approval_slot,
        merchant: 9,
        mcc: 5_411,
        issuer: 1,
    };
    let mut records = vec![wire_record::account_open(1, START - hour, 1, 50_000, 1)];
    for window in 0..=60 * 24 {
        let at = START + window * hour;
        let pays = |after| {
            let of = move |p: &&Paid| p.window == window && p.after == after;
            payments.iter().filter(of).map(move |p| pay(p.account, p.number, p.amount, at - hour / 2))
        };
        match window {
            10 => {
                let (first, second) = (leg(30_000, 9, 570), leg(25_000, 10, 580));
                records.extend([first.auth_decide(), first.auth_record(), second.auth_decide(), second.auth_record()]);
            }
            16 => records.push(leg(30_000, 9, 915).clearing()),
            _ => {}
        }
        records.extend(pays(false));
        records.push(tick_record(window, at));
        records.extend(pays(true));
        if window % 24 == 0 {
            records.push(wire_record::checkpoint(window / 24 + 1, at));
        }
    }
    records.push(end_of_stream(START + RANGE));
    records
}

/// A run as the oracle has it: its ingress, its egress and an image at every barrier, epoch `e` at index `e − 1`.
struct Run {
    ingress: Vec<u8>,
    egress: Vec<u8>,
    images: Vec<Image>,
}

fn oracle_run(records: &[WireRecord]) -> Run {
    let (mut model, mut egress, mut dlq, mut images) = (oracle(2), Vec::new(), 0, Vec::new());
    for (position, record) in (0u64..).zip(records) {
        let outcome = model.push(wire_record::to_bytes(record));
        if outcome.egress {
            egress.extend(wire_record::to_bytes(record));
        }
        dlq += u64::from(outcome.dead_letter.is_some());
        if outcome.checkpoint {
            let offsets = [position + 1, egress.len() as u64 / 128, dlq];
            images.push(sealed_image(&model.slots(), record.sequence_id, record.timestamp_ns, offsets));
        }
    }
    Run { ingress: bytes_of(records), egress, images }
}

/// A valid image of these slots, with the offsets of ingress, egress and dead letters.
fn sealed_image(slots: &[u8], epoch_id: u64, barrier_timestamp_ns: u64, [ingress, egress, dlq]: [u64; 3]) -> Image {
    let table = StateTable::new(slots.len() as u64 / 64);
    table.load(slots);
    let commit = CommitHeader {
        epoch_id,
        ingress_record_offset: ingress,
        egress_record_offset: egress,
        dlq_record_offset: dlq,
        barrier_timestamp_ns,
        slab_write_offset: 0,
    };
    Image::from_bytes(&savepoint::image(&table, PROFILE_ID, &commit)).unwrap()
}

impl Run {
    /// Judges an image in the place of that of its epoch, against the image before it.
    fn judge(&self, notes: &StreamNotes, image: &Image) -> CheckReport {
        let previous = (image.header.epoch_id as usize).checked_sub(2).map(|i| &self.images[i].slots[..]);
        let constants = RunConstants::new(&parameters(2)).unwrap();
        let input = CheckInput {
            constants: &constants,
            well_formed: false,
            header: &image.header,
            slots: &image.slots,
            clean: notes.barriers.get(&(image.header.ingress_record_offset - 1)).map(|b| b.clean),
            egress: Some(&self.egress),
            previous,
            notes: Some(notes),
        };
        check_image(&input)
    }
    fn notes(&self) -> StreamNotes {
        stream_notes(&mut &self.ingress[..], &RunConstants::new(&parameters(2)).unwrap()).unwrap()
    }
    /// The image of an epoch with these fields changed.
    fn with(&self, epoch: usize, changes: &[(u32, F, i64)]) -> Image {
        let mut image = self.images[epoch - 1].clone();
        for &(slot, f, value) in changes {
            let at = slot as usize * 64 + f.0;
            image.slots[at..at + f.1].copy_from_slice(&value.to_le_bytes()[..f.1]);
        }
        image
    }
}

/// A field of the image of an epoch.
fn read(run: &Run, epoch: usize, slot: u32, f: F) -> i64 {
    let mut bytes = [0; 8];
    let at = slot as usize * 64 + f.0;
    bytes[..f.1].copy_from_slice(&run.images[epoch - 1].slots[at..at + f.1]);
    i64::from_le_bytes(bytes)
}

// @spec NC-GYM-CARD-PROOF-586, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-588, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-644
#[test]
fn every_invariant_holds_at_every_barrier_of_the_payment_cases() {
    let many: Vec<Paid> = (0..43).map(|n| paid(9 * 24 + 12, n, 99_999_999)).collect();
    let cases: [(&str, &[Paid]); 11] = [
        ("P0", &[]),
        ("P1", &[paid(DUE, 0, 2_500)]),
        ("P2", &[Paid { after: true, ..paid(DUE, 0, 2_500) }]),
        ("P3", &[paid(DUE, 0, 2_499)]),
        ("P4", &[paid(DUE - 12, 0, 1_250), paid(DUE, 1, 1_250)]),
        ("P6", &[paid(CUT, 0, 2_500)]),
        ("P7", &[paid(CUT + 1, 0, 2_500)]),
        ("P9", &[paid(9 * 24 + 12, 0, 40_000)]),
        ("P11", &[paid(9 * 24 + 12, 5, 2_500), paid(9 * 24 + 12, 3, 1_000), paid(9 * 24 + 12, 4, 1_000)]),
        ("P13", &[Paid { account: 1, ..paid(9 * 24 + 12, 0, 1_000) }]),
        ("P14", &many),
    ];
    for (case, payments) in cases {
        let run = oracle_run(&stream(payments));
        assert_eq!(run.images.len(), 61, "{case}");
        let notes = run.notes();
        assert_eq!(notes.payments.len(), payments.len(), "{case}");
        for image in &run.images {
            let (report, epoch) = (run.judge(&notes, image), image.header.epoch_id);
            assert_eq!(report.violations, [], "{case}, epoch {epoch}");
            // P2 has the one barrier with a payment that waits.
            let clean = !(case == "P2" && epoch == 25);
            for (n, evaluated) in [(19, true), (20, true), (21, clean), (22, true), (23, epoch > 1)] {
                assert_eq!((report.evaluated.contains(&v(n)), is_skipped(&report, n)), (evaluated, !evaluated), "{case}, epoch {epoch}, V{n}");
            }
        }
    }
}

/// The table of a run in which the last payment was refused, beside the ingress that holds it. In one stream that
/// payment is still in the open cycle at the end, in the other it would stand on a statement.
// @spec NC-GYM-CARD-PROOF-661, NC-GYM-CARD-RULES-INV-033
#[test]
fn a_payment_that_was_wrongly_dead_lettered_and_never_taken_breaks_v22_and_no_other_invariant() {
    for last in [CUT + 24, DUE - 24] {
        let first = paid(9 * 24 + 12, 0, 2_500);
        let (whole, without) = (oracle_run(&stream(&[first, paid(last, 1, 700)])), oracle_run(&stream(&[first])));
        let notes = whole.notes();
        let mut lost = 0;
        for (right, wrong) in whole.images.iter().zip(&without.images) {
            let h = &right.header;
            let arrived = h.epoch_id > last / 24;
            let offsets = [h.ingress_record_offset, h.egress_record_offset, h.dlq_record_offset + u64::from(arrived)];
            let image = sealed_image(&wrong.slots, h.epoch_id, h.barrier_timestamp_ns, offsets);
            // The image before this one is of the same damaged run.
            let damaged = Run { ingress: Vec::new(), egress: whole.egress.clone(), images: without.images.clone() };
            let report = damaged.judge(&notes, &image);
            let expected: &[(Invariant, u32, &str)] = if arrived { &[(v(22), 3, "payment_next"), (v(22), 3, "payments_window")] } else { &[] };
            assert_eq!(report.violations.iter().map(|x| (x.invariant, x.slot, x.field)).collect::<Vec<_>>(), expected, "epoch {}", h.epoch_id);
            lost += u32::from(arrived);
        }
        assert!(lost > 20, "{lost}");
    }
}

/// P2 from 26 January on: the minimum is there, a day late, so that one table fits both a mark and none.
// @spec NC-GYM-CARD-PROOF-645, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-RULES-INV-034
#[test]
fn a_mark_lost_after_a_late_payment_is_found_by_v23_alone() {
    let run = oracle_run(&stream(&[Paid { after: true, ..paid(DUE, 0, 2_500) }]));
    let notes = run.notes();
    for epoch in [26, 27] {
        assert_eq!(read(&run, epoch, 3, ledger2::PAST_DUE), 1);
        assert_eq!(read(&run, epoch, 3, ledger::CLOSED), 1);
    }
    assert_eq!(run.judge(&notes, &run.images[26]).violations, []);
    let report = run.judge(&notes, &run.with(27, &[(3, ledger2::PAST_DUE, 0)]));
    assert_eq!(report.violations.iter().map(|x| (x.invariant, x.slot, x.field)).collect::<Vec<_>>(), [(v(23), 3, "past_due")]);
}

/// P6 with the payment credited after the cycle close of its step instead of before it.
fn credited_too_late() -> (Run, Image) {
    let run = oracle_run(&stream(&[paid(CUT, 0, 2_500)]));
    // The barrier of 2 February is epoch 33.
    assert_eq!([read(&run, 33, 6, stmt2::PAYMENTS), read(&run, 33, 6, stmt::NEW), read(&run, 33, 3, ledger2::PAYMENTS)], [2_500, 27_500, 0]);
    let image = run.with(33, &[(6, stmt2::PAYMENTS, 0), (6, stmt::NEW, 30_000), (3, ledger2::PAYMENTS, 2_500)]);
    (run, image)
}

// @spec NC-GYM-CARD-PROOF-593
#[test]
fn a_payment_credited_after_the_cut_instead_of_before_passes_every_invariant() {
    let (run, image) = credited_too_late();
    let report = run.judge(&run.notes(), &image);
    assert_eq!(report.violations, []);
    for n in (1..=5).chain(19..=23) {
        assert!(report.evaluated.contains(&v(n)), "V{n}");
    }
}

/// A run in memory for the comparison, with one image in the place of its own.
struct Finished {
    run: Run,
    epochs: Epochs,
}
impl Subject for Finished {
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError> {
        Ok(Box::new(&self.run.ingress[..]))
    }
    fn epochs(&self) -> &Epochs {
        &self.epochs
    }
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError> {
        Ok(Ok(self.run.images[epoch_id as usize - 1].clone()))
    }
    fn egress(&self) -> Result<Vec<u8>, ProofError> {
        Ok(self.run.egress.clone())
    }
    fn dlq(&self) -> Result<Vec<u8>, ProofError> {
        Ok(Vec::new())
    }
}

// @spec NC-GYM-CARD-PROOF-594
#[test]
fn a_payment_credited_after_the_cut_instead_of_before_is_found_by_the_comparison() {
    let (run, image) = credited_too_late();
    let constants = RunConstants::new(&parameters(2)).unwrap();
    let compared = |mut run: Run, image: Option<Image>| {
        if let Some(image) = image {
            let h = image.header;
            let offsets = [h.ingress_record_offset, h.egress_record_offset, h.dlq_record_offset];
            run.images[32] = sealed_image(&image.slots, 33, h.barrier_timestamp_ns, offsets);
        }
        let epochs = run.images.iter().map(|i| EpochLine::from_header(Mark::Closed, 1, &i.header)).collect();
        let mut finished = Finished { run, epochs: Epochs { epochs, ..Epochs::default() } };
        compare_core(&mut oracle(2), &constants, &mut finished, &EpochSelection::Ids(vec![33])).unwrap().difference
    };
    match compared(run, Some(image)) {
        Some(Difference::Slot { epoch_id, slot, field, engine, oracle, slots, .. }) => {
            assert_eq!((epoch_id, slot, field, engine, oracle), (33, 3, "cycle_payments", 2_500, 0));
            assert_eq!(slots, [3, 6]);
        }
        other => panic!("{other:?}"),
    }
    // The image as it was has no differing slot.
    let (run, _) = credited_too_late();
    assert!(!matches!(compared(run, None), Some(Difference::Slot { .. })));
}

// ---- The suite -----------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-595
#[test]
fn every_scale_covers_payments_and_hostile_payments() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let cases = cases(scale);
        for fixture in ["payments", "hostile-payments"] {
            assert_eq!(cases.iter().filter(|c| **c == case(fixture, false)).count(), 1, "{fixture}, {scale:?}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1063
#[test]
fn every_scale_covers_fees_and_hostile_fees() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let cases = cases(scale);
        for fixture in ["fees", "hostile-fees"] {
            assert_eq!(cases.iter().filter(|c| **c == case(fixture, false)).count(), 1, "{fixture}, {scale:?}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-596, NC-GYM-CARD-PROOF-198
#[test]
fn the_larger_scales_add_a_payment_fixture_for_each_kind_that_only_version_2_has() {
    let (one, two) = (crate::world::mutation_kinds(1), crate::world::mutation_kinds(2));
    let new: Vec<_> = two.iter().filter(|k| !one.contains(k)).collect();
    assert!(!new.is_empty());
    let of = |scale| cases(scale).into_iter().filter(|c| c.fixture.starts_with("hostile-payments-")).collect::<Vec<_>>();
    assert_eq!(of(Scale::Fast), []);
    for scale in [Scale::Release, Scale::Long] {
        assert_eq!(of(scale), new.iter().map(|k| case(&format!("hostile-payments-{k}"), false)).collect::<Vec<_>>());
        // Those of version 1 are no kinds of `golden` at version 2, and the other way round.
        assert!(new.iter().all(|k| !cases(scale).contains(&case(&format!("hostile-{k}"), false))));
    }
}
