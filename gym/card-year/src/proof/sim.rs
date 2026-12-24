// lane: proof-sim
//! The runner over `SimWorld`, and the sweeps of storage faults, bit flips and stalls (`proof-design.md` §6,
//! §6.1 to §6.3, §6.5).
//!
//! [`runner`] runs one pipeline and notes what a judge needs, [`cases`] plans the cases of a scale from the run
//! without faults, [`judge`] holds the requirements as functions of plain values, [`tally`] counts.

pub mod cases;
pub mod judge;
pub mod payments;
pub mod runner;
pub mod tally;
pub mod versions;

use super::check::io_error;
use super::determinism::empty_dir;
use super::digest::digest;
use super::fixtures::{hash_of_hex, Stream};
use super::pool::run_cases;
use super::rundir::DIGEST;
use super::{ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::{files, start, Expected, NoWrappers, Options, Topology};
use cases::{
    directory_fault, epoch_id, fault_cases, fault_group, fault_streams, flip, middle, planned_faults, planned_stalls, remove_older, required_faults, stall_cases, stall_streams, Case, CaseKind, FlipRow, Flipped, Reference,
    DIRECTORY_STREAM, NO_TRACE,
};
use judge::{
    check_final, judge_command, judge_finish, judge_flipped, judge_order, judge_ending, judge_refusal, judge_resume, stall_note, stall_reach_gaps, tear, CommandSeen, Observed, COMMAND, FINISHES, FLIP_REJECTED, INVARIANTS,
    NO_HANG, ORDER, OUTPUTS, REFUSED, RESUME, SINKS_KEPT, Tear,
};
use nanocrick::savepoint::validate_bytes;
use nanocrick::StopReason;
use nc_abi::bytemuck;
use nc_conformance::cell::run_limited;
use nc_datagen::{splitmix64_once, SplitMix64};
use nc_dst::case::{append_garbage, Region};
use nc_dst::scenario::{image_paths, outputs, Outputs, HANG_LIMIT};
use nc_dst::world::{Fault, FaultPlan, Method, OpEntry, Trigger};
use nc_dst::SimWorld;
use runner::{baseline_gaps, commit_gap, limited, offset_of, predicted_survivor, restart_partition, run, Baseline, Ending, RunSetup, SimRun, SweepStream, PARTITIONS};
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use tally::{landed_gaps, or_ended, plan_gaps, report, trace_gaps, CaseResult, Plan};

/// The assertions of this suite that some of its cases do not make. [`NO_HANG`] is made by all.
pub const CONDITIONAL: [&str; 9] = [FINISHES, OUTPUTS, INVARIANTS, RESUME, ORDER, REFUSED, SINKS_KEPT, FLIP_REJECTED, COMMAND];

/// How a list of cases is worked through: `pool::run_cases`, or one after another in a test.
pub type Executor<C, R> = fn(Vec<C>, &(dyn Fn(C) -> R + Sync)) -> Vec<R>;

/// The pool as an [`Executor`].
pub(super) fn on_pool<C: Send, R: Send>(cases: Vec<C>, run: &(dyn Fn(C) -> R + Sync)) -> Vec<R> {
    run_cases(cases, run)
}

/// The stream `short-payments`, written into the suite's scratch.
pub fn load_short_payments(_context: &SuiteContext) -> Result<SweepStream, ProofError> {
    todo!("PROOF-870")
}

/// The fixture `name`, made in the suite's scratch.
pub(super) fn load(context: &SuiteContext, name: &str) -> Result<SweepStream, ProofError> {
    let stream = Stream::load(name, &empty_dir(&context.scratch, &format!("stream-{name}"))?)?;
    SweepStream::new(name, stream.manifest, stream.records)
}

/// `attack sim` (PROOF-269 to PROOF-300, PROOF-486 to PROOF-494, PROOF-771, PROOF-773, PROOF-774,
/// PROOF-847, PROOF-848, PROOF-851).
pub fn sim(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let scale = context.scale;
    let wanted = |id: &str| context.case.as_ref().is_none_or(|case| case == id);
    // A stream of which one case alone is wanted has a name before the first colon.
    let needed = |name: &str| context.case.as_ref().is_none_or(|case| case.split(':').next() == Some(name));
    let (mut results, mut baselines, mut plan) = (Vec::new(), Vec::new(), Plan::new());
    for name in fault_streams(scale).into_iter().filter(|name| needed(name)) {
        let stream = load(context, name)?;
        let reference = cases::reference(&stream, HANG_LIMIT)?;
        let cases = fault_cases(name, &reference, scale).into_iter().filter(|c| wanted(&c.id)).collect();
        results.extend(on_pool(cases, &|case| run_case(&stream, &reference, &case, HANG_LIMIT)));
        if name == DIRECTORY_STREAM {
            let rows = FlipRow::ALL.into_iter().filter(|row| wanted(&directory_id(name, *row))).collect();
            results.extend(on_pool(rows, &|row| run_directory_case(context, &stream, &reference, row, HANG_LIMIT)));
        }
        plan.extend(planned_faults(name, &reference, scale));
        baselines.push((name.to_owned(), reference.baseline));
    }
    for (name, partitions) in stall_streams(scale).into_iter().filter(|(name, _)| needed(name)) {
        let stream = load(context, name)?;
        let reference = cases::reference(&stream, HANG_LIMIT)?;
        let cases = partitions.iter().flat_map(|p| stall_cases(name, &reference.baseline, p)).filter(|c| wanted(&c.id)).collect();
        results.extend(on_pool(cases, &|case| run_case(&stream, &reference, &case, HANG_LIMIT)));
        plan.extend(planned_stalls(name, partitions.len()));
        baselines.push((name.to_owned(), reference.baseline));
    }
    match &context.case {
        Some(case) => one_case(Suite::Sim, scale, &results, case),
        None => Ok(report(Suite::Sim, scale, &results, suite_failures(&results, &baselines, &plan))),
    }
}

/// The report of the one case `--case` names, without floors and without the counts of other cases.
pub(super) fn one_case(suite: Suite, scale: Scale, results: &[CaseResult], case: &str) -> Result<SuiteReport, ProofError> {
    if results.is_empty() {
        return Err(ProofError::usage(format!("{} has no case {case:?} at scale {}", suite.name(), scale.name())));
    }
    let mut report = report(suite, scale, results, Vec::new());
    report.assertions.values_mut().for_each(|a| a.floor = 0);
    report.single_case = true;
    Ok(report)
}

/// Why the suite fails apart from its cases: a run without faults that cannot be compared with, a kind of fault
/// that did not land as planned, a list of cases that is not the one the runs without faults fix, stalls during which
/// the source did not get far enough.
// @spec NC-GYM-CARD-PROOF-489, NC-GYM-CARD-PROOF-298, NC-GYM-CARD-PROOF-299, NC-GYM-CARD-PROOF-771, NC-GYM-CARD-PROOF-773, NC-GYM-CARD-PROOF-848, NC-GYM-CARD-PROOF-851
pub fn suite_failures(results: &[CaseResult], baselines: &[(String, Baseline)], plan: &Plan) -> Vec<String> {
    let mut failures = Vec::new();
    if baselines.is_empty() {
        failures.push("no stream was run without faults".to_owned());
    }
    for (stream, baseline) in baselines {
        failures.extend(baseline_gaps(baseline).into_iter().chain(commit_gap(baseline)).map(|gap| format!("{stream}: {gap}")));
    }
    failures.extend(landed_gaps(results, &required_faults()));
    // Every case plans one fault.
    let kind = |r: &CaseResult| r.faults.first().map_or("no fault", |(kind, _)| kind.trim_end_matches(NO_TRACE)).to_owned();
    failures.extend(plan_gaps(results, plan, |r| fault_group(r.id.split(':').next().unwrap_or_default(), &kind(r))));
    failures.extend(trace_gaps(results));
    let stalls: Vec<_> = results.iter().filter_map(|r| r.stall).collect();
    failures.extend(stall_reach_gaps(&stalls));
    failures
}

/// The checks a case has to make.
fn required(kind: &CaseKind) -> Vec<&'static str> {
    let finishes = [NO_HANG, FINISHES, OUTPUTS, INVARIANTS, ORDER];
    match kind {
        CaseKind::Stall { .. } => finishes.to_vec(),
        CaseKind::Crash { .. } | CaseKind::TornWrite { .. } | CaseKind::TornHeader { .. } => [&finishes[..], &[RESUME]].concat(),
        CaseKind::Flip { row: FlipRow::Older | FlipRow::Newer, .. } => [&finishes[..], &[RESUME, FLIP_REJECTED]].concat(),
        CaseKind::Flip { row: FlipRow::Both | FlipRow::Only, .. } => vec![NO_HANG, ORDER, REFUSED, SINKS_KEPT, FLIP_REJECTED],
    }
}

