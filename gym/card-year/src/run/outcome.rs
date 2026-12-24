// lane: run-start
//! What `start` returns for a run the engine finished (`engine-design.md` §5.1, §5.5).

use super::{Expected, Options};
use nanocrick::{NcError, RunReport, StopReason};
use std::path::Path;

#[cfg(test)]
mod tests;

/// The engine's report, where the run began, and the verdict of the end checks (§5.5; RUN-079, RUN-092).
#[derive(Clone, Debug)]
pub struct Outcome {
    /// The engine's report, unchanged.
    pub report: RunReport,
    /// Where the run began, as the engine used it.
    pub resume: ResumePoint,
    /// The end checks.
    pub verdict: Verdict,
}

/// The epoch a run starts from and the first record it processes; all zero and `false` for a fresh start
/// (§5.4; RUN-075 to RUN-078, RUN-128).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResumePoint {
    /// Whether the engine restored an image.
    pub resumed: bool,
    /// The epoch of that image.
    pub epoch: u64,
    /// The index of the first record processed.
    pub first_record: u64,
}

/// The result of the end checks (§5.5; RUN-080 to RUN-092, RUN-130, RUN-131).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Every check made held.
    Pass,
    /// Never empty; one entry for each failed check, in the order of `EndCheck`.
    Fail(Vec<FailedCheck>),
}

/// One failed end check (RUN-091).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FailedCheck {
    /// Which check.
    pub check: EndCheck,
    /// The value required.
    pub required: EndValue,
    /// The value found.
    pub found: EndValue,
}

/// The end checks of §5.5, in the order a verdict lists them (RUN-130).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndCheck {
    /// The run stopped where it had to.
    Stop,
    /// First record plus `records_in` is the length of the ingress.
    RecordsRead,
    /// The newest valid image covers everything before the final END_OF_STREAM.
    LastCommit,
    /// `Expected::last_epoch`.
    LastEpoch,
    /// `Expected::egress_records`.
    EgressRecords,
    /// `Expected::dead_letters`.
    DeadLetters,
}

/// A value required or found by an end check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndValue {
    /// A count, an offset or an epoch.
    Number(u64),
    /// Why the run stopped.
    Stop(StopReason),
    /// `LastCommit` found no valid image (RUN-083).
    NoImage,
}

/// What the end checks compare the run with. A field that no check of the run needs is left at its
/// default and its file is not read (§5.5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct EndFacts {
    /// Records in `ingress.bin`.
    pub ingress_records: u64,
    /// `ingress_record_offset` of the valid image with the greatest epoch; `None` without a valid image.
    pub last_commit: Option<u64>,
    /// Records in `egress.bin`.
    pub egress_records: u64,
    /// Records in `dlq.bin`.
    pub dead_letters: u64,
}

/// Reads the plain files of the run directory that the end checks need (§5.5; RUN-132, RUN-133).
/// `ingress_records` is known from the start checks.
pub(super) fn read_end_facts(dir: &Path, options: &Options, expected: &Expected, ingress_records: u64) -> Result<EndFacts, NcError> {
    let _ = (dir, options, expected, ingress_records);
    todo!()
}

/// The verdict of the end checks, from values alone (§5.5; RUN-080 to RUN-091, RUN-130, RUN-131).
pub(super) fn judge(options: &Options, expected: &Expected, report: &RunReport, resume: &ResumePoint, facts: &EndFacts) -> Verdict {
    let _ = (options, expected, report, resume, facts);
    todo!()
}
