// lane: proof-compare
//! Payments at their edges (`proof-design.md` §9.3): streams written by hand, each with the values that must hold.
//! The pipeline and the oracle are each held to these values by themselves, and to each other.

use self::limit::LimitCase;
use self::worked::WorkedCase;
use super::{dead_letter_form, differing_field, egress_form, failure, first_difference, list, Comparison, PaymentModel, AGREES};
use crate::proof::args::EpochSelection;
use crate::proof::barriers::stopping_life;
use crate::proof::check::not_followed;
use crate::proof::compare_cmd::compare_dir;
use crate::proof::determinism::empty_dir;
use crate::proof::epochs::Epochs;
use crate::proof::image::{self, Image};
use crate::proof::pool::{guarded, run_cases};
use crate::proof::rundir::{image_path, life_time_limit, DIGEST};
use crate::proof::{fixtures, predict, ProofError, Suite, SuiteContext, SuiteReport};
use crate::run::files;
use crate::wire::record::{account_open, checkpoint, end_of_stream, limit_set, payment, reseal, tick, to_bytes};
use crate::wire::{self, response, Leg, PaymentPayload, RunConstants, RunParams, SlotKind, DAY_NS, SECOND_NS};
use crate::world::{manifest_for_edited, Derivation, HoldParams, LateFeeParams, Manifest, RecordCountChoice, RecordCounts, Rules, WorldCounts, WorldParams, GENERATOR_VERSION};
use nanocrick::abi::status;
use nanocrick::WireRecord;
use crate::proof::rundir::process::run_limited;
use nc_conformance::cell::{one_line, Finished};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

pub mod calendar;
pub mod expiries;
pub mod expiry;
pub mod limit;
pub mod limits;
pub mod stated;
pub mod worked;
#[cfg(test)]
mod tests;

/// A stream written by an attack, with the run parameters it is made for.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeStream {
    /// `A`.
    pub accounts: u32,
    /// `START_DAY`.
    pub start_day: u32,
    /// `DAYS`.
    pub days: u32,
    /// `N`.
    pub approvals: u32,
    /// `I`.
    pub issuers: u32,
    /// `R`.
    pub rules_version: u32,
    /// `LATE_FEE_FIRST` and `LATE_FEE_REPEAT`, which rules version 3 and higher have.
    pub late_fees: [u32; 2],
    /// `HOLD_DAYS`, which rules version 4 and higher have; 0 below.
    pub hold_days: u32,
    /// Seconds from one TICK to the next.
    pub period_s: u32,
    /// The records, control records included.
    pub records: Vec<WireRecord>,
}

impl EdgeStream {
    /// The same records in a run of another rules version.
    pub fn at_version(&self, rules_version: u32) -> EdgeStream {
        EdgeStream { rules_version, ..self.clone() }
    }
    /// The same records with these amounts of the late fee, in a run of rules version 3 where the version is lower.
    pub fn with_late_fees(&self, late_fees: [u32; 2]) -> EdgeStream {
        EdgeStream { rules_version: self.rules_version.max(3), late_fees, ..self.clone() }
    }
    /// The same records with this term of a hold, in days, in a run of rules version 4 where the version is lower.
    pub fn with_hold_days(&self, hold_days: u32) -> EdgeStream {
        EdgeStream { rules_version: self.rules_version.max(4), hold_days, ..self.clone() }
    }
    /// The run constants with this run tag.
    pub fn constants(&self, run_tag: u64) -> Result<RunConstants, ProofError> {
        let EdgeStream { accounts, start_day, days, approvals, issuers, rules_version, late_fees: [late_fee_first, late_fee_repeat], hold_days, .. } = *self;
        RunConstants::new(&RunParams { accounts, start_day, days, approvals, issuers, rules_version, late_fee_first, late_fee_repeat, hold_days, run_tag })
            .map_err(|e| ProofError::new(1, format!("the parameters of a stream of the attack: {e:?}")))
    }
    /// Writes the stream into `dir` and has the world leaf write its manifest, of kind `edited` with the counts of the file.
    // @spec NC-GYM-CARD-PROOF-1208, NC-GYM-CARD-PROOF-1281
    pub fn write(&self, dir: &Path, label: &str) -> Result<Manifest, ProofError> {
        let failed = |e: std::io::Error| ProofError::new(74, format!("{}: {e}", dir.display()));
        std::fs::create_dir_all(dir).map_err(failed)?;
        let bytes: Vec<u8> = self.records.iter().flat_map(to_bytes).copied().collect();
        std::fs::write(dir.join(files::INGRESS), bytes).map_err(failed)?;
        let late_fees = LateFeeParams { late_fee_first: self.late_fees[0], late_fee_repeat: self.late_fees[1] };
        // The share belongs to a generator, and none made this stream.
        let holds = HoldParams { hold_days: self.hold_days, uncleared_permille: 0 };
        // One arm for each version and none for the rest: a version with parameters of its own must not get the default ones.
        let rules = match Rules::of(self.rules_version) {
            Rules::V1 => Rules::V1,
            Rules::V2(payments) => Rules::V2(payments),
            Rules::V3(payments, _) => Rules::V3(payments, late_fees),
            Rules::V4(payments, ..) => Rules::V4(payments, late_fees, holds),
            Rules::V5(payments, _, _, limits) => Rules::V5(payments, late_fees, holds, limits),
            Rules::Unknown(version) => Rules::Unknown(version),
        };
        let mut params = WorldParams {
            rules,
            accounts: self.accounts,
            start_date: self.start_day,
            end_date: self.start_day + self.days - 1,
            settlement_period_s: self.period_s,
            approvals_per_account: self.approvals,
            issuers: self.issuers,
            ..WorldParams::slice()
        };
        // The world leaf refuses a term below the longest delay of a clearing, and these records draw none.
        if let Some(holds) = params.rules.holds() {
            params.clearing_lag_weights.truncate(holds.hold_days as usize);
        }
        // No generator made the stream, so it is an edit of the empty one with these parameters.
        let base = Manifest {
            generator_version: GENERATOR_VERSION,
            statements_per_account: params.statements_per_account(),
            slot_count: params.slot_count(),
            params,
            records: RecordCounts::default(),
            world: WorldCounts::default(),
            ingress_bytes: 0,
            ingress_sha256: Sha256::digest([]).into(),
            derivation: Derivation::None,
        };
        Ok(manifest_for_edited(&base, dir, label, RecordCountChoice::File)?)
    }
}

/// A value `proof-design.md` §9.3 states: a field of a slot at a barrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stated {
    /// The epoch of the barrier. The one of 1 January is 1.
    pub epoch_id: u64,
    /// The slot.
    pub slot: u32,
    /// The field, as the slot layouts name it.
    pub field: &'static str,
    /// Its value.
    pub value: i64,
}

/// A payment case.
#[derive(Clone, Debug, PartialEq)]
pub struct PaymentCase {
    /// `P0` to `P21`.
    pub id: &'static str,
    /// The stream.
    pub stream: EdgeStream,
    /// What must hold.
    pub stated: Vec<Stated>,
    /// Egress records. No payment case has a dead letter.
    pub egress: u64,
}

