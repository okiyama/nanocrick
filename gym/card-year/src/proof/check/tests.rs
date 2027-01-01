// lane: proof-check
//! The checker on tables written by hand from `rules-design.md` §4 and §10. The offsets below are copied from
//! the spec lines WIRE-102 to WIRE-106, not taken from `wire`, so that a wrong layout is noticed here.
//! A violation names the slot and the field on the left of the spec's formula.

use super::*;
use crate::wire::RunParams;
use nanocrick::abi::{bytemuck, record_crc32};
use nanocrick::WireRecord;

/// Rules version 2.
pub(crate) mod payments;

/// Offset and width.
#[derive(Clone, Copy)]
pub(crate) struct F(pub usize, pub usize);

pub(crate) mod world {
    use super::F;
    pub const RUN_TAG: F = F(0, 8);
    pub const LAST_SETTLE: F = F(8, 8);
    pub const WINDOWS: F = F(16, 4);
    pub const DAYS_CLOSED: F = F(20, 4);
    pub const TICKS_IGNORED: F = F(24, 4);
    pub const RECON_BREAKS: F = F(28, 4);
}
pub(crate) mod auth {
    use super::F;
    pub const STATUS: F = F(0, 1);
    pub const CYCLE_DAY: F = F(1, 1);
    pub const BASE: F = F(2, 2);
    pub const NEXT: F = F(4, 2);
    pub const OTB: F = F(8, 8);
    pub const LOG: F = F(16, 8);
    pub const LIMIT: F = F(24, 4);
    pub const HOLDS: F = F(28, 4);
}
pub(crate) mod ledger {
    use super::F;
    pub const POSTED: F = F(0, 8);
    pub const HOLDS: F = F(8, 8);
    pub const PURCHASES: F = F(16, 8);
    pub const CLOSED: F = F(24, 2);
    pub const COUNT: F = F(26, 2);
}
pub(crate) mod stmt {
    use super::F;
    pub const PREVIOUS: F = F(0, 8);
    pub const PURCHASES: F = F(8, 8);
    pub const NEW: F = F(16, 8);
    pub const CLOSING: F = F(24, 4);
    pub const CUT: F = F(28, 4);
    pub const DUE: F = F(32, 4);
    pub const COUNT: F = F(36, 2);
    pub const INDEX: F = F(38, 2);
    pub const STATUS: F = F(40, 1);
}
pub(crate) mod appr {
    use super::F;
    pub const LEGS: F = F(0, 1);
    pub const REQUEST: F = F(4, 4);
    pub const CLEARING: F = F(16, 4);
    pub const STATE: F = F(48, 1);
    pub const RESPONSE: F = F(49, 1);
    pub const FLAGS: F = F(50, 1);
    pub const HOLD: F = F(52, 4);
    pub const POSTED: F = F(56, 4);
}

pub(crate) const DAY: u64 = 86_400_000_000_000;
/// 2028-01-01.
pub(crate) const JAN_1: u32 = 21_184;

/// A table, the approvals its egress names, and its run constants.
#[derive(Clone)]
pub(crate) struct Hand {
    pub constants: RunConstants,
    pub slots: Vec<u8>,
    pub egress: Vec<u32>,
}

impl Hand {
    fn new(accounts: u32, days: u32, approvals: u32) -> Hand {
        let params = RunParams { accounts, start_day: JAN_1, days, approvals, issuers: 4, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 7 };
        let constants = RunConstants::new(&params).unwrap();
        let n = 1 + accounts * (2 + constants.statements() + approvals);
        Hand { constants, slots: vec![0; n as usize * 64], egress: Vec::new() }
    }
    pub fn auth(&self, a: u32) -> u32 {
        1 + a
    }
    pub fn ledger(&self, a: u32) -> u32 {
        1 + self.constants.accounts() + a
    }
    pub fn statement(&self, a: u32, c: u32) -> u32 {
        1 + 2 * self.constants.accounts() + a * self.constants.statements() + c
    }
    pub fn approval(&self, a: u32, n: u32) -> u32 {
        1 + self.constants.accounts() * (2 + self.constants.statements()) + a * self.constants.approvals() + n
    }
    pub fn put(&mut self, slot: u32, f: F, value: i64) {
        let at = slot as usize * 64 + f.0;
        self.slots[at..at + f.1].copy_from_slice(&value.to_le_bytes()[..f.1]);
    }
    pub fn with(&self, slot: u32, f: F, value: i64) -> Hand {
        let mut t = self.clone();
        t.put(slot, f, value);
        t
    }
    fn set(&mut self, slot: u32, values: &[(F, i64)]) {
        for &(f, v) in values {
            self.put(slot, f, v);
        }
    }
    pub fn header(&self) -> SavepointHeader {
        let mut h: SavepointHeader = bytemuck::Zeroable::zeroed();
        h.epoch_id = 34;
        h.slot_count = self.slots.len() as u64 / 64;
        h.egress_record_offset = self.egress.len() as u64;
        h
    }
    pub fn egress_bytes(&self) -> Vec<u8> {
        self.egress.iter().flat_map(|&id| egress_record(id)).collect()
    }
    fn check(&self, clean: Option<bool>, well_formed: bool, previous: Option<&Hand>) -> CheckReport {
        check_image(&CheckInput {
            constants: &self.constants,
            well_formed,
            header: &self.header(),
            slots: &self.slots,
            clean,
            egress: Some(&self.egress_bytes()),
            previous: previous.map(|p| &p.slots[..]),
            notes: None,
        })
    }
}

/// An approved `AUTH_DECIDE` leg as egress holds it; only `approval_slot`, record byte 68, matters here.
fn egress_record(approval_slot: u32) -> Vec<u8> {
    let mut b = vec![0u8; 128];
    b[20] = 2;
    b[22] = 0x02;
    b[23] = 0xA0;
    b[68..72].copy_from_slice(&approval_slot.to_le_bytes());
    b
}

