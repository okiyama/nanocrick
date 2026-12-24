//! The marking suite (sim-design §7.4): one tick handler registered as either kind, compared at
//! every commit, without faults and across crashes and restores.
use crate::case::{append_garbage, place_faults, run_strategy, CaseResult, FaultDraw, MAX_RUNS, RUNS_PER_CASE};
use crate::scenario::{differing, outputs, run_violations, run_with, Chain, Outcome, Outputs, RunCfg, RunResult, Scenario};
use crate::seeds::DEFAULT_CASES;
use crate::stream::{barrier_offsets, generate, StreamSpec};
use crate::suite::SuiteCase;
use crate::world::{Fault, FaultPlan, Image, Method, SimWorld, Trigger};
use nc_abi::status;
use nc_core::pipeline::{MarkingTable, PipelineBuilder, SlotRef};
use nc_core::state::StateTable;
use nc_datagen::{splitmix64_once, SplitMix64};
use proptest::prelude::*;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What `StateTable` and `MarkingTable` both offer a tick handler.
pub trait Slots {
    /// The number of logical slots.
    fn slot_count(&self) -> u64;
    /// A copy of a slot.
    fn read_slot(&self, d: u32) -> [u8; 64];
    /// A slot, for writing.
    fn slot(&self, d: u32) -> SlotRef<'_>;
    /// Writes a slot.
    fn write_slot(&self, d: u32, bytes: &[u8; 64]);
    /// Replaces the table.
    fn load(&self, slots: &[u8]);
}

macro_rules! slots {
    ($t:ty, $n:ident) => {
        impl Slots for $t {
            fn slot_count(&self) -> u64 {
                $n::slot_count(self)
            }
            fn read_slot(&self, d: u32) -> [u8; 64] {
                $n::read_slot(self, d)
            }
            fn slot(&self, d: u32) -> SlotRef<'_> {
                $n::slot(self, d)
            }
            fn write_slot(&self, d: u32, bytes: &[u8; 64]) {
                $n::write_slot(self, d, bytes)
            }
            fn load(&self, slots: &[u8]) {
                $n::load(self, slots)
            }
        }
    };
}
slots!(StateTable, StateTable);
slots!(MarkingTable<'_>, MarkingTable);

/// What one step of the handler does to its slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum StepKind {
    /// Reads it.
    Read,
    /// Takes it for writing and changes nothing.
    Take,
    /// Sets one field.
    Set,
    /// Stores a whole view.
    Store,
    /// `write_slot`.
    Write,
    /// `load` of a table that differs from the live one in this slot.
    Load,
}

impl StepKind {
    /// Every kind.
    pub const ALL: [StepKind; 6] = [StepKind::Read, StepKind::Take, StepKind::Set, StepKind::Store, StepKind::Write, StepKind::Load];
    /// The kinds that change bytes.
    pub const WRITES: [StepKind; 4] = [StepKind::Set, StepKind::Store, StepKind::Write, StepKind::Load];
}

/// One step as done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// The kind.
    pub kind: StepKind,
    /// The slot.
    pub slot: u32,
    /// Whether a byte of the slot changed.
    pub changed: bool,
}

/// A tick handler of the suite: the pipelines started before in its world, the tick id, the table.
/// It returns the steps it did.
pub type Handler = Arc<dyn Fn(usize, u64, &dyn Slots) -> Vec<Step> + Send + Sync>;

/// The handler of a marking case: its steps are a function of `seed`, `tick` and the table.
// @spec NC-DST-SIM-ORACLE-017
pub fn steps(seed: u64, tick: u64, table: &dyn Slots) -> Vec<Step> {
    let mut g = SplitMix64::new(seed ^ splitmix64_once(tick));
    let r = g.next();
    let mut done = Vec::new();
    if r % 4 == 0 {
        return done;
    }
    let mut kinds: Vec<StepKind> = (0..1 + (r >> 8) % 8).map(|_| StepKind::ALL[(g.next() % 5) as usize]).collect();
    if (r >> 16) % 12 == 0 {
        kinds.push(StepKind::Load);
    }
    for kind in kinds {
        let slot = (g.next() % table.slot_count()) as u32;
        let before = table.read_slot(slot);
        let read = before.chunks(8).fold(0u64, |a, c| splitmix64_once(a ^ u64::from_le_bytes(c.try_into().unwrap())));
        let word = g.next() ^ read;
        let mut bytes = [0u8; 64];
        bytes.chunks_mut(8).zip(1u64..).for_each(|(c, i)| c.copy_from_slice(&splitmix64_once(word ^ i).to_le_bytes()));
        match kind {
            StepKind::Read => {}
            StepKind::Take => {
                table.slot(slot);
            }
            StepKind::Set => table.slot(slot).set_u64((word % 57) as usize, splitmix64_once(word)),
            StepKind::Store => table.slot(slot).store(&bytes),
            StepKind::Write => table.write_slot(slot, &bytes),
            StepKind::Load => {
                let mut all: Vec<u8> = (0..table.slot_count() as u32).flat_map(|d| table.read_slot(d)).collect();
                all[slot as usize * 64..][..64].copy_from_slice(&bytes);
                table.load(&all);
            }
        }
        done.push(Step { kind, slot, changed: table.read_slot(slot) != before });
    }
    done
}

