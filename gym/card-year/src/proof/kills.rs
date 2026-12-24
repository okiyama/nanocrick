// lane: proof-kill
//! The suite `kills`: seeded kill schedules and the fixed plans (`proof-design.md` §3, §5.5).

use super::args::KillChoice;
use super::compare::payments::{payment_cases, STOPPED_AT};
use super::fixtures::{fixture, make, Fixture};
use super::epochs::Epochs;
use super::image;
use super::life::{Evidence, Phase};
use super::parent::{assertion, barrier_list, equals_oracle, kill_run_looking, kill_run_with, Checked, Demands, KillRun, KillRunSpec, LifeRecord};
use super::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use super::pool::{guarded, run_cases};
use super::predict::{model, predict, Barrier, Prediction};
use super::scale::constants;
use super::schedule::CommitKind;
use super::{rundir, CommandEnd, ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::files;
use crate::world::{Manifest, WorldParams};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

pub(crate) mod aimed;
pub(crate) mod floors;
pub(crate) mod roots;
#[cfg(test)]
mod tests;

use floors::Landings;

/// Which kills a case makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Schedule {
    /// A seeded schedule.
    Seeded {
        /// `K`.
        seed: u64,
        /// `M`.
        kills: u32,
    },
    /// The explicit plans of [`survivor_0_plans`].
    Survivor0,
    /// The explicit plans of [`uncredited_plans`].
    Uncredited,
    /// The explicit plans of [`dead_letter_plans`].
    DeadLetters,
    /// The explicit plans of [`aimed::plans`].
    Aimed,
}

/// One kill run of the suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct KillCase {
    /// The fixture, `year` or the payment case.
    pub stream: &'static str,
    /// The kills.
    pub schedule: Schedule,
}

impl KillCase {
    /// The id `--case` takes.
    pub(crate) fn id(&self) -> String {
        match self.schedule {
            Schedule::Seeded { seed, .. } => format!("{}-seed-{seed}", self.stream),
            Schedule::Survivor0 => format!("{}-survivor-0", self.stream),
            Schedule::Uncredited => format!("{}-uncredited", self.stream),
            Schedule::DeadLetters => format!("{}-dead-letters", self.stream),
            Schedule::Aimed => format!("{}-aimed", self.stream),
        }
    }
}

/// The streams, each with the seed of its first schedule; its others count up from it. A plan depends on the seed and
/// little on the stream, so each stream has a range of its own, as long as the scale `long` needs. The first two are chosen so
/// that the scale `fast` reaches every sum that [`judge`] demands four times or more (`proof-design.md` §5.5, *Counted
/// by the suite*): seeds 1 to 3 over `short` land no kill past the end of a restore, and 115 to 117 over
/// `hostile-short` only three `dlq` kills.
/// The last three are the streams of rules version 2.
// @spec NC-GYM-CARD-PROOF-701
const FIRST_SEEDS: [(&str, u64); 8] =
    [("short", 15), ("hostile-short", 116), ("golden", 216), ("hostile", 316), ("slice", 416), ("payments", 516), ("hostile-payments", 616), (YEAR, 716)];

/// The world parameter set that runs once, under one schedule and alone on the machine, and is compared with the oracle
/// through its killed run (PROOF-622, PROOF-623, PROOF-664).
const YEAR: &str = "year";

/// The payment case whose image of epoch [`STOPPED_AT`] holds a payment that is not credited (`proof-design.md` §9.3).
const UNCREDITED: &str = "P2";

/// The payment cases that are killed: a payment in time, one after the cut-off, and one before a barrier without a TICK.
const PAYMENT_CASES: [&str; 3] = ["P1", UNCREDITED, "P21"];

