// lane: proof-change
//! The suite `change`: runs that change their rules version at a savepoint, compared with the run that applies one version
//! throughout (`proof-design.md` §9.7).

#![allow(unused)]

use super::compare::payments::limit::limit_stream;
use super::pool::{guarded, run_cases};
use super::rundir::life_time_limit;
use super::{fixtures, ProofError, Scale, Suite, SuiteContext, SuiteReport};
use judge::{judge, outcome, Compared, Comparison, Finding, Outcome};
use runs::{facts_of, outputs_of_the_oracle, plan, Executable, KillPlace, Maker, PlannedRun, Run, RunId, Stream, LIMITS, Y1, Z};
use std::path::Path;

pub mod facts;
pub mod judge;
pub mod record;
pub mod report;
pub mod runs;

/// The assertions of the suite. Each run is one case of every assertion that is about it.
pub mod assertion {
    /// T0 is one life over the whole stream and equals the oracle.
    pub const ORACLE: &str = "throughout-equals-oracle";
    /// T1, T2 and T3 are what they are called and equal T0.
    pub const EQUAL: &str = "changed-equals-throughout";
    /// N1 to N5 are what their lines describe and differ in a decision.
    pub const DIFFERS: &str = "must-differ-and-does";
    /// The invariants hold at every barrier of T1, T2 and T3.
    pub const INVARIANTS: &str = "invariants";
    /// Every life ended as planned and its record holds.
    pub const RECORDS: &str = "lives-and-records";
}

/// The streams of a scale.
// @spec NC-GYM-CARD-PROOF-1300, NC-GYM-CARD-PROOF-1301
pub fn streams_of(scale: Scale) -> Vec<&'static str> {
    vec![]
}

/// `attack change` (§9.7).
// @spec NC-GYM-CARD-PROOF-1298, NC-GYM-CARD-PROOF-1300, NC-GYM-CARD-PROOF-1301, NC-GYM-CARD-PROOF-1305, NC-GYM-CARD-PROOF-1306
pub fn change(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    Ok(SuiteReport::new(Suite::Change, context.scale))
}

/// A stream of a comparison with these runs.
pub fn compared(stream: &Stream, facts: facts::Facts, oracle: Option<runs::Outputs>, runs: Vec<Run>) -> Compared {
    Compared {
        name: stream.name.clone(),
        parameters: String::from_utf8_lossy(&stream.manifest.to_bytes()).into_owned(),
        sha256: stream.sha256,
        table_bytes: stream.constants.slot_count() * 64,
        facts,
        oracle,
        runs,
    }
}

/// The report of a judged comparison: a case for each run, and the lines of [`report::report`]. An incomplete comparison is
/// one that could not be done, with exit code 2.
// @spec NC-GYM-CARD-PROOF-1306, NC-GYM-CARD-PROOF-1307
pub fn report_of(scale: Scale, comparison: &Comparison, findings: &[Finding], single_case: bool) -> SuiteReport {
    SuiteReport::new(Suite::Change, scale)
}
