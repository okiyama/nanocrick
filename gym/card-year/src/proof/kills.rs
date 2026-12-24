// lane: proof-kill
//! The suite `kills`: seeded kill schedules and the fixed plans (`proof-design.md` §3, §5.5).

use super::args::KillChoice;
use super::fixtures::{fixture, make, Fixture};
use super::life::{Evidence, Phase};
use super::parent::{assertion, barrier_list, kill_run, kill_run_against_oracle, Checked, Demands, KillRun, KillRunSpec, LifeRecord};
use super::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use super::pool::run_cases;
use super::predict::Barrier;
use super::scale::constants;
use super::schedule::CommitKind;
use super::{ProofError, Scale, Suite, SuiteContext, SuiteReport};
use std::collections::BTreeSet;
use std::path::Path;

#[cfg(test)]
mod tests;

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
}

/// One kill run of the suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct KillCase {
    /// The fixture.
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
        }
    }
}

/// The streams, each with the seed of its first schedule; its others count up from it. A plan depends on the seed and
/// little on the stream, so each stream has a range of its own, as long as the scale `long` needs. The first two are chosen so
/// that the scale `fast` reaches every sum that [`judge`] demands four times or more (`proof-design.md` §5.5, *Counted
/// by the suite*): seeds 1 to 3 over `short` land no kill past the end of a restore, and 115 to 117 over
/// `hostile-short` only three `dlq` kills.
// @spec NC-GYM-CARD-PROOF-701
const FIRST_SEEDS: [(&str, u64); 5] = [("short", 15), ("hostile-short", 116), ("golden", 216), ("hostile", 316), ("slice", 416)];

