// lane: proof-errors
//! The streams, the runs without errors and the cases they fix (`proof-design.md` §6.6).

use super::files::{After, CallMade, Fault, Files, Kind, DLQ, EGRESS};
use super::{outputs, Order, Ran, Subject};
use crate::proof::fixtures::{fixture, Fixture};
use crate::proof::sim::cases::{epoch_id, middle};
use crate::proof::sim::runner::{baseline, Baseline, Ending, SweepStream, PARTITIONS};
use crate::proof::sim::tally::{CaseResult, Plan};
use crate::proof::{ProofError, Scale};
use crate::world::{mutation_kinds, MutationRequest, PaymentParams, Rules, WorldParams};
use nanocrick::StopReason;
use nc_datagen::{splitmix64_once, SplitMix64};
use nc_dst::scenario::{differing, image_paths};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

/// The names of the streams at a scale (PROOF-935, PROOF-936).
// @spec NC-GYM-CARD-PROOF-935, NC-GYM-CARD-PROOF-936
pub fn streams(scale: Scale) -> Vec<&'static str> {
    let mut names = vec!["hostile-short", "hostile-short-v2"];
    if scale >= Scale::Release {
        names.extend(["short", "short-v2"]);
    }
    names
}

/// The parameters and mutations of a stream of this suite (PROOF-935).
// @spec NC-GYM-CARD-PROOF-935, NC-GYM-CARD-PROOF-936
pub fn stream_fixture(name: &str) -> Option<Fixture> {
    let mutations = match name {
        "short" | "hostile-short" => return fixture(name),
        "short-v2" => None,
        "hostile-short-v2" => Some(MutationRequest { seed: 1, kinds: mutation_kinds(2).iter().map(|kind| (kind.to_string(), 1)).collect() }),
        _ => return None,
    };
    // Nearly every payment comes 21 days before its due day, so that eight days hold some.
    let mut payment_lead_weights = vec![1; 21];
    payment_lead_weights.push(1_000_000);
    let params = WorldParams {
        rules: Rules::V2(PaymentParams { payment_split_permille: 500, payment_lead_weights, ..PaymentParams::default() }),
        cycle_day_min: 2,
        cycle_day_max: 4,
        ..fixture("short")?.params
    };
    Some(Fixture { name: name.to_owned(), params, mutations })
}

/// What a stream lacks to show anything about payments and dead letters (PROOF-1113).
// @spec NC-GYM-CARD-PROOF-1113
pub fn stream_gaps(name: &str, payments: usize, dead_letters: usize) -> Vec<String> {
    let lacking = [(name.ends_with("-v2") && payments == 0, "no accepted payment"), (name.starts_with("hostile") && dead_letters == 0, "no dead letter")];
    lacking.into_iter().filter(|(lacks, _)| *lacks).map(|(_, what)| format!("{name}: the stream holds {what}")).collect()
}

/// One of the three runs of a stream that are attacked.
#[derive(Clone, Debug)]
pub struct AttackedRun {
    /// The position in the barrier list it starts from, 0 for record 0.
    pub from: u64,
    /// The files it finds.
    pub left: Files,
    /// Its calls in each partition of `PARTITIONS`, from the first one of the start.
    pub calls: Vec<Vec<CallMade>>,
}

/// The runs without errors.
#[derive(Clone, Debug)]
pub struct Reference {
    /// Outputs and epochs.
    pub baseline: Baseline,
    /// From record 0, from epoch 1 and from the middle epoch.
    pub runs: Vec<AttackedRun>,
}

/// Makes the runs without errors.
// @spec NC-GYM-CARD-PROOF-937
pub fn reference(stream: &SweepStream, subject: &dyn Subject, limit: Duration) -> Result<Reference, ProofError> {
    // Epochs and headers come from the simulator's log; the files here have to end with the same bytes.
    let baseline = baseline(stream, limit)?;
    let mut runs = Vec::new();
    for from in [0, 1, middle(baseline.timeline.epochs.len() as u64)] {
        let left = if from == 0 { Files::new() } else { stopped(stream, subject, epoch_id(&baseline, from), from, limit)? };
        let mut calls = Vec::new();
        for partition in PARTITIONS {
            let files = left.next_process();
            let ran = subject.run(&files, stream, &Order { partition, stop_at: None, limit });
            let differ = differing(&baseline.outputs, &outputs(&files));
            if !finished(&ran) || !differ.is_empty() {
                let what = format!("{}: the run without errors from position {from} in {partition:?} ended with {:?} and differs in {differ:?}", stream.name, ran.ending);
                return Err(ProofError::new(1, what));
            }
            calls.push(files.calls());
        }
        runs.push(AttackedRun { from, left, calls });
    }
    Ok(Reference { baseline, runs })
}

