// lane: proof-compare
//! The worked examples of a request limit as cases of `attack oracle` (`proof-design.md` §9.6): their streams, and the
//! barriers at which an image shows the values that `limits.rs` holds.

use super::limits::{At, LimitExample, Ticks, What, ACCOUNT_0, EXAMPLES, LATE_FEES, RUN_TAG, START_DAY};
use super::worked::WorkedCase;
use super::{account_open, checkpoint, end_of_stream, limit_set, payment, reseal, status, tick, EdgeStream, Leg, Outputs, Stated, WireRecord, DAY_NS, SECOND_NS};
use crate::proof::digest::sha256;
use crate::proof::fixtures::hash_of_hex;
use crate::wire::record::{from_bytes, to_bytes};
use crate::wire::{RunConstants, SlotKind};
use std::collections::BTreeMap;

/// A limit case: the worked case, and what the page states beside the slots.
#[derive(Clone, Debug, PartialEq)]
pub struct LimitCase {
    /// The stream and the values stated.
    pub worked: WorkedCase,
    /// Egress records at the end.
    pub egress: u64,
    /// Dead letters at the end.
    pub dead_letters: u64,
    /// The SHA-256 of a table with [`RUN_TAG`], by epoch.
    pub digests: Vec<(u64, [u8; 32])>,
}

/// The limit streams, in the order of the page.
// @spec NC-GYM-CARD-PROOF-1281, NC-GYM-CARD-PROOF-1284
pub fn limit_cases() -> Vec<LimitCase> {
    EXAMPLES.iter().map(limit_case).collect()
}

/// The stream of the example with this name, such as `K1`.
pub fn limit_stream(id: &str) -> Option<EdgeStream> {
    EXAMPLES.iter().find(|example| example.id == id).map(stream)
}

fn limit_case(example: &LimitExample) -> LimitCase {
    let stream = stream(example);
    let digests = example.digests.iter().map(|&(epoch, hex)| (epoch, hash_of_hex(hex.as_bytes()).expect("64 hexadecimal digits")));
    LimitCase {
        worked: WorkedCase { id: example.id, stated: stated(example, &stream), stream, related: vec![], totals: vec![], lines: vec![] },
        egress: example.egress,
        dead_letters: example.dead_letters,
        digests: digests.collect(),
    }
}

fn ns((day, hour, minute, second): At) -> u64 {
    u64::from(day) * DAY_NS + u64::from((hour * 60 + minute) * 60 + second) * SECOND_NS
}

/// The run constants of an example, for the places of its slots.
fn constants(stream: &EdgeStream) -> RunConstants {
    stream.constants(RUN_TAG).expect("the parameters of a worked example")
}

/// The instants of the TICKs.
fn ticks(example: &LimitExample) -> Vec<u64> {
    let hours = (0..=example.days * 24).map(|hour| ns((START_DAY, hour, 0, 0)));
    match example.ticks {
        Ticks::Hourly => hours.collect(),
        Ticks::Without(after, before) => hours.filter(|at| *at <= ns(after) || *at >= ns(before)).collect(),
        Ticks::Halves => hours.step_by(12).collect(),
    }
}

/// The stream of an example: the TICKs, a CHECKPOINT behind each of 00:00, every other record behind the control records of
/// the instant of its place, and END_OF_STREAM. The barriers are numbered from 1 without a gap.
pub fn stream(example: &LimitExample) -> EdgeStream {
    let LimitExample { rules_version, hold_days, days, approvals, .. } = *example;
    let mut stream = EdgeStream {
        accounts: 2,
        start_day: START_DAY,
        days,
        approvals,
        issuers: 4,
        rules_version,
        late_fees: LATE_FEES,
        hold_days,
        period_s: if example.ticks == Ticks::Halves { 43_200 } else { 3_600 },
        records: vec![],
    };
    let constants = constants(&stream);
    let opened = ns((START_DAY - 1, 23, 0, 0));
    let mut placed = vec![(opened, account_open(0, opened, constants.auth(0), ACCOUNT_0.0, ACCOUNT_0.1))];
    for (n, at) in (1..).zip(ticks(example)) {
        placed.push((at, tick(n, at)));
        if at % DAY_NS == 0 {
            placed.push((at, checkpoint(0, at)));
        }
    }
    for &(place, what) in example.records {
        let stamp = example.stamped.filter(|(of, _)| *of == place).map_or(place, |(_, stamp)| stamp);
        placed.extend(records(&constants, ns(stamp), what).into_iter().map(|record| (ns(place), record)));
    }
    // Stable: at one instant the TICK, its CHECKPOINT, then the records as the page lists them.
    placed.sort_by_key(|&(at, _)| at);
    let mut barriers = 0;
    for (at, record) in placed.iter_mut().filter(|(_, record)| record.status_flag == status::CHECKPOINT) {
        barriers += 1;
        *record = checkpoint(barriers, *at);
    }
    stream.records = placed.into_iter().map(|(_, record)| record).chain([end_of_stream(ns((START_DAY + days, 0, 0, 0)))]).collect();
    stream
}