/// Every case of a scale (PROOF-150 to PROOF-152, PROOF-457, PROOF-459, PROOF-461).
// @spec NC-GYM-CARD-PROOF-150, NC-GYM-CARD-PROOF-151, NC-GYM-CARD-PROOF-152, NC-GYM-CARD-PROOF-457, NC-GYM-CARD-PROOF-461, NC-GYM-CARD-PROOF-701
pub(crate) fn cases(scale: Scale) -> Vec<KillCase> {
    let numbers = constants(scale);
    let [short, hostile_short, golden, hostile, (slice, slice_seed)] = FIRST_SEEDS;
    let all = [short, hostile_short, golden, hostile];
    let mut cases = Vec::new();
    for &(stream, first) in if scale == Scale::Fast { &all[..2] } else { &all[..] } {
        cases.push(KillCase { stream, schedule: Schedule::Survivor0 });
        let kills = numbers.kills_per_run;
        cases.extend((first..).take(numbers.kill_seeds as usize).map(|seed| KillCase { stream, schedule: Schedule::Seeded { seed, kills } }));
    }
    if numbers.slice_kills > 0 {
        let schedules = [Schedule::Survivor0, Schedule::Seeded { seed: slice_seed, kills: numbers.slice_kills }];
        cases.extend(schedules.map(|schedule| KillCase { stream: slice, schedule }));
    }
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

/// The stream of a name: the fixture, or for `year` that world parameter set, which is no fixture (PROOF-622).
pub(crate) fn stream_of(_name: &str) -> Option<Fixture> {
    todo!()
}

/// What a case asks of its kill run (PROOF-623, PROOF-665, PROOF-700).
pub(crate) fn demands(_case: &KillCase) -> Demands {
    todo!()
}

/// Runs the cases on the pool, and those for which `alone` holds one after another when all others have ended
/// (PROOF-664). The results come in no particular order.
pub(crate) fn run_in_turn<R: Send>(_cases: Vec<KillCase>, _alone: impl Fn(&KillCase) -> bool, _run: impl Fn(KillCase) -> R + Sync) -> Vec<R> {
    todo!()
}

/// Holds the kept `killed/` of a run that finished against the oracle, enters the check and removes the directory when
/// the run still passes (PROOF-623).
pub(crate) fn compare_and_remove(_run: &mut KillRun, _killed: &Path, _compare: impl FnOnce(&Path) -> Result<Checked, ProofError>) -> Result<(), ProofError> {
    todo!()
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
    for (name, wanted) in
        [(assertion::LANDED, kills), (assertion::SURVIVOR, kills), (assertion::FINISHED, 1), (assertion::DIGEST, 1), (assertion::EPOCHS, 1)]
    {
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

/// The checks over all runs of the suite: every class, commit kind, `after`, survivor 0 and a DLQ kill above
/// offset 0 were reached (PROOF-146 to PROOF-149, PROOF-460), and the lines that show them (PROOF-145).
// @spec NC-GYM-CARD-PROOF-145, NC-GYM-CARD-PROOF-146, NC-GYM-CARD-PROOF-147, NC-GYM-CARD-PROOF-148, NC-GYM-CARD-PROOF-149, NC-GYM-CARD-PROOF-460
pub(crate) fn judge(report: &mut SuiteReport, runs: &[KillRun]) {
    use KillClass::{Commit, Dlq, Egress, Restore, Source, Tick};
    let all = || runs.iter().flat_map(|r| r.lives.iter().zip(&r.committed_dlq));
    let count = |of: &dyn Fn(&LifeRecord, &Kill, &Evidence, u64) -> bool| {
        all().filter(|&(life, &dlq)| landed(life).is_some_and(|(kill, seen)| of(life, kill, seen, dlq))).count() as u64
    };
    let mut reached: Vec<(String, u64)> = Vec::new();
    for class in [Commit, Restore, Source, Egress, Dlq, Tick] {
        let drawn = all().filter(|(life, _)| life.plan.kill.is_some() && life.drawn == Some(class)).count();
        let landed = count(&|_, kill, _, _| kill.class == class);
        report.notes.push(format!("{} drawn {drawn}, landed {landed}", class.name()));
        reached.push((format!("a kill landed as {}", class.name()), landed));
    }
    for (kind, name) in [(CommitKind::Creation, "creation"), (CommitKind::Rewrite, "rewrite"), (CommitKind::Cached, "cached")] {
        let inside = count(&|life, _, seen, _| seen.phase == Phase::Commit && life.commit_kind == Some(kind));
        reached.push((format!("a kill landed inside a {name} commit"), inside));
    }
    for class in [Commit, Restore] {
        let after = count(&|_, kill, seen, _| kill.class == class && seen.phase == Phase::After);
        reached.push((format!("a {} kill landed as after", class.name()), after));
    }
    reached.push(("a life was killed with survivor 0".into(), count(&|life, _, _, _| life.survivor == 0)));
    reached.push(("a dlq kill landed above a committed DLQ offset of 0".into(), count(&|_, kill, _, dlq| kill.class == Dlq && dlq > 0)));
    for (what, times) in reached {
        report.notes.push(format!("{what}: {times}"));
        // One case alone cannot reach them all (PROOF-524).
        if !report.single_case {
            report.floor(&what, 1);
            report.assert(&what, times > 0, || format!("over all runs: {what} 0 times"));
        }
    }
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
        let fixture = fixture(name).ok_or_else(|| ProofError::new(70, format!("no fixture is named {name}")))?;
        make(&fixture, &dir.join("streams").join(name))?;
    }
    // One such run over each stream (PROOF-700).
    report.count(assertion::ORACLE).floor = cases.iter().filter(|c| c.schedule == Schedule::Survivor0).count() as u64;
    let mut runs = Vec::new();
    for (id, result) in run_cases(cases, |case| (case.id(), one(&case, &dir, context))) {
        match result {
            Ok(run) => {
                tally(&mut report, &id, &run);
                runs.push(run);
            }
            Err(e) => finished(&mut report, &id, vec![e.to_string()]),
        }
    }
    judge(&mut report, &runs);
    Ok(report)
}

/// Makes the kill run of a case in a directory of its own.
fn one(case: &KillCase, dir: &Path, context: &SuiteContext) -> Result<KillRun, ProofError> {
    let stream = dir.join("streams").join(case.stream);
    let kill = match case.schedule {
        Schedule::Seeded { seed, kills } => KillChoice::Seeded { seed, kills },
        Schedule::Survivor0 => {
            let plans = barrier_list(&stream)?.first().and_then(survivor_0_plans);
            KillChoice::Plans(plans.ok_or_else(|| ProofError::new(1, "no record lies before the first CHECKPOINT"))?)
        }
    };
    let spec = KillRunSpec { dir: dir.join(case.id()), binary: context.binary.clone(), kill, check_invariants: false, scale: Some(context.scale), stream };
    match case.schedule {
        Schedule::Seeded { .. } => kill_run(&spec),
        Schedule::Survivor0 => kill_run_against_oracle(&spec),
    }
}
