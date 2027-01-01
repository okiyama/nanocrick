// lane: proof-change
//! The suite `change`: runs that change their rules version at a savepoint, compared with the run that applies one version
//! throughout (`proof-design.md` §9.7).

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

/// The assertion that a failed line belongs to.
fn assertion_of(line: &str) -> &'static str {
    match line {
        "SWITCH-013" => assertion::ORACLE,
        "SWITCH-028" | "SWITCH-040" => assertion::EQUAL,
        "SWITCH-012" | "SWITCH-030" | "SWITCH-031" | "SWITCH-032" | "SWITCH-033" | "SWITCH-034" | "SWITCH-035" => assertion::DIFFERS,
        "PROOF-1308" => assertion::INVARIANTS,
        _ => assertion::RECORDS,
    }
}

/// The assertions that are made of a run.
fn assertions_of(id: RunId) -> &'static [&'static str] {
    match id {
        RunId::T0 => &[assertion::ORACLE, assertion::RECORDS],
        RunId::N(_) => &[assertion::DIFFERS, assertion::RECORDS],
        _ => &[assertion::EQUAL, assertion::INVARIANTS, assertion::RECORDS],
    }
}

/// The streams of a scale.
// @spec NC-GYM-CARD-PROOF-1300, NC-GYM-CARD-PROOF-1301
pub fn streams_of(scale: Scale) -> Vec<&'static str> {
    if scale == Scale::Fast { vec![Y1, Z] } else { vec![Y1, Z, LIMITS] }
}

/// Makes a stream in its directory.
fn make_stream(name: &str, scratch: &Path) -> Result<Stream, ProofError> {
    let dir = scratch.join(format!("{name}-stream"));
    if name == LIMITS {
        let fixture = fixtures::fixture(name).ok_or_else(|| ProofError::new(70, "the fixture `limits` is not there"))?;
        fixtures::make(&fixture, &dir)?;
    } else {
        let example = limit_stream(if name == Z { "Y16" } else { name }).ok_or_else(|| ProofError::new(70, format!("the example {name} is not there")))?;
        example.write(&dir, "change")?;
    }
    Stream::read(name, &dir)
}

/// What the suite says of a kill of this run in its counts of faults.
fn fault_of(id: RunId) -> &'static str {
    match id {
        RunId::T2(KillPlace::Reading) => "kill-while-reading",
        RunId::T2(KillPlace::Commit) => "kill-in-the-commit",
        RunId::T2(KillPlace::Restore) => "kill-in-the-restore",
        _ => "kill-after-a-commit",
    }
}

/// A comparison while it is made.
struct Making<'a> {
    context: &'a SuiteContext,
    maker: Maker,
    streams: Vec<(Stream, Compared)>,
    /// The runs that ended with an error, each with its stream.
    errors: Vec<(String, ProofError)>,
}

/// `attack change` (§9.7).
// @spec NC-GYM-CARD-PROOF-1298, NC-GYM-CARD-PROOF-1300, NC-GYM-CARD-PROOF-1301, NC-GYM-CARD-PROOF-1305, NC-GYM-CARD-PROOF-1306
pub fn change(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let names: Vec<&str> = streams_of(context.scale).into_iter().filter(|name| context.case.as_ref().is_none_or(|case| case.starts_with(&format!("{name}-")))).collect();
    let unknown = || ProofError::usage(format!("attack change: no case is named {:?}", context.case.as_deref().unwrap_or_default()));
    if names.is_empty() {
        return Err(unknown());
    }
    let maker = Maker { executable: Executable::of(&context.binary)?, scratch: context.scratch.clone(), quiet: life_time_limit(Some(context.scale))? };
    let mut making = Making { context, maker, streams: vec![], errors: vec![] };
    let begun = run_cases(names, |name| guarded(|| making.throughout(name)));
    for stream in begun {
        making.streams.push(stream?);
    }
    let mut planned: Vec<(usize, PlannedRun)> = vec![];
    for (n, (stream, compared)) in making.streams.iter().enumerate() {
        let all = plan(&stream.name, &compared.facts, context.scale);
        planned.extend(all.into_iter().map(|run| (n, run)));
    }
    if let Some(case) = &context.case {
        let name = |(n, run): &(usize, PlannedRun)| format!("{}-{}", making.streams[*n].0.name, run.id);
        planned.retain(|run| name(run) == *case);
        if planned.is_empty() {
            return Err(unknown());
        }
    }
    planned.retain(|(_, run)| run.id != RunId::T0);
    let made = run_cases(planned, |(n, run)| (n, run.id, guarded(|| making.run(&making.streams[n].0, &run))));
    for (n, id, run) in made {
        match run {
            Ok(run) => making.streams[n].1.runs.push(run),
            Err(e) => making.errors.push((format!("{}-{id}", making.streams[n].0.name), e)),
        }
    }
    Ok(making.report())
}

