// lane: proof-sim
//! One run of the assembled pipeline over a `SimWorld` (`proof-design.md` §6).

use crate::proof::schedule::Timeline;
use crate::proof::ProofError;
use crate::run::run_constants;
use crate::wire::RunConstants;
use crate::world::Manifest;
use nanocrick::{NcError, Pipeline, RunReport, Sink, WireRecord};
use nc_dst::scenario::{Outputs, HANG_LIMIT};
use nc_dst::world::{OpEntry, RunObs, StallEnd};
use nc_dst::{SimSink, SimWorld, SinkKind};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Every partition of the three operators.
pub const PARTITIONS: [&[usize]; 4] = [&[3], &[2, 1], &[1, 1, 1], &[1, 2]];

/// The partition of the `n`-th case's restart: another one than `before` (PROOF-270).
pub fn restart_partition(before: &[usize], n: u64) -> &'static [usize] {
    let _ = (before, n);
    todo!()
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
}

impl SweepStream {
    /// The stream of a manifest and its records.
    pub fn new(name: &str, manifest: Manifest, records: Arc<[WireRecord]>) -> Result<SweepStream, ProofError> {
        let constants = run_constants(&manifest)?;
        Ok(SweepStream { name: name.to_owned(), manifest, constants, records })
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
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        let _ = (recs, &self.world, &self.plan, &self.seen, &mut self.pushed);
        todo!()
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

/// Runs a pipeline on a thread of its own and waits for it at most `limit`.
pub fn drive(pipeline: Pipeline, limit: Duration) -> Ending {
    let _ = (pipeline, limit);
    todo!()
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
    pub fn stalled(stream: &'a SweepStream, partition: &'static [usize], stall: StallPlan) -> RunSetup<'a> {
        let _ = (stream, partition, stall);
        todo!()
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
}

/// Runs `setup` over `world`, whose fault plan the caller has set (PROOF-269, PROOF-488).
pub fn run(world: &SimWorld, setup: &RunSetup<'_>) -> SimRun {
    let _ = (world, setup);
    todo!()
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
    let _ = (stream, limit);
    todo!()
}

/// What the run without faults lacks for a comparison with it to mean anything (PROOF-489).
pub fn baseline_gaps(baseline: &Baseline) -> Vec<String> {
    let _ = baseline;
    todo!()
}

/// The survivor of a crash at the last operation of `log`, a position in the barrier list: from the log and the
/// header bytes the run without faults recorded, by the rules for a `commit` kill (PROOF-486). `written` is what a
/// torn write put into the file, `before` the position the run started from.
pub fn predicted_survivor(log: &[OpEntry], restore_ops: Option<u64>, written: Option<u64>, before: u64, timeline: &Timeline) -> Result<u64, ProofError> {
    let _ = (log, restore_ops, written, before, timeline);
    todo!()
}

/// The ingress offset of a position in the barrier list, 0 for position 0.
pub fn offset_of(timeline: &Timeline, position: u64) -> u64 {
    position.checked_sub(1).map_or(0, |i| timeline.epochs[i as usize].ingress)
}
