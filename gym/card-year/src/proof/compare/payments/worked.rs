// lane: proof-compare
//! The worked examples of rules version 3 as cases of `attack oracle` (`proof-design.md` §9.4): their streams, and the
//! check of the values that `stated.rs` holds.

use super::stated::{self, fee_examples, overtaken_examples, Example, Line, Payment, Relation, Request, Silence, Total, Value, T8_SAVEPOINT};
use super::{account_open, checkpoint, end_of_stream, payment, slot_of, status, tick, EdgeStream, Leg, Outputs, Stated, WireRecord, DAY_NS, LEDGER, SECOND_NS, START_DAY as START_DAY_OF_T8};
use crate::wire;

/// A worked example with its stream.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkedCase {
    /// The name in the rules, with the variant behind it.
    pub id: &'static str,
    /// The stream.
    pub stream: EdgeStream,
    /// The values stated, at each barrier that shows them.
    pub stated: Vec<Stated>,
    /// The values stated by way of another field, at each barrier.
    pub related: Vec<Related>,
    /// The year-to-date totals stated.
    pub totals: Vec<Total>,
    /// The printed lines stated.
    pub lines: Vec<Line>,
}

/// At a barrier, a field is a constant plus or minus another field of the same table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Related {
    /// The epoch of the barrier.
    pub epoch_id: u64,
    /// Slot and field.
    pub of: (u32, &'static str),
    /// The constant.
    pub base: i64,
    /// 1 or −1.
    pub sign: i64,
    /// Slot and field of the other one.
    pub other: (u32, &'static str),
}

/// The fee streams, in the order of the rules.
// @spec NC-GYM-CARD-PROOF-1069, NC-GYM-CARD-PROOF-1070
pub fn fee_cases() -> Vec<WorkedCase> {
    fee_examples().iter().map(WorkedCase::of).collect()
}

/// The stream of F0 and F1.
pub(super) fn f0() -> EdgeStream {
    stream(&fee_examples()[0])
}

/// The stream of F8, whose payment is in time.
pub(super) fn f8() -> EdgeStream {
    stream(&stated::f8())
}

/// The streams of the cases of overtaken payments, in the order of the rules.
// @spec NC-GYM-CARD-PROOF-1180, NC-GYM-CARD-PROOF-1181
pub fn overtaken_cases() -> Vec<WorkedCase> {
    overtaken_examples().iter().map(WorkedCase::of).collect()
}

impl WorkedCase {
    fn of(example: &Example) -> WorkedCase {
        let stream = stream(example);
        let barriers = |from: u32, to: u32| {
            let epochs = u64::from(from - example.start_day) + 1..=u64::from(to - example.start_day) + 1;
            stream.records.iter().filter(|r| r.status_flag == status::CHECKPOINT).map(|r| r.sequence_id).filter(move |epoch| epochs.contains(epoch))
        };
        let stated = example.values.iter().flat_map(|&Value { from, to, slot, field, value }| barriers(from, to).map(move |epoch_id| Stated { epoch_id, slot, field, value }));
        let mut stated: Vec<Stated> = stated.collect();
        // The rules state some values more than once.
        stated.sort_unstable();
        stated.dedup();
        let end = example.start_day + example.days;
        let related = example.relations.iter().flat_map(|&Relation { from, of, base, sign, other }| barriers(from, end).map(move |epoch_id| Related { epoch_id, of, base, sign, other })).collect();
        WorkedCase { id: example.id, stream, stated, related, totals: example.totals.clone(), lines: example.lines.clone() }
    }
}

/// The highest rules version, which has every field of a slot.
const LAST_VERSION: u32 = 5;

/// The accounts, approvals and issuers of every worked example.
const ACCOUNTS: u32 = 2;
const APPROVALS: u32 = 4;
const ISSUERS: u32 = 4;
const HOUR_NS: u64 = 3_600 * SECOND_NS;

/// The place of a record among those of one instant.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Tick,
    BeforeCheckpoint,
    Checkpoint,
    Data,
}

