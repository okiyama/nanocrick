// lane: proof-measure
//! From the instants of a run to durations, and from those to the numbers one run contributes (`proof-design.md` §12.3).

use super::seams::Pull;
use super::stats::{per_second, percentile};
use crate::proof::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use crate::proof::probe::Timing;
use crate::proof::ProofError;
use crate::wire::record;
use crate::wire::{day_of, dom, AccountOpenPayload, Leg, RecordClass, RecordKind};
use nanocrick::WireRecord;
use std::collections::BTreeMap;

/// The numbers of one run, by the keys of [`super::section::TABLES`].
pub type Values = BTreeMap<&'static str, u64>;

/// Kernel clock ticks per second in `/proc/<pid>/stat`, a constant of the Linux user interface.
pub const TICKS_PER_SECOND: u64 = 100;

fn broken(why: impl Into<String>) -> ProofError {
    ProofError::new(70, why)
}

/// The class of a record at rules version 1. The control records and the kinds looked for here have the same class
/// at every version; a `PAYMENT` is `Other`.
fn classify(record: &WireRecord) -> RecordClass {
    record::classify(record, 1)
}

fn is_decision(record: &WireRecord) -> bool {
    classify(record) == RecordClass::Data(RecordKind::AuthDecide)
}

/// P2(a): for each `AUTH_DECIDE` leg, from the return of the pull that delivered it to the call of the next pull.
/// An error when a pull delivered more than one record, or none followed a leg (PROOF-390).
// @spec NC-GYM-CARD-PROOF-390
pub fn decision_latencies(pulls: &[Pull], ingress: &[WireRecord]) -> Result<Vec<u64>, ProofError> {
    let mut latencies = Vec::new();
    for (i, pull) in pulls.iter().enumerate() {
        match pull.records {
            0 => continue,
            1 => {}
            n => return Err(broken(format!("a pull at record {} delivered {n} records at batch size 1", pull.at))),
        }
        if ingress.get(pull.at as usize).is_some_and(is_decision) {
            let next = pulls.get(i + 1).ok_or_else(|| broken(format!("no pull follows the leg at record {}", pull.at)))?;
            latencies.push(next.called_ns.saturating_sub(pull.returned_ns));
        }
    }
    let legs = ingress.iter().filter(|r| is_decision(r)).count();
    if latencies.len() != legs {
        return Err(broken(format!("{} decisions were timed and the stream has {legs}", latencies.len())));
    }
    Ok(latencies)
}

/// P2(b): for each egress record, from the return of the pull that delivered its leg to the return of the push that
/// wrote it. An error unless every egress record finds its leg, its pull and its push (PROOF-391).
// @spec NC-GYM-CARD-PROOF-391
pub fn answer_latencies(timings: &[Timing], ingress: &[WireRecord], egress: &[WireRecord]) -> Result<Vec<u64>, ProofError> {
    let mut pulls = timings.iter().filter_map(|t| match *t {
        Timing::Pulled { at, records, ns } => Some((at + records, at, ns)),
        _ => None,
    });
    let mut pushes = timings.iter().filter_map(|t| match *t {
        Timing::Pushed { records, ns } => Some((records, ns)),
        _ => None,
    });
    let (mut pull, mut push) = (pulls.next(), pushes.next());
    let mut position = 0;
    let mut latencies = Vec::with_capacity(egress.len());
    // Legs and answers stand in the same order, and so do pulls and pushes.
    for (index, answer) in egress.iter().enumerate() {
        let leg = Leg::read(answer);
        let found = ingress[position..].iter().position(|r| is_decision(r) && Leg::read(r) == leg);
        let at = position + found.ok_or_else(|| broken(format!("egress record {index} answers no leg of the stream")))?;
        position = at + 1;
        while pull.is_some_and(|(end, ..)| end <= at as u64) {
            pull = pulls.next();
        }
        while push.is_some_and(|(records, _)| records <= index as u64) {
            push = pushes.next();
        }
        match (pull, push) {
            (Some((_, start, pulled)), Some((_, pushed))) if start <= at as u64 && pulled <= pushed => latencies.push(pushed - pulled),
            _ => return Err(broken(format!("no pull and later push were seen for egress record {index}"))),
        }
    }
    Ok(latencies)
}

/// P3: from the opening `sync` of each commit to its close. An error for one that did not close (PROOF-393).
// @spec NC-GYM-CARD-PROOF-393
pub fn commit_pauses(timings: &[Timing]) -> Result<Vec<u64>, ProofError> {
    let mut opened = None;
    let mut pauses = Vec::new();
    for timing in timings {
        match (*timing, opened) {
            (Timing::CommitOpened { ns }, None) => opened = Some(ns),
            (Timing::CommitClosed { ns }, Some(start)) if ns >= start => {
                pauses.push(ns - start);
                opened = None;
            }
            (Timing::CommitOpened { .. } | Timing::CommitClosed { .. }, _) => return Err(broken("commits do not open and close in turn")),
            _ => {}
        }
    }
    match opened {
        None => Ok(pauses),
        Some(_) => Err(broken("the last commit did not close")),
    }
}