/// One marking case: every random choice, drawn from the case seed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkingCase {
    /// The stream.
    pub stream: StreamSpec,
    /// The first run's settings and each restart's, in turn.
    pub runs: Vec<RunCfg>,
    /// One to three storage faults.
    pub faults: Vec<FaultDraw>,
    /// Seed of the handler's steps.
    pub handler_seed: u64,
    /// Seed of the garbage appended to the sinks before each restart.
    pub garbage_seed: u64,
}

impl SuiteCase for MarkingCase {
    fn summary(&self) -> String {
        let s = &self.stream;
        format!("marking case: {} positions, {} slots, barrier gap {}, handler seed {}, runs {:?}, faults {:?}", s.positions, s.slot_count, s.barrier_gap, self.handler_seed, self.runs, self.faults)
    }
}

/// The strategy of a marking case.
// @spec NC-DST-SIM-ORACLE-014
pub fn marking_strategy() -> impl Strategy<Value = MarkingCase> {
    let slots = prop_oneof![1 => 1u64..=64, 2 => 65u64..=1024, 5 => 1025u64..=6000];
    let stream = (any::<u64>(), 0usize..=1200, slots, any::<bool>(), prop::sample::select(vec![20u64, 50]))
        .prop_map(|(seed, positions, slot_count, zipf, barrier_gap)| StreamSpec { seed, positions, slot_count, zipf, barrier_gap, poison_per_mille: 20, tick_per_mille: 50 });
    let run = run_strategy().prop_map(|r| RunCfg { tick: false, ..r });
    let fault = (any::<bool>(), any::<bool>(), any::<u64>(), any::<u64>()).prop_map(|(torn, at_point, pick, byte_pick)| FaultDraw { torn, at_point, pick, byte_pick });
    (stream, prop::collection::vec(run, RUNS_PER_CASE), prop::collection::vec(fault, 1..=3), any::<u64>(), any::<u64>())
        .prop_map(|(stream, runs, faults, handler_seed, garbage_seed)| MarkingCase { stream, runs, faults, handler_seed, garbage_seed })
}

/// The kind a handler is registered as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Through `PipelineBuilder::tick_handler`.
    Whole,
    /// Through `PipelineBuilder::marking_tick_handler`.
    Marking,
}

/// The steps of each handled TICK of a run, in order.
pub type Ticks = Vec<(u64, Vec<Step>)>;

