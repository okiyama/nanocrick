// lane: proof-check
//! The worked examples of rules version 3 as streams: the fee cases F0 to F22 of `rules-design.md` §10.3 and the cases
//! of overtaken payments T1 to T14 of §10.4, every number typed in from the page. A stream can be run through the
//! oracle, which gives an image at every barrier, or be written into a run directory for the command.
#![allow(dead_code)]

use nanocrick::savepoint::{self, CommitHeader};
use nanocrick::{StateTable, WireRecord};
use nc_gym_card::proof::check::{check_image, stream_notes, CheckInput, CheckReport, StreamNotes};
use nc_gym_card::proof::image::Image;
use nc_gym_card::run::{files, run_constants};
use nc_gym_card::wire::record::{account_open, checkpoint, end_of_stream, payment, tick, to_bytes};
use nc_gym_card::wire::{epoch_day, Date, Leg, RunConstants, RunParams, DAY_NS, PROFILE_ID, SECOND_NS};
use nc_gym_card::world::{
    manifest_for_edited, Derivation, LateFeeParams, Manifest, PaymentParams, RecordCountChoice, RecordCounts, Rules, WorldCounts, WorldParams,
    GENERATOR_VERSION,
};
use nc_gym_card_oracle::{Model, Params};
use std::path::Path;

const HOUR_NS: u64 = 3_600 * SECOND_NS;
/// 1 January 2028 and 1 October 2028.
pub const JAN_1: u32 = 21_184;
pub const OCT_1: u32 = 21_458;

/// A timestamp: year, month, day, hour, minute, second.
pub type Time = (u32, u8, u8, u64, u64, u64);
/// Account, time, payment number, cents.
pub type Paid = (u32, Time, u16, i64);

pub fn day(year: u32, month: u8, day: u8) -> u32 {
    epoch_day(Date { year, month, day }).unwrap()
}
pub fn ns((year, month, d, h, m, s): Time) -> u64 {
    u64::from(day(year, month, d)) * DAY_NS + h * HOUR_NS + (60 * m + s) * SECOND_NS
}

/// One stream: two accounts, four requests each, a TICK at every full hour and a CHECKPOINT after each at 00:00.
#[derive(Clone)]
pub struct Case {
    pub rules_version: u32,
    pub start: u32,
    pub days: u32,
    pub cycle_day: u8,
    /// `LATE_FEE_FIRST` and `LATE_FEE_REPEAT`.
    pub fees: (u32, u32),
    /// Account, day, request number, cents: the request at 09:30 and its clearing at 15:15.
    pub purchases: Vec<(u32, u32, u32, i64)>,
    pub payments: Vec<Paid>,
    /// Neither TICK nor CHECKPOINT after the first and before the second of two times.
    pub silent: Vec<(Time, Time)>,
    /// A payment on the second of a TICK at 00:00 stands before its CHECKPOINT (T8).
    pub before_checkpoint: bool,
}

/// Account 0 buys for this amount on 1 January 2028 and pays nothing.
pub fn bought(days: u32, cents: i64) -> Case {
    Case {
        rules_version: 3,
        start: JAN_1,
        days,
        cycle_day: 1,
        fees: (3_000, 4_100),
        purchases: vec![(0, JAN_1, 0, cents)],
        payments: vec![],
        silent: vec![],
        before_checkpoint: false,
    }
}

impl Case {
    fn paying(mut self, payments: &[Paid]) -> Case {
        self.payments.extend(payments);
        self
    }
    fn starting(self, start: u32) -> Case {
        Case { start, purchases: self.purchases.iter().map(|p| (p.0, start, p.2, p.3)).collect(), ..self }
    }
    fn silent(mut self, after: Time, before: Time) -> Case {
        self.silent.push((after, before));
        self
    }
    pub fn at_version(&self, rules_version: u32) -> Case {
        Case { rules_version, ..self.clone() }
    }