/// P3: the durations of the settlement calls (PROOF-394).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettlementPauses {
    /// Of calls that cut at least one statement.
    pub cutting: Vec<u64>,
    /// Of all others.
    pub other: Vec<u64>,
}

/// Splits the settlement calls of a run from record 0. A call cuts statements when a day it closes is the cycle day
/// of an account the stream opens (`rules-design.md` §6.4).
// @spec NC-GYM-CARD-PROOF-394
pub fn settlement_pauses(timings: &[Timing], ingress: &[WireRecord], start_day: u32) -> SettlementPauses {
    let mut cycle_days = [false; 256];
    for record in ingress.iter().filter(|r| classify(r) == RecordClass::Data(RecordKind::AccountOpen)) {
        cycle_days[usize::from(AccountOpenPayload(&record.payload).cycle_day())] = true;
    }
    let mut pauses = SettlementPauses::default();
    let mut open_day = start_day;
    for timing in timings {
        if let Timing::Settled { timestamp_ns, took_ns } = *timing {
            let day = day_of(timestamp_ns);
            let cuts = (open_day..day).any(|d| cycle_days[usize::from(dom(d))]);
            open_day = open_day.max(day);
            if cuts { &mut pauses.cutting } else { &mut pauses.other }.push(took_ns);
        }
    }
    pauses
}

/// P4's kill: a pull that starts at the last record of the middle epoch's interval, in the default topology. The
/// middle of `E` epochs is the `(E + 1) / 2`-th (PROOF-395).
// @spec NC-GYM-CARD-PROOF-395
pub fn recovery_kill(ingress: &[WireRecord]) -> Result<Plan, ProofError> {
    let barriers: Vec<(usize, &WireRecord)> = ingress.iter().enumerate().filter(|(_, r)| classify(r) == RecordClass::Checkpoint).collect();
    if barriers.is_empty() {
        return Err(broken("a stream without a CHECKPOINT has no middle epoch"));
    }
    let (at, checkpoint) = barriers[barriers.len().div_ceil(2) - 1];
    let kill = Kill { class: KillClass::Source, epoch_id: checkpoint.sequence_id, index: KillIndex::At(at as u64), cut: Cut::Whole };
    Ok(Plan { kill: Some(kill), topology: PlanTopology::default(), tail: Tail::default() })
}

/// P4: what the recovering process reports, two instants of `CLOCK_MONOTONIC_RAW`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recovery {
    /// The call of the first pull after the restore.
    pub first_pull_ns: u64,
    /// The call of the pull that starts at the record of the kill.
    pub kill_pull_ns: u64,
}

impl Recovery {
    /// Finds both. An error when no pull starts at `kill_at`, or the run began at record 0 (PROOF-395).
    // @spec NC-GYM-CARD-PROOF-395
    pub fn of(pulls: &[Pull], kill_at: u64) -> Result<Recovery, ProofError> {
        let first = pulls.first().ok_or_else(|| broken("the recovery made no pull"))?;
        if first.at == 0 {
            return Err(broken("the run began at record 0 and recovered nothing"));
        }
        let kill = pulls.iter().find(|p| p.at == kill_at).ok_or_else(|| broken(format!("no pull of the recovery starts at record {kill_at}")))?;
        Ok(Recovery { first_pull_ns: first.called_ns, kill_pull_ns: kill.called_ns })
    }
    /// The report file of the recovering process.
    pub fn to_text(&self) -> String {
        format!("first_pull\t{}\nkill_pull\t{}\n", self.first_pull_ns, self.kill_pull_ns)
    }
    /// Reads it.
    pub fn parse(text: &str) -> Option<Recovery> {
        let (first, kill) = text.strip_prefix("first_pull\t")?.strip_suffix('\n')?.split_once("\nkill_pull\t")?;
        Some(Recovery { first_pull_ns: first.parse().ok()?, kill_pull_ns: kill.parse().ok()? })
    }
}

/// P1 and P5 of one run (PROOF-389, PROOF-396).
// @spec NC-GYM-CARD-PROOF-389, NC-GYM-CARD-PROOF-396
pub fn whole_values(authorizations: u64, records: u64, wall_ns: u64, user_ticks: u64, system_ticks: u64) -> Result<Values, ProofError> {
    let per_thousand = |ticks: u64| {
        let us = u128::from(ticks) * u128::from(1_000_000 / TICKS_PER_SECOND);
        let share = (us * 1_000).checked_div(u128::from(authorizations));
        share.and_then(|v| u64::try_from(v).ok()).ok_or_else(|| broken("no authorizations to divide the CPU time by"))
    };
    Ok(Values::from([
        ("authorizations", per_second(authorizations, wall_ns)?),
        ("records", per_second(records, wall_ns)?),
        ("wall", wall_ns),
        ("cpu_user", per_thousand(user_ticks)?),
        ("cpu_system", per_thousand(system_ticks)?),
    ]))
}

