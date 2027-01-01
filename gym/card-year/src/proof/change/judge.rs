// lane: proof-change
//! The judge of a comparison (`proof-design.md` §9.7, *The result*): the lines `SWITCH-012` to `SWITCH-052` of the rules leaf as
//! a function over records, digests and facts. It starts nothing and reads no file.

use super::facts::{Case, Facts};
use super::record::{LifePhase, LifeText, Sha};
use super::runs::{one_stage, KillPlace, Life, Outputs, Run, RunId, Stood};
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
        self.runs_made().filter(|run| matches!(run.id, RunId::T1(_) | RunId::T2(_))).filter_map(|run| Some((run, changed_at(run, &self.facts).ok()?)))
    }
}

/// The findings of one walk over a comparison.
struct Judge<'a> {
    found: Vec<Finding>,
    stream: &'a str,
}

impl Judge<'_> {
    fn fails(&mut self, line: &'static str, run: RunId, text: String) {
        self.found.push(Finding { line, failed: true, run: Some((self.stream.to_owned(), run)), text });
    }
}

/// The result of these findings.
// @spec NC-GYM-CARD-PROOF-1305, NC-GYM-CARD-RULES-SWITCH-036
pub fn outcome(findings: &[Finding]) -> Outcome {
    match (findings.iter().any(|f| f.failed), findings.is_empty()) {
        (true, _) => Outcome::Failed,
        (false, false) => Outcome::Incomplete,
        (false, true) => Outcome::Passed,
    }
}

/// Every line that the comparison does not meet.
// @spec NC-GYM-CARD-PROOF-1305
pub fn judge(comparison: &Comparison) -> Vec<Finding> {
    let mut found = vec![];
    for stream in &comparison.streams {
        let mut judge = Judge { found: vec![], stream: &stream.name };
        judge.stream_fails(stream);
        found.extend(judge.found);
        missing_in(stream, &mut found);
    }
    missing_everywhere(comparison, &mut found);
    found
}

// ---- what makes a comparison failed ----

/// The text of a life that is known to have one.
fn text(life: &Life) -> Option<&LifeText> {
    life.text.as_ref()
}

fn is_killed(life: &Life) -> bool {
    life.signal.is_some()
}

/// The arguments of a life without what may differ between two: the version with the number of operators that follows from
/// it, the stop, the kill, the directory and the files of the run.
// @spec NC-GYM-CARD-PROOF-1299, NC-GYM-CARD-RULES-SWITCH-029
fn in_common(arguments: &[String]) -> Option<LifeArgs> {
    let mut args = LifeArgs::parse(arguments).ok()?;
    let version = args.apply_rules.take().unwrap_or(AFTER);
    // Any other partition stays, and then differs from that of the other lives.
    if args.plan.topology.partition == one_stage(version).partition {
        args.plan.topology.partition = vec![];
    }
    args.plan.kill = None;
    Some(LifeArgs { dir: PathBuf::new(), evidence: None, life_record: args.life_record.map(|_| PathBuf::new()), stop_at_epoch: None, ..args })
}

/// The `E` of a changed run, or why it is none.
// @spec NC-GYM-CARD-RULES-SWITCH-028
fn changed_at(run: &Run, facts: &Facts) -> Result<u64, String> {
    let texts: Vec<&LifeText> = run.lives.iter().filter_map(text).collect();
    if texts.len() != run.lives.len() {
        return Err("a life has no record".into());
    }
    let first = texts.iter().take_while(|t| t.rules == BEFORE).count();
    let (before, after) = texts.split_at(first);
    let (Some(begin), Some(stop)) = (before.first(), before.last()) else { return Err(format!("required a first life with version {BEFORE}, found version {}", texts.first().map_or(0, |t| t.rules))) };
    if after.is_empty() || after.iter().any(|t| t.rules != AFTER) {
        return Err(format!("required lives with version {BEFORE} and then with version {AFTER}, found {:?}", texts.iter().map(|t| t.rules).collect::<Vec<_>>()));
    }
    if begin.restored != Some((0, 0)) || begin.first != Some(0) {
        return Err(format!("required a first part from position 0, found one from {:?}", begin.restored));
    }
    let Some(e) = stop.stopped.filter(|e| facts.offered.contains(e)) else { return Err(format!("required a first part that stops at an offered barrier, found {:?}", stop.stopped)) };
    // The first restore of the second part that ended; one that was cut short was of the same epoch.
    let resumed = after.iter().find_map(|t| t.restored).map(|(epoch, _)| epoch);
    let none_between = after.iter().take_while(|t| t.restored.is_none()).all(|t| t.phase == Some(LifePhase::Restore(e)));
    if resumed != Some(e) || !none_between {
        return Err(format!("required a second part that resumes from epoch {e}, found {resumed:?}"));
    }
    Ok(e)
}