/// Every case of a scale (PROOF-150 to PROOF-152, PROOF-457, PROOF-459, PROOF-461, PROOF-620 to PROOF-622, PROOF-725).
// @spec NC-GYM-CARD-PROOF-150, NC-GYM-CARD-PROOF-151, NC-GYM-CARD-PROOF-152, NC-GYM-CARD-PROOF-457, NC-GYM-CARD-PROOF-461, NC-GYM-CARD-PROOF-701
// @spec NC-GYM-CARD-PROOF-620, NC-GYM-CARD-PROOF-621, NC-GYM-CARD-PROOF-622, NC-GYM-CARD-PROOF-725, NC-GYM-CARD-PROOF-904, NC-GYM-CARD-PROOF-905, NC-GYM-CARD-PROOF-1103
pub(crate) fn cases(scale: Scale) -> Vec<KillCase> {
    let n = constants(scale);
    let [short, hostile_short, golden, hostile, slice, payments, hostile_payments, year] = FIRST_SEEDS;
    let larger = if scale == Scale::Fast { 0 } else { n.kill_seeds };
    let table = [
        (short, n.kill_seeds, n.kills_per_run),
        (hostile_short, n.kill_seeds, n.kills_per_run),
        (golden, larger, n.kills_per_run),
        (hostile, larger, n.kills_per_run),
        (slice, u32::from(n.slice_kills > 0), n.slice_kills),
        (payments, n.payments_kill_seeds, n.kills_per_run),
        (hostile_payments, n.hostile_payments_kill_seeds, n.kills_per_run),
        (year, u32::from(n.year_kills > 0), n.year_kills),
    ];
    let mut cases = Vec::new();
    for ((stream, first), seeds, kills) in table {
        // `year` runs under its schedule alone.
        if seeds > 0 && stream != YEAR {
            cases.push(KillCase { stream, schedule: Schedule::Survivor0 });
        }
        cases.extend((first..).take(seeds as usize).map(|seed| KillCase { stream, schedule: Schedule::Seeded { seed, kills } }));
    }
    cases.push(KillCase { stream: hostile_payments.0, schedule: Schedule::DeadLetters });
    cases.extend(PAYMENT_CASES.into_iter().flat_map(|stream| [Schedule::Survivor0, Schedule::Aimed].map(|schedule| KillCase { stream, schedule })));
    cases.push(KillCase { stream: UNCREDITED, schedule: Schedule::Uncredited });
    cases
}

/// The explicit plans that leave survivor 0 twice: a pull halfway to the first CHECKPOINT, then the first storage
/// call of the first commit (PROOF-459). `None` when nothing lies before the first CHECKPOINT.
// @spec NC-GYM-CARD-PROOF-459
pub(crate) fn survivor_0_plans(first: &Barrier) -> Option<Vec<Plan>> {
    if first.position == 0 {
        return None;
    }
    let plan = |class, index, partition| Plan {
        kill: Some(Kill { class, epoch_id: first.epoch_id, index: KillIndex::At(index), cut: Cut::Whole }),
        topology: PlanTopology { partition, ..PlanTopology::default() },
        tail: Tail { egress: 200, dlq: 100, fill_seed: 1 },
    };
    // Calls 0 and 1 of a commit are the syncs of the two sinks.
    Some(vec![plan(KillClass::Source, first.position / 2, vec![3]), plan(KillClass::Commit, 2, vec![1, 1, 1])])
}

/// The explicit plan that kills right after a commit whose image holds a payment that has arrived and is not credited.
// @spec NC-GYM-CARD-PROOF-725
pub(crate) fn uncredited_plans() -> Vec<Plan> {
    vec![Plan {
        kill: Some(Kill { class: KillClass::Commit, epoch_id: STOPPED_AT, index: KillIndex::After, cut: Cut::Whole }),
        // Records are pulled one at a time, so the pull after the CHECKPOINT is the first thing after the commit.
        topology: PlanTopology { partition: vec![2, 1], batch: 1, ring: 1, ..PlanTopology::default() },
        tail: Tail { egress: 200, dlq: 100, fill_seed: 1 },
    }]
}

/// Kills as explicit plans: the partitions of §5.3 in turn, the defaults for the rest, and garbage before each life.
fn in_turn(kills: impl IntoIterator<Item = Kill>) -> Vec<Plan> {
    let partitions = [vec![3], vec![2, 1], vec![1, 2], vec![1, 1, 1]];
    let plan = |(kill, partition)| Plan {
        kill: Some(kill),
        topology: PlanTopology { partition, ..PlanTopology::default() },
        tail: Tail { egress: 200, dlq: 100, fill_seed: 1 },
    };
    kills.into_iter().zip(partitions.into_iter().cycle()).map(plan).collect()
}

