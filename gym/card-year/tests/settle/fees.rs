// lane: settle
//! Settlement at rules version 3 (`rules-design.md` §6.6): the late fee, its amount and its place on the statement,
//! with the harness of `settle.rs` and `settle/payments.rs`. The worked cases F0 to F22 of §10.3 run as streams
//! through the engine; every number of theirs below is typed in from the page.
//!
//! `SETTLE` and `STMT` ids are `NC-GYM-CARD-RULES`, `TICK` ids are `NC-GYM-CARD-ENGINE`, unless spelled out.

use super::index::{run_with, SHAPES};
use super::payments::assert_holds;
use super::*;
use nc_gym_card::proof::fixtures::fixture;
use nc_gym_card::run::{assemble, run_constants, Options, Seams, Topology};
use nc_gym_card::world::{self, params::HoldParams, params::LateFeeParams, params::PaymentParams, params::Rules};
use std::path::Path;

const LIMIT: u32 = 1_000_000;
const FIRST: u32 = 3_000;
const REPEAT: u32 = 4_100;

impl Run {
    /// The same table in a run of version 3 with these amounts.
    pub(super) fn with_fees(mut self, late_fee_first: u32, late_fee_repeat: u32) -> Run {
        let params = RunParams { rules_version: 3, late_fee_first, late_fee_repeat, ..*self.constants.params() };
        self.constants = RunConstants::new(&params).expect("accepted parameters");
        self
    }
    /// A run with these amounts at rules version 1 or 2, where they mean nothing.
    fn with_idle_fees(mut self, rules_version: u32, late_fee_first: u32, late_fee_repeat: u32) -> Run {
        let params = RunParams { rules_version, late_fee_first, late_fee_repeat, ..*self.constants.params() };
        self.constants = RunConstants::new(&params).expect("accepted parameters");
        self
    }
}

// ---------------------------------------------------------------------------------------------------------
// The worked cases of §10.3
// ---------------------------------------------------------------------------------------------------------

/// One stream of §10.3. `case()` holds what the page says of every case unless the case says otherwise.
#[derive(Clone)]
pub(super) struct Case {
    pub(super) start: u32,
    pub(super) days: u32,
    pub(super) cycle_day: u8,
    pub(super) amounts: (u32, u32),
    /// Account, day, request number, cents: the request at 09:30 and its clearing at 15:15.
    pub(super) purchases: Vec<(u32, u32, u32, u32)>,
    /// Account, timestamp, cents; numbered from 0 in this order.
    pub(super) payments: Vec<(u32, u64, i64)>,
    /// Timestamp, number, cents: payments to account 0 in this order, after those of `payments` at equal times.
    pub(super) numbered: Vec<(u64, u16, i64)>,
    /// What is stamped with the second of a TICK at midnight stands before its CHECKPOINT and not after it.
    pub(super) before_checkpoint: bool,
    /// Neither TICK nor CHECKPOINT after the first and before the second of two timestamps.
    pub(super) silent: Vec<(u64, u64)>,
}

/// A run of `days` from 1 January 2028 in which account 0 buys for `purchase` cents on the first day.
pub(super) fn case(days: u32, purchase: u32) -> Case {
    Case {
        start: JAN_1,
        days,
        cycle_day: 1,
        amounts: (FIRST, REPEAT),
        purchases: vec![(0, JAN_1, 0, purchase)],
        payments: vec![],
        numbered: vec![],
        before_checkpoint: false,
        silent: vec![],
    }
}

/// Noon of a day of 2028.
fn noon(month: u32, day: u32) -> u64 {
    at(date(2028, month, day), 12)
}

fn midnight(year: u32, month: u32, day: u32) -> u64 {
    at(date(year, month, day), 0)
}

impl Case {
    fn paying(mut self, payments: &[(u64, i64)]) -> Case {
        self.payments.extend(payments.iter().map(|&(ts, cents)| (0, ts, cents)));
        self
    }
    fn silent(mut self, after: u64, before: u64) -> Case {
        self.silent.push((after, before));
        self
    }
    fn starting(mut self, start: u32) -> Case {
        self.start = start;
        self.purchases.iter_mut().for_each(|p| p.1 = start);
        self
    }
    /// The run at version 3, its table empty.
    pub(super) fn run(&self) -> Run {
        Run::new(2, self.start, self.days, 4).with_fees(self.amounts.0, self.amounts.1)
    }
    /// The records in stream order, and the epochs of the CHECKPOINTs.
    pub(super) fn records(&self, r: &Run) -> (Vec<WireRecord>, Vec<u64>) {
        let minute = 60 * SECOND_NS;
        // Data records with their time, in the order of the page at equal times.
        let mut data: Vec<(u64, Vec<WireRecord>)> = Vec::new();
        let mut accounts: Vec<u32> = self.purchases.iter().map(|p| p.0).chain(self.payments.iter().map(|p| p.0)).chain([0]).collect();
        accounts.sort_unstable();
        accounts.dedup();
        let mut message = 0;
        let mut next = || {
            message += 1;
            message
        };
        let opened = at(self.start - 1, 23);
        for &a in &accounts {
            data.push((opened, vec![wire::record::account_open(next(), opened, r.auth(a), LIMIT.into(), self.cycle_day)]));
        }
        for &(a, day, n, cents) in &self.purchases {
            let leg = |sequence_id, timestamp_ns| Leg {
                sequence_id,
                timestamp_ns,
                amount: cents.into(),
                account_slot: r.auth(a),
                approval_slot: r.approval(a, n),
                merchant: 77,
                mcc: 5_411,
                issuer: 1 + a as u16,
            };
            let (asked, cleared) = (at(day, 9) + 30 * minute, at(day, 15) + 15 * minute);
            let request = leg(next(), asked);
            data.push((asked, vec![request.auth_decide(), request.auth_record()]));
            data.push((cleared, vec![leg(next(), cleared).clearing()]));
        }
        let mut numbers = [0u16; 2];
        for &(a, ts, cents) in &self.payments {
            let number = numbers[a as usize];
            numbers[a as usize] += 1;
            data.push((ts, vec![wire::record::payment(next(), ts, r.ledger(a), r.auth(a), number, cents)]));
        }
        for &(ts, number, cents) in &self.numbered {
            data.push((ts, vec![wire::record::payment(next(), ts, r.ledger(0), r.auth(0), number, cents)]));
        }
        data.sort_by_key(|d| d.0);
        let (mut v, mut epochs, mut ticks) = (Vec::new(), Vec::new(), 0);
        let mut data = data.into_iter().peekable();
        let end = at(self.start + self.days, 0);
        for ts in (at(self.start, 0)..=end).step_by(HOUR as usize) {
            // What is stamped with the second of a TICK stands after it.
            while let Some((_, records)) = data.next_if(|d| d.0 < ts) {
                v.extend(records);
            }
            if self.silent.iter().any(|&(after, before)| after < ts && ts < before) {
                continue;
            }
            ticks += 1;
            v.push(wire::record::tick(ticks, ts));
            if ts % DAY_NS == 0 {
                while let Some((_, records)) = data.next_if(|d| self.before_checkpoint && d.0 == ts) {
                    v.extend(records);
                }
                epochs.push(epochs.len() as u64 + 1);
                v.push(wire::record::checkpoint(epochs.len() as u64, ts));
            }
        }
        assert!(data.next().is_none(), "every record lies before the end of the range");
        v.push(wire::record::end_of_stream(end));
        (v, epochs)
    }
    fn played(&self) -> Played {
        let r = self.run();
        let (records, epochs) = self.records(&r);
        let (steps, _) = run_stream(&r, records.clone(), epochs.clone());
        // Version 4 with a term that no hold here reaches.
        let (fourth, _) = run_stream(&self.run().with_hold_days(3_660), records, epochs);
        assert!(fourth.iter().map(|s| &s.after).eq(steps.iter().map(|s| &s.after)), "version 4 leaves the tables of version 3");
        Played { end: at(self.start + self.days, 0), r, steps }
    }
}

/// A case after its run.
struct Played {
    r: Run,
    steps: Vec<Step>,
    end: u64,
}

/// `statement(a, c)`: previous balance, purchases, their number, payments, late fee, new balance, minimum payment,
/// flags; then closing day, cut day and due day.
type Cut = ([i128; 8], [u32; 3]);