/// The stream of an example: a TICK every hour of the range and a CHECKPOINT behind each at 00:00, but for the silences;
/// every other record behind the control records of its instant, unless the example says otherwise; END_OF_STREAM.
fn stream(example: &Example) -> EdgeStream {
    let Example { start_day, days, cycles, cycle_day, limit, .. } = *example;
    let instant = |(day, hour): (u32, u32)| u64::from(day) * DAY_NS + u64::from(hour) * HOUR_NS;
    let (start, end) = (instant((start_day, 0)), instant((start_day + days, 0)));
    let silent = |ns: u64| example.silences.iter().any(|&Silence { after, before }| instant(after) < ns && ns < instant(before));
    let mut placed: Vec<(u64, Rank, WireRecord)> = vec![];
    for account in 0..example.opened {
        let ns = start - HOUR_NS;
        placed.push((ns, Rank::Data, account_open(1, ns, 1 + account, limit, cycle_day)));
    }
    for (i, ns) in (start..=end).step_by(HOUR_NS as usize).enumerate().filter(|(_, ns)| !silent(*ns)) {
        placed.push((ns, Rank::Tick, tick(i as u64 + 1, ns)));
        if ns % DAY_NS == 0 {
            placed.push((ns, Rank::Checkpoint, checkpoint((ns - start) / DAY_NS + 1, ns)));
        }
    }
    for &Request { account, number, day, amount } in &example.requests {
        let requested = instant((day, 9)) + 30 * 60 * SECOND_NS;
        let cleared = instant((day, 15)) + 15 * 60 * SECOND_NS;
        let leg = Leg {
            sequence_id: 2,
            timestamp_ns: requested,
            amount,
            account_slot: 1 + account,
            approval_slot: 1 + ACCOUNTS * (2 + cycles) + account * APPROVALS + number,
            merchant: 77,
            mcc: 5411,
            issuer: 1 + account as u16,
        };
        placed.extend([(requested, Rank::Data, leg.auth_decide()), (requested, Rank::Data, leg.auth_record())]);
        placed.push((cleared, Rank::Data, Leg { sequence_id: 3, timestamp_ns: cleared, ..leg }.clearing()));
    }
    for &Payment { account, number, day, second, before_checkpoint, amount } in &example.payments {
        let ns = instant((day, 0)) + u64::from(second) * SECOND_NS;
        let rank = if before_checkpoint { Rank::BeforeCheckpoint } else { Rank::Data };
        placed.push((ns, rank, payment(4, ns, 1 + ACCOUNTS + account, 1 + account, number, amount)));
    }
    // Stable, so records of one instant and rank stay in the order in which the example lists them.
    placed.sort_by_key(|&(ns, rank, _)| (ns, rank));
    EdgeStream {
        accounts: ACCOUNTS,
        start_day,
        days,
        approvals: APPROVALS,
        issuers: ISSUERS,
        rules_version: 3,
        late_fees: example.late_fees,
        hold_days: 0,
        period_s: 3_600,
        records: placed.into_iter().map(|(_, _, record)| record).chain([end_of_stream(end)]).collect(),
    }
}

