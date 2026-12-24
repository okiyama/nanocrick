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
}

impl Way {
    /// Both.
    pub const ALL: [Way; 2] = [Way::FailedSync, Way::Kill];
    /// `<stream>:unsynced-image:failed-sync` or `<stream>:unsynced-image:kill`.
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

/// Runs one way into the break and every cut after it.
pub fn run_unsynced(_stream: &SweepStream, _reference: &Reference, _way: Way, _programs: Programs<'_>, _limit: Duration) -> CaseResult {
    todo!()
}

/// The line of a case: `<id>: shows B-072 of BREAKS.md`, or `does not show` when it failed (PROOF-1119).
pub fn shows(_result: &CaseResult) -> String {
    todo!()
}
