// lane: settle
//! Settlement at rules version 4 (`approval-life-design.md` §4 to §6): the end of a hold, a clearing after it, and what
//! a barrier shows of both, with the harness of `settle.rs`. The worked examples L1 to L32 and X1 of
//! `approval-life-examples.md` run as streams through the engine; every number of theirs is typed in from the page.
//!
//! `LIFE` ids are `NC-GYM-CARD-RULES`, `TICK` and `SETTLE-08x` ids are `NC-GYM-CARD-ENGINE`, unless spelled out.

use super::fees::case;
use super::index::{leg, run_with, Pair, Pulls, Seen, SHAPES};
use super::payments::assert_holds;
use super::*;
use nanocrick::StopReason;
use nc_gym_card::run::{assemble, Options, Seams, Topology};
use nc_gym_card::wire::record::{account_open, checkpoint, end_of_stream, reseal, tick};
use nc_gym_card::world::params::{HoldParams, LateFeeParams, PaymentParams, Rules};
use nc_gym_card::world::{Derivation, Manifest, WorldParams};
use std::path::Path;

/// Seconds in a day.
const DAY: u32 = 86_400;

impl Run {
    /// The same table in a run of version 4 with this term.
    pub(super) fn with_hold_days(mut self, hold_days: u32) -> Run {
        let params = RunParams { rules_version: 4, hold_days, ..*self.constants.params() };
        self.constants = RunConstants::new(&params).expect("accepted parameters");
        self
    }
    /// The stored second of a timestamp: whole seconds from the day before the range.
    fn second(&self, timestamp_ns: u64) -> i128 {
        i128::from((timestamp_ns - at(self.start_day - 1, 0)) / SECOND_NS)
    }
}

// ---------------------------------------------------------------------------------------------------------
// The worked examples
// ---------------------------------------------------------------------------------------------------------

/// What a line of the first table of an example sends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sent {
    /// `AUTH_DECIDE`, then `AUTH_RECORD`.
    Request,
    /// `AUTH_DECIDE` alone.
    Decide,
    /// `AUTH_RECORD` alone.
    Record,
    Clearing,
    /// `CLEARING` with `category_code` 6.
    ClearingOfCode6,
    /// `CLEARING` with payload byte 16 set to 1.
    ClearingWithByte16,
}
use Sent::*;

/// What becomes of it at intake.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fate {
    /// Approved, emitted.
    Emitted,
    /// Declined, code 2.
    Declined,
    /// Accepted without output.
    Dropped,
    /// Dead-lettered, reason 11.
    Dead,
}
use Fate::*;

/// `state`, `response`, `hold`, `posted`, `flags`, `settled_s` of the approval; `posted_balance`, `confirmed_holds`,
/// `cycle_purchases`, `cycle_purchase_count` of LEDGER slot 3; `open_to_buy` of AUTH slot 1.
type Row = [i128; 11];
/// `previous_balance`, `purchases`, `purchase_count`, `payments`, `new_balance`, `minimum_due`, `late_fee`,
/// `closing_day`, `cut_day`, `due_day`, `flags`.
type Statement = [i128; 11];

/// An example as the page states it.
#[derive(Clone, Copy)]
struct Example {
    rules_version: u32,
    start: u32,
    days: u32,
    hold_days: u32,
    cycle_day: u8,
    /// No TICK after the first and before the second time.
    silent: Option<(&'static str, &'static str)>,
    /// The only TICKs, each with a CHECKPOINT after it.
    ticks: Option<&'static [&'static str]>,
    /// A TICK that is stamped this many nanoseconds later.
    delayed: Option<(&'static str, u64)>,
    /// A TICK beside those at 00:00 that has a CHECKPOINT after it.
    checkpoint_at: Option<&'static str>,
    /// The process ends after the CHECKPOINT of this time.
    ends_at: Option<&'static str>,
    /// Time, record, approval slot, cents, outcome.
    records: &'static [(&'static str, Sent, u32, i64, Fate)],
    /// Time of the TICK, approval slot, the table after it.
    after: &'static [(&'static str, u32, Row)],
    /// Slots of statements after the last TICK.
    statements: &'static [(u32, Statement)],
    recon_breaks: i128,
}

/// The run of every example, unless it says otherwise.
const EXAMPLE: Example = Example {
    rules_version: 4,
    start: 21_184,
    days: 31,
    hold_days: 7,
    cycle_day: 28,
    silent: None,
    ticks: None,
    delayed: None,
    checkpoint_at: None,
    ends_at: None,
    records: &[],
    after: &[],
    statements: &[],
    recon_breaks: 0,
};