/// Two accounts over January and February 2028 after the TICK of 3 February 00:00, a clean barrier. It holds
/// every state, both flags, an unlogged request, a clearing without a request, two chained statements and an
/// uncut one.
pub(crate) fn irregular() -> Hand {
    let mut t = Hand::new(2, 60, 8);
    let now = JAN_1 + 33;
    t.set(
        0,
        &[
            (world::RUN_TAG, 7),
            (world::LAST_SETTLE, (now as u64 * DAY) as i64),
            (world::WINDOWS, 793),
            (world::DAYS_CLOSED, 33),
        ],
    );
    let s = |t: &mut Hand, slot, prev, purchases, closing: u32, due: u32, count, index| {
        t.set(
            slot,
            &[
                (stmt::PREVIOUS, prev),
                (stmt::PURCHASES, purchases),
                (stmt::NEW, prev + purchases),
                (stmt::CLOSING, closing as i64),
                (stmt::CUT, closing as i64 + 1),
                (stmt::DUE, due as i64),
                (stmt::COUNT, count),
                (stmt::INDEX, index),
                (stmt::STATUS, 1),
            ],
        );
    };
    // Account 0: cycle day 1, so due on the 24th.
    let (a, l) = (t.auth(0), t.ledger(0));
    t.set(a, &[(auth::STATUS, 1), (auth::CYCLE_DAY, 1), (auth::BASE, 6), (auth::NEXT, 6), (auth::OTB, 8_500), (auth::LIMIT, 50_000)]);
    t.set(l, &[(ledger::POSTED, 37_500), (ledger::HOLDS, 4_000), (ledger::PURCHASES, 1_500), (ledger::CLOSED, 2), (ledger::COUNT, 2)]);
    let (s0, s1) = (t.statement(0, 0), t.statement(0, 1));
    s(&mut t, s0, 0, 30_000, JAN_1, 21_207, 1, 0); // 1 January, due 24 January
    s(&mut t, s1, 30_000, 6_000, JAN_1 + 31, 21_238, 1, 1); // 1 February, due 24 February
    // legs, request, clearing, state, response, flags, hold, posted
    let rows: [[i64; 8]; 8] = [
        [3, 30_000, 30_000, 2, 1, 0, 0, 30_000], // cleared
        [1, 25_000, 0, 3, 2, 0, 0, 0],           // declined for funds
        [3, 5_000, 6_000, 2, 1, 2, 0, 6_000],    // cleared above the approval
        [1, 4_000, 0, 1, 1, 0, 4_000, 0],        // open
        [3, 90_000, 1_000, 3, 2, 1, 0, 1_000],   // declined, and cleared all the same
        [0, 0, 0, 0, 15, 0, 0, 0],               // passed over, its AUTH_RECORD missing
        [0; 8],
        [2, 0, 500, 2, 0, 1, 0, 500], // a clearing of a request nobody made
    ];
    for (n, r) in rows.iter().enumerate() {
        let slot = t.approval(0, n as u32);
        approval(&mut t, slot, *r);
    }
    // Account 1: cycle day 20, so due on the 15th.
    let (a, l, s0) = (t.auth(1), t.ledger(1), t.statement(1, 0));
    t.set(a, &[(auth::STATUS, 1), (auth::CYCLE_DAY, 20), (auth::BASE, 1), (auth::NEXT, 1), (auth::OTB, 8_000), (auth::LIMIT, 10_000)]);
    t.set(l, &[(ledger::POSTED, 2_000), (ledger::CLOSED, 1)]);
    s(&mut t, s0, 0, 2_000, JAN_1 + 19, 21_229, 1, 0); // 20 January, due 15 February
    let slot = t.approval(1, 0);
    approval(&mut t, slot, [3, 2_000, 2_000, 2, 1, 0, 0, 2_000]);
    t.egress = vec![t.approval(0, 0), t.approval(1, 0), t.approval(0, 2), t.approval(0, 3)];
    t
}

fn approval(t: &mut Hand, slot: u32, r: [i64; 8]) {
    use appr::*;
    let fields = [LEGS, REQUEST, CLEARING, STATE, RESPONSE, FLAGS, HOLD, POSTED];
    for (f, v) in fields.into_iter().zip(r) {
        t.put(slot, f, v);
    }
}

/// The worked example of `rules-design.md` §10 at CHECKPOINT 2, with account 1 never opened.
pub(crate) fn worked_example() -> Hand {
    let mut t = Hand::new(2, 31, 4);
    t.set(
        0,
        &[
            (world::RUN_TAG, 7),
            (world::LAST_SETTLE, ((JAN_1 as u64 + 1) * DAY) as i64),
            (world::WINDOWS, 25),
            (world::DAYS_CLOSED, 1),
        ],
    );
    t.set(1, &[(auth::STATUS, 1), (auth::CYCLE_DAY, 1), (auth::BASE, 2), (auth::NEXT, 2), (auth::OTB, 20_000), (auth::LIMIT, 50_000)]);
    t.set(3, &[(ledger::POSTED, 30_000), (ledger::CLOSED, 1)]);
    t.set(
        5,
        &[
            (stmt::PURCHASES, 30_000),
            (stmt::NEW, 30_000),
            (stmt::CLOSING, 21_184),
            (stmt::CUT, 21_185),
            (stmt::DUE, 21_207),
            (stmt::COUNT, 1),
            (stmt::STATUS, 1),
        ],
    );
    approval(&mut t, 7, [3, 30_000, 30_000, 2, 1, 0, 0, 30_000]);
    approval(&mut t, 8, [1, 25_000, 0, 3, 2, 0, 0, 0]);
    t.egress = vec![7];
    t
}

/// [`irregular`] with request 6 of account 0 decided and recorded after the last TICK: not a clean barrier.
fn mid_window() -> Hand {
    let mut t = irregular();
    t.put(1, auth::NEXT, 7);
    t.put(1, auth::LOG, 1);
    t.put(1, auth::HOLDS, 700);
    let slot = t.approval(0, 6);
    t.put(slot, appr::LEGS, 1);
    t.put(slot, appr::REQUEST, 700);
    t.egress.push(slot);
    t
}

fn v(n: u8) -> Invariant {
    Invariant::V(n)
}

fn found(report: &CheckReport, invariant: Invariant) -> Vec<(u32, &'static str)> {
    report.violations.iter().filter(|x| x.invariant == invariant).map(|x| (x.slot, x.field)).collect()
}

