// lane: proof-kill
//! The suite `kills`: seeded kill schedules and the fixed plans (`proof-design.md` §3, §5.5).

use super::args::KillChoice;
use super::compare::payments::expiry::expiry_stream;
use super::compare::payments::limit::limit_stream;
use super::compare::payments::worked::fee_cases;
use super::compare::payments::{payment_cases, EdgeStream, STOPPED_AT};
use super::fixtures::{fixture, make, Fixture};
use super::life::{Evidence, Phase};
use super::parent::{assertion, barrier_list, equals_oracle, kill_run_with, Checked, Demands, KillRun, KillRunSpec, LifeRecord};
use super::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use super::pool::{guarded, run_cases};
use super::predict::Barrier;
use super::scale::constants;
use super::schedule::CommitKind;
use super::{image, rundir, CommandEnd, ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::ops::chain::chain_len;
use crate::wire::{self, state, SlotKind, DAY_NS};
use crate::world::WorldParams;
use nanocrick::abi::status;
use nanocrick::WireRecord;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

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
    /// The explicit plans of [`uncredited_plans`].
    Uncredited,
    /// The explicit plans of [`fee_plans`].
    Fees,
    /// The explicit plans of [`expiry_plans`].
    Expiries,
    /// The explicit plans of [`limit_plans`].
    Limits,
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
            Schedule::Fees | Schedule::Expiries | Schedule::Limits => format!("{}-aimed", self.stream),
        }
    }
}

/// The streams, each with the seed of its first schedule; its others count up from it. A plan depends on the seed and
/// little on the stream, so each stream has a range of its own, as long as the scale `long` needs. The first two are chosen so
/// that the scale `fast` reaches every sum that [`judge`] demands four times or more (`proof-design.md` §5.5, *Counted
/// by the suite*): seeds 1 to 3 over `short` land no kill past the end of a restore, and 115 to 117 over
/// `hostile-short` only three `dlq` kills.
/// The last is the one stream of rules version 5 with seeds, the one before it that of version 4, and the three before these are
/// those of version 2. [`FEES`], the stream of version 3, [`EXPIRIES`] and [`LIMITS`] run under explicit plans alone.
// @spec NC-GYM-CARD-PROOF-701
const FIRST_SEEDS: [(&str, u64); 10] = [
    ("short", 15),
    ("hostile-short", 116),
    ("golden", 216),
    ("hostile", 316),
    ("slice", 416),
    ("payments", 516),
    ("hostile-payments", 616),
    (YEAR, 716),
    ("expiry", 816),
    ("limits", 916),
];

/// The world parameter set that runs once, under one schedule and alone on the machine, and is compared with the oracle
/// through its killed run (PROOF-622, PROOF-623, PROOF-664).
const YEAR: &str = "year";

/// The payment case whose image of epoch [`STOPPED_AT`] holds a payment that is not credited (`proof-design.md` §9.3).
const UNCREDITED: &str = "P2";