impl Played {
    fn after(&self, ts: u64) -> &[u8] {
        &self.steps.iter().find(|s| s.timestamp_ns == ts).unwrap_or_else(|| panic!("no TICK at {ts}")).after
    }
    /// `past_due`, `cycle_late_fee`, `posted_balance` and `open_to_buy` of an account after the TICK at `ts`.
    fn owes(&self, a: u32, ts: u64, [past_due, fee, balance, left]: [i128; 4]) {
        let (l, s) = (self.r.ledger(a), self.r.auth(a));
        assert_holds(&self.r, self.after(ts), &[(l, "past_due", past_due), (l, "cycle_late_fee", fee), (l, "posted_balance", balance), (s, "open_to_buy", left)]);
    }
    fn shows(&self, ts: u64, a: u32, c: u32, (amounts, days): Cut) {
        let t = self.r.statement(a, c);
        let names = ["previous_balance", "purchases", "purchase_count", "payments", "late_fee", "new_balance", "minimum_due", "flags"];
        let mut want: Vec<Change> = names.into_iter().zip(amounts).map(|(name, value)| (t, name, value)).collect();
        want.extend(["closing_day", "cut_day", "due_day"].into_iter().zip(days).map(|(name, day)| (t, name, day.into())));
        want.extend([(t, "status", 1), (t, "cycle_index", c.into())]);
        assert_holds(&self.r, self.after(ts), &want);
    }
    /// The whole of an account after the last TICK: every statement, then the ledger and the open-to-buy.
    fn ends(&self, a: u32, statements: &[Cut], owes: [i128; 4]) {
        for (c, &cut) in (0..).zip(statements) {
            self.shows(self.end, a, c, cut);
        }
        assert_eq!(statements.len() as u32, self.r.statements, "the test names every statement");
        let l = self.r.ledger(a);
        assert_holds(&self.r, self.after(self.end), &[(l, "cycles_closed", statements.len() as i128)]);
        assert_holds(&self.r, self.after(self.end), &[(l, "cycle_purchases", 0), (l, "cycle_payments", 0), (l, "payments_window", 0)]);
        self.owes(a, self.end, owes);
    }
    /// The TICKs after which `cycle_late_fee` of the account became another value than before, with that value.
    fn fees_set(&self, a: u32) -> Vec<(u64, i128)> {
        let l = self.r.ledger(a);
        let fee = |table: &[u8]| read(&table[l as usize * 64..][..64], field_of(SlotKind::Ledger, "cycle_late_fee", 3));
        self.steps.iter().filter(|s| fee(&s.before) != fee(&s.after)).map(|s| (s.timestamp_ns, fee(&s.after))).collect()
    }
}

/// S0 and S1 of F0, which other cases begin with.
const F0_S0: Cut = ([0, 600_000, 1, 0, 0, 600_000, 6_000, 0], [21_184, 21_185, 21_207]);
const F0_S1: Cut = ([600_000, 0, 0, 0, 3_000, 603_000, 9_030, 1], [21_215, 21_216, 21_238]);

// @spec NC-GYM-CARD-RULES-SETTLE-077, NC-GYM-CARD-RULES-SETTLE-078, NC-GYM-CARD-RULES-STMT-065, NC-GYM-CARD-RULES-STMT-066, NC-GYM-CARD-RULES-STMT-078
#[test]
fn f0_and_f1_a_missed_minimum_costs_the_first_amount_and_one_a_cycle_later_the_repeat_amount() {
    let p = case(91, 600_000).played();
    let s2 = ([603_000, 0, 0, 0, 4_100, 607_100, 10_171, 1], [21_244, 21_245, 21_267]);
    p.shows(midnight(2028, 1, 2), 0, 0, F0_S0);
    p.owes(0, at(date(2028, 1, 24), 23), [0, 0, 600_000, 400_000]);
    p.owes(0, midnight(2028, 1, 25), [1, 3_000, 603_000, 397_000]);
    p.owes(0, at(date(2028, 2, 1), 23), [1, 3_000, 603_000, 397_000]);
    p.shows(midnight(2028, 2, 2), 0, 1, F0_S1);
    p.owes(0, midnight(2028, 2, 2), [0, 0, 603_000, 397_000]);
    p.owes(0, midnight(2028, 2, 25), [1, 4_100, 607_100, 392_900]);
    p.shows(midnight(2028, 3, 2), 0, 2, s2);
    p.ends(0, &[F0_S0, F0_S1, s2], [1, 4_100, 611_200, 388_800]);
    // Charged and copied at these TICKs and never else.
    let [jan, feb, mar] = [(1, 25), (2, 25), (3, 25)].map(|(m, d)| midnight(2028, m, d));
    assert_eq!(p.fees_set(0), [(jan, 3_000), (midnight(2028, 2, 2), 0), (feb, 4_100), (midnight(2028, 3, 2), 0), (mar, 4_100)]);
}

/// S0 to S6 of F2 and F3.
const F2_S0_TO_S6: [Cut; 7] = [
    F0_S0,
    F0_S1,
    ([603_000, 0, 0, 10_000, 0, 593_000, 5_930, 0], [21_244, 21_245, 21_267]),
    ([593_000, 0, 0, 10_000, 0, 583_000, 5_830, 0], [21_275, 21_276, 21_298]),
    ([583_000, 0, 0, 10_000, 0, 573_000, 5_730, 0], [21_305, 21_306, 21_328]),
    ([573_000, 0, 0, 10_000, 0, 563_000, 5_630, 0], [21_336, 21_337, 21_359]),
    ([563_000, 0, 0, 10_000, 0, 553_000, 5_530, 0], [21_366, 21_367, 21_389]),
];

// @spec NC-GYM-CARD-RULES-SETTLE-079, NC-GYM-CARD-RULES-STMT-067, NC-GYM-CARD-RULES-STMT-079
#[test]
fn f2_a_fee_six_cycles_ago_still_brings_the_repeat_amount_and_so_does_a_repeat_fee() {
    let p = case(274, 600_000).paying(&[2, 3, 4, 5, 6].map(|month| (noon(month, 20), 10_000))).played();
    let s7 = ([553_000, 0, 0, 0, 4_100, 557_100, 9_671, 1], [21_397, 21_398, 21_420]);
    let s8 = ([557_100, 0, 0, 0, 4_100, 561_200, 9_712, 1], [21_428, 21_429, 21_451]);
    p.owes(0, midnight(2028, 7, 25), [1, 4_100, 557_100, 442_900]);
    p.shows(midnight(2028, 8, 2), 0, 7, s7);
    p.ends(0, &[&F2_S0_TO_S6[..], &[s7, s8]].concat(), [1, 4_100, 565_300, 434_700]);
}

// @spec NC-GYM-CARD-RULES-SETTLE-080, NC-GYM-CARD-RULES-STMT-068, NC-GYM-CARD-RULES-STMT-080
#[test]
fn f3_a_fee_seven_cycles_ago_no_longer_counts() {
    let p = case(274, 600_000).paying(&[2, 3, 4, 5, 6, 7].map(|month| (noon(month, 20), 10_000))).played();
    let s7 = ([553_000, 0, 0, 10_000, 0, 543_000, 5_430, 0], [21_397, 21_398, 21_420]);
    let s8 = ([543_000, 0, 0, 0, 3_000, 546_000, 8_460, 1], [21_428, 21_429, 21_451]);
    p.owes(0, midnight(2028, 7, 25), [0, 0, 543_000, 457_000]);
    p.owes(0, midnight(2028, 8, 25), [1, 3_000, 546_000, 454_000]);
    p.shows(midnight(2028, 9, 2), 0, 8, s8);
    p.ends(0, &[&F2_S0_TO_S6[..], &[s7, s8]].concat(), [1, 4_100, 550_100, 449_900]);
}

// @spec NC-GYM-CARD-RULES-STMT-102
#[test]
fn f21_a_fee_two_cycles_ago_brings_the_repeat_amount_over_the_turn_of_the_year() {
    let p = case(123, 600_000).starting(21_458).paying(&[(noon(11, 20), 10_000), (noon(12, 20), 10_000)]).played();
    let s0 = ([0, 600_000, 1, 0, 0, 600_000, 6_000, 0], [21_458, 21_459, 21_481]);
    let s1 = ([600_000, 0, 0, 0, 3_000, 603_000, 9_030, 1], [21_489, 21_490, 21_512]);
    let s2 = ([603_000, 0, 0, 10_000, 0, 593_000, 5_930, 0], [21_519, 21_520, 21_542]);
    let s3 = ([593_000, 0, 0, 10_000, 0, 583_000, 5_830, 0], [21_550, 21_551, 21_573]);
    p.ends(0, &[s0, s1, s2, s3], [1, 4_100, 587_100, 412_900]);
}