/// Makes one run of a case: whatever it is for, it must not hang, must keep the commit order, and its partition
/// is noted.
fn step(world: &SimWorld, setup: &RunSetup<'_>, result: &mut CaseResult) -> SimRun {
    let run = run(world, setup);
    result.partitions.push(run.partition);
    judge_ending(&run.ending, result);
    judge_order(&run.obs.log, result);
    run
}

/// What a restart left.
fn observe(world: &SimWorld, stream: &SweepStream, run: SimRun, result: &mut CaseResult) -> Observed {
    match run.obs.last_seek {
        Some(0) | None => result.fresh += 1,
        Some(_) => result.resumed += 1,
    }
    let outputs = outputs(world);
    let checked = check_final(stream, image_paths().map(|path| world.file(&path)), &outputs.egress);
    Observed { ending: run.ending, last_seek: run.obs.last_seek, outputs, checked }
}

/// The sinks of the run without faults as they stood after the commit at a position.
fn sinks_at(baseline: &Baseline, position: u64) -> Outputs {
    let epoch = &baseline.timeline.epochs[position as usize - 1];
    let cut = |bytes: &[u8], records: u64| bytes[..records as usize * 128].to_vec();
    Outputs { egress: cut(&baseline.outputs.egress, epoch.egress), dlq: cut(&baseline.outputs.dlq, epoch.dlq), export: Vec::new() }
}

