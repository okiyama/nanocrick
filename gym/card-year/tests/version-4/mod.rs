// lane: proof-core
//! Streams of rules version 4 written by hand, in which holds end by time. Each can be run through the oracle, which gives an
//! image at every barrier, or be written into a run directory for the commands; what the commands must say of it stands beside
//! the tests, worked out from the records by the rules alone.
#![allow(dead_code)]

use crate::version_3::{self, ns, Paid, Run, Time, JAN_1, OCT_1};
use nanocrick::savepoint::{self, CommitHeader};
use nanocrick::{StateTable, WireRecord};
use nc_gym_card::proof::check::stream_notes;
use nc_gym_card::proof::image::Image;
use nc_gym_card::run::{files, run_constants};
use nc_gym_card::wire::record::{account_open, checkpoint, end_of_stream, payment, tick, to_bytes};
use nc_gym_card::wire::{Leg, RunConstants, RunParams, DAY_NS, PROFILE_ID, SECOND_NS};
use nc_gym_card::world::{
    manifest_for_edited, Derivation, HoldParams, LateFeeParams, Manifest, PaymentParams, RecordCountChoice, RecordCounts, Rules, WorldCounts, WorldParams,
    GENERATOR_VERSION,
};
use nc_gym_card_oracle::{Model, Params};
use std::path::Path;

const HOUR_NS: u64 = 3_600 * SECOND_NS;

/// Account, time, request number, cents.
pub type Asked = (u32, Time, u32, i64);

/// One stream: two accounts with four requests each, a TICK at every full hour and a CHECKPOINT after each at 00:00. The late
/// fee is 3,000 and then 4,100, the term seven days.
#[derive(Clone)]
pub struct Case {
    pub rules_version: u32,
    pub start: u32,
    pub days: u32,
    pub cycle_day: u8,
    /// The limit of each account that is opened, at 23:00 on the day before the range.
    pub limits: Vec<i64>,
    /// Both legs of a request.
    pub requests: Vec<Asked>,
    pub clearings: Vec<Asked>,
    pub payments: Vec<Paid>,
    /// A record on the second of a TICK at 00:00 stands before its CHECKPOINT, so that the barrier is not clean.
    pub before_checkpoint: bool,
}

fn at(year: u32, month: u8, day: u8, hour: u64, minute: u64) -> Time {
    (year, month, day, hour, minute, 0)
}

/// January and February 2028 with cycle day 5. Account 0 has a purchase that is cleared in time, a hold that ends, one that
/// ends and is cleared late above its amount, and one that is open at the end; it pays too little twice. Account 1 has a
/// purchase that is cleared in time and a request above its limit, and pays nothing.
pub fn two_months() -> Case {
    Case {
        rules_version: 4,
        start: JAN_1,
        days: 60,
        cycle_day: 5,
        limits: vec![1_000_000; 2],
        requests: vec![
            (0, at(2028, 1, 1, 9, 30), 0, 400_000),
            (0, at(2028, 1, 7, 9, 30), 1, 30_000),
            (0, at(2028, 1, 10, 9, 30), 2, 50_000),
            (1, at(2028, 1, 10, 9, 30), 0, 5_000),
            (1, at(2028, 1, 11, 9, 30), 1, 1_000_000),
            (0, at(2028, 2, 26, 9, 30), 3, 20_000),
        ],
        clearings: vec![(0, at(2028, 1, 2, 12, 30), 0, 400_000), (1, at(2028, 1, 12, 12, 30), 0, 5_000), (0, at(2028, 1, 20, 12, 30), 2, 60_000)],
        payments: vec![(0, at(2028, 1, 15, 12, 30), 1, 1_500), (0, at(2028, 2, 3, 12, 30), 2, 100_000), (0, at(2028, 2, 20, 12, 30), 3, 5_000)],
        before_checkpoint: false,
    }
}

