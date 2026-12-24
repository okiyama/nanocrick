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
use std::path::Path;

/// Runs one suite: the one place that maps a [`Suite`] to its function.
pub fn run_suite(suite: Suite, context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    match suite {
        Suite::Kills => super::kills::kills(context),
        Suite::Barriers => super::barriers::barriers(context),
        Suite::Sim => super::sim::sim(context),
        Suite::Power => super::power::power(context),
        Suite::Errors => super::errors::errors(context),
        Suite::Matrix => super::matrix::matrix(context),
        Suite::Invariants => super::check::invariants(context),
        Suite::Oracle => super::compare::oracle(context),
        Suite::Determinism => super::determinism::determinism(context),
        Suite::Engine => super::engine_attacks::engine(context),
        Suite::External => super::external::external(context),
        Suite::Mutants => super::mutants::mutants(context),
    }
}

/// How the line of a case that ended with an error begins to say so, with the exit code and the code name of the error.
pub(super) fn ended_by(error: &ProofError) -> String {
    format!("ended with an error, exit {}: {error}", error.exit)
}

/// Enters a case that ended with an error. It is a failed case like any other: the suite goes on with the next one,
/// and the command exits 1. Only an error before the first case ends the suite with its own exit code.
// @spec NC-GYM-CARD-PROOF-415, NC-GYM-CARD-PROOF-416, NC-GYM-CARD-PROOF-741
pub(super) fn failed_case(report: &mut SuiteReport, id: &str, error: &ProofError) {
    report.cases_failed += 1;
    let command = format!("card-year attack {} --scale {} --case {id}", report.suite.name(), report.scale.name());
    report.failures.push(format!("{id}: {}; again with `{command}`", ended_by(error)));
}

/// How one suite ended.
#[derive(Debug)]
pub struct SuiteEnd {
    /// The text of its report; `None` when an error left it without one.
    pub report: Option<String>,
    /// What failed and what could not be done, or the error that ended it.
    pub end: Result<CommandEnd, ProofError>,
}

/// `card-year attack SUITE…`.
pub fn attack(args: &AttackArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    attack_with(args, out, &mut |suite| one_suite(suite, args))
}

/// Runs every suite in order with `runner`, whatever became of the ones before, and prints a report for each. The
/// command passes only when all of them passed. If suites ended with an error, the command ends with the first of
/// these errors; what other suites found is then in the printed reports.
// @spec NC-GYM-CARD-PROOF-410
pub fn attack_with(args: &AttackArgs, out: &mut dyn Write, runner: &mut dyn FnMut(Suite) -> SuiteEnd) -> Result<CommandEnd, ProofError> {
    let mut all = CommandEnd::default();
    let mut first_error = None;
    for &suite in &args.suites {
        let SuiteEnd { report, end } = runner(suite);
        print(out, &report.unwrap_or_default())?;
        match end {
            Ok(end) => {
                all.failed.extend(end.failed);
                all.unavailable.extend(end.unavailable);
            }
            Err(mut e) => {
                e.message = format!("suite {}: {}", suite.name(), e.message);
                print(out, &format!("ended by an error: {}\n", super::cli::error_line(&e)))?;
                first_error.get_or_insert(e);
            }
        }
    }
    first_error.map_or(Ok(all), Err)
}

/// Runs one suite in an empty scratch directory: a run directory an earlier one left would be found and resumed.
/// The lock keeps a second command of the same suite from emptying the directory meanwhile. Its file lies beside the
/// directory, where the emptying does not reach it.
// @spec NC-GYM-CARD-PROOF-748, NC-GYM-CARD-PROOF-749
fn one_suite(suite: Suite, args: &AttackArgs) -> SuiteEnd {
    let error = |what: &Path, e: std::io::Error| ProofError::from(NcError::io(what.display(), e));
    let tmp = Path::new("target/tmp");
    let lock_path = tmp.join(format!("attack-{}.lock", suite.name()));
    let _lock = match std::fs::create_dir_all(tmp).and_then(|()| rundir::lock_file(&lock_path)) {
        Ok(Some(lock)) => lock,
        Ok(None) => {
            let why = format!("suite {}: {} is locked, so another command runs this suite here", suite.name(), lock_path.display());
            return SuiteEnd { report: None, end: Ok(CommandEnd { unavailable: vec![why], ..CommandEnd::default() }) };
        }
        Err(e) => return SuiteEnd { report: None, end: Err(error(&lock_path, e)) },
    };
    let run = || {
        let binary = std::env::current_exe().map_err(|e| error(Path::new("the running program"), e))?;
        let scratch = tmp.join(format!("attack-{}", suite.name()));
        rundir::OsDir.remove(&scratch).and_then(|()| std::fs::create_dir_all(&scratch)).map_err(|e| error(&scratch, e))?;
        run_suite(suite, &SuiteContext { scale: args.scale, binary, scratch, case: args.case.clone() })
    };
    match run() {
        Ok(report) => {
            let recorded = if args.record { super::evidence::record_attack(Path::new(super::evidence::RESULTS), &report) } else { Ok(()) };
            SuiteEnd { report: Some(report.render()), end: recorded.map(|()| judge(&report)) }
        }
        Err(e) => SuiteEnd { report: None, end: Err(e) },
    }
}

/// What a report means for the exit code (§2).
fn judge(report: &SuiteReport) -> CommandEnd {
    let name = report.suite.name();
    let mut end = CommandEnd::default();
    match &report.unavailable {
        // A suite that could not run misses its floors; that is no failure.
        Some(why) if report.failures.is_empty() => end.unavailable.push(format!("suite {name}: {why}")),
        _ if report.passed() => {}
        _ if report.cases_failed == 0 => end.failed.push(format!("suite {name}: required to pass, found every case passed and a requirement on the whole suite not met")),
        _ => end.failed.push(format!("suite {name}: required to pass, found {} failed cases", report.cases_failed)),
    }
    end
}
