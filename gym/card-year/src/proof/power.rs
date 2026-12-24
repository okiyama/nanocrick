// lane: proof-sim
//! The in-memory file system that forgets unsynced writes, and its sweep (`proof-design.md` §6.4). The model is
//! [`model`]; the runs are judged by [`super::sim::judge`].

pub mod model;
pub mod twice;

use super::schedule::Timeline;
use super::sim::judge::{check_final, judge_ending, judge_finish, Observed, FINISHES, INVARIANTS, NO_HANG, OUTPUTS};
use super::sim::cases::{epoch_id, middle};
use super::sim::runner::{baseline, drive, offset_of, restart_partition, Baseline, Ending, SweepStream, PARTITIONS};
use super::sim::tally::{landed_gaps, or_ended, plan_gaps, report, CaseResult, Plan};
use super::sim::{load, on_pool, one_case, Executor};
use super::{scale, ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::{assemble, check_images, create_sinks, Options, Seams, Topology};
use model::{Call, Keep, Loss, LostWrites, Syncs};
use nanocrick::abi::status;
use nanocrick::savepoint::validate_bytes;
use nanocrick::{NcError, StopReason, WireRecord};
use nc_datagen::{splitmix64_once, SplitMix64};
use nc_dst::scenario::{differing, image_paths, Outputs, BASE, HANG_LIMIT};
use nc_dst::{SimSource, SimWorld};
use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// The run directory of the model.
const DIR: &str = "/sim";
/// Its sinks.
const EGRESS: &str = "/sim/egress.bin";
const DLQ: &str = "/sim/dlq.bin";

/// The assertions of this suite that some of its cases do not make. `NO_HANG` is made by all.
pub const CONDITIONAL: [&str; 5] = [SURVIVOR, FINISHES, OUTPUTS, INVARIANTS, SHORT_OR_RIGHT];

/// The restart resumed from an epoch the cut allows (PROOF-351, PROOF-352).
pub const SURVIVOR: &str = "survivor-allowed";
/// Every restart of the first control refused or finished with the right outputs (PROOF-356).
pub const SHORT_OR_RIGHT: &str = "control-short-or-right";

/// `attack power` (PROOF-342 to PROOF-358, PROOF-509 to PROOF-514, PROOF-770, PROOF-772, PROOF-775, PROOF-776,
/// PROOF-845, PROOF-846, PROOF-849, PROOF-850).
pub fn power(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let scale = context.scale;
    let wanted = |id: &str| context.case.as_ref().is_none_or(|case| case == id);
    let (mut outcomes, mut plan, mut gaps) = (Vec::new(), Plan::new(), Vec::new());
    let mut run = |stream: &SweepStream, variant: Variant| -> Result<Uncut, ProofError> {
        let uncut = uncut(stream, variant, HANG_LIMIT)?;
        let cases = uncut.cases(&stream.name, variant, scale).into_iter().filter(|c| wanted(&c.id)).collect();
        outcomes.extend(on_pool(cases, &|case| run_case(stream, &uncut, &case, HANG_LIMIT)));
        plan.extend(planned_cuts(&stream.name, variant, &uncut, scale));
        gaps.extend(uncut.gaps.iter().chain(&run_gaps(variant, &uncut)).map(|gap| format!("{}, {}: {gap}", stream.name, variant.fault())));
        Ok(uncut)
    };
    for name in STREAMS {
        run(&load(context, name)?, Variant::Sweep)?;
    }
    let short = load(context, "short")?;
    run(&short, Variant::SyncsIgnored)?;
    let edited = SweepStream::new("short-without-first-checkpoint", short.manifest.clone(), without_first_checkpoint(&short.records))?;
    let first = run(&edited, Variant::NamesNotSynced)?.baseline.timeline;

    let results: Vec<CaseResult> = outcomes.iter().map(|o| o.result.clone()).collect();
    if let Some(case) = &context.case {
        return one_case(Suite::Power, scale, &results, case);
    }
    gaps.extend(suite_failures(&outcomes, &first, &plan));
    let mut report = report(Suite::Power, scale, &results, gaps);
    for variant in Variant::ALL {
        let of = || outcomes.iter().filter(|o| o.variant == variant);
        report.notes.push(format!(
            "{}: {} cases, {} of them with an unsynced effect at stake, {} refused with NC-E-SINK-SHORT, {} broke a requirement",
            variant.fault(),
            of().count(),
            of().filter(|o| o.at_stake).count(),
            of().filter(|o| o.sink_short).count(),
            of().filter(|o| o.broke).count(),
        ));
    }
    for (what, _) in LOSSES {
        report.notes.push(format!("{}, {what}: {} cases", Variant::Sweep.fault(), lost(&outcomes, what)));
    }
    Ok(report)
}

/// A kind of loss, and whether a cut of the sweep made it.
type LossKind = (&'static str, fn(&PowerOutcome) -> bool);

/// What the cuts of the sweep have to have lost, each at least once.
// @spec NC-GYM-CARD-PROOF-776
pub const LOSSES: [LossKind; 6] = [
    ("nothing kept, content lost", |o| o.keep == Keep::Nothing && !o.loss.content.is_empty()),
    ("nothing kept, names lost", |o| o.keep == Keep::Nothing && o.loss.names),
    ("mixed, content lost and content kept", |o| matches!(o.keep, Keep::Seeded(_)) && !o.loss.content.is_empty() && o.loss.content_kept),
    ("mixed, names lost and names kept", |o| matches!(o.keep, Keep::Seeded(_)) && o.loss.names && o.loss.names_kept),
    ("egress records lost", |o| o.loss.pushed.iter().any(|path| path == Path::new(EGRESS))),
    ("DLQ records lost", |o| o.loss.pushed.iter().any(|path| path == Path::new(DLQ))),
];

/// How many cuts of the sweep made a kind of loss.
fn lost(outcomes: &[PowerOutcome], what: &str) -> usize {
    let made = LOSSES.iter().find(|(name, _)| *name == what).map(|(_, made)| made);
    outcomes.iter().filter(|o| o.variant == Variant::Sweep && made.is_some_and(|made| made(o))).count()
}

/// Why the suite fails apart from its cases: cuts that did not land as planned, a list of cuts that is not the one the
/// calls of the uncut runs fix, a sweep that never made one of [`LOSSES`], a control that shows nothing, an edited
/// stream (`first` are its epochs) that cannot show it.
// @spec NC-GYM-CARD-PROOF-355, NC-GYM-CARD-PROOF-357, NC-GYM-CARD-PROOF-358, NC-GYM-CARD-PROOF-513, NC-GYM-CARD-PROOF-772, NC-GYM-CARD-PROOF-776
pub fn suite_failures(outcomes: &[PowerOutcome], first: &Timeline, plan: &Plan) -> Vec<String> {
    let results: Vec<CaseResult> = outcomes.iter().map(|o| o.result.clone()).collect();
    let mut failures = landed_gaps(&results, &Variant::ALL.map(|v| v.fault().to_owned()));
    for variant in Variant::ALL {
        let of: Vec<PowerOutcome> = outcomes.iter().filter(|o| o.variant == variant).cloned().collect();
        failures.extend(control_gaps(variant, &of));
    }
    // The id of a case is that of its run, the call and what is kept.
    failures.extend(plan_gaps(&results, plan, |r| r.id.rsplitn(3, ':').last().unwrap_or_default().to_owned()));
    failures.extend(LOSSES.iter().filter(|(what, _)| lost(outcomes, what) == 0).map(|(what, _)| format!("no power cut of the sweep did this: {what}")));
    failures.extend(first_commit_gap(first));
    failures
}

/// The streams of the sweep at every scale: one without a dead letter and one with some (PROOF-342, PROOF-343).
// @spec NC-GYM-CARD-PROOF-342, NC-GYM-CARD-PROOF-343
pub const STREAMS: [&str; 2] = ["short", "hostile-short"];

/// The sweep and its two controls (§6.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// The sweep.
    Sweep,
    /// Sinks neither created nor their directory synced before the first record.
    NamesNotSynced,
    /// `sync_data` and sink `sync` make nothing durable.
    SyncsIgnored,
}

impl Variant {
    /// The sweep and the controls.
    pub const ALL: [Variant; 3] = [Variant::Sweep, Variant::NamesNotSynced, Variant::SyncsIgnored];
    /// The name in case ids.
    const fn name(self) -> &'static str {
        match self {
            Variant::Sweep => "cut",
            Variant::NamesNotSynced => "names-not-synced",
            Variant::SyncsIgnored => "syncs-ignored",
        }
    }
    /// The kind of fault its cuts are counted under (PROOF-514).
    pub const fn fault(self) -> &'static str {
        match self {
            Variant::Sweep => "power cut",
            Variant::NamesNotSynced => "power cut, control: names not synced",
            Variant::SyncsIgnored => "power cut, control: syncs ignored",
        }
    }
    /// What its model makes of a sync.
    pub const fn syncs(self) -> Syncs {
        match self {
            Variant::SyncsIgnored => Syncs::Ignored,
            _ => Syncs::Honest,
        }
    }
}