/// The payment cases in the order of the table.
// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-608
pub fn payment_cases() -> Vec<PaymentCase> {
    let due = || Place::Tick(at(25, 0, 0));
    let due_stamp = at(24, 23, 30);
    let cut = at(33, 0, 0);
    let tenth = |number, amount| Paid::to_account_0(at(10, 9, 30), Place::Tick(at(10, 10, 0)), number, amount);
    let in_due_window = |amount| vec![Paid::to_account_0(due_stamp, due(), 0, amount)];
    let one = |stamp, place, amount| vec![Paid::to_account_0(stamp, place, 0, amount)];
    let case = |id, bought: Bought, paid: Vec<Paid>, stated: &[(u64, u32, &'static str, i64)]| PaymentCase {
        id,
        stream: example(&bought, &paid),
        stated: stated.iter().map(|&(epoch_id, slot, field, value)| Stated { epoch_id, slot, field, value }).collect(),
        egress: if bought.beyond_the_limit { 2 } else { 1 },
    };
    let usual = Bought::default;
    let single = |limit, amount| Bought { limit, amount, second: false, ..Bought::default() };
    let without = |ticks| Bought { without_ticks: Some(ticks), ..Bought::default() };
    let unmarked = [(25, LEDGER, "past_due", 0), (25, LEDGER, "cycle_payments", 2_500), (33, STATEMENT_1, "flags", 0)];
    vec![
        case("P0", usual(), vec![], &[
            (25, LEDGER, "past_due", 1),
            (33, STATEMENT_1, "flags", 1),
            (33, STATEMENT_1, "minimum_due", 2_500),
            (33, LEDGER, "past_due", 0),
        ]),
        case("P1", usual(), in_due_window(2_500), &unmarked),
        case("P2", usual(), one(due_stamp, Place::Checkpoint(at(25, 0, 0)), 2_500), &[
            (25, LEDGER, "past_due", 1),
            (25, LEDGER, "payments_window", 2_500),
            (25, LEDGER, "payment_next", 1),
            (25, LEDGER, "cycle_payments", 0),
            (26, LEDGER, "past_due", 1),
            (26, LEDGER, "cycle_payments", 2_500),
            (33, STATEMENT_1, "payments", 2_500),
            (33, STATEMENT_1, "new_balance", 27_500),
            (33, STATEMENT_1, "flags", 1),
        ]),
        case("P3", usual(), in_due_window(2_499), &[(25, LEDGER, "past_due", 1)]),
        case(
            "P4",
            usual(),
            vec![Paid::to_account_0(at(24, 11, 30), Place::Tick(at(24, 12, 0)), 0, 1_250), Paid::to_account_0(due_stamp, due(), 1, 1_250)],
            &[(25, LEDGER, "past_due", 0)],
        ),
        case("P5", usual(), one(at(25, 0, 30), due(), 2_500), &unmarked),
        case("P6", usual(), one(at(32, 23, 30), Place::Tick(cut), 2_500), &[
            (33, STATEMENT_1, "payments", 2_500),
            (33, STATEMENT_1, "new_balance", 27_500),
            (33, STATEMENT_1, "flags", 1),
            (33, LEDGER, "cycle_payments", 0),
        ]),
        case("P7", usual(), one(at(33, 0, 30), Place::Tick(at(33, 1, 0)), 2_500), &[
            (33, STATEMENT_1, "payments", 0),
            (33, STATEMENT_1, "new_balance", 30_000),
            (33, STATEMENT_1, "flags", 1),
            (34, LEDGER, "cycle_payments", 2_500),
        ]),
        case("P8", without(at(25, 0, 0)..=at(25, 23, 0)), one(at(25, 12, 0), Place::Tick(at(26, 0, 0)), 2_500), &[(26, LEDGER, "past_due", 0)]),
        case("P9", usual(), vec![tenth(0, 40_000)], &[
            (11, LEDGER, "posted_balance", -10_000),
            (11, AUTH, "open_to_buy", 60_000),
            (33, STATEMENT_1, "new_balance", -10_000),
            (33, STATEMENT_1, "minimum_due", 0),
            (56, LEDGER, "past_due", 0),
        ]),
        case("P10", usual(), vec![tenth(0, 2_500), tenth(0, 2_500), Paid { place: Place::Tick(at(11, 10, 0)), ..tenth(0, 2_500) }], &[
            (12, LEDGER, "cycle_payments", 2_500),
            (12, LEDGER, "payment_next", 1),
        ]),
        case("P11", usual(), vec![tenth(5, 2_500), tenth(3, 1_000), tenth(4, 1_000)], &[
            (11, LEDGER, "cycle_payments", 2_500),
            (11, LEDGER, "payment_next", 6),
        ]),
        case("P12", usual(), vec![tenth(65_534, 2_500), tenth(65_534, 1_000)], &[
            (11, LEDGER, "cycle_payments", 2_500),
            (11, LEDGER, "payment_next", 65_535),
        ]),
        case("P13", usual(), vec![Paid { slot: LEDGER + 1, account_slot: AUTH + 1, ..tenth(0, 1_000) }], &[
            (11, LEDGER + 1, "posted_balance", -1_000),
            (11, LEDGER + 1, "cycle_payments", 1_000),
        ]),
        case("P14", usual(), (0..43).map(|n| tenth(n, 99_999_999)).collect(), &[
            (11, LEDGER, "cycle_payments", 4_299_999_957),
            (11, LEDGER, "posted_balance", -4_299_969_957),
            (11, LEDGER, "payment_next", 43),
        ]),
        case("P15", single(500_000, 250_100), in_due_window(2_501), &[
            (2, STATEMENT_0, "new_balance", 250_100),
            (2, STATEMENT_0, "minimum_due", 2_501),
            (25, LEDGER, "past_due", 0),
        ]),
        case("P16", single(500_000, 250_100), in_due_window(2_500), &[(25, LEDGER, "past_due", 1)]),
        case("P17", single(50_000, 1_000), in_due_window(1_000), &[
            (2, STATEMENT_0, "new_balance", 1_000),
            (2, STATEMENT_0, "minimum_due", 1_000),
            (25, LEDGER, "past_due", 0),
        ]),
        case("P18", single(50_000, 1_000), in_due_window(999), &[(25, LEDGER, "past_due", 1)]),
        case("P19", Bought { beyond_the_limit: true, ..usual() }, vec![tenth(0, 40_000)], &[
            (12, 11, "response", i64::from(response::APPROVED)),
            (12, AUTH, "open_to_buy", 5_000),
        ]),
        case(
            "P20",
            usual(),
            vec![Paid { stamp: START_NS - DAY_NS, ..tenth(0, 1) }, Paid { stamp: START_NS + u64::from(DAYS) * DAY_NS - 1, ..tenth(1, 1) }],
            &[(11, LEDGER, "cycle_payments", 2), (11, LEDGER, "payment_next", 2)],
        ),
        case("P21", without(at(10, 1, 0)..=at(12, 0, 0)), one(at(11, 12, 0), Place::Checkpoint(at(12, 0, 0)), 2_500), &[
            (12, LEDGER, "payments_window", 2_500),
            (12, LEDGER, "payment_next", 1),
            (12, LEDGER, "cycle_payments", 0),
            (13, LEDGER, "cycle_payments", 2_500),
        ]),
    ]
}

/// A record with its place in the stream: directly before the TICK or the CHECKPOINT of an instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Tick(u64),
    Checkpoint(u64),
}

/// The records in their places among the TICKs, one each `period_s`, and the CHECKPOINTs, one at each 00:00, over the
/// whole range. The TICKs of `without_ticks` are left out. END_OF_STREAM ends the stream.
fn woven(start_day: u32, days: u32, period_s: u32, without_ticks: Option<&RangeInclusive<u64>>, placed: &[(Place, WireRecord)]) -> Vec<WireRecord> {
    let start = u64::from(start_day) * DAY_NS;
    let end = start + u64::from(days) * DAY_NS;
    let before = |place| placed.iter().filter(move |(p, _)| *p == place).map(|(_, record)| *record);
    let mut records = vec![];
    for (i, ns) in (start..=end).step_by((u64::from(period_s) * SECOND_NS) as usize).enumerate() {
        records.extend(before(Place::Tick(ns)));
        if without_ticks.is_none_or(|range| !range.contains(&ns)) {
            records.push(tick(i as u64 + 1, ns));
        }
        if ns % DAY_NS == 0 {
            records.extend(before(Place::Checkpoint(ns)));
            records.push(checkpoint((ns - start) / DAY_NS + 1, ns));
        }
    }
    records.push(end_of_stream(end));
    records
}

/// The worked example of `rules-design.md` §10.2: 60 days from 2028-01-01, two accounts, four approvals each.
const START_DAY: u32 = 21_184;
const START_NS: u64 = START_DAY as u64 * DAY_NS;
const DAYS: u32 = 60;
const AUTH: u32 = 1;
const LEDGER: u32 = 3;
const STATEMENT_0: u32 = 5;
const STATEMENT_1: u32 = 6;
const FIRST_APPROVAL: u32 = 9;

/// An instant of the example. 1 January is day 1, 1 February day 32.
const fn at(day: u64, hour: u64, minute: u64) -> u64 {
    START_NS + (day - 1) * DAY_NS + (hour * 60 + minute) * 60 * SECOND_NS
}

/// What a case changes in the example apart from its payments.
struct Bought {
    limit: i64,
    /// The first request and its clearing.
    amount: i64,
    /// The second request, which is declined.
    second: bool,
    /// The request of P19 on 11 January.
    beyond_the_limit: bool,
    without_ticks: Option<RangeInclusive<u64>>,
}

impl Default for Bought {
    fn default() -> Bought {
        Bought { limit: 50_000, amount: 30_000, second: true, beyond_the_limit: false, without_ticks: None }
    }
}

/// A payment and its place.
#[derive(Clone, Copy)]
struct Paid {
    stamp: u64,
    place: Place,
    slot: u32,
    account_slot: u32,
    number: u16,
    amount: i64,
}

impl Paid {
    fn to_account_0(stamp: u64, place: Place, number: u16, amount: i64) -> Paid {
        Paid { stamp, place, slot: LEDGER, account_slot: AUTH, number, amount }
    }
    fn record(&self) -> WireRecord {
        // §10.2 leaves message numbers open and no rule reads them. One for all makes a repeated payment the same record.
        payment(9, self.stamp, self.slot, self.account_slot, self.number, self.amount)
    }
}

/// The stream of the example with these purchases and payments.
fn example(bought: &Bought, paid: &[Paid]) -> EdgeStream {
    let leg = |sequence_id, timestamp_ns, approval_slot, amount| Leg {
        sequence_id,
        timestamp_ns,
        amount,
        account_slot: AUTH,
        approval_slot,
        merchant: 77,
        mcc: 5411,
        issuer: 1,
    };
    let request = |leg: Leg, tick| [(Place::Tick(tick), leg.auth_decide()), (Place::Tick(tick), leg.auth_record())];
    let first = leg(2, at(1, 9, 30), FIRST_APPROVAL, bought.amount);
    let mut placed = vec![(Place::Tick(START_NS), account_open(1, START_NS - 3_600 * SECOND_NS, AUTH, bought.limit, 1))];
    placed.extend(request(first, at(1, 10, 0)));
    if bought.second {
        placed.extend(request(leg(3, at(1, 9, 40), FIRST_APPROVAL + 1, 25_000), at(1, 10, 0)));
    }
    placed.push((Place::Tick(at(1, 16, 0)), Leg { sequence_id: 4, timestamp_ns: at(1, 15, 15), ..first }.clearing()));
    if bought.beyond_the_limit {
        placed.extend(request(leg(5, at(11, 9, 30), FIRST_APPROVAL + 2, 55_000), at(11, 10, 0)));
    }
    placed.extend(paid.iter().map(|p| (p.place, p.record())));
    EdgeStream {
        accounts: 2,
        start_day: START_DAY,
        days: DAYS,
        approvals: 4,
        issuers: 4,
        rules_version: 2,
        late_fees: [0, 0],
        hold_days: 0,
        period_s: 3_600,
        records: woven(START_DAY, DAYS, 3_600, bought.without_ticks.as_ref(), &placed),
    }
}

