// lane: proof-errors
//! The streams, the runs without errors and the cases they fix (`proof-design.md` §6.6).

use super::files::{After, CallMade, Fault, Files, Kind};
use super::Subject;
use crate::proof::fixtures::Fixture;
use crate::proof::sim::runner::{Baseline, SweepStream};
use crate::proof::sim::tally::{CaseResult, Plan};
use crate::proof::{ProofError, Scale};
use std::time::Duration;

/// The names of the streams at a scale (PROOF-935, PROOF-936).
pub fn streams(_scale: Scale) -> Vec<&'static str> {
    todo!()
}

/// The parameters and mutations of a stream of this suite (PROOF-935).
pub fn stream_fixture(_name: &str) -> Option<Fixture> {
    todo!()
}

/// What a stream lacks to show anything about payments and dead letters (PROOF-1113).
pub fn stream_gaps(_name: &str, _payments: usize, _dead_letters: usize) -> Vec<String> {
    todo!()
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
pub fn reference(_stream: &SweepStream, _subject: &dyn Subject, _limit: Duration) -> Result<Reference, ProofError> {
    todo!()
}

/// What makes the runs without errors unfit to be attacked (PROOF-950, PROOF-1114).
pub fn run_gaps(_reference: &Reference) -> Vec<String> {
    todo!()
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
pub fn error_cases(_stream: &str, _reference: &Reference, _scale: Scale) -> Vec<ErrorCase> {
    todo!()
}

/// The two splits a case is counted in: `<kind> <fault>, one stage` or `, several stages`, and `, works again` or
/// `, keeps failing`.
pub fn splits_of(_case: &ErrorCase) -> [String; 2] {
    todo!()
}

/// The errors the calls of the runs without errors fix for each count of both splits, computed apart from the list of
/// cases. The plans of several streams add up (PROOF-949).
pub fn planned_splits(_reference: &Reference, _scale: Scale) -> Plan {
    todo!()
}

/// Each count of a split that is 0 or not as planned (PROOF-949).
pub fn split_gaps(_results: &[CaseResult], _plan: &Plan) -> Vec<String> {
    todo!()
}
