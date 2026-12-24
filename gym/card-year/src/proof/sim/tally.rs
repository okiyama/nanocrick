// lane: proof-sim
//! What a case found, and the counts of a sweep (`proof-design.md` §1.3, §6.5). A case names the checks it has
//! to make before it runs; one it did not make fails it.

use crate::proof::{Scale, Suite, SuiteReport};

/// One assertion as a case evaluated it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// The assertion's name in the report.
    pub name: &'static str,
    /// Whether it held every time the case evaluated it.
    pub holds: bool,
    /// What was required and what was found, when it did not hold.
    pub detail: String,
}

/// What one case found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CaseResult {
    /// The case id, which `--case` takes.
    pub id: String,
    /// The checks the case has to make.
    pub required: Vec<&'static str>,
    /// The checks it made, one entry for each name.
    pub checks: Vec<Check>,
    /// Each planned fault: its kind, and whether it landed.
    pub faults: Vec<(String, bool)>,
    /// The partition of each of its runs, in order.
    pub partitions: Vec<&'static [usize]>,
    /// Restarts that resumed above record 0.
    pub resumed: u64,
    /// Restarts that started at record 0.
    pub fresh: u64,
    /// Lines to print whatever the verdict.
    pub notes: Vec<String>,
}

impl CaseResult {
    /// A case that has run nothing yet.
    pub fn new(id: impl Into<String>, required: &[&'static str]) -> CaseResult {
        let _ = (id.into(), required);
        todo!()
    }
    /// Notes one evaluation. A second one under the same name keeps the first failure.
    pub fn check(&mut self, name: &'static str, holds: bool, detail: impl FnOnce() -> String) {
        let _ = (name, holds, detail);
        todo!()
    }
    /// Notes a planned fault.
    pub fn fault(&mut self, kind: impl Into<String>, landed: bool) {
        let _ = (kind.into(), landed);
        todo!()
    }
    /// Why the case fails: checks that did not hold, required checks that were not made, faults that did not land.
    pub fn failures(&self) -> Vec<String> {
        todo!()
    }
    /// Whether nothing speaks against the case.
    pub fn passed(&self) -> bool {
        self.failures().is_empty()
    }
}

/// Each of `kinds` of which no fault landed, or fewer or more than were planned (PROOF-299, PROOF-358).
pub fn landed_gaps(results: &[CaseResult], kinds: &[String]) -> Vec<String> {
    let _ = (results, kinds);
    todo!()
}

/// The suite's report. The floor of each assertion is the number of cases that had to make it; `failures` are
/// those of the sweep as a whole.
pub fn report(suite: Suite, scale: Scale, results: &[CaseResult], failures: Vec<String>) -> SuiteReport {
    let _ = (suite, scale, results, failures);
    todo!()
}