// @spec NC-GYM-CARD-RULES-STMT-104, NC-GYM-CARD-RULES-STMT-105
#[test]
fn f22_a_repeat_amount_below_the_first_is_charged_as_given_and_amounts_of_0_charge_nothing() {
    let p = Case { amounts: (4_100, 3_000), ..case(60, 600_000) }.played();
    p.ends(0, &[F0_S0, ([600_000, 0, 0, 0, 4_100, 604_100, 10_141, 1], S1_DAYS)], [1, 3_000, 607_100, 392_900]);
    let p = Case { amounts: (0, 0), ..case(60, 600_000) }.played();
    p.ends(0, &[F0_S0, ([600_000, 0, 0, 0, 0, 600_000, 6_000, 1], S1_DAYS)], [1, 0, 600_000, 400_000]);
}

/// F0 stopped at a CHECKPOINT between its first fee and its second due step, and the third, and gone on with by a process
/// that reads no record of the account.
// @spec NC-GYM-CARD-ENGINE-SETTLE-084, NC-GYM-CARD-ENGINE-SETTLE-085
#[test]
fn a_run_resumed_after_a_fee_charges_the_repeat_amount_at_the_next_missed_minimum() {
    let c = case(91, 600_000);
    let r = c.run();
    let (records, epochs) = c.records(&r);
    let whole = run_with(&r, &SimWorld::new(), &records, epochs.clone(), true, SHAPES[0], None);
    // The CHECKPOINT of day `d` of the range, from 1, is that of epoch `d`: 25 January, 2 and 24 February, 24 March.
    for epoch in [25, 26, 33, 55, 84] {
        for shape in [SHAPES[0], SHAPES[4]] {
            let sim = SimWorld::new();
            let first = run_with(&r, &sim, &records, epochs.clone(), true, shape, Some(epoch));
            let rest = run_with(&r, &sim, &records, epochs[epoch as usize..].to_vec(), true, shape, None);
            assert!(rest.tables[..] == whole.tables[first.tables.len()..], "stopped at epoch {epoch}, {shape:?}");
            let charged = [(midnight(2028, 2, 25), 607_100), (midnight(2028, 3, 25), 611_200)];
            for &(ts, balance) in charged.iter().filter(|c| c.0 > first.tables.last().unwrap().0) {
                let table = &rest.tables.iter().find(|t| t.0 == ts).expect("the due step").1;
                assert_holds(&r, table, &[(r.ledger(0), "cycle_late_fee", 4_100), (r.ledger(0), "posted_balance", balance)]);
            }
        }
    }
}

/// The same parameters with amounts that fit are accepted: `assemble_hands_the_amounts_…`.
// @spec NC-GYM-CARD-ENGINE-RUN-149
#[test]
fn a_manifest_with_a_late_fee_amount_above_65535_gives_no_run_constants() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("settle-fee-amounts");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut manifest = world::generate(&fixture("golden").expect("a fixture").params, &dir).expect("a manifest");
    for (late_fee_first, late_fee_repeat, name) in [(65_536, 0, "LATE_FEE_FIRST"), (0, 65_536, "LATE_FEE_REPEAT"), (u32::MAX, u32::MAX, "LATE_FEE_FIRST")] {
        manifest.params.rules = Rules::V3(PaymentParams::default(), LateFeeParams { late_fee_first, late_fee_repeat });
        let e = run_constants(&manifest).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("CARD-E-MANIFEST", 65), "{e}");
        assert!(e.to_string().contains(name), "{e}");
    }
}

/// F0 to its end by the pipeline of `assemble`, whose constants come from a manifest, at version 3 and at version 4. Its
/// purchase is cleared on the day of the request, so no hold is left to end.
// @spec NC-GYM-CARD-ENGINE-RUN-200
#[test]
fn assemble_hands_the_amounts_of_the_manifest_to_settlement_each_in_its_place() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("settle-fees");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut manifest = world::generate(&fixture("golden").expect("a fixture").params, &dir).expect("a manifest");
    let c = case(60, 600_000);
    let p = &mut manifest.params;
    (p.accounts, p.start_date, p.end_date, p.approvals_per_account, p.issuers) = (2, c.start, c.start + c.days - 1, 4, 4);
    let amounts = [(3_000, 4_100, 607_100), (4_100, 3_000, 607_100), (0, 4_100, 600_000), (65_535, 1, 606_001)];
    for (version, (late_fee_first, late_fee_repeat, balance)) in [3, 4].into_iter().flat_map(|v| amounts.map(|a| (v, a))) {
        let (payments, fees) = (PaymentParams::default(), LateFeeParams { late_fee_first, late_fee_repeat });
        manifest.params.rules = if version == 3 { Rules::V3(payments, fees) } else { Rules::V4(payments, fees, HoldParams::default()) };
        let r = c.run();
        let (records, epochs) = c.records(&r);
        let sim = SimWorld::new();
        sim.begin_run(epochs, r.table.slot_count());
        let seams = Seams {
            source: SimSource::new(&sim, records.into()),
            egress: SimSink::new(&sim, SinkKind::Egress),
            dlq: SimSink::new(&sim, SinkKind::Dlq),
            storage: SimStorage::new(&sim),
        };
        let table = Arc::new(Mutex::new(Vec::new()));
        let seen = table.clone();
        let wrap = |mut settlement: Settlement| {
            Ok(move |id: u64, ts: u64, table: &StateTable| {
                settlement.on_tick(id, ts, table);
                *seen.lock().unwrap() = table.as_bytes().to_vec();
            })
        };
        assemble(&manifest, &Options { topology: Topology::default(), ..Options::default() }, Path::new("/settle-fees/sp"), seams, wrap).unwrap().run().unwrap();
        // The first amount on S1, the repeat amount in the ledger; each at most the minimum missed, 6,000 for S0.
        let (l, s1, first) = (r.ledger(0), r.statement(0, 1), late_fee_first.min(6_000));
        let last = if first == 0 { 0 } else { late_fee_repeat };
        let table = table.lock().unwrap();
        assert_holds(&r, &table, &[(s1, "late_fee", first.into()), (l, "cycle_late_fee", last.into()), (l, "posted_balance", balance)]);
    }
}

/// S0 of the cases that begin with 30,000 cents.
const S0_OF_30_000: Cut = ([0, 30_000, 1, 0, 0, 30_000, 2_500, 0], [21_184, 21_185, 21_207]);
const S1_DAYS: [u32; 3] = [21_215, 21_216, 21_238];

// @spec NC-GYM-CARD-RULES-SETTLE-081, NC-GYM-CARD-RULES-SETTLE-082, NC-GYM-CARD-RULES-STMT-069, NC-GYM-CARD-RULES-STMT-081
#[test]
fn f4_a_fee_is_no_greater_than_the_minimum_that_was_missed() {
    let p = case(60, 30_000).played();
    let s1 = ([30_000, 0, 0, 0, 2_500, 32_500, 2_825, 1], S1_DAYS);
    p.owes(0, midnight(2028, 1, 25), [1, 2_500, 32_500, 967_500]);
    p.shows(midnight(2028, 2, 2), 0, 1, s1);
    p.owes(0, midnight(2028, 2, 25), [1, 2_825, 35_325, 964_675]);
    p.ends(0, &[S0_OF_30_000, s1], [1, 2_825, 35_325, 964_675]);
}

// @spec NC-GYM-CARD-RULES-SETTLE-083, NC-GYM-CARD-RULES-STMT-070, NC-GYM-CARD-RULES-STMT-082
#[test]
fn f5_a_fee_on_a_small_balance_is_no_greater_than_the_balance() {
    let p = case(60, 1_500).played();
    let s0 = ([0, 1_500, 1, 0, 0, 1_500, 1_500, 0], [21_184, 21_185, 21_207]);
    let s1 = ([1_500, 0, 0, 0, 1_500, 3_000, 2_500, 1], S1_DAYS);
    p.owes(0, midnight(2028, 1, 25), [1, 1_500, 3_000, 997_000]);
    p.shows(midnight(2028, 2, 2), 0, 1, s1);
    p.ends(0, &[s0, s1], [1, 2_500, 5_500, 994_500]);
}

// @spec NC-GYM-CARD-RULES-SETTLE-084, NC-GYM-CARD-RULES-SETTLE-072, NC-GYM-CARD-RULES-STMT-071, NC-GYM-CARD-RULES-STMT-083
#[test]
fn f6_one_cent_short_costs_the_whole_minimum_and_not_the_cent() {
    let p = case(60, 30_000).paying(&[(noon(1, 20), 2_499)]).played();
    let s1 = ([30_000, 0, 0, 2_499, 2_500, 30_001, 2_800, 1], S1_DAYS);
    p.owes(0, midnight(2028, 1, 25), [1, 2_500, 30_001, 969_999]);
    p.shows(midnight(2028, 2, 2), 0, 1, s1);
    p.ends(0, &[S0_OF_30_000, s1], [1, 2_800, 32_801, 967_199]);
}