/// October 2028 to January 2029 with cycle day 28. Account 0 buys on the first day and never pays; a hold of 20 December ends.
pub fn over_the_new_year() -> Case {
    Case {
        rules_version: 4,
        start: OCT_1,
        days: 123,
        cycle_day: 28,
        limits: vec![1_000_000; 2],
        requests: vec![(0, at(2028, 10, 1, 9, 30), 0, 600_000), (0, at(2028, 12, 20, 9, 30), 1, 20_000)],
        clearings: vec![(0, at(2028, 10, 2, 12, 30), 0, 600_000)],
        payments: vec![],
        before_checkpoint: false,
    }
}

/// L1 of `approval-life-examples.md`: 30,000 asked for on 1 January at 09:30 and never cleared, under a limit of 50,000. The
/// approval is slot 7, confirmed at second 122,400, and its hold ends on 9 January at 00:00, second 777,600.
pub fn l1() -> Case {
    Case {
        rules_version: 4,
        start: JAN_1,
        days: 31,
        cycle_day: 28,
        limits: vec![50_000],
        requests: vec![(0, at(2028, 1, 1, 9, 30), 0, 30_000)],
        clearings: vec![],
        payments: vec![],
        before_checkpoint: false,
    }
}
/// L5: the request of L1, cleared on 9 January at 00:30.
pub fn l5() -> Case {
    Case { clearings: vec![(0, at(2028, 1, 9, 0, 30), 0, 30_000)], ..l1() }
}

/// A stream of rules version 3 run through the oracle at version 4 with a term of seven days.
pub fn at_4(case: &version_3::Case) -> Run {
    let c = case.at_version(3).constants();
    through_the_oracle(&case.records(), &RunParams { rules_version: 4, hold_days: 7, ..*c.params() })
}

/// The images the oracle has at the barriers of a stream.
fn through_the_oracle(records: &[WireRecord], p: &RunParams) -> Run {
    let mut model = Model::new(&Params {
        accounts: p.accounts,
        start_day: p.start_day,
        days: p.days,
        approvals: p.approvals,
        issuers: p.issuers,
        rules_version: p.rules_version,
        run_tag: p.run_tag,
        late_fee_first: p.late_fee_first,
        late_fee_repeat: p.late_fee_repeat,
        hold_days: p.hold_days,
    })
    .unwrap();
    let (mut egress, mut images) = (Vec::new(), Vec::new());
    for (position, record) in (0u64..).zip(records) {
        let outcome = model.push(to_bytes(record));
        assert!(outcome.dead_letter.is_none(), "every record is accepted");
        if outcome.egress {
            egress.extend(to_bytes(record));
        }
        if outcome.checkpoint {
            let slots = model.slots();
            let table = StateTable::new(slots.len() as u64 / 64);
            table.load(&slots);
            let commit = CommitHeader {
                epoch_id: record.sequence_id,
                ingress_record_offset: position + 1,
                egress_record_offset: egress.len() as u64 / 128,
                dlq_record_offset: 0,
                barrier_timestamp_ns: record.timestamp_ns,
                slab_write_offset: 0,
            };
            images.push(Image::from_bytes(&savepoint::image(&table, PROFILE_ID, &commit)).unwrap());
        }
    }
    let ingress: Vec<u8> = records.iter().flat_map(to_bytes).copied().collect();
    let constants = RunConstants::new(p).unwrap();
    let notes = stream_notes(&mut &ingress[..], &constants).unwrap();
    Run { constants, notes, egress, images }
}