/// One cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerCase {
    /// `<stream>:<variant>:<call>:<keep>`, or `<stream>:<variant>-from-<from>:<call>:<keep>` in a restarted run.
    pub id: String,
    /// The sweep or a control.
    pub variant: Variant,
    /// The position in the barrier list the run that is cut starts from; above 0 it is a restarted one.
    pub from: u64,
    /// The power fails when this call, counted from the first one of that run's start, has taken effect.
    pub cut: u64,
    /// What survives.
    pub keep: Keep,
}

/// What the ids of the cases of one run begin with.
fn run_id(stream: &str, variant: Variant, from: u64) -> String {
    let restarted = if from > 0 { format!("-from-{from}") } else { String::new() };
    format!("{stream}:{}{restarted}", variant.name())
}

/// The cuts of a variant over a run of `calls` calls from the position `from` (PROOF-349, PROOF-350, PROOF-512).
// @spec NC-GYM-CARD-PROOF-349, NC-GYM-CARD-PROOF-350, NC-GYM-CARD-PROOF-512, NC-GYM-CARD-PROOF-770
pub fn power_cases(stream: &str, variant: Variant, from: u64, calls: u64, scale: Scale) -> Vec<PowerCase> {
    let mixed = u64::from(scale::constants(scale).power_subsets);
    let mut cases = Vec::new();
    for cut in 0..calls {
        let mut add = |name: String, keep| cases.push(PowerCase { id: format!("{}:{cut}:{name}", run_id(stream, variant, from)), variant, from, cut, keep });
        add("nothing".into(), Keep::Nothing);
        add("everything".into(), Keep::Everything);
        if variant == Variant::NamesNotSynced {
            add("no-sink-names".into(), Keep::ButCreations(&[EGRESS, DLQ]));
        }
        for n in 0..mixed {
            add(format!("mixed-{n}"), Keep::Seeded(splitmix64_once(splitmix64_once(from << 32 ^ cut) ^ n)));
        }
    }
    cases
}

