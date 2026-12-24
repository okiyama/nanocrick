// lane: proof-sim
//! What a case found, and the counts of a sweep (`proof-design.md` §1.3, §6.5). A case names the checks it has
//! to make before it runs; one it did not make fails it.

use super::cases::NO_TRACE;
use super::judge::NO_HANG;
use super::runner::{caught, StallPlan, StallSeen};
use crate::proof::check::Invariant;
use crate::proof::suite::{AssertionCount, FaultCount};
use crate::proof::{Scale, Suite, SuiteReport};
use std::collections::{BTreeMap, BTreeSet};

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
    /// The stall it made: the plan, the partition and what was seen.
    pub stall: Option<(StallPlan, &'static [usize], StallSeen)>,
    /// Why it ended before it was judged.
    pub error: Option<String>,
    /// Lines to print whatever the verdict.
    pub notes: Vec<String>,
    /// The invariants that were not evaluated on its final image, with the reason.
    pub skipped: Vec<(Invariant, &'static str)>,
}

impl CaseResult {
    /// A case that has run nothing yet.
    pub fn new(id: impl Into<String>, required: &[&'static str]) -> CaseResult {
        CaseResult { id: id.into(), required: required.to_vec(), ..CaseResult::default() }
    }
    /// A case that ended with an error or a panic; its planned fault of the kind `kind` counts as not landed.
    pub fn ended(id: &str, kind: String, why: String) -> CaseResult {
        CaseResult { id: id.to_owned(), faults: vec![(kind, false)], error: Some(why), ..CaseResult::default() }
    }
    /// Notes one evaluation. A second one under the same name keeps the first failure.
    pub fn check(&mut self, name: &'static str, holds: bool, detail: impl FnOnce() -> String) {
        let at = self.checks.iter().position(|c| c.name == name).unwrap_or_else(|| {
            self.checks.push(Check { name, holds: true, detail: String::new() });
            self.checks.len() - 1
        });
        let check = &mut self.checks[at];
        if check.holds && !holds {
            (check.holds, check.detail) = (false, detail());
        }
    }
    /// Notes a planned fault.
    pub fn fault(&mut self, kind: impl Into<String>, landed: bool) {
        self.faults.push((kind.into(), landed));
    }
    /// Why the case fails: checks that did not hold, required checks that were not made, faults that did not land.
    pub fn failures(&self) -> Vec<String> {
        let made = |name: &&str| self.checks.iter().any(|c| c.name == *name);
        let broken = self.checks.iter().filter(|c| !c.holds).map(|c| format!("{}: {}", c.name, c.detail));
        let missing = self.required.iter().filter(|name| !made(name)).map(|name| format!("{name}: not evaluated"));
        let lost = self.faults.iter().filter(|(_, landed)| !landed).map(|(kind, _)| format!("{kind}: planned and did not land"));
        let error = self.error.iter().map(|why| format!("ended with an error: {why}"));
        error.chain(broken).chain(missing).chain(lost).map(|why| format!("{}: {why}", self.id)).collect()
    }
    /// Whether nothing speaks against the case.
    pub fn passed(&self) -> bool {
        self.failures().is_empty()
    }
}

/// Runs a case; one that panics becomes what `ended` makes of the panic's text, so that the others still count.
// @spec NC-GYM-CARD-PROOF-741
pub fn or_ended<R>(run: impl FnOnce() -> R, ended: impl FnOnce(String) -> R) -> R {
    caught(run).unwrap_or_else(|panic| ended(format!("panicked: {panic}")))
}

/// How many cases a plan holds of each group: a stream and a kind of fault, or the part of an id its cases share.
pub type Plan = BTreeMap<String, u64>;

/// Each group of cases of which fewer or more were run, under ids of their own, than the run without faults asks for.
/// `group` names the group of a case.
// @spec NC-GYM-CARD-PROOF-771, NC-GYM-CARD-PROOF-772, NC-GYM-CARD-PROOF-773
pub fn plan_gaps(results: &[CaseResult], plan: &Plan, group: impl Fn(&CaseResult) -> String) -> Vec<String> {
    let mut ran: BTreeMap<String, BTreeSet<&str>> = plan.keys().map(|name| (name.clone(), BTreeSet::new())).collect();
    for result in results {
        ran.entry(group(result)).or_default().insert(&result.id);
    }
    let gap = |(name, ids): (&String, &BTreeSet<&str>)| {
        let (required, found) = (plan.get(name).copied().unwrap_or(0), ids.len() as u64);
        (required != found || found == 0).then(|| format!("{name}: required {required} cases by the run without faults, found {found}"))
    };
    ran.iter().filter_map(gap).collect()
}

/// Each of `kinds` of which no fault landed, or fewer or more than were planned (PROOF-299, PROOF-358).
// @spec NC-GYM-CARD-PROOF-299, NC-GYM-CARD-PROOF-358
pub fn landed_gaps(results: &[CaseResult], kinds: &[String]) -> Vec<String> {
    let counts = fault_counts(results);
    let gap = |kind: &String| {
        let FaultCount { planned, landed } = counts.get(kind).copied().unwrap_or_default();
        (landed == 0 || landed != planned).then(|| format!("{kind}: {planned} planned, {landed} landed; required as many as planned and at least one"))
    };
    kinds.iter().filter_map(gap).collect()
}

/// Each kind of tear of which too few show in the file: fewer than an eighth of the writes or a third of the headers.
// @spec NC-GYM-CARD-PROOF-848
pub fn trace_gaps(results: &[CaseResult]) -> Vec<String> {
    let counts = fault_counts(results);
    let landed = |kind: &str| counts.get(kind).map_or(0, |count| count.landed);
    let gap = |(kind, share): (&str, u64)| {
        let (shown, hidden) = (landed(kind), landed(&format!("{kind}{NO_TRACE}")));
        (shown == 0 || shown * share < shown + hidden).then(|| format!("{kind}: {shown} show in the file and {hidden} left no trace; required one in {share} to show"))
    };
    [("torn write", 8), ("torn header", 3)].into_iter().filter_map(gap).collect()
}

/// Planned and landed faults by kind.
fn fault_counts(results: &[CaseResult]) -> BTreeMap<String, FaultCount> {
    let mut counts: BTreeMap<String, FaultCount> = BTreeMap::new();
    for (kind, landed) in results.iter().flat_map(|r| &r.faults) {
        let count = counts.entry(kind.clone()).or_default();
        count.planned += 1;
        count.landed += u64::from(*landed);
    }
    counts
}

/// The suite's report. The floor of [`NO_HANG`], the one assertion without a condition, is the number of cases; that
/// of any other is the number of cases that had to make it. `failures` are those of the suite as a whole.
// @spec NC-GYM-CARD-PROOF-458
pub fn report(suite: Suite, scale: Scale, results: &[CaseResult], failures: Vec<String>) -> SuiteReport {
    let mut assertions: BTreeMap<String, AssertionCount> = BTreeMap::new();
    for result in results {
        for name in result.required.iter().filter(|name| **name != NO_HANG) {
            assertions.entry((*name).to_owned()).or_default().floor += 1;
        }
        for check in &result.checks {
            let count = assertions.entry(check.name.to_owned()).or_default();
            count.evaluated += 1;
            count.failed += u64::from(!check.holds);
        }
    }
    assertions.entry(NO_HANG.to_owned()).or_default().floor = results.len() as u64;
    let failed = results.iter().filter(|r| !r.passed());
    let command = |id: &str| format!("card-year attack {} --scale {} --case {id}", suite.name(), scale.name());
    let of_cases = failed.clone().flat_map(|r| r.failures().into_iter().map(|why| format!("{why}; {}", command(&r.id))));
    let cases_failed = failed.clone().count() as u64;
    SuiteReport {
        suite,
        scale,
        cases_passed: results.len() as u64 - cases_failed,
        cases_failed,
        faults: fault_counts(results),
        assertions,
        lives_resumed: results.iter().map(|r| r.resumed).sum(),
        lives_fresh: results.iter().map(|r| r.fresh).sum(),
        failures: of_cases.chain(failures).collect(),
        notes: results.iter().flat_map(|r| r.notes.iter().cloned()).collect(),
        unavailable: None,
        single_case: false,
    }
}