impl Example {
    /// A time of the page: day, month, the year where it stands, and the time of day.
    fn time(&self, text: &str) -> u64 {
        let words: Vec<&str> = text.split(' ').collect();
        let (hour, minute) = words[words.len() - 1].split_once(':').expect("hours and minutes");
        let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].iter().position(|m| *m == words[1]);
        let (day, month) = (words[0].parse::<u32>().unwrap(), month.expect("a month") as u32 + 1);
        let year = (words.len() == 4).then(|| words[2].parse::<u32>().unwrap());
        let mut days = (self.start - 1..=self.start + self.days).filter(|&d| {
            let (y, m, dom) = calendar(d);
            (m, dom) == (month, day) && year.is_none_or(|year| year == y)
        });
        let day = days.next().unwrap_or_else(|| panic!("{text} is not in the range"));
        assert_eq!(days.next(), None, "{text} names one day");
        at(day, hour.parse().unwrap()) + minute.parse::<u64>().unwrap() * 60 * SECOND_NS
    }
    fn run(&self) -> Run {
        let r = Run::new(2, self.start, self.days, 4);
        let params = RunParams {
            rules_version: self.rules_version,
            late_fee_first: 3_000,
            late_fee_repeat: 4_100,
            hold_days: self.hold_days,
            ..*r.constants.params()
        };
        Run { constants: RunConstants::new(&params).expect("accepted parameters"), ..r }
    }
    /// The records in stream order, the epochs of the CHECKPOINTs, and the messages that go to egress and to the dead
    /// letters. With `before_checkpoint`, a record stamped with the second of a TICK stands between it and its CHECKPOINT.
    fn stream(&self, r: &Run, before_checkpoint: bool) -> (Vec<WireRecord>, Vec<u64>, [Vec<u64>; 2]) {
        let mut data = vec![(at(self.start - 1, 23), vec![account_open(1, at(self.start - 1, 23), 1, 50_000, self.cycle_day)])];
        let mut out = [vec![], vec![]];
        for (message, &(time, sent, approval_slot, amount, fate)) in (2..).zip(self.records) {
            let timestamp_ns = self.time(time);
            let leg = Leg { sequence_id: message, timestamp_ns, amount, account_slot: 1, approval_slot, merchant: 77, mcc: 5_411, issuer: 1 };
            let mut records = match sent {
                Request => vec![leg.auth_decide(), leg.auth_record()],
                Decide => vec![leg.auth_decide()],
                Record => vec![leg.auth_record()],
                Clearing | ClearingOfCode6 | ClearingWithByte16 => vec![leg.clearing()],
            };
            match sent {
                ClearingOfCode6 => records[0].category_code = 6,
                ClearingWithByte16 => records[0].payload[16] = 1,
                _ => {}
            }
            records.iter_mut().for_each(reseal);
            data.push((timestamp_ns, records));
            match fate {
                Emitted => out[0].push(message),
                Dead => out[1].push(message),
                Declined | Dropped => {}
            }
        }
        assert!(data.is_sorted_by_key(|d| d.0), "the page lists the records in their order");
        let end = at(self.start + self.days, 0);
        let mut ticks: Vec<u64> = match self.ticks {
            Some(ticks) => ticks.iter().map(|t| self.time(t)).collect(),
            None => (at(self.start, 0)..=end).step_by(HOUR as usize).collect(),
        };
        if let Some((after, before)) = self.silent.map(|(a, b)| (self.time(a), self.time(b))) {
            assert!(ticks.contains(&after) && ticks.contains(&before));
            ticks.retain(|&t| t <= after || before <= t);
        }
        let extra = self.checkpoint_at.map(|t| self.time(t));
        let delayed = self.delayed.map(|(t, by)| (self.time(t), by));
        let (mut v, mut epochs, mut data) = (Vec::new(), Vec::new(), data.into_iter().peekable());
        for (id, hour) in (1..).zip(ticks) {
            let ts = hour + delayed.map_or(0, |(t, by)| if t == hour { by } else { 0 });
            while let Some((_, records)) = data.next_if(|d| d.0 < ts) {
                v.extend(records);
            }
            v.push(tick(id, ts));
            while let Some((_, records)) = data.next_if(|d| before_checkpoint && d.0 == ts) {
                v.extend(records);
            }
            if hour % DAY_NS == 0 || extra == Some(hour) {
                epochs.push(epochs.len() as u64 + 1);
                v.push(checkpoint(epochs.len() as u64, ts));
            }
        }
        assert!(data.next().is_none(), "every record stands before the last TICK");
        v.push(end_of_stream(end));
        let approvals = r.approval(0, 0)..r.approval(1, 0);
        assert!(self.records.iter().all(|x| approvals.contains(&x.2)), "the slots of the page are those of account 0");
        (v, epochs, out)
    }

    /// Runs the example in one stage and in three, whole and stopped after a CHECKPOINT at which a hold stands and resumed, and
    /// holds every value of the page against each run. Returns the epochs at which it was stopped.
    fn holds(&self) -> Vec<u64> {
        self.holds_with(false)
    }
    fn holds_with(&self, before_checkpoint: bool) -> Vec<u64> {
        let r = self.run();
        let (records, epochs, out) = self.stream(&r, before_checkpoint);
        let mut stops = Vec::new();
        for shape in [SHAPES[0], SHAPES[4]] {
            let whole = run_with(&r, &SimWorld::new(), &records, epochs.clone(), true, shape, None);
            self.shown(&r, &whole.tables);
            let [egress, dead] = [&whole.sinks[0], &whole.sinks[1]].map(|s| s.iter().map(|b| wire::record::from_bytes(b[..].try_into().unwrap())).collect::<Vec<_>>());
            assert_eq!(egress.iter().map(|x| (x.category_code, x.sequence_id)).collect::<Vec<_>>(), out[0].iter().map(|&m| (2, m)).collect::<Vec<_>>());
            assert_eq!(dead.iter().map(|x| (x.dlq_reason, x.sequence_id)).collect::<Vec<_>>(), out[1].iter().map(|&m| (11, m)).collect::<Vec<_>>());
            let at_barriers = barriers(&records, &whole.tables);
            assert_eq!(at_barriers.len(), epochs.len());
            if self.rules_version == 4 {
                assert_invariants(&r, self.hold_days, &at_barriers);
            }
            // The first and the last CHECKPOINT at which each hold of the example stands.
            stops = (0..4)
                .flat_map(|n| {
                    let open = |t: &[u8]| read(&t[r.approval(0, n) as usize * 64..][..64], field_of(SlotKind::Approval, "state", 1)) == 1;
                    let mut open = epochs.iter().copied().zip(&at_barriers).filter(|(_, t)| open(t)).map(|(epoch, _)| epoch);
                    let first = open.next();
                    [first, open.next_back()]
                })
                .flatten()
                .chain(self.ends_at.map(|time| epoch_at(&records, self.time(time))))
                .filter(|&epoch| epoch < epochs.len() as u64)
                .collect();
            stops.sort_unstable();
            stops.dedup();
            for &epoch in &stops {
                let (sim, whole) = (SimWorld::new(), &whole);
                let first = run_with(&r, &sim, &records, epochs.clone(), true, shape, Some(epoch));
                assert_eq!(first.stop, StopReason::StopAtEpoch(epoch));
                let rest = run_with(&r, &sim, &records, epochs[epoch as usize..].to_vec(), true, shape, None);
                assert_eq!(rest.stop, StopReason::EndOfStream);
                assert!(first.tables[..] == whole.tables[..first.tables.len()], "up to epoch {epoch}, {shape:?}");
                assert!(rest.tables[..] == whole.tables[first.tables.len()..], "resumed at epoch {epoch}, {shape:?}: a table of the run that was never stopped");
                assert!(rest.sinks == whole.sinks, "resumed at epoch {epoch}, {shape:?}: egress or dead letters");
            }
        }
        stops
    }
    /// The manifest of the example's run. `assemble` reads neither its derived lines nor its counts.
    fn manifest(&self) -> Manifest {
        let rules = Rules::V4(PaymentParams::default(), LateFeeParams { late_fee_first: 3_000, late_fee_repeat: 4_100 }, HoldParams { hold_days: self.hold_days, uncleared_permille: 0 });
        let end_date = self.start + self.days - 1;
        Manifest {
            generator_version: 1,
            params: WorldParams { rules, accounts: 2, start_date: self.start, end_date, approvals_per_account: 4, issuers: 4, ..WorldParams::slice() },
            statements_per_account: 0,
            slot_count: 0,
            records: Default::default(),
            world: Default::default(),
            ingress_bytes: 0,
            ingress_sha256: [0; 32],
            derivation: Derivation::None,
        }
    }
    /// Runs the example in the pipeline that `assemble` makes of its manifest, whole and stopped after the CHECKPOINT of
    /// `ends_at` and resumed, and holds every value of the page against the tables.
    fn holds_in_the_pipeline_of_assemble(&self, ends_at: &str) {
        let r = self.run();
        let (records, epochs, _) = self.stream(&r, false);
        let epoch = epoch_at(&records, self.time(ends_at));
        for (sizes, batch, ring) in [SHAPES[0], SHAPES[4]] {
            let run = |sim: &SimWorld, epochs: &[u64], stop_at_epoch| {
                sim.begin_run(epochs.to_vec(), r.table.slot_count());
                let seams = Seams {
                    source: SimSource::new(sim, records.clone().into()),
                    egress: SimSink::new(sim, SinkKind::Egress),
                    dlq: SimSink::new(sim, SinkKind::Dlq),
                    storage: SimStorage::new(sim),
                };
                let tables = Arc::new(Mutex::new(Vec::new()));
                let seen = tables.clone();
                let wrap = |mut settlement: Settlement| {
                    Ok(move |id: u64, ts: u64, table: &StateTable| {
                        settlement.on_tick(id, ts, table);
                        seen.lock().unwrap().push((ts, table.as_bytes().to_vec()));
                    })
                };
                let topology = Topology { partition: Some(sizes.to_vec()), batch_size: Some(batch), ring_capacity: Some(ring), verify_ownership: false };
                let pipeline = assemble(&self.manifest(), &Options { topology, stop_at_epoch, ..Options::default() }, Path::new("/settle-expiry/sp"), seams, wrap);
                let report = pipeline.expect("the pipeline is assembled").run().expect("the pipeline runs");
                let tables = std::mem::take(&mut *tables.lock().unwrap());
                (report.stop, tables)
            };
            let (_, whole) = run(&SimWorld::new(), &epochs, None);
            self.shown(&r, &whole);
            let sim = SimWorld::new();
            let (stop, first) = run(&sim, &epochs, Some(epoch));
            assert_eq!(stop, StopReason::StopAtEpoch(epoch));
            let (_, rest) = run(&sim, &epochs[epoch as usize..], None);
            self.shown(&r, &[first, rest].concat());
        }
    }
    /// Holds the second table of the page, the statements and the count of breaks against the tables of a run.
    fn shown(&self, r: &Run, tables: &[(u64, Vec<u8>)]) {
        for &(time, slot, row) in self.after {
            let hour = self.time(time);
            let table = &tables.iter().find(|t| t.0 / HOUR * HOUR == hour).unwrap_or_else(|| panic!("no TICK at {time}")).1;
            let names = ["state", "response", "hold", "posted", "flags", "settled_s"].map(|f| (slot, f));
            let ledger = ["posted_balance", "confirmed_holds", "cycle_purchases", "cycle_purchase_count"].map(|f| (3, f));
            let got: Vec<i128> = names.into_iter().chain(ledger).chain([(1, "open_to_buy")]).map(|(slot, f)| value(r, table, slot, f)).collect();
            assert_eq!(got, row, "slot {slot} after the TICK of {time}");
        }
        let last = &tables.last().expect("a TICK").1;
        let names = ["previous_balance", "purchases", "purchase_count", "payments", "new_balance", "minimum_due", "late_fee", "closing_day", "cut_day", "due_day", "flags"];
        for &(slot, want) in self.statements {
            assert_eq!(names.map(|f| value(r, last, slot, f)), want, "statement slot {slot}");
            assert_eq!(value(r, last, slot, "status"), 1);
        }
        assert_eq!(value(r, last, WORLD, "recon_breaks"), self.recon_breaks);
    }
}

// The examples that run in the pipeline of `assemble` as well.