impl Case {
    pub fn run(&self) -> Run {
        through_the_oracle(&self.records(), &self.params())
    }
    pub fn at_version(&self, rules_version: u32) -> Case {
        Case { rules_version, ..self.clone() }
    }
    fn params(&self) -> RunParams {
        let &Case { start: start_day, days, rules_version, .. } = self;
        let hold_days = if rules_version >= 4 { 7 } else { 0 };
        RunParams { accounts: 2, start_day, days, approvals: 4, issuers: 4, rules_version, late_fee_first: 3_000, late_fee_repeat: 4_100, hold_days, run_tag: 7 }
    }
    pub fn constants(&self) -> RunConstants {
        RunConstants::new(&self.params()).unwrap()
    }
    pub fn records(&self) -> Vec<WireRecord> {
        let c = self.constants();
        let opened = c.start_ns() - HOUR_NS;
        let mut data: Vec<(u64, WireRecord)> =
            (0..).zip(&self.limits).map(|(a, &limit)| (opened, account_open(1, opened, c.auth(a), limit, self.cycle_day))).collect();
        let leg = |&(a, time, number, amount): &Asked| Leg {
            sequence_id: 1,
            timestamp_ns: ns(time),
            amount,
            account_slot: c.auth(a),
            approval_slot: c.approval(a, number),
            merchant: 9,
            mcc: 5_411,
            // The issuer of an account's slot; another is no route (`rules-design.md` §2.4).
            issuer: 1 + a as u16,
        };
        data.extend(self.requests.iter().map(leg).flat_map(|l| [(l.timestamp_ns, l.auth_decide()), (l.timestamp_ns, l.auth_record())]));
        data.extend(self.clearings.iter().map(leg).map(|l| (l.timestamp_ns, l.clearing())));
        data.extend(self.payments.iter().map(|&(a, t, number, cents)| (ns(t), payment(1, ns(t), c.ledger(a), c.auth(a), number, cents))));
        // Equal times keep the order above.
        data.sort_by_key(|d| d.0);
        let mut data = data.into_iter().peekable();
        let (mut records, mut ticks, mut epochs) = (Vec::new(), 0, 0);
        for ts in (c.start_ns()..=c.end_ns()).step_by(HOUR_NS as usize) {
            while let Some((_, record)) = data.next_if(|d| d.0 < ts) {
                records.push(record);
            }
            ticks += 1;
            records.push(tick(ticks, ts));
            if ts % DAY_NS == 0 {
                while let Some((_, record)) = data.next_if(|d| self.before_checkpoint && d.0 == ts) {
                    records.push(record);
                }
                epochs += 1;
                records.push(checkpoint(epochs, ts));
            }
        }
        assert!(data.next().is_none(), "every record lies before the end of the range");
        records.push(end_of_stream(c.end_ns()));
        records
    }
    /// Writes the stream into a new directory, with the manifest of an edited stream, as `card-year run --dir` takes it.
    pub fn write(&self, dir: &Path) -> Manifest {
        std::fs::create_dir_all(dir).unwrap();
        let bytes: Vec<u8> = self.records().iter().flat_map(to_bytes).copied().collect();
        std::fs::write(dir.join(files::INGRESS), bytes).unwrap();
        let fees = LateFeeParams { late_fee_first: 3_000, late_fee_repeat: 4_100 };
        let params = WorldParams {
            rules: match self.rules_version {
                3 => Rules::V3(PaymentParams::default(), fees),
                4 => Rules::V4(PaymentParams::default(), fees, HoldParams { hold_days: 7, uncleared_permille: 0 }),
                other => panic!("no case has version {other}"),
            },
            accounts: 2,
            start_date: self.start,
            end_date: self.start + self.days - 1,
            approvals_per_account: 4,
            issuers: 4,
            ..WorldParams::slice()
        };
        let base = Manifest {
            generator_version: GENERATOR_VERSION,
            statements_per_account: params.statements_per_account(),
            slot_count: params.slot_count(),
            params,
            records: RecordCounts::default(),
            world: WorldCounts::default(),
            ingress_bytes: 0,
            // Of no bytes.
            ingress_sha256: [0; 32],
            derivation: Derivation::None,
        };
        let manifest = manifest_for_edited(&base, dir, "worked-example", RecordCountChoice::File).unwrap();
        assert_eq!(run_constants(&manifest).unwrap().slot_count(), self.constants().slot_count());
        manifest
    }
}