/// How many cuts the calls of the uncut runs of a stream fix for each run: one after every call, each with nothing
/// kept, everything kept, the mixed subsets and, in the first control, the directed one. A sweep has three runs. This is
/// computed apart from the list of cases, so that a list cut short is noticed.
// @spec NC-GYM-CARD-PROOF-772
pub fn planned_cuts(stream: &str, variant: Variant, uncut: &Uncut, scale: Scale) -> Plan {
    let keeps = 2 + u64::from(scale::constants(scale).power_subsets) + u64::from(variant == Variant::NamesNotSynced);
    let mut runs = vec![(0, uncut.calls.len())];
    if variant == Variant::Sweep {
        let calls = |from| uncut.restarts.iter().find(|r| r.from == from).map_or(0, |r| r.calls.len());
        runs.extend(restart_positions(&uncut.baseline).map(|from| (from, calls(from))));
    }
    runs.into_iter().map(|(from, calls)| (run_id(stream, variant, from), keeps * calls as u64)).collect()
}

/// Where the restarted runs start: epoch 1, where one image exists, and the middle epoch, where two do.
fn restart_positions(baseline: &Baseline) -> [u64; 2] {
    [1, middle(baseline.timeline.epochs.len() as u64)]
}

/// What `start` does through the storage before the pipeline runs: it looks at the images, creates the sinks that
/// are missing and syncs their directory. The control [`Variant::NamesNotSynced`] does none of it.
// @spec NC-GYM-CARD-PROOF-354
pub fn begin(files: &LostWrites, stream: &SweepStream, variant: Variant) -> Result<(), NcError> {
    if variant == Variant::NamesNotSynced {
        return Ok(());
    }
    let mut storage = files.storage();
    check_images(&mut storage, Path::new(BASE), &stream.manifest, &mut SimSource::new(&SimWorld::new(), stream.records.clone()))?;
    create_sinks(&mut storage, Path::new(DIR))
}