// @spec NC-GYM-CARD-RULES-SETTLE-085, NC-GYM-CARD-RULES-STMT-084, NC-GYM-CARD-RULES-STMT-085
#[test]
fn f7_an_account_that_owes_nothing_misses_no_minimum() {
    let paid = Case { purchases: vec![], ..case(60, 0) }.paying(&[(at(JAN_1, 15) + 15 * 60 * SECOND_NS, 10_000)]).played();
    let s0 = ([0, 0, 0, 10_000, 0, -10_000, 0, 0], [21_184, 21_185, 21_207]);
    let s1 = ([-10_000, 0, 0, 0, 0, -10_000, 0, 0], S1_DAYS);
    paid.owes(0, midnight(2028, 1, 25), [0, 0, -10_000, 1_010_000]);
    paid.ends(0, &[s0, s1], [0, 0, -10_000, 1_010_000]);

    let idle = Case { purchases: vec![], ..case(60, 0) }.played();
    idle.ends(0, &[([0; 8], [21_184, 21_185, 21_207]), ([0; 8], S1_DAYS)], [0, 0, 0, 1_000_000]);
    assert!(paid.fees_set(0).is_empty() && idle.fees_set(0).is_empty());
}

// @spec NC-GYM-CARD-RULES-SETTLE-086, NC-GYM-CARD-RULES-SETTLE-073, NC-GYM-CARD-RULES-STMT-072, NC-GYM-CARD-RULES-STMT-086
#[test]
fn f8_a_payment_one_second_before_the_end_of_the_due_day_avoids_the_fee() {
    let p = case(60, 30_000).paying(&[(midnight(2028, 1, 25) - SECOND_NS, 30_000)]).played();
    let s1 = ([30_000, 0, 0, 30_000, 0, 0, 0, 0], S1_DAYS);
    p.owes(0, midnight(2028, 1, 25), [0, 0, 0, 1_000_000]);
    p.shows(midnight(2028, 2, 2), 0, 1, s1);
    p.ends(0, &[S0_OF_30_000, s1], [0, 0, 0, 1_000_000]);
    assert!(p.fees_set(0).is_empty());
}