/// Where the outputs of one program are not what the rules state of the example, one line each: the program, the example,
/// the barrier, the slot, the field, the value required and the one found.
// @spec NC-GYM-CARD-PROOF-1070, NC-GYM-CARD-PROOF-1072, NC-GYM-CARD-PROOF-1181, NC-GYM-CARD-PROOF-1182, NC-GYM-CARD-PROOF-1209, NC-GYM-CARD-PROOF-1210, NC-GYM-CARD-PROOF-1211, NC-GYM-CARD-PROOF-1284, NC-GYM-CARD-PROOF-1285
pub fn value_failures(case: &WorkedCase, program: &str, outputs: &Outputs) -> Vec<String> {
    let constants = case.stream.constants(1).expect("the parameters of a worked example");
    let read = |epoch: u64, (slot, name): (u32, &str)| {
        let kind = constants.locate(slot).expect("a slot of the example").kind();
        // An example may state the bytes of a field that only a later version has.
        let field = wire::field(kind, name, constants.rules_version()).or_else(|| wire::field(kind, name, LAST_VERSION)).expect("a field of the slot");
        outputs.tables.get(&epoch).and_then(|table| slot_of(table, slot)).map(|bytes| field.read(bytes))
    };
    let judge = |epoch: u64, of: (u32, &str), required: Option<i128>| {
        let found = read(epoch, of);
        let place = || format!("{program}: {}, epoch {epoch}, slot {}, {}", case.id, of.0, of.1);
        match (required, found) {
            (Some(required), Some(found)) if required == found => None,
            (Some(required), Some(found)) => Some(format!("{}: required {required}, found {found}", place())),
            _ => Some(format!("{}: no table of this barrier", place())),
        }
    };
    let stated = case.stated.iter().filter_map(|s| judge(s.epoch_id, (s.slot, s.field), Some(s.value.into())));
    let related = case.related.iter().filter_map(|r| {
        let other = read(r.epoch_id, r.other);
        judge(r.epoch_id, r.of, other.map(|other| i128::from(r.base) + i128::from(r.sign) * other))
    });
    stated.chain(related).collect()
}

/// Where the text of `report statements` over a run does not show a year-to-date total the rules state for the example.
// @spec NC-GYM-CARD-PROOF-1074, NC-GYM-CARD-PROOF-1075
pub fn total_failures(case: &WorkedCase, statements: &str) -> Vec<String> {
    let judge = |&Total { account, cycle, cents }: &Total| {
        let line = printed_line(statements, account, cycle);
        let total = line.and_then(|line| line.split_once(", fees this year ")?.1.split([',', ' ']).next());
        let found = match (line, total) {
            (_, Some(total)) if total == cents.to_string() => return None,
            (_, Some(total)) => total,
            (Some(_), None) => "no total",
            (None, _) => "no line",
        };
        Some(format!("{}, statement {cycle} of account {account}: fees this year: required {cents}, found {found}", case.id))
    };
    case.totals.iter().filter_map(judge).collect()
}

/// Where the text of `report statements` over a run has other lines than the rules write out for the example.
// @spec NC-GYM-CARD-PROOF-1179
pub fn line_failures(case: &WorkedCase, statements: &str) -> Vec<String> {
    let judge = |&Line { cycle, whole, text }: &Line| {
        let line = printed_line(statements, 0, cycle).unwrap_or("no line");
        let agrees = if whole { line == text } else { line.strip_suffix(text).is_some_and(|before| before.ends_with(", ")) };
        let end = if whole { "" } else { "a line that ends with " };
        (!agrees).then(|| format!("{}, statement {cycle} of account 0: required {end}{text:?}, found {line:?}", case.id))
    };
    case.lines.iter().filter_map(judge).collect()
}

/// The line of `report statements` for a statement.
fn printed_line(statements: &str, account: u32, cycle: u32) -> Option<&str> {
    let begin = format!("statement account {account} cycle {cycle} ");
    statements.lines().find(|line| line.starts_with(&begin))
}

/// Where the image of T8 between its two payments does not hold the sum and the owed number together.
// @spec NC-GYM-CARD-PROOF-1185
pub fn savepoint_failures(program: &str, outputs: &Outputs) -> Vec<String> {
    let (day, required) = T8_SAVEPOINT;
    let epoch = u64::from(day - START_DAY_OF_T8) + 1;
    let place = format!("{program}: T8, epoch {epoch}, slot {LEDGER}, bytes 32..40: required {required:02x?}");
    match outputs.tables.get(&epoch).and_then(|table| slot_of(table, LEDGER)) {
        Some(slot) if slot[32..40] == required => vec![],
        Some(slot) => vec![format!("{place}, found {:02x?}", &slot[32..40])],
        None => vec![format!("{place}, found no table of this barrier")],
    }
}
