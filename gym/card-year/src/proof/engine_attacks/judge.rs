// lane: proof-attacks
//! The assertions of the engine attacks, and the proof that each was evaluated (`proof-design.md` §1.3, §10).

use super::super::{Scale, SuiteReport};
use super::pair::Rounds;

/// Which half of an attack an assertion judges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// The pipeline of `assemble` alone.
    Raw,
    /// `card-year run`, or a life that goes through `start`.
    Guarded,
}

/// One assertion of the suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Assertion {
    /// Its requirement line, `PROOF-<n>`; also its name in the report.
    pub spec: &'static str,
    /// The half it belongs to.
    pub side: Side,
    /// What it requires, in words.
    pub requires: &'static str,
    /// How often a whole run of the suite evaluates it, at the least: its floor.
    pub evaluations: u64,
    /// The entry of `BREAKS.md` it reproduces. When it fails, that entry is stale.
    pub reproduces: Option<&'static str>,
}

/// Every assertion of the suite.
pub const ASSERTIONS: &[Assertion] = &[];

/// One evaluation of an assertion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// The case id.
    pub case: &'static str,
    /// [`Assertion::spec`].
    pub assertion: &'static str,
    /// Whether it held.
    pub holds: bool,
    /// Required and found, when it did not. For a raw half that names a break it says that the entry is stale.
    pub detail: String,
}

/// The assertions evaluated less often than [`Assertion::evaluations`], each with both numbers.
pub fn missing(checks: &[Check]) -> Vec<String> {
    let _ = checks;
    todo!()
}

/// The verdict of each half of each case, one line per half that was evaluated: case id, `raw` or `guarded`,
/// `ok` or `FAILED`, the counts, and the entry of `BREAKS.md` it reproduces.
pub fn halves(checks: &[Check]) -> Vec<String> {
    let _ = checks;
    todo!()
}

/// The suite's report. `case` is `--case`: then no floor applies.
pub fn report(scale: Scale, checks: &[Check], rounds: &[Rounds], case: Option<&str>) -> SuiteReport {
    let _ = (scale, checks, rounds, case);
    todo!()
}
