// lane: proof-sim
//! One run of the assembled pipeline over a `SimWorld` (`proof-design.md` §6).

use crate::proof::check::{stream_notes, StreamNotes};
use crate::proof::epochs::{EpochLine, Mark};
use crate::proof::life::{Evidence, Phase};
use crate::proof::plan::{Cut, Kill, KillClass, KillIndex};
use crate::proof::schedule::{self, Timeline, CLOSING_SYNC};
use crate::proof::ProofError;
use crate::run::{assemble, run_constants, Options, Seams, Topology};
use crate::wire::RunConstants;
use crate::world::Manifest;
use nanocrick::{NcError, Pipeline, RunReport, SavepointHeader, Sink, StopReason, WireRecord};
use nc_abi::bytemuck;
use nc_dst::io::stall;
use nc_dst::scenario::{outputs, Outputs, BASE, HANG_LIMIT};
use nc_dst::world::{Method, OpEntry, RunObs, StallEnd};
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex, PoisonError};
use std::time::Duration;

/// Every partition of the three operators.
pub const PARTITIONS: [&[usize]; 4] = [&[3], &[2, 1], &[1, 1, 1], &[1, 2]];

/// The partition of the `n`-th case's restart: another one than `before` (PROOF-270).
// @spec NC-GYM-CARD-PROOF-270
pub fn restart_partition(before: &[usize], n: u64) -> &'static [usize] {
    let others: Vec<&'static [usize]> = PARTITIONS.into_iter().filter(|p| *p != before).collect();
    others[(n % others.len() as u64) as usize]
}

/// A stream a sweep runs over.
#[derive(Clone)]
pub struct SweepStream {
    /// The fixture's name.
    pub name: String,
    /// Its manifest.
    pub manifest: Manifest,
    /// The run constants of the manifest.
    pub constants: RunConstants,
    /// Its records.
    pub records: Arc<[WireRecord]>,
    /// Its barriers and its accepted payments.
    pub notes: Arc<StreamNotes>,
}

impl SweepStream {
    /// The stream of a manifest and its records.
    pub fn new(name: &str, manifest: Manifest, records: Arc<[WireRecord]>) -> Result<SweepStream, ProofError> {
        let constants = run_constants(&manifest)?;
        let notes = Arc::new(stream_notes(&mut bytemuck::cast_slice::<WireRecord, u8>(&records), &constants)?);
        Ok(SweepStream { name: name.to_owned(), manifest, constants, records, notes })
    }
}

/// A stall to make: at the push that carries a record of a sink, for a number of ingress records (§6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StallPlan {
    /// The sink.
    pub sink: SinkKind,
    /// The record of that sink, counted from 0.
    pub record: u64,
    /// The ingress records the stall waits for.
    pub length: u64,
}

/// A stall that has begun, and how it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StallSeen {
    /// Records the source handed out while it lasted.
    pub handed_out: u64,
    /// What ended it.
    pub end: StallEnd,
}

/// The simulator's sink, held once at the push that carries the planned record (PROOF-294).
pub struct StallSink {
    inner: SimSink,
    world: SimWorld,
    plan: Option<StallPlan>,
    seen: Arc<Mutex<Option<StallSeen>>>,
    pushed: u64,
}

impl StallSink {
    /// The sink `kind` of `world`; a plan for the other sink is ignored. What happens is written to `seen`.
    pub fn new(world: &SimWorld, kind: SinkKind, plan: Option<StallPlan>, seen: Arc<Mutex<Option<StallSeen>>>) -> StallSink {
        let plan = plan.filter(|p| p.sink == kind);
        StallSink { inner: SimSink::new(world, kind), world: world.clone(), plan, seen, pushed: 0 }
    }
}

impl Sink for StallSink {
    // @spec NC-GYM-CARD-PROOF-294, NC-GYM-CARD-PROOF-494
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        let carried = self.pushed..self.pushed + recs.len() as u64;
        self.pushed = carried.end;
        if let Some(plan) = self.plan.take_if(|p| carried.contains(&p.record)) {
            let note = |seen| *self.seen.lock().unwrap_or_else(PoisonError::into_inner) = Some(seen);
            // It has landed now; how it ended is known later.
            note(StallSeen { handed_out: 0, end: StallEnd::Saturated });
            note(hold(&self.world, plan.length));
        }
        self.inner.push(recs)
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.inner.sync()
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.pushed = record_count;
        self.inner.truncate(record_count)
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.inner.len_records()
    }
}