/// Runs one pipeline with `handler` registered as `kind`; `started` counts the pipelines started
/// before it over this world.
pub fn run_kind(world: &SimWorld, scen: &Scenario, cfg: RunCfg, handler: &Handler, kind: Kind, started: usize, limit: Option<Duration>) -> (RunResult, Ticks) {
    world.lock().keep_images = true;
    let ticks = Arc::new(Mutex::new(Ticks::new()));
    let add = |b: PipelineBuilder| {
        let (w, h, log) = (world.clone(), handler.clone(), ticks.clone());
        let call = move |tick: u64, table: &dyn Slots| {
            let t = w.clock();
            w.lock().run.tick_calls.push((t, tick));
            let steps = h(started, tick, table);
            log.lock().unwrap_or_else(|e| e.into_inner()).push((tick, steps));
        };
        match kind {
            Kind::Whole => b.tick_handler(move |t: u64, _: u64, s: &StateTable| call(t, s)),
            Kind::Marking => b.marking_tick_handler(move |t: u64, _: u64, m: &MarkingTable<'_>| call(t, m)),
        }
    };
    let r = run_with(world, scen, cfg, None, limit, &add);
    let ticks = std::mem::take(&mut *ticks.lock().unwrap_or_else(|e| e.into_inner()));
    (r, ticks)
}

/// What is wrong with a run by itself: it hung, panicked or failed without a crash, or broke a
/// drain or order check.
// @spec NC-DST-SIM-ORACLE-021
pub fn run_failures(r: &RunResult, scen: &Scenario) -> Vec<String> {
    let mut bad = run_violations(r, scen);
    match &r.outcome {
        Outcome::Hang => bad.push(format!("hang ({:?})", r.cfg)),
        Outcome::Panicked(m) => bad.push(format!("panicked: {m}")),
        Outcome::Returned(Err(e)) if !r.crashed => bad.push(format!("{e} with the world not crashed ({:?})", r.cfg)),
        Outcome::Returned(_) => {}
    }
    bad
}

/// The first page (0 is the header page) in which two images differ.
fn first_difference(a: &[u8], b: &[u8]) -> Option<usize> {
    (0..a.len().max(b.len()).div_ceil(4096)).find(|&p| {
        let page = |x: &[u8]| x.get(p * 4096..).map(|x| x[..x.len().min(4096)].to_vec());
        page(a) != page(b)
    })
}

/// The images of `got` that differ from the image of the same epoch in `want`.
fn image_differences(got: &[Image], want: &[Image]) -> Vec<String> {
    let mut bad = Vec::new();
    for g in got {
        match want.iter().find(|w| w.epoch == g.epoch) {
            None => bad.push(format!("image of epoch {}: the reference run committed none", g.epoch)),
            Some(w) => {
                if let Some(p) = first_difference(&g.bytes, &w.bytes) {
                    bad.push(format!("image of epoch {} in {} differs from the reference run's from file page {p}", g.epoch, g.path.display()));
                }
            }
        }
    }
    bad
}

/// The two runs of a case without faults.
#[derive(Debug)]
pub struct FaultFree {
    /// The run with the handler registered through `tick_handler`.
    pub reference: RunResult,
    /// The reference run's outputs.
    pub want: Outputs,
    /// The run with the handler registered through `marking_tick_handler`.
    pub marking: RunResult,
    /// The steps of the marking run.
    pub ticks: Ticks,
    /// What differs or is wrong.
    pub failures: Vec<String>,
}

/// Runs `handler` as either kind over a fresh world and compares what they commit.
// @spec NC-DST-SIM-ORACLE-015
pub fn compare_kinds(scen: &Scenario, cfg: RunCfg, handler: &Handler, limit: Option<Duration>) -> FaultFree {
    let (ref_world, mark_world) = (SimWorld::new(), SimWorld::new());
    let (reference, _) = run_kind(&ref_world, scen, cfg, handler, Kind::Whole, 0, limit);
    let (marking, ticks) = run_kind(&mark_world, scen, cfg, handler, Kind::Marking, 0, limit);
    let mut failures: Vec<String> = run_failures(&reference, scen).into_iter().map(|v| format!("reference run: {v}")).collect();
    failures.extend(run_failures(&marking, scen).into_iter().map(|v| format!("marking run: {v}")));
    let made = |r: &RunResult| r.obs.images.iter().map(|i| (i.epoch, i.path.clone())).collect::<Vec<_>>();
    if made(&reference) != made(&marking) {
        failures.push(format!("the marking run made {} commits, the reference run {}, or to other files", marking.obs.images.len(), reference.obs.images.len()));
    }
    failures.extend(image_differences(&marking.obs.images, &reference.obs.images));
    let want = outputs(&ref_world);
    let d = differing(&outputs(&mark_world), &want);
    if !d.is_empty() {
        failures.push(format!("marking run: {} differ from the reference run's", d.join(", ")));
    }
    FaultFree { reference, want, marking, ticks, failures }
}

/// Runs `handler` as the marking kind under `plan`, restarted with `runs` in turn until a run
/// reaches the end of the stream, and compares what these runs commit with the reference run.
// @spec NC-DST-SIM-ORACLE-016
pub fn compare_faulted(scen: &Scenario, plan: Vec<(Trigger, Fault)>, runs: &[RunCfg], handler: &Handler, free: &FaultFree, garbage_seed: u64, limit: Option<Duration>) -> CaseResult {
    let mut res = CaseResult::default();
    let world = SimWorld::new();
    world.lock().plan = FaultPlan::new(plan);
    let mut garbage = SplitMix64::new(garbage_seed);
    let mut finished = false;
    for k in 0..MAX_RUNS {
        let (r, _) = run_kind(&world, scen, runs[k % runs.len()], handler, Kind::Marking, k, limit);
        let own = run_failures(&r, scen);
        let failed = !own.is_empty();
        res.failures.extend(own.into_iter().chain(image_differences(&r.obs.images, &free.reference.obs.images)).map(|v| format!("run {k}: {v}")));
        if matches!(r.outcome, Outcome::Returned(Ok(_))) {
            let d = differing(&outputs(&world), &free.want);
            if !d.is_empty() {
                res.failures.push(format!("run {k} reached the end of the stream: {} differ from the reference run's", d.join(", ")));
            }
            finished = true;
            break;
        }
        if failed {
            break;
        }
        world.clear_crash();
        append_garbage(&world, &mut garbage);
    }
    if !finished && !res.failed() {
        res.failures.push(format!("no run reached the end of the stream in {MAX_RUNS} runs"));
    }
    res.counters = world.lock().counters;
    res
}

/// Where a run could have shown a missing mark.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reach {
    /// The step kinds done.
    pub done: BTreeSet<StepKind>,
    /// A handled TICK did no step.
    pub idle_tick: bool,
    /// In-place commits, with a TICK since the file's previous commit, that left out a slot page.
    pub partial: u64,
    /// The writing kinds that alone account for a changed page of an in-place commit.
    pub alone: BTreeSet<StepKind>,
}