/// The fee case with kills around the first two of its three late fees (`proof-design.md` §9.4, `F0-aimed`).
const FEES: &str = "F0";
/// The epochs of the CHECKPOINTs of 2028-01-25T00:00Z and 2028-02-25T00:00Z, whose TICKs charge the first fee of F0, 3,000,
/// and the second, 4,100. The third, 4,100 again, is charged on 25 March, after the last kill.
const FIRST_FEE: u64 = 25;
const REPEAT_FEE: u64 = 56;
/// A value that the last barrier of an aimed run holds: the kind and the number of the slot, the field and the value.
type LastValue = (SlotKind, u32, &'static str, i128);
/// What LEDGER slot 3 holds at the last barrier of F0 (PROOF-1088). The balance is 600,000 and the three fees. The last fee is
/// 4,100 even where the second was charged as a first one; the balance is then 610,100.
const LAST_OF_F0: [LastValue; 2] = [(SlotKind::Ledger, 3, "cycle_late_fee", 4_100), (SlotKind::Ledger, 3, "posted_balance", 611_200)];

/// The expiry case with kills around both of its expiries (`proof-design.md` §9.5, `L26-aimed`).
const EXPIRIES: &str = "L26";
/// The epoch of the last commit before the second request of L26, and those whose TICKs, of 9 and of 13 January 2028 at
/// 00:00, end the first hold and the second.
const ONE_HOLD: u64 = 5;
const FIRST_END: u64 = 9;
const SECOND_END: u64 = 13;
/// What the two approvals and the account of L26 hold at the last barrier: each hold expired at the step that had to end it,
/// and released once (PROOF-1224).
const LAST_OF_L26: [LastValue; 5] = [
    (SlotKind::Approval, 7, "state", state::EXPIRED as i128),
    (SlotKind::Approval, 7, "settled_s", 777_600),
    (SlotKind::Approval, 8, "state", state::EXPIRED as i128),
    (SlotKind::Approval, 8, "settled_s", 1_123_200),
    (SlotKind::Ledger, 3, "confirmed_holds", 0),
];

/// The limit case with kills around a count and around its reset (`proof-design.md` §9.6, `Y1-aimed`).
const LIMITS: &str = "Y1";
/// The barriers that commit the two aimed TICKs of Y1: of 9 February 2028, behind the request counted on the 8th, and of
/// 11 February, whose step closes the cycle.
const COUNTED: u64 = 40;
const CLOSED: u64 = 42;
/// What AUTH slot 1 holds at the last barrier of Y1: the limit, the one request counted after the close, and the number after
/// the last one tested (PROOF-1293).
const LAST_OF_Y1: [LastValue; 3] = [(SlotKind::Auth, 1, "request_limit", 2), (SlotKind::Auth, 1, "cycle_requests", 1), (SlotKind::Auth, 1, "limit_next", 7)];

/// Every case of a scale (PROOF-150 to PROOF-152, PROOF-457, PROOF-459, PROOF-461, PROOF-620 to PROOF-622, PROOF-725,
/// PROOF-1086, PROOF-1223, PROOF-1227, PROOF-1267, PROOF-1291).
// @spec NC-GYM-CARD-PROOF-150, NC-GYM-CARD-PROOF-151, NC-GYM-CARD-PROOF-152, NC-GYM-CARD-PROOF-457, NC-GYM-CARD-PROOF-461, NC-GYM-CARD-PROOF-701
// @spec NC-GYM-CARD-PROOF-620, NC-GYM-CARD-PROOF-621, NC-GYM-CARD-PROOF-622, NC-GYM-CARD-PROOF-725, NC-GYM-CARD-PROOF-1086, NC-GYM-CARD-PROOF-1223, NC-GYM-CARD-PROOF-1227, NC-GYM-CARD-PROOF-1267, NC-GYM-CARD-PROOF-1291
pub(crate) fn cases(scale: Scale) -> Vec<KillCase> {
    let n = constants(scale);
    let [short, hostile_short, golden, hostile, slice, payments, hostile_payments, year, expiry, limits] = FIRST_SEEDS;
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
        (expiry, n.expiry_kill_seeds, n.kills_per_run),
        (limits, n.limits_kill_seeds, n.kills_per_run),
    ];
    let mut cases = Vec::new();
    for ((stream, first), seeds, kills) in table {
        // `year` runs under its schedule alone.
        if seeds > 0 && stream != YEAR {
            cases.push(KillCase { stream, schedule: Schedule::Survivor0 });
        }
        cases.extend((first..).take(seeds as usize).map(|seed| KillCase { stream, schedule: Schedule::Seeded { seed, kills } }));
    }
    for (stream, aimed) in [(UNCREDITED, Schedule::Uncredited), (FEES, Schedule::Fees), (EXPIRIES, Schedule::Expiries), (LIMITS, Schedule::Limits)] {
        cases.extend([Schedule::Survivor0, aimed].map(|schedule| KillCase { stream, schedule }));
    }
    cases
}