/// Starts or restarts the stream over a model and returns how it ended and where the source was last positioned.
fn launch(files: &LostWrites, stream: &SweepStream, variant: Variant, partition: &'static [usize], stop_at_epoch: Option<u64>, limit: Duration) -> (Ending, Option<u64>) {
    let world = SimWorld::new();
    let seams = Seams { source: SimSource::new(&world, stream.records.clone()), egress: files.sink(Path::new(EGRESS)), dlq: files.sink(Path::new(DLQ)), storage: files.storage() };
    let topology = Topology { partition: Some(partition.to_vec()), ..Topology::default() };
    let options = Options { topology, stop_at_epoch };
    let pipeline = begin(files, stream, variant).and_then(|()| assemble(&stream.manifest, &options, Path::new(BASE), seams, Ok));
    let ending = pipeline.map_or_else(Ending::Failed, |p| drive(p, limit));
    let last_seek = world.lock().run.last_seek;
    (ending, last_seek)
}

/// What a run left in a model.
fn outputs(files: &LostWrites) -> Outputs {
    let sink = |path| files.read(Path::new(path)).unwrap_or_default();
    let valid = image_paths().iter().filter_map(|p| files.read(p)).filter_map(|b| Some((validate_bytes(&b).ok()?.epoch_id, b))).max_by_key(|(id, _)| *id);
    Outputs { egress: sink(EGRESS), dlq: sink(DLQ), export: valid.map(|(_, bytes)| bytes).unwrap_or_default() }
}

/// The calls of an uncut run of a variant from the first one of the start, and the run without faults.
#[derive(Clone, Debug)]
pub struct Uncut {
    /// The calls.
    pub calls: Vec<Call>,
    /// Outputs and epochs.
    pub baseline: Baseline,
    /// The restarted runs that the sweep cuts as well; a control has none.
    pub restarts: Vec<Restarted>,
    /// What makes these runs unfit to be cut.
    pub gaps: Vec<String>,
}

/// A run restarted from an epoch.
#[derive(Clone, Debug)]
pub struct Restarted {
    /// The position of the epoch in the barrier list.
    pub from: u64,
    /// The files it finds: those of a run that stopped at the epoch, with a tail in both sinks.
    pub left: LostWrites,
    /// Its calls, from the first one of the start to the end of the stream.
    pub calls: Vec<Call>,
}

impl Uncut {
    /// Every cut of a variant.
    pub fn cases(&self, stream: &str, variant: Variant, scale: Scale) -> Vec<PowerCase> {
        let first = power_cases(stream, variant, 0, self.calls.len() as u64, scale);
        let restarted = self.restarts.iter().flat_map(|r| power_cases(stream, variant, r.from, r.calls.len() as u64, scale));
        first.into_iter().chain(restarted).collect()
    }
}

/// Makes the uncut run of a variant.
pub fn uncut(stream: &SweepStream, variant: Variant, limit: Duration) -> Result<Uncut, ProofError> {
    // Epochs and headers come from the simulator's log, the outputs from the model itself.
    let mut baseline = baseline(stream, limit)?;
    let (files, calls, mut gaps) = whole(stream, variant, &|| LostWrites::new(variant.syncs()), limit)?;
    baseline.outputs = outputs(&files);
    let positions = if variant == Variant::Sweep { restart_positions(&baseline).to_vec() } else { Vec::new() };
    let mut restarts = Vec::new();
    for from in positions {
        let (restart, differing) = restarted(stream, &baseline, from, limit)?;
        restarts.push(restart);
        gaps.extend(differing);
    }
    Ok(Uncut { calls, baseline, restarts, gaps })
}