/// The stream of a payment case.
fn stream_of(id: &str) -> EdgeStream {
    payment_cases().into_iter().find(|c| c.id == id).expect("a payment case").stream
}

/// A case with one record that must be rejected.
#[derive(Clone, Debug, PartialEq)]
pub struct RejectedCase {
    /// Names the change, for example `P1-number-65535`.
    pub id: &'static str,
    /// The stream.
    pub stream: EdgeStream,
    /// The same stream without the rejected record.
    pub without: EdgeStream,
}

/// The rejected cases in the order of the list, and then P1 at rules version 1.
// @spec NC-GYM-CARD-PROOF-607
pub fn rejected_cases() -> Vec<RejectedCase> {
    let (p0, p1) = (stream_of("P0"), stream_of("P1"));
    let added = payment(10, at(10, 9, 30), LEDGER, AUTH, 1, 2_500);
    let window = p1.records.iter().position(|r| (r.status_flag, r.timestamp_ns) == (status::TICK, at(10, 10, 0))).expect("an hourly TICK");
    let case = |id, change: &dyn Fn(&mut WireRecord)| {
        let mut record = added;
        change(&mut record);
        let mut stream = p1.clone();
        stream.records.insert(window, record);
        RejectedCase { id, stream, without: p1.clone() }
    };
    // Every changed record but the last gets the CRC of its new bytes.
    let sealed = |id, change: fn(&mut WireRecord)| {
        case(id, &|record| {
            change(record);
            reseal(record);
        })
    };
    vec![
        sealed("P1-number-65535", |r| PaymentPayload(&mut r.payload).set_payment_number(65_535)),
        sealed("P1-account-slot-2", |r| PaymentPayload(&mut r.payload).set_account_slot(2)),
        sealed("P1-domain-1", |r| r.domain_id = 1),
        sealed("P1-statement-slot", |r| {
            r.domain_id = 5;
            PaymentPayload(&mut r.payload).set_account_slot(3);
        }),
        sealed("P1-auth-slot", |r| {
            r.domain_id = 2;
            PaymentPayload(&mut r.payload).set_account_slot(0);
        }),
        // The payload begins at record byte 64.
        sealed("P1-byte-70", |r| r.payload[70 - 64] = 1),
        sealed("P1-byte-127", |r| r.payload[127 - 64] = 1),
        sealed("P1-amount-0", |r| r.primary_value = 0),
        sealed("P1-amount-minus-1", |r| r.primary_value = -1),
        sealed("P1-amount-100000000", |r| r.primary_value = 100_000_000),
        sealed("P1-secondary-1", |r| r.secondary_value = 1),
        sealed("P1-before-the-opening-day", |r| r.timestamp_ns = START_NS - DAY_NS - 1),
        sealed("P1-at-the-end", |r| r.timestamp_ns = START_NS + u64::from(DAYS) * DAY_NS),
        case("P1-without-crc", &|r| {
            r.record_flags = 0;
            r.record_crc32 = 0;
        }),
        RejectedCase { id: "P1-at-version-1", stream: p1.at_version(1), without: p0.at_version(1) },
    ]
}

/// What one program made of a stream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outputs {
    /// The slots at each barrier, by epoch.
    pub tables: BTreeMap<u64, Vec<u8>>,
    /// The egress file.
    pub egress: Vec<u8>,
    /// The DLQ file.
    pub dlq: Vec<u8>,
}

/// What a model makes of a stream.
pub fn outputs_of(model: &mut dyn PaymentModel, records: &[WireRecord]) -> Outputs {
    let mut outputs = Outputs::default();
    for record in records {
        let bytes = to_bytes(record);
        let outcome = model.push(bytes);
        if outcome.egress {
            outputs.egress.extend(egress_form(model, bytes));
        }
        if let Some(dead) = outcome.dead_letter {
            outputs.dlq.extend(dead_letter_form(bytes, dead));
        }
        if outcome.checkpoint {
            outputs.tables.insert(record.sequence_id, model.slots());
        }
    }
    outputs
}

/// Where the outputs of one program are not what the case states, one line each; `program` begins the line.
// @spec NC-GYM-CARD-PROOF-608
pub fn stated_failures(case: &PaymentCase, program: &str, outputs: &Outputs) -> Vec<String> {
    let mut failures = vec![];
    let version = case.stream.rules_version;
    let constants = case.stream.constants(1).expect("the parameters of the worked example");
    for &Stated { epoch_id, slot, field, value } in &case.stated {
        let place = format!("{program}: epoch {epoch_id}, slot {slot}, {field}: required {value}");
        let found = outputs.tables.get(&epoch_id).and_then(|table| slot_of(table, slot));
        let kind = constants.locate(slot).expect("a slot of the example").kind();
        let field = wire::field(kind, field, version).expect("a field of the slot");
        match found {
            Some(bytes) if field.read(bytes) == i128::from(value) => {}
            Some(bytes) => failures.push(format!("{place}, found {}", field.read(bytes))),
            None => failures.push(format!("{place}, found no table of this barrier")),
        }
    }
    for (name, required, sink) in [("egress", case.egress, &outputs.egress), ("dead letters", 0, &outputs.dlq)] {
        if sink.len() as u64 != required * 128 {
            failures.push(format!("{program}: {name}: required {required} records, found {} bytes", sink.len()));
        }
    }
    failures
}

fn slot_of(table: &[u8], slot: u32) -> Option<&[u8; 64]> {
    table.as_chunks::<64>().0.get(slot as usize)
}

/// Where the outputs of one program are not those of a stream with one rejected record: one dead letter with
/// reason 11 and operator index 0, and else the egress and the slots of the stream without it.
// @spec NC-GYM-CARD-PROOF-609, NC-GYM-CARD-PROOF-610
pub fn rejected_failures(program: &str, constants: &RunConstants, outputs: &Outputs, without: &Outputs) -> Vec<String> {
    let mut failures = vec![];
    match outputs.dlq.as_chunks::<128>() {
        ([letter], []) if letter[45] == 0 && letter[46..48] == 11u16.to_le_bytes() => {}
        ([letter], []) => {
            let reason = u16::from_le_bytes([letter[46], letter[47]]);
            failures.push(format!("{program}: the dead letter: required reason 11 of operator 0, found reason {reason} of operator {}", letter[45]));
        }
        _ => failures.push(format!("{program}: dead letters: required one record, found {} bytes", outputs.dlq.len())),
    }
    // The dead letter is judged above; what else the runs left must be equal.
    let [a, b] = [outputs, without].map(|o| Outputs { dlq: vec![], ..o.clone() });
    let difference = difference_but_for(constants, &a, &b, 0, &[RUN_TAG]);
    failures.extend(difference.map(|d| format!("{program}: against the stream without the rejected record: {d}")));
    failures
}

/// The tag comes from the manifest, so two streams have two.
const RUN_TAG: (SlotKind, &str) = (SlotKind::World, "run_tag");

/// What the rules version changes in a run without payments.
const MINIMUM_AND_MARKS: [(SlotKind, &str); 3] = [(SlotKind::Statement, "flags"), (SlotKind::Statement, "minimum_due"), (SlotKind::Ledger, "past_due")];

/// The first difference between the outputs of two runs from the barrier `from` on, the sinks included. The
/// named fields may differ.
// @spec NC-GYM-CARD-PROOF-610, NC-GYM-CARD-PROOF-616, NC-GYM-CARD-PROOF-650
pub fn difference_but_for(constants: &RunConstants, a: &Outputs, b: &Outputs, from: u64, but: &[(SlotKind, &str)]) -> Option<String> {
    let epochs: BTreeSet<u64> = a.tables.keys().chain(b.tables.keys()).copied().filter(|epoch| *epoch >= from).collect();
    for epoch in epochs {
        let (Some(a), Some(b)) = (a.tables.get(&epoch), b.tables.get(&epoch)) else {
            return Some(format!("epoch {epoch}: only one of the two has this barrier"));
        };
        if let Some(difference) = table_difference(constants, a, b, but) {
            return Some(format!("epoch {epoch}, {difference}"));
        }
    }
    for (name, a, b) in [("egress", &a.egress, &b.egress), ("dead letters", &a.dlq, &b.dlq)] {
        if a != b {
            let byte = first_difference(a, b).unwrap_or(a.len().min(b.len()));
            return Some(format!("{name}: {} and {} bytes, the first difference in record {}", a.len(), b.len(), byte / 128));
        }
    }
    None
}

/// The first byte outside the named fields in which two tables differ, by slot and field.
fn table_difference(constants: &RunConstants, a: &[u8], b: &[u8], but: &[(SlotKind, &str)]) -> Option<String> {
    let size = constants.slot_count() as usize * 64;
    if (a.len(), b.len()) != (size, size) {
        return Some(format!("tables of {} and {} bytes, not of {size}", a.len(), b.len()));
    }
    let slots = a.as_chunks::<64>().0.iter().zip(b.as_chunks::<64>().0);
    for (slot, (a, b)) in slots.enumerate().filter(|(_, (a, b))| a != b) {
        let kind = constants.locate(slot as u32).expect("a slot of the table").kind();
        // Each version keeps the fields of the one before, and runs of version 1 are compared with runs of version 2.
        let version = constants.rules_version().max(2);
        let may_differ = |byte: usize| but.iter().any(|(k, name)| *k == kind && wire::field(kind, name, version).expect("a field of the slot").range().contains(&byte));
        if let Some(byte) = (0..64).find(|&byte| a[byte] != b[byte] && !may_differ(byte)) {
            let name = differing_field(kind, byte, version, a, b).map_or("reserved", |field| field.name);
            return Some(format!("slot {slot}, {}, byte {byte} ({name}): {} and {}", kind.name(), a[byte], b[byte]));
        }
    }
    None
}