/// Holds the calling thread with [`stall`]. On a loaded machine that takes a source whose thread is not running for one
/// that has stopped, so a stall that ended for this reason goes on if the source moves while this thread sleeps.
fn hold(world: &SimWorld, length: u64) -> StallSeen {
    let mut handed_out = 0;
    loop {
        let (from, to, end) = stall(world, length - handed_out);
        handed_out += to - from;
        if end == StallEnd::Saturated {
            std::thread::sleep(Duration::from_millis(5));
            if world.clock() != to && handed_out < length {
                continue;
            }
        }
        return StallSeen { handed_out, end };
    }
}

/// How a run ended.
#[derive(Clone, Debug)]
pub enum Ending {
    /// The engine returned a report.
    Returned(RunReport),
    /// The engine returned an error, that of a simulated crash included.
    Failed(NcError),
    /// It panicked.
    Panicked(String),
    /// It had not returned within the limit (PROOF-275).
    Hung,
}


/// Does `work` on this thread and turns a panic into its text.
pub(in crate::proof) fn caught<T>(work: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(work)).map_err(|panic| {
        let text = panic.downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| panic.downcast_ref::<String>().cloned());
        text.unwrap_or_else(|| "a panic without a text".to_owned())
    })
}

/// Does `work` on a thread of its own and waits for it at most `limit`: `None` is a hang, an error the text of a panic.
// @spec NC-GYM-CARD-PROOF-275
pub(super) fn limited<T: Send + 'static>(limit: Duration, work: impl FnOnce() -> T + Send + 'static) -> Option<Result<T, String>> {
    let (done, ended) = mpsc::channel();
    // The receiver is gone after a hang.
    std::thread::spawn(move || done.send(caught(work)));
    ended.recv_timeout(limit).ok()
}

/// Runs a pipeline and waits for it at most `limit`.
// @spec NC-GYM-CARD-PROOF-275
pub fn drive(pipeline: Pipeline, limit: Duration) -> Ending {
    match limited(limit, || pipeline.run()) {
        None => Ending::Hung,
        Some(Err(panic)) => Ending::Panicked(panic),
        Some(Ok(Err(e))) => Ending::Failed(e),
        Some(Ok(Ok(report))) => Ending::Returned(report),
    }
}

/// One run to make.
#[derive(Clone, Copy)]
pub struct RunSetup<'a> {
    /// The stream.
    pub stream: &'a SweepStream,
    /// Stage sizes.
    pub partition: &'static [usize],
    /// Batch size; `None` is the engine's default.
    pub batch: Option<usize>,
    /// Ring capacity; `None` is the engine's default.
    pub ring: Option<usize>,
    /// Stop at this epoch id.
    pub stop_at: Option<u64>,
    /// A stall.
    pub stall: Option<StallPlan>,
    /// The time limit.
    pub limit: Duration,
}

impl<'a> RunSetup<'a> {
    /// A run to the end under the engine's defaults, bounded by `HANG_LIMIT`.
    pub fn new(stream: &'a SweepStream, partition: &'static [usize]) -> RunSetup<'a> {
        RunSetup { stream, partition, batch: None, ring: None, stop_at: None, stall: None, limit: HANG_LIMIT }
    }
    /// A run with a stall, at the batch size and the ring capacity of §6.3 (PROOF-493).
    // @spec NC-GYM-CARD-PROOF-493
    pub fn stalled(stream: &'a SweepStream, partition: &'static [usize], stall: StallPlan) -> RunSetup<'a> {
        RunSetup { batch: Some(1), ring: Some(1024), stall: Some(stall), ..RunSetup::new(stream, partition) }
    }
}