/// Whether a run reached the end of the stream.
pub(super) fn finished(ran: &Ran) -> bool {
    matches!(&ran.ending, Ending::Returned(report) if report.stop == StopReason::EndOfStream)
}

/// The files of a run that stopped at an epoch, with a tail in both sinks: three records and part of a fourth, as an
/// interrupted append leaves them.
// @spec NC-GYM-CARD-PROOF-1114
fn stopped(stream: &SweepStream, subject: &dyn Subject, id: u64, from: u64, limit: Duration) -> Result<Files, ProofError> {
    let files = Files::new();
    let ran = subject.run(&files, stream, &Order { partition: PARTITIONS[1], stop_at: Some(id), limit });
    if !matches!(&ran.ending, Ending::Returned(report) if report.stop == StopReason::StopAtEpoch(id)) {
        return Err(ProofError::new(1, format!("{}: the run did not stop at epoch {id}: {:?}", stream.name, ran.ending)));
    }
    let mut draws = SplitMix64::new(splitmix64_once(from));
    for sink in [EGRESS, DLQ] {
        let tail: Vec<u8> = (0..53).flat_map(|_| draws.next().to_le_bytes()).collect();
        files.append_durable(Path::new(sink), &tail);
    }
    Ok(files.next_process())
}

/// What makes the runs without errors unfit to be attacked (PROOF-950, PROOF-1114).
// @spec NC-GYM-CARD-PROOF-950, NC-GYM-CARD-PROOF-1114
pub fn run_gaps(reference: &Reference) -> Vec<String> {
    let epochs = &reference.baseline.timeline.epochs;
    let mut gaps = Vec::new();
    for AttackedRun { from, left, calls } in &reference.runs {
        for (made, partition) in calls.iter().zip(PARTITIONS).filter(|(made, _)| **made != calls[0]) {
            let at = made.iter().zip(&calls[0]).take_while(|(a, b)| a == b).count();
            gaps.push(format!("the run from position {from} makes other calls in the partition {partition:?} than in one stage, from call {at} on"));
        }
        let commits = complete_commits(&calls[0]);
        if from + commits != epochs.len() as u64 {
            gaps.push(format!("the calls of the run from position {from} hold {commits} complete commits, required those of the epochs up to {}", epochs.len()));
        }
        if !calls[0].iter().rev().map(|c| c.kind).take(2).eq([Kind::DlqSync, Kind::EgressSync]) {
            gaps.push(format!("the calls of the run from position {from} do not end with the syncs of egress and DLQ"));
        }
        let Some(epoch) = from.checked_sub(1).and_then(|i| epochs.get(i as usize)) else { continue };
        for (sink, counted) in [(EGRESS, epoch.egress), (DLQ, epoch.dlq)] {
            let records = left.read(Path::new(sink)).map_or(0, |bytes| bytes.len() as u64 / 128);
            if records <= counted {
                gaps.push(format!("the run from position {from} finds {records} records in {sink}, of which its image counts {counted}: no tail"));
            }
        }
    }
    gaps
}

/// Whether a call puts the image of an epoch in place: the header write of a commit in place, or a rename onto an image.
pub(super) fn installs(call: &CallMade) -> bool {
    call.kind == Kind::Rename && image_paths().contains(&call.path) || writes_header(call)
}

/// Whether a call writes the header of an image in place.
pub(super) fn writes_header(call: &CallMade) -> bool {
    call.kind == Kind::WriteAt && call.offset == 0 && call.path.extension().is_none_or(|e| e != "tmp")
}

/// The commits whose image was put in place and then synced.
fn complete_commits(calls: &[CallMade]) -> u64 {
    calls.windows(2).filter(|pair| installs(&pair[0]) && matches!(pair[1].kind, Kind::SyncData | Kind::SyncDir)).count() as u64
}

/// One error at one call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorCase {
    /// `<stream>:from-<from>:<call>:<kind>:<fault>:<after>:<partition>`.
    pub id: String,
    /// The run that is attacked.
    pub from: u64,
    /// The number of the call in that run.
    pub call: u64,
    pub kind: Kind,
    pub fault: Fault,
    pub after: After,
    pub partition: &'static [usize],
}