/// The explicit plans that leave survivor 0 twice: a pull halfway to the first CHECKPOINT, then the first storage
/// call of the first commit (PROOF-459), over a stream of this rules version. `None` when nothing lies before the first CHECKPOINT.
// @spec NC-GYM-CARD-PROOF-459
pub(crate) fn survivor_0_plans(first: &Barrier, rules_version: u32) -> Option<Vec<Plan>> {
    if first.position == 0 {
        return None;
    }
    let plan = |class, index, partition| Plan {
        kill: Some(Kill { class, epoch_id: first.epoch_id, index: KillIndex::At(index), cut: Cut::Whole }),
        topology: PlanTopology { partition, ..PlanTopology::default() },
        tail: Tail { egress: 200, dlq: 100, fill_seed: 1 },
    };
    // One stage of all operators, and a stage for each.
    let operators = chain_len(rules_version);
    // Calls 0 and 1 of a commit are the syncs of the two sinks.
    Some(vec![plan(KillClass::Source, first.position / 2, vec![operators as u64]), plan(KillClass::Commit, 2, vec![1; operators])])
}

/// The explicit plan that kills right after a commit whose image holds a payment that has arrived and is not credited.
// @spec NC-GYM-CARD-PROOF-725
pub(crate) fn uncredited_plans() -> Vec<Plan> {
    vec![one_at_a_time(Kill { class: KillClass::Commit, epoch_id: STOPPED_AT, index: KillIndex::After, cut: Cut::Whole }, 2)]
}

/// A plan under which records are pulled one at a time, so the pull after a CHECKPOINT is the first thing after its commit. The
/// last operator of the rules version has a stage of its own.
fn one_at_a_time(kill: Kill, rules_version: u32) -> Plan {
    Plan {
        kill: Some(kill),
        topology: PlanTopology { partition: vec![chain_len(rules_version) as u64 - 1, 1], batch: 1, ring: 1, ..PlanTopology::default() },
        tail: Tail { egress: 200, dlq: 100, fill_seed: 1 },
    }
}

/// The explicit plans that kill F0 before and after its first charge is committed, and before its second is: right after the
/// commit before the first charge, when the TICK that makes it has returned, right after its commit, and when the TICK of the
/// second charge has returned. `None` for a list without those barriers.
// @spec NC-GYM-CARD-PROOF-1086
pub(crate) fn fee_plans(barriers: &[Barrier]) -> Option<Vec<Plan>> {
    plans_around(barriers, FIRST_FEE - 1, FIRST_FEE, REPEAT_FEE, 3)
}

/// The explicit plans that kill L26 between an approval and its expiry and on both sides of an expiry: right after the last
/// commit before the second request, when the TICK that ends the first hold has returned, right after its commit, and when
/// the TICK that ends the second has returned. `None` for a list without those barriers.
// @spec NC-GYM-CARD-PROOF-1223
pub(crate) fn expiry_plans(barriers: &[Barrier]) -> Option<Vec<Plan>> {
    plans_around(barriers, ONE_HOLD, FIRST_END, SECOND_END, 4)
}

/// Kills right after the commit of epoch `before`, when the TICK of epoch `first` has returned, right after that epoch's
/// commit, and when the TICK of epoch `second` has returned.
fn plans_around(barriers: &[Barrier], before: u64, first: u64, second: u64, rules_version: u32) -> Option<Vec<Plan>> {
    // The TICK of midnight is the record before the CHECKPOINT.
    let tick = |epoch_id| {
        let position = barriers.iter().find(|b| b.epoch_id == epoch_id)?.position.checked_sub(1)?;
        Some(tick_returned(epoch_id, position))
    };
    let kills = [Some(after_commit(before)), tick(first), Some(after_commit(first)), tick(second)];
    kills.into_iter().map(|kill| kill.map(|kill| one_at_a_time(kill, rules_version))).collect()
}

/// A kill at the first pull after the commit of an epoch.
fn after_commit(epoch_id: u64) -> Kill {
    Kill { class: KillClass::Commit, epoch_id, index: KillIndex::After, cut: Cut::Whole }
}

/// A kill when the handler has returned from the TICK at this place of the stream, before the barrier of this epoch.
fn tick_returned(epoch_id: u64, position: u64) -> Kill {
    Kill { class: KillClass::Tick, epoch_id, index: KillIndex::At(position), cut: Cut::Whole }
}

