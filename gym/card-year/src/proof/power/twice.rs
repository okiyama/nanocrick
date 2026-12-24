// lane: proof-sim
//! The second power cut, during the recovery from a first one (`proof-design.md` §6.4).

use super::model::{Call, Keep, LostWrites};
use super::{PowerCase, Uncut};
use crate::proof::sim::runner::SweepStream;
use crate::proof::sim::tally::{CaseResult, Plan};
use crate::proof::{ProofError, Scale};
use std::ops::RangeInclusive;
use std::time::Duration;

/// The kind of fault second cuts are counted under.
pub const FAULT: &str = "second power cut";

/// The streams, one for each rules version.
pub const STREAMS: [&str; 2] = ["hostile-short", crate::proof::sim::payments::SHORT_PAYMENTS];

/// The first cuts of a stream (PROOF-881, PROOF-882). The id of one is `<stream>:twice:<call>:<keep>`.
pub fn first_cuts(_stream: &str, _uncut: &Uncut, _scale: Scale) -> Vec<PowerCase> {
    todo!("PROOF-881, PROOF-882")
}

/// The recovery from a first cut, as it goes when it is not cut itself.
#[derive(Clone, Debug)]
pub struct Recovery {
    /// The first cut.
    pub first: PowerCase,
    /// The files it left.
    pub left: LostWrites,
    /// The position of the epoch the recovery resumes from.
    pub resumed: u64,
    /// Its calls: from the first one of the start to the last storage call of the first commit, or all of them.
    pub calls: Vec<Call>,
    /// Whether it makes a commit.
    pub commits: bool,
    /// It finds a savepoint file that `validate_bytes` rejects.
    pub damaged: bool,
    /// It finds more egress records than the epoch it resumes from counts.
    pub longer_egress: bool,
    /// It finds more dead letters than that.
    pub longer_dlq: bool,
}

/// Makes a first cut and the recovery from it.
pub fn recovery(_stream: &SweepStream, _uncut: &Uncut, _first: &PowerCase, _limit: Duration) -> Result<Recovery, ProofError> {
    todo!("PROOF-880")
}

/// One second cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwiceCase {
    /// `<stream>:twice:<first call>:<keep>:<second call>:<keep>`.
    pub id: String,
    /// The power fails again when this call of the recovery has taken effect.
    pub cut: u64,
    /// What survives.
    pub keep: Keep,
}

/// The second cuts of a recovery.
pub fn second_cuts(_recovery: &Recovery, _scale: Scale) -> Vec<TwiceCase> {
    todo!("PROOF-880, PROOF-882")
}

/// The positions the third run may resume from after a second cut at call `cut`.
pub fn allowed(_recovery: &Recovery, _cut: u64) -> RangeInclusive<u64> {
    todo!("PROOF-883")
}

/// What a second cut took of the effects of the recovery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SecondLoss {
    /// Content of a savepoint file.
    pub image: bool,
    /// The cutting of a sink: its tail is back.
    pub tail: bool,
    /// An egress record that a push of the recovery wrote.
    pub egress: bool,
    /// Such a dead letter.
    pub dlq: bool,
}

/// What a case led to.
#[derive(Clone, Debug)]
pub struct TwiceOutcome {
    /// The rules version of its stream.
    pub rules_version: u32,
    /// The case, with the partitions of its three runs.
    pub result: CaseResult,
    /// What the recovery found, as in [`Recovery`].
    pub damaged: bool,
    /// As in [`Recovery`].
    pub longer_egress: bool,
    /// As in [`Recovery`].
    pub longer_dlq: bool,
    /// What the second cut took.
    pub loss: SecondLoss,
}

/// What a test does to the files before a run of a case. The suite does nothing.
#[derive(Clone, Copy)]
pub struct Between<'a> {
    /// Before the recovery that is cut.
    pub recovery: &'a (dyn Fn(&LostWrites) + Sync),
    /// Before the third run.
    pub third: &'a (dyn Fn(&LostWrites) + Sync),
}

impl Between<'_> {
    /// Nothing.
    pub const NOTHING: Between<'static> = Between { recovery: &|_| {}, third: &|_| {} };
}

/// Runs one case and judges its third run.
pub fn run_twice(_stream: &SweepStream, _uncut: &Uncut, _recovery: &Recovery, _case: &TwiceCase, _between: Between<'_>, _limit: Duration) -> TwiceOutcome {
    todo!("PROOF-880, PROOF-883, PROOF-884, PROOF-1124")
}

/// Where the first cuts are not the ones the calls of the uncut run fix.
pub fn first_gaps(_stream: &str, _uncut: &Uncut, _scale: Scale, _firsts: &[PowerCase]) -> Vec<String> {
    todo!("PROOF-1122")
}

/// Why the calls noted of a recovery are not all of them.
pub fn recovery_gap(_recovery: &Recovery) -> Option<String> {
    todo!("PROOF-1123")
}

/// How many second cuts the recoveries fix, by the id of the first cut.
pub fn planned(_recoveries: &[Recovery], _scale: Scale) -> Plan {
    todo!("PROOF-885")
}

/// The first cut in the id of a case, the group of [`planned`].
pub fn group(_result: &CaseResult) -> String {
    todo!("PROOF-885")
}

/// What no landed second cut found, at each rules version.
pub fn found_gaps(_outcomes: &[TwiceOutcome]) -> Vec<String> {
    todo!("PROOF-886")
}

/// What no second cut took, at each rules version.
pub fn loss_gaps(_outcomes: &[TwiceOutcome]) -> Vec<String> {
    todo!("PROOF-1121")
}