    fn params(&self) -> RunParams {
        let &Case { start: start_day, days, rules_version, fees: (late_fee_first, late_fee_repeat), .. } = self;
        RunParams { accounts: 2, start_day, days, approvals: 4, issuers: 4, rules_version, late_fee_first, late_fee_repeat, hold_days: 0, run_tag: 7 }
    }
    pub fn constants(&self) -> RunConstants {
        RunConstants::new(&self.params()).unwrap()
    }

    pub fn records(&self) -> Vec<WireRecord> {
        let c = self.constants();
        let mut data: Vec<(u64, Vec<WireRecord>)> = Vec::new();
        let opened = c.start_ns() - HOUR_NS;
        let mut accounts: Vec<u32> = [0].into_iter().chain(self.purchases.iter().map(|p| p.0)).collect();
        accounts.dedup();
        data.extend(accounts.iter().map(|&a| (opened, vec![account_open(1, opened, c.auth(a), 1_000_000, self.cycle_day)])));
        for &(a, d, number, amount) in &self.purchases {
            let leg = |minutes: u64| Leg {
                sequence_id: 1,
                timestamp_ns: u64::from(d) * DAY_NS + minutes * 60 * SECOND_NS,
                amount,
                account_slot: c.auth(a),
                approval_slot: c.approval(a, number),
                merchant: 9,
                mcc: 5_411,
                issuer: 1 + a as u16,
            };
            let (asked, cleared) = (leg(9 * 60 + 30), leg(15 * 60 + 15));
            data.push((asked.timestamp_ns, vec![asked.auth_decide(), asked.auth_record()]));
            data.push((cleared.timestamp_ns, vec![cleared.clearing()]));
        }
        data.extend(self.payments.iter().map(|&(a, t, number, cents)| (ns(t), vec![payment(1, ns(t), c.ledger(a), c.auth(a), number, cents)])));
        // Equal times keep the order above.
        data.sort_by_key(|d| d.0);
        let mut data = data.into_iter().peekable();
        let (mut records, mut ticks, mut epochs) = (Vec::new(), 0, 0);
        for ts in (c.start_ns()..=c.end_ns()).step_by(HOUR_NS as usize) {
            // What is stamped with the second of a TICK stands after it.
            while let Some((_, of_one_time)) = data.next_if(|d| d.0 < ts) {
                records.extend(of_one_time);
            }
            if self.silent.iter().any(|&(after, before)| ns(after) < ts && ts < ns(before)) {
                continue;
            }
            ticks += 1;
            records.push(tick(ticks, ts));
            if ts % DAY_NS == 0 {
                while let Some((_, of_one_time)) = data.next_if(|d| self.before_checkpoint && d.0 == ts) {
                    records.extend(of_one_time);
                }
                epochs += 1;
                records.push(checkpoint(epochs, ts));
            }
        }
        assert!(data.next().is_none(), "every record lies before the end of the range");
        records.push(end_of_stream(c.end_ns()));
        records
    }

    /// The images the oracle has at the barriers of the stream.
    pub fn run(&self) -> Run {
        let (records, p) = (self.records(), self.params());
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
        for (position, record) in (0u64..).zip(&records) {
            let outcome = model.push(to_bytes(record));
            assert!(outcome.dead_letter.is_none(), "every record is accepted");
            if outcome.egress {
                egress.extend(to_bytes(record));
            }
            if outcome.checkpoint {
                images.push(sealed(&model.slots(), record, position + 1, egress.len() as u64 / 128));
            }
        }
        let ingress: Vec<u8> = records.iter().flat_map(to_bytes).copied().collect();
        let constants = self.constants();
        let notes = stream_notes(&mut &ingress[..], &constants).unwrap();
        Run { constants, notes, egress, images }
    }

