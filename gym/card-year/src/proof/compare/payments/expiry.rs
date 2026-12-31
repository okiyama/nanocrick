// lane: proof-compare
//! The worked examples of an approval's expiry as cases of `attack oracle` (`proof-design.md` §9.5): their streams, and the
//! barriers at which an image shows the values that `expiries.rs` holds.

use super::expiries::{At, Expiry, Ticks, What, CUT_DAY, EXAMPLES, FIELDS, LATE_FEES, LIMIT, STATEMENT};
use super::worked::WorkedCase;
use super::{account_open, checkpoint, end_of_stream, reseal, status, tick, EdgeStream, Leg, Stated, WireRecord, AUTH, DAY_NS, LEDGER, SECOND_NS};
use std::collections::BTreeMap;

/// The expiry streams, in the order of the page.
// @spec NC-GYM-CARD-PROOF-1207, NC-GYM-CARD-PROOF-1209
pub fn expiry_cases() -> Vec<WorkedCase> {
    EXAMPLES.iter().map(expiry_case).collect()
}

/// The stream of the example with this name, such as `L26`.
pub fn expiry_stream(id: &str) -> Option<EdgeStream> {
    EXAMPLES.iter().find(|example| example.id == id).map(stream)
}

fn expiry_case(example: &Expiry) -> WorkedCase {
    let stream = stream(example);
    WorkedCase { id: example.id, stated: stated(example, &stream), stream, related: vec![], totals: vec![], lines: vec![] }
}

fn ns((day, hour, minute): At) -> u64 {
    u64::from(day) * DAY_NS + u64::from(hour * 60 + minute) * 60 * SECOND_NS
}

/// The instants of the TICKs, each with its stamp.
fn ticks(example: &Expiry) -> Vec<(u64, u64)> {
    let hours = (0..=example.days * 24).map(|hour| ns((example.start_day, hour, 0)));
    match example.ticks {
        Ticks::Hourly => hours.map(|at| (at, at)).collect(),
        Ticks::Without(after, before) => hours.filter(|at| !(ns(after) + 1..ns(before)).contains(at)).map(|at| (at, at)).collect(),
        Ticks::Late(late, by) => hours.map(|at| (at, if at == ns(late) { at + by } else { at })).collect(),
        Ticks::Only(these) => these.iter().map(|&at| (ns(at), ns(at))).collect(),
    }
}

/// The stream of an example: the TICKs, a CHECKPOINT behind each of 00:00 and behind the one the example names, every other
/// record behind the control records of its instant, and END_OF_STREAM. The barriers are numbered from 1 without a gap.
fn stream(example: &Expiry) -> EdgeStream {
    let Expiry { rules_version, hold_days, start_day, days, cycle_day, .. } = *example;
    let start = ns((start_day, 0, 0));
    let opened = start - 3_600 * SECOND_NS;
    let mut placed = vec![(opened, account_open(1, opened, AUTH, LIMIT, cycle_day))];
    let mut barriers = 0;
    for (n, (at, stamp)) in (1..).zip(ticks(example)) {
        placed.push((stamp, tick(n, stamp)));
        if at % DAY_NS == 0 || example.barrier_at.map(ns) == Some(at) {
            barriers += 1;
            placed.push((stamp, checkpoint(barriers, stamp)));
        }
    }
    for &(at, what, approval_slot, amount) in example.records {
        let timestamp_ns = ns(at);
        let leg = Leg { sequence_id: 2, timestamp_ns, amount, account_slot: AUTH, approval_slot, merchant: 77, mcc: 5411, issuer: 1 };
        let clearing = Leg { sequence_id: 3, ..leg }.clearing();
        let changed = |change: &dyn Fn(&mut WireRecord)| {
            let mut record = clearing;
            change(&mut record);
            reseal(&mut record);
            vec![record]
        };
        let records = match what {
            What::Request => vec![leg.auth_decide(), leg.auth_record()],
            What::Decide => vec![leg.auth_decide()],
            What::Record => vec![leg.auth_record()],
            What::Clearing => vec![clearing],
            What::ClearingOfKind(kind) => changed(&|r| r.category_code = kind),
            What::ClearingWithByte(byte) => changed(&|r| r.payload[byte] = 1),
        };
        placed.extend(records.into_iter().map(|record| (timestamp_ns, record)));
    }
    // Stable: at one instant the TICK, its CHECKPOINT, then the records as the page lists them.
    placed.sort_by_key(|&(at, _)| at);
    EdgeStream {
        accounts: 2,
        start_day,
        days,
        approvals: 4,
        issuers: 4,
        rules_version,
        late_fees: LATE_FEES,
        hold_days,
        period_s: 3_600,
        records: placed.into_iter().map(|(_, record)| record).chain([end_of_stream(ns((start_day + days, 0, 0)))]).collect(),
    }
}

/// The values the page states, each at the barriers that show it. A row of the second table counts at the first barrier
/// behind its TICK; of two rows before the same barrier the later one says what the barrier shows. A statement counts from its
/// cut on, `recon_breaks` at the last barrier.
fn stated(example: &Expiry, stream: &EdgeStream) -> Vec<Stated> {
    let barriers: Vec<(u64, u64)> = stream.records.iter().filter(|r| r.status_flag == status::CHECKPOINT).map(|r| (r.sequence_id, r.timestamp_ns)).collect();
    let mut held: BTreeMap<(u64, u32, &'static str), i64> = BTreeMap::new();
    for &(at, slot, approval, ledger, open_to_buy) in example.rows {
        let (epoch, _) = *barriers.iter().find(|(_, stamp)| *stamp >= ns(at)).expect("a barrier behind every row");
        held.extend(FIELDS.0.into_iter().zip(approval).map(|(field, value)| ((epoch, slot, field), value)));
        held.extend(FIELDS.1.into_iter().zip(ledger).map(|(field, value)| ((epoch, LEDGER, field), value)));
        held.insert((epoch, AUTH, FIELDS.2), open_to_buy);
    }
    let mut span = |from: u64, to: u64, slot, field, value| {
        let days = barriers.iter().filter(|(_, stamp)| (from..=to).contains(&(stamp / DAY_NS)));
        held.extend(days.map(|(epoch, _)| ((*epoch, slot, field), value)));
    };
    let end = u64::from(example.start_day + example.days);
    for (slot, fields) in example.statements {
        let fields = STATEMENT.into_iter().zip(*fields);
        let cut = fields.clone().find(|(field, _)| *field == CUT_DAY).map(|(_, day)| day as u64).expect("a day of the cut");
        fields.for_each(|(field, value)| span(cut, end, *slot, field, value));
    }
    for &(from, to, slot, field, value) in example.sentences {
        span(from.into(), to.into(), slot, field, value);
    }
    span(end, end, 0, "recon_breaks", example.recon_breaks);
    held.into_iter().map(|((epoch_id, slot, field), value)| Stated { epoch_id, slot, field, value }).collect()
}
