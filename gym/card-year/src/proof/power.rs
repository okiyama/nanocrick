// lane: proof-sim
//! The in-memory file system that forgets unsynced writes, and its sweep (`proof-design.md` §6.4). The model is
//! [`model`]; the runs are judged by [`super::sim::judge`].

pub mod model;

use super::schedule::Timeline;
use super::sim::judge::Observed;
use super::sim::runner::{Baseline, SweepStream};
use super::sim::tally::CaseResult;
use super::sim::Executor;
use super::{ProofError, Scale, SuiteContext, SuiteReport};
use model::{Call, Keep, LostWrites, Syncs};
use nanocrick::{NcError, WireRecord};
use nc_dst::scenario::Outputs;
use std::ops::RangeInclusive;
use std::sync::Arc;
use std::time::Duration;

/// The restart resumed from an epoch the cut allows (PROOF-351, PROOF-352).
pub const SURVIVOR: &str = "survivor-allowed";
/// Every restart of the first control refused or finished with the right outputs (PROOF-356).
pub const SHORT_OR_RIGHT: &str = "control-short-or-right";

/// `attack power` (PROOF-342 to PROOF-358, PROOF-509 to PROOF-514).
pub fn power(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}

/// The streams of a scale (PROOF-342, PROOF-343).
pub fn streams(scale: Scale) -> Vec<&'static str> {
    let _ = scale;
    todo!()
}

/// The sweep and its two controls (§6.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// The sweep.
    Sweep,
    /// Sinks neither created nor their directory synced before the first record.
    NamesNotSynced,
    /// `sync_data` and sink `sync` make nothing durable.
    SyncsIgnored,
}

impl Variant {
    /// The kind of fault its cuts are counted under (PROOF-514).
    pub const fn fault(self) -> &'static str {
        match self {
            Variant::Sweep => "power cut",
            Variant::NamesNotSynced => "power cut, control: names not synced",
            Variant::SyncsIgnored => "power cut, control: syncs ignored",
        }
    }
    /// What its model makes of a sync.
    pub const fn syncs(self) -> Syncs {
        match self {
            Variant::SyncsIgnored => Syncs::Ignored,
            _ => Syncs::Honest,
        }
    }
}

/// One cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerCase {
    /// `<stream>:<variant>:<call>:<keep>`.
    pub id: String,
    /// The sweep or a control.
    pub variant: Variant,
    /// The power fails when this call, counted from 0 after the preparation, has taken effect.
    pub cut: u64,
    /// What survives.
    pub keep: Keep,
}

/// The cuts of a variant over a run of `calls` calls (PROOF-349, PROOF-350, PROOF-512).
pub fn power_cases(stream: &str, variant: Variant, calls: u64, scale: Scale) -> Vec<PowerCase> {
    let _ = (stream, variant, calls, scale);
    todo!()
}

/// Creates both sinks and syncs their directory in the model, through `create_sinks` (PROOF-354).
pub fn prepare(files: &LostWrites) -> Result<(), NcError> {
    let _ = files;
    todo!()
}

/// The calls of an uncut run of a variant, those of the preparation not counted, and the run without faults.
pub struct Uncut {
    /// The calls.
    pub calls: Vec<Call>,
    /// Outputs and epochs.
    pub baseline: Baseline,
}

/// Makes the uncut run of a variant.
pub fn uncut(stream: &SweepStream, variant: Variant, limit: Duration) -> Result<Uncut, ProofError> {
    let _ = (stream, variant, limit);
    todo!()
}

/// The positions in the barrier list the restart may resume from after a cut at call `cut` (PROOF-351, PROOF-352).
/// A commit is open from the sync of the egress sink that precedes it until its last call has taken effect.
pub fn allowed_survivors(calls: &[Call], cut: u64) -> RangeInclusive<u64> {
    let _ = (calls, cut);
    todo!()
}

/// Enters [`SURVIVOR`].
pub fn judge_survivor(allowed: RangeInclusive<u64>, timeline: &Timeline, observed: &Observed, result: &mut CaseResult) {
    let _ = (allowed, timeline, observed, result);
    todo!()
}

/// Enters [`SHORT_OR_RIGHT`] for a restart of the first control.
pub fn judge_short_or_right(expected: &Outputs, observed: &Observed, result: &mut CaseResult) {
    let _ = (expected, observed, result);
    todo!()
}

/// What a cut led to.
#[derive(Clone, Debug)]
pub struct PowerOutcome {
    /// The variant.
    pub variant: Variant,
    /// The case. For `SyncsIgnored` it holds the cut alone: what the restart broke is [`PowerOutcome::broke`].
    pub result: CaseResult,
    /// The restart failed with `NC-E-SINK-SHORT`.
    pub sink_short: bool,
    /// The restart broke a requirement of the sweep.
    pub broke: bool,
}

/// Runs, cuts, restarts and judges one case.
pub fn run_case(stream: &SweepStream, uncut: &Uncut, case: &PowerCase, limit: Duration) -> PowerOutcome {
    let _ = (stream, uncut, case, limit);
    todo!()
}

/// Every case of a variant over a stream.
pub fn sweep(stream: &SweepStream, uncut: &Uncut, variant: Variant, scale: Scale, executor: Executor<PowerCase, PowerOutcome>) -> Vec<PowerOutcome> {
    let _ = (stream, uncut, variant, scale, executor);
    todo!()
}

/// What a control failed to show (PROOF-355, PROOF-357). Always empty for the sweep.
pub fn control_gaps(variant: Variant, outcomes: &[PowerOutcome]) -> Vec<String> {
    let _ = (variant, outcomes);
    todo!()
}

/// The stream without its first CHECKPOINT (PROOF-355).
pub fn without_first_checkpoint(records: &[WireRecord]) -> Arc<[WireRecord]> {
    let _ = records;
    todo!()
}

/// Why the edited stream cannot show a lost sink: its first commit counts no egress record (PROOF-513).
pub fn first_commit_gap(timeline: &Timeline) -> Option<String> {
    let _ = timeline;
    todo!()
}