/// The reach of a marking run without faults.
// @spec NC-DST-SIM-ORACLE-019
pub fn reach(scen: &Scenario, run: &RunResult, ticks: &Ticks) -> Reach {
    let mut x = Reach::default();
    let slot_pages = scen.slot_count.div_ceil(64);
    let slot_end = 4096 + slot_pages * 4096;
    let offsets = barrier_offsets(&scen.stream, scen.slot_count);
    let offset = |e: u64| offsets.iter().find(|(x, _)| *x == e).map_or(0, |(_, o)| *o);
    for (_, steps) in ticks {
        x.idle_tick |= steps.is_empty();
        x.done.extend(steps.iter().map(|s| s.kind));
    }
    let images = &run.obs.images;
    for (k, image) in images.iter().enumerate().skip(1) {
        // The file's previous commit; without one this commit creates the file.
        let Some(prev) = images[..k].iter().rev().find(|i| i.path == image.path) else { continue };
        let since = offset(prev.epoch)..offset(image.epoch);
        let steps: Vec<Step> = ticks.iter().filter(|(t, _)| scen.ticks.get(t).is_some_and(|i| since.contains(i))).flat_map(|(_, s)| s.clone()).collect();
        let written: u64 = run.obs.log.iter().filter(|o| o.index > images[k - 1].index && o.index <= image.index && o.method == Method::WriteAt && (4096..slot_end).contains(&o.offset)).map(|o| o.length / 4096).sum();
        let ticked = scen.ticks.values().any(|i| since.contains(i));
        x.partial += (ticked && written < slot_pages) as u64;
        // Every record that names a slot, dispatched or not.
        let records: BTreeSet<u32> = scen.stream[since.start as usize..since.end as usize]
            .iter()
            .filter(|r| !matches!(r.status_flag, status::CHECKPOINT | status::TICK | status::END_OF_STREAM))
            .map(|r| r.domain_id >> 6)
            .collect();
        for kind in StepKind::WRITES {
            let others = |p: u32| steps.iter().any(|s| s.kind != kind && s.kind != StepKind::Read && (s.kind == StepKind::Load || s.slot >> 6 == p));
            if steps.iter().any(|s| s.kind == kind && s.changed && !records.contains(&(s.slot >> 6)) && !others(s.slot >> 6)) {
                x.alone.insert(kind);
            }
        }
    }
    x
}

/// The floors a suite of `ran` cases with these reaches misses.
// @spec NC-DST-SIM-ORACLE-019
pub fn missed_floors(ran: u64, reaches: &[Reach]) -> Vec<String> {
    let mut bad = Vec::new();
    if ran < DEFAULT_CASES {
        return bad;
    }
    for kind in StepKind::ALL {
        if !reaches.iter().any(|r| r.done.contains(&kind)) {
            bad.push(format!("no {kind:?} step was done"));
        }
    }
    if !reaches.iter().any(|r| r.idle_tick) {
        bad.push("no TICK without a step was handled".into());
    }
    let partial = reaches.iter().filter(|r| r.partial > 0).count() as u64;
    if partial * 4 < ran {
        bad.push(format!("{partial} of {ran} cases have an in-place commit after a TICK that leaves out a page, fewer than a quarter"));
    }
    for kind in StepKind::WRITES {
        if !reaches.iter().any(|r| r.alone.contains(&kind)) {
            bad.push(format!("no in-place commit depends on the marks of {kind:?} steps"));
        }
    }
    bad
}

/// Runs one marking case with the handler of its seed; returns its reach beside its result.
// @spec NC-DST-SIM-ORACLE-014, NC-DST-SIM-ORACLE-021
pub fn run_marking_case(case: &MarkingCase, chain: &Chain, limit: Option<Duration>) -> (CaseResult, Reach) {
    let scen = Scenario::new(generate(&case.stream), case.stream.slot_count, chain.clone());
    let seed = case.handler_seed;
    let handler: Handler = Arc::new(move |_, tick, table| steps(seed, tick, table));
    let free = compare_kinds(&scen, case.runs[0], &handler, limit);
    let plan = place_faults(&case.faults, &free.marking, scen.slot_count);
    let mut res = compare_faulted(&scen, plan, &case.runs, &handler, &free, case.garbage_seed, limit);
    res.failures.splice(0..0, free.failures.iter().cloned());
    (res, reach(&scen, &free.marking, &free.ticks))
}