/// The lives that were cut short, each with the life of the next restore that ended: one that put the run back below the
/// position reached, or that followed a life whose own restore had not ended.
fn cut_short(run: &Run) -> impl Iterator<Item = (&Life, &Life)> {
    run.lives.iter().enumerate().filter(|(_, life)| is_killed(life)).filter_map(|(n, life)| {
        let next = run.lives[n + 1..].iter().find(|l| restored(l).is_some())?;
        let (text, (_, position)) = (text(life)?, text(next)?.restored?);
        (text.restored.is_none() || text.reached.is_some_and(|reached| position < reached)).then_some((life, next))
    })
}

fn restored(life: &Life) -> Option<u64> {
    text(life).and_then(|t| t.restored).map(|(epoch, _)| epoch)
}

impl Judge<'_> {
    fn stream_fails(&mut self, stream: &Compared) {
        let empty = sha256(&vec![0; stream.table_bytes as usize]);
        for run in stream.runs_made() {
            self.lives(run, &empty);
            match run.id {
                RunId::T0 => self.throughout(run, stream),
                RunId::N(n) => self.must_differ(n, run, stream),
                _ => self.must_be_equal(run, stream),
            }
        }
        self.witness(stream);
    }

    /// What holds for the record of every life, whatever its run.
    fn lives(&mut self, run: &Run, empty: &Sha) {
        let mut committed = 0;
        let mut before: Option<&LifeText> = None;
        for (n, life) in run.lives.iter().enumerate() {
            // @spec NC-GYM-CARD-PROOF-1317
            if !is_killed(life) && life.exit != Some(0) {
                self.fails("PROOF-1317", run.id, format!("life {n}: required exit code 0, found {:?}: {}", life.exit, life.stderr.trim_end()));
            }
            // @spec NC-GYM-CARD-PROOF-693
            if life.killed_in.is_some() && !(life.landed && life.signal == Some(9)) {
                self.fails("PROOF-693", run.id, format!("life {n}: its planned kill, in the phase {:?}, did not land", life.killed_in));
            }
            self.evidence(run, n, life);
            let Some(text) = text(life) else { continue };
            if let Some(why) = began_wrong(run.id, text, life.stood.as_ref(), empty) {
                self.fails("SWITCH-041", run.id, format!("life {n}: {why}"));
            }
            let found = life.stood.map_or(0, |s| s.epoch);
            // A commit that was cut short may have left its image or not.
            let may_be = before.and_then(|t| t.phase).filter(|phase| *phase == LifePhase::Commit(found));
            if found != committed && may_be.is_none() {
                self.fails("SWITCH-041", run.id, format!("life {n}: the run had committed epoch {committed}, and it began at {found}"));
            }
            committed = text.committed.unwrap_or(found);
            before = Some(text);
        }
    }

    /// The record of a life, and the evidence of its kill.
    // @spec NC-GYM-CARD-RULES-SWITCH-018, NC-GYM-CARD-RULES-SWITCH-045, NC-GYM-CARD-RULES-SWITCH-046
    fn evidence(&mut self, run: &Run, n: usize, life: &Life) {
        let mut fails = |why: String| self.fails("SWITCH-046", run.id, format!("life {n}: {why}"));
        let Some(text) = text(life) else { return fails("it left no record".into()) };
        if life.record_now != Some(life.record_sha256) {
            fails("its record was changed after it had ended".into());
        }
        let orderly = text.stopped.or(text.ended).is_some();
        if !is_killed(life) {
            if text.cut || (life.exit == Some(0) && !orderly) {
                fails("its own lines end as before a kill, and nothing says that it was killed".into());
            }
            return;
        }
        if orderly || !text.cut {
            return fails("it is recorded as killed, and its own lines are not those of a life that was".into());
        }
        if life.killed_in != text.phase {
            fails(format!("it is recorded as killed in the phase {:?}, and wrote that it was in {:?}", life.killed_in, text.phase));
        }
        let next = run.lives[n + 1..].iter().filter_map(self::text).find_map(|t| t.restored);
        let fits = match (text.phase, next) {
            (Some(LifePhase::Reading), Some((_, position))) => text.reached.is_some_and(|reached| position <= reached),
            (Some(LifePhase::Commit(epoch)), Some((resumed, _))) => resumed <= epoch,
            (Some(LifePhase::Restore(epoch)), Some((resumed, _))) => resumed == epoch && text.first.is_none(),
            _ => false,
        };
        if !fits {
            fails(format!("the next restore ended at {next:?}, which does not fit a kill in the phase {:?} at position {:?}", text.phase, text.reached));
        }
    }

    // @spec NC-GYM-CARD-RULES-SWITCH-013
    fn throughout(&mut self, run: &Run, stream: &Compared) {
        let whole = |t: &LifeText| t.rules == AFTER && t.restored == Some((0, 0)) && t.first == Some(0) && t.ended.is_some() && t.records == Some(stream.facts.records);
        let one = matches!(&run.lives[..], [life] if !is_killed(life) && text(life).is_some_and(whole));
        if !one {
            self.fails("SWITCH-013", run.id, format!("required one life of version {AFTER} over the whole stream, found {} lives, or one that is another", run.lives.len()));
        }
        if let Some(difference) = stream.oracle.as_ref().and_then(|oracle| difference(oracle, &run.outputs)) {
            self.fails("SWITCH-013", run.id, format!("it differs from the oracle: {difference}"));
        }
    }

    // @spec NC-GYM-CARD-RULES-SWITCH-012, NC-GYM-CARD-RULES-SWITCH-040
    fn must_be_equal(&mut self, run: &Run, stream: &Compared) {
        if run.id != RunId::T3 {
            if let Err(why) = changed_at(run, &stream.facts) {
                self.fails("SWITCH-028", run.id, why);
            }
        }
        if let Some(difference) = stream.run(RunId::T0).and_then(|t0| difference(&t0.outputs, &run.outputs)) {
            self.fails("SWITCH-040", run.id, format!("it differs from the throughout run: {difference}"));
        }
        // @spec NC-GYM-CARD-PROOF-1308
        for violation in &run.violations {
            self.fails("PROOF-1308", run.id, violation.clone());
        }
    }

    fn must_differ(&mut self, n: u32, run: &Run, stream: &Compared) {
        let facts = &stream.facts;
        let line = match n {
            1 => "SWITCH-030",
            2 => "SWITCH-031",
            3 => "SWITCH-032",
            4 => "SWITCH-033",
            _ => "SWITCH-034",
        };
        if let Err(why) = is_described(n, run, facts) {
            self.fails(line, run.id, why);
        }
        if run.outputs.tables.len() != facts.barriers.len() {
            self.fails("SWITCH-012", run.id, format!("required a table at each of {} barriers, found {}", facts.barriers.len(), run.outputs.tables.len()));
        }
        // @spec NC-GYM-CARD-RULES-SWITCH-035
        let e = facts.offered.last().and_then(|e| facts.barrier(*e)).map_or(0, |b| b.next);
        let gives = |slot: u32| run.responses.get(&slot).copied().unwrap_or(response::NONE);
        let decided = facts.requests.iter().any(|r| match n {
            3 => r.position >= e && r.code == response::APPROVED && gives(r.slot) == response::DECLINED_NOT_OPEN,
            _ => r.is_refused() && gives(r.slot) == response::APPROVED,
        });
        if !decided {
            let what = if n == 3 { "answers \"not open\" to no request after the change that the throughout run approves" } else { "approves no request that the throughout run refuses at the limit" };
            self.fails("SWITCH-035", run.id, format!("it {what}"));
        }
    }

    /// The witness N4, and that every other life is of the same program with the same arguments.
    // @spec NC-GYM-CARD-RULES-SWITCH-029
    fn witness(&mut self, stream: &Compared) {
        let Some(n4) = stream.run(RunId::N(4)) else { return };
        if !n4.limit_dead {
            self.fails("SWITCH-029", n4.id, "its first part did not dead-letter the first LIMIT_SET with reason 11 at operator 0".into());
        }
        let witness = &n4.lives[0];
        for run in stream.runs_made().filter(|run| !matches!(run.id, RunId::N(2 | 3))) {
            for (n, life) in run.lives.iter().enumerate() {
                if life.executable != witness.executable {
                    self.fails("SWITCH-029", run.id, format!("life {n} was started from a file with another SHA-256 than the first part of N4"));
                }
                let common = in_common(&life.arguments);
                if common.is_none() || common != in_common(&witness.arguments) {
                    self.fails("SWITCH-029", run.id, format!("life {n} has other arguments than the first part of N4: {}", life.arguments.join(" ")));
                }
            }
        }
    }
}