/// Makes a run without a cut from the files `start` gives, in each partition a cut can fall in. Returns what the first
/// one left, its calls, and what [`call_gaps`] says of those of the others.
fn whole(stream: &SweepStream, variant: Variant, start: &dyn Fn() -> LostWrites, limit: Duration) -> Result<(LostWrites, Vec<Call>, Vec<String>), ProofError> {
    let mut made = Vec::new();
    for partition in PARTITIONS {
        let files = start();
        let (ending, _) = launch(&files, stream, variant, partition, None, limit);
        if !finished(&ending) {
            return Err(ProofError::new(1, format!("{}: a run without a cut in {partition:?} did not reach the end of the stream: {ending:?}", stream.name)));
        }
        made.push(files);
    }
    let calls: Vec<Vec<Call>> = made.iter().map(LostWrites::calls).collect();
    Ok((made.swap_remove(0), calls[0].clone(), call_gaps(&calls)))
}

/// What the uncut runs of a variant lack for a plan made from their calls to mean anything: the commit of an epoch, a
/// restarted run of the sweep, the syncs at the end of the stream.
// @spec NC-GYM-CARD-PROOF-849, NC-GYM-CARD-PROOF-850
pub fn run_gaps(variant: Variant, uncut: &Uncut) -> Vec<String> {
    let mut gaps = Vec::new();
    let epochs = uncut.baseline.timeline.epochs.len() as u64;
    let starts: Vec<u64> = uncut.restarts.iter().map(|r| r.from).collect();
    // Written out, and not taken from the function that chose them.
    let required = [1, epochs.div_ceil(2)];
    if variant == Variant::Sweep && starts != required {
        gaps.push(format!("the restarted runs start from the epochs {starts:?}, required {required:?}"));
    }
    for (from, calls) in [(0, &uncut.calls)].into_iter().chain(uncut.restarts.iter().map(|r| (r.from, &r.calls))) {
        let commits = *allowed_survivors(calls, calls.len() as u64).end();
        if from + commits != epochs {
            gaps.push(format!("the calls of the run from epoch {from} hold {commits} complete commits, required those of the epochs up to {epochs}"));
        }
        if !calls.ends_with(&[Call::SinkSync(EGRESS.into()), Call::SinkSync(DLQ.into())]) {
            gaps.push(format!("the calls of the run from epoch {from} do not end with the syncs of egress and DLQ"));
        }
    }
    gaps
}

/// Where a run without a cut makes other calls in one of [`PARTITIONS`] than in the first; `made` are its calls in
/// each. The number of a call would name different ones there.
// @spec NC-GYM-CARD-PROOF-846
pub fn call_gaps(made: &[Vec<Call>]) -> Vec<String> {
    let differing = made.iter().zip(PARTITIONS).filter(|(calls, _)| **calls != made[0]);
    differing
        .map(|(calls, partition)| {
            let at = calls.iter().zip(&made[0]).take_while(|(a, b)| a == b).count();
            format!("a run without a cut makes {} calls in the partition {partition:?} and {} in one stage, and they differ from call {at} on", calls.len(), made[0].len())
        })
        .collect()
}