/// The explicit plans that kill in the last dead letter of each interval that has one.
// @spec NC-GYM-CARD-PROOF-904
pub(crate) fn dead_letter_plans(stream: &Prediction) -> Vec<Plan> {
    let mut before = 0;
    let mut kills = Vec::new();
    for barrier in &stream.barriers {
        let written = stream.dead_letters.partition_point(|(position, _)| *position < barrier.position) as u64;
        if written > before {
            kills.push(Kill { class: KillClass::Dlq, epoch_id: barrier.epoch_id, index: KillIndex::At(written - 1), cut: Cut::Bytes(64) });
        }
        before = written;
    }
    in_turn(kills)
}

/// The checks that a case owes beside those that every kill run makes, each with the number of times it is made.
pub(crate) fn owes(case: &KillCase) -> Vec<(&'static str, u64)> {
    match case.schedule {
        Schedule::Survivor0 => vec![(assertion::ORACLE, 1)],
        Schedule::Seeded { .. } if case.stream == YEAR => vec![(assertion::ORACLE, 1), (roots::EVERY_BARRIER, 1), (assertion::KILLED_ORACLE, 1)],
        Schedule::Uncredited => vec![(assertion::AT_REST, 1), (assertion::KILLED_ORACLE, 1)],
        Schedule::Aimed => vec![
            (aimed::VALUES, aimed::LOOKS),
            (aimed::ALL_LANDED, 1),
            (aimed::STATEMENT, 1),
            (roots::EVERY_BARRIER, 1),
            (assertion::KILLED_ORACLE, 1),
        ],
        Schedule::Seeded { .. } | Schedule::DeadLetters => vec![],
    }
}

/// Makes the checks on a kill run that has ended: those a finished `killed/` is held to, and whether every check the
/// case owes was made. Removes `killed/` when all of them passed.
// @spec NC-GYM-CARD-PROOF-908, NC-GYM-CARD-PROOF-909, NC-GYM-CARD-PROOF-910, NC-GYM-CARD-PROOF-913, NC-GYM-CARD-PROOF-1101, NC-GYM-CARD-PROOF-1104
pub(crate) fn hold(case: &KillCase, run: &mut KillRun, killed: &Path) {
    // A run that a failed check or a kill that did not land cut short says so, and owes nothing further.
    if run.lives.last().is_none_or(|life| life.plan.kill.is_some()) {
        return;
    }
    let owed = owes(case);
    let at_the_end = |name: &str| owed.iter().any(|(owed, _)| *owed == name);
    let aimed = aimed::AIMED.iter().find(|aimed| case.schedule == Schedule::Aimed && aimed.stream == case.stream);
    if let Some(aimed) = aimed {
        let landed = aimed::all_landed(aimed, run);
        enter(run, Ok(landed));
    }
    let reached = at_the_end(assertion::KILLED_ORACLE) && reached_the_end(run, killed);
    if reached {
        if let Some(aimed) = aimed {
            enter(run, last_image(killed).map(|image| aimed::statement_held(aimed, &image)));
        }
        if at_the_end(roots::EVERY_BARRIER) {
            enter(run, roots::every_barrier(killed));
        }
    }
    for (name, wanted) in owed {
        // The comparison comes last, because it removes the outputs of a run that passed.
        let made = run.assertions.iter().find(|a| a.0 == name).map_or(0, |a| a.1);
        if made < wanted && !(reached && name == assertion::KILLED_ORACLE) {
            run.end.failed.push(format!("{name}: checked {made} times, not {wanted}"));
        }
    }
    if reached {
        // An error is a failure of the case, and what the kills showed is still reported.
        if let Err(e) = compare_and_remove(run, killed, |dir| equals_oracle(assertion::KILLED_ORACLE, dir)) {
            run.end.failed.push(format!("{}: {e}", assertion::KILLED_ORACLE));
        }
    }
}

/// Enters a check made once in a run, or why it could not be made.
fn enter(run: &mut KillRun, checked: Result<Checked, ProofError>) {
    match checked {
        Ok(Checked { assertion, failure }) => {
            run.assertions.push((assertion, 1, u64::from(failure.is_some())));
            run.end.failed.extend(failure.map(|why| format!("{assertion}: {why}")));
        }
        Err(e) => run.end.failed.push(e.to_string()),
    }
}

/// Whether the finishing life exited with 0, which alone leaves a summary, and the last barrier has its `epoch` line.
fn reached_the_end(run: &mut KillRun, killed: &Path) -> bool {
    if run.summary.is_empty() {
        return false;
    }
    let line = || Ok::<_, ProofError>(barrier_list(killed)?.last().zip(Some(Epochs::read(killed)?)).is_some_and(|(last, lines)| lines.epoch(last.epoch_id).is_some()));
    line().unwrap_or_else(|e| {
        run.end.failed.push(e.to_string());
        false
    })
}