/// Every case of a stream (PROOF-937, PROOF-938, PROOF-941, PROOF-1117).
// @spec NC-GYM-CARD-PROOF-937, NC-GYM-CARD-PROOF-938, NC-GYM-CARD-PROOF-941, NC-GYM-CARD-PROOF-1117
pub fn error_cases(stream: &str, reference: &Reference, scale: Scale) -> Vec<ErrorCase> {
    let mut numbers: BTreeMap<Kind, usize> = BTreeMap::new();
    let mut cases = Vec::new();
    for run in &reference.runs {
        for (call, CallMade { kind, .. }) in run.calls[0].iter().enumerate() {
            let number = numbers.entry(*kind).or_default();
            let n = *number;
            *number += 1;
            let partitions = if scale == Scale::Long { PARTITIONS.to_vec() } else { vec![PARTITIONS[n % 4]] };
            let afters = match scale {
                Scale::Fast if (n + n / 4) % 2 == 0 => vec![After::WorksAgain],
                Scale::Fast => vec![After::KeepsFailing],
                _ => vec![After::WorksAgain, After::KeepsFailing],
            };
            for &fault in kind.faults() {
                for &after in &afters {
                    for &partition in &partitions {
                        let stages: Vec<String> = partition.iter().map(usize::to_string).collect();
                        let id = format!("{stream}:from-{}:{call}:{}:{}:{}:{}", run.from, kind.name(), fault.name(), after.name(), stages.join(","));
                        cases.push(ErrorCase { id, from: run.from, call: call as u64, kind: *kind, fault, after, partition });
                    }
                }
            }
        }
    }
    cases
}

const ONE_STAGE: &str = "one stage";
const SEVERAL_STAGES: &str = "several stages";
const WORKS: &str = "works again";
const FAILS: &str = "keeps failing";

fn split(kind: Kind, fault: Fault, side: &str) -> String {
    format!("{} {}, {side}", kind.name(), fault.name())
}

/// The two splits a case is counted in: `<kind> <fault>, one stage` or `, several stages`, and `, works again` or
/// `, keeps failing`.
pub fn splits_of(case: &ErrorCase) -> [String; 2] {
    let stages = if case.partition.len() == 1 { ONE_STAGE } else { SEVERAL_STAGES };
    let after = if case.after == After::WorksAgain { WORKS } else { FAILS };
    [stages, after].map(|side| split(case.kind, case.fault, side))
}

/// The errors the calls of the runs without errors fix for each count of both splits, computed apart from the list of
/// cases. The plans of several streams add up (PROOF-949).
// @spec NC-GYM-CARD-PROOF-949
pub fn planned_splits(reference: &Reference, scale: Scale) -> Plan {
    let mut plan = Plan::new();
    for kind in Kind::ALL {
        let calls = reference.runs.iter().flat_map(|r| &r.calls[0]).filter(|c| c.kind == kind).count() as u64;
        // Of eight calls in a row half work again; of a rest of 0 to 7 calls so many.
        let half = calls / 8 * 4 + [0, 1, 1, 2, 2, 2, 3, 3][(calls % 8) as usize];
        let (one, several, works, fails) = match scale {
            Scale::Fast => (calls.div_ceil(4), calls - calls.div_ceil(4), half, calls - half),
            Scale::Release => (2 * calls.div_ceil(4), 2 * (calls - calls.div_ceil(4)), calls, calls),
            Scale::Long => (2 * calls, 6 * calls, 4 * calls, 4 * calls),
        };
        for &fault in kind.faults() {
            for (side, count) in [(ONE_STAGE, one), (SEVERAL_STAGES, several), (WORKS, works), (FAILS, fails)] {
                plan.insert(split(kind, fault, side), count);
            }
        }
    }
    plan
}

/// Each count of a split that is 0 or not as planned (PROOF-949).
// @spec NC-GYM-CARD-PROOF-949
pub fn split_gaps(results: &[CaseResult], plan: &Plan) -> Vec<String> {
    let mut landed: BTreeMap<&str, u64> = BTreeMap::new();
    for (split, _) in results.iter().flat_map(|r| &r.faults).filter(|(_, landed)| *landed) {
        *landed.entry(split).or_default() += 1;
    }
    let gap = |(split, planned): (&String, &u64)| {
        let landed = landed.get(split.as_str()).copied().unwrap_or(0);
        (landed == 0 || landed != *planned).then(|| format!("{split}: the calls of the runs without errors fix {planned} errors, {landed} landed; required as many and at least one"))
    };
    plan.iter().filter_map(gap).collect()
}