/// Stops a run at the position `from`, leaves a tail in both sinks and restarts it without a cut.
// @spec NC-GYM-CARD-PROOF-349
fn restarted(stream: &SweepStream, baseline: &Baseline, from: u64, limit: Duration) -> Result<(Restarted, Vec<String>), ProofError> {
    let id = epoch_id(baseline, from);
    let files = LostWrites::new(Syncs::Honest);
    let (stopped, _) = launch(&files, stream, Variant::Sweep, PARTITIONS[1], Some(id), limit);
    if !matches!(&stopped, Ending::Returned(report) if report.stop == StopReason::StopAtEpoch(id)) {
        return Err(ProofError::new(1, format!("{}: a run over the model did not stop at epoch {id}: {stopped:?}", stream.name)));
    }
    // Three records and part of a fourth, as an interrupted append leaves them.
    let mut draws = SplitMix64::new(splitmix64_once(from));
    for sink in [EGRESS, DLQ] {
        let tail: Vec<u8> = (0..53).flat_map(|_| draws.next().to_le_bytes()).collect();
        files.append_durable(Path::new(sink), &tail);
    }
    let left = files.after_cut(Keep::Everything);
    let (_, calls, gaps) = whole(stream, Variant::Sweep, &|| left.after_cut(Keep::Everything), limit)?;
    Ok((Restarted { from, left, calls }, gaps))
}

fn finished(ending: &Ending) -> bool {
    matches!(ending, Ending::Returned(report) if report.stop == StopReason::EndOfStream)
}

/// How many of the commits of a run that made `calls` the next start may resume from after a cut at call `cut`
/// (PROOF-351, PROOF-352).
/// A commit is open from the sync of the egress sink that precedes it until its last call has taken effect. Until its
/// first storage call it has written nothing, so a cut at one of the two sink syncs leaves the epoch before it.
// @spec NC-GYM-CARD-PROOF-351, NC-GYM-CARD-PROOF-352
pub fn allowed_survivors(calls: &[Call], cut: u64) -> RangeInclusive<u64> {
    let egress = Call::SinkSync(EGRESS.into());
    let is_storage = |i: usize| matches!(calls.get(i), Some(Call::Storage(..)));
    // Where the storage calls of each commit begin and end; the syncs at the end of the stream have none.
    let commits = calls.iter().enumerate().filter(|(_, call)| **call == egress).filter_map(|(sync, _)| {
        let first = (sync + 1..calls.len()).find(|&i| !matches!(calls[i], Call::SinkSync(_)))?;
        let end = (first..calls.len()).find(|&i| !is_storage(i)).unwrap_or(calls.len());
        Some((first as u64, end as u64 - 1))
    });
    let mut closed = 0;
    for (first, last) in commits {
        if cut >= last {
            closed += 1;
        } else if cut >= first {
            return closed..=closed + 1;
        } else {
            break;
        }
    }
    closed..=closed
}

/// Enters [`SURVIVOR`].
// @spec NC-GYM-CARD-PROOF-351, NC-GYM-CARD-PROOF-352
pub fn judge_survivor(allowed: RangeInclusive<u64>, timeline: &Timeline, observed: &Observed, result: &mut CaseResult) {
    let holds = observed.last_seek.is_some() && allowed.clone().any(|position| observed.last_seek == offset_of(timeline, position));
    result.check(SURVIVOR, holds, || {
        let offsets: Vec<Option<u64>> = allowed.map(|position| offset_of(timeline, position)).collect();
        format!("required the source at one of the records {offsets:?}, found it at {:?}; the run ended with {:?}", observed.last_seek, observed.ending)
    });
}

/// Enters [`SHORT_OR_RIGHT`] for a restart of the first control.
// @spec NC-GYM-CARD-PROOF-356
pub fn judge_short_or_right(expected: &Outputs, observed: &Observed, result: &mut CaseResult) {
    let right = finished(&observed.ending) && differing(expected, &observed.outputs).is_empty();
    result.check(SHORT_OR_RIGHT, right || is_sink_short(&observed.ending), || format!("required NC-E-SINK-SHORT or the outputs of a run without faults, found {:?}", observed.ending));
}

fn is_sink_short(ending: &Ending) -> bool {
    matches!(ending, Ending::Failed(e) if e.code == "NC-E-SINK-SHORT")
}

/// What a cut led to.
#[derive(Clone, Debug)]
pub struct PowerOutcome {
    /// The variant.
    pub variant: Variant,
    /// What the cut was to keep.
    pub keep: Keep,
    /// What it took and spared.
    pub loss: Loss,
    /// The case. For `SyncsIgnored` it holds the cut alone: what the restart broke is [`PowerOutcome::broke`].
    pub result: CaseResult,
    /// The restart failed with `NC-E-SINK-SHORT`.
    pub sink_short: bool,
    /// The restart broke a requirement of the sweep.
    pub broke: bool,
    /// An effect was unsynced when the power failed.
    pub at_stake: bool,
}