/// The records of a row of the page's first table. Every data record has `sequence_id` 0.
fn records(constants: &RunConstants, timestamp_ns: u64, what: What) -> Vec<WireRecord> {
    let leg = |account: u32, number: u32, amount| Leg {
        sequence_id: 0,
        timestamp_ns,
        amount,
        account_slot: constants.auth(account),
        approval_slot: constants.approval(account, number),
        merchant: 77,
        mcc: 5411,
        issuer: constants.issuer_of(account),
    };
    let both = |leg: Leg| vec![leg.auth_decide(), leg.auth_record()];
    let limit = |slot, limit| limit_set(0, timestamp_ns, slot, limit);
    match what {
        What::Request(account, number, amount) => both(leg(account, number, amount)),
        What::RequestTo(issuer, number, amount) => both(Leg { issuer, ..leg(0, number, amount) }),
        What::Requests(account, [first, last], amount) => (first..=last).flat_map(|number| both(leg(account, number, amount))).collect(),
        What::Leg(account, number, amount) => vec![leg(account, number, amount).auth_decide()],
        What::Clearing(account, number, amount) => vec![leg(account, number, amount).clearing()],
        What::Payment(account, number, amount) => vec![payment(0, timestamp_ns, constants.ledger(account), constants.auth(account), number as u16, amount)],
        What::Limit(account, value) => vec![limit(constants.auth(account), value)],
        What::LimitWithByte(byte) => {
            let mut bytes = *to_bytes(&limit(constants.auth(0), 2));
            bytes[byte] = 1;
            let mut record = from_bytes(&bytes);
            reseal(&mut record);
            vec![record]
        }
        What::LimitOfSlot(slot) => vec![limit(slot, 2)],
        What::Open(account, limit, cycle_day) => vec![account_open(0, timestamp_ns, constants.auth(account), limit, cycle_day)],
        // Numbered with the others.
        What::Barrier => vec![checkpoint(0, timestamp_ns)],
    }
}

/// The values the page states, each at the barriers that show it: the first one at or after the instant of its row, and the
/// value of a statement or of a sentence at every later one as well. Of two rows before the same barrier the later one says
/// what the barrier shows.
fn stated(example: &LimitExample, stream: &EdgeStream) -> Vec<Stated> {
    let constants = constants(stream);
    let barriers: Vec<(u64, u64)> = stream.records.iter().filter(|r| r.status_flag == status::CHECKPOINT).map(|r| (r.sequence_id, r.timestamp_ns)).collect();
    let shown_from = |at: At| barriers.iter().filter(move |(_, stamp)| *stamp >= ns(at)).map(|(epoch, _)| *epoch);
    let changed = |at: At, slot: u32, field: &str| example.changed.iter().any(|(a, s, fields)| (*a, *s) == (at, slot) && fields.contains(&field));
    let mut values: Vec<(At, u32, &'static str, i64)> = vec![];
    for (fields, rows) in example.tables {
        values.extend(rows.iter().flat_map(|&(at, slot, cells)| fields.iter().zip(cells).map(move |(field, value)| (at, slot, *field, *value))));
    }
    for &(at, auth, responses) in example.responses {
        let account = constants.account_of_auth(auth).expect("an AUTH slot");
        let listed = responses.iter().flat_map(|&(response, times)| std::iter::repeat_n(response, times)).chain(std::iter::repeat(0));
        values.extend((0..example.approvals).zip(listed).map(|(number, response)| (at, constants.approval(account, number), "response", response)));
    }
    // Stable, so that of two rows the later one is entered last.
    values.sort_by_key(|(at, ..)| ns(*at));
    let mut held: BTreeMap<(u64, u32, &'static str), i64> = BTreeMap::new();
    for (at, slot, field, value) in values.into_iter().filter(|(at, slot, field, _)| !changed(*at, *slot, field)) {
        let statement = constants.locate(slot).expect("a slot of the example").kind() == SlotKind::Statement;
        let barriers = shown_from(at).take(if statement { usize::MAX } else { 1 });
        held.extend(barriers.map(|epoch| ((epoch, slot, field), value)));
    }
    for &(at, slot, field, value) in example.sentences {
        held.extend(shown_from(at).map(|epoch| ((epoch, slot, field), value)));
    }
    held.into_iter().map(|((epoch_id, slot, field), value)| Stated { epoch_id, slot, field, value }).collect()
}

/// Where the sinks of one program do not have the numbers of records the page states, one line each.
// @spec NC-GYM-CARD-PROOF-1284, NC-GYM-CARD-PROOF-1285
pub fn count_failures(case: &LimitCase, program: &str, outputs: &Outputs) -> Vec<String> {
    let sinks = [("egress records", case.egress, &outputs.egress), ("dead letters", case.dead_letters, &outputs.dlq)];
    let wrong = sinks.into_iter().filter(|(_, required, sink)| sink.len() as u64 != required * 128);
    wrong.map(|(name, required, sink)| format!("{program}: {}: required {required} {name}, found {} bytes", case.worked.id, sink.len())).collect()
}

/// Where a table of one program, with [`RUN_TAG`] in it, has not the SHA-256 the page gives for it.
// @spec NC-GYM-CARD-PROOF-1286
pub fn digest_failures(case: &LimitCase, program: &str, outputs: &Outputs) -> Vec<String> {
    let hex = |hash: [u8; 32]| hash.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let judge = |&(epoch, required): &(u64, [u8; 32])| {
        let found = outputs.tables.get(&epoch).map(|table| sha256(table));
        let found_as = found.map_or("no table of this barrier".to_owned(), hex);
        (found != Some(required)).then(|| format!("{program}: {}, epoch {epoch}: required SHA-256 {}, found {found_as}", case.worked.id, hex(required)))
    };
    case.digests.iter().filter_map(judge).collect()
}

/// The outputs with [`RUN_TAG`] in the place of the tag in each table, which comes from the manifest in a run of the
/// pipeline.
pub fn with_the_tag_of_the_page(outputs: &Outputs) -> Outputs {
    let mut outputs = outputs.clone();
    // WORLD is slot 0 and begins with the tag.
    outputs.tables.values_mut().for_each(|table| table[..8].copy_from_slice(&RUN_TAG.to_le_bytes()));
    outputs
}