/// Appends at least one record of garbage to each sink of a world and returns `committed` with the same tails: what
/// both sinks hold when nothing touches them. So neither is empty, whatever the stream wrote to it.
// @spec NC-GYM-CARD-PROOF-291
fn append_tails(world: &SimWorld, mut committed: Outputs, seed: u64) -> Outputs {
    let lengths = || {
        let sinks = outputs(world);
        (sinks.egress.len(), sinks.dlq.len())
    };
    let (egress, dlq) = lengths();
    let mut draws = SplitMix64::new(splitmix64_once(seed));
    while lengths().0 == egress || lengths().1 == dlq {
        append_garbage(world, &mut draws);
    }
    let left = outputs(world);
    committed.egress.extend_from_slice(&left.egress[egress..]);
    committed.dlq.extend_from_slice(&left.dlq[dlq..]);
    committed
}

/// Runs one case in a world of its own and judges it. `limit` bounds each of its runs.
pub fn run_case(stream: &SweepStream, reference: &Reference, case: &Case, limit: Duration) -> CaseResult {
    or_ended(|| judged_case(stream, reference, case, limit), |why| CaseResult::ended(&case.id, case.kind.fault(), why))
}

fn judged_case(stream: &SweepStream, reference: &Reference, case: &Case, limit: Duration) -> CaseResult {
    let mut result = CaseResult::new(case.id.as_str(), &required(&case.kind));
    let world = SimWorld::new();
    let attack = Attack { stream, baseline: &reference.baseline, world: &world, limit };
    let fault = case.kind.fault();
    match case.kind {
        CaseKind::Crash { from, op } => attack.crash(from, op, None, fault, &mut result),
        CaseKind::TornWrite { op, at } | CaseKind::TornHeader { op, at } => attack.crash(0, op, Some(at), fault, &mut result),
        CaseKind::Flip { row, region, pick } => attack.flip(row, region, pick, fault, &mut result),
        CaseKind::Stall { partition, stall } => {
            let run = step(&world, &RunSetup { limit, ..RunSetup::stalled(stream, partition, stall) }, &mut result);
            result.fault(fault, run.stall.is_some());
            if let Some(seen) = run.stall {
                result.notes.push(stall_note(&case.id, &seen));
                result.stall = Some((stall, run.partition, seen));
            }
            let outputs = outputs(&world);
            let checked = check_final(stream, image_paths().map(|path| world.file(&path)), &outputs.egress);
            judge_finish(&reference.baseline.outputs, &Observed { ending: run.ending, last_seek: run.obs.last_seek, outputs, checked }, &mut result);
        }
    }
    result
}