impl PowerOutcome {
    /// Of a cut after which nothing was started again.
    fn alone(case: &PowerCase, result: CaseResult) -> PowerOutcome {
        PowerOutcome { variant: case.variant, keep: case.keep, loss: Loss::default(), result, sink_short: false, broke: false, at_stake: false }
    }
}

/// Whether a cut that was to keep nothing left what was durable, and one that was to keep everything what the program
/// saw. A mixed one may leave either.
// @spec NC-GYM-CARD-PROOF-775
pub fn kept_as_planned(keep: Keep, loss: &Loss) -> bool {
    match keep {
        Keep::Nothing => !loss.content_kept && !loss.names_kept,
        Keep::Everything => loss.content.is_empty() && !loss.names,
        Keep::Seeded(_) | Keep::ButCreations(_) => true,
    }
}

/// Runs, cuts, restarts and judges one case. One that panics has failed.
// @spec NC-GYM-CARD-PROOF-741
pub fn run_case(stream: &SweepStream, uncut: &Uncut, case: &PowerCase, limit: Duration) -> PowerOutcome {
    or_ended(|| judged_case(stream, uncut, case, limit), |why| PowerOutcome::alone(case, CaseResult::ended(&case.id, case.variant.fault().to_owned(), why)))
}

// @spec NC-GYM-CARD-PROOF-270, NC-GYM-CARD-PROOF-271, NC-GYM-CARD-PROOF-274, NC-GYM-CARD-PROOF-353
// @spec NC-GYM-CARD-PROOF-845
fn judged_case(stream: &SweepStream, uncut: &Uncut, case: &PowerCase, limit: Duration) -> PowerOutcome {
    let sweep_checks = [NO_HANG, SURVIVOR, FINISHES, OUTPUTS, INVARIANTS];
    let required: &[&'static str] = match case.variant {
        Variant::Sweep => &sweep_checks,
        Variant::NamesNotSynced => &[NO_HANG, SHORT_OR_RIGHT],
        Variant::SyncsIgnored => &[NO_HANG],
    };
    let mut result = CaseResult::new(case.id.as_str(), required);
    let restart = uncut.restarts.iter().find(|r| r.from == case.from && case.from > 0);
    let files = restart.map_or_else(|| LostWrites::new(case.variant.syncs()), |r| r.left.after_cut(Keep::Everything));
    files.count_calls(Some(case.cut));
    // Every partition makes the same calls in the same order (PROOF-846), so a case repeats.
    let before = PARTITIONS[(case.cut % PARTITIONS.len() as u64) as usize];
    let (ending, _) = launch(&files, stream, case.variant, before, None, limit);
    judge_ending(&ending, &mut result);
    result.partitions.push(before);
    let left = files.after_cut(case.keep);
    let loss = files.loss(&left);
    let landed = files.is_cut() && matches!(ending, Ending::Failed(_)) && kept_as_planned(case.keep, &loss);
    result.fault(case.variant.fault(), landed);
    if !landed {
        return PowerOutcome::alone(case, result);
    }

    let at_stake = files.at_stake();
    let partition = restart_partition(before, case.cut);
    let (ending, last_seek) = launch(&left, stream, case.variant, partition, None, limit);
    result.partitions.push(partition);
    match last_seek {
        Some(0) | None => result.fresh += 1,
        Some(_) => result.resumed += 1,
    }
    let outputs = outputs(&left);
    let checked = check_final(stream, image_paths().map(|path| left.read(&path)), &outputs.egress);
    let observed = Observed { ending, last_seek, outputs, checked };
    let mut swept = CaseResult::new(case.id.as_str(), &sweep_checks);
    let commits = allowed_survivors(restart.map_or(&uncut.calls, |r| &r.calls), case.cut);
    judge_survivor(case.from + commits.start()..=case.from + commits.end(), &uncut.baseline.timeline, &observed, &mut swept);
    judge_finish(&uncut.baseline.outputs, &observed, &mut swept);
    let (sink_short, broke) = (is_sink_short(&observed.ending), !swept.passed());
    match case.variant {
        Variant::Sweep => {
            for check in swept.checks {
                result.check(check.name, check.holds, || check.detail);
            }
        }
        Variant::NamesNotSynced => {
            judge_ending(&observed.ending, &mut result);
            judge_short_or_right(&uncut.baseline.outputs, &observed, &mut result);
        }
        // What broke is what this control is there to show.
        Variant::SyncsIgnored => judge_ending(&observed.ending, &mut result),
    }
    PowerOutcome { variant: case.variant, keep: case.keep, loss, result, sink_short, broke, at_stake }
}

