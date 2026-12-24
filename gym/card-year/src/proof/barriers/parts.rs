// lane: proof-barriers
//! The parts of the suite and what is asked of them together (`proof-design.md` §5.6): the streams of rules version 1
//! and those of version 2 in one stage, and a selection of both in every other partition.

use super::{Case, ProofError, Run, Scale, SuiteReport, Target};

/// The partitions other than the default one.
pub(crate) const PARTITIONS: [&[u64]; 3] = [&[2, 1], &[1, 2], &[1, 1, 1]];

/// The assertion that a life ran in the partition of its case (PROOF-1108).
pub const PARTITION: &str = "each life ran in the partition of its case";
/// The assertion that some recovery started from the attacked image (PROOF-893).
pub const LOADED: &str = "a recovery started from the attacked image";
/// The assertion that every restore call was killed over an uncredited payment (PROOF-1105).
pub const RESTORED: &str = "every restore call was killed over an uncredited payment";
/// Begins the name of the assertion with a floor for each rules version and partition (PROOF-899).
pub const ALL_LANDED: &str = "every kill landed";

/// A part of the suite. Its cases share streams, a partition and the rules by which they are chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// Rules version 1 in one stage.
    Base,
    /// Rules version 2 in one stage.
    Payments,
    /// Streams of both versions in this partition.
    Partition(&'static [u64]),
}

impl Part {
    /// The id `--case` takes for a case of this part.
    pub(crate) fn id(self, _case: &Case) -> String {
        todo!("the case id with its partition")
    }
}

/// Runs every part of the suite.
pub(crate) fn run_parts<T: Target>(_target: &T, _scale: Scale) -> Result<Vec<Run>, ProofError> {
    todo!("all parts")
}

/// The report over all parts, with the counts and floors by rules version and by partition.
pub(crate) fn whole(_runs: &[Run]) -> SuiteReport {
    todo!("the report over all parts")
}

/// The least number of cases whose kills all landed, for `rules version <n>` and `partition <sizes>`; `None` for any
/// other group.
pub(crate) fn floor(_group: &str, _scale: Scale) -> Option<u64> {
    todo!("the floors")
}

/// Runs the suite over a target, or the one case `case`, and reports it.
pub fn attack<T: Target>(_target: &T, _scale: Scale, _case: Option<&str>) -> Result<SuiteReport, ProofError> {
    todo!("the suite over all its parts")
}