/// A case under way.
struct Attack<'a> {
    stream: &'a SweepStream,
    baseline: &'a Baseline,
    world: &'a SimWorld,
    limit: Duration,
}

impl Attack<'_> {
    fn setup(&self, partition: &'static [usize]) -> RunSetup<'_> {
        RunSetup { limit: self.limit, ..RunSetup::new(self.stream, partition) }
    }

    /// Runs from record 0 to the commit at a position. `false` when it did not stop there.
    fn run_to(&self, position: u64, partition: &'static [usize], result: &mut CaseResult) -> bool {
        let id = epoch_id(self.baseline, position);
        let run = step(self.world, &RunSetup { stop_at: Some(id), ..self.setup(partition) }, result);
        matches!(run.ending, Ending::Returned(report) if report.stop == StopReason::StopAtEpoch(id))
    }

    /// Whether the last operation of `log`, a write, left its file torn after `at` bytes, and whether that shows. The
    /// file before the write and after all of it are those of two more runs from record 0, crashed on either side of it.
    // @spec NC-GYM-CARD-PROOF-774
    fn tore(&self, log: &[OpEntry], at: u64, partition: &'static [usize]) -> Tear {
        let Some(write) = log.last().filter(|o| o.method == Method::WriteAt) else { return Tear::Not };
        let left_by = |op: u64| {
            let world = SimWorld::new();
            world.lock().plan = FaultPlan::new([(Trigger::Op(op), Fault::Crash)]);
            run(&world, &self.setup(partition));
            world.file(&write.path).unwrap_or_default()
        };
        let found = self.world.file(&write.path).unwrap_or_default();
        write.index.checked_sub(1).map_or(Tear::Not, |before| tear(&left_by(before), &left_by(write.index), &found, write.offset as usize, at as usize))
    }

    /// A crash after operation `op` of the run that starts from the position `from`, torn after `at` bytes; then
    /// a tail of garbage in both sinks and the restart (§6.1).
    // @spec NC-GYM-CARD-PROOF-270, NC-GYM-CARD-PROOF-282, NC-GYM-CARD-PROOF-283, NC-GYM-CARD-PROOF-284
    fn crash(&self, from: u64, op: u64, at: Option<u64>, kind: String, result: &mut CaseResult) {
        let mut partition = PARTITIONS[(op % 4) as usize];
        if from > 0 {
            if !self.run_to(from, partition, result) {
                return result.fault(kind, false);
            }
            partition = restart_partition(partition, op);
        }
        let fault = at.map_or(Fault::Crash, |at| Fault::TornWrite { at_byte: at as usize });
        self.world.lock().plan = FaultPlan::new([(Trigger::Op(op), fault)]);
        let crashed = step(self.world, &self.setup(partition), result);
        // The simulator's own count, and the run was stopped by it.
        let counters = self.world.lock().counters;
        let fired = if at.is_some() { counters.torn } else { counters.crashes };
        let stopped = fired == 1 && crashed.crashed && matches!(crashed.ending, Ending::Failed(_));
        let tear = at.filter(|_| stopped).map(|at| self.tore(&crashed.obs.log, at, partition));
        let landed = stopped && tear != Some(Tear::Not);
        result.fault(if tear == Some(Tear::NoTrace) { kind + NO_TRACE } else { kind }, landed);
        if !landed {
            return;
        }
        let survivor = predicted_survivor(&crashed.obs.log, crashed.obs.restore_ops, at, from, &self.baseline.timeline);
        self.world.clear_crash();
        append_garbage(self.world, &mut SplitMix64::new(splitmix64_once(op) ^ at.unwrap_or(0)));
        let run = step(self.world, &self.setup(restart_partition(partition, op / 4 + at.unwrap_or(0))), result);
        let observed = observe(self.world, self.stream, run, result);
        match survivor {
            Ok(position) => judge_resume(offset_of(&self.baseline.timeline, position), &observed, result),
            Err(e) => result.check(RESUME, false, || e.to_string()),
        }
        judge_finish(&self.baseline.outputs, &observed, result);
    }

    /// A flip between two runs (§6.2).
    // @spec NC-GYM-CARD-PROOF-288, NC-GYM-CARD-PROOF-289, NC-GYM-CARD-PROOF-290, NC-GYM-CARD-PROOF-291, NC-GYM-CARD-PROOF-491
    fn flip(&self, row: FlipRow, region: Region, pick: u64, kind: String, result: &mut CaseResult) {
        let stop = middle(self.baseline.timeline.epochs.len() as u64);
        let n = pick * 6 + region as u64;
        let partition = PARTITIONS[(n % 4) as usize];
        if !self.run_to(stop, partition, result) {
            return result.fault(kind, false);
        }
        if row == FlipRow::Only {
            remove_older(self.world);
        }
        let flipped = flip(self.world, row, region, pick, self.stream.constants.slot_count());
        result.fault(kind, flipped.len() == row.images());
        // As the restart is about to find them.
        for Flipped { path, .. } in &flipped {
            judge_flipped(&self.world.file(path).unwrap_or_default(), result);
        }
        let committed = sinks_at(self.baseline, stop);
        let before = append_tails(self.world, committed, n);
        let run = step(self.world, &self.setup(restart_partition(partition, n / 4)), result);
        let observed = observe(self.world, self.stream, run, result);
        match row.restores(stop) {
            Some(position) => {
                judge_resume(offset_of(&self.baseline.timeline, position), &observed, result);
                judge_finish(&self.baseline.outputs, &observed, result);
            }
            None => judge_refusal(&before, &observed, result),
        }
    }
}

