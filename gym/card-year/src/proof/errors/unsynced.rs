// lane: proof-errors
//! B-072: an image that was never synced is trusted at a restart (`proof-design.md` §6.6, *A known break*).

use super::cases::Reference;
use super::Subject;
use crate::proof::sim::runner::SweepStream;
use crate::proof::sim::tally::CaseResult;
use std::time::Duration;

/// How the first run leaves an image that is complete and not durable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// The closing sync of its first commit in place fails without effect.
    FailedSync,
    /// It is killed after the header write of that commit.
    Kill,
    /// The directory sync of its second creation fails without effect.
    FailedDirectorySync,
}

impl Way {
    /// Every one.
    pub const ALL: [Way; 3] = [Way::FailedSync, Way::Kill, Way::FailedDirectorySync];
    /// `<stream>:unsynced-image:<way>`.
    pub fn id(self, _stream: &str) -> String {
        todo!()
    }
}

/// The three programs of a case.
#[derive(Clone, Copy)]
pub struct Programs<'a> {
    /// The run that leaves the image.
    pub first: &'a dyn Subject,
    /// The run over it, during which the power fails.
    pub second: &'a dyn Subject,
    /// The restart after the cut.
    pub restart: &'a dyn Subject,
}

/// Runs one way into the break and every cut after it. The one note of the result is the line that says whether the case
/// shows B-072 (PROOF-1119).
pub fn run_unsynced(_stream: &SweepStream, _reference: &Reference, _way: Way, _programs: Programs<'_>, _limit: Duration) -> CaseResult {
    todo!()
}