/// P2(a) of one run (PROOF-390, PROOF-392).
// @spec NC-GYM-CARD-PROOF-390, NC-GYM-CARD-PROOF-392
pub fn decision_values(latencies: &[u64], clock_cost_ps: u64) -> Result<Values, ProofError> {
    let mut values = Values::from([("clock", clock_cost_ps)]);
    put(&mut values, latencies, &[("decision_p50", 500), ("decision_p99", 990), ("decision_p999", 999), ("decision_max", 1_000)], "decision_n")?;
    Ok(values)
}

/// P2(b) of one run, at batch size 1 or at the default (PROOF-391).
// @spec NC-GYM-CARD-PROOF-391
pub fn answer_values(latencies: &[u64], batch_of_one: bool) -> Result<Values, ProofError> {
    let mut values = Values::new();
    if batch_of_one {
        let keys = [("answer_one_p50", 500), ("answer_one_p99", 990), ("answer_one_p999", 999), ("answer_one_max", 1_000)];
        put(&mut values, latencies, &keys, "answer_one_n")?;
    } else {
        let keys = [("answer_default_p50", 500), ("answer_default_p99", 990), ("answer_default_p999", 999), ("answer_default_max", 1_000)];
        put(&mut values, latencies, &keys, "answer_default_n")?;
    }
    Ok(values)
}

/// P3 of one run (PROOF-393, PROOF-394).
// @spec NC-GYM-CARD-PROOF-393, NC-GYM-CARD-PROOF-394
pub fn pause_values(commits: &[u64], settlement: &SettlementPauses) -> Result<Values, ProofError> {
    let mut values = Values::new();
    put(&mut values, commits, &[("commit_p50", 500), ("commit_max", 1_000)], "commit_n")?;
    put(&mut values, &settlement.other, &[("settle_other_p50", 500), ("settle_other_max", 1_000)], "settle_other_n")?;
    put(&mut values, &settlement.cutting, &[("settle_cutting_p50", 500), ("settle_cutting_max", 1_000)], "settle_cutting_n")?;
    Ok(values)
}

/// P4 of one run, from the instant before the process was started (PROOF-395).
// @spec NC-GYM-CARD-PROOF-395
pub fn recovery_values(started_ns: u64, recovery: &Recovery) -> Result<Values, ProofError> {
    let since = |ns: u64| ns.checked_sub(started_ns).ok_or_else(|| broken("a pull before its process was started"));
    Ok(Values::from([("recovery_first", since(recovery.first_pull_ns)?), ("recovery_kill", since(recovery.kill_pull_ns)?)]))
}

/// Whether a finished process ran the whole stream: its `epochs.tsv` holds one `life` line, at epoch 0 and record 0,
/// and `epochs` closed epochs. A run over a finished directory prints the same digest and does no work (PROOF-389).
// @spec NC-GYM-CARD-PROOF-389
pub fn did_all_the_work(epochs_tsv: &str, epochs: u64) -> Result<(), ProofError> {
    let lives: Vec<&str> = epochs_tsv.lines().filter(|l| l.starts_with("life\t")).collect();
    let fresh = matches!(lives[..], [life] if life.split('\t').skip(2).eq(["0", "0"]));
    let closed = epochs_tsv.lines().filter(|l| l.starts_with("epoch\tclosed\t")).count() as u64;
    if fresh && closed == epochs {
        return Ok(());
    }
    Err(broken(format!("not a run of the whole stream: lives {lives:?}, {closed} of {epochs} epochs closed")))
}

/// The engine's default batch size, which the section states.
pub const DEFAULT_BATCH: u64 = 4_096;

/// An error unless the pulls show the batch size the numbers are filed under (PROOF-391).
// @spec NC-GYM-CARD-PROOF-391, NC-GYM-CARD-PROOF-675
pub fn check_batches(timings: &[Timing], batch_of_one: bool) -> Result<(), ProofError> {
    let largest = timings.iter().filter_map(|t| if let Timing::Pulled { records, .. } = t { Some(*records) } else { None }).max();
    match (largest, batch_of_one) {
        (Some(1), true) | (Some(2..=DEFAULT_BATCH), false) => Ok(()),
        _ => Err(broken(format!("the largest pull of a run {} was {largest:?} records", if batch_of_one { "at batch size 1" } else { "at the default batch size" }))),
    }
}

/// User and system ticks between two readings of `children_ticks` (PROOF-396).
pub fn cpu_between(before: (u64, u64), after: (u64, u64)) -> Result<(u64, u64), ProofError> {
    let since = |b: u64, a: u64| a.checked_sub(b).ok_or_else(|| broken("the CPU time of the children went backwards"));
    Ok((since(before.0, after.0)?, since(before.1, after.1)?))
}

/// Adds the median, the maximum and the number of the samples, and further percentiles between them.
fn put(values: &mut Values, samples: &[u64], keys: &[(&'static str, u32)], n: &'static str) -> Result<(), ProofError> {
    for (key, permille) in keys {
        values.insert(key, percentile(samples, *permille).map_err(|e| broken(format!("{key}: {e}")))?);
    }
    values.insert(n, samples.len() as u64);
    Ok(())
}
