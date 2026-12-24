// lane: proof-core
//! `card-year attack`: runs suites one after another, prints their reports and records them
//! (`proof-design.md` §1.3, §2, §12.2).

use super::args::AttackArgs;
use super::common::print;
use super::rundir::{self, DirOps};
use super::suite::{Suite, SuiteContext, SuiteReport};
use super::{CommandEnd, ProofError};
use nanocrick::NcError;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Runs one suite: the one place that maps a [`Suite`] to its function.
pub fn run_suite(suite: Suite, context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    match suite {
        Suite::Kills => super::kills::kills(context),
        Suite::Barriers => super::barriers::barriers(context),
        Suite::Sim => super::sim::sim(context),
        Suite::Power => super::power::power(context),
        Suite::Matrix => super::matrix::matrix(context),
        Suite::Invariants => super::check::invariants(context),
        Suite::Oracle => super::compare::oracle(context),
        Suite::Determinism => super::determinism::determinism(context),
        Suite::Engine => super::engine_attacks::engine(context),
        Suite::External => super::external::external(context),
        Suite::Mutants => super::mutants::mutants(context),
    }
}

/// `card-year attack SUITE…`.
pub fn attack(args: &AttackArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let error = |what: &Path, e: std::io::Error| ProofError::from(NcError::io(what.display(), e));
    let binary = std::env::current_exe().map_err(|e| error(Path::new("the running program"), e))?;
    let mut end = CommandEnd::default();
    for &suite in &args.suites {
        // Empty for each suite: a run directory an earlier one left would be found and resumed.
        let scratch = PathBuf::from(format!("target/tmp/attack-{}", suite.name()));
        rundir::OsDir.remove(&scratch).and_then(|()| std::fs::create_dir_all(&scratch)).map_err(|e| error(&scratch, e))?;
        let context = SuiteContext { scale: args.scale, binary: binary.clone(), scratch, case: args.case.clone() };
        let report = run_suite(suite, &context)?;
        print(out, &report.render())?;
        match &report.unavailable {
            // A suite that could not run misses its floors; that is no failure (§2).
            Some(why) if report.failures.is_empty() => end.unavailable.push(format!("suite {}: {why}", suite.name())),
            _ if report.passed() => {}
            _ => end.failed.push(format!("suite {}: required to pass, found {} failed cases", suite.name(), report.cases_failed)),
        }
        if args.record {
            super::evidence::record_attack(Path::new(super::evidence::RESULTS), &report)?;
        }
    }
    Ok(end)
}