/// What was seen of one run.
#[derive(Debug)]
pub struct SimRun {
    /// How it ended.
    pub ending: Ending,
    /// Whether a storage fault had stopped the world.
    pub crashed: bool,
    /// The operation log, the header writes and the last seek.
    pub obs: RunObs,
    /// The stall, when it has begun.
    pub stall: Option<StallSeen>,
    /// The partition the pipeline was assembled with.
    pub partition: &'static [usize],
}

/// Runs `setup` over `world`, whose fault plan the caller has set (PROOF-269, PROOF-488).
// @spec NC-GYM-CARD-PROOF-269, NC-GYM-CARD-PROOF-488
pub fn run(world: &SimWorld, setup: &RunSetup<'_>) -> SimRun {
    // The log is attributed to commits by the operations themselves, so no epochs are predicted for it.
    world.begin_run(Vec::new(), setup.stream.constants.slot_count());
    let seen = Arc::new(Mutex::new(None));
    let seams = Seams {
        source: SimSource::new(world, setup.stream.records.clone()),
        egress: StallSink::new(world, SinkKind::Egress, setup.stall, seen.clone()),
        dlq: StallSink::new(world, SinkKind::Dlq, setup.stall, seen.clone()),
        storage: SimStorage::new(world),
    };
    let topology = Topology { partition: Some(setup.partition.to_vec()), batch_size: setup.batch, ring_capacity: setup.ring, verify_ownership: false };
    let options = Options { topology, stop_at_epoch: setup.stop_at, ..Options::default() };
    let ending = match assemble(&setup.stream.manifest, &options, Path::new(BASE), seams, Ok) {
        Ok(pipeline) => drive(pipeline, setup.limit),
        Err(e) => Ending::Failed(e),
    };
    let stall = *seen.lock().unwrap_or_else(PoisonError::into_inner);
    SimRun { ending, crashed: world.crashed(), obs: world.take_run(), stall, partition: setup.partition }
}

/// The run without faults.
#[derive(Clone, Debug)]
pub struct Baseline {
    /// Its egress, DLQ and export.
    pub outputs: Outputs,
    /// Its operation log.
    pub log: Vec<OpEntry>,
    /// Storage operations of its restore.
    pub restore_ops: u64,
    /// Its epochs, from the header writes of the log; without TICKs, which no sweep needs.
    pub timeline: Timeline,
}

/// Runs the stream in one stage over a fresh world.
pub fn baseline(stream: &SweepStream, limit: Duration) -> Result<Baseline, ProofError> {
    let world = SimWorld::new();
    let run = run(&world, &RunSetup { limit, ..RunSetup::new(stream, PARTITIONS[0]) });
    match &run.ending {
        Ending::Returned(report) if report.stop == StopReason::EndOfStream => {}
        other => return Err(ProofError::new(1, format!("the run of {} without faults did not reach the end of the stream: {other:?}", stream.name))),
    }
    let line = |header: &[u8; 128]| EpochLine::from_header(Mark::Closed, 0, &bytemuck::pod_read_unaligned::<SavepointHeader>(header));
    let epochs = run.obs.header_writes.iter().map(|w| line(&w.header)).collect();
    let timeline = Timeline { rules_version: stream.manifest.rules_version(), epochs, ticks: Vec::new(), records: stream.records.len() as u64 };
    Ok(Baseline { outputs: outputs(&world), log: run.obs.log, restore_ops: run.obs.restore_ops.unwrap_or(0), timeline })
}

/// What the run without faults lacks for a comparison with it to mean anything (PROOF-489).
// @spec NC-GYM-CARD-PROOF-489
pub fn baseline_gaps(baseline: &Baseline) -> Vec<String> {
    let log = &baseline.log;
    let creations = log.iter().filter(|o| matches!(o.method, Method::Rename(_))).count();
    let in_place = log.iter().filter(|o| writes_header_in_place(o)).count();
    let lacking = [
        (baseline.outputs.egress.is_empty(), "an egress record"),
        (baseline.outputs.export.is_empty(), "a valid image"),
        (creations < 2, "the creation commits of both files"),
        (in_place == 0, "a commit in place"),
    ];
    lacking.into_iter().filter(|(lacks, _)| *lacks).map(|(_, what)| format!("the run without faults lacks {what}")).collect()
}