const L5: Example = Example {
    records: &[
        ("1 Jan 09:30", Request, 7, 30_000, Emitted),
        ("9 Jan 00:30", Clearing, 7, 30_000, Dropped),
    ],
    after: &[
        ("9 Jan 00:00", 7, [4, 1, 0, 0, 0, 777_600, 0, 0, 0, 0, 50_000]),
        ("9 Jan 01:00", 7, [4, 1, 0, 30_000, 4, 781_200, 30_000, 0, 30_000, 1, 20_000]),
    ],
    ..EXAMPLE
};
const L20: Example = Example {
    hold_days: 1,
    records: &[
        ("1 Jan 09:30", Request, 7, 30_000, Emitted),
    ],
    after: &[
        ("2 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
        ("3 Jan 00:00", 7, [4, 1, 0, 0, 0, 259_200, 0, 0, 0, 0, 50_000]),
    ],
    ..EXAMPLE
};
const L26: Example = Example {
    records: &[
        ("1 Jan 09:30", Request, 7, 10_000, Emitted),
        ("5 Jan 09:30", Request, 8, 20_000, Emitted),
    ],
    after: &[
        ("5 Jan 00:00", 7, [1, 1, 10_000, 0, 0, 122_400, 0, 10_000, 0, 0, 40_000]),
        ("5 Jan 10:00", 7, [1, 1, 10_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
        ("5 Jan 10:00", 8, [1, 1, 20_000, 0, 0, 468_000, 0, 30_000, 0, 0, 20_000]),
        ("9 Jan 00:00", 7, [4, 1, 0, 0, 0, 777_600, 0, 20_000, 0, 0, 30_000]),
        ("9 Jan 00:00", 8, [1, 1, 20_000, 0, 0, 468_000, 0, 20_000, 0, 0, 30_000]),
        ("13 Jan 00:00", 7, [4, 1, 0, 0, 0, 777_600, 0, 0, 0, 0, 50_000]),
        ("13 Jan 00:00", 8, [4, 1, 0, 0, 0, 1_123_200, 0, 0, 0, 0, 50_000]),
    ],
    ends_at: Some("5 Jan 00:00"),
    ..EXAMPLE
};
const L28: Example = Example {
    days: 60,
    cycle_day: 5,
    records: &[
        ("1 Jan 09:30", Request, 9, 20_000, Emitted),
        ("2 Jan 12:30", Clearing, 9, 20_000, Dropped),
        ("21 Jan 09:30", Request, 10, 10_000, Emitted),
        ("2 Feb 12:30", Clearing, 10, 10_000, Dropped),
    ],
    after: &[
        ("6 Jan 00:00", 9, [2, 1, 0, 20_000, 0, 219_600, 20_000, 0, 0, 0, 30_000]),
        ("28 Jan 00:00", 10, [1, 1, 10_000, 0, 0, 1_850_400, 20_000, 10_000, 0, 0, 20_000]),
        ("29 Jan 00:00", 10, [4, 1, 0, 0, 0, 2_505_600, 22_500, 0, 0, 0, 27_500]),
        ("2 Feb 13:00", 10, [4, 1, 0, 10_000, 4, 2_898_000, 32_500, 0, 10_000, 1, 17_500]),
        ("29 Feb 00:00", 10, [4, 1, 0, 10_000, 4, 2_898_000, 35_325, 0, 0, 0, 14_675]),
    ],
    statements: &[
        (5, [0, 20_000, 1, 0, 20_000, 2_500, 0, 21_188, 21_189, 21_211, 0]),
        (6, [20_000, 10_000, 1, 0, 32_500, 2_825, 2_500, 21_219, 21_220, 21_242, 1]),
    ],
    ..EXAMPLE
};

/// The epoch of the CHECKPOINT with this timestamp.
fn epoch_at(records: &[WireRecord], ts: u64) -> u64 {
    records.iter().find(|x| x.status_flag == 0xFF && x.timestamp_ns == ts).expect("a CHECKPOINT at that time").sequence_id
}

fn value(r: &Run, table: &[u8], slot: u32, name: &str) -> i128 {
    read(&table[slot as usize * 64..][..64], r.field(slot, name))
}

/// The table at each CHECKPOINT of a stream in which each follows a TICK with nothing but intake between them, which
/// writes no field of the invariants below.
fn barriers(records: &[WireRecord], tables: &[(u64, Vec<u8>)]) -> Vec<Vec<u8>> {
    let mut done = 0;
    let mut at_barriers = Vec::new();
    for x in records {
        match x.status_flag {
            0xFC => done += 1,
            0xFF => at_barriers.push(tables[done - 1].1.clone()),
            _ => {}
        }
    }
    at_barriers
}

/// V11, V18 and V26 to V30 of `approval-life-design.md` §6, and the values `state` and `flags` can have.
fn assert_invariants(r: &Run, hold_days: u32, barriers: &[Vec<u8>]) {
    let term = i128::from(hold_days) * i128::from(DAY);
    let approvals: Vec<u32> = (0..r.accounts).flat_map(|a| (0..r.approvals).map(move |n| (a, n))).map(|(a, n)| r.approval(a, n)).collect();
    let statements: Vec<u32> = (0..r.accounts).flat_map(|a| (0..r.statements).map(move |c| (a, c))).map(|(a, c)| r.statement(a, c)).collect();
    for (i, table) in barriers.iter().enumerate() {
        let p = match value(r, table, WORLD, "last_settle_ns") as u64 {
            0 => at(r.start_day, 0),
            p => p,
        };
        let day_end = r.second(p / DAY_NS * DAY_NS);
        for &slot in &approvals {
            let [state, response, flags, posted, request, legs, hold, settled] =
                ["state", "response", "flags", "posted", "request_amount", "legs", "hold", "settled_s"].map(|f| value(r, table, slot, f));
            let why = format!("slot {slot} at barrier {i}");
            assert!((0..=4).contains(&state) && (0..=7).contains(&flags), "{why}: state {state}, flags {flags}");
            if flags & 2 != 0 {
                assert!((state == 2 || state == 4) && response == 1 && posted > request && flags & 1 == 0, "V11, {why}");
            }
            assert!(state != 1 || day_end - settled < term, "V26, {why}");
            assert_eq!(flags & 4 != 0, state == 4 && posted != 0, "V27, {why}");
            assert!(state != 4 || legs & 1 == 1 && response == 1 && hold == 0 && flags & 1 == 0, "V28, {why}");
            for (j, earlier) in barriers[..i].iter().enumerate() {
                let [was, then] = ["state", "settled_s"].map(|f| value(r, earlier, slot, f));
                assert!(was == state || was == 0 || was == 1 && (state == 2 || state == 4), "V18, {why}: {was} at barrier {j}, {state} now");
                assert!((was, state) != (1, 4) || settled - then >= term, "V29, {why} and {j}");
                assert!((was, state) != (1, 1) || settled == then, "V30, {why} and {j}");
            }
        }
        for &slot in &statements {
            let bytes = |t: &[u8]| t[slot as usize * 64..][..64].to_vec();
            for earlier in barriers[..i].iter().filter(|t| value(r, t, slot, "status") == 1) {
                assert_eq!(bytes(earlier), bytes(table), "V18, statement slot {slot} at barrier {i}");
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-013, NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-015, NC-GYM-CARD-RULES-LIFE-016, NC-GYM-CARD-RULES-LIFE-017, NC-GYM-CARD-RULES-LIFE-020
#[test]
fn l1_a_hold_ends_at_the_first_day_boundary_after_its_term_and_not_at_the_hour_of_the_term() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
        ],
        after: &[
            ("1 Jan 10:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
            ("8 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
            ("9 Jan 00:00", 7, [4, 1, 0, 0, 0, 777_600, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn l2_a_hold_confirmed_at_midnight_ends_exactly_its_term_later() {
    let stops = Example {
        records: &[
            ("1 Jan 23:30", Request, 7, 30_000, Emitted),
        ],
        after: &[
            ("2 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 172_800, 0, 30_000, 0, 0, 20_000]),
            ("8 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 172_800, 0, 30_000, 0, 0, 20_000]),
            ("8 Jan 23:00", 7, [1, 1, 30_000, 0, 0, 172_800, 0, 30_000, 0, 0, 20_000]),
            ("9 Jan 00:00", 7, [4, 1, 0, 0, 0, 777_600, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn l3_a_hold_one_hour_short_of_its_term_at_midnight_waits_for_the_next_one() {
    let stops = Example {
        records: &[
            ("2 Jan 00:30", Request, 7, 30_000, Emitted),
        ],
        after: &[
            ("2 Jan 01:00", 7, [1, 1, 30_000, 0, 0, 176_400, 0, 30_000, 0, 0, 20_000]),
            ("9 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 176_400, 0, 30_000, 0, 0, 20_000]),
            ("10 Jan 00:00", 7, [4, 1, 0, 0, 0, 864_000, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-010, NC-GYM-CARD-RULES-LIFE-019
#[test]
fn l4_a_clearing_in_the_window_that_ends_with_the_expiring_step_is_in_time() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
            ("8 Jan 23:30", Clearing, 7, 30_000, Dropped),
        ],
        after: &[
            ("8 Jan 23:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
            ("9 Jan 00:00", 7, [2, 1, 0, 30_000, 0, 777_600, 30_000, 0, 30_000, 1, 20_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-022, NC-GYM-CARD-RULES-LIFE-023, NC-GYM-CARD-RULES-LIFE-024
#[test]
fn l5_a_clearing_in_the_first_window_after_the_expiry_is_posted_and_marked() {
    let stops = L5.holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-010, NC-GYM-CARD-RULES-LIFE-019, NC-GYM-CARD-RULES-LIFE-025
#[test]
fn l6_the_second_of_two_clearings_around_the_expiry_has_no_effect() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
            ("8 Jan 23:30", Clearing, 7, 30_000, Dropped),
            ("9 Jan 00:30", Clearing, 7, 30_000, Dropped),
        ],
        after: &[
            ("9 Jan 00:00", 7, [2, 1, 0, 30_000, 0, 777_600, 30_000, 0, 30_000, 1, 20_000]),
            ("9 Jan 01:00", 7, [2, 1, 0, 30_000, 0, 777_600, 30_000, 0, 30_000, 1, 20_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-008, NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-022, NC-GYM-CARD-RULES-LIFE-023
#[test]
fn l7_a_late_clearing_above_the_approved_amount_has_both_marks() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
            ("9 Jan 00:30", Clearing, 7, 35_000, Dropped),
        ],
        after: &[
            ("9 Jan 01:00", 7, [4, 1, 0, 35_000, 6, 781_200, 35_000, 0, 35_000, 1, 15_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-023
#[test]
fn l8_a_late_clearing_below_the_approved_amount_has_one_mark() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
            ("20 Jan 12:30", Clearing, 7, 12_000, Dropped),
        ],
        after: &[
            ("20 Jan 13:00", 7, [4, 1, 0, 12_000, 4, 1_774_800, 12_000, 0, 12_000, 1, 38_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-010, NC-GYM-CARD-RULES-LIFE-019
#[test]
fn l9_a_late_step_posts_before_it_looks_for_expiries() {
    let stops = Example {
        silent: Some(("7 Jan 12:00", "10 Jan 05:00")),
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
            ("9 Jan 12:00", Clearing, 7, 30_000, Dropped),
        ],
        after: &[
            ("7 Jan 12:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
            ("10 Jan 05:00", 7, [2, 1, 0, 30_000, 0, 882_000, 30_000, 0, 30_000, 1, 20_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-014
#[test]
fn l10_an_expiry_carries_the_second_of_the_late_step_that_found_it() {
    let stops = Example {
        silent: Some(("7 Jan 12:00", "10 Jan 05:00")),
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
        ],
        after: &[
            ("7 Jan 12:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
            ("10 Jan 05:00", 7, [4, 1, 0, 0, 0, 882_000, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-020, NC-GYM-CARD-RULES-LIFE-025
#[test]
fn l11_the_first_request_after_the_expiry_finds_the_released_credit() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
            ("8 Jan 23:30", Request, 8, 40_000, Declined),
            ("9 Jan 00:30", Request, 9, 40_000, Emitted),
        ],
        after: &[
            ("9 Jan 00:00", 7, [4, 1, 0, 0, 0, 777_600, 0, 0, 0, 0, 50_000]),
            ("9 Jan 00:00", 8, [3, 2, 0, 0, 0, 777_600, 0, 0, 0, 0, 50_000]),
            ("9 Jan 00:00", 9, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 50_000]),
            ("9 Jan 01:00", 7, [4, 1, 0, 0, 0, 777_600, 0, 40_000, 0, 0, 10_000]),
            ("9 Jan 01:00", 8, [3, 2, 0, 0, 0, 777_600, 0, 40_000, 0, 0, 10_000]),
            ("9 Jan 01:00", 9, [1, 1, 40_000, 0, 0, 781_200, 0, 40_000, 0, 0, 10_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-024, NC-GYM-CARD-RULES-LIFE-025
#[test]
fn l12_a_late_clearing_takes_the_open_to_buy_below_zero_when_the_credit_was_spent() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
            ("9 Jan 00:30", Request, 8, 40_000, Emitted),
            ("9 Jan 12:30", Clearing, 8, 40_000, Dropped),
            ("10 Jan 08:30", Clearing, 7, 30_000, Dropped),
        ],
        after: &[
            ("9 Jan 13:00", 7, [4, 1, 0, 0, 0, 777_600, 40_000, 0, 40_000, 1, 10_000]),
            ("9 Jan 13:00", 8, [2, 1, 0, 40_000, 0, 824_400, 40_000, 0, 40_000, 1, 10_000]),
            ("10 Jan 09:00", 7, [4, 1, 0, 30_000, 4, 896_400, 70_000, 0, 70_000, 2, -20_000]),
            ("10 Jan 09:00", 8, [2, 1, 0, 40_000, 0, 824_400, 70_000, 0, 70_000, 2, -20_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn l13_the_term_runs_from_the_step_that_confirms_a_late_record_leg() {
    let stops = Example {
        records: &[
            ("1 Jan 22:30", Decide, 7, 30_000, Emitted),
            ("2 Jan 00:10", Record, 7, 30_000, Dropped),
        ],
        after: &[
            ("1 Jan 23:00", 7, [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 50_000]),
            ("2 Jan 01:00", 7, [1, 1, 30_000, 0, 0, 176_400, 0, 30_000, 0, 0, 20_000]),
            ("9 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 176_400, 0, 30_000, 0, 0, 20_000]),
            ("10 Jan 00:00", 7, [4, 1, 0, 0, 0, 864_000, 0, 0, 0, 0, 50_000]),
        ],
        recon_breaks: 1,
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-019, NC-GYM-CARD-RULES-LIFE-025
#[test]
fn l14_a_declined_request_does_not_expire() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 60_000, Declined),
        ],
        after: &[
            ("1 Jan 10:00", 7, [3, 2, 0, 0, 0, 122_400, 0, 0, 0, 0, 50_000]),
            ("9 Jan 00:00", 7, [3, 2, 0, 0, 0, 122_400, 0, 0, 0, 0, 50_000]),
            ("20 Jan 00:00", 7, [3, 2, 0, 0, 0, 122_400, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-019, NC-GYM-CARD-RULES-LIFE-025
#[test]
fn l15_a_decision_without_its_record_leg_stays_pending() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Decide, 7, 30_000, Emitted),
        ],
        after: &[
            ("1 Jan 10:00", 7, [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 50_000]),
            ("9 Jan 00:00", 7, [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 50_000]),
            ("20 Jan 00:00", 7, [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 50_000]),
        ],
        recon_breaks: 1,
        ..EXAMPLE
    }
    .holds();
    assert!(stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-015
#[test]
fn l16_an_expiry_in_the_step_that_closes_the_cycle_leaves_no_trace_on_the_statement() {
    let stops = Example {
        cycle_day: 8,
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
        ],
        after: &[
            ("9 Jan 00:00", 7, [4, 1, 0, 0, 0, 777_600, 0, 0, 0, 0, 50_000]),
        ],
        statements: &[
            (5, [0, 0, 0, 0, 0, 0, 0, 21_191, 21_192, 21_217, 0]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-025
#[test]
fn l17_a_late_clearing_is_a_purchase_of_the_cycle_in_which_it_is_posted() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
            ("9 Jan 00:30", Clearing, 7, 30_000, Dropped),
        ],
        after: &[
            ("29 Jan 00:00", 7, [4, 1, 0, 30_000, 4, 781_200, 30_000, 0, 0, 0, 20_000]),
        ],
        statements: &[
            (5, [0, 30_000, 1, 0, 30_000, 2_500, 0, 21_211, 21_212, 21_237, 0]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn l18_a_term_spans_the_29th_of_february() {
    let stops = Example {
        start: 21_215,
        days: 60,
        records: &[
            ("22 Feb 09:30", Request, 9, 30_000, Emitted),
        ],
        after: &[
            ("22 Feb 10:00", 9, [1, 1, 30_000, 0, 0, 1_936_800, 0, 30_000, 0, 0, 20_000]),
            ("29 Feb 00:00", 9, [1, 1, 30_000, 0, 0, 1_936_800, 0, 30_000, 0, 0, 20_000]),
            ("1 Mar 00:00", 9, [4, 1, 0, 0, 0, 2_592_000, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn l19_a_term_spans_the_end_of_the_year() {
    let stops = Example {
        start: 21_519,
        days: 62,
        records: &[
            ("24 Dec 23:30", Request, 9, 30_000, Emitted),
        ],
        after: &[
            ("25 Dec 00:00", 9, [1, 1, 30_000, 0, 0, 2_160_000, 0, 30_000, 0, 0, 20_000]),
            ("31 Dec 00:00", 9, [1, 1, 30_000, 0, 0, 2_160_000, 0, 30_000, 0, 0, 20_000]),
            ("1 Jan 00:00", 9, [4, 1, 0, 0, 0, 2_764_800, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn l20_the_shortest_term_is_one_day() {
    let stops = L20.holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-005, NC-GYM-CARD-ENGINE-TICK-034
#[test]
fn l21_version_3_keeps_the_hold_to_the_end_of_the_run() {
    let stops = Example {
        rules_version: 3,
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
        ],
        after: &[
            ("9 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
            ("31 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn l22_the_term_is_counted_in_stored_seconds() {
    let stops = Example {
        delayed: Some(("2 Jan 00:00", 900_000_000)),
        records: &[
            ("1 Jan 23:30", Request, 7, 30_000, Emitted),
        ],
        after: &[
            ("2 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 172_800, 0, 30_000, 0, 0, 20_000]),
            ("9 Jan 00:00", 7, [4, 1, 0, 0, 0, 777_600, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-017, NC-GYM-CARD-RULES-LIFE-018
#[test]
fn l23_a_request_confirmed_days_late_has_its_whole_term_before_it() {
    let stops = Example {
        silent: Some(("1 Jan 09:00", "5 Jan 05:00")),
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
        ],
        after: &[
            ("5 Jan 05:00", 7, [1, 1, 30_000, 0, 0, 450_000, 0, 30_000, 0, 0, 20_000]),
            ("9 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 450_000, 0, 30_000, 0, 0, 20_000]),
            ("12 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 450_000, 0, 30_000, 0, 0, 20_000]),
            ("13 Jan 00:00", 7, [4, 1, 0, 0, 0, 1_123_200, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-014
#[test]
fn l24_the_last_tick_of_the_range_expires_like_any_other() {
    let stops = Example {
        records: &[
            ("24 Jan 09:30", Request, 7, 30_000, Emitted),
        ],
        after: &[
            ("31 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 2_109_600, 0, 30_000, 0, 0, 20_000]),
            ("1 Feb 00:00", 7, [4, 1, 0, 0, 0, 2_764_800, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-016, NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-023, NC-GYM-CARD-ENGINE-SETTLE-088
#[test]
fn l25_between_the_term_and_the_day_boundary_a_clearing_is_in_time() {
    let l25 = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 10_000, Emitted),
            ("1 Jan 09:40", Request, 8, 20_000, Emitted),
            ("8 Jan 10:30", Clearing, 7, 10_000, Dropped),
            ("9 Jan 00:00", Clearing, 8, 20_000, Dropped),
        ],
        after: &[
            ("8 Jan 10:00", 7, [1, 1, 10_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
            ("8 Jan 10:00", 8, [1, 1, 20_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
            ("8 Jan 11:00", 7, [2, 1, 0, 10_000, 0, 730_800, 10_000, 20_000, 10_000, 1, 20_000]),
            ("8 Jan 11:00", 8, [1, 1, 20_000, 0, 0, 122_400, 10_000, 20_000, 10_000, 1, 20_000]),
            ("9 Jan 00:00", 8, [4, 1, 0, 0, 0, 777_600, 10_000, 0, 10_000, 1, 40_000]),
            ("9 Jan 01:00", 8, [4, 1, 0, 20_000, 4, 781_200, 30_000, 0, 30_000, 2, 20_000]),
        ],
        ..EXAMPLE
    };
    // The last clearing carries the second of the TICK at 00:00 and stands after it, on either side of its CHECKPOINT.
    for before_checkpoint in [false, true] {
        assert!(!l25.holds_with(before_checkpoint).is_empty());
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-ENGINE-TICK-032, NC-GYM-CARD-ENGINE-SETTLE-088
#[test]
fn l26_a_hold_ends_in_a_process_that_never_saw_its_records() {
    // The CHECKPOINT of 5 January 00:00 is the fifth.
    assert_eq!(L26.holds(), [2, 5, 6, 8, 12]);
}

/// The run constants come from a manifest: a term of a day and one of a week, an expiry in a process that never saw the
/// records of the hold, a clearing after the expiry, and a late fee in the step that ends a hold.
// @spec NC-GYM-CARD-ENGINE-TICK-031, NC-GYM-CARD-ENGINE-RUN-205, NC-GYM-CARD-ENGINE-RUN-200
#[test]
fn a_settlement_made_by_assemble_ends_holds_by_the_term_of_the_manifest_and_charges_its_late_fees() {
    L20.holds_in_the_pipeline_of_assemble("2 Jan 00:00");
    L26.holds_in_the_pipeline_of_assemble("5 Jan 00:00");
    L5.holds_in_the_pipeline_of_assemble("9 Jan 00:00");
    L28.holds_in_the_pipeline_of_assemble("28 Jan 00:00");
}

// @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-023
#[test]
fn l27_a_late_clearing_above_the_credit_limit_is_posted_in_full() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
            ("9 Jan 00:30", Clearing, 7, 60_000, Dropped),
            ("9 Jan 02:30", Request, 8, 100, Declined),
        ],
        after: &[
            ("9 Jan 01:00", 7, [4, 1, 0, 60_000, 6, 781_200, 60_000, 0, 60_000, 1, -10_000]),
            ("9 Jan 03:00", 7, [4, 1, 0, 60_000, 6, 781_200, 60_000, 0, 60_000, 1, -10_000]),
            ("9 Jan 03:00", 8, [3, 2, 0, 0, 0, 788_400, 60_000, 0, 60_000, 1, -10_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-015, NC-GYM-CARD-RULES-LIFE-020, NC-GYM-CARD-RULES-LIFE-021
#[test]
fn l28_an_expiry_and_a_late_fee_meet_in_one_step() {
    let stops = L28.holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn l29_a_term_longer_than_the_run_never_ends() {
    let stops = Example {
        hold_days: 3_660,
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
        ],
        after: &[
            ("9 Jan 00:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
            ("1 Feb 00:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-014
#[test]
fn l30_the_longest_term_ends_at_the_last_tick_of_the_longest_range() {
    let stops = Example {
        days: 3_660,
        hold_days: 3_660,
        ticks: Some(&["1 Jan 2028 00:00", "7 Jan 2038 00:00", "8 Jan 2038 00:00"]),
        records: &[
            ("31 Dec 2027 23:30", Request, 247, 30_000, Emitted),
        ],
        after: &[
            ("1 Jan 2028 00:00", 247, [1, 1, 30_000, 0, 0, 86_400, 0, 30_000, 0, 0, 20_000]),
            ("7 Jan 2038 00:00", 247, [1, 1, 30_000, 0, 0, 86_400, 0, 30_000, 0, 0, 20_000]),
            ("8 Jan 2038 00:00", 247, [4, 1, 0, 0, 0, 316_310_400, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-020, NC-GYM-CARD-ENGINE-TICK-032
#[test]
fn l31_a_step_at_noon_that_closes_a_day_ends_every_hold_whose_term_is_over_by_then() {
    let stops = Example {
        silent: Some(("8 Jan 23:00", "9 Jan 12:00")),
        checkpoint_at: Some("9 Jan 12:00"),
        records: &[
            ("2 Jan 09:30", Request, 7, 30_000, Emitted),
            ("2 Jan 09:40", Request, 8, 10_000, Emitted),
        ],
        after: &[
            ("2 Jan 10:00", 7, [1, 1, 30_000, 0, 0, 208_800, 0, 40_000, 0, 0, 10_000]),
            ("2 Jan 10:00", 8, [1, 1, 10_000, 0, 0, 208_800, 0, 40_000, 0, 0, 10_000]),
            ("8 Jan 23:00", 7, [1, 1, 30_000, 0, 0, 208_800, 0, 40_000, 0, 0, 10_000]),
            ("8 Jan 23:00", 8, [1, 1, 10_000, 0, 0, 208_800, 0, 40_000, 0, 0, 10_000]),
            ("9 Jan 12:00", 7, [4, 1, 0, 0, 0, 820_800, 0, 0, 0, 0, 50_000]),
            ("9 Jan 12:00", 8, [4, 1, 0, 0, 0, 820_800, 0, 0, 0, 0, 50_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn l32_a_later_request_can_end_before_an_earlier_one() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Decide, 7, 10_000, Emitted),
            ("1 Jan 09:40", Request, 8, 20_000, Emitted),
            ("3 Jan 09:30", Record, 7, 10_000, Dropped),
        ],
        after: &[
            ("1 Jan 10:00", 7, [0, 1, 0, 0, 0, 0, 0, 20_000, 0, 0, 30_000]),
            ("1 Jan 10:00", 8, [1, 1, 20_000, 0, 0, 122_400, 0, 20_000, 0, 0, 30_000]),
            ("3 Jan 10:00", 7, [1, 1, 10_000, 0, 0, 295_200, 0, 30_000, 0, 0, 20_000]),
            ("9 Jan 00:00", 7, [1, 1, 10_000, 0, 0, 295_200, 0, 10_000, 0, 0, 40_000]),
            ("9 Jan 00:00", 8, [4, 1, 0, 0, 0, 777_600, 0, 10_000, 0, 0, 40_000]),
            ("10 Jan 00:00", 7, [1, 1, 10_000, 0, 0, 295_200, 0, 10_000, 0, 0, 40_000]),
            ("11 Jan 00:00", 7, [4, 1, 0, 0, 0, 950_400, 0, 0, 0, 0, 50_000]),
        ],
        recon_breaks: 1,
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// @spec NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-RULES-WIRE-082
#[test]
fn x1_version_4_knows_no_new_record() {
    let stops = Example {
        records: &[
            ("1 Jan 09:30", Request, 7, 30_000, Emitted),
            ("2 Jan 12:10", ClearingOfCode6, 7, 30_000, Dead),
            ("2 Jan 12:20", ClearingWithByte16, 7, 12_000, Dead),
        ],
        after: &[
            ("2 Jan 13:00", 7, [1, 1, 30_000, 0, 0, 122_400, 0, 30_000, 0, 0, 20_000]),
        ],
        ..EXAMPLE
    }
    .holds();
    assert!(!stops.is_empty());
}

// ---------------------------------------------------------------------------------------------------------
// The expiry rule, on tables
// ---------------------------------------------------------------------------------------------------------

/// Three open accounts of four approvals with a term, last settled at this time. No cycle of theirs closes before
/// 29 January.
fn holding(hold_days: u32, last: u64) -> Run {
    let r = Run::new(3, JAN_1, 31, 4).with_hold_days(hold_days);
    (0..3).for_each(|a| r.open(a, 500_000, 28));
    r.set(WORLD, "last_settle_ns", last);
    r
}

/// An open approval whose hold is not the amount of its request, which no rule may read for it, confirmed at this second.
fn aged(r: &Run, a: u32, n: u32, hold: u32, settled_s: i128) -> u32 {
    r.hold(a, n, hold);
    let slot = r.approval(a, n);
    r.set_all(&[(slot, "request_amount", i128::from(hold) + 5), (slot, "settled_s", settled_s)]);
    slot
}

/// What an expiry of this hold writes at second `now`.
fn ended(r: &Run, a: u32, slot: u32, hold: i128, now: i128) -> [Change; 5] {
    let (l, s) = (r.ledger(a), r.auth(a));
    let (holds, left) = (r.get(l, "confirmed_holds") - hold, r.get(s, "open_to_buy") + hold);
    [(slot, "state", 4), (slot, "hold", 0), (slot, "settled_s", now), (l, "confirmed_holds", holds), (s, "open_to_buy", left)]
}

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-013, NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-015, NC-GYM-CARD-RULES-LIFE-017, NC-GYM-CARD-RULES-LIFE-020, NC-GYM-CARD-ENGINE-TICK-031
#[test]
fn a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term_and_changes_five_fields() {
    let (last, ts) = (at(JAN_1 + 20, 23), at(JAN_1 + 21, 5) + 17 * SECOND_NS + 999_999_999);
    let now = 22 * 86_400 + 5 * 3_600 + 17;
    for hold_days in [1, 2, 7, 21, 22] {
        let term = i128::from(hold_days) * 86_400;
        for age in [0, 1, 86_399, 86_400, term - 86_400, term - 1, term, term + 1, now - 1, now] {
            let r = holding(hold_days, last);
            assert_eq!(r.second(ts), now);
            let slot = aged(&r, 1, 2, 7_000, now - age);
            // What an expiry must not touch, filled: the counts of the cycle, the balance, posted and the mark.
            r.set_all(&[(slot, "posted", 3), (slot, "flags", 1), (slot, "clearing_amount", 9)]);
            r.set_all(&[(r.ledger(1), "cycle_purchases", 44), (r.ledger(1), "cycle_purchase_count", 5)]);
            let changes = if age >= term { ended(&r, 1, slot, 7_000, now).to_vec() } else { vec![] };
            r.settles(ts, &changes);
        }
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-016, NC-GYM-CARD-RULES-LIFE-026
#[test]
fn only_a_step_that_closes_a_day_ends_a_hold_however_old_it_is() {
    let day = |d: u32, hour| at(JAN_1 + d, hour);
    // The last effective TICK, 0 for none, the TICK, whether it closes a day.
    for (last, ts, closes) in [
        (0, day(0, 0), false),
        (0, day(0, 23), false),
        (0, day(1, 0) - 1, false),
        (0, day(1, 0), true),
        (0, day(5, 7), true),
        (day(0, 0), day(1, 0) - 1, false),
        (day(4, 0), day(4, 23), false),
        (day(4, 23), day(5, 0) - 1, false),
        (day(5, 0) - 1, day(5, 0), true),
        (day(4, 23), day(5, 12), true),
        (day(4, 0), day(9, 0), true),
    ] {
        let r = holding(1, last);
        let slot = aged(&r, 0, 3, 700, 0);
        let changes = if closes { ended(&r, 0, slot, 700, r.second(ts)).to_vec() } else { vec![] };
        r.settles(ts, &changes);
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-019, NC-GYM-CARD-RULES-LIFE-025, NC-GYM-CARD-RULES-LIFE-026
#[test]
fn no_approval_that_is_not_open_expires() {
    for state in (0..=255).filter(|&s| s != 1) {
        let r = holding(1, at(JAN_1 + 9, 23));
        let slot = aged(&r, 2, 1, 700, 0);
        // Without its response, so that the confirm rule does not apply to state 0.
        r.set_all(&[(slot, "state", state), (slot, "response", 0)]);
        r.settles(at(JAN_1 + 10, 0), &[]);
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-020, NC-GYM-CARD-ENGINE-TICK-031
#[test]
fn one_step_ends_every_hold_that_is_past_its_term_and_leaves_the_younger_ones_in_any_order() {
    let ts = at(JAN_1 + 12, 0);
    let now = 13 * 86_400;
    // By account the ages in days of the holds of requests 0 to 3; the term is seven.
    let ages = [[1, 9, 6, 7], [12, 7, 8, 13], [0, 6, 5, 2]];
    let r = holding(7, at(JAN_1 + 11, 23));
    let mut changes = Vec::new();
    for (a, ages) in (0..).zip(ages) {
        let (l, s, mut kept) = (r.ledger(a), r.auth(a), 0);
        for (n, age) in (0..).zip(ages) {
            let hold = 1_000 * (a + 1) + 10 * n + 1;
            let slot = aged(&r, a, n, hold, now - age * 86_400);
            if age >= 7 {
                changes.extend([(slot, "state", 4), (slot, "hold", 0), (slot, "settled_s", now)]);
            } else {
                kept += i128::from(hold);
            }
        }
        if ages.iter().any(|&age| age >= 7) {
            changes.extend([(l, "confirmed_holds", kept), (s, "open_to_buy", 500_000 - kept)]);
        }
    }
    r.settles(ts, &changes);
}

// @spec NC-GYM-CARD-RULES-LIFE-018, NC-GYM-CARD-RULES-LIFE-010
#[test]
fn an_approval_does_not_expire_in_the_step_that_confirms_it_however_many_days_that_step_closes() {
    let ts = at(JAN_1 + 20, 0);
    let r = holding(1, at(JAN_1, 1));
    let slot = r.approval(1, 0);
    r.record(1, 0, 9_000);
    r.respond(1, 0, response::APPROVED);
    // A second that would be long past if the rule read it before the confirm rule wrote it.
    r.set_all(&[(slot, "request_s", 0), (slot, "settled_s", 1)]);
    r.settles(
        ts,
        &[(slot, "state", 1), (slot, "hold", 9_000), (slot, "settled_s", 21 * 86_400), (r.ledger(1), "confirmed_holds", 9_000), (r.auth(1), "open_to_buy", 491_000)],
    );
    // The next day ends it.
    r.settles(at(JAN_1 + 21, 0), &ended(&r, 1, slot, 9_000, 22 * 86_400));
}

// @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-010
#[test]
fn a_clearing_that_waits_at_the_expiring_step_is_posted_first_and_leaves_no_hold_to_end() {
    for (cleared, flags) in [(6_000, 0), (7_005, 0), (7_006, 2)] {
        let ts = at(JAN_1 + 20, 0);
        let r = holding(1, at(JAN_1 + 3, 0));
        let slot = aged(&r, 0, 0, 7_000, 86_400);
        r.clear(0, 0, cleared);
        let (l, amount) = (r.ledger(0), i128::from(cleared));
        r.settles(
            ts,
            &[
                (slot, "state", 2),
                (slot, "hold", 0),
                (slot, "posted", amount),
                (slot, "flags", flags),
                (slot, "settled_s", 21 * 86_400),
                (l, "confirmed_holds", 0),
                (l, "posted_balance", amount),
                (l, "cycle_purchases", amount),
                (l, "cycle_purchase_count", 1),
                (r.auth(0), "open_to_buy", 500_000 - amount),
            ],
        );
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-008, NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-022, NC-GYM-CARD-RULES-LIFE-023, NC-GYM-CARD-RULES-LIFE-024, NC-GYM-CARD-RULES-LIFE-025
#[test]
fn a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_approved_amount() {
    // The request, the clearing, the flags.
    for (request, cleared, flags) in [
        (30_000u32, 1u32, 4),
        (30_000, 29_999, 4),
        (30_000, 30_000, 4),
        (30_000, 30_001, 6),
        (30_000, 99_999_999, 6),
        (99_999_999, 99_999_999, 4),
        (1, 1, 4),
        (1, 2, 6),
        (1, u32::MAX, 6),
        (u32::MAX, u32::MAX, 4),
    ] {
        // At a step that closes no day and at one that closes one.
        for ts in [at(JAN_1 + 10, 1), at(JAN_1 + 11, 0)] {
            let r = holding(1, at(JAN_1 + 10, 0));
            // Another hold of the account, confirmed at the step before.
            r.hold(1, 1, 250);
            r.set(r.approval(1, 1), "settled_s", r.second(at(JAN_1 + 10, 0)) + 1);
            let slot = r.approval(1, 0);
            r.record(1, 0, request);
            r.set_all(&[(slot, "response", 1), (slot, "state", 4), (slot, "settled_s", 500_000)]);
            r.clear(1, 0, cleared);
            let (l, amount) = (r.ledger(1), i128::from(cleared));
            r.settles(
                ts,
                &[
                    (slot, "posted", amount),
                    (slot, "flags", flags),
                    (slot, "settled_s", r.second(ts)),
                    (l, "posted_balance", amount),
                    (l, "cycle_purchases", amount),
                    (l, "cycle_purchase_count", 1),
                    (r.auth(1), "open_to_buy", 499_750 - amount),
                ],
            );
            // Once: a second leg finds its bit set, and the approval is posted.
            r.settles(ts + HOUR, &[]);
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-TICK-033, NC-GYM-CARD-RULES-LIFE-017
#[test]
fn a_hold_confirmed_after_the_step_by_its_own_second_neither_panics_nor_ends() {
    let ts = at(JAN_1 + 10, 0);
    let now = 11 * 86_400;
    for hold_days in [1, 7, 3_660] {
        // The last two wrap to a difference of exactly the term, and of one second more, in 32 bits.
        let wraps = (1i128 << 32) + now - i128::from(hold_days) * 86_400;
        for settled_s in [now + 1, now + 86_400, i128::from(i32::MAX), 1 << 31, i128::from(u32::MAX), wraps, wraps - 1] {
            let r = holding(hold_days, at(JAN_1 + 9, 23));
            // A term shorter than `now` leaves no second that wraps onto it.
            aged(&r, 0, 1, 700, settled_s.min(i128::from(u32::MAX)));
            r.settles(ts, &[]);
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-TICK-034, NC-GYM-CARD-RULES-LIFE-005
#[test]
fn below_version_4_no_hold_ends_whatever_its_age_and_the_term_handed_over() {
    for (version, hold_days) in [1, 2, 3].into_iter().flat_map(|v| [0, 1, 7, u32::MAX].map(|h| (v, h))) {
        let r = holding(1, at(JAN_1, 1));
        let params = RunParams { rules_version: version, hold_days, ..*r.constants.params() };
        let r = Run { constants: RunConstants::new(&params).unwrap(), ..r };
        let slot = aged(&r, 2, 2, 700, 0);
        for ts in [at(JAN_1 + 1, 0), at(JAN_1 + 2, 12), at(JAN_1 + 27, 0)] {
            r.settles(ts, &[]);
        }
        assert_eq!(r.get(slot, "state"), 1, "version {version}, {hold_days} days");
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-025, NC-GYM-CARD-RULES-LIFE-026
#[test]
fn a_step_that_only_answers_a_request_leaves_its_settled_second_and_the_ledger_as_they_are() {
    for (code, answer) in [(1, 1), (2, 2), (0, 15)] {
        let r = holding(7, at(JAN_1 + 9, 23));
        let slot = r.approval(0, 0);
        // The record leg has not come, so neither the confirm nor the post rule applies.
        r.decide(0, 0, code, 0);
        r.set(slot, "settled_s", 77);
        aged(&r, 0, 2, 700, 10 * 86_400);
        r.set_all(&[(r.auth(0), "window_base", 0), (r.auth(0), "window_next", 1)]);
        r.settles(at(JAN_1 + 10, 0), &[(slot, "response", answer), (r.auth(0), "window_base", 1), (r.auth(0), "decision_log", 0)]);
    }
}

// ---------------------------------------------------------------------------------------------------------
// The step beside that of version 3
// ---------------------------------------------------------------------------------------------------------

/// The table that the text gives for a step of version 4: that of version 3, whose post rule marks nothing for a state it
/// does not know; then the fourth case of the post rule; then the expiries, whose credit goes to the open-to-buy.
fn as_the_text_says(r: &Run, before: &[u8], ts: u64) -> Vec<u8> {
    let (p, three) = (*r.constants.params(), r.copy().at_version(3));
    three.load(before);
    let last = three.get(WORLD, "last_settle_ns") as u64;
    let effective = (at(p.start_day, 0)..=at(p.start_day + p.days, 0)).contains(&ts) && ts > last;
    let late: Vec<u32> = (0..r.accounts)
        .flat_map(|a| (0..r.approvals).map(move |n| (a, n)))
        .map(|(a, n)| r.approval(a, n))
        .filter(|&slot| three.get(slot, "state") == 4 && three.get(slot, "legs") & 2 != 0 && three.get(slot, "posted") == 0)
        .collect();
    Settlement::new(three.constants).on_tick(1, ts, &three.table);
    if !effective {
        return three.bytes();
    }
    for slot in late {
        let above = three.get(slot, "clearing_amount") > three.get(slot, "request_amount");
        three.set(slot, "flags", if above { 6 } else { 4 });
    }
    let from = if last == 0 { at(p.start_day, 0) } else { last };
    let now = r.second(ts);
    for (a, n) in (0..r.accounts).flat_map(|a| (0..r.approvals).map(move |n| (a, n))) {
        let slot = r.approval(a, n);
        let old = now - three.get(slot, "settled_s") >= i128::from(p.hold_days) * 86_400;
        if ts / DAY_NS > from / DAY_NS && three.get(slot, "state") == 1 && old {
            let hold = three.get(slot, "hold") as i64;
            let holds = (three.get(r.ledger(a), "confirmed_holds") as i64).wrapping_sub(hold);
            let left = (three.get(r.auth(a), "open_to_buy") as i64).wrapping_add(hold);
            three.set_all(&[(slot, "state", 4), (slot, "hold", 0), (slot, "settled_s", now), (r.ledger(a), "confirmed_holds", holds.into()), (r.auth(a), "open_to_buy", left.into())]);
        }
    }
    three.bytes()
}

/// How often each of the five values of `state` stands in the approvals of a table.
fn states(r: &Run, table: &[u8]) -> [usize; 5] {
    let slots = (0..r.accounts).flat_map(|a| (0..r.approvals).map(move |n| (a, n)));
    slots.fold([0; 5], |mut count, (a, n)| {
        if let Some(c) = count.get_mut(value(r, table, r.approval(a, n), "state") as usize) {
            *c += 1;
        }
        count
    })
}

// @spec NC-GYM-CARD-ENGINE-TICK-031, NC-GYM-CARD-RULES-LIFE-006, NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-010, NC-GYM-CARD-RULES-LIFE-026
#[test]
fn on_random_tables_a_step_of_version_4_is_that_of_version_3_and_the_expiries_and_late_marks_of_the_text() {
    let mut rng = SplitMix64::new(0x0E_4D);
    let (mut expired, mut equal, mut panics) = (0, 0, 0);
    for case in 0..2_400 {
        let r = random_table(&mut rng).with_hold_days([1, 2, 7, 60, 3_660][case % 5]);
        let ts = at(JAN_1, 0) + rng.next() % (61 * DAY_NS);
        for (a, n) in (0..3).flat_map(|a| (0..5).map(move |n| (a, n))) {
            let slot = r.approval(a, n);
            if rng.next().is_multiple_of(8) {
                r.set(slot, "state", 4);
            }
            // Mostly a second of the run, and often one whose term is over to the second.
            let second = match rng.next() % 4 {
                0 => rng.next() as u32,
                1 => (r.second(ts) - i128::from(r.constants.params().hold_days) * 86_400 + i128::from(rng.next() % 3) - 1).max(0) as u32,
                _ => (rng.next() % (62 * u64::from(DAY))) as u32,
            };
            r.set(slot, "settled_s", second);
        }
        let before = r.bytes();
        let call = catch_unwind(AssertUnwindSafe(|| r.tick(ts)));
        let want = catch_unwind(AssertUnwindSafe(|| as_the_text_says(&r, &before, ts)));
        assert_eq!(call.is_err(), want.is_err(), "case {case}");
        let Ok(want) = want else {
            panics += 1;
            continue;
        };
        r.assert_changed(&want, &[]);
        let (was, is) = (states(&r, &before)[4], states(&r, &want)[4]);
        expired += is - was;
        if is == 0 {
            // No approval is expired, so version 3 leaves the same table.
            let three = r.copy().at_version(3);
            three.load(&before);
            three.tick(ts);
            r.assert_changed(&three.bytes(), &[]);
            equal += 1;
        }
    }
    assert!(expired > 500 && equal > 50 && panics > 50, "{expired} expiries, {equal} tables without one, {panics} panics");
}

// ---------------------------------------------------------------------------------------------------------
// A month of streams
// ---------------------------------------------------------------------------------------------------------

/// A month of three accounts, a TICK every three hours, a CHECKPOINT at least after each TICK of 00:00. In a tidy one every
/// request is approved with both legs at once, and each clearing comes within seven days for no more than the request.
/// In another, TICKs are missing, and legs come late, never, for more, or for requests that were declined.
fn month(r: &Run, seed: u64, tidy: bool) -> (Vec<WireRecord>, Vec<u64>) {
    let mut rng = SplitMix64::new(seed);
    let (first, end) = (at(JAN_1, 0), at(JAN_1 + 31, 0));
    let mut data: Vec<(u64, Vec<WireRecord>)> = Vec::new();
    for a in 0..3 {
        let limit = if tidy { 99_999_999 } else { 60_000 };
        data.push((first - DAY_NS, vec![account_open(1, first - DAY_NS, r.auth(a), limit, [5, 28, 14][a as usize])]));
        let mut ts = first - DAY_NS / 2;
        for n in 0..r.approvals {
            ts += rng.next() % (30 * HOUR);
            let amount = 1 + (rng.next() % 20_000) as u32;
            let asked = Leg { sequence_id: u64::from(n) + 2, timestamp_ns: ts, ..leg(r, a, n, amount) };
            let recorded = match rng.next() % 20 {
                0 if !tidy => None,
                1..=3 if !tidy => Some(ts + rng.next() % (50 * HOUR)),
                _ => Some(ts),
            };
            data.push((ts, vec![asked.auth_decide()]));
            data.extend(recorded.map(|ts| (ts, vec![Leg { timestamp_ns: ts, ..asked }.auth_record()])));
            if rng.next() % 10 < 7 {
                let lag = rng.next() % if tidy { 7 * DAY_NS } else { 14 * DAY_NS };
                let cleared = match rng.next() % 3 {
                    0 if !tidy => amount + 700,
                    1 => amount.div_ceil(2),
                    _ => amount,
                };
                data.push((ts + lag, vec![Leg { timestamp_ns: ts + lag, amount: cleared.into(), ..asked }.clearing()]));
            }
        }
    }
    data.retain(|d| d.0 < end);
    data.sort_by_key(|d| d.0);
    let (mut v, mut epochs, mut data) = (Vec::new(), Vec::new(), data.into_iter().peekable());
    for (id, ts) in (1..).zip((first..=end).step_by(3 * HOUR as usize)) {
        if !tidy && ts != end && rng.next().is_multiple_of(3) {
            continue;
        }
        while let Some((_, records)) = data.next_if(|d| d.0 < ts) {
            v.extend(records);
        }
        v.push(tick(id, ts));
        if ts % DAY_NS == 0 || rng.next().is_multiple_of(9) {
            epochs.push(epochs.len() as u64 + 1);
            v.push(checkpoint(epochs.len() as u64, ts));
        }
    }
    v.push(end_of_stream(end));
    (v, epochs)
}

fn month_run() -> Run {
    Run::new(3, JAN_1, 31, 30).with_fees(3_000, 4_100)
}

fn same(a: &Seen, b: &Seen) -> bool {
    a.tables == b.tables && a.sinks == b.sinks
}

// @spec NC-GYM-CARD-ENGINE-TICK-031, NC-GYM-CARD-ENGINE-SETTLE-088, NC-GYM-CARD-RULES-LIFE-007, NC-GYM-CARD-RULES-LIFE-008, NC-GYM-CARD-RULES-LIFE-009
// @spec NC-GYM-CARD-RULES-LIFE-027, NC-GYM-CARD-RULES-LIFE-028, NC-GYM-CARD-RULES-LIFE-029, NC-GYM-CARD-RULES-LIFE-030, NC-GYM-CARD-RULES-LIFE-031, NC-GYM-CARD-RULES-LIFE-032, NC-GYM-CARD-RULES-LIFE-033
#[test]
fn over_months_with_missing_ticks_and_late_legs_every_step_is_that_of_the_text_and_every_barrier_keeps_the_invariants() {
    let mut seen = [0; 8];
    for seed in 0..12 {
        let hold_days = [1, 3, 7][seed as usize % 3];
        let r = month_run().with_hold_days(hold_days);
        let (records, epochs) = month(&r, seed, false);
        let (steps, _, dead) = run_records(&r, records.clone(), epochs.clone());
        assert!(dead.is_empty());
        for s in &steps {
            assert!(s.after == as_the_text_says(&r, &s.before, s.timestamp_ns), "seed {seed}, TICK at {}", s.timestamp_ns);
        }
        let tables: Vec<_> = steps.iter().map(|s| (s.timestamp_ns, s.after.clone())).collect();
        assert_invariants(&r, hold_days, &barriers(&records, &tables));
        let last = &tables.last().unwrap().1;
        for (a, n) in (0..3).flat_map(|a| (0..30).map(move |n| (a, n))) {
            seen[value(&r, last, r.approval(a, n), "flags") as usize] += 1;
        }
        // Stopped at a CHECKPOINT and resumed, in one stage and in three.
        let mut rng = SplitMix64::new(seed);
        for shape in [SHAPES[0], SHAPES[2], SHAPES[4]] {
            let epoch = 1 + rng.next() % (epochs.len() as u64 - 1);
            let sim = SimWorld::new();
            let first = run_with(&r, &sim, &records, epochs.clone(), true, shape, Some(epoch));
            let rest = run_with(&r, &sim, &records, epochs[epoch as usize..].to_vec(), true, shape, None);
            assert!([&first.tables[..], &rest.tables[..]].concat() == tables, "seed {seed}, stopped at epoch {epoch}, {shape:?}");
        }
    }
    // In time or not cleared; without an approval; above it; late; late and above it.
    assert!([0, 1, 2, 4, 6].iter().all(|&flags| seen[flags] > 10) && seen[3] + seen[5] + seen[7] == 0, "{seen:?}");
}

// @spec NC-GYM-CARD-RULES-LIFE-037, NC-GYM-CARD-RULES-LIFE-006
#[test]
fn over_months_in_which_every_clearing_is_in_time_and_within_the_approval_no_approval_has_a_flag() {
    for seed in 100..108 {
        let three = month_run();
        let four = month_run().with_hold_days(7);
        let (records, epochs) = month(&four, seed, true);
        let [three_seen, four_seen] = [&three, &four].map(|r| run_with(r, &SimWorld::new(), &records, epochs.clone(), true, SHAPES[0], None));
        let end = &four_seen.tables.last().unwrap().1;
        assert!(states(&four, end)[4] > 5 && states(&four, end)[2] > 30, "seed {seed}: {:?}", states(&four, end));
        for table in barriers(&records, &four_seen.tables) {
            for (a, n) in (0..3).flat_map(|a| (0..30).map(move |n| (a, n))) {
                assert_eq!(value(&four, &table, four.approval(a, n), "flags"), 0, "seed {seed}, request {n} of account {a}");
            }
        }
        // The runs are one up to the first expiry, and differ from there on.
        let before = four_seen.tables.iter().take_while(|t| states(&four, &t.1)[4] == 0).count();
        assert!(before > 0 && four_seen.tables[..before] == three_seen.tables[..before] && four_seen.tables[before] != three_seen.tables[before]);
    }
}

/// With terms that no hold of the month reaches.
// @spec NC-GYM-CARD-RULES-LIFE-006
#[test]
fn a_run_in_which_no_approval_expires_is_that_of_version_3() {
    for seed in 200..206 {
        let three = month_run();
        let (records, epochs) = month(&three, seed, false);
        let want = run_with(&three, &SimWorld::new(), &records, epochs.clone(), true, SHAPES[0], None);
        for hold_days in [32, 3_660] {
            let four = month_run().with_hold_days(hold_days);
            for shape in [SHAPES[0], SHAPES[4]] {
                assert!(same(&run_with(&four, &SimWorld::new(), &records, epochs.clone(), true, shape, None), &want), "seed {seed}, {hold_days} days");
            }
        }
        let shorter = run_with(&month_run().with_hold_days(7), &SimWorld::new(), &records, epochs.clone(), true, SHAPES[0], None);
        assert!(!same(&shorter, &want), "seed {seed}: a term of seven days ends holds");
    }
}

// ---------------------------------------------------------------------------------------------------------
// The look at every approval and the visits
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-ENGINE-TICK-032, NC-GYM-CARD-ENGINE-SETTLE-088
#[test]
fn a_step_that_closes_a_day_ends_holds_that_no_record_and_no_visit_named() {
    let r = Run::new(3, JAN_1, 31, 50).with_hold_days(3);
    r.set(WORLD, "last_settle_ns", at(JAN_1 + 8, 21));
    let old = [(0, 0), (0, 49), (1, 7), (2, 0), (2, 49)];
    for (a, n) in old {
        // Over at 02:00 on 10 January.
        aged(&r, a, n, 100 + n, r.second(at(JAN_1 + 6, 2)));
    }
    let mut p = Pair::new(r);
    let open = |p: &Pair| old.iter().filter(|&&(a, n)| p.r.get(p.r.approval(a, n), "state") == 1).count();
    assert_eq!(p.tick(at(JAN_1 + 8, 22)), 150, "the first step scans");
    // Neither a step before the end of the term that closes a day, nor the steps after it that close none.
    for ts in [at(JAN_1 + 9, 0), at(JAN_1 + 9, 1), at(JAN_1 + 9, 2), at(JAN_1 + 9, 23)] {
        assert_eq!((p.tick(ts), open(&p)), (0, 5));
    }
    assert_eq!((p.tick(at(JAN_1 + 10, 0)), open(&p)), (0, 0), "all five end, and the look is no visit");
    assert_eq!(p.tick(at(JAN_1 + 11, 0)), 0);
}

/// Changes that nobody announced. With debug assertions the handler stops before it writes; without them the step leaves the
/// approvals as they are, although one is open and its term is over. A hold that waits for nothing ends in that step.
// @spec NC-GYM-CARD-ENGINE-SETTLE-087
#[test]
fn a_due_approval_that_nobody_noted_is_neither_settled_nor_expired_by_a_step_that_closes_a_day() {
    let due: [(&str, fn(&Run)); 4] = [
        ("open, over its term, with a clearing", |r| {
            aged(r, 1, 3, 40, 0);
            r.clear(1, 3, 40);
        }),
        ("expired, with a clearing", |r| {
            r.record(1, 3, 40);
            r.set_all(&[(r.approval(1, 3), "state", 4), (r.approval(1, 3), "response", 1)]);
            r.clear(1, 3, 40);
        }),
        ("approved, with its record", |r| {
            r.record(1, 3, 40);
            r.respond(1, 3, response::APPROVED);
        }),
        ("no request, with a clearing", |r| r.clear(1, 3, 40)),
    ];
    for (what, change) in due {
        let r = Run::new(2, JAN_1, 31, 30).with_hold_days(7);
        let (_source, mut handler) = Settlement::with_source(r.constants, Pulls::default());
        handler.on_tick(1, at(JAN_1 + 9, 22), &r.table);
        change(&r);
        let waiting = aged(&r, 1, 5, 9, 0);
        let (before, ts) = (r.bytes(), at(JAN_1 + 10, 0));
        let ends = ended(&r, 1, waiting, 9, r.second(ts));
        // The open-to-buy is derived anew, and what the records above took from it is not modelled here.
        let left = -r.get(r.ledger(1), "confirmed_holds") + 9;
        let call = catch_unwind(AssertUnwindSafe(|| handler.on_tick(2, ts, &r.table)));
        if cfg!(debug_assertions) {
            assert!(call.is_err(), "{what}: the check on the visits stops the step");
            assert!(r.bytes() == before, "{what}: the panic must leave the table as it was");
            continue;
        }
        assert!(call.is_ok(), "{what}");
        let world = [(WORLD, "last_settle_ns", ts.into()), (WORLD, "windows_settled", 2), (WORLD, "days_closed", r.get(WORLD, "days_closed"))];
        r.assert_changed(&before, &[&ends[..], &[(r.auth(1), "open_to_buy", left)], &world].concat());
    }
}

/// The streams of the late fee at version 4: its rules are those of version 3.
// @spec NC-GYM-CARD-RULES-LIFE-006
#[test]
fn a_late_fee_is_charged_at_version_4_as_at_version_3() {
    let c = case(91, 600_000);
    let three = c.run();
    let (records, epochs) = c.records(&three);
    let want = run_with(&three, &SimWorld::new(), &records, epochs.clone(), true, SHAPES[0], None);
    for hold_days in [1, 7, 3_660] {
        let four = c.run().with_hold_days(hold_days);
        for shape in [SHAPES[0], SHAPES[4]] {
            assert!(same(&run_with(&four, &SimWorld::new(), &records, epochs.clone(), true, shape, None), &want), "{hold_days} days, {shape:?}");
        }
    }
    let (_, table) = want.tables.last().unwrap();
    assert_holds(&three, table, &[(3, "posted_balance", 611_200), (3, "cycle_late_fee", 4_100)]);
}