/// [`run_case`] with the cut run in the given partition and something done to the files before the restart (§6.7).
pub fn run_case_in(_stream: &SweepStream, _uncut: &Uncut, _case: &PowerCase, _partition: &'static [usize], _damage: &(dyn Fn(&LostWrites) + Sync), _limit: Duration) -> PowerOutcome {
    todo!("PROOF-887, PROOF-1120")
}

/// The cases with the partition of the run that is cut: that of the number of the call, and for the sweep at `long`
/// the three others too, under ids whose second part ends with `-in-` and the partition.
pub fn in_partitions(_cases: Vec<PowerCase>, _scale: Scale) -> Vec<(PowerCase, &'static [usize])> {
    todo!("PROOF-845, PROOF-887")
}

/// [`planned_cuts`] times the partitions of the scale, computed apart from [`in_partitions`].
pub fn planned_in_partitions(_stream: &str, _variant: Variant, _uncut: &Uncut, _scale: Scale) -> Plan {
    todo!("PROOF-772, PROOF-887")
}

/// The position of the commit that call `cut` of a run from the position `from` belongs to.
pub fn commit_of_call(_calls: &[Call], _from: u64, _cut: u64) -> Option<u64> {
    todo!("PROOF-878")
}

/// Every case of a variant over a stream.
pub fn sweep(stream: &SweepStream, uncut: &Uncut, variant: Variant, scale: Scale, executor: Executor<PowerCase, PowerOutcome>) -> Vec<PowerOutcome> {
    executor(uncut.cases(&stream.name, variant, scale), &|case| run_case(stream, uncut, &case, HANG_LIMIT))
}

/// What a control failed to show (PROOF-355, PROOF-357). Always empty for the sweep.
// @spec NC-GYM-CARD-PROOF-355, NC-GYM-CARD-PROOF-357
pub fn control_gaps(variant: Variant, outcomes: &[PowerOutcome]) -> Vec<String> {
    let gap = match variant {
        Variant::Sweep => None,
        Variant::NamesNotSynced if outcomes.iter().any(|o| o.sink_short) => None,
        Variant::NamesNotSynced => Some("required a restart that fails with NC-E-SINK-SHORT, found none"),
        Variant::SyncsIgnored if outcomes.iter().any(|o| o.broke) => None,
        Variant::SyncsIgnored => Some("required a restart that breaks a requirement of the sweep, found none"),
    };
    gap.map(|why| format!("{}: {why}", variant.fault())).into_iter().collect()
}

/// The stream without its first CHECKPOINT (PROOF-355).
// @spec NC-GYM-CARD-PROOF-355
pub fn without_first_checkpoint(records: &[WireRecord]) -> Arc<[WireRecord]> {
    let first = records.iter().position(|r| r.status_flag == status::CHECKPOINT);
    records.iter().enumerate().filter(|(i, _)| Some(*i) != first).map(|(_, r)| *r).collect()
}

/// Why the edited stream cannot show a lost sink: its first commit counts no egress record (PROOF-513).
// @spec NC-GYM-CARD-PROOF-513
pub fn first_commit_gap(timeline: &Timeline) -> Option<String> {
    let egress = timeline.epochs.first().map_or(0, |e| e.egress);
    (egress == 0).then(|| "the first commit of the stream without its first CHECKPOINT counts no egress record, so a lost sink could not be noticed".to_owned())
}