/// Where two runs differ first, by name.
// @spec NC-GYM-CARD-RULES-SWITCH-012
fn difference(required: &Outputs, found: &Outputs) -> Option<String> {
    let epochs: BTreeSet<&u64> = required.tables.keys().chain(found.tables.keys()).collect();
    if let Some(epoch) = epochs.into_iter().find(|epoch| required.tables.get(epoch) != found.tables.get(epoch)) {
        return Some(format!("the table of epoch {epoch}"));
    }
    let rest = [("the last table", required.last == found.last), ("egress", required.egress == found.egress), ("the dead letters", required.dlq == found.dlq)];
    rest.iter().find(|(_, equal)| !equal).map(|(name, _)| (*name).to_owned())
}

/// Why a life did not begin with the last table of its run, at the record after it.
// @spec NC-GYM-CARD-RULES-SWITCH-041
fn began_wrong(id: RunId, text: &LifeText, stood: Option<&Stood>, empty: &Sha) -> Option<String> {
    let began = text.restored?;
    let place = stood.map_or((0, 0), |s| (s.epoch, s.position));
    if began != place {
        return Some(format!("required a restore that ends at epoch and position {place:?}, found {began:?}"));
    }
    let table = match (stood, id) {
        (None, _) => *empty,
        (Some(s), RunId::N(2)) => s.without_counts,
        // Its second part begins with nothing; its first part is a life like any other.
        (Some(s), RunId::N(3)) if text.rules == AFTER => s.blank,
        (Some(s), _) => s.table,
    };
    if text.table != Some(table) {
        return Some(format!("its table is not the one the run had committed at epoch {}", place.0));
    }
    text.first.filter(|first| *first != place.1).map(|first| format!("required position {} as its first record, found {first}", place.1))
}