/// The explicit plans that kill Y1 on both sides of the barrier that commits a count, and on both sides of the one that
/// commits its reset: when the TICK of 8 February at 11:00, which settles the window of the counted request, has returned,
/// right after the commit of 9 February, when the TICK of 11 February at 00:00 has returned, and right after its commit.
/// `None` for a stream without those TICKs.
// @spec NC-GYM-CARD-PROOF-1291
pub(crate) fn limit_plans(records: &[WireRecord]) -> Option<Vec<Plan>> {
    // 8 and 11 February 2028, in days from the epoch.
    const EIGHTH: u64 = 21_222;
    let tick = |epoch_id, timestamp_ns| {
        let position = records.iter().position(|r| r.status_flag == status::TICK && r.timestamp_ns == timestamp_ns)?;
        Some(tick_returned(epoch_id, position as u64))
    };
    let kills = [tick(COUNTED, EIGHTH * DAY_NS + DAY_NS / 24 * 11), Some(after_commit(COUNTED)), tick(CLOSED, (EIGHTH + 3) * DAY_NS), Some(after_commit(CLOSED))];
    kills.into_iter().map(|kill| kill.map(|kill| one_at_a_time(kill, 5))).collect()
}

/// The stream of a name: the fixture, or for `year` that world parameter set, which is no fixture.
// @spec NC-GYM-CARD-PROOF-622
pub(crate) fn stream_of(name: &str) -> Option<Fixture> {
    match name {
        YEAR => Some(Fixture { name: name.to_owned(), params: WorldParams::year(), mutations: None }),
        _ => fixture(name),
    }
}

/// The rules version of the stream of a name.
fn rules_version(stream: &str) -> u32 {
    match stream {
        UNCREDITED => 2,
        FEES => 3,
        EXPIRIES => 4,
        LIMITS => 5,
        _ => stream_of(stream).map_or(1, |s| s.params.rules.version()),
    }
}

/// Writes the stream of a name into `dir`.
fn make_stream(name: &str, dir: &Path) -> Result<(), ProofError> {
    if name == UNCREDITED {
        let case = payment_cases().into_iter().find(|c| c.id == name).ok_or_else(|| ProofError::new(70, format!("no payment case is named {name}")))?;
        return case.stream.write(dir, &name.to_ascii_lowercase()).map(|_| ());
    }
    if name == FEES {
        let case = fee_cases().into_iter().find(|c| c.id == name).ok_or_else(|| ProofError::new(70, format!("no fee case is named {name}")))?;
        return case.stream.write(dir, &name.to_ascii_lowercase()).map(|_| ());
    }
    if name == EXPIRIES {
        let stream = expiry_stream(name).ok_or_else(|| ProofError::new(70, format!("no expiry case is named {name}")))?;
        return stream.write(dir, &name.to_ascii_lowercase()).map(|_| ());
    }
    if name == LIMITS {
        return stream_of_limits()?.write(dir, &name.to_ascii_lowercase()).map(|_| ());
    }
    let fixture = stream_of(name).ok_or_else(|| ProofError::new(70, format!("no stream is named {name}")))?;
    make(&fixture, dir)?;
    Ok(())
}

/// The stream of [`LIMITS`].
fn stream_of_limits() -> Result<EdgeStream, ProofError> {
    limit_stream(LIMITS).ok_or_else(|| ProofError::new(70, format!("no limit case is named {LIMITS}")))
}

/// Whether the kills are aimed at one place of their stream. Such a run is compared through its `killed/`.
fn is_aimed(schedule: Schedule) -> bool {
    matches!(schedule, Schedule::Uncredited | Schedule::Fees | Schedule::Expiries | Schedule::Limits)
}