/// The first difference in outcome or slots between two models of rules versions 1 and 2 over the same records,
/// which hold no payment, but for the minimum and the marks.
// @spec NC-GYM-CARD-PROOF-649
pub fn version_difference(constants: &RunConstants, records: &[WireRecord], one: &mut dyn PaymentModel, two: &mut dyn PaymentModel) -> Option<String> {
    for (i, record) in records.iter().enumerate() {
        let (a, b) = (one.push(to_bytes(record)), two.push(to_bytes(record)));
        if a != b {
            return Some(format!("record {i}: {a:?} at rules version 1 and {b:?} at 2"));
        }
        if a.checkpoint {
            if let Some(difference) = table_difference(constants, &one.slots(), &two.slots(), &MINIMUM_AND_MARKS) {
                return Some(format!("epoch {}, {difference}", record.sequence_id));
            }
        }
    }
    None
}

/// What the pipeline made of a stream.
#[derive(Clone, Debug)]
pub struct Ran {
    /// The sinks, and the slots of every kept image.
    pub outputs: Outputs,
    /// The run against the oracle, at every barrier.
    pub comparison: Comparison,
    /// What the invariant checker reported at the barriers.
    pub violations: Vec<String>,
    /// At how many barriers the invariant checker judged the image; 0 where it does not follow the rules version.
    pub checked: usize,
    /// What `card-year report statements` prints over the run, from rules version 3 on: no line of an earlier version is stated.
    pub statements: String,
    /// The digest the run printed.
    pub digest: String,
}

/// What a run made of a stream after a life that stopped at a barrier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resumed {
    /// The sinks, and the slots of the image the stopping life left and of every barrier after it.
    pub outputs: Outputs,
    /// The digest the last run printed.
    pub digest: String,
}

