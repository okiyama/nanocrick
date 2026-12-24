// lane: run-start
//! What `start` returns for a run the engine finished (`engine-design.md` §5.1, §5.5).

use nanocrick::{RunReport, StopReason};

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