/// Why a run is not the run that its line describes.
// @spec NC-GYM-CARD-RULES-SWITCH-030, NC-GYM-CARD-RULES-SWITCH-031, NC-GYM-CARD-RULES-SWITCH-032, NC-GYM-CARD-RULES-SWITCH-033, NC-GYM-CARD-RULES-SWITCH-034
fn is_described(n: u32, run: &Run, facts: &Facts) -> Result<(), String> {
    let texts: Vec<&LifeText> = run.lives.iter().filter_map(text).collect();
    let from_the_start = texts.first().is_some_and(|t| t.restored == Some((0, 0)));
    let to_the_end = texts.last().is_some_and(|t| t.ended.is_some());
    if texts.len() != run.lives.len() || !from_the_start || !to_the_end {
        return Err("required lives that begin with the stream and end with it".into());
    }
    let versions: Vec<u32> = texts.iter().map(|t| t.rules).collect();
    // A barrier behind the first limit, where the version changes.
    let after_the_limit = |from: u32, to: u32| {
        let stopped = texts[0].stopped.and_then(|epoch| facts.barrier(epoch));
        let behind = stopped.zip(facts.limit).is_some_and(|(barrier, (limit, _))| barrier.next > limit);
        if versions != [from, to] || !behind {
            return Err(format!("required version {from} up to a barrier behind the first LIMIT_SET and version {to} after it, found versions {versions:?} and a stop at {:?}", texts[0].stopped));
        }
        Ok(())
    };
    match n {
        1 if versions.iter().any(|version| *version != BEFORE) => Err(format!("required version {BEFORE} throughout, found {versions:?}")),
        1 => Ok(()),
        2 => {
            changed_at(run, facts)?;
            let cut = cut_short(run).any(|(life, next)| text(life).is_some_and(|t| t.rules == AFTER) && restored(next).is_some_and(|epoch| facts.counted.contains(&epoch)));
            if cut { Ok(()) } else { Err(format!("required a life of version {AFTER} that is killed and resumed where an account has a count above 0")) }
        }
        3 => changed_at(run, facts).map(drop),
        4 => after_the_limit(BEFORE, AFTER),
        _ => after_the_limit(AFTER, BEFORE),
    }
}