    /// Writes the stream into a new directory, with the manifest of an edited stream, as `card-year run --dir` takes it.
    pub fn write(&self, dir: &Path) -> Manifest {
        std::fs::create_dir_all(dir).unwrap();
        let bytes: Vec<u8> = self.records().iter().flat_map(to_bytes).copied().collect();
        std::fs::write(dir.join(files::INGRESS), bytes).unwrap();
        let fees = LateFeeParams { late_fee_first: self.fees.0, late_fee_repeat: self.fees.1 };
        let params = WorldParams {
            rules: if self.rules_version == 3 { Rules::V3(PaymentParams::default(), fees) } else { Rules::of(self.rules_version) },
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

/// A valid image of these slots at the CHECKPOINT `record`.
fn sealed(slots: &[u8], record: &WireRecord, ingress: u64, egress: u64) -> Image {
    let table = StateTable::new(slots.len() as u64 / 64);
    table.load(slots);
    let commit = CommitHeader {
        epoch_id: record.sequence_id,
        ingress_record_offset: ingress,
        egress_record_offset: egress,
        dlq_record_offset: 0,
        barrier_timestamp_ns: record.timestamp_ns,
        slab_write_offset: 0,
    };
    Image::from_bytes(&savepoint::image(&table, PROFILE_ID, &commit)).unwrap()
}

/// A field of a slot: its first byte and its length.
#[derive(Clone, Copy, Debug)]
pub struct F(pub usize, pub usize);

/// Offsets of `rules-design.md` §4, those a test here reads or changes.
pub mod auth {
    use super::F;
    pub const OTB: F = F(8, 8);
}
pub mod ledger {
    use super::F;
    pub const POSTED: F = F(0, 8);
    /// `payments_window` and above it `payments_owed`, one integer of 48 bits.
    pub const PAYMENTS: F = F(32, 6);
    pub const NEXT: F = F(38, 2);
    pub const CYCLE_PAYMENTS: F = F(48, 8);
    pub const PAST_DUE: F = F(56, 1);
    pub const CYCLE_FEE: F = F(58, 2);
}
pub mod stmt {
    use super::F;
    pub const NEW: F = F(16, 8);
    pub const FLAGS: F = F(41, 1);
    pub const FEE: F = F(42, 2);
    pub const MINIMUM: F = F(44, 4);
    pub const PAYMENTS: F = F(48, 8);
}
/// `payments_owed` 1 in the integer at [`ledger::PAYMENTS`].
pub const OWED_1: i64 = 1 << 43;

/// A run in memory.
pub struct Run {
    pub constants: RunConstants,
    pub notes: StreamNotes,
    pub egress: Vec<u8>,
    pub images: Vec<Image>,
}

impl Run {
    /// The index in `images` of the barrier at 00:00 of a day.
    pub fn at(&self, year: u32, month: u8, d: u8) -> usize {
        let ts = u64::from(day(year, month, d)) * DAY_NS;
        self.images.iter().position(|i| i.header.barrier_timestamp_ns == ts).expect("a barrier")
    }
    pub fn last(&self) -> usize {
        self.images.len() - 1
    }
    pub fn get(&self, image: &Image, slot: u32, F(at, bytes): F) -> i64 {
        let mut value = [0; 8];
        value[..bytes].copy_from_slice(&image.slots[slot as usize * 64 + at..][..bytes]);
        i64::from_le_bytes(value)
    }
    /// The image of a barrier with these fields replaced.
    pub fn with(&self, barrier: usize, changes: &[(u32, F, i64)]) -> Image {
        let mut image = self.images[barrier].clone();
        for &(slot, F(at, bytes), value) in changes {
            image.slots[slot as usize * 64 + at..][..bytes].copy_from_slice(&value.to_le_bytes()[..bytes]);
        }
        image
    }
    /// The image of a barrier with `posted_balance` and `open_to_buy` of an account moved by `cents`, and these fields replaced.
    pub fn moved(&self, barrier: usize, account: u32, cents: i64, changes: &[(u32, F, i64)]) -> Image {
        let (c, image) = (&self.constants, &self.images[barrier]);
        let (l, a) = (c.ledger(account), c.auth(account));
        let balances = [(l, ledger::POSTED, self.get(image, l, ledger::POSTED) + cents), (a, auth::OTB, self.get(image, a, auth::OTB) - cents)];
        self.with(barrier, &[&balances, changes].concat())
    }
    /// Judges an image as one of the run directory, against an earlier image if one is given.
    pub fn judge(&self, image: &Image, previous: Option<&Image>) -> CheckReport {
        check_image(&CheckInput {
            constants: &self.constants,
            well_formed: false,
            header: &image.header,
            slots: &image.slots,
            clean: self.notes.barriers.get(&(image.header.ingress_record_offset - 1)).map(|b| b.clean),
            egress: Some(&self.egress),
            previous: previous.map(|p| &p.slots[..]),
            payments: Some(&self.notes.payments),
        })
    }
    /// Judges the bytes of an image alone.
    pub fn alone(&self, image: &Image) -> CheckReport {
        check_image(&CheckInput {
            constants: &self.constants,
            well_formed: false,
            header: &image.header,
            slots: &image.slots,
            clean: None,
            egress: None,
            previous: None,
            payments: None,
        })
    }
}

/// `past_due`, `cycle_late_fee` and `posted_balance` of an account at the end of the run.
pub type End = (u32, [i64; 3]);

const JAN_24_23: Time = (2028, 1, 24, 23, 0, 0);
const FEB_2: Time = (2028, 2, 2, 0, 0, 0);

fn noon(year: u32, month: u8, day: u8) -> Time {
    (year, month, day, 12, 0, 0)
}

/// Every fee case by name, with the table *The end of each run* of §10.3.
pub fn fee_cases() -> Vec<(&'static str, Case, Vec<End>)> {
    let monthly = |months: &[u8]| -> Vec<Paid> { (0..).zip(months).map(|(n, &m)| (0, noon(2028, m, 20), n, 10_000)).collect() };
    let one = |cents, t| [(0, t, 0, cents)];
    let of_0 = |end| vec![(0, end)];
    let mut f15 = bought(60, 30_000);
    f15.purchases.push((0, JAN_1 + 2, 1, 600_000));
    let mut f16 = bought(60, 600_000).paying(&[(1, noon(2028, 1, 20), 0, 10_000)]);
    f16.purchases.push((1, JAN_1, 0, 600_000));
    let f7 = Case { purchases: vec![], ..bought(60, 0) }.paying(&one(10_000, (2028, 1, 1, 15, 15, 0)));
    let f18 = bought(60, 600_000).silent((2028, 1, 1, 23, 0, 0), (2028, 1, 15, 0, 0, 0)).silent((2028, 1, 31, 23, 0, 0), (2028, 2, 26, 0, 0, 0));
    vec![
        ("F0", bought(91, 600_000), of_0([1, 4_100, 611_200])),
        ("F2", bought(274, 600_000).paying(&monthly(&[2, 3, 4, 5, 6])), of_0([1, 4_100, 565_300])),
        ("F3", bought(274, 600_000).paying(&monthly(&[2, 3, 4, 5, 6, 7])), of_0([1, 4_100, 550_100])),
        ("F4", bought(60, 30_000), of_0([1, 2_825, 35_325])),
        ("F5", bought(60, 1_500), of_0([1, 2_500, 5_500])),
        ("F6", bought(60, 30_000).paying(&one(2_499, noon(2028, 1, 20))), of_0([1, 2_800, 32_801])),
        ("F7", f7, of_0([0, 0, -10_000])),
        ("F8", bought(60, 30_000).paying(&one(30_000, (2028, 1, 24, 23, 59, 59))), of_0([0, 0, 0])),
        ("F9", bought(60, 30_000).paying(&one(30_000, (2028, 1, 25, 0, 0, 1))), of_0([1, 2_500, 5_000])),
        ("F10 2027", Case { cycle_day: 5, ..bought(59, 600_000).starting(20_850) }, of_0([1, 4_100, 607_100])),
        ("F10 2028", Case { cycle_day: 5, ..bought(60, 600_000).starting(21_215) }, of_0([1, 4_100, 607_100])),
        ("F11", bought(123, 600_000).starting(OCT_1), of_0([1, 4_100, 615_300])),
        ("F12", bought(60, 600_000).silent(JAN_24_23, FEB_2), of_0([1, 4_100, 607_100])),
        ("F13", bought(60, 600_000).silent(JAN_24_23, FEB_2).paying(&one(6_000, noon(2028, 1, 26))), of_0([1, 3_000, 597_000])),
        ("F14", Case { fees: (0, 4_100), ..bought(60, 600_000) }, of_0([1, 0, 600_000])),
        ("F15", f15, of_0([1, 4_100, 636_600])),
        ("F16", f16, vec![(0, [1, 4_100, 607_100]), (1, [1, 3_000, 593_000])]),
        ("F17", bought(61, 600_000).silent(JAN_24_23, (2028, 3, 2, 0, 0, 0)), of_0([0, 0, 603_000])),
        ("F18", f18, of_0([0, 0, 600_000])),
        ("F19", Case { cycle_day: 28, ..bought(123, 600_000).starting(OCT_1) }, of_0([0, 0, 611_200])),
        ("F20", Case { fees: (3_000, 0), ..bought(274, 600_000) }, of_0([1, 0, 606_000])),
        (
            "F21",
            bought(123, 600_000).starting(OCT_1).paying(&[(0, noon(2028, 11, 20), 0, 10_000), (0, noon(2028, 12, 20), 1, 10_000)]),
            of_0([1, 4_100, 587_100]),
        ),
        ("F22", Case { fees: (4_100, 3_000), ..bought(60, 600_000) }, of_0([1, 3_000, 607_100])),
        ("F22, both amounts 0", Case { fees: (0, 0), ..bought(60, 600_000) }, of_0([1, 0, 600_000])),
    ]
}

/// The fee case of this name.
pub fn fee_case(name: &str) -> Case {
    fee_cases().into_iter().find(|c| c.0 == name).unwrap_or_else(|| panic!("no case {name}")).1
}

/// One case of §10.4.
pub struct Overtaken {
    pub name: &'static str,
    pub case: Case,
    /// For each payment whether it is taken, and `payments_owed` and `payment_next` after it.
    pub after: Vec<(bool, i64, i64)>,
    /// `payments_owed`, `payment_next`, `past_due`, `cycle_late_fee` and `posted_balance` at the end of the run.
    pub end: [i64; 5],
}

/// Every case of §10.4. A row of a case: time, number, cents, whether it is taken, `payments_owed`, `payment_next`.
pub fn overtaken_cases() -> Vec<Overtaken> {
    type Row = (Time, u16, i64, bool, i64, i64);
    let on = |d, h, m, s| (2028, 1, d, h, m, s);
    let at = |m| on(10, 12, m, 0);
    let made = |name, purchase, rows: &[Row], end| Overtaken {
        name,
        case: Case { before_checkpoint: true, ..bought(60, purchase) }.paying(&rows.iter().map(|r| (0, r.0, r.1, r.2)).collect::<Vec<_>>()),
        after: rows.iter().map(|r| (r.3, r.4, r.5)).collect(),
        end,
    };
    let t9 = |name, rows: &[Row]| made(name, 600_000, rows, [0, 3, 1, 3_000, 597_000]);
    vec![
        made("T1", 600_000, &[(at(10), 1, 1_000, true, 1, 2), (at(20), 0, 6_000, true, 0, 2)], [0, 2, 1, 3_000, 596_000]),
        made(
            "T2",
            600_000,
            &[(at(10), 6, 1_000, true, 31, 7), (at(20), 5, 2_000, true, 30, 7), (at(30), 1, 4_000, true, 14, 7), (at(40), 0, 8_000, false, 14, 7)],
            [14, 7, 1, 3_000, 596_000],
        ),
        made(
            "T3a",
            600_000,
            &[(at(10), 9, 1_000, true, 31, 10), (at(20), 15, 2_000, true, 31, 16), (at(30), 10, 4_000, true, 15, 16)],
            [15, 16, 1, 3_000, 596_000],
        ),
        made(
            "T3b",
            600_000,
            &[(at(10), 9, 1_000, true, 31, 10), (at(20), 16, 2_000, true, 31, 17), (at(30), 10, 4_000, false, 31, 17)],
            [31, 17, 1, 4_100, 604_100],
        ),
        made(
            "T4",
            600_000,
            &[
                (on(10, 12, 10, 0), 0, 1_000, true, 0, 1),
                (on(11, 12, 10, 0), 2, 1_000, true, 1, 3),
                (on(12, 12, 10, 0), 3, 1_000, true, 2, 4),
                (on(13, 12, 10, 0), 4, 1_000, true, 4, 5),
                (on(14, 12, 10, 0), 5, 1_000, true, 8, 6),
                (on(15, 12, 10, 0), 6, 1_000, true, 16, 7),
                (on(16, 12, 10, 0), 7, 1_000, true, 0, 8),
            ],
            [0, 8, 1, 3_000, 596_000],
        ),
        made(
            "T5",
            600_000,
            &[
                (at(10), 0, 1_000, true, 0, 1),
                (at(11), 2, 2_000, true, 1, 3),
                (at(12), 5, 4_000, true, 11, 6),
                (at(13), 1, 8_000, true, 3, 6),
                (at(14), 4, 16_000, true, 2, 6),
                (at(15), 3, 32_000, true, 0, 6),
            ],
            [0, 6, 1, 3_000, 540_000],
        ),
        made("T6a", 600_000, &[(at(10), 1, 1_000, true, 1, 2), (on(24, 23, 59, 59), 0, 6_000, true, 0, 2)], [0, 2, 1, 3_000, 596_000]),
        made("T6b", 600_000, &[(at(10), 1, 1_000, true, 1, 2), (on(25, 0, 0, 1), 0, 6_000, true, 0, 2)], [0, 2, 1, 4_100, 600_100]),
        made("T7", 600_000, &[(at(10), 1, 1_000, true, 1, 2), (on(11, 9, 10, 0), 0, 6_000, true, 0, 2)], [0, 2, 1, 3_000, 596_000]),
        made("T8", 600_000, &[(on(11, 0, 0, 0), 1, 1_000, true, 1, 2), (on(11, 0, 30, 0), 0, 6_000, true, 0, 2)], [0, 2, 1, 3_000, 596_000]),
        t9("T9a", &[(at(10), 2, 1_000, true, 3, 3), (at(20), 0, 2_000, true, 1, 3), (at(30), 1, 3_000, true, 0, 3)]),
        t9("T9b", &[(at(10), 2, 1_000, true, 3, 3), (at(20), 1, 3_000, true, 2, 3), (at(30), 0, 2_000, true, 0, 3)]),
        made(
            "T10",
            600_000,
            &[
                (at(10), 1, 1_000, true, 1, 2),
                (at(20), 0, 6_000, true, 0, 2),
                (at(30), 0, 6_000, false, 0, 2),
                (at(40), 0, 9_000, false, 0, 2),
                (at(50), 1, 1_000, false, 0, 2),
            ],
            [0, 2, 1, 3_000, 596_000],
        ),
        made(
            "T11",
            600_000,
            &[
                (at(10), 65_534, 1_000, true, 31, 65_535),
                (at(20), 65_533, 2_000, true, 30, 65_535),
                (at(30), 65_529, 4_000, true, 14, 65_535),
                (at(40), 65_528, 8_000, false, 14, 65_535),
            ],
            [14, 65_535, 1, 3_000, 596_000],
        ),
        made(
            "T12",
            30_000,
            &[(at(10), 5, 2_500, true, 31, 6), (at(20), 3, 1_000, true, 29, 6), (at(30), 4, 1_000, true, 28, 6)],
            [28, 6, 1, 2_500, 28_000],
        ),
        made(
            "T13",
            600_000,
            &[(at(10), 9, 1_000, true, 31, 10), (at(20), 2, 2_000, false, 31, 10), (at(30), 0, 4_000, false, 31, 10)],
            [31, 10, 1, 4_100, 606_100],
        ),
        made("T14", 600_000, &[(at(10), 3, 1_000, true, 7, 4), (at(20), 0, 6_000, true, 3, 4)], [3, 4, 1, 3_000, 596_000]),
    ]
}

/// The case of §10.4 with this name.
pub fn overtaken_case(name: &str) -> Case {
    overtaken_cases().into_iter().find(|c| c.name == name).unwrap_or_else(|| panic!("no case {name}")).case
}
