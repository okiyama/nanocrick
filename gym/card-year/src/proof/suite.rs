// lane: proof-kill
//! What every suite takes and reports (`proof-design.md` §1.2, §1.3).

use super::scale::{Floor, Scale, FLOORS};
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
    /// §6.6.
    Errors,
    /// §7.
    Matrix,
    /// §8.
    Invariants,
    /// §9.
    Oracle,
    /// §9.7.
    Change,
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
    pub const ALL_IN_PROCESS: [Suite; 11] = [
        Suite::Kills,
        Suite::Barriers,
        Suite::Sim,
        Suite::Power,
        Suite::Errors,
        Suite::Matrix,
        Suite::Invariants,
        Suite::Oracle,
        Suite::Change,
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
            Suite::Errors => "errors",
            Suite::Matrix => "matrix",
            Suite::Invariants => "invariants",
            Suite::Oracle => "oracle",
            Suite::Change => "change",
            Suite::Determinism => "determinism",
            Suite::Engine => "engine",
            Suite::External => "external",
            Suite::Mutants => "mutants",
        }
    }
    /// The suite of a name; `all` is no suite.
    pub fn from_name(name: &str) -> Option<Suite> {
        Suite::ALL_IN_PROCESS.into_iter().chain([Suite::External, Suite::Mutants]).find(|s| s.name() == name)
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
        SuiteReport {
            suite,
            scale,
            cases_passed: 0,
            cases_failed: 0,
            faults: BTreeMap::new(),
            assertions: BTreeMap::new(),
            lives_resumed: 0,
            lives_fresh: 0,
            failures: Vec::new(),
            notes: Vec::new(),
            unavailable: None,
            single_case: false,
        }
    }
    /// Counts a planned fault, and whether it landed.
    // @spec NC-GYM-CARD-PROOF-139
    pub fn fault(&mut self, kind: &str, landed: bool) {
        let count = self.faults.entry(kind.to_owned()).or_default();
        count.planned += 1;
        count.landed += u64::from(landed);
    }
    /// Counts one evaluation of an assertion. `detail` is asked for only when it failed.
    pub fn assert(&mut self, assertion: &str, holds: bool, detail: impl FnOnce() -> String) {
        let count = self.count(assertion);
        count.evaluated += 1;
        if !holds {
            count.failed += 1;
            self.failures.push(detail());
        }
    }
    /// Sets the floor of an assertion without a condition: the number of cases (PROOF-458).
    pub fn floor(&mut self, assertion: &str, cases: u64) {
        self.count(assertion).floor = cases;
    }
    /// The counts of an assertion, made when they are not there.
    pub(super) fn count(&mut self, assertion: &str) -> &mut AssertionCount {
        self.assertions.entry(assertion.to_owned()).or_default()
    }
    /// Adds the counts of another report of the same suite, for cases that ran on several threads. Floors add up,
    /// since each part's floor is the number of cases it ran.
    // @spec NC-GYM-CARD-PROOF-458
    pub fn merge(&mut self, other: SuiteReport) {
        self.cases_passed += other.cases_passed;
        self.cases_failed += other.cases_failed;
        for (kind, theirs) in other.faults {
            let ours = self.faults.entry(kind).or_default();
            ours.planned += theirs.planned;
            ours.landed += theirs.landed;
        }
        for (assertion, theirs) in other.assertions {
            let ours = self.count(&assertion);
            ours.evaluated += theirs.evaluated;
            ours.failed += theirs.failed;
            ours.floor += theirs.floor;
        }
        self.lives_resumed += other.lives_resumed;
        self.lives_fresh += other.lives_fresh;
        self.failures.extend(other.failures);
        self.notes.extend(other.notes);
        self.unavailable = self.unavailable.take().or(other.unavailable);
        self.single_case |= other.single_case;
    }
    /// Whether some case passed and none failed, every planned fault landed and every assertion reached its floor,
    /// the floors of [`super::scale::FLOORS`] included (PROOF-142, PROOF-456). With [`SuiteReport::single_case`]
    /// no floor applies, and everything else does (PROOF-524).
    pub fn passed(&self) -> bool {
        self.passed_with(FLOORS)
    }
    /// [`SuiteReport::passed`] with another table of floors.
    // @spec NC-GYM-CARD-PROOF-142, NC-GYM-CARD-PROOF-456
    pub(crate) fn passed_with(&self, floors: &[Floor]) -> bool {
        let clean = self.unavailable.is_none()
            && self.failures.is_empty()
            && self.cases_failed == 0
            && self.cases_passed > 0
            && self.faults.values().all(|f| f.landed == f.planned)
            && self.assertions.values().all(|a| a.failed == 0);
        clean && (self.single_case || self.floors_reached(floors))
    }
    /// Whether every assertion was evaluated as often as its row in the table and its own floor ask for. One that
    /// has neither fails: nobody said how often it had to be made.
    fn floors_reached(&self, floors: &[Floor]) -> bool {
        let evaluated = |name: &str| self.assertions.get(name).map_or(0, |a| a.evaluated);
        floors.iter().filter(|f| f.suite == self.suite).all(|f| evaluated(f.assertion) >= f.floors[self.scale as usize])
            && self.assertions.iter().all(|(name, a)| match self.table_floor(floors, name) {
                None => a.floor > 0 && a.evaluated >= a.floor,
                Some(_) => a.evaluated >= a.floor,
            })
    }
    /// The floor that the table gives an assertion of this suite at this scale.
    fn table_floor(&self, floors: &[Floor], assertion: &str) -> Option<u64> {
        floors.iter().find(|f| f.suite == self.suite && f.assertion == assertion).map(|f| f.floors[self.scale as usize])
    }
    /// The text to print (PROOF-138, PROOF-140, PROOF-144).
    // @spec NC-GYM-CARD-PROOF-138, NC-GYM-CARD-PROOF-140, NC-GYM-CARD-PROOF-144
    pub fn render(&self) -> String {
        let verdict = if self.passed() { "passed" } else { "FAILED" };
        let mut lines = vec![format!("suite {}, scale {}: {verdict}", self.suite.name(), self.scale.name())];
        lines.push(format!("  cases: {} passed, {} failed", self.cases_passed, self.cases_failed));
        lines.extend(self.faults.iter().map(|(kind, f)| format!("  fault {kind}: {} planned, {} landed", f.planned, f.landed)));
        for (name, a) in &self.assertions {
            let floor = if self.single_case { "no floor for a single case".to_owned() } else { format!("floor {}", a.floor.max(self.table_floor(FLOORS, name).unwrap_or(0))) };
            lines.push(format!("  assertion {name}: evaluated in {} cases, {floor}, failed in {}", a.evaluated, a.failed));
        }
        if self.lives_resumed + self.lives_fresh > 0 {
            lines.push(format!("  lives that resumed above the first record: {}", self.lives_resumed));
            lines.push(format!("  lives that started at record 0: {}", self.lives_fresh));
        }
        lines.extend(self.notes.iter().map(|n| format!("  {n}")));
        lines.extend(self.unavailable.iter().map(|why| format!("  unavailable: {why}")));
        lines.extend(self.failures.iter().map(|f| format!("  FAILED {f}")));
        lines.join("\n") + "\n"
    }
}