/// The newest valid image of a directory.
fn last_image(dir: &Path) -> Result<image::Image, ProofError> {
    image::newest(dir)?.map(|(_, image)| image).ok_or_else(|| ProofError::new(65, format!("{}: no valid image", dir.display())))
}

/// Names the streams whose reference was compared with the oracle.
// @spec NC-GYM-CARD-PROOF-912
pub(crate) fn note_references(report: &mut SuiteReport, runs: &[(&'static str, KillRun)]) {
    let compared = |run: &KillRun| run.assertions.iter().any(|a| a.0 == assertion::ORACLE && a.1 > 0);
    let streams: BTreeSet<&str> = runs.iter().filter(|(_, run)| compared(run)).map(|(stream, _)| *stream).collect();
    let names = if streams.is_empty() { "none".to_owned() } else { streams.into_iter().collect::<Vec<_>>().join(", ") };
    report.notes.push(format!("reference compared with the oracle over: {names}"));
}

/// The rules version of a stream; the payment cases are written for version 2.
fn version_of(stream: &str) -> Option<u32> {
    if PAYMENT_CASES.contains(&stream) { Some(2) } else { stream_of(stream).map(|s| s.params.rules.version()) }
}

/// The stream of a name: the fixture, or for `year` that world parameter set, which is no fixture.
// @spec NC-GYM-CARD-PROOF-622
pub(crate) fn stream_of(name: &str) -> Option<Fixture> {
    match name {
        YEAR => Some(Fixture { name: name.to_owned(), params: WorldParams::year(), mutations: None }),
        _ => fixture(name),
    }
}

/// Writes the stream of a name into `dir`.
fn make_stream(name: &str, dir: &Path) -> Result<(), ProofError> {
    if PAYMENT_CASES.contains(&name) {
        let case = payment_cases().into_iter().find(|c| c.id == name).ok_or_else(|| ProofError::new(70, format!("no payment case is named {name}")))?;
        return case.stream.write(dir, &name.to_ascii_lowercase()).map(|_| ());
    }
    let fixture = stream_of(name).ok_or_else(|| ProofError::new(70, format!("no stream is named {name}")))?;
    make(&fixture, dir)?;
    Ok(())
}

/// What a case asks of its kill run.
// @spec NC-GYM-CARD-PROOF-623, NC-GYM-CARD-PROOF-665, NC-GYM-CARD-PROOF-700, NC-GYM-CARD-PROOF-725
pub(crate) fn demands(case: &KillCase) -> Demands {
    let year = case.stream == YEAR;
    Demands {
        oracle: year || case.schedule == Schedule::Survivor0,
        life_limit: year.then_some(Duration::from_secs(3_600)),
        keep_killed: year || matches!(case.schedule, Schedule::Uncredited | Schedule::Aimed),
    }
}

/// Runs the cases on the pool, and those over `year` one after another when all others have ended. The results come in
/// no particular order.
// @spec NC-GYM-CARD-PROOF-664
pub(crate) fn run_in_turn<R: Send>(cases: Vec<KillCase>, run: impl Fn(KillCase) -> R + Sync) -> Vec<R> {
    let (alone, others): (Vec<_>, Vec<_>) = cases.into_iter().partition(|case| case.stream == YEAR);
    let mut results = run_cases(others, &run);
    results.extend(alone.into_iter().map(run));
    results
}

/// Holds the kept `killed/` of a run that finished against the oracle, enters the check, and removes the directory when
/// the run still passes. A run that finished and failed another check is compared as well.
// @spec NC-GYM-CARD-PROOF-623
pub(crate) fn compare_and_remove(run: &mut KillRun, killed: &Path, compare: impl FnOnce(&Path) -> Result<Checked, ProofError>) -> Result<(), ProofError> {
    // Only a finishing life leaves a summary.
    if run.summary.is_empty() {
        return Ok(());
    }
    let Checked { assertion, failure } = compare(killed)?;
    run.assertions.push((assertion, 1, u64::from(failure.is_some())));
    run.end.failed.extend(failure.map(|why| format!("{assertion}: {why}")));
    if run.end == CommandEnd::default() {
        std::fs::remove_dir_all(killed).map_err(|e| ProofError::new(74, format!("{}: {e}", killed.display())))?;
    }
    Ok(())
}

/// The kill of a life and its evidence, when it landed.
fn landed(life: &LifeRecord) -> Option<(&Kill, &Evidence)> {
    life.plan.kill.as_ref().zip(life.evidence.as_ref())
}

/// Adds the lives, faults and checks of one run to the report of the suite; `id` names the case.
// @spec NC-GYM-CARD-PROOF-138, NC-GYM-CARD-PROOF-139, NC-GYM-CARD-PROOF-144, NC-GYM-CARD-PROOF-456, NC-GYM-CARD-PROOF-458, NC-GYM-CARD-PROOF-552
pub(crate) fn tally(report: &mut SuiteReport, id: &str, run: &KillRun) {
    let mut started = 0;
    for (j, life) in run.lives.iter().enumerate() {
        // A life that died in its restore says nothing of where it would have started.
        if !landed(life).is_some_and(|(_, e)| e.phase == Phase::Restore) {
            *(if life.resumed_at > 0 { &mut report.lives_resumed } else { &mut report.lives_fresh }) += 1;
        }
        let Some(kill) = &life.plan.kill else { continue };
        started += 1;
        if run.unjudged != Some(j) {
            report.fault(kill.class.name(), life.evidence.is_some());
        }
    }
    for _ in started..run.planned {
        report.fault("never started", false);
    }
    for &(name, evaluated, failed) in &run.assertions {
        let count = report.count(name);
        count.evaluated += evaluated;
        count.failed += failed;
    }
    let mut failures: Vec<String> = run.end.failed.iter().chain(&run.end.unavailable).cloned().collect();
    let kills = u64::from(run.planned);
    let mut owed = vec![(assertion::LANDED, kills), (assertion::SURVIVOR, kills), (assertion::FINISHED, 1), (assertion::DIGEST, 1), (assertion::EPOCHS, 1)];
    // The year and the aimed case are compared through their killed runs (PROOF-623, PROOF-725).
    let aimed = id == KillCase { stream: UNCREDITED, schedule: Schedule::Uncredited }.id();
    if aimed {
        owed.push((assertion::AT_REST, 1));
    }
    if aimed || id.strip_prefix(YEAR).is_some_and(|rest| rest.starts_with('-')) {
        owed.push((assertion::KILLED_ORACLE, 1));
    }
    for (name, wanted) in owed {
        report.count(name).floor += wanted;
        let made = run.assertions.iter().find(|a| a.0 == name).map_or(0, |a| a.1);
        // After a failure the checks that would have followed are missing for a known reason.
        if made < wanted && run.end.failed.is_empty() {
            failures.push(format!("{name}: checked {made} times, not {wanted}"));
        }
    }
    finished(report, id, failures);
}

/// Counts a case and enters its failures with the command that repeats it.
fn finished(report: &mut SuiteReport, id: &str, failures: Vec<String>) {
    if failures.is_empty() {
        report.cases_passed += 1;
        return;
    }
    report.cases_failed += 1;
    let command = format!("card-year attack kills --scale {} --case {id}", report.scale.name());
    report.failures.extend(failures.into_iter().map(|f| format!("{id}: {f}; again with `{command}`")));
}

/// Where the kills of some runs landed: a line with the kills drawn and landed for each class, and the number of times
/// each thing was reached that the suite has to reach.
struct Reached {
    classes: Vec<String>,
    sums: Vec<(String, u64)>,
}

fn reached<'a>(runs: impl IntoIterator<Item = &'a KillRun>) -> Reached {
    use KillClass::{Commit, Dlq, Egress, Restore, Source, Tick};
    let all: Vec<(&LifeRecord, u64)> = runs.into_iter().flat_map(|r| r.lives.iter().zip(r.committed_dlq.iter().copied())).collect();
    let count = |of: &dyn Fn(&LifeRecord, &Kill, &Evidence, u64) -> bool| {
        all.iter().filter(|(life, dlq)| landed(life).is_some_and(|(kill, seen)| of(life, kill, seen, *dlq))).count() as u64
    };
    let (mut classes, mut sums) = (Vec::new(), Vec::new());
    for class in [Commit, Restore, Source, Egress, Dlq, Tick] {
        let drawn = all.iter().filter(|(life, _)| life.plan.kill.is_some() && life.drawn == Some(class)).count();
        let landed = count(&|_, kill, _, _| kill.class == class);
        classes.push(format!("{} drawn {drawn}, landed {landed}", class.name()));
        sums.push((format!("a kill landed as {}", class.name()), landed));
    }
    for (kind, name) in [(CommitKind::Creation, "creation"), (CommitKind::Rewrite, "rewrite"), (CommitKind::Cached, "cached")] {
        let inside = count(&|life, _, seen, _| seen.phase == Phase::Commit && life.commit_kind == Some(kind));
        sums.push((format!("a kill landed inside a {name} commit"), inside));
    }
    for class in [Commit, Restore] {
        let after = count(&|_, kill, seen, _| kill.class == class && seen.phase == Phase::After);
        sums.push((format!("a {} kill landed as after", class.name()), after));
    }
    sums.push(("a life was killed with survivor 0".into(), count(&|life, _, _, _| life.survivor == 0)));
    sums.push(("a dlq kill landed above a committed DLQ offset of 0".into(), count(&|_, kill, _, dlq| kill.class == Dlq && dlq > 0)));
    Reached { classes, sums }
}

/// The checks over all runs of the suite: every class, commit kind, `after`, survivor 0 and a DLQ kill above
/// offset 0 were reached (PROOF-146 to PROOF-149, PROOF-460), and the lines that show them (PROOF-145).
// @spec NC-GYM-CARD-PROOF-145, NC-GYM-CARD-PROOF-146, NC-GYM-CARD-PROOF-147, NC-GYM-CARD-PROOF-148, NC-GYM-CARD-PROOF-149, NC-GYM-CARD-PROOF-460
pub(crate) fn judge<'a>(report: &mut SuiteReport, runs: impl IntoIterator<Item = &'a KillRun>) {
    let Reached { classes, sums } = reached(runs);
    report.notes.extend(classes);
    for (what, times) in sums {
        report.notes.push(format!("{what}: {times}"));
        // One case alone cannot reach them all (PROOF-524).
        if !report.single_case {
            report.floor(&what, 1);
            report.assert(&what, times > 0, || format!("over all runs: {what} 0 times"));
        }
    }
}

