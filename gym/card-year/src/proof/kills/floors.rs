// lane: proof-kill
//! Where the kills of each rules version landed, and how many must (`proof-design.md` §5.5, *A floor for each rules version*).

use super::super::life::Phase;
use super::super::parent::KillRun;
use super::super::{Scale, SuiteReport};
use super::KillCase;

/// The places a kill can land in, in the order of the tables here.
pub(crate) const PLACES: [(Phase, &str); 6] = [
    (Phase::Commit, "commit"),
    (Phase::Restore, "restore"),
    (Phase::Source, "source"),
    (Phase::Egress, "egress"),
    (Phase::Dlq, "dlq"),
    (Phase::Tick, "tick"),
];

/// The kills of rules versions 1 and 2 that landed in each place when the suite was measured at `fast`, `release` and `long`.
pub(crate) const MEASURED: [[[u64; 6]; 3]; 2] = [[[0; 6]; 3]; 2];

/// The least number of kills of a version in a place: half of what was measured, and at least 1.
pub(crate) fn floor(_version: u32, _place: usize, _scale: Scale) -> u64 {
    todo!()
}

/// The kills counted, by rules version and place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Landings(pub [[u64; 6]; 2]);

impl Landings {
    /// Adds the kills of a run, unless its case is one of those aimed at a payment.
    pub(crate) fn add(&mut self, _case: &KillCase, _run: &KillRun) {
        todo!()
    }
}

/// Prints the count and the floor of each version and place, and enters the check of each.
pub(crate) fn judge(_report: &mut SuiteReport, _landings: &Landings) {
    todo!()
}

/// The name of the check of a version and a place.
pub(crate) fn name(version: u32, place: &str) -> String {
    format!("rules version {version}: enough kills landed in the phase {place}")
}