// ---- what makes a comparison incomplete ----

/// Enters a line that says what a passed comparison has.
fn misses(found: &mut Vec<Finding>, met: bool, line: &'static str, text: impl FnOnce() -> String) {
    if !met {
        found.push(Finding { line, failed: false, run: None, text: text() });
    }
}

/// What each stream needs by itself.
fn missing_in(stream: &Compared, found: &mut Vec<Finding>) {
    let (name, facts) = (&stream.name, &stream.facts);
    // @spec NC-GYM-CARD-RULES-SWITCH-047
    let foreign: Vec<String> = stream.runs.iter().filter(|run| !stream.made(run)).map(|run| run.id.to_string()).collect();
    misses(found, foreign.is_empty(), "SWITCH-047", || format!("{name}: not made by this program, each from a directory without results: {}", foreign.join(", ")));
    // @spec NC-GYM-CARD-RULES-SWITCH-044
    misses(found, stream.oracle.is_some() && stream.run(RunId::T0).is_some(), "SWITCH-044", || format!("{name}: no throughout run was compared with the oracle"));
    // @spec NC-GYM-CARD-RULES-SWITCH-017
    let absent: Vec<String> = (1..=5).filter(|n| stream.run(RunId::N(*n)).is_none()).map(|n| format!("N{n}")).collect();
    misses(found, absent.is_empty(), "SWITCH-017", || format!("{name}: not made: {}", absent.join(", ")));
    // @spec NC-GYM-CARD-RULES-SWITCH-025
    let tried: BTreeSet<u64> = stream.changed().map(|(_, e)| e).collect();
    let (first, last) = (facts.offered.first(), facts.offered.last());
    let in_july = |epochs: &BTreeSet<u64>| epochs.iter().any(|e| facts.in_july(*e));
    let enough = if facts.days <= 92 {
        facts.offered.iter().all(|e| tried.contains(e))
    } else {
        [first, last].into_iter().flatten().all(|e| tried.contains(e)) && (!facts.has_july() || in_july(&tried))
    };
    misses(found, enough && first.is_some(), "SWITCH-025", || {
        let left: Vec<String> = facts.offered.iter().filter(|e| !tried.contains(e)).map(u64::to_string).collect();
        format!("{name}: no change was tried at the offered epochs {}", if left.len() > 100 { format!("but {tried:?}") } else { left.join(", ") })
    });
    // @spec NC-GYM-CARD-RULES-SWITCH-048
    if facts.days > 92 {
        let there = |e: &u64| if facts.has_july() { facts.in_july(*e) } else { Some(e) == last };
        let lacking: Vec<String> = [16, 19, 51].into_iter().filter(|case| !tried.iter().any(|e| there(e) && facts.stands(*case, *e))).map(|case| format!("SWITCH-0{case}")).collect();
        misses(found, lacking.is_empty(), "SWITCH-048", || format!("{name}: at no change in July, or at the last offered one, stands the case of {}", lacking.join(", ")));
    }
}

/// The name of the line about a case.
fn line_of(case: Case) -> &'static str {
    match case {
        14 => "SWITCH-014",
        15 => "SWITCH-015",
        16 => "SWITCH-016",
        19 => "SWITCH-019",
        20 => "SWITCH-020",
        21 => "SWITCH-021",
        22 => "SWITCH-022",
        23 => "SWITCH-023",
        24 => "SWITCH-024",
        51 => "SWITCH-051",
        _ => "SWITCH-052",
    }
}