/// Notes where the kills over the streams of rules version 2 alone landed. The sums of [`judge`] are over all streams,
/// and those of version 1 reach them by themselves.
// @spec NC-GYM-CARD-PROOF-724
pub(crate) fn note_version_2(report: &mut SuiteReport, runs: &[(&'static str, KillRun)]) {
    let runs: Vec<&KillRun> = runs.iter().filter(|(stream, _)| version_of(stream) == Some(2)).map(|(_, run)| run).collect();
    if runs.is_empty() {
        return;
    }
    let Reached { classes, sums } = reached(runs);
    let lines = classes.into_iter().chain(sums.into_iter().map(|(what, times)| format!("{what}: {times}")));
    report.notes.extend(lines.map(|line| format!("rules version 2: {line}")));
}

/// Enters whether the kill of [`uncredited_plans`] landed on the pull that follows the commit. Any later the life has
/// taken records, and at the return of the next TICK it has credited the payment in memory.
// @spec NC-GYM-CARD-PROOF-725
fn killed_at_rest(run: &mut KillRun) {
    let Some((_, seen)) = run.lives.first().and_then(landed) else { return };
    let failure = (seen.phase != Phase::After || seen.epoch_id != STOPPED_AT || seen.call != "pull")
        .then(|| format!("{}: phase {:?}, epoch {}, call {}", assertion::AT_REST, seen.phase, seen.epoch_id, seen.call));
    run.assertions.push((assertion::AT_REST, 1, u64::from(failure.is_some())));
    run.end.failed.extend(failure);
}

/// Runs the cases and enters each in the report. The runs that ended come back with their streams.
fn run_all(report: &mut SuiteReport, cases: Vec<KillCase>, run: impl Fn(&KillCase) -> Result<KillRun, ProofError> + Sync) -> Vec<(&'static str, KillRun)> {
    let mut runs = Vec::new();
    for (id, stream, result) in run_in_turn(cases, |case| (case.id(), case.stream, guarded(|| run(&case)))) {
        match result {
            Ok(run) => {
                tally(report, &id, &run);
                runs.push((stream, run));
            }
            Err(e) => finished(report, &id, vec![e.to_string()]),
        }
    }
    runs
}

/// `attack kills` (PROOF-145 to PROOF-152, PROOF-459 to PROOF-461, PROOF-700).
// @spec NC-GYM-CARD-PROOF-700
pub fn kills(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let mut report = SuiteReport::new(Suite::Kills, context.scale);
    let mut cases = cases(context.scale);
    if let Some(id) = &context.case {
        cases.retain(|c| c.id() == *id);
        if cases.is_empty() {
            return Err(ProofError::usage(format!("the suite kills has no case {id:?} at scale {}", context.scale.name())));
        }
        report.single_case = true;
    }
    let dir = context.scratch.join("kills");
    for name in cases.iter().map(|c| c.stream).collect::<BTreeSet<_>>() {
        make_stream(name, &dir.join("streams").join(name))?;
    }
    let mut floors = BTreeMap::new();
    for (name, times) in cases.iter().flat_map(owes) {
        *floors.entry(name).or_insert(0) += times;
    }
    let landings = Mutex::new(Landings::default());
    let runs = run_all(&mut report, cases, |case| {
        let run = one(case, &dir, context)?;
        landings.lock().unwrap_or_else(PoisonError::into_inner).add(case, &run);
        Ok(run)
    });
    for (name, times) in floors {
        report.floor(name, times);
    }
    floors::judge(&mut report, &landings.into_inner().unwrap_or_else(PoisonError::into_inner));
    note_references(&mut report, &runs);
    judge(&mut report, runs.iter().map(|(_, run)| run));
    note_version_2(&mut report, &runs);
    Ok(report)
}

/// Makes the kill run of a case in a directory of its own.
fn one(case: &KillCase, dir: &Path, context: &SuiteContext) -> Result<KillRun, ProofError> {
    let stream = dir.join("streams").join(case.stream);
    let kill = match case.schedule {
        Schedule::Seeded { seed, kills } => KillChoice::Seeded { seed, kills },
        Schedule::Uncredited => KillChoice::Plans(uncredited_plans()),
        Schedule::DeadLetters => KillChoice::Plans(dead_letter_plans(&predicted(&stream)?)),
        Schedule::Aimed => {
            let aimed = aimed::AIMED.iter().find(|aimed| aimed.stream == case.stream);
            let aimed = aimed.ok_or_else(|| ProofError::new(70, format!("no kills are aimed at {}", case.stream)))?;
            KillChoice::Plans(aimed::plans(aimed, &predicted(&stream)?))
        }
        Schedule::Survivor0 => {
            let plans = barrier_list(&stream)?.first().and_then(survivor_0_plans);
            KillChoice::Plans(plans.ok_or_else(|| ProofError::new(1, "no record lies before the first CHECKPOINT"))?)
        }
    };
    let spec = KillRunSpec { dir: dir.join(case.id()), binary: context.binary.clone(), kill, check_invariants: false, scale: Some(context.scale), stream };
    let mut run = kill_run_of(case, &spec)?;
    if case.schedule == Schedule::Uncredited {
        killed_at_rest(&mut run);
    }
    hold(case, &mut run, &spec.dir.join(rundir::KILLED));
    Ok(run)
}

/// What the oracle predicts for a stream directory.
fn predicted(stream: &Path) -> Result<Prediction, ProofError> {
    predict(&mut model(&Manifest::read(&stream.join(files::MANIFEST))?)?, &stream.join(files::INGRESS))
}

/// The kill run of a case, with the look at the payment after every kill where kills are aimed at one.
// @spec NC-GYM-CARD-PROOF-907
pub(crate) fn kill_run_of(case: &KillCase, spec: &KillRunSpec) -> Result<KillRun, ProofError> {
    let aimed = aimed::AIMED.into_iter().find(|aimed| case.schedule == Schedule::Aimed && aimed.stream == case.stream);
    let Some(aimed) = aimed else { return kill_run_with(spec, demands(case)) };
    let look = move |dir: &Path| match image::newest(dir) {
        Ok(newest) => newest.and_then(|(_, image)| aimed::values_held(&aimed, &image)).into_iter().collect(),
        Err(e) => vec![Checked { assertion: aimed::VALUES, failure: Some(e.to_string()) }],
    };
    kill_run_looking(spec, demands(case), Box::new(look))
}
