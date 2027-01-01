// lane: proof-core
//! `card-year attack`: runs suites one after another, prints their reports and records them
//! (`proof-design.md` §1.3, §2, §12.2).

use super::args::AttackArgs;
use super::common::{code, print};
use super::rundir::process::{hold_for_suite, wait_below, SuiteProcesses, Waiting};
use super::rundir::{self, DirOps};
use super::suite::{Suite, SuiteContext, SuiteReport};
use super::{CommandEnd, ProofError};
use nanocrick::NcError;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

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
        Suite::Change => super::change::change(context),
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

/// The scratch directory of a suite and the two names beside it (§2).
struct Scratch {
    /// Where the suite works.
    dir: PathBuf,
    /// Older evidence, set aside for a command with `--case`.
    before: PathBuf,
    /// What is only left to be removed. A name of its own, so that a half-removed directory is never taken for evidence.
    rubbish: PathBuf,
}

/// Renames a directory; `false` when there is none.
fn rename(from: &Path, to: &Path) -> Result<bool, ProofError> {
    match std::fs::rename(from, to) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io_error(from, e)),
    }
}

impl Scratch {
    fn of(tmp: &Path, suite: Suite) -> Scratch {
        let named = |after: &str| tmp.join(format!("attack-{}{after}", suite.name()));
        Scratch { dir: named(""), before: named(".before"), rubbish: named(".rubbish") }
    }
    /// Removes a directory by way of the third name, so that it is gone from its own in one step.
    fn discard(&self, dir: &Path, ops: &mut dyn DirOps) -> Result<(), ProofError> {
        let mut clear = || ops.remove(&self.rubbish).map_err(|e| io_error(&self.rubbish, e));
        clear()?;
        if rename(dir, &self.rubbish)? {
            clear()?;
        }
        Ok(())
    }
    /// An empty directory for the suite. With `keep`, what was there is set aside; what an earlier command set aside
    /// and never came back to is older and stays instead.
    // @spec NC-GYM-CARD-PROOF-977
    fn prepare(&self, keep: bool, ops: &mut dyn DirOps) -> Result<(), ProofError> {
        if !keep {
            self.discard(&self.before, ops)?;
        }
        if keep && !self.before.exists() {
            rename(&self.dir, &self.before)?;
        }
        self.discard(&self.dir, ops)?;
        std::fs::create_dir_all(&self.dir).map_err(|e| io_error(&self.dir, e))
    }
    /// Keeps the new evidence when a case has run, and else brings the older one back.
    // @spec NC-GYM-CARD-PROOF-976
    fn settle(&self, a_case_ran: bool, ops: &mut dyn DirOps) -> Result<(), ProofError> {
        if a_case_ran {
            return self.discard(&self.before, ops);
        }
        self.discard(&self.dir, ops)?;
        rename(&self.before, &self.dir).map(drop)
    }
}

fn io_error(what: &Path, e: std::io::Error) -> ProofError {
    NcError::io(what.display(), e).into()
}

/// Runs one suite in an empty scratch directory: a run directory an earlier one left would be found and resumed.
/// The lock keeps a second command of the same suite from emptying the directory meanwhile. Its file lies beside the
/// directory, where the emptying does not reach it. A second one shows that a process of an earlier command is left.
// @spec NC-GYM-CARD-PROOF-748, NC-GYM-CARD-PROOF-749, NC-GYM-CARD-PROOF-975, NC-GYM-CARD-PROOF-976, NC-GYM-CARD-PROOF-979
fn one_suite(suite: Suite, args: &AttackArgs) -> SuiteEnd {
    let not_done = |why: String| SuiteEnd { report: None, end: Ok(CommandEnd { unavailable: vec![format!("suite {}: {why}", suite.name())], ..CommandEnd::default() }) };
    let tmp = Path::new("target/tmp");
    let lock_path = tmp.join(format!("attack-{}.lock", suite.name()));
    let _lock = match std::fs::create_dir_all(tmp).and_then(|()| rundir::lock_file(&lock_path)) {
        Ok(Some(lock)) => lock,
        Ok(None) => return not_done(format!("{} is locked, so another command runs this suite here", lock_path.display())),
        Err(e) => return SuiteEnd { report: None, end: Err(io_error(&lock_path, e)) },
    };
    let scratch = Scratch::of(tmp, suite);
    let alone = || -> Result<SuiteProcesses, ProofError> {
        // Read by the cases, where a mistake in it would look like a failed case.
        nc_conformance::cell::time_limit().map_err(ProofError::usage)?;
        let mut waiting = Waiting::of_command()?;
        let processes = hold_for_suite(&tmp.join(format!("attack-{}.processes.lock", suite.name())), &mut waiting)?;
        [&scratch.dir, &scratch.before].into_iter().try_for_each(|dir| wait_below(dir, &mut waiting))?;
        Ok(processes)
    };
    let _processes = match alone() {
        Ok(processes) => processes,
        Err(e) if e.code == Some(code::LOCKED) => return not_done(e.message),
        Err(e) => return SuiteEnd { report: None, end: Err(e) },
    };
    let run = || {
        let binary = std::env::current_exe().map_err(|e| io_error(Path::new("the running program"), e))?;
        scratch.prepare(args.case.is_some(), &mut rundir::OsDir)?;
        let ended = run_suite(suite, &SuiteContext { scale: args.scale, binary, scratch: scratch.dir.clone(), case: args.case.clone() });
        if args.case.is_some() {
            // With `--case` an error ends a suite only before that case has run, except in `power` (§13.2).
            scratch.settle(ended.as_ref().is_ok_and(|report| report.cases_passed + report.cases_failed > 0), &mut rundir::OsDir)?;
        }
        ended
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