// @spec NC-GYM-CARD-RULES-SETTLE-087, NC-GYM-CARD-RULES-SETTLE-075, NC-GYM-CARD-RULES-STMT-073, NC-GYM-CARD-RULES-STMT-087, NC-GYM-CARD-RULES-STMT-088
#[test]
fn f9_a_payment_on_the_second_of_the_due_step_or_after_it_leaves_the_fee_as_it_is() {
    for late in [0, SECOND_NS] {
        let p = case(60, 30_000).paying(&[(midnight(2028, 1, 25) + late, 30_000)]).played();
        let s1 = ([30_000, 0, 0, 30_000, 2_500, 2_500, 2_500, 1], S1_DAYS);
        p.owes(0, midnight(2028, 1, 25), [1, 2_500, 32_500, 967_500]);
        p.owes(0, at(date(2028, 1, 25), 1), [1, 2_500, 2_500, 997_500]);
        p.shows(midnight(2028, 2, 2), 0, 1, s1);
        p.ends(0, &[S0_OF_30_000, s1], [1, 2_500, 5_000, 995_000]);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-088, NC-GYM-CARD-RULES-SETTLE-089, NC-GYM-CARD-RULES-STMT-089, NC-GYM-CARD-RULES-STMT-090
#[test]
fn f10_a_due_day_on_the_28th_of_february_is_followed_by_the_1st_of_march_or_by_the_29th() {
    for (start, days, charged, s0_days, s1_days) in [
        (20_850, 59, midnight(2027, 3, 1), [20_854, 20_855, 20_877], [20_882, 20_883, 20_905]),
        (21_215, 60, midnight(2028, 2, 29), [21_219, 21_220, 21_242], [21_248, 21_249, 21_271]),
    ] {
        let p = Case { cycle_day: 5, ..case(days, 600_000) }.starting(start).played();
        p.owes(0, charged - HOUR, [0, 0, 600_000, 400_000]);
        p.owes(0, charged, [1, 3_000, 603_000, 397_000]);
        p.ends(0, &[(F0_S0.0, s0_days), (F0_S1.0, s1_days)], [1, 4_100, 607_100, 392_900]);
    }
}

/// The amounts on the four statements of F11 and F19.
const F11: [[i128; 8]; 4] =
    [F0_S0.0, F0_S1.0, [603_000, 0, 0, 0, 4_100, 607_100, 10_171, 1], [607_100, 0, 0, 0, 4_100, 611_200, 10_212, 1]];

// @spec NC-GYM-CARD-RULES-STMT-074, NC-GYM-CARD-RULES-STMT-091
#[test]
fn f11_the_look_back_over_six_cycles_does_not_stop_at_the_end_of_the_year() {
    let p = case(123, 600_000).starting(21_458).played();
    let days = [[21_458, 21_459, 21_481], [21_489, 21_490, 21_512], [21_519, 21_520, 21_542], [21_550, 21_551, 21_573]];
    p.owes(0, midnight(2028, 10, 25), [1, 3_000, 603_000, 397_000]);
    p.owes(0, midnight(2028, 11, 25), [1, 4_100, 607_100, 392_900]);
    p.owes(0, midnight(2028, 12, 25), [1, 4_100, 611_200, 388_800]);
    p.shows(midnight(2029, 1, 2), 0, 3, (F11[3], days[3]));
    p.owes(0, midnight(2029, 1, 25), [1, 4_100, 615_300, 384_700]);
    let all: Vec<Cut> = F11.into_iter().zip(days).collect();
    p.ends(0, &all, [1, 4_100, 615_300, 384_700]);
}

/// F12, F13: no TICK from 24 January 23:00 to 2 February 00:00.
fn silent_over_the_due_day() -> Case {
    case(60, 600_000).silent(at(date(2028, 1, 24), 23), midnight(2028, 2, 2))
}

// @spec NC-GYM-CARD-RULES-SETTLE-090, NC-GYM-CARD-RULES-STMT-061, NC-GYM-CARD-RULES-STMT-076, NC-GYM-CARD-RULES-STMT-092
#[test]
fn f12_a_fee_charged_in_the_step_that_closes_the_cycle_stands_on_that_statement() {
    let p = silent_over_the_due_day().played();
    p.shows(midnight(2028, 2, 2), 0, 1, F0_S1);
    p.owes(0, midnight(2028, 2, 2), [0, 0, 603_000, 397_000]);
    p.ends(0, &[F0_S0, F0_S1], [1, 4_100, 607_100, 392_900]);
}

// @spec NC-GYM-CARD-RULES-STMT-077, NC-GYM-CARD-RULES-STMT-093, NC-GYM-CARD-RULES-SETTLE-073
#[test]
fn f13_a_payment_of_the_minimum_in_the_window_that_spans_the_due_day_avoids_the_fee() {
    let p = silent_over_the_due_day().paying(&[(noon(1, 26), 6_000)]).played();
    let s1 = ([600_000, 0, 0, 6_000, 0, 594_000, 5_940, 0], S1_DAYS);
    p.shows(midnight(2028, 2, 2), 0, 1, s1);
    p.owes(0, midnight(2028, 2, 2), [0, 0, 594_000, 406_000]);
    p.ends(0, &[F0_S0, s1], [1, 3_000, 597_000, 403_000]);
}

// @spec NC-GYM-CARD-RULES-SETTLE-091, NC-GYM-CARD-RULES-STMT-094
#[test]
fn f14_a_first_amount_of_zero_marks_the_account_charges_nothing_and_counts_for_nothing() {
    let p = Case { amounts: (0, REPEAT), ..case(60, 600_000) }.played();
    let s1 = ([600_000, 0, 0, 0, 0, 600_000, 6_000, 1], S1_DAYS);
    p.owes(0, midnight(2028, 1, 25), [1, 0, 600_000, 400_000]);
    p.ends(0, &[F0_S0, s1], [1, 0, 600_000, 400_000]);
}

// @spec NC-GYM-CARD-RULES-STMT-095, NC-GYM-CARD-RULES-SETTLE-076
#[test]
fn f15_a_capped_fee_counts_as_a_fee() {
    let mut c = case(60, 30_000);
    c.purchases.push((0, date(2028, 1, 3), 1, 600_000));
    let p = c.played();
    let s1 = ([30_000, 600_000, 1, 0, 2_500, 632_500, 8_825, 1], S1_DAYS);
    p.owes(0, midnight(2028, 1, 25), [1, 2_500, 632_500, 367_500]);
    p.ends(0, &[S0_OF_30_000, s1], [1, 4_100, 636_600, 363_400]);
}

// @spec NC-GYM-CARD-RULES-STMT-096
#[test]
fn f16_a_fee_of_the_account_before_is_not_one_of_this_account() {
    let mut c = case(60, 600_000);
    c.purchases.push((1, JAN_1, 0, 600_000));
    c.payments.push((1, noon(1, 20), 10_000));
    let p = c.played();
    assert_eq!([p.r.ledger(1), p.r.statement(1, 0), p.r.statement(1, 1), p.r.approval(1, 0)], [4, 7, 8, 13]);
    p.owes(0, midnight(2028, 1, 25), [1, 3_000, 603_000, 397_000]);
    p.owes(1, midnight(2028, 1, 25), [0, 0, 590_000, 410_000]);
    p.ends(0, &[F0_S0, F0_S1], [1, 4_100, 607_100, 392_900]);
    let s1 = ([600_000, 0, 0, 10_000, 0, 590_000, 5_900, 0], S1_DAYS);
    p.ends(1, &[F0_S0, s1], [1, 3_000, 593_000, 407_000]);
}

// @spec NC-GYM-CARD-RULES-STMT-061, NC-GYM-CARD-RULES-STMT-058, NC-GYM-CARD-RULES-STMT-097
#[test]
fn f17_a_step_that_closes_two_cycles_puts_the_fee_on_the_first_statement_alone() {
    let p = case(61, 600_000).silent(at(date(2028, 1, 24), 23), midnight(2028, 3, 2)).played();
    let s1 = (F0_S1.0, [21_215, 21_245, 21_267]);
    let s2 = ([603_000, 0, 0, 0, 0, 603_000, 6_030, 0], [21_244, 21_245, 21_267]);
    p.ends(0, &[F0_S0, s1, s2], [0, 0, 603_000, 397_000]);
}

// @spec NC-GYM-CARD-RULES-STMT-098
#[test]
fn f18_a_statement_whose_due_day_comes_after_the_next_close_brings_no_fee() {
    let first = (at(JAN_1, 23), midnight(2028, 1, 15));
    let second = (at(date(2028, 1, 31), 23), midnight(2028, 2, 26));
    let p = case(60, 600_000).silent(first.0, first.1).silent(second.0, second.1).played();
    let s0 = (F0_S0.0, [21_184, 21_198, 21_238]);
    let s1 = ([600_000, 0, 0, 0, 0, 600_000, 6_000, 0], [21_215, 21_240, 21_267]);
    p.ends(0, &[s0, s1], [0, 0, 600_000, 400_000]);
    assert!(p.fees_set(0).is_empty());
}

// @spec NC-GYM-CARD-RULES-STMT-099
#[test]
fn f19_with_cycle_day_28_the_fees_of_f11_stand_on_statements_that_close_on_the_28th() {
    let p = Case { cycle_day: 28, ..case(123, 600_000) }.starting(21_458).played();
    let days = [[21_485, 21_486, 21_511], [21_516, 21_517, 21_541], [21_546, 21_547, 21_572], [21_577, 21_578, 21_603]];
    let all: Vec<Cut> = F11.into_iter().zip(days).collect();
    p.ends(0, &all, [0, 0, 611_200, 388_800]);
}

// @spec NC-GYM-CARD-RULES-SETTLE-091, NC-GYM-CARD-RULES-STMT-100
#[test]
fn f20_with_a_repeat_amount_of_zero_the_first_amount_comes_back_after_six_cycles_without_a_fee() {
    let p = Case { amounts: (FIRST, 0), ..case(274, 600_000) }.played();
    let mut all = vec![F0_S0, F0_S1];
    let (closing, due) = ([21_244, 21_275, 21_305, 21_336, 21_366, 21_397], [21_267, 21_298, 21_328, 21_359, 21_389, 21_420]);
    for (closing, due) in closing.into_iter().zip(due) {
        all.push(([603_000, 0, 0, 0, 0, 603_000, 6_030, 1], [closing, closing + 1, due]));
    }
    all.push(([603_000, 0, 0, 0, 3_000, 606_000, 9_060, 1], [21_428, 21_429, 21_451]));
    p.ends(0, &all, [1, 0, 606_000, 394_000]);
}

// ---------------------------------------------------------------------------------------------------------
// The charge, on tables
// ---------------------------------------------------------------------------------------------------------

/// The due day of the last statement in [`failing`].
const DUE: u32 = JAN_1 + 23;

/// A run of twelve statements and three accounts, one settlement step before the due day of statement `v - 1` of
/// account 1 ends. That statement asks for `minimum_due` over a balance of 700,000; no statement holds a fee.
fn failing(v: u32, minimum_due: u32) -> Run {
    failing_of(12, 366, v, minimum_due)
}

/// [`failing`] in a run of so many statements, over so many days.
fn failing_of(statements: u32, days: u32, v: u32, minimum_due: u32) -> Run {
    let r = Run::new(3, JAN_1, days, 1).with_fees(FIRST, REPEAT);
    assert_eq!(r.statements, statements);
    let (l, s) = (r.ledger(1), r.auth(1));
    r.set_all(&[(WORLD, "last_settle_ns", at(DUE, 23).into()), (s, "status", 1), (s, "cycle_day", 9), (s, "credit_limit", LIMIT.into())]);
    r.set_all(&[(s, "open_to_buy", 300_000), (l, "cycles_closed", v.into()), (l, "posted_balance", 700_000)]);
    let t = r.statement(1, v - 1);
    r.set_all(&[(t, "status", 1), (t, "minimum_due", minimum_due.into()), (t, "due_day", DUE.into()), (t, "new_balance", 700_000)]);
    r
}

/// Applies the TICK that ends [`DUE`] and asserts that it charges `fee` and changes nothing else on its behalf.
fn charges(r: &Run, fee: i128) {
    let (l, s) = (r.ledger(1), r.auth(1));
    let (balance, left) = (r.get(l, "posted_balance"), r.get(s, "open_to_buy"));
    r.settles(at(DUE + 1, 0), &[(l, "past_due", 1), (l, "cycle_late_fee", fee), (l, "posted_balance", balance + fee), (s, "open_to_buy", left - fee)]);
}

/// The statements of the accounts before and after hold fees throughout, and so do the slots not yet cut.
// @spec NC-GYM-CARD-RULES-SETTLE-069, NC-GYM-CARD-RULES-SETTLE-070, NC-GYM-CARD-RULES-SETTLE-071, NC-GYM-CARD-ENGINE-SETTLE-080, NC-GYM-CARD-ENGINE-SETTLE-081, NC-GYM-CARD-ENGINE-SETTLE-082
#[test]
fn the_repeat_amount_applies_exactly_when_one_of_the_six_cycles_before_has_a_fee() {
    let one_year = (1..=12).map(|v| (12, 366, v));
    // The second year, and the end of ten.
    let later = [13, 14, 18, 19, 20, 24].map(|v| (24, 731, v)).into_iter().chain([(120, 3_653, 120)]);
    for (statements, days, v) in one_year.chain(later) {
        let table = || {
            let r = failing_of(statements, days, v, 50_000);
            for c in 0..statements {
                r.set_all(&[(r.statement(0, c), "late_fee", 1_111), (r.statement(2, c), "late_fee", 1_111)]);
            }
            (v..statements).for_each(|c| r.set(r.statement(1, c), "late_fee", 1_111));
            r
        };
        charges(&table(), 3_000);
        // Behind the twelfth, the statements next to the two ends of the look back.
        for j in (0..v).filter(|&j| v <= 12 || j < 2 || [8, 7, 6, 5, 1].contains(&(v - j))) {
            for held in if v <= 12 { &[1, 256, 65_535][..] } else { &[1] }.iter().copied() {
                let r = table();
                r.set(r.statement(1, j), "late_fee", held);
                charges(&r, if j + 6 >= v { 4_100 } else { 3_000 });
            }
        }
        // Every statement that is too old at once.
        let r = table();
        (0..v.saturating_sub(6)).for_each(|j| r.set(r.statement(1, j), "late_fee", 9_999));
        charges(&r, 3_000);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-069, NC-GYM-CARD-RULES-SETTLE-070, NC-GYM-CARD-ENGINE-TICK-027
#[test]
fn the_fee_is_the_lesser_of_the_amount_and_the_missed_minimum_in_all_its_32_bits() {
    // Amounts, minimum, whether an earlier statement has a fee, the fee.
    for (first, repeat, minimum_due, earlier, fee) in [
        (3_000, 4_100, 2_999, false, 2_999),
        (3_000, 4_100, 3_000, false, 3_000),
        (3_000, 4_100, 3_001, false, 3_000),
        (3_000, 4_100, 4_099, true, 4_099),
        (3_000, 4_100, 4_100, true, 4_100),
        (3_000, 4_100, 4_101, true, 4_100),
        (3_000, 4_100, 1, false, 1),
        (3_000, 4_100, 1, true, 1),
        // A repeat amount below the first one.
        (4_100, 3_000, 9_000, false, 4_100),
        (4_100, 3_000, 9_000, true, 3_000),
        // Cut to 16 bits these minimums would read 0, 1 and 65,535.
        (3_000, 4_100, 65_536, false, 3_000),
        (3_000, 4_100, 65_537, true, 4_100),
        (65_535, 0, 65_536, false, 65_535),
        (0, 65_535, 65_536, true, 65_535),
        (65_535, 0, 65_535, false, 65_535),
        (65_535, 0, 4_294_967_295u32, false, 65_535),
        (65_535, 0, 99_999_999, false, 65_535),
    ] {
        let r = failing(2, minimum_due).with_fees(first, repeat);
        if earlier {
            r.set(r.statement(1, 0), "late_fee", 1);
        }
        charges(&r, fee);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-072, NC-GYM-CARD-RULES-SETTLE-073, NC-GYM-CARD-RULES-SETTLE-071
#[test]
fn a_partial_payment_lowers_no_fee_and_a_met_minimum_brings_none() {
    // Minimum, credits of the cycle, the fee where the test fails.
    for (minimum_due, credited, fee) in [
        (2_500, 0, Some(2_500)),
        (2_500, 1, Some(2_500)),
        (2_500, 2_499, Some(2_500)),
        (2_500, 2_500, None),
        (2_500, 2_501, None),
        (9_000, 8_999, Some(3_000)),
        (9_000, 9_000, None),
        (0, 0, None),
        (0, 5, None),
        (2_500, 4_294_967_296i64, None),
    ] {
        let r = failing(3, minimum_due);
        let l = r.ledger(1);
        r.set(l, "cycle_payments", credited);
        match fee {
            Some(fee) => charges(&r, fee),
            None => {
                // An earlier value, which no stream leaves here, stays too.
                r.set(l, "cycle_late_fee", 77);
                r.settles(at(DUE + 1, 0), &[]);
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-091
#[test]
fn an_amount_of_zero_charges_nothing_and_leaves_the_mark() {
    let r = failing(2, 9_000).with_fees(0, REPEAT);
    // The statement before was missed as well and carries the mark without a fee.
    r.set(r.statement(1, 1), "flags", 1);
    charges(&r, 0);
    let r = failing(2, 9_000).with_fees(FIRST, 0);
    r.set(r.statement(1, 0), "late_fee", 3_000);
    charges(&r, 0);
}

// @spec NC-GYM-CARD-RULES-SETTLE-074, NC-GYM-CARD-RULES-SETTLE-075, NC-GYM-CARD-RULES-SETTLE-076
#[test]
fn one_statement_brings_one_fee_that_no_payment_lowers_and_no_purchase_field_shows() {
    for paid in [0, 100, 9_000, 800_000] {
        let r = failing(1, 9_000);
        let l = r.ledger(1);
        r.set(r.auth(1), "cycle_day", 28);
        r.set_all(&[(l, "cycle_purchases", 44), (l, "cycle_purchase_count", 3)]);
        charges(&r, 3_000);
        r.set(l, "payments_window", paid);
        r.settles(
            at(DUE + 1, 1),
            &[(l, "payments_window", 0), (l, "cycle_payments", paid), (l, "posted_balance", 703_000 - paid), (r.auth(1), "open_to_buy", 297_000 + paid)],
        );
        // Up to the close of 28 January every further step leaves the account alone.
        for hour in 2..4 * 24 {
            r.settles(at(DUE + 1, hour), &[]);
        }
        assert_eq!([r.get(l, "cycle_late_fee"), r.get(l, "past_due")], [3_000, 1]);
        r.tick(at(date(2028, 1, 29), 0));
        assert_eq!([r.get(l, "cycle_late_fee"), r.get(r.statement(1, 1), "late_fee")], [0, 3_000]);
        assert_eq!([r.get(r.statement(1, 1), "purchases"), r.get(r.statement(1, 1), "purchase_count")], [44, 3]);
    }
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-083
#[test]
fn a_passed_test_in_a_step_that_closes_no_cycle_depends_on_no_statement_but_the_last() {
    let mut rng = SplitMix64::new(0x83);
    for v in 1..=12 {
        let table = |fill: &mut dyn FnMut() -> u64| {
            let r = failing(v, 2_500);
            r.set(r.ledger(1), "payments_window", 2_500);
            for c in (0..12).filter(|&c| c + 1 != v) {
                let mut bytes = [0; 64];
                bytes.chunks_mut(8).for_each(|w| w.copy_from_slice(&fill().to_le_bytes()));
                r.table.write_slot(r.statement(1, c), &bytes);
            }
            r
        };
        let (empty, filled) = (table(&mut || 0), table(&mut || rng.next()));
        for r in [&empty, &filled] {
            let l = r.ledger(1);
            r.settles(
                at(DUE + 1, 0),
                &[(l, "posted_balance", 697_500), (l, "cycle_payments", 2_500), (l, "payments_window", 0), (r.auth(1), "open_to_buy", 302_500)],
            );
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-TICK-016, NC-GYM-CARD-RULES-WIRE-023
#[test]
fn a_fee_reaches_the_greatest_balance_and_wraps_only_beyond_the_64_bits() {
    // N x 99,999,999 + (C - 1) x 65,535, then the last fee; N is 1 and C is 12.
    let r = failing(12, 99_999_999).with_fees(65_535, 65_535);
    let l = r.ledger(1);
    r.set(l, "posted_balance", 100_720_884);
    r.set(r.auth(1), "open_to_buy", i128::from(LIMIT) - 100_720_884);
    charges(&r, 65_535);
    assert_eq!(r.get(l, "posted_balance"), 100_786_419);
    assert_eq!(100_786_419, 99_999_999 + 12 * 65_535);

    let r = failing(1, 9_000);
    r.set(r.ledger(1), "posted_balance", i64::MAX);
    r.tick(at(DUE + 1, 0));
    assert_eq!(r.get(r.ledger(1), "posted_balance"), i128::from(i64::MIN) + 2_999);
    assert_eq!(r.get(r.ledger(1), "cycle_late_fee"), 3_000);
}

// ---------------------------------------------------------------------------------------------------------
// The statement
// ---------------------------------------------------------------------------------------------------------

/// The minimum payment of a first statement that closes over `balance` with `fee` in the ledger.
fn minimum_over(balance: i64, fee: u16) -> i128 {
    let r = Run::new(1, JAN_1, 60, 4).with_fees(FIRST, REPEAT);
    r.open(0, 50_000, 1);
    let (l, t) = (r.ledger(0), r.statement(0, 0));
    r.set_all(&[(l, "posted_balance", balance.into()), (l, "cycle_late_fee", fee.into()), (t, "minimum_due", 77)]);
    r.tick(at(JAN_1 + 1, 0));
    assert_eq!([r.get(t, "new_balance"), r.get(t, "late_fee"), r.get(l, "cycle_late_fee")], [balance.into(), fee.into(), 0]);
    r.get(t, "minimum_due")
}

// @spec NC-GYM-CARD-RULES-STMT-059, NC-GYM-CARD-RULES-STMT-060, NC-GYM-CARD-ENGINE-TICK-028
#[test]
fn the_minimum_payment_of_version_3_is_one_percent_and_the_fee_but_at_least_2500_cents_and_at_most_the_balance() {
    for (balance, fee, due) in [
        (-1, 2_500, 0),
        (0, 3_000, 0),
        (1, 3_000, 1),
        (100, 2_500, 100),
        (5_000, 2_500, 2_550),
        (32_500, 2_500, 2_825),
        (249_999, 1, 2_500),
        (250_000, 1, 2_501),
        (250_100, 0, 2_501),
        (603_000, 3_000, 9_030),
        (9_999_999_900, 4_100, 99_999_999),
        // The table of the rules ends here.
        (i64::MIN, 65_535, 0),
        (2_500, 3_000, 2_500),
        (2_600, 3_000, 2_600),
        (10_000_000, 3_000, 103_000),
        (6_619_000, 65_535, 131_725),
        // One percent and the fee on either side of the bound of one payment.
        (9_999_589_899, 4_100, 99_999_998),
        (9_999_589_900, 4_100, 99_999_999),
        (9_999_590_000, 4_100, 99_999_999),
        (i64::MAX, 65_535, 99_999_999),
    ] {
        assert_eq!(minimum_over(balance, fee), due, "balance {balance} with a fee of {fee}");
    }
}

// @spec NC-GYM-CARD-RULES-STMT-057, NC-GYM-CARD-RULES-STMT-058
#[test]
fn a_close_moves_the_fee_from_the_ledger_onto_the_statement_whatever_the_mark() {
    for (mark, flags) in [(0, 0), (1, 1)] {
        for fee in [0, 1, 255, 256, 4_100, 65_535] {
            let r = Run::new(2, JAN_1, 60, 4).with_fees(FIRST, REPEAT);
            r.open(1, 50_000, 1);
            let (l, t) = (r.ledger(1), r.statement(1, 0));
            r.set_all(&[(l, "posted_balance", 300_000), (l, "cycle_late_fee", fee), (l, "past_due", mark)]);
            // Every byte of the slot is set before: the named fields are overwritten, bytes 56 to 63 are not.
            r.table.write_slot(t, &[0xEE; 64]);
            r.settles(
                at(JAN_1 + 1, 0),
                &[
                    (r.auth(1), "open_to_buy", -250_000),
                    (l, "cycles_closed", 1),
                    (l, "cycle_late_fee", 0),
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
                    (t, "payments", 0),
                    (t, "late_fee", fee),
                    (t, "minimum_due", 3_000 + fee),
                    (t, "flags", flags),
                ],
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-062
#[test]
fn a_fee_after_the_last_close_of_the_range_stays_in_the_ledger() {
    let r = failing(12, 9_000);
    charges(&r, 3_000);
    let statements = || (0..12).map(|c| r.table.read_slot(r.statement(1, c))).collect::<Vec<_>>();
    let before = statements();
    r.tick(at(JAN_1 + 366, 0));
    assert_eq!(r.get(r.ledger(1), "cycle_late_fee"), 3_000);
    assert_eq!(statements(), before);
}

// @spec NC-GYM-CARD-ENGINE-TICK-026
#[test]
fn on_a_day_that_is_due_day_and_closing_day_the_new_statement_carries_the_fee() {
    let day = date(2028, 2, 1);
    let r = Run::new(2, JAN_1, 60, 4).with_fees(2_000, REPEAT);
    r.set(WORLD, "last_settle_ns", at(day, 0));
    r.open(0, 50_000, 1);
    let (l, z, t) = (r.ledger(0), r.statement(0, 0), r.statement(0, 1));
    r.set_all(&[(z, "status", 1), (z, "new_balance", 30_000), (z, "minimum_due", 2_500), (z, "due_day", day.into())]);
    r.set_all(&[(l, "cycles_closed", 1), (l, "posted_balance", 30_000), (r.auth(0), "open_to_buy", 20_000)]);
    r.settles(
        at(day + 1, 0),
        &[
            (r.auth(0), "open_to_buy", 18_000),
            (l, "posted_balance", 32_000),
            (l, "cycles_closed", 2),
            (t, "previous_balance", 30_000),
            (t, "late_fee", 2_000),
            (t, "new_balance", 32_000),
            // The greater of 2,500 and 320 + 2,000.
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

// ---------------------------------------------------------------------------------------------------------
// The three versions beside one another
// ---------------------------------------------------------------------------------------------------------

/// The slots of LEDGER bytes 58 to 59 and STATEMENT bytes 42 to 43 that are not zero.
fn fee_bytes(r: &Run, table: &[u8]) -> Vec<u32> {
    let holds = |&(slot, b): &(u32, &[u8])| match r.kind(slot) {
        SlotKind::Ledger => b[58..60] != [0, 0],
        SlotKind::Statement => b[42..44] != [0, 0],
        _ => false,
    };
    (0..).zip(table.chunks(64)).filter(holds).map(|(slot, _)| slot).collect()
}

// @spec NC-GYM-CARD-RULES-WIRE-147, NC-GYM-CARD-RULES-WIRE-144
#[test]
fn at_versions_1_and_2_the_two_new_fields_stay_zero_and_the_amounts_change_nothing() {
    let c = case(91, 600_000);
    for version in [1, 2] {
        let runs = [(0, 0), (FIRST, REPEAT), (u32::MAX, 65_536)].map(|(first, repeat)| {
            let r = Run::new(2, c.start, c.days, 4).with_idle_fees(version, first, repeat);
            let (records, epochs) = c.records(&r);
            let (steps, egress) = run_stream(&r, records, epochs);
            for s in &steps {
                assert!(fee_bytes(&r, &s.after).is_empty(), "version {version}, TICK at {}", s.timestamp_ns);
            }
            let marks = steps.iter().filter(|s| s.after[3 * 64 + 56] == 1).count();
            assert_eq!(marks > 0, version == 2, "the due tests of version 2 fail in this stream");
            (steps, egress.iter().map(|x| wire::record::to_bytes(x).to_vec()).collect::<Vec<_>>())
        });
        for other in &runs[1..] {
            assert!(runs[0].0.iter().zip(&other.0).all(|(a, b)| a.after == b.after) && runs[0].1 == other.1, "version {version}");
        }
    }
    // The same stream at version 3 does write them.
    let p = c.played();
    assert_eq!(fee_bytes(&p.r, p.after(p.end)), [3, 6, 7]);
}

/// The stream of a case with two dead letters, at version 2 and at version 3 with these amounts: the table after every
/// TICK, egress and dead letters are equal. Returns whether an account was ever marked.
fn equal_at_2_and_3(c: &Case, amounts: (u32, u32)) -> bool {
    let run = |r: Run| {
        let (mut records, epochs) = c.records(&r);
        // An unknown kind, and a payment number no payment has.
        let ts = at(c.start, 1) + 1;
        let after = records.iter().rposition(|x| x.timestamp_ns < ts).unwrap() + 1;
        let mut unknown = wire::record::payment(901, ts, 3, 1, 0, 5);
        unknown.category_code = 6;
        wire::record::reseal(&mut unknown);
        records.splice(after..after, [unknown, wire::record::payment(902, ts, 3, 1, 65_535, 5)]);
        run_records(&r, records, epochs)
    };
    let two = run(Run::new(2, c.start, c.days, 4).at_version(2));
    let three = run(Run::new(2, c.start, c.days, 4).with_fees(amounts.0, amounts.1));
    let bytes = |v: &[WireRecord]| v.iter().map(|x| wire::record::to_bytes(x).to_vec()).collect::<Vec<_>>();
    assert_eq!((two.0.len(), two.2.len()), (three.0.len(), 2));
    for (a, b) in two.0.iter().zip(&three.0) {
        assert!(a.after == b.after, "the tables after the TICK at {}", a.timestamp_ns);
    }
    assert!(!two.1.is_empty() && bytes(&two.1) == bytes(&three.1), "egress");
    assert!(bytes(&two.2) == bytes(&three.2), "dead letters");
    two.0.iter().any(|s| s.after[3 * 64 + 56] == 1 || s.after[4 * 64 + 56] == 1)
}

// @spec NC-GYM-CARD-RULES-WIRE-145
#[test]
fn a_stream_in_which_no_minimum_is_missed_gives_the_same_run_at_versions_2_and_3() {
    let c = case(60, 30_000).paying(&[(noon(1, 24), 2_500), (noon(2, 24), 2_500)]);
    assert!(!equal_at_2_and_3(&c, (FIRST, REPEAT)));
}

// @spec NC-GYM-CARD-RULES-WIRE-146
#[test]
fn with_both_amounts_zero_a_stream_with_missed_minimums_gives_the_same_run_at_versions_2_and_3() {
    let c = case(91, 600_000).paying(&[(noon(1, 20), 5_999), (noon(2, 26), 70_000)]);
    assert!(equal_at_2_and_3(&c, (0, 0)));
}

// @spec NC-GYM-CARD-ENGINE-TICK-025
#[test]
fn at_version_2_the_bytes_of_version_3_are_neither_read_nor_written() {
    let mut rng = SplitMix64::new(0x25);
    let mut closed = 0;
    for case in 0..300 {
        let r = random_table(&mut rng).at_version(2);
        for a in 0..3 {
            // Within the bounds: this test is about steps that end.
            r.set_all(&[(r.auth(a), "window_base", 1), (r.auth(a), "window_next", 3), (r.ledger(a), "cycles_closed", (rng.next() % 3).into())]);
        }
        let other = r.copy();
        let mut bytes = r.bytes();
        let fees = |r: &Run, i: usize| match r.kind((i / 64) as u32) {
            SlotKind::Ledger => (58..60).contains(&(i % 64)),
            SlotKind::Statement => (42..44).contains(&(i % 64)),
            _ => false,
        };
        (0..bytes.len()).filter(|&i| fees(&r, i)).for_each(|i| bytes[i] = rng.next() as u8);
        other.load(&bytes);
        let (before, ts) = (r.bytes(), at(JAN_1, 0) + rng.next() % (60 * DAY_NS));
        r.tick(ts);
        Settlement::new(other.constants).on_tick(1, ts, &other.table);
        let after = [r.bytes(), other.bytes()];
        closed += u32::from((0..3).any(|a| before[r.ledger(a) as usize * 64 + 24] != after[0][r.ledger(a) as usize * 64 + 24]));
        for i in 0..before.len() {
            let want = if fees(&r, i) { [before[i], bytes[i]] } else { [after[0][i]; 2] };
            assert_eq!([after[0][i], after[1][i]], want, "case {case}: byte {} of slot {}", i % 64, i / 64);
        }
    }
    assert!(closed >= 50, "cases that close a cycle: {closed}");
}

/// What §6.6 makes of a step, given the table `before` it and what version 2 makes of the same table without owed
/// numbers, which a step leaves alone. `days` are the closed days. Returns the table and the numbers of first fees, of repeat fees and of statements with a fee.
fn with_late_fees(before: &Run, version_2: &Run, days: std::ops::Range<u32>, [first, repeat]: [u32; 2]) -> (Vec<u8>, [u32; 3]) {
    let (want, mut seen) = (version_2.copy().with_fees(first, repeat), [0; 3]);
    for a in 0..before.accounts {
        let l = before.ledger(a);
        want.set(l, "payments_owed", before.get(l, "payments_owed"));
        let (v, end) = (before.get(l, "cycles_closed") as u32, want.get(l, "cycles_closed") as u32);
        let close = (v < end).then(|| want.get(want.statement(a, v), "closing_day") as u32);
        let mut fee = before.get(l, "cycle_late_fee");
        let mut charged = 0;
        if v > 0 {
            // Only the last statement of before is tested: what the step cuts is due weeks after it.
            let z = before.statement(a, v - 1);
            let (due, least) = (before.get(z, "due_day"), before.get(z, "minimum_due"));
            let paid = (before.get(l, "cycle_payments") as i64).wrapping_add(before.get(l, "payments_window") as i64);
            let in_time = close.is_none_or(|c| due <= c.into());
            if days.clone().any(|d| i128::from(d) == due) && in_time && i128::from(paid) < least {
                let again = (0..v).rev().take(6).any(|j| before.get(before.statement(a, j), "late_fee") != 0);
                charged = i128::from(if again { repeat } else { first }).min(least);
                seen[usize::from(again)] += 1;
                fee = charged;
            }
        }
        let more = |x: i128| i128::from((x as i64).wrapping_add(charged as i64));
        want.set(l, "posted_balance", more(want.get(l, "posted_balance")));
        let s = before.auth(a);
        want.set(s, "open_to_buy", i128::from((want.get(s, "open_to_buy") as i64).wrapping_sub(charged as i64)));
        for c in v..end {
            let t = want.statement(a, c);
            if c > v {
                want.set(t, "previous_balance", more(want.get(t, "previous_balance")));
            }
            let balance = more(want.get(t, "new_balance"));
            let least = if balance <= 0 { 0 } else { (balance / 100 + fee).max(2_500).min(balance).min(99_999_999) };
            want.set_all(&[(t, "new_balance", balance), (t, "late_fee", fee), (t, "minimum_due", least)]);
            seen[2] += u32::from(fee != 0);
            fee = 0;
        }
        want.set(l, "cycle_late_fee", fee);
    }
    (want.bytes(), seen)
}

// @spec NC-GYM-CARD-ENGINE-TICK-001, NC-GYM-CARD-ENGINE-TICK-006, NC-GYM-CARD-ENGINE-TICK-014, NC-GYM-CARD-ENGINE-TICK-015, NC-GYM-CARD-ENGINE-TICK-024
#[test]
fn on_random_tables_version_3_adds_the_late_fee_to_the_step_of_version_2_and_writes_only_the_bytes_the_rules_name() {
    let mut rng = SplitMix64::new(0x1A7E_FEE0);
    let end = JAN_1 + 60;
    let (mut seen, mut fees) = ([0; 3], [0; 3]);
    for case in 0..900 {
        let amounts = [(); 2].map(|()| [0, 1, 3_000, 4_100, 65_535][(rng.next() % 5) as usize]);
        let r = random_table(&mut rng).with_fees(amounts[0], amounts[1]);
        let last = r.get(WORLD, "last_settle_ns") as u64;
        let first = if last == 0 { JAN_1 } else { (last / DAY_NS).min(end.into()) as u32 };
        // As at version 2: due days, minimums and credits near one another; and half of the late fees are 0.
        for a in 0..3 {
            let (l, least) = (r.ledger(a), rng.next() % 9_000);
            for c in 0..2 {
                let t = r.statement(a, c);
                if rng.next() % 4 > 0 {
                    r.set_all(&[(t, "due_day", (u64::from(first) + rng.next() % 12).into()), (t, "minimum_due", least.into())]);
                }
                if rng.next() % 4 > 0 {
                    r.set(t, "late_fee", 0);
                }
            }
            if rng.next() % 4 > 0 {
                r.set_all(&[(l, "payments_window", 0), (l, "cycle_payments", least as i128 + (rng.next() % 5) as i128 - 3)]);
                r.set(l, "posted_balance", rng.next() % 20_000);
            }
            if rng.next() % 2 > 0 {
                r.set(l, "cycle_late_fee", 0);
            }
        }
        let ts = match rng.next() % 16 {
            0 => rng.next(),
            1 => at(end, 0),
            _ => at(JAN_1, 0) - DAY_NS + rng.next() % (62 * DAY_NS),
        };
        let effective = (at(JAN_1, 0)..=at(end, 0)).contains(&ts) && ts > last;
        let days = first..if effective { (ts / DAY_NS) as u32 } else { first };
        let version_2 = r.copy();
        (0..3).for_each(|a| version_2.set(r.ledger(a), "payments_owed", 0));
        let (before, version_2) = (r.bytes(), version_2.at_version(2));
        let calls = [&version_2, &r].map(|r| catch_unwind(AssertUnwindSafe(|| Settlement::new(r.constants).on_tick(case, ts, &r.table))).is_err());
        assert_eq!(calls[0], calls[1], "case {case}: a panic at version 3 is a panic at version 2");
        seen[if calls[1] { 2 } else { effective as usize }] += 1;
        if calls[1] {
            assert!(r.bytes() == before, "case {case}: the panic must leave the table as it was");
            continue;
        }
        let start = r.copy();
        start.load(&before);
        let want = if effective {
            let (want, n) = with_late_fees(&start, &version_2, days, amounts);
            fees = [fees[0] + n[0], fees[1] + n[1], fees[2] + n[2]];
            want
        } else {
            let ignored = version_2.copy().with_fees(amounts[0], amounts[1]);
            (0..3).for_each(|a| ignored.set(r.ledger(a), "payments_owed", start.get(r.ledger(a), "payments_owed")));
            ignored.bytes()
        };
        let after = r.bytes();
        for (i, (b, x)) in before.iter().zip(&after).enumerate().filter(|(_, (b, x))| b != x) {
            let (slot, byte) = ((i / 64) as u32, i % 64);
            let named = match r.kind(slot) {
                SlotKind::World => byte < 32,
                SlotKind::Auth => matches!(byte, 2..=3 | 8..=23 | 28..=31),
                SlotKind::Ledger => matches!(byte, 0..=27 | 32..=37 | 48..=56 | 58..=59),
                SlotKind::Statement => byte < 56,
                SlotKind::Approval => matches!(byte, 48..=50 | 52..=63),
            };
            assert!(named, "case {case}: byte {byte} of slot {slot} ({}) went from {b} to {x}", r.kind(slot).name());
        }
        if after != want {
            r.assert_changed(&want, &[]);
        }
    }
    assert!(seen.iter().all(|&n| n >= 40) && fees.iter().all(|&n| n >= 40), "every case occurs: {seen:?}, {fees:?}");
}