/// What one stream may bring for all.
fn missing_everywhere(comparison: &Comparison, found: &mut Vec<Finding>) {
    let streams = &comparison.streams;
    // @spec NC-GYM-CARD-RULES-SWITCH-015, NC-GYM-CARD-RULES-SWITCH-016, NC-GYM-CARD-RULES-SWITCH-019, NC-GYM-CARD-RULES-SWITCH-020
    // @spec NC-GYM-CARD-RULES-SWITCH-051, NC-GYM-CARD-RULES-SWITCH-052
    for case in [15, 16, 19, 20, 51, 52] {
        let met = streams.iter().any(|s| s.changed().any(|(_, e)| s.facts.stands(case, e)));
        misses(found, met, line_of(case), || "no change was made at a barrier with this case".into());
    }
    // @spec NC-GYM-CARD-RULES-SWITCH-014, NC-GYM-CARD-RULES-SWITCH-021
    for case in [14, 21] {
        let met = |s: &Compared, life: &Life, next: &Life| {
            let needed = restored(next).and_then(|epoch| s.facts.resumed.get(&case)?.get(&epoch).copied());
            text(life).is_some_and(|t| t.rules == AFTER) && needed.is_some_and(|position| text(next).is_some_and(|t| t.read_up_to() > position))
        };
        let met = streams.iter().any(|s| s.changed().any(|(run, _)| cut_short(run).any(|(life, next)| met(s, life, next))));
        misses(found, met, line_of(case), || "no life with version 5 was killed and resumed at a barrier with this case".into());
    }
    // @spec NC-GYM-CARD-RULES-SWITCH-022, NC-GYM-CARD-RULES-SWITCH-023, NC-GYM-CARD-RULES-SWITCH-024
    for case in [22, 23, 24] {
        misses(found, streams.iter().any(|s| s.facts.whole.contains(&case)), line_of(case), || "no stream has this case".into());
    }
    // @spec NC-GYM-CARD-RULES-SWITCH-026
    let places = [KillPlace::Reading, KillPlace::Commit, KillPlace::Restore];
    let absent: Vec<String> = places.into_iter().filter(|place| !streams.iter().any(|s| s.changed().any(|(run, e)| is_cut(*place, run, e, &s.facts)))).map(|place| RunId::T2(place).to_string()).collect();
    misses(found, absent.is_empty(), "SWITCH-026", || format!("no changed run has the kill of {}", absent.join(", ")));
    // @spec NC-GYM-CARD-RULES-SWITCH-027
    let back = streams.iter().any(|s| s.runs_made().any(|run| run.id == RunId::T3 && goes_back_and_forth(run, &s.facts)));
    misses(found, back, "SWITCH-027", || "no run changes to version 5 at least twice, each time at an offered barrier, and ends with it".into());
}

/// Whether a changed run has the kill of `SWITCH-026` at this place.
fn is_cut(place: KillPlace, run: &Run, e: u64, facts: &Facts) -> bool {
    let checkpoint = facts.barrier(e).map_or(0, |b| b.next);
    cut_short(run).any(|(life, next)| {
        let Some(t) = text(life) else { return false };
        match place {
            KillPlace::Reading => t.rules == BEFORE && t.phase == Some(LifePhase::Reading) && t.reached.is_some_and(|reached| reached < checkpoint),
            KillPlace::Commit => t.rules == BEFORE && t.phase == Some(LifePhase::Commit(e)) && restored(next).is_some_and(|epoch| epoch < e),
            _ => t.rules == AFTER && t.phase == Some(LifePhase::Restore(e)),
        }
    })
}

/// Whether a run is one of `SWITCH-006` that changes to version 5 twice or more and ends with it.
fn goes_back_and_forth(run: &Run, facts: &Facts) -> bool {
    let texts: Vec<&LifeText> = run.lives.iter().filter_map(text).collect();
    let changes = texts.windows(2).filter(|pair| (pair[0].rules, pair[1].rules) == (BEFORE, AFTER)).count();
    let offered = texts.iter().rev().skip(1).all(|t| t.stopped.is_some_and(|epoch| facts.offered.contains(&epoch)));
    texts.len() == run.lives.len() && changes >= 2 && offered && texts.last().is_some_and(|t| t.rules == AFTER && t.ended.is_some())
}

/// Whether the claim is shown for a year: the comparison passed, and a stream of 365 days or more was changed in July.
// @spec NC-GYM-CARD-RULES-SWITCH-050
pub fn shows_a_year(comparison: &Comparison, outcome: Outcome) -> bool {
    outcome == Outcome::Passed && comparison.streams.iter().any(|s| s.facts.days >= 365 && s.changed().any(|(_, e)| s.facts.in_july(e)))
}
