// lane: proof-attacks
//! The assertions of the engine attacks, and the proof that each was evaluated (`proof-design.md` §1.3, §10).

use super::super::{Scale, SuiteReport};
use super::pair::Rounds;

/// How one case ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseEnd {
    /// The case id.
    pub case: &'static str,
    /// What it evaluated, the checks of its rounds included.
    pub checks: Vec<Check>,
    /// The rounds of two processes started at once, when it makes any.
    pub rounds: Option<Rounds>,
    /// Why it could not be made to its end.
    pub error: Option<String>,
}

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

/// The assertions a case evaluated less often than its row of [`super::cases::CASES`] says, each with the case and both numbers.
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

/// The suite's report. `only` is `--case`: then no other case is missed.
pub fn report(scale: Scale, ends: &[CaseEnd], only: Option<&str>) -> SuiteReport {
    let _ = (scale, ends, only);
    todo!()
}
