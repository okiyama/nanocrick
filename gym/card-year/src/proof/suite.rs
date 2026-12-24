// lane: proof-kill
//! What every suite takes and reports (`proof-design.md` §1.2, §1.3).

use super::scale::{Floor, Scale};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[cfg(test)]
mod tests;

/// The suites of `card-year attack` (§2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Suite {
    /// §5.
    Kills,
    /// §5.6.
    Barriers,
    /// §6.1 to §6.3.
    Sim,
    /// §6.4.
    Power,
    /// §7.
    Matrix,
    /// §8.
    Invariants,
    /// §9.
    Oracle,
    /// §11.1.
    Determinism,
    /// §10.
    Engine,
    /// §5.7.
    External,
    /// §11.2.
    Mutants,
}

impl Suite {
    /// What `all` stands for: every suite but `external` and `mutants` (§2).
    pub const ALL_IN_PROCESS: [Suite; 9] = [
        Suite::Kills,
        Suite::Barriers,
        Suite::Sim,
        Suite::Power,
        Suite::Matrix,
        Suite::Invariants,
        Suite::Oracle,
        Suite::Determinism,
        Suite::Engine,
    ];

    /// The suite's name on the command line.
    pub const fn name(self) -> &'static str {
        match self {
            Suite::Kills => "kills",
            Suite::Barriers => "barriers",
            Suite::Sim => "sim",
            Suite::Power => "power",
            Suite::Matrix => "matrix",
            Suite::Invariants => "invariants",
            Suite::Oracle => "oracle",
            Suite::Determinism => "determinism",
            Suite::Engine => "engine",
            Suite::External => "external",
            Suite::Mutants => "mutants",
        }
    }
    /// The suite of a name; `all` is no suite.
    pub fn from_name(name: &str) -> Option<Suite> {
        let _ = name;
        todo!()
    }
}

/// What a suite is given. Tests and `card-year attack` call the same functions (§1.2, §15).
#[derive(Clone, Debug)]
pub struct SuiteContext {
    /// The scale.
    pub scale: Scale,
    /// The `card-year` binary that lives and commands are started from: `CARGO_BIN_EXE_card-year` in a
    /// test, the running program in `attack`.
    pub binary: PathBuf,
    /// An existing directory for scratch: below `CARGO_TARGET_TMPDIR` in a test, below `target/tmp` in `attack`.
    pub scratch: PathBuf,
    /// Run this one case only, without floors (`--case ID`, §2).
    pub case: Option<String>,
}

/// Planned and landed faults of one kind (§1.3; PROOF-138, PROOF-139).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FaultCount {
    /// Planned.
    pub planned: u64,
    /// Landed.
    pub landed: u64,
}

/// How often an assertion was evaluated (§1.3; PROOF-140 to PROOF-142, PROOF-458).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AssertionCount {
    /// Cases in which it was compared.
    pub evaluated: u64,
    /// Cases in which it failed.
    pub failed: u64,
    /// The least number of evaluations for a pass.
    pub floor: u64,
}

/// The report of one suite (§1.3; PROOF-138 to PROOF-144).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteReport {
    /// The suite.
    pub suite: Suite,
    /// The scale it ran at.
    pub scale: Scale,
    /// Cases that passed.
    pub cases_passed: u64,
    /// Cases that failed.
    pub cases_failed: u64,
    /// By kind of fault.
    pub faults: BTreeMap<String, FaultCount>,
    /// By assertion name.
    pub assertions: BTreeMap<String, AssertionCount>,
    /// Lives that resumed above record 0.
    pub lives_resumed: u64,
    /// Lives that started at record 0.
    pub lives_fresh: u64,
    /// Every failure, each naming its case id, with the command that reproduces it.
    pub failures: Vec<String>,
    /// Further lines to print, such as kill lists and how stalls ended.
    pub notes: Vec<String>,
    /// Why the suite could not run, for example `cargo` missing: exit 2 when nothing failed (§2).
    pub unavailable: Option<String>,
    /// One case was run by `--case`, so no floor applies (§2).
    pub single_case: bool,
}

impl SuiteReport {
    /// An empty report.
    pub fn new(suite: Suite, scale: Scale) -> SuiteReport {
        let _ = (suite, scale);
        todo!()
    }
    /// Counts a planned fault, and whether it landed.
    pub fn fault(&mut self, kind: &str, landed: bool) {
        let _ = (kind, landed);
        todo!()
    }
    /// Counts one evaluation of an assertion. `detail` is asked for only when it failed.
    pub fn assert(&mut self, assertion: &str, holds: bool, detail: impl FnOnce() -> String) {
        let _ = (assertion, holds, detail);
        todo!()
    }
    /// Sets the floor of an assertion without a condition: the number of cases (PROOF-458).
    pub fn floor(&mut self, assertion: &str, cases: u64) {
        let _ = (assertion, cases);
        todo!()
    }
    /// Adds the counts of another report of the same suite, for cases that ran on several threads.
    pub fn merge(&mut self, other: SuiteReport) {
        let _ = other;
        todo!()
    }
    /// Whether nothing failed, every planned fault landed and every assertion reached its floor, the floors
    /// of [`super::scale::FLOORS`] included (PROOF-142, PROOF-456).
    pub fn passed(&self) -> bool {
        todo!()
    }
    /// [`SuiteReport::passed`] with another table of floors.
    pub(crate) fn passed_with(&self, floors: &[Floor]) -> bool {
        let _ = floors;
        todo!()
    }
    /// The text to print (PROOF-138, PROOF-140, PROOF-144).
    pub fn render(&self) -> String {
        todo!()
    }
}