/// [`run_case`] with something done to the files between the fault and the restart (§6.7).
pub fn run_case_damaged(_stream: &SweepStream, _reference: &Reference, _case: &Case, _limit: Duration, _damage: &(dyn Fn(&SimWorld) + Sync)) -> CaseResult {
    todo!("PROOF-1120")
}

/// The sweep of crashes, torn writes and bit flips over one stream (§6.1, §6.2).
pub fn sweep_faults(stream: &SweepStream, reference: &Reference, scale: Scale, executor: Executor<Case, CaseResult>) -> Vec<CaseResult> {
    executor(fault_cases(&stream.name, reference, scale), &|case| run_case(stream, reference, &case, HANG_LIMIT))
}

/// The stalls over one stream in the given partitions (§6.3).
pub fn sweep_stalls(stream: &SweepStream, reference: &Reference, partitions: &[&'static [usize]], executor: Executor<Case, CaseResult>) -> Vec<CaseResult> {
    let cases = partitions.iter().flat_map(|p| stall_cases(&stream.name, &reference.baseline, p)).collect();
    executor(cases, &|case| run_case(stream, reference, &case, HANG_LIMIT))
}

fn directory_id(stream: &str, row: FlipRow) -> String {
    format!("{stream}:directory:{}", row.name())
}

/// One row of the flip table through `card-year run` on real files (§6.2, last paragraph; PROOF-293, PROOF-492).
/// `limit` bounds the run before the flip and the command.
// @spec NC-GYM-CARD-PROOF-293, NC-GYM-CARD-PROOF-492, NC-GYM-CARD-PROOF-275, NC-GYM-CARD-PROOF-741
pub fn run_directory_case(context: &SuiteContext, stream: &SweepStream, reference: &Reference, row: FlipRow, limit: Duration) -> CaseResult {
    let id = directory_id(&stream.name, row);
    let ended = |why| CaseResult::ended(&id, directory_fault(row), why);
    or_ended(|| flip_in_directory(context, stream, reference, row, limit).unwrap_or_else(|e| ended(e.to_string())), ended)
}

fn flip_in_directory(context: &SuiteContext, stream: &SweepStream, reference: &Reference, row: FlipRow, limit: Duration) -> Result<CaseResult, ProofError> {
    let mut result = CaseResult::new(directory_id(&stream.name, row), &[NO_HANG, COMMAND]);
    let dir = empty_dir(&context.scratch, &format!("directory-{}-{}", stream.name, row.name()))?;
    let write = |name: &str, bytes: &[u8]| std::fs::write(dir.join(name), bytes).map_err(|e| io_error(&dir.join(name), &e));
    write(files::INGRESS, bytemuck::cast_slice(&stream.records))?;
    write(files::MANIFEST, &stream.manifest.to_bytes())?;
    let stop = middle(reference.baseline.timeline.epochs.len() as u64);
    let topology = Topology { partition: Some(PARTITIONS[0].to_vec()), ..Topology::default() };
    let options = Options { topology, stop_at_epoch: Some(epoch_id(&reference.baseline, stop)) };
    let first_dir = dir.clone();
    match limited(limit, move || start(&first_dir, &options, &Expected::default(), &mut NoWrappers).map(drop)) {
        None => {
            result.fault(directory_fault(row), false);
            judge_ending(&Ending::Hung, &mut result);
            return Ok(result);
        }
        Some(Err(panic)) => return Err(ProofError::new(1, format!("the run before the flip panicked: {panic}"))),
        Some(Ok(ended)) => ended?,
    }

    // The bits are flipped in a world that holds copies of the two files, and the files are written back.
    let world = SimWorld::new();
    let pair = image_paths().into_iter().zip([files::IMAGE_A, files::IMAGE_B]);
    for (path, name) in pair.clone() {
        if let Ok(bytes) = std::fs::read(dir.join(name)) {
            world.lock().files.put(&path, bytes);
        }
    }
    let removed = if row == FlipRow::Only { remove_older(&world) } else { None };
    let flipped = flip(&world, row, Region::Slots, 0, stream.constants.slot_count());
    for (path, name) in pair {
        if removed.as_ref() == Some(&path) {
            std::fs::remove_file(dir.join(name)).map_err(|e| io_error(&dir.join(name), &e))?;
        }
        if flipped.iter().any(|f| f.path == path) {
            write(name, &world.file(&path).unwrap_or_default())?;
        }
    }
    result.fault(directory_fault(row), flip_landed(&dir, row, &flipped));

    let mut command = Command::new(&context.binary);
    command.arg("run").arg("--dir").arg(&dir).args(["--partition", "2,1"]);
    match run_limited(&mut command, Some(limit)) {
        Err(why) => result.check(NO_HANG, false, || why),
        Ok(finished) => {
            result.check(NO_HANG, true, String::new);
            let seen = CommandSeen { exit: finished.status.code(), digest: printed_digest(&dir), stderr: finished.stderr };
            let want = &reference.baseline.outputs;
            judge_command(row, &digest(&want.egress, &want.dlq, &want.export), &seen, &mut result);
        }
    }
    Ok(result)
}

/// Whether the files in a run directory show the flips of a row: as many images as it names, each there and rejected.
// @spec NC-GYM-CARD-PROOF-773
pub fn flip_landed(dir: &Path, row: FlipRow, flipped: &[Flipped]) -> bool {
    let rejected = |flip: &Flipped| flip.path.file_name().and_then(|name| std::fs::read(dir.join(name)).ok()).is_some_and(|bytes| validate_bytes(&bytes).is_err());
    flipped.len() == row.images() && flipped.iter().all(rejected)
}

/// The digest in the last line of `digest.txt`.
fn printed_digest(dir: &Path) -> Option<[u8; 32]> {
    let text = std::fs::read_to_string(dir.join(DIGEST)).ok()?;
    hash_of_hex(text.lines().last()?.strip_prefix("digest")?.trim_start().as_bytes())
}