/// The two programs that are held to the cases; a seam, so that a test can damage what one of them returns.
///
/// The name of a run is the id of its case. A case of two runs adds to it the rules version, as in
/// `P0-versions-2`, or the payment case, as in `P1-and-P2-P2`.
pub trait Programs: Sync {
    /// `card-year run` over the stream, every image kept and the invariants checked at every barrier where the checker
    /// follows the rules version; from rules version 3 on then `card-year report statements`.
    fn pipeline(&self, name: &str, stream: &EdgeStream) -> Result<Ran, ProofError>;
    /// `card-year life --stop-at-epoch`, then `card-year run`: the sinks and the slots of the last barrier.
    fn stopped(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Outputs, ProofError>;
    /// `card-year life --stop-at-epoch`, then `card-year run` with every image kept.
    fn resumed(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Resumed, ProofError>;
    /// The oracle, with the run tag 1.
    fn oracle(&self, stream: &EdgeStream) -> Result<Outputs, ProofError>;
    /// The oracle, with this run tag.
    fn oracle_with_tag(&self, stream: &EdgeStream, run_tag: u64) -> Result<Outputs, ProofError>;
    /// A fresh model of the oracle for the stream, with the run tag 1.
    fn model(&self, stream: &EdgeStream) -> Result<Box<dyn PaymentModel>, ProofError>;
}

/// The program a user runs, and the oracle.
pub struct CardYear {
    /// The `card-year` binary.
    pub binary: PathBuf,
    /// The directory below which each stream gets its own.
    pub scratch: PathBuf,
}

impl CardYear {
    /// The stream in an empty directory of its own. The run tag follows from the label, so it is the name of the run
    /// and never the directory: a stopped run then has the tag of the uninterrupted one.
    fn prepared(&self, dir: &str, name: &str, stream: &EdgeStream) -> Result<PathBuf, ProofError> {
        let dir = empty_dir(&self.scratch, &format!("edge-{dir}"))?;
        stream.write(&dir, &name.to_ascii_lowercase())?;
        Ok(dir)
    }
    /// Starts a command and waits for it.
    fn command(&self, command: &mut Command) -> Result<Finished, ProofError> {
        run_limited(command, Some(life_time_limit(None)?)).map_err(|why| ProofError::new(74, format!("{command:?}: {why}")))
    }
    /// The stream run by a life that stops at a barrier and then by `card-year run`: the directory, and the slots of the
    /// image between the two.
    fn finished_after_stop(&self, dir: &str, name: &str, stream: &EdgeStream, epoch_id: u64, further: &[&str]) -> Result<(PathBuf, Vec<u8>), ProofError> {
        let dir = self.prepared(dir, name, stream)?;
        let ended = self.command(&mut stopping_life(&dir, epoch_id).command(&self.binary))?;
        if ended.status.code() != Some(0) {
            return Err(ended_wrong("card-year life --stop-at-epoch", &dir, &ended));
        }
        let left = image::newest(&dir)?.map(|(_, image)| image);
        let held = left.as_ref().map(|image| image.header.epoch_id);
        let Some(left) = left.filter(|_| held == Some(epoch_id)) else {
            return Err(ProofError::new(1, format!("{}: the stopping life was to end at epoch {epoch_id}, it left {held:?}", dir.display())));
        };
        // Without `--check-invariants`: a resumed process can check only the epochs it commits itself, and ends with 2
        // because the life before it committed the others.
        let ended = self.run(&dir, further)?;
        if ended.status.code() != Some(0) {
            return Err(ended_wrong("card-year run after the stopping life", &dir, &ended));
        }
        // A run that starts over ends with the same sinks and slots. Where the last life began is in `epochs.tsv`.
        let barrier = stream.records.iter().position(|r| (r.status_flag, r.sequence_id) == (status::CHECKPOINT, epoch_id));
        let required = barrier.map(|position| (epoch_id, position as u64 + 1));
        let began = Epochs::read(&dir)?.lives.last().map(|life| (life.epoch_id, life.ingress));
        if began.is_none() || began != required {
            let what = format!("the second run was to begin at epoch {epoch_id}, (epoch, record) {required:?}, and began at {began:?}");
            return Err(ProofError::new(1, format!("{}: {what}", dir.display())));
        }
        Ok((dir, left.slots))
    }
    /// `card-year run` over the directory.
    fn run(&self, dir: &Path, further: &[&str]) -> Result<Finished, ProofError> {
        self.command(Command::new(&self.binary).arg("run").arg("--dir").arg(dir).args(further))
    }
    /// The text of `card-year report statements` over the directory.
    fn statements(&self, dir: &Path) -> Result<String, ProofError> {
        let ended = self.command(Command::new(&self.binary).args(["report", "statements"]).arg(dir))?;
        if ended.status.code() != Some(0) {
            return Err(ended_wrong("card-year report statements", dir, &ended));
        }
        Ok(String::from_utf8_lossy(&ended.stdout).into_owned())
    }
}

/// The error of a command that did not end as it has to.
fn ended_wrong(what: &str, dir: &Path, ended: &Finished) -> ProofError {
    ProofError::new(1, format!("{what} of {} ended with {:?}: {}", dir.display(), ended.status.code(), one_line(&ended.stderr)))
}

/// The violation in a line of stderr. `card-year` writes `failed: ` before every failed check, and a violated one of V1 to
/// V30 is `V`, its number and the place, one of VL1 to VL5 `VL`, its number and the place. `INV-029` is not read: a run that
/// breaks it ended wrong, and the error holds the line.
fn violation(line: &str) -> Option<&str> {
    let text = line.strip_prefix("failed: ")?;
    let (name, _) = text.split_once(':')?;
    let number = name.strip_prefix("VL").or_else(|| name.strip_prefix('V'))?;
    (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then_some(text)
}

/// At how many epochs a run checked the invariants, from its line `checked`.
fn epochs_checked(stdout: &[u8]) -> usize {
    let text = String::from_utf8_lossy(stdout);
    let line = text.lines().find_map(|line| line.strip_prefix("checked "));
    line.and_then(|line| line.split_whitespace().next()?.parse().ok()).unwrap_or(0)
}

/// The sinks of a run directory, without tables.
fn sinks_of(dir: &Path) -> Result<Outputs, ProofError> {
    let read = |name| fixtures::read(&dir.join(name));
    Ok(Outputs { tables: BTreeMap::new(), egress: read(files::EGRESS)?, dlq: read(files::DLQ)? })
}

/// The slots of the kept image of each committed epoch from `from` on. The run was told to keep every image, so one that
/// is not there or not valid is no smaller result.
fn kept_tables(dir: &Path, from: u64) -> Result<BTreeMap<u64, Vec<u8>>, ProofError> {
    let mut tables = BTreeMap::new();
    for line in Epochs::read(dir)?.epochs.into_iter().filter(|line| line.epoch_id >= from) {
        let path = image_path(dir, line.epoch_id);
        let lost = |why: &str| ProofError::new(1, format!("the image of epoch {}, {}: {why}", line.epoch_id, path.display()));
        let image = Image::read(&path)?.ok_or_else(|| lost("no such file"))?.map_err(|why| lost(&why))?;
        tables.insert(line.epoch_id, image.slots);
    }
    Ok(tables)
}

/// The digest in the text a finished run leaves in its directory.
fn digest_of(dir: &Path) -> Result<String, ProofError> {
    let path = dir.join(DIGEST);
    let text = String::from_utf8_lossy(&fixtures::read(&path)?).into_owned();
    let digest = text.lines().find_map(|line| line.strip_prefix("digest")).map(str::trim);
    digest.filter(|d| !d.is_empty()).map(str::to_owned).ok_or_else(|| ProofError::new(1, format!("{} has no digest", path.display())))
}

impl Programs for CardYear {
    // @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-662, NC-GYM-CARD-PROOF-1073, NC-GYM-CARD-PROOF-1074, NC-GYM-CARD-PROOF-1179, NC-GYM-CARD-PROOF-1183
    fn pipeline(&self, name: &str, stream: &EdgeStream) -> Result<Ran, ProofError> {
        let dir = self.prepared(name, name, stream)?;
        // Asked for invariants it does not follow, the checker evaluates none and the run ends with 2.
        let checks: &[&str] = if not_followed(stream.rules_version).is_none() { &["--check-invariants"] } else { &[] };
        let ended = self.run(&dir, &[&["--keep-images", "all"], checks].concat())?;
        let violations: Vec<String> = ended.stderr.lines().filter_map(violation).map(str::to_owned).collect();
        // A violated invariant is a finding of the case; any other failure is no run.
        let failed = ended.stderr.lines().filter(|line| line.starts_with("failed: ")).count();
        let code = ended.status.code();
        if code != Some(0) && (code != Some(1) || violations.is_empty() || violations.len() != failed) {
            return Err(ended_wrong("card-year run", &dir, &ended));
        }
        let outputs = Outputs { tables: kept_tables(&dir, 0)?, ..sinks_of(&dir)? };
        let statements = if stream.rules_version >= 3 { self.statements(&dir)? } else { String::new() };
        Ok(Ran { outputs, comparison: compare_dir(&dir, &EpochSelection::All)?, violations, checked: epochs_checked(&ended.stdout), statements, digest: digest_of(&dir)? })
    }
    // @spec NC-GYM-CARD-PROOF-611
    fn stopped(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Outputs, ProofError> {
        let (dir, _) = self.finished_after_stop(&format!("{name}-stopped"), name, stream, epoch_id, &[])?;
        let mut outputs = sinks_of(&dir)?;
        outputs.tables.extend(image::newest(&dir)?.map(|(_, image)| (image.header.epoch_id, image.slots)));
        Ok(outputs)
    }
    // @spec NC-GYM-CARD-PROOF-1184, NC-GYM-CARD-PROOF-1213
    fn resumed(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Resumed, ProofError> {
        // A run ends with 2 when an image it is asked for is of an epoch that an earlier life committed.
        let later: Vec<String> = stream.records.iter().filter(|r| r.status_flag == status::CHECKPOINT && r.sequence_id > epoch_id).map(|r| r.sequence_id.to_string()).collect();
        let (dir, left) = self.finished_after_stop(&format!("{name}-resumed"), name, stream, epoch_id, &["--keep-images", &later.join(",")])?;
        let mut outputs = Outputs { tables: kept_tables(&dir, epoch_id + 1)?, ..sinks_of(&dir)? };
        outputs.tables.insert(epoch_id, left);
        Ok(Resumed { outputs, digest: digest_of(&dir)? })
    }
    fn oracle(&self, stream: &EdgeStream) -> Result<Outputs, ProofError> {
        self.oracle_with_tag(stream, 1)
    }
    fn oracle_with_tag(&self, stream: &EdgeStream, run_tag: u64) -> Result<Outputs, ProofError> {
        Ok(outputs_of(&mut model_with_tag(stream, run_tag)?, &stream.records))
    }
    fn model(&self, stream: &EdgeStream) -> Result<Box<dyn PaymentModel>, ProofError> {
        Ok(Box::new(model_with_tag(stream, 1)?))
    }
}

/// A fresh model of the oracle for the stream.
fn model_with_tag(stream: &EdgeStream, run_tag: u64) -> Result<nc_gym_card_oracle::Model, ProofError> {
    let params = predict::oracle_params(stream.constants(run_tag)?.params());
    nc_gym_card_oracle::Model::new(&params).map_err(|e| ProofError::new(1, format!("the oracle refuses the parameters: {e}")))
}

/// The epoch of 2028-01-25T00:00Z, at which each payment case is stopped once.
pub const STOPPED_AT: u64 = 25;

/// The epoch of 2028-01-11T00:00Z, at which each case of overtaken payments is stopped once.
pub const STOPPED_AMONG_OVERTAKEN: u64 = 11;

/// The barrier at which an expiry case is stopped once: its fifth, and of the three of L30 the second. For L26 this is the
/// stop that the example describes.
// @spec NC-GYM-CARD-PROOF-1213
fn stopped_before_expiry(id: &str) -> u64 {
    if id == "L30" { 2 } else { 5 }
}

/// The assertions about the cases.
pub mod assertion {
    /// PROOF-608, the pipeline.
    pub const PIPELINE: &str = "the pipeline gives the values stated for the payment case";
    /// PROOF-608, the oracle.
    pub const ORACLE: &str = "the oracle gives the values stated for the payment case";
    /// PROOF-611.
    pub const STOPPED: &str = "a run stopped at the epoch of the due test ends as the uninterrupted one";
    /// PROOF-662.
    pub const INVARIANTS: &str = "the invariant checker reports no violation at any barrier of a payment case";
    /// PROOF-609, PROOF-610.
    pub const REJECTED: &str = "a rejected payment ends in the dead letters and changes no slot";
    /// PROOF-613, PROOF-614.
    pub const MARKS: &str = "the accounts of the calendar are marked past due exactly for the due days they miss";
    /// PROOF-616, PROOF-649.
    pub const VERSIONS: &str = "a stream without payments runs alike under the rules versions 1 and 2";
    /// PROOF-650.
    pub const SIDES: &str = "the side of the TICK a payment stands on changes nothing but the mark";
    /// PROOF-1070, the pipeline.
    pub const FEE_PIPELINE: &str = "the pipeline gives the values stated for the fee case";
    /// PROOF-1070, the oracle.
    pub const FEE_ORACLE: &str = "the oracle gives the values stated for the fee case";
    /// PROOF-1069.
    pub const FEE_STREAMS: &str = "28 fee streams ran through the pipeline and through the oracle";
    /// PROOF-1078, PROOF-1079.
    pub const CALENDAR_FEES: &str = "the accounts of the calendar are charged exactly for the due days they miss";
    /// PROOF-1081.
    pub const VERSIONS_2_AND_3: &str = "a stream with nothing to charge runs alike under the rules versions 2 and 3";
    /// PROOF-1073.
    pub const FEE_INVARIANTS: &str = "the invariant checker reports no violation at any barrier of a fee case";
    /// PROOF-1074.
    pub const YEAR_TOTALS: &str = "the report prints the year-to-date totals of late fees stated for the fee case";
    /// PROOF-1179.
    pub const FEE_LINES: &str = "the report prints the lines written out for the fee case";
    /// PROOF-1183.
    pub const OVERTAKEN_INVARIANTS: &str = "the invariant checker reports no violation at any barrier of a case of overtaken payments";
    /// PROOF-1181, the pipeline.
    pub const OVERTAKEN_PIPELINE: &str = "the pipeline gives the values stated for the case of overtaken payments";
    /// PROOF-1181, the oracle.
    pub const OVERTAKEN_ORACLE: &str = "the oracle gives the values stated for the case of overtaken payments";
    /// PROOF-1180.
    pub const OVERTAKEN_STREAMS: &str = "17 streams of overtaken payments ran through the pipeline and through the oracle";
    /// PROOF-1184.
    pub const RESUMED: &str = "a run stopped among the overtaken payments goes on as the uninterrupted one";
    /// PROOF-1185.
    pub const SAVEPOINT: &str = "the savepoint between the payments of T8 holds the sum and the owed number";
    /// PROOF-1207.
    pub const EXPIRY_STREAMS: &str = "33 expiry streams ran through the pipeline and through the oracle";
    /// PROOF-1209.
    pub const EXPIRY_PIPELINE: &str = "the pipeline gives the values stated for the expiry case";
    /// PROOF-1210.
    pub const EXPIRY_ORACLE: &str = "the oracle gives the values stated for the expiry case";
    /// PROOF-1204.
    pub const EXPIRY_INVARIANTS: &str = "the invariant checker reports no violation at any barrier of an expiry case";
    /// PROOF-1213.
    pub const EXPIRY_RESUMED: &str = "a run stopped before the expiry goes on as the uninterrupted one";
    /// PROOF-1214.
    pub const VERSIONS_3_AND_4: &str = "a stream in which nothing expires runs alike under the rules versions 3 and 4";
    /// PROOF-1281.
    pub const LIMIT_STREAMS: &str = "42 limit streams ran through the pipeline and through the oracle";
    /// PROOF-1284.
    pub const LIMIT_PIPELINE: &str = "the pipeline gives the values and the numbers of records stated for the limit case";
    /// PROOF-1285.
    pub const LIMIT_ORACLE: &str = "the oracle gives the values and the numbers of records stated for the limit case";
    /// PROOF-1283.
    pub const LIMIT_INVARIANTS: &str = "the invariant checker reports no violation at any barrier of a limit case";
    /// PROOF-1286, the pipeline.
    pub const TABLES_PIPELINE: &str = "the tables of the pipeline have the SHA-256 stated for the limit case";
    /// PROOF-1286, the oracle.
    pub const TABLES_ORACLE: &str = "the tables of the oracle have the SHA-256 stated for the limit case";
    /// PROOF-1289.
    pub const VERSIONS_4_AND_5: &str = "a stream without a limit runs alike under the rules versions 4 and 5";
}

/// A case of this module.
enum EdgeCase {
    Payment(PaymentCase),
    Rejected(RejectedCase),
    Calendar,
    /// The records of `golden` or of P0 at the rules versions 1 and 2.
    Versions(&'static str),
    /// P1 against P2.
    Sides,
    /// A late fee example of `rules-design.md` §10.3 or a wide case.
    Fee(WorkedCase),
    /// The records of `calendar` at rules version 3 with the default amounts.
    CalendarFees,
    /// The records of F8, or of P0 without fees, at the rules versions 2 and 3.
    WithoutCharge(&'static str),
    /// A case of overtaken payments of `rules-design.md` §10.4.
    Overtaken(WorkedCase),
    /// An example of `approval-life-examples.md`.
    Expiry(WorkedCase),
    /// The records of L1 or of F0 at the rules versions 3 and 4, with a term that outlasts the run.
    WithoutExpiry(&'static str),
    /// An example of `mid-year-rule-examples.md`.
    Limit(LimitCase),
    /// The records of `expiry` or of L1 at the rules versions 4 and 5, with the same term.
    WithoutLimit(&'static str),
}

/// The fee streams the suite has to run, the streams of overtaken payments, the expiry streams and the limit streams.
const FEE_STREAMS: usize = 28;
const OVERTAKEN_STREAMS: usize = 17;
const EXPIRY_STREAMS: usize = 33;
const LIMIT_STREAMS: usize = 42;

/// `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` by default.
const DEFAULT_LATE_FEES: [u32; 2] = [3_000, 4_100];

const GOLDEN_VERSIONS: &str = "golden-versions";
const P0_VERSIONS: &str = "P0-versions";
const F8_WITHOUT_CHARGE: &str = "F8-versions-2-3";
const P0_WITHOUT_CHARGE: &str = "P0-versions-2-3";
const L1_WITHOUT_EXPIRY: &str = "L1-versions-3-4";
const F0_WITHOUT_EXPIRY: &str = "F0-versions-3-4";
const EXPIRY_WITHOUT_LIMIT: &str = "expiry-versions-4-5";
const L1_WITHOUT_LIMIT: &str = "L1-versions-4-5";
/// The longest term, in days.
const LONGEST_TERM: u32 = 3_660;
/// The case of the bytes that `rules-design.md` §10.4 states.
const T8: &str = "T8";

impl EdgeCase {
    /// Every case, in the order they are reported. They are made once.
    fn all() -> &'static [EdgeCase] {
        static ALL: OnceLock<Vec<EdgeCase>> = OnceLock::new();
        ALL.get_or_init(EdgeCase::make)
    }
    fn make() -> Vec<EdgeCase> {
        let payments = payment_cases().into_iter().map(EdgeCase::Payment);
        let further = [EdgeCase::Calendar, EdgeCase::Versions(GOLDEN_VERSIONS), EdgeCase::Versions(P0_VERSIONS), EdgeCase::Sides];
        let of_version_3 = worked::fee_cases().into_iter().map(EdgeCase::Fee);
        let of_version_3 = of_version_3.chain([EdgeCase::CalendarFees, EdgeCase::WithoutCharge(F8_WITHOUT_CHARGE), EdgeCase::WithoutCharge(P0_WITHOUT_CHARGE)]);
        let of_version_3 = of_version_3.chain(worked::overtaken_cases().into_iter().map(EdgeCase::Overtaken));
        let of_version_4 = expiry::expiry_cases().into_iter().map(EdgeCase::Expiry);
        let of_version_4 = of_version_4.chain([EdgeCase::WithoutExpiry(L1_WITHOUT_EXPIRY), EdgeCase::WithoutExpiry(F0_WITHOUT_EXPIRY)]);
        let of_version_5 = limit::limit_cases().into_iter().map(EdgeCase::Limit);
        let of_version_5 = of_version_5.chain([EdgeCase::WithoutLimit(EXPIRY_WITHOUT_LIMIT), EdgeCase::WithoutLimit(L1_WITHOUT_LIMIT)]);
        let rejected = rejected_cases().into_iter().map(EdgeCase::Rejected);
        payments.chain(rejected).chain(further).chain(of_version_3).chain(of_version_4).chain(of_version_5).collect()
    }
    fn id(&self) -> &'static str {
        match self {
            EdgeCase::Payment(case) => case.id,
            EdgeCase::Rejected(case) => case.id,
            EdgeCase::Calendar => "calendar",
            EdgeCase::Versions(id) | EdgeCase::WithoutCharge(id) | EdgeCase::WithoutExpiry(id) | EdgeCase::WithoutLimit(id) => id,
            EdgeCase::Sides => "P1-and-P2",
            EdgeCase::Fee(case) | EdgeCase::Overtaken(case) | EdgeCase::Expiry(case) => case.id,
            EdgeCase::CalendarFees => "calendar-fees",
            EdgeCase::Limit(case) => case.worked.id,
        }
    }
    /// The assertions the case has to reach: its share of their floors.
    fn owed(&self) -> Vec<&'static str> {
        let owed: &[&str] = match self {
            EdgeCase::Payment(_) => &[AGREES, assertion::PIPELINE, assertion::ORACLE, assertion::STOPPED, assertion::INVARIANTS],
            EdgeCase::Rejected(_) => &[AGREES, assertion::REJECTED],
            EdgeCase::Calendar => &[AGREES, assertion::MARKS],
            EdgeCase::Versions(_) => &[AGREES, assertion::VERSIONS],
            EdgeCase::Sides => &[AGREES, assertion::SIDES],
            EdgeCase::Fee(case) => {
                let mut owed = vec![AGREES, assertion::FEE_PIPELINE, assertion::FEE_ORACLE, assertion::FEE_INVARIANTS];
                owed.extend((!case.totals.is_empty()).then_some(assertion::YEAR_TOTALS));
                owed.extend((!case.lines.is_empty()).then_some(assertion::FEE_LINES));
                return owed;
            }
            EdgeCase::CalendarFees => &[AGREES, assertion::CALENDAR_FEES],
            EdgeCase::WithoutCharge(_) => &[AGREES, assertion::VERSIONS_2_AND_3],
            EdgeCase::Overtaken(case) if case.id == T8 => {
                &[AGREES, assertion::OVERTAKEN_PIPELINE, assertion::OVERTAKEN_ORACLE, assertion::OVERTAKEN_INVARIANTS, assertion::RESUMED, assertion::SAVEPOINT]
            }
            EdgeCase::Overtaken(_) => &[AGREES, assertion::OVERTAKEN_PIPELINE, assertion::OVERTAKEN_ORACLE, assertion::OVERTAKEN_INVARIANTS, assertion::RESUMED],
            EdgeCase::Expiry(_) => &[AGREES, assertion::EXPIRY_PIPELINE, assertion::EXPIRY_ORACLE, assertion::EXPIRY_INVARIANTS, assertion::EXPIRY_RESUMED],
            EdgeCase::WithoutExpiry(_) => &[AGREES, assertion::VERSIONS_3_AND_4],
            EdgeCase::Limit(case) if case.digests.is_empty() => &[AGREES, assertion::LIMIT_PIPELINE, assertion::LIMIT_ORACLE, assertion::LIMIT_INVARIANTS],
            EdgeCase::Limit(_) => &[
                AGREES,
                assertion::LIMIT_PIPELINE,
                assertion::LIMIT_ORACLE,
                assertion::LIMIT_INVARIANTS,
                assertion::TABLES_PIPELINE,
                assertion::TABLES_ORACLE,
            ],
            EdgeCase::WithoutLimit(_) => &[AGREES, assertion::VERSIONS_4_AND_5],
        };
        owed.to_vec()
    }
    /// Runs the case: for each assertion of [`EdgeCase::owed`], in that order, what is wrong. The payment cases and the
    /// worked examples have an assertion over the invariants; what is violated in a run of another case goes to `violated`.
    fn judge(&self, context: &SuiteContext, programs: &dyn Programs, violated: &mut Vec<String>, compared: &mut Vec<usize>) -> Result<Vec<Vec<String>>, ProofError> {
        let id = self.id();
        let mut count = |ran: &Ran| compared.push(ran.comparison.compared.len());
        let mut pipeline = |name: &str, stream: &EdgeStream| -> Result<Ran, ProofError> {
            let ran = programs.pipeline(name, stream)?;
            if not_followed(stream.rules_version).is_none() {
                violated.extend(unsound(&ran));
            }
            Ok(ran)
        };
        // The same records at two neighbouring rules versions, each against the oracle, then each program against itself.
        let mut both_versions = |before: &EdgeStream, later: &EdgeStream| -> Result<Vec<Vec<String>>, ProofError> {
            let [a, b] = [before, later].map(|stream| pipeline(&format!("{id}-{}", stream.rules_version), stream));
            let (a, b) = (a?, b?);
            count(&a);
            count(&b);
            let (oracle_a, oracle_b) = (programs.oracle(before)?, programs.oracle(later)?);
            let engine = neighbouring_versions("pipeline", later, &a.outputs, &b.outputs)?;
            let oracle = neighbouring_versions("oracle", later, &oracle_a, &oracle_b)?;
            Ok(vec![disagreements(&a, &oracle_a, &b, &oracle_b), engine.into_iter().chain(oracle).collect()])
        };
        Ok(match self {
            EdgeCase::Payment(case) => {
                let ran = programs.pipeline(id, &case.stream)?;
                count(&ran);
                let oracle = programs.oracle(&case.stream)?;
                let stopped = programs.stopped(id, &case.stream, STOPPED_AT)?;
                let last = ran.outputs.tables.last_key_value().map(|(epoch, table)| (*epoch, table.clone()));
                let whole = Outputs { tables: last.into_iter().collect(), ..ran.outputs.clone() };
                let resumed = difference_but_for(&case.stream.constants(1)?, &stopped, &whole, 0, &[]);
                vec![
                    disagreement(&ran, &oracle),
                    stated_failures(case, "pipeline", &ran.outputs),
                    stated_failures(case, "oracle", &oracle),
                    resumed.map(|d| format!("the stopped run against the uninterrupted one: {d}")).into_iter().collect(),
                    unsound(&ran),
                ]
            }
            EdgeCase::Rejected(case) => {
                let constants = case.stream.constants(1)?;
                let ran = pipeline(id, &case.stream)?;
                // The run without the record is compared with this one and not judged against the oracle.
                count(&ran);
                let without = pipeline(&format!("{id}-without"), &case.without)?;
                let (oracle, oracle_without) = (programs.oracle(&case.stream)?, programs.oracle(&case.without)?);
                let mut rejected = rejected_failures("pipeline", &constants, &ran.outputs, &without.outputs);
                rejected.extend(rejected_failures("oracle", &constants, &oracle, &oracle_without));
                vec![disagreement(&ran, &oracle), rejected]
            }
            EdgeCase::Calendar => {
                let stream = calendar::calendar();
                let (ran, oracle) = (pipeline(id, &stream)?, programs.oracle(&stream)?);
                count(&ran);
                let mut marks = calendar::mark_failures("pipeline", &ran.outputs);
                marks.extend(calendar::mark_failures("oracle", &oracle));
                vec![disagreement(&ran, &oracle), marks]
            }
            EdgeCase::Versions(_) => {
                let stream = if id == GOLDEN_VERSIONS { of_fixture("golden", &context.scratch)? } else { stream_of("P0") };
                let [one, two] = [1, 2].map(|version| stream.at_version(version));
                let constants = one.constants(1)?;
                let (a, b) = (pipeline(&format!("{id}-1"), &one)?, pipeline(&format!("{id}-2"), &two)?);
                count(&a);
                count(&b);
                let agree = disagreements(&a, &programs.oracle(&one)?, &b, &programs.oracle(&two)?);
                let but: Vec<_> = MINIMUM_AND_MARKS.into_iter().chain([RUN_TAG]).collect();
                let engine = difference_but_for(&constants, &a.outputs, &b.outputs, 0, &but).map(|d| format!("pipeline: {d}"));
                let oracle = version_difference(&constants, &stream.records, &mut *programs.model(&one)?, &mut *programs.model(&two)?);
                vec![agree, engine.into_iter().chain(oracle.map(|d| format!("oracle: {d}"))).collect()]
            }
            EdgeCase::Sides => {
                let (one, two) = (stream_of("P1"), stream_of("P2"));
                let constants = one.constants(1)?;
                let but = [RUN_TAG, (SlotKind::Ledger, "past_due"), (SlotKind::Statement, "flags")];
                let judge = |program: &str, a: &Outputs, b: &Outputs| {
                    difference_but_for(&constants, a, b, STOPPED_AT + 1, &but).map(|d| format!("{program}: P1 against P2: {d}"))
                };
                let (a, b) = (pipeline("P1-and-P2-P1", &one)?, pipeline("P1-and-P2-P2", &two)?);
                count(&a);
                count(&b);
                let (oracle_a, oracle_b) = (programs.oracle(&one)?, programs.oracle(&two)?);
                let engine = judge("pipeline", &a.outputs, &b.outputs);
                vec![disagreements(&a, &oracle_a, &b, &oracle_b), engine.into_iter().chain(judge("oracle", &oracle_a, &oracle_b)).collect()]
            }
            EdgeCase::Fee(case) => {
                let (ran, oracle) = (programs.pipeline(id, &case.stream)?, programs.oracle(&case.stream)?);
                count(&ran);
                let mut judged = vec![
                    disagreement(&ran, &oracle),
                    worked::value_failures(case, "pipeline", &ran.outputs),
                    worked::value_failures(case, "oracle", &oracle),
                    unsound(&ran),
                ];
                judged.extend((!case.totals.is_empty()).then(|| worked::total_failures(case, &ran.statements)));
                judged.extend((!case.lines.is_empty()).then(|| worked::line_failures(case, &ran.statements)));
                judged
            }
            EdgeCase::CalendarFees => {
                let stream = calendar::calendar().with_late_fees(DEFAULT_LATE_FEES);
                let (ran, oracle) = (pipeline(id, &stream)?, programs.oracle(&stream)?);
                count(&ran);
                let of = |program: &str, outputs: &Outputs| [calendar::fee_failures(program, outputs), calendar::mark_failures(program, outputs)].concat();
                vec![disagreement(&ran, &oracle), [of("pipeline", &ran.outputs), of("oracle", &oracle)].concat()]
            }
            EdgeCase::WithoutCharge(_) => {
                let three = if id == F8_WITHOUT_CHARGE { worked::f8() } else { stream_of("P0").with_late_fees([0, 0]) };
                let two = three.at_version(2);
                both_versions(&two, &three)?
            }
            EdgeCase::WithoutExpiry(_) => {
                let three = if id == L1_WITHOUT_EXPIRY { expiry::expiry_stream("L1").expect("a worked example").at_version(3) } else { worked::f0() };
                both_versions(&three, &three.with_hold_days(LONGEST_TERM))?
            }
            EdgeCase::WithoutLimit(_) => {
                let four = if id == L1_WITHOUT_LIMIT { expiry::expiry_stream("L1").expect("a worked example") } else { of_fixture("expiry", &context.scratch)? };
                both_versions(&four, &four.at_version(5))?
            }
            EdgeCase::Limit(case) => {
                let stream = &case.worked.stream;
                let stated = |program: &str, outputs: &Outputs| [worked::value_failures(&case.worked, program, outputs), limit::count_failures(case, program, outputs)].concat();
                // The oracle first: a run is held to its counts, so a run that ends wrong does not say by itself which of the two is.
                let oracle = programs.oracle(stream)?;
                let of_oracle = stated("oracle", &oracle);
                let ran = programs.pipeline(id, stream).map_err(|e| ProofError::new(e.exit, format!("{}: {e}", which_is_wrong(&of_oracle))))?;
                count(&ran);
                let mut judged = vec![disagreement(&ran, &oracle), stated("pipeline", &ran.outputs), of_oracle, unsound(&ran)];
                if !case.digests.is_empty() {
                    let tagged = programs.oracle_with_tag(stream, limits::RUN_TAG)?;
                    judged.push(limit::digest_failures(case, "pipeline", &limit::with_the_tag_of_the_page(&ran.outputs)));
                    judged.push(limit::digest_failures(case, "oracle", &tagged));
                }
                judged
            }
            EdgeCase::Overtaken(case) => {
                let (ran, oracle) = (programs.pipeline(id, &case.stream)?, programs.oracle(&case.stream)?);
                count(&ran);
                let resumed = programs.resumed(id, &case.stream, STOPPED_AMONG_OVERTAKEN)?;
                let mut judged = vec![
                    disagreement(&ran, &oracle),
                    worked::value_failures(case, "pipeline", &ran.outputs),
                    worked::value_failures(case, "oracle", &oracle),
                    unsound(&ran),
                    resumed_failures(&case.stream.constants(1)?, STOPPED_AMONG_OVERTAKEN, &ran, &resumed),
                ];
                if id == T8 {
                    let images = [("pipeline", &ran.outputs), ("oracle", &oracle), ("stopped run", &resumed.outputs)];
                    judged.push(images.iter().flat_map(|(program, outputs)| worked::savepoint_failures(program, outputs)).collect());
                }
                judged
            }
            EdgeCase::Expiry(case) => {
                let (ran, oracle) = (programs.pipeline(id, &case.stream)?, programs.oracle(&case.stream)?);
                count(&ran);
                let epoch_id = stopped_before_expiry(id);
                let resumed = programs.resumed(id, &case.stream, epoch_id)?;
                vec![
                    disagreement(&ran, &oracle),
                    worked::value_failures(case, "pipeline", &ran.outputs),
                    worked::value_failures(case, "oracle", &oracle),
                    unsound(&ran),
                    resumed_failures(&case.stream.constants(1)?, epoch_id, &ran, &resumed),
                ]
            }
        })
    }
}

/// What the values stated say of a run that ended wrong, from where the oracle misses them.
// @spec NC-GYM-CARD-PROOF-686
fn which_is_wrong(of_oracle: &[String]) -> String {
    match of_oracle {
        [] => "the oracle gives the values and the numbers of records stated, so the run is wrong".into(),
        wrong => format!("the oracle does not give what is stated: {}", list(wrong, FINDINGS_PRINTED)),
    }
}

/// Why the comparison of a run with the oracle does not pass at every barrier the oracle has, or the case does not
/// hold the run's table of each of them.
fn disagreement(ran: &Ran, oracle: &Outputs) -> Vec<String> {
    let barriers: Vec<u64> = oracle.tables.keys().copied().collect();
    let c = &ran.comparison;
    if let Some(difference) = &c.difference {
        vec![difference.summary()]
    } else if !c.passed() || c.compared != barriers || c.sinks_whole != Some(true) {
        vec![format!("required {} barriers and both sinks whole, compared {} barriers, sinks {:?}", barriers.len(), c.compared.len(), c.sinks_whole)]
    } else if !ran.outputs.tables.keys().eq(&barriers) {
        vec![format!("required the tables of {} barriers, found {}", barriers.len(), ran.outputs.tables.len())]
    } else {
        vec![]
    }
}

/// What the invariant checker reported of a run, and whether it judged fewer barriers than the run has: a checker that is
/// not asked reports nothing.
// @spec NC-GYM-CARD-PROOF-662, NC-GYM-CARD-PROOF-1073, NC-GYM-CARD-PROOF-1183, NC-GYM-CARD-PROOF-1204
fn unsound(ran: &Ran) -> Vec<String> {
    let barriers = ran.outputs.tables.len();
    let unjudged = (ran.checked != barriers).then(|| format!("the invariant checker judged {} of {barriers} barriers", ran.checked));
    ran.violations.iter().cloned().chain(unjudged).collect()
}

/// [`disagreement`] of the two runs of a case that compares them with each other: alone, that comparison also passes
/// when both lack the same.
fn disagreements(a: &Ran, oracle_a: &Outputs, b: &Ran, oracle_b: &Outputs) -> Vec<String> {
    let of = |which: &'static str, ran, oracle| disagreement(ran, oracle).into_iter().map(move |d| format!("{which} run: {d}"));
    of("first", a, oracle_a).chain(of("second", b, oracle_b)).collect()
}

/// Where a run after a stop is not the uninterrupted one: the digest, the sinks and, from the barrier of the stop on, the
/// slots.
// @spec NC-GYM-CARD-PROOF-1184, NC-GYM-CARD-PROOF-1213
fn resumed_failures(constants: &RunConstants, epoch_id: u64, ran: &Ran, resumed: &Resumed) -> Vec<String> {
    let difference = difference_but_for(constants, &resumed.outputs, &ran.outputs, epoch_id, &[]);
    let digest = (resumed.digest != ran.digest).then(|| format!("digest {} and {}", resumed.digest, ran.digest));
    difference.into_iter().chain(digest).map(|d| format!("the stopped run against the uninterrupted one: {d}")).collect()
}

/// Enters whether as many streams of a kind ran as the suite has: a case that is missing from the list has no assertion
/// of its own that could be below its floor.
// @spec NC-GYM-CARD-PROOF-1069, NC-GYM-CARD-PROOF-1180, NC-GYM-CARD-PROOF-1207, NC-GYM-CARD-PROOF-1281
fn streams_ran(report: &mut SuiteReport, assertion: &str, required: usize, ran: usize) {
    report.floor(assertion, 1);
    let scale = report.scale.name();
    report.assert(assertion, ran == required, || format!("{assertion}: required {required}, found {ran}; again: card-year attack oracle --scale {scale}"));
}

/// The first difference between a run at the rules version before that of `later` and one of the same records at that of
/// `later`, by one program. The tables of the pipeline differ in the run tag, which comes from the manifest; the oracle has
/// one tag for both.
// @spec NC-GYM-CARD-PROOF-1081, NC-GYM-CARD-PROOF-1082, NC-GYM-CARD-PROOF-1214, NC-GYM-CARD-PROOF-1215, NC-GYM-CARD-PROOF-1289, NC-GYM-CARD-PROOF-1290
pub fn neighbouring_versions(program: &str, later: &EdgeStream, a: &Outputs, b: &Outputs) -> Result<Option<String>, ProofError> {
    let but: &[(SlotKind, &str)] = if program == "oracle" { &[] } else { &[RUN_TAG] };
    let difference = difference_but_for(&later.constants(1)?, a, b, 0, but);
    let version = later.rules_version;
    Ok(difference.map(|d| format!("{program}: rules version {} against {version}: {d}", version - 1)))
}

/// The records and parameters of a fixture.
fn of_fixture(name: &str, scratch: &Path) -> Result<EdgeStream, ProofError> {
    let stream = fixtures::Stream::load(name, &empty_dir(scratch, &format!("edge-{name}"))?)?;
    let p = &stream.manifest.params;
    Ok(EdgeStream {
        accounts: p.accounts,
        start_day: p.start_date,
        days: p.days(),
        approvals: p.approvals_per_account,
        issuers: p.issuers,
        rules_version: stream.manifest.rules_version(),
        late_fees: p.rules.late_fees().map_or([0, 0], |fees| [fees.late_fee_first, fees.late_fee_repeat]),
        hold_days: p.rules.holds().map_or(0, |holds| holds.hold_days),
        period_s: p.settlement_period_s,
        records: stream.records.to_vec(),
    })
}

/// The ids of all cases of this module, in the order they are reported.
pub fn case_ids() -> Vec<String> {
    EdgeCase::all().iter().map(|case| case.id().to_owned()).collect()
}

/// The savepoints compared in each run of a case that is held to the oracle, as `61`, or `2 x 61` for two runs alike,
/// so that no reader takes a sum for the length of a stream. `None` when no run came to its comparison.
// @spec NC-GYM-CARD-PROOF-933, NC-GYM-CARD-PROOF-1047
fn counted(runs: &[usize]) -> Option<String> {
    match runs {
        [] => None,
        [one] => Some(one.to_string()),
        [first, rest @ ..] if rest.iter().all(|n| n == first) => Some(format!("{} x {first}", runs.len())),
        _ => Some(runs.iter().map(usize::to_string).collect::<Vec<_>>().join(" and ")),
    }
}

/// How many findings the failure of a case prints. A table that is wrong once is wrong at each later barrier.
const FINDINGS_PRINTED: usize = 8;

/// Runs the cases, or the one `context` names, and reports them.
// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-608, NC-GYM-CARD-PROOF-609, NC-GYM-CARD-PROOF-610, NC-GYM-CARD-PROOF-611, NC-GYM-CARD-PROOF-612, NC-GYM-CARD-PROOF-613, NC-GYM-CARD-PROOF-614, NC-GYM-CARD-PROOF-616, NC-GYM-CARD-PROOF-649, NC-GYM-CARD-PROOF-650, NC-GYM-CARD-PROOF-662, NC-GYM-CARD-PROOF-1069, NC-GYM-CARD-PROOF-1070, NC-GYM-CARD-PROOF-1073, NC-GYM-CARD-PROOF-1074, NC-GYM-CARD-PROOF-1077, NC-GYM-CARD-PROOF-1078, NC-GYM-CARD-PROOF-1079, NC-GYM-CARD-PROOF-1081, NC-GYM-CARD-PROOF-1179, NC-GYM-CARD-PROOF-1180, NC-GYM-CARD-PROOF-1181, NC-GYM-CARD-PROOF-1183, NC-GYM-CARD-PROOF-1184, NC-GYM-CARD-PROOF-1185, NC-GYM-CARD-PROOF-1204, NC-GYM-CARD-PROOF-1207, NC-GYM-CARD-PROOF-1208, NC-GYM-CARD-PROOF-1209, NC-GYM-CARD-PROOF-1210, NC-GYM-CARD-PROOF-1213, NC-GYM-CARD-PROOF-1214, NC-GYM-CARD-PROOF-1236, NC-GYM-CARD-PROOF-1281, NC-GYM-CARD-PROOF-1282, NC-GYM-CARD-PROOF-1283, NC-GYM-CARD-PROOF-1284, NC-GYM-CARD-PROOF-1285, NC-GYM-CARD-PROOF-1286, NC-GYM-CARD-PROOF-1289
pub fn attack(context: &SuiteContext, programs: &dyn Programs) -> Result<SuiteReport, ProofError> {
    let mut cases: Vec<&EdgeCase> = EdgeCase::all().iter().collect();
    if let Some(id) = &context.case {
        cases.retain(|case| case.id() == id);
        if cases.is_empty() {
            return Err(ProofError::usage(format!("the payment cases have none with the id {id}")));
        }
    }
    let mut report = SuiteReport::new(Suite::Oracle, context.scale);
    report.single_case = context.case.is_some();
    let (mut fee_streams, mut overtaken_streams, mut expiry_streams, mut limit_streams) = (0, 0, 0, 0);
    for (case, judged, violated, compared) in run_cases(cases, |case| {
        let (mut violated, mut compared) = (vec![], vec![]);
        let judged = guarded(|| case.judge(context, programs, &mut violated, &mut compared));
        (case, judged, violated, compared)
    }) {
        match case {
            EdgeCase::Fee(_) if judged.is_ok() => fee_streams += 1,
            EdgeCase::Overtaken(_) if judged.is_ok() => overtaken_streams += 1,
            EdgeCase::Expiry(_) if judged.is_ok() => expiry_streams += 1,
            EdgeCase::Limit(_) if judged.is_ok() => limit_streams += 1,
            _ => {}
        }
        // What the case owes counts also when it ends with an error, so an assertion it never reached stays below its floor.
        for name in case.owed() {
            report.count(name).floor += 1;
        }
        let why = |what: &str| failure(context.scale, case.id(), what);
        if let Some(count) = counted(&compared) {
            report.notes.push(format!("{}: {count} epochs compared", case.id()));
        }
        if !violated.is_empty() {
            report.failures.push(why(&format!("violated invariants: {}", list(&violated, FINDINGS_PRINTED))));
        }
        let failed = !violated.is_empty() | match judged {
            Ok(judged) => {
                for (name, wrong) in case.owed().iter().zip(&judged) {
                    report.assert(name, wrong.is_empty(), || why(&list(wrong, FINDINGS_PRINTED)));
                }
                judged.iter().any(|wrong| !wrong.is_empty())
            }
            Err(e) => {
                report.failures.push(why(&e.to_string()));
                true
            }
        };
        *(if failed { &mut report.cases_failed } else { &mut report.cases_passed }) += 1;
    }
    if context.case.is_none() {
        streams_ran(&mut report, assertion::FEE_STREAMS, FEE_STREAMS, fee_streams);
        streams_ran(&mut report, assertion::OVERTAKEN_STREAMS, OVERTAKEN_STREAMS, overtaken_streams);
        streams_ran(&mut report, assertion::EXPIRY_STREAMS, EXPIRY_STREAMS, expiry_streams);
        streams_ran(&mut report, assertion::LIMIT_STREAMS, LIMIT_STREAMS, limit_streams);
    }
    Ok(report)
}