/// Why the cases planned from the log of the run without faults would not cover it: a commit of an epoch is missing
/// or incomplete.
// @spec NC-GYM-CARD-PROOF-851
pub fn commit_gap(baseline: &Baseline) -> Option<String> {
    let epochs = baseline.timeline.epochs.len() as u64;
    let closed = predicted_survivor(&baseline.log, Some(baseline.restore_ops), None, 0, &baseline.timeline).map_err(|e| e.to_string());
    // The survivor is there from the header on; the commit ends with a sync.
    let ended = baseline.log.last().is_some_and(|o| matches!(o.method, Method::SyncData | Method::SyncDir));
    (closed != Ok(epochs) || !ended).then(|| format!("the log of the run without faults shows commits up to epoch {closed:?} and {} with a sync, required complete commits up to {epochs}", if ended { "ends" } else { "does not end" }))
}

/// Whether an operation writes the header page of an image, which installs an epoch in place.
fn writes_header_in_place(op: &OpEntry) -> bool {
    op.method == Method::WriteAt && op.offset == 0 && !is_tmp(&op.path)
}

/// Whether a path is that of an image being created.
pub(super) fn is_tmp(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "tmp")
}

/// The survivor of a crash at the last operation of `log`, a position in the barrier list: from the log and the
/// header bytes the run without faults recorded, by the rules for a `commit` kill (PROOF-486). `written` is what a
/// torn write put into the file, `before` the position the run started from.
// @spec NC-GYM-CARD-PROOF-486
pub fn predicted_survivor(log: &[OpEntry], restore_ops: Option<u64>, written: Option<u64>, before: u64, timeline: &Timeline) -> Result<u64, ProofError> {
    let Some(restore_ops) = restore_ops.filter(|&n| (n as usize) < log.len()) else { return Ok(before) };
    let commits = &log[restore_ops as usize..];
    // Every commit begins by asking whether its target exists, and nothing else does after a restore.
    let nth = |n: usize| commits.iter().enumerate().filter(|(_, o)| o.method == Method::Exists).nth(n).map(|(i, _)| i);
    let opened = commits.iter().filter(|o| o.method == Method::Exists).count();
    let (Some(start), Some(last)) = (opened.checked_sub(1).and_then(nth), commits.last()) else {
        return Err(ProofError::new(1, "the log has an operation after the restore and before the first commit"));
    };
    let g = before + opened as u64;
    let epoch = timeline.epochs.get(g as usize - 1).ok_or_else(|| ProofError::new(1, format!("the log holds a commit {g}, the run without faults {}", timeline.epochs.len())))?;
    let commit = &commits[start..];
    let call = match &last.method {
        Method::WriteAt if last.offset == 0 => "header",
        Method::WriteAt => "write_at",
        Method::SyncData if commit.iter().any(writes_header_in_place) => CLOSING_SYNC,
        Method::SyncData => "sync_data",
        Method::Exists => "exists",
        Method::Open(_) => "open",
        Method::SetLen => "set_len",
        Method::StartWriteback => "start_writeback",
        Method::Rename(_) => "rename",
        Method::SyncDir => "sync_dir",
        other => return Err(ProofError::new(1, format!("a commit makes no call {other:?}"))),
    };
    let ordinal = commit.len() as u64 - 1;
    let kill = Kill { class: KillClass::Commit, epoch_id: epoch.epoch_id, index: KillIndex::At(ordinal), cut: written.map_or(Cut::Whole, Cut::Bytes) };
    let write = (last.method == Method::WriteAt).then(|| (last.offset, last.length, written.unwrap_or(last.length)));
    let evidence = Evidence { phase: Phase::Commit, epoch_id: epoch.epoch_id, ordinal, call: call.to_owned(), file: last.path.display().to_string(), write, calls: None };
    schedule::predicted_survivor(&kill, &evidence, before, timeline)
}

/// The ingress offset of a position in the barrier list, 0 for position 0; `None` past its end.
pub fn offset_of(timeline: &Timeline, position: u64) -> Option<u64> {
    position.checked_sub(1).map_or(Some(0), |i| timeline.epochs.get(i as usize).map(|epoch| epoch.ingress))
}