impl Making<'_> {
    /// The stream, its throughout run, what the oracle makes of it and what it has.
    fn throughout(&self, name: &str) -> Result<(Stream, Compared), ProofError> {
        let stream = make_stream(name, &self.context.scratch)?;
        let t0 = PlannedRun { id: RunId::T0, lives: vec![runs::whole(crate::run::change::AFTER, None)] };
        let run = self.maker.make(&stream, &t0)?;
        let facts = facts_of(&stream, &self.maker.dir(&stream, "T0"))?;
        let compared = compared(&stream, facts, Some(outputs_of_the_oracle(&stream)?), vec![run]);
        Ok((stream, compared))
    }

    /// Makes a run and removes its directory when nothing in it will be asked for.
    fn run(&self, stream: &Stream, planned: &PlannedRun) -> Result<Run, ProofError> {
        let run = self.maker.make(stream, planned)?;
        // The files of a run that differs where it must not are evidence. Those of N1 to N5 have to differ.
        let t0 = self.streams.iter().find(|(s, _)| s.name == stream.name).and_then(|(_, compared)| compared.runs.first());
        let orderly = run.violations.is_empty() && run.lives.iter().all(|life| life.signal.is_some() || life.exit == Some(0));
        if orderly && (matches!(run.id, RunId::N(_)) || t0.is_some_and(|t0| t0.outputs == run.outputs)) {
            let dir = self.maker.dir(stream, &run.id.to_string());
            std::fs::remove_dir_all(&dir).map_err(|e| ProofError::new(74, format!("{}: {e}", dir.display())))?;
        }
        Ok(run)
    }

    fn report(self) -> SuiteReport {
        let mut comparison = Comparison::default();
        for (stream, mut compared) in self.streams {
            compared.runs.sort_by_key(|run| run.id);
            for run in &mut compared.runs {
                let name = run.id.to_string();
                self.maker.look_again(&stream, &name, run);
            }
            comparison.streams.push(compared);
        }
        let mut findings = judge(&comparison);
        let single = self.context.case.is_some();
        if single {
            // One run is no comparison, so what a whole one has to have is not asked for.
            findings.retain(|f| f.failed);
        }
        let mut report = report_of(self.context.scale, &comparison, &findings, single);
        for (id, error) in &self.errors {
            super::attack_cmd::failed_case(&mut report, id, error);
        }
        report
    }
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
    let mut report = SuiteReport::new(Suite::Change, scale);
    report.single_case = single_case;
    for stream in &comparison.streams {
        for run in stream.runs_made() {
            let about = |f: &&Finding| f.failed && f.run.as_ref().is_some_and(|(name, id)| (name, *id) == (&stream.name, run.id));
            let failed: Vec<&Finding> = findings.iter().filter(about).collect();
            let id = format!("{}-{}", stream.name, run.id);
            for name in assertions_of(run.id) {
                let of_it: Vec<String> = failed.iter().filter(|f| assertion_of(f.line) == *name).map(|f| format!("{}: {}", f.line, f.text)).collect();
                report.assert(name, of_it.is_empty(), || {
                    format!("{id}: {name}: {}; again with `card-year attack change --scale {} --case {id}`", of_it.join("; "), scale.name())
                });
            }
            *(if failed.is_empty() { &mut report.cases_passed } else { &mut report.cases_failed }) += 1;
            for life in &run.lives {
                if life.killed_in.is_some() {
                    report.fault(fault_of(run.id), life.landed);
                }
                match life.text.as_ref().and_then(|t| t.restored) {
                    Some((0, _)) => report.lives_fresh += 1,
                    Some(_) => report.lives_resumed += 1,
                    None => {}
                }
            }
        }
    }
    let result = outcome(findings);
    report.notes = if single_case { vec![] } else { report::report(comparison, findings) };
    if result == Outcome::Incomplete {
        let mut lines: Vec<&str> = findings.iter().map(|f| f.line).collect();
        lines.sort_unstable();
        lines.dedup();
        report.unavailable = Some(format!("the comparison is incomplete: {}", lines.join(", ")));
    }
    report
}