/// The table holds at a clean barrier, and with each change the invariant is reported at that slot and field.
fn holds_until_changed(t: &Hand, invariant: Invariant, changes: &[(u32, F, i64, u32, &'static str)]) {
    assert_eq!(t.check(Some(true), false, None).violations, []);
    for &(slot, f, value, at, field) in changes {
        let changed = t.with(slot, f, value);
        assert_ne!(changed.slots, t.slots, "slot {slot} byte {} already holds {value}", f.0);
        let got = found(&changed.check(Some(true), false, None), invariant);
        assert!(got.contains(&(at, field)), "{invariant:?}: slot {slot} byte {} := {value} gave {got:?}, not {field} of slot {at}", f.0);
    }
}

// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-RULES-INV-021
#[test]
fn one_table_and_the_run_parameters_are_enough_for_v1_to_v13_whether_or_not_the_stream_is_well_formed() {
    for (t, well_formed) in [(irregular(), false), (mid_window(), false), (worked_example(), true)] {
        let report = check_image(&CheckInput {
            constants: &t.constants,
            well_formed,
            header: &t.header(),
            slots: &t.slots,
            clean: None,
            egress: None,
            previous: None,
            notes: None,
        });
        assert_eq!(report.violations, []);
        for n in 1..=13 {
            assert!(report.evaluated.contains(&v(n)), "V{n}");
        }
        let skipped: Vec<Invariant> = report.skipped.iter().map(|s| s.0).collect();
        let mut expected = vec![v(14), v(15), v(16), v(17), v(18)];
        if !well_formed {
            expected.extend([Invariant::ReconBreaks, Invariant::TicksIgnored, Invariant::ApprovalFlags]);
        }
        assert_eq!(skipped, expected);
        assert!(report.evaluated.iter().all(|i| !skipped.contains(i)));
    }
}

// @spec NC-GYM-CARD-RULES-INV-012
#[test]
fn the_table_of_a_run_that_has_applied_nothing_breaks_no_invariant() {
    let t = Hand::new(2, 60, 8);
    assert_eq!(t.check(Some(true), true, None).violations, []);
}

// @spec NC-GYM-CARD-RULES-INV-001, NC-GYM-CARD-PROOF-201
#[test]
fn v1_reports_confirmed_holds_that_are_not_the_sum_of_the_holds() {
    let t = irregular();
    let l = t.ledger(0);
    holds_until_changed(
        &t,
        v(1),
        &[
            (l, ledger::HOLDS, 4_001, l, "confirmed_holds"),
            (l, ledger::HOLDS, -4_000, l, "confirmed_holds"),
            (t.approval(0, 3), appr::HOLD, 3_999, l, "confirmed_holds"),
            // The last approval of the block belongs to the sum.
            (t.approval(1, 7), appr::HOLD, 1, t.ledger(1), "confirmed_holds"),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-INV-002, NC-GYM-CARD-PROOF-201
#[test]
fn v2_reports_a_posted_balance_that_is_not_the_sum_of_the_postings() {
    let t = irregular();
    let l = t.ledger(0);
    holds_until_changed(
        &t,
        v(2),
        &[
            (l, ledger::POSTED, 37_499, l, "posted_balance"),
            (t.approval(0, 7), appr::POSTED, 501, l, "posted_balance"),
            (t.approval(1, 0), appr::POSTED, 0, t.ledger(1), "posted_balance"),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-INV-003, NC-GYM-CARD-PROOF-201
#[test]
fn v3_reports_a_cut_statement_that_is_unmarked_misnumbered_or_out_of_the_chain() {
    let t = irregular();
    let (s0, s1) = (t.statement(0, 0), t.statement(0, 1));
    holds_until_changed(
        &t,
        v(3),
        &[
            (s0, stmt::STATUS, 0, s0, "status"),
            (s1, stmt::STATUS, 2, s1, "status"),
            (s1, stmt::INDEX, 0, s1, "cycle_index"),
            (s0, stmt::PREVIOUS, 1, s0, "previous_balance"),
            (s1, stmt::PREVIOUS, 29_999, s1, "previous_balance"),
            (s0, stmt::NEW, 30_001, s1, "previous_balance"),
            (s1, stmt::NEW, 36_001, s1, "new_balance"),
            (s1, stmt::PURCHASES, 5_999, s1, "new_balance"),
        ],
    );
}

/// [`irregular`] with the second statement of account 1 cut too, so that both accounts have all `C` statements.
fn all_cut() -> Hand {
    let mut t = irregular();
    let s = t.statement(1, 1);
    t.set(
        s,
        &[
            (stmt::PREVIOUS, 2_000),
            (stmt::NEW, 2_000),
            (stmt::CLOSING, 21_234), // 20 February
            (stmt::CUT, 21_235),
            (stmt::DUE, 21_258), // 15 March
            (stmt::INDEX, 1),
            (stmt::STATUS, 1),
        ],
    );
    t.put(t.ledger(1), ledger::CLOSED, 2);
    t
}

/// Every violation in order: a count above `C` breaks V3 at the LEDGER slot and nothing else, and V4 and V6 are
/// still judged over the statements that exist. By the formula, "statement `C`" of account 0 is the first one of
/// account 1, and that of account 1 is an approval; statement 65,534 lies past the table. None may be read.
// @spec NC-GYM-CARD-RULES-INV-003, NC-GYM-CARD-RULES-INV-004, NC-GYM-CARD-RULES-INV-006
#[test]
fn a_ledger_that_claims_more_statements_than_exist_breaks_v3_alone_and_hides_no_other_fault() {
    let t = all_cut();
    assert_eq!(t.check(Some(true), false, None).violations, []);
    let all = |t: &Hand| t.check(None, false, None).violations.iter().map(|x| (x.invariant, x.slot, x.field)).collect::<Vec<_>>();
    for a in 0..2 {
        let (l, last) = (t.ledger(a), t.statement(a, 1));
        let claim = (v(3), l, "cycles_closed");
        for closed in [3, 0xFFFF] {
            let t = t.with(l, ledger::CLOSED, closed);
            assert_eq!(all(&t), [claim], "account {a}, {closed}");
            // The balance is an operand of V2 as well; the open cycle is one of V4 alone.
            let balance = t.with(l, ledger::POSTED, 1);
            assert_eq!(all(&balance), [(v(2), l, "posted_balance"), claim, (v(4), l, "posted_balance")], "account {a}, {closed}");
            assert_eq!(all(&t.with(l, ledger::PURCHASES, 7)), [claim, (v(4), l, "posted_balance")], "account {a}, {closed}");
            assert_eq!(all(&t.with(last, stmt::DUE, 1)), [claim, (v(6), last, "due_day")], "account {a}, {closed}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-INV-004, NC-GYM-CARD-PROOF-201
#[test]
fn v4_reports_a_balance_that_is_not_the_last_statement_plus_the_open_cycle() {
    let t = irregular();
    let (l, s1) = (t.ledger(0), t.statement(0, 1));
    holds_until_changed(
        &t,
        v(4),
        &[
            (l, ledger::POSTED, 37_501, l, "posted_balance"),
            (l, ledger::PURCHASES, 0, l, "posted_balance"),
            (s1, stmt::NEW, 0, l, "posted_balance"),
            // Without a closed cycle, L is 0.
            (l, ledger::CLOSED, 0, l, "posted_balance"),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-INV-005, NC-GYM-CARD-PROOF-201
#[test]
fn v5_reports_any_byte_of_a_statement_that_is_not_cut_yet() {
    let t = irregular();
    let s = t.statement(1, 1);
    holds_until_changed(
        &t,
        v(5),
        &[
            (s, stmt::PREVIOUS, 1, s, "previous_balance"),
            (s, stmt::DUE, 1, s, "due_day"),
            (s, stmt::STATUS, 1, s, "status"),
            (s, F(63, 1), 1, s, "reserved"),
            (t.ledger(1), ledger::CLOSED, 0, t.statement(1, 0), "purchases"),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-INV-005
#[test]
fn v5_reaches_every_uncut_statement_and_not_only_the_next_one() {
    let mut t = Hand::new(2, 60, 8);
    let s = t.statement(0, 1);
    t.put(s, F(50, 1), 1);
    assert_eq!(found(&t.check(None, false, None), v(5)), [(s, "reserved")]);
}

// @spec NC-GYM-CARD-RULES-INV-006, NC-GYM-CARD-PROOF-201
#[test]
fn v6_reports_a_statement_with_a_wrong_closing_or_due_day() {
    let t = irregular();
    let s = t.statement(0, 0);
    holds_until_changed(
        &t,
        v(6),
        &[
            (s, stmt::CLOSING, 21_183, s, "closing_day"), // 31 December
            (s, stmt::CUT, 21_184, s, "closing_day"),     // cut on its own closing day
            (s, stmt::CUT, 21_187, s, "due_day"),         // 20 days before the due day
            (s, stmt::DUE, 21_208, s, "due_day"),         // the 25th
            (s, stmt::DUE, 21_176, s, "due_day"),         // the 24th of the month before
            // The account's cycle day is one operand.
            (t.auth(0), auth::CYCLE_DAY, 2, s, "closing_day"),
        ],
    );
    // Exactly 21 days are enough: cut on 3 January, due on the 24th.
    assert_eq!(found(&t.with(s, stmt::CUT, 21_186).check(Some(true), false, None), v(6)), []);
    // INV-006 asks for a fitting due day, not for the earliest: a month late is for the oracle to find.
    assert_eq!(found(&t.with(s, stmt::DUE, 21_238).check(Some(true), false, None), v(6)), []);
}

/// Both sides of the rule for `e`: `cycle_day + 23` up to 5, `cycle_day - 5` from 6 on.
// @spec NC-GYM-CARD-RULES-INV-006
#[test]
fn v6_takes_the_due_day_of_the_month_from_the_cycle_day_on_both_sides_of_five() {
    // Cycle day, and the due day in epoch days: 28 January for 5 January; 1 February for 6 January.
    for (cycle_day, due) in [(5, 21_211), (6, 21_215)] {
        let mut t = worked_example();
        t.put(1, auth::CYCLE_DAY, cycle_day);
        t.put(5, stmt::CLOSING, 21_183 + cycle_day);
        t.put(5, stmt::CUT, 21_184 + cycle_day);
        t.put(5, stmt::DUE, due);
        assert_eq!(found(&t.check(Some(true), true, None), v(6)), [], "cycle day {cycle_day}");
        for wrong in [due - 1, due + 1] {
            assert_eq!(found(&t.with(5, stmt::DUE, wrong).check(Some(true), true, None), v(6)), [(5, "due_day")]);
        }
    }
}

// @spec NC-GYM-CARD-RULES-INV-007, NC-GYM-CARD-PROOF-201
#[test]
fn v7_reports_a_response_on_the_wrong_side_of_the_window_base() {
    let t = irregular();
    let (five, six) = (t.approval(0, 5), t.approval(0, 6));
    holds_until_changed(
        &t,
        v(7),
        &[
            (five, appr::RESPONSE, 0, five, "response"),
            (six, appr::RESPONSE, 2, six, "response"),
            (t.auth(0), auth::BASE, 5, five, "response"),
            (t.auth(0), auth::BASE, 7, six, "response"),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-INV-008, NC-GYM-CARD-PROOF-201
#[test]
fn v8_reports_a_hold_that_does_not_belong_to_an_open_approved_and_recorded_request() {
    let t = irregular();
    let (open, declined) = (t.approval(0, 3), t.approval(0, 1));
    holds_until_changed(
        &t,
        v(8),
        &[
            (open, appr::HOLD, 0, open, "hold"),
            (open, appr::HOLD, 4_001, open, "hold"),
            (open, appr::REQUEST, 4_001, open, "hold"),
            (open, appr::STATE, 0, open, "hold"),
            (open, appr::LEGS, 0, open, "legs"),
            (open, appr::RESPONSE, 2, open, "response"),
            (declined, appr::HOLD, 25_000, declined, "hold"),
        ],
    );
    // A hold of 0 is no hold, also where the request amount is 0.
    let mut t = t;
    let six = t.approval(0, 6);
    approval(&mut t, six, [1, 0, 0, 1, 1, 0, 0, 0]);
    assert_eq!(found(&t.check(None, false, None), v(8)), [(six, "hold")]);
}

// @spec NC-GYM-CARD-RULES-INV-009, NC-GYM-CARD-PROOF-201
#[test]
fn v9_reports_a_posting_that_contradicts_the_clearing_or_the_state() {
    let t = irregular();
    let (cleared, open, unlogged) = (t.approval(0, 0), t.approval(0, 3), t.approval(0, 5));
    holds_until_changed(
        &t,
        v(9),
        &[
            (cleared, appr::POSTED, 29_999, cleared, "posted"),
            (cleared, appr::CLEARING, 29_999, cleared, "posted"),
            (cleared, appr::POSTED, 0, cleared, "posted"),
            (cleared, appr::STATE, 1, cleared, "posted"),
            (cleared, appr::STATE, 0, cleared, "posted"),
            (open, appr::STATE, 2, open, "posted"),
            (unlogged, appr::STATE, 2, unlogged, "posted"),
        ],
    );
}

/// Where `posted` equals `clearing_amount`, only the state can be wrong.
// @spec NC-GYM-CARD-RULES-INV-009
#[test]
fn v9_reports_a_posting_of_the_right_amount_in_states_pending_and_open() {
    for state in [0, 1] {
        let mut t = irregular();
        let slot = t.approval(0, 3);
        t.put(slot, appr::STATE, state);
        t.put(slot, appr::CLEARING, 9);
        t.put(slot, appr::POSTED, 9);
        assert!(found(&t.check(None, false, None), v(9)).contains(&(slot, "posted")), "state {state}");
    }
}

// @spec NC-GYM-CARD-RULES-INV-010, NC-GYM-CARD-PROOF-201
#[test]
fn v10_reports_a_declined_request_without_record_or_reason_or_with_an_unflagged_posting() {
    let t = irregular();
    let (plain, posted) = (t.approval(0, 1), t.approval(0, 4));
    holds_until_changed(
        &t,
        v(10),
        &[
            (plain, appr::LEGS, 0, plain, "legs"),
            (plain, appr::LEGS, 2, plain, "legs"),
            (plain, appr::RESPONSE, 0, plain, "response"),
            (plain, appr::RESPONSE, 1, plain, "response"),
            (plain, appr::FLAGS, 1, plain, "posted"),
            (posted, appr::FLAGS, 0, posted, "posted"),
            (posted, appr::POSTED, 0, posted, "posted"),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-INV-011, NC-GYM-CARD-PROOF-201
#[test]
fn v11_reports_an_over_cleared_flag_without_an_approved_cleared_and_exceeded_request() {
    let t = irregular();
    let (over, exact) = (t.approval(0, 2), t.approval(0, 0));
    holds_until_changed(
        &t,
        v(11),
        &[
            (over, appr::STATE, 3, over, "state"),
            (over, appr::RESPONSE, 2, over, "response"),
            (over, appr::REQUEST, 6_000, over, "posted"),
            (over, appr::POSTED, 5_000, over, "posted"),
            (over, appr::FLAGS, 3, over, "flags"),
            (exact, appr::FLAGS, 2, exact, "posted"),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-INV-012, NC-GYM-CARD-PROOF-201
#[test]
fn v12_reports_a_count_of_closed_days_that_does_not_follow_from_the_last_settlement() {
    let t = irregular();
    let day = |d: u64| ((JAN_1 as u64 + d) * DAY) as i64;
    holds_until_changed(
        &t,
        v(12),
        &[
            (0, world::DAYS_CLOSED, 32, 0, "days_closed"),
            (0, world::LAST_SETTLE, day(34), 0, "days_closed"),
            (0, world::LAST_SETTLE, day(33) - 1, 0, "days_closed"),
            // Before the first effective TICK, p is START_NS and no day is closed.
            (0, world::LAST_SETTLE, 0, 0, "days_closed"),
        ],
    );
    // Within the day nothing more is closed.
    assert_eq!(found(&t.with(0, world::LAST_SETTLE, day(34) - 1).check(Some(true), false, None), v(12)), []);
}

// @spec NC-GYM-CARD-RULES-INV-013, NC-GYM-CARD-PROOF-201
#[test]
fn v13_reports_every_reserved_byte_of_every_slot_kind_and_no_other_byte() {
    let t = irregular();
    let kinds: [(u32, Vec<usize>); 5] = [
        (0, (32..64).collect()),
        (t.auth(1), (6..8).chain(32..64).collect()),
        (t.ledger(1), (28..64).collect()),
        (t.statement(0, 1), (41..64).collect()),
        (t.approval(1, 7), [1, 51].into_iter().chain(24..48).collect()),
    ];
    assert_eq!(found(&t.check(Some(true), false, None), v(13)), []);
    for (slot, reserved) in kinds {
        for byte in 0..64 {
            let old = t.slots[slot as usize * 64 + byte] as i64;
            let got = found(&t.with(slot, F(byte, 1), old ^ 0x80).check(Some(true), false, None), v(13));
            let expected: &[(u32, &str)] = if reserved.contains(&byte) { &[(slot, "reserved")] } else { &[] };
            assert_eq!(got, expected, "slot {slot} byte {byte}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-INV-014, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-175
#[test]
fn v14_reports_an_open_to_buy_that_is_not_limit_less_balance_less_holds() {
    let t = irregular();
    let a = t.auth(0);
    holds_until_changed(
        &t,
        v(14),
        &[
            (a, auth::OTB, 8_501, a, "open_to_buy"),
            (a, auth::LIMIT, 49_999, a, "open_to_buy"),
            (t.ledger(0), ledger::POSTED, 37_501, a, "open_to_buy"),
            (t.ledger(0), ledger::HOLDS, 0, a, "open_to_buy"),
            (t.auth(1), auth::OTB, 0, t.auth(1), "open_to_buy"),
        ],
    );
}

/// "Open or not": an account that never opened but has a posting owes it out of an open-to-buy below zero.
// @spec NC-GYM-CARD-RULES-INV-014
#[test]
fn v14_covers_an_account_that_was_never_opened() {
    let mut t = worked_example();
    approval(&mut t, 11, [2, 0, 500, 2, 0, 1, 0, 500]);
    t.set(4, &[(ledger::POSTED, 500), (ledger::PURCHASES, 500), (ledger::COUNT, 1)]);
    assert_eq!(found(&t.check(Some(true), false, None), v(14)), [(2, "open_to_buy")]);
    t.put(2, auth::OTB, -500);
    assert_eq!(t.check(Some(true), false, None).violations, []);
}

// @spec NC-GYM-CARD-RULES-INV-015, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-175
#[test]
fn v15_reports_provisional_figures_left_after_a_settlement() {
    let t = irregular();
    let a = t.auth(0);
    holds_until_changed(
        &t,
        v(15),
        &[
            (a, auth::LOG, 0x20, a, "decision_log"),
            (a, auth::HOLDS, 1, a, "holds_window"),
            (a, auth::NEXT, 7, a, "window_base"),
            (a, auth::BASE, 5, a, "window_base"),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-INV-016, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-175
#[test]
fn v16_reports_a_clearing_not_posted_and_a_decided_request_not_confirmed() {
    let t = irregular();
    let (cleared, declined, open, unlogged) = (t.approval(0, 0), t.approval(0, 1), t.approval(0, 3), t.approval(0, 5));
    holds_until_changed(
        &t,
        v(16),
        &[
            (open, appr::LEGS, 3, open, "posted"),
            (cleared, appr::LEGS, 1, cleared, "posted"),
            (cleared, appr::POSTED, 0, cleared, "posted"),
            (declined, appr::STATE, 0, declined, "state"),
            (unlogged, appr::LEGS, 1, unlogged, "state"),
        ],
    );
}

// @spec NC-GYM-CARD-PROOF-176, NC-GYM-CARD-RULES-INV-019, NC-GYM-CARD-RULES-INV-020
#[test]
fn v14_to_v16_are_skipped_by_name_unless_the_barrier_is_known_to_be_clean() {
    let mut t = mid_window();
    t.put(1, auth::OTB, 1);
    let unposted = t.approval(0, 3);
    t.put(unposted, appr::LEGS, 3);
    for clean in [Some(false), None] {
        let report = t.check(clean, false, None);
        assert_eq!(report.violations, [], "{clean:?}");
        for n in 14..=16 {
            assert!(!report.evaluated.contains(&v(n)));
            assert!(report.skipped.iter().any(|(i, why)| *i == v(n) && !why.is_empty()), "V{n} {clean:?}");
        }
    }
    let report = t.check(Some(true), false, None);
    for n in 14..=16 {
        assert!(report.evaluated.contains(&v(n)));
        assert_ne!(found(&report, v(n)), [], "V{n}");
    }
}

// @spec NC-GYM-CARD-RULES-INV-017, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-184, NC-GYM-CARD-PROOF-559
#[test]
fn v17_reports_each_approval_whose_egress_records_are_not_exactly_one() {
    let t = irregular();
    let report = t.check(Some(true), false, None);
    assert_eq!(report.violations, []);
    assert!(report.evaluated.contains(&v(17)));
    let (cleared, declined) = (t.approval(0, 0), t.approval(0, 1));
    holds_until_changed(
        &t,
        v(17),
        &[
            // Approved in egress and declined in the table, and the reverse.
            (cleared, appr::RESPONSE, 2, cleared, "approval_slot"),
            (declined, appr::RESPONSE, 1, declined, "approval_slot"),
        ],
    );
    let with = |edit: &dyn Fn(&mut Vec<u32>)| {
        let mut e = t.clone();
        edit(&mut e.egress);
        found(&e.check(Some(true), false, None), v(17))
    };
    assert_eq!(with(&|e| e.truncate(3)), [(t.approval(0, 3), "approval_slot")], "a record is missing");
    assert_eq!(with(&|e| e.push(cleared)), [(cleared, "approval_slot")], "a record is there twice");
    // One missing and one twice: the counts alone would agree.
    assert_eq!(with(&|e| e[1] = cleared), [(cleared, "approval_slot"), (t.approval(1, 0), "approval_slot")]);
    assert_eq!(with(&|e| e.push(u32::MAX)), [(u32::MAX, "approval_slot")], "a record that names no slot");
}

// @spec NC-GYM-CARD-RULES-INV-017
#[test]
fn v17_counts_the_approved_entries_of_the_decision_log() {
    let t = mid_window();
    let six = t.approval(0, 6);
    assert_eq!(t.check(None, false, None).violations, []);
    assert_eq!(found(&t.with(1, auth::LOG, 2).check(None, false, None), v(17)), [(six, "approval_slot")]);
    // Entry 1 is request 7, whose approval has no egress record.
    assert_eq!(found(&t.with(1, auth::LOG, 0x11).check(None, false, None), v(17)), [(t.approval(0, 7), "approval_slot")]);
}

// @spec NC-GYM-CARD-PROOF-184
#[test]
fn v17_reads_the_egress_file_only_up_to_the_images_offset() {
    let t = irregular();
    let mut egress = t.egress_bytes();
    egress.extend(egress_record(t.approval(0, 0)));
    egress.extend([7u8; 50]);
    let check = |offset: u64| {
        let mut header = t.header();
        header.egress_record_offset = offset;
        check_image(&CheckInput {
            constants: &t.constants,
            well_formed: false,
            header: &header,
            slots: &t.slots,
            clean: Some(true),
            egress: Some(&egress),
            previous: None,
            notes: None,
        })
    };
    assert_eq!(check(4).violations, []);
    assert_eq!(found(&check(5), v(17)), [(t.approval(0, 0), "approval_slot")]);
}

/// Approved, the AUTH_RECORD missing at the end of the window; and approved after the clearing was posted.
// @spec NC-GYM-CARD-RULES-INV-017
#[test]
fn v17_counts_an_approved_request_whatever_its_state() {
    for (row, posted) in [([0, 0, 0, 0, 1, 0, 0, 0], 0), ([2, 0, 500, 2, 1, 1, 0, 500], 500)] {
        let mut t = irregular();
        let five = t.approval(0, 5);
        approval(&mut t, five, row);
        t.put(3, ledger::POSTED, 37_500 + posted);
        t.put(3, ledger::PURCHASES, 1_500 + posted);
        t.put(1, auth::OTB, 8_500 - posted);
        assert_eq!(t.check(Some(true), false, None).violations.iter().map(|x| (x.slot, x.invariant)).collect::<Vec<_>>(), [(five, v(17))]);
        t.egress.push(five);
        assert_eq!(t.check(Some(true), false, None).violations, []);
    }
}

/// Request `window_base + i` from `N` on has no approval. Its id by the formula is the next account's first
/// approval, which has an egress record of its own here and must not hide the entry.
// @spec NC-GYM-CARD-RULES-INV-017
#[test]
fn v17_reports_an_approved_log_entry_past_the_last_request_at_the_auth_slot() {
    let t = irregular();
    // Entry 2 of account 0 is request 8 = N.
    let past = t.with(1, auth::LOG, 0x100);
    assert_eq!(found(&past.check(None, false, None), v(17)), [(1, "decision_log")]);
    assert_eq!(found(&t.with(1, auth::LOG, 0x200).check(None, false, None), v(17)), [], "a declined entry");
    // The last account has no next one.
    assert_eq!(found(&t.with(2, auth::LOG, 1 << 60).check(None, false, None), v(17)), [(2, "decision_log")]);
}

// @spec NC-GYM-CARD-PROOF-184, NC-GYM-CARD-RULES-INV-017
#[test]
fn v17_reports_an_egress_file_that_ends_before_the_images_offset() {
    let t = irregular();
    let header = t.header();
    let whole = t.egress_bytes();
    let check = |egress: &[u8]| {
        let input = CheckInput { constants: &t.constants, well_formed: false, header: &header, slots: &t.slots, clean: None, egress: Some(egress), previous: None, notes: None };
        found(&check_image(&input), v(17))
    };
    assert_eq!(check(&whole), []);
    // Cut inside the last record, which is that of the open approval.
    assert_eq!(check(&whole[..whole.len() - 1]), [(0, "egress_record_offset"), (t.approval(0, 3), "approval_slot")]);
}

/// The table of [`irregular`] at an earlier barrier: the postings of the second cycle and later still to come.
fn earlier() -> Hand {
    let mut t = irregular();
    let s1 = t.statement(0, 1);
    for b in 0..64 {
        t.put(s1, F(b, 1), 0);
    }
    let (open, late) = (t.approval(0, 2), t.approval(0, 7));
    approval(&mut t, open, [1, 5_000, 0, 1, 1, 0, 5_000, 0]);
    approval(&mut t, late, [0; 8]);
    t
}

// @spec NC-GYM-CARD-RULES-INV-018, NC-GYM-CARD-PROOF-201
#[test]
fn v18_allows_the_transitions_of_the_rules_and_reports_every_other_one() {
    let (before, now) = (earlier(), irregular());
    let report = now.check(Some(true), false, Some(&before));
    assert_eq!(report.violations, []);
    assert!(report.evaluated.contains(&v(18)));
    let slot = now.approval(0, 0);
    for from in 0..=4u8 {
        for to in 0..=4u8 {
            let (b, n) = (before.with(slot, appr::STATE, from as i64), now.with(slot, appr::STATE, to as i64));
            let allowed = from == to || matches!((from, to), (0, 1..=3) | (1, 2));
            let expected: &[(u32, &str)] = if allowed { &[] } else { &[(slot, "state")] };
            assert_eq!(found(&n.check(Some(true), false, Some(&b)), v(18)), expected, "{from} to {to}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-INV-018, NC-GYM-CARD-PROOF-201
#[test]
fn v18_reports_any_changed_byte_of_a_statement_that_was_already_cut() {
    let (before, now) = (irregular(), irregular());
    let s = now.statement(0, 0);
    for byte in 0..64 {
        let old = now.slots[s as usize * 64 + byte] as i64;
        let got = found(&now.with(s, F(byte, 1), old ^ 1).check(Some(true), false, Some(&before)), v(18));
        assert_eq!(got.len(), 1, "byte {byte}: {got:?}");
        assert_eq!(got[0].0, s);
    }
    assert_eq!(found(&now.with(s, stmt::DUE, 1).check(Some(true), false, Some(&before)), v(18)), [(s, "due_day")]);
    // A statement cut since the earlier barrier is free to appear.
    assert_eq!(found(&now.check(Some(true), false, Some(&earlier())), v(18)), []);
}

// @spec NC-GYM-CARD-RULES-INV-029, NC-GYM-CARD-PROOF-545, NC-GYM-CARD-PROOF-201
#[test]
fn inv_029_reports_a_window_that_ends_before_it_begins_at_clean_barriers_and_others() {
    let t = irregular();
    let a = t.auth(0);
    for clean in [Some(true), Some(false), None] {
        let report = t.check(clean, false, None);
        assert_eq!(report.violations, []);
        assert!(report.evaluated.contains(&Invariant::WindowOrder));
        let got = found(&t.with(a, auth::NEXT, 5).check(clean, false, None), Invariant::WindowOrder);
        assert_eq!(got, [(a, "window_next")], "{clean:?}");
        assert_eq!(found(&t.with(a, auth::NEXT, 7).check(clean, false, None), Invariant::WindowOrder), []);
    }
}

// @spec NC-GYM-CARD-PROOF-545, NC-GYM-CARD-PROOF-187
#[test]
fn invariants_are_named_as_the_specs_name_them() {
    let names: Vec<String> = [v(1), v(18), v(30), Invariant::WindowOrder].into_iter().map(Invariant::name).collect();
    assert_eq!(names, ["V1", "V18", "V30", "INV-029"]);
    let others = [Invariant::ReconBreaks, Invariant::TicksIgnored, Invariant::ApprovalFlags].map(Invariant::name);
    assert_eq!(others, ["recon_breaks", "ticks_ignored", "approval_flags"]);
}

/// No manifest can name a version above 5, so the refusal is asked for directly.
// @spec NC-GYM-CARD-PROOF-188
#[test]
fn the_checker_follows_versions_1_to_5_and_says_why_it_judges_nothing_at_the_next() {
    assert!((1..=5).all(|version| not_followed(version).is_none()));
    let why = "are skipped: the checker follows rules versions 1 to 5 alone";
    for version in [6, 7, u32::MAX] {
        assert_eq!(not_followed(version), Some(format!("V1 to V30, VL1 to VL5, INV-029, recon_breaks, ticks_ignored and approval_flags {why}")));
    }
}

// @spec NC-GYM-CARD-PROOF-186, NC-GYM-CARD-RULES-INV-022, NC-GYM-CARD-RULES-INV-023, NC-GYM-CARD-RULES-INV-024
#[test]
fn a_well_formed_stream_allows_no_recon_break_no_ignored_tick_and_no_flag() {
    let t = worked_example();
    let well_formed_only = [Invariant::ReconBreaks, Invariant::TicksIgnored, Invariant::ApprovalFlags];
    let report = t.check(Some(true), true, None);
    assert_eq!(report.violations, []);
    assert!(well_formed_only.iter().all(|i| report.evaluated.contains(i)));
    for (slot, f, invariant, field) in [
        (0, world::RECON_BREAKS, Invariant::ReconBreaks, "recon_breaks"),
        (0, world::TICKS_IGNORED, Invariant::TicksIgnored, "ticks_ignored"),
        (7, appr::FLAGS, Invariant::ApprovalFlags, "flags"),
    ] {
        for value in [1, 2] {
            let changed = t.with(slot, f, value);
            assert_eq!(found(&changed.check(Some(true), true, None), invariant), [(slot, field)]);
            // The same table is legal in a stream that is not well formed.
            let other = changed.check(Some(true), false, None);
            assert_eq!(found(&other, invariant), []);
            assert!(!other.evaluated.contains(&invariant));
            assert!(other.skipped.iter().any(|s| s.0 == invariant));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-187
#[test]
fn a_violation_carries_invariant_epoch_slot_field_and_both_values() {
    let t = irregular();
    let l = t.ledger(0);
    let report = t.with(l, ledger::POSTED, 37_501).check(None, false, None);
    let expected = Violation {
        invariant: v(2),
        epoch_id: 34,
        slot: l,
        field: "posted_balance",
        expected: "37500".into(),
        found: "37501".into(),
    };
    assert!(report.violations.contains(&expected), "{:?}", report.violations);
}

// @spec NC-GYM-CARD-PROOF-202
#[test]
fn a_decline_for_the_wrong_reason_passes_every_invariant() {
    for t in [irregular(), worked_example()] {
        let slot = t.approval(0, 1);
        assert_eq!(t.slots[slot as usize * 64 + appr::RESPONSE.0], 2);
        assert_eq!(t.with(slot, appr::RESPONSE, 3).check(Some(true), false, Some(&t)).violations, []);
    }
}

/// `CheckInput` promises to accept any slot bytes: a damaged image is reported, never a panic.
#[test]
fn a_table_of_arbitrary_bytes_is_reported_and_never_panics() {
    let t = irregular();
    for fill in [0xFF, 0x80, 0x7F, 0x01] {
        let mut bad = t.clone();
        bad.slots.fill(fill);
        assert!(!bad.check(Some(true), true, Some(&t)).violations.is_empty());
        t.check(Some(true), true, Some(&bad));
        // With a possible count of statements their extreme days and balances are computed with.
        for a in 0..2 {
            bad.put(bad.ledger(a), ledger::CLOSED, 1);
        }
        assert!(!bad.check(Some(true), true, Some(&t)).violations.is_empty());
    }
}

/// The checker is the second line of evidence, so its files name neither the oracle nor the code they judge.
// @spec NC-GYM-CARD-PROOF-179, NC-GYM-CARD-PROOF-660
#[test]
fn the_checker_names_neither_the_oracle_nor_the_pipelines_own_rules() {
    let proof = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof");
    let mut files = vec![proof.join("check.rs"), proof.join("check_cmd.rs")];
    // Further files of the module, but for its tests: `tests.rs` and the directory `tests`.
    for directory in ["check", "check_cmd"] {
        let entries = std::fs::read_dir(proof.join(directory)).unwrap().map(|e| e.unwrap().path());
        files.extend(entries.filter(|p| p.file_stem().unwrap() != "tests"));
    }
    for file in files {
        let source = std::fs::read_to_string(&file).unwrap();
        for line in source.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for word in line.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
                assert!(!["nc_gym_card_oracle", "OracleModel", "ReferenceModel", "ops", "settle", "predict"].contains(&word), "{line}");
            }
        }
    }
}

// Clean barriers.

const START: u64 = JAN_1 as u64 * DAY;
const END: u64 = START + 31 * DAY;

fn record(status_flag: u8, sequence_id: u64, timestamp_ns: u64) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.status_flag = status_flag;
    r.sequence_id = sequence_id;
    r.timestamp_ns = timestamp_ns;
    r.record_flags = 1;
    r.record_crc32 = record_crc32(&r);
    r
}
fn tick(timestamp_ns: u64) -> WireRecord {
    record(status::TICK, 1, timestamp_ns)
}
fn checkpoint(epoch: u64) -> WireRecord {
    record(status::CHECKPOINT, epoch, START)
}
/// Rejected by the host for its layout 0, so a data record by its `status_flag` alone.
fn data() -> WireRecord {
    record(status::NORMAL, 1, START)
}
fn stale(mut r: WireRecord) -> WireRecord {
    r.record_crc32 ^= 1;
    r
}
fn barriers(records: &[WireRecord]) -> Vec<(u64, bool)> {
    let bytes: Vec<u8> = records.iter().flat_map(|r| bytemuck::bytes_of(r).to_vec()).collect();
    clean_barriers(&mut &bytes[..], &Hand::new(2, 31, 4).constants).unwrap().into_iter().collect()
}

// @spec NC-GYM-CARD-PROOF-177, NC-GYM-CARD-RULES-INV-019
#[test]
fn a_barrier_is_clean_when_only_control_records_follow_the_last_effective_tick() {
    let hour = DAY / 24;
    assert_eq!(barriers(&[data(), tick(START), checkpoint(1)]), [(2, true)]);
    assert_eq!(barriers(&[tick(START), data(), checkpoint(1)]), [(2, false)]);
    // A second CHECKPOINT after a clean one, and one with a leg between.
    assert_eq!(barriers(&[tick(START), checkpoint(1), checkpoint(2), data(), checkpoint(3)]), [(1, true), (2, true), (4, false)]);
    // Both ends of the range count, and one nanosecond outside does not.
    assert_eq!(barriers(&[data(), tick(END), checkpoint(1)]), [(2, true)]);
    assert_eq!(barriers(&[data(), tick(END + 1), checkpoint(1)]), [(2, false)]);
    assert_eq!(barriers(&[data(), tick(START - 1), checkpoint(1)]), [(2, false)]);
    // A TICK that repeats or goes back settles nothing.
    for ts in [START + hour, START] {
        assert_eq!(barriers(&[tick(START + hour), data(), tick(ts), checkpoint(1)]), [(3, false)]);
    }
    // A TICK outside the range is no "earlier such TICK": the next one inside is effective.
    assert_eq!(barriers(&[tick(END + 1), data(), tick(START), checkpoint(1)]), [(3, true)]);
}

// @spec NC-GYM-CARD-PROOF-177
#[test]
fn a_tick_the_host_rejects_settles_nothing_and_is_a_control_record_all_the_same() {
    let mut malformed = tick(START);
    malformed.domain_id = 1;
    malformed.record_crc32 = record_crc32(&malformed);
    for bad in [stale(tick(START)), malformed] {
        assert_eq!(barriers(&[data(), bad, checkpoint(1)]), [(2, false)]);
        assert_eq!(barriers(&[tick(START), bad, checkpoint(1)]), [(2, true)]);
        // Nor does it hide the TICK of the same time that follows.
        assert_eq!(barriers(&[data(), bad, tick(START), checkpoint(1)]), [(3, true)]);
    }
}

// @spec NC-GYM-CARD-PROOF-177
#[test]
fn a_record_that_is_no_control_record_makes_a_barrier_unclean_even_when_the_host_rejects_it() {
    for flag in [status::INVALID, status::NORMAL, status::ALERT, status::POISON, 0x77] {
        assert_eq!(barriers(&[tick(START), stale(record(flag, 1, START)), checkpoint(1)]), [(2, false)], "{flag:#x}");
    }
}

// @spec NC-GYM-CARD-PROOF-178
#[test]
fn without_an_effective_tick_a_barrier_is_clean_only_when_control_records_alone_precede_it() {
    assert_eq!(barriers(&[checkpoint(1)]), [(0, true)]);
    assert_eq!(barriers(&[stale(tick(START)), tick(END + 1), checkpoint(1)]), [(2, true)]);
    assert_eq!(barriers(&[data(), checkpoint(1), checkpoint(2)]), [(1, false), (2, false)]);
}

/// A barrier is an *accepted* CHECKPOINT (`rules-design.md` §7), and nothing after an accepted END_OF_STREAM is applied.
// @spec NC-GYM-CARD-PROOF-180
#[test]
fn a_rejected_checkpoint_is_no_barrier() {
    let end = record(status::END_OF_STREAM, 0, END);
    let records = [tick(START), stale(checkpoint(9)), checkpoint(5), checkpoint(5), checkpoint(4), checkpoint(6), end, checkpoint(7)];
    assert_eq!(barriers(&records), [(2, true), (5, true)]);
}

// The suite.

fn case(fixture: &str, killed: bool) -> Case {
    Case { fixture: fixture.into(), killed }
}

// @spec NC-GYM-CARD-PROOF-197, NC-GYM-CARD-PROOF-200, NC-GYM-CARD-PROOF-1203, NC-GYM-CARD-PROOF-1266
#[test]
fn every_scale_covers_golden_hostile_and_a_kill_run_over_hostile_short() {
    let of_version_1 = [case("golden", false), case("hostile", false), case("hostile-short", true)];
    let of_version_2 = [case("payments", false), case("hostile-payments", false)];
    let of_version_3 = [case("fees", false), case("hostile-fees", false)];
    let of_version_4 = [case("expiry", false), case("hostile-expiry", false)];
    let of_version_5 = [case("limits", false), case("hostile-limits", false)];
    assert_eq!(cases(Scale::Fast), [&of_version_1[..], &of_version_2, &of_version_3, &of_version_4, &of_version_5].concat());
}

// @spec NC-GYM-CARD-PROOF-1203
#[test]
fn release_and_long_add_the_fixture_of_the_clearings_after_an_expiry_and_fast_has_it_not() {
    let late = case("hostile-expiry-clearing_after_expiry", false);
    let held = [Scale::Fast, Scale::Release, Scale::Long].map(|scale| cases(scale).iter().filter(|c| **c == late).count());
    assert_eq!(held, [0, 1, 1]);
}

// @spec NC-GYM-CARD-PROOF-1266
#[test]
fn release_and_long_add_one_fixture_for_each_kind_that_only_version_5_has() {
    let of = |scale| cases(scale).into_iter().filter(|c| c.fixture.starts_with("hostile-limits-")).collect::<Vec<_>>();
    let kinds = ["limit_repeated", "limit_changed", "limit_out_of_range", "limit_bad_timestamp", "limit_payload_nonzero", "limit_before_opening", "request_repeated_after_limit"];
    assert_eq!(of(Scale::Fast), []);
    for scale in [Scale::Release, Scale::Long] {
        let mut found = of(scale);
        found.sort_by_key(|c| kinds.iter().position(|kind| c.fixture.ends_with(kind)));
        assert_eq!(found, kinds.map(|kind| case(&format!("hostile-limits-{kind}"), false)), "{scale:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-197, NC-GYM-CARD-PROOF-198, NC-GYM-CARD-PROOF-199, NC-GYM-CARD-PROOF-200
#[test]
fn the_larger_scales_add_dense_every_mutation_kind_and_the_slice() {
    let (fast, release, long) = (cases(Scale::Fast), cases(Scale::Release), cases(Scale::Long));
    assert!(release.starts_with(&fast));
    assert!(release.contains(&case("dense", false)));
    for kind in crate::world::mutation_kinds(1) {
        assert!(release.contains(&case(&format!("hostile-{kind}"), false)), "{kind}");
    }
    assert!(!release.contains(&case("slice", false)));
    assert!(long.starts_with(&release));
    assert!(long.contains(&case("slice", false)));
}

// ---- the suite `invariants` ----

// @spec NC-GYM-CARD-PROOF-676
#[test]
fn an_image_that_no_invariant_judged_fails_the_suite() {
    let name = |what: &str| format!("a stream: {what}");
    let skipped = CheckReport { skipped: vec![(Invariant::V(1), "a reason")], ..CheckReport::default() };
    let judged = CheckReport { evaluated: vec![Invariant::V(1)], ..CheckReport::default() };
    for (checked, passes) in [(&judged, true), (&skipped, false), (&CheckReport::default(), false)] {
        let mut report = SuiteReport::new(Suite::Invariants, crate::proof::scale::Scale::Fast);
        report.cases_passed = 1;
        image_judged(&mut report, &name, 7, checked);
        report.floor(&name("image judged"), 1);
        assert_eq!(report.passed_with(&[]), passes, "{}", report.render());
        assert_eq!(report.assertions["a stream: image judged"].evaluated, 1);
    }
}
