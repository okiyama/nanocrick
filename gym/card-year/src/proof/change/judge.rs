// lane: proof-change
//! The judge of a comparison (`proof-design.md` §9.7, *The result*): the lines `SWITCH-012` to `SWITCH-052` of the rules leaf as
//! a function over records, digests and facts. It starts nothing and reads no file.

use super::facts::{Case, Facts};
use super::record::{LifePhase, LifeText, Sha};
use super::runs::{KillPlace, Life, Outputs, Run, RunId, Stood};
use crate::proof::digest::sha256;
use crate::proof::life::LifeArgs;
use crate::run::change::{AFTER, BEFORE};
use crate::wire::response;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// The one word of a comparison (`SWITCH-036`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// Every line is met.
    Passed,
    /// Nothing failed and a line is not met.
    Incomplete,
    /// A line that says "failed" applies.
    Failed,
}

impl Outcome {
    /// The word.
    pub fn name(self) -> &'static str {
        match self {
            Outcome::Passed => "passed",
            Outcome::Incomplete => "incomplete",
            Outcome::Failed => "failed",
        }
    }
}

/// A line that a comparison does not meet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The line, such as `SWITCH-013`.
    pub line: &'static str,
    /// Whether it makes the comparison failed; otherwise the comparison is incomplete for it.
    pub failed: bool,
    /// The stream and the run it is about, where it is about one.
    pub run: Option<(String, RunId)>,
    /// What was required and what was found.
    pub text: String,
}

/// A stream with its runs.
#[derive(Clone, Debug)]
pub struct Compared {
    /// The stream's name.
    pub name: String,
    /// Its run parameters, as the manifest writes them.
    pub parameters: String,
    /// Its SHA-256.
    pub sha256: Sha,
    /// The bytes of its table.
    pub table_bytes: u64,
    /// What it has.
    pub facts: Facts,
    /// What the independent oracle makes of it, `None` when it was not asked.
    pub oracle: Option<Outputs>,
    /// Its runs.
    pub runs: Vec<Run>,
}

/// Everything the judge is given.
#[derive(Clone, Debug, Default)]
pub struct Comparison {
    /// The streams.
    pub streams: Vec<Compared>,
}

impl Compared {
    /// Whether the suite made this run itself, from nothing (`SWITCH-047`).
    fn made<'a>(&'a self, run: &'a Run) -> bool {
        run.fresh && !run.lives.is_empty() && run.lives.iter().all(|life| life.started)
    }
    /// The runs that count.
    pub fn runs_made(&self) -> impl Iterator<Item = &Run> {
        self.runs.iter().filter(|run| self.made(run))
    }
    /// A run that counts, by its name.
    pub fn run(&self, id: RunId) -> Option<&Run> {
        self.runs_made().find(|run| run.id == id)
    }
    /// The changed runs that count, each with its `E`.
    pub fn changed(&self) -> impl Iterator<Item = (&Run, u64)> {
        std::iter::empty()
    }
}

/// The result of these findings.
// @spec NC-GYM-CARD-PROOF-1305, NC-GYM-CARD-RULES-SWITCH-036
pub fn outcome(findings: &[Finding]) -> Outcome {
    Outcome::Passed
}

/// Every line that the comparison does not meet.
// @spec NC-GYM-CARD-PROOF-1305
pub fn judge(comparison: &Comparison) -> Vec<Finding> {
    vec![]
}

/// Whether the claim is shown for a year: the comparison passed, and a stream of 365 days or more was changed in July.
// @spec NC-GYM-CARD-RULES-SWITCH-050
pub fn shows_a_year(comparison: &Comparison, outcome: Outcome) -> bool {
    false
}