/// What a case asks of its kill run.
// @spec NC-GYM-CARD-PROOF-623, NC-GYM-CARD-PROOF-665, NC-GYM-CARD-PROOF-700, NC-GYM-CARD-PROOF-725, NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1235, NC-GYM-CARD-PROOF-1293
pub(crate) fn demands(case: &KillCase) -> Demands {
    let year = case.stream == YEAR;
    Demands {
        oracle: case.schedule == Schedule::Survivor0,
        life_limit: year.then_some(Duration::from_secs(3_600)),
        keep_killed: year || is_aimed(case.schedule),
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
    // The year and the aimed cases are compared through their killed runs (PROOF-623, PROOF-725, PROOF-1087, PROOF-1235, PROOF-1293).
    let uncredited = id == KillCase { stream: UNCREDITED, schedule: Schedule::Uncredited }.id();
    let fees = id == KillCase { stream: FEES, schedule: Schedule::Fees }.id();
    let expiries = id == KillCase { stream: EXPIRIES, schedule: Schedule::Expiries }.id();
    let limits = id == KillCase { stream: LIMITS, schedule: Schedule::Limits }.id();
    if uncredited {
        owed.push((assertion::AT_REST, 1));
    }
    if fees {
        owed.extend([(assertion::AT_REST, 2), (assertion::FEES, 1)]);
    }
    if expiries {
        owed.extend([(assertion::AT_REST, 2), (assertion::EXPIRIES, 1)]);
    }
    if limits {
        owed.extend([(assertion::AT_REST, 2), (assertion::LIMITS, 1)]);
    }
    if uncredited || fees || expiries || limits || id.strip_prefix(YEAR).is_some_and(|rest| rest.starts_with('-')) {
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
    for (kind, name) in [(CommitKind::Creation, "creation"), (CommitKind::Replacement, "replacement"), (CommitKind::Cached, "cached")] {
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

/// Notes where the kills over the streams of rules version 2 alone landed, and the same for
/// each later version. The sums of [`judge`] are over all streams, and those of version 1 reach them by themselves.
// @spec NC-GYM-CARD-PROOF-724, NC-GYM-CARD-PROOF-1099, NC-GYM-CARD-PROOF-1225, NC-GYM-CARD-PROOF-1292
pub(crate) fn note_versions(report: &mut SuiteReport, runs: &[(&'static str, KillRun)]) {
    for noted in [2, 3, 4, 5] {
        let of_it: Vec<&KillRun> = runs.iter().filter(|(stream, _)| rules_version(stream) == noted).map(|(_, run)| run).collect();
        if of_it.is_empty() {
            continue;
        }
        let Reached { classes, sums } = reached(of_it);
        let lines = classes.into_iter().chain(sums.into_iter().map(|(what, times)| format!("{what}: {times}")));
        report.notes.extend(lines.map(|line| format!("rules version {noted}: {line}")));
    }
}

/// Enters for each kill right after a commit whether it landed on the pull that follows the commit. Any later the life
/// has taken records, and at the return of the next TICK it may have credited a payment, charged a fee, ended a hold or set a
/// count back in memory.
// @spec NC-GYM-CARD-PROOF-725, NC-GYM-CARD-PROOF-1086, NC-GYM-CARD-PROOF-1223, NC-GYM-CARD-PROOF-1291
fn killed_at_rest(run: &mut KillRun) {
    let at_rest = run.lives.iter().filter_map(landed).filter(|(kill, _)| kill.class == KillClass::Commit && kill.index == KillIndex::After);
    let failures: Vec<Option<String>> = at_rest
        .map(|(kill, seen)| {
            (seen.phase != Phase::After || seen.epoch_id != kill.epoch_id || seen.call != "pull")
                .then(|| format!("{}: phase {:?}, epoch {}, call {}", assertion::AT_REST, seen.phase, seen.epoch_id, seen.call))
        })
        .collect();
    if !failures.is_empty() {
        run.assertions.push((assertion::AT_REST, failures.len() as u64, failures.iter().flatten().count() as u64));
    }
    run.end.failed.extend(failures.into_iter().flatten());
}

/// Judges the kept `killed/` of a run that finished: over F0, L26 and Y1 the values of its last barrier, then the whole run against
/// the oracle, after which a run that passes loses the directory. An error is a failure of the case, and what the kills
/// showed is still reported.
// @spec NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1088, NC-GYM-CARD-PROOF-1224, NC-GYM-CARD-PROOF-1235, NC-GYM-CARD-PROOF-1293, NC-GYM-CARD-PROOF-1295
pub(crate) fn judge_killed(case: &KillCase, run: &mut KillRun, killed: &Path) {
    let last: Option<(_, &[LastValue])> = match case.schedule {
        Schedule::Fees => Some((assertion::FEES, &LAST_OF_F0)),
        Schedule::Expiries => Some((assertion::EXPIRIES, &LAST_OF_L26)),
        Schedule::Limits => Some((assertion::LIMITS, &LAST_OF_Y1)),
        _ => None,
    };
    // Only a finishing life leaves a summary.
    if let (Some((assertion, required)), false) = (last, run.summary.is_empty()) {
        let wrong = wrong_at_the_end(killed, required, rules_version(case.stream)).unwrap_or_else(|e| Some(e.to_string()));
        run.assertions.push((assertion, 1, u64::from(wrong.is_some())));
        run.end.failed.extend(wrong.map(|why| format!("{assertion}: {why}")));
    }
    if let Err(e) = compare_and_remove(run, killed, |dir| equals_oracle(assertion::KILLED_ORACLE, dir)) {
        run.end.failed.push(e.to_string());
    }
}

/// Where the newest image of a run holds other values than its last barrier has to. Of F0, an image of an earlier barrier
/// than the last has another balance or another fee; of L26, one of an earlier barrier than that of the second expiry has a hold; of
/// Y1, one of an earlier barrier than that of its last request has another count or another next number. A field that slots of
/// this version do not have is skipped, and nothing is reported for it: `version` has to be that of the stream.
fn wrong_at_the_end(dir: &Path, required: &[LastValue], version: u32) -> Result<Option<String>, ProofError> {
    let Some((_, newest)) = image::newest(dir)? else { return Ok(Some("no valid image".into())) };
    let wrong = required.iter().filter_map(|&(kind, slot, name, required)| {
        let found = wire::field(kind, name, version)?.read(newest.slot(slot));
        (found != required).then(|| format!("epoch {}, slot {slot}: {name} {found}, not {required}", newest.header.epoch_id))
    });
    Ok(wrong.reduce(|a, b| format!("{a}; {b}")))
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
    // One such run over each stream (PROOF-700).
    report.count(assertion::ORACLE).floor = cases.iter().filter(|c| c.schedule == Schedule::Survivor0).count() as u64;
    let runs = run_all(&mut report, cases, |case| one(case, &dir, context));
    judge(&mut report, runs.iter().map(|(_, run)| run));
    note_versions(&mut report, &runs);
    Ok(report)
}

/// Makes the kill run of a case in a directory of its own.
fn one(case: &KillCase, dir: &Path, context: &SuiteContext) -> Result<KillRun, ProofError> {
    let stream = dir.join("streams").join(case.stream);
    let version = rules_version(case.stream);
    let kill = match case.schedule {
        Schedule::Seeded { seed, kills } => KillChoice::Seeded { seed, kills },
        Schedule::Uncredited => KillChoice::Plans(uncredited_plans()),
        Schedule::Fees => {
            let plans = fee_plans(&barrier_list(&stream)?);
            KillChoice::Plans(plans.ok_or_else(|| ProofError::new(1, "the stream lacks a barrier of a charge"))?)
        }
        Schedule::Expiries => {
            let plans = expiry_plans(&barrier_list(&stream)?);
            KillChoice::Plans(plans.ok_or_else(|| ProofError::new(1, "the stream lacks a barrier of an expiry"))?)
        }
        Schedule::Limits => {
            let plans = limit_plans(&stream_of_limits()?.records);
            KillChoice::Plans(plans.ok_or_else(|| ProofError::new(1, "the stream lacks a TICK at which it is killed"))?)
        }
        Schedule::Survivor0 => {
            let plans = barrier_list(&stream)?.first().and_then(|first| survivor_0_plans(first, version));
            KillChoice::Plans(plans.ok_or_else(|| ProofError::new(1, "no record lies before the first CHECKPOINT"))?)
        }
    };
    let spec = KillRunSpec { dir: dir.join(case.id()), binary: context.binary.clone(), kill, check_invariants: false, scale: Some(context.scale), stream };
    let demands = demands(case);
    let mut run = kill_run_with(&spec, demands)?;
    if is_aimed(case.schedule) {
        killed_at_rest(&mut run);
    }
    if demands.keep_killed {
        judge_killed(case, &mut run, &spec.dir.join(rundir::KILLED));
    }
    Ok(run)
}
