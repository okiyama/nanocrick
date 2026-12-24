// lane: proof-sim
//! What both sweeps count for each stream and each rules version by itself (`proof-design.md` §6.5).

use super::tally::CaseResult;
use crate::proof::{Scale, Suite};

/// The results of a suite over one stream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StreamRun {
    /// The stream.
    pub stream: String,
    /// Its rules version.
    pub rules_version: u32,
    /// Its cases.
    pub results: Vec<CaseResult>,
}

/// A stream a suite has to run over, and the kinds of fault it has to make there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Required {
    /// The stream.
    pub stream: &'static str,
    /// Its rules version.
    pub rules_version: u32,
    /// The kinds of fault, as the results name them.
    pub kinds: Vec<String>,
}

/// The streams and kinds of a scale, written out apart from the lists the cases are planned from.
pub fn required(_suite: Suite, _scale: Scale) -> Vec<Required> {
    todo!("PROOF-877")
}

/// Each required stream that is missing, and each kind over one that did not land as often as planned or never.
pub fn stream_gaps(_suite: Suite, _scale: Scale, _runs: &[StreamRun]) -> Vec<String> {
    todo!("PROOF-877")
}

/// The floor of each assertion over the streams of rules version 2.
pub fn floors(_suite: Suite, _scale: Scale) -> &'static [(&'static str, u64)] {
    todo!("PROOF-876")
}

/// Each assertion that the streams of rules version 2 evaluated less often than its floor.
pub fn floor_gaps(_suite: Suite, _scale: Scale, _runs: &[StreamRun]) -> Vec<String> {
    todo!("PROOF-876")
}

/// The shares of tears that have to show, at each rules version by itself.
pub fn version_trace_gaps(_runs: &[StreamRun]) -> Vec<String> {
    todo!("PROOF-848")
}

/// The lines with the counts of each rules version.
pub fn version_notes(_runs: &[StreamRun]) -> Vec<String> {
    todo!("PROOF-875")
}

/// The lines with the invariants that were skipped on the final images of each stream.
pub fn skipped_notes(_runs: &[StreamRun]) -> Vec<String> {
    todo!("PROOF-888")
}
