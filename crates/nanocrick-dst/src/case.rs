//! Property cases (sim-design §7.2–§7.3) and the fault scenarios of §5.2 and §6.2–§6.3.
use crate::oracle::{oracle, slot_array};
use crate::scenario::{baseline, differing, export, image_paths, log_shape, outputs, run_once, run_violations, Chain, Outcome, Outputs, Partition, RunCfg, Scenario};
use crate::stream::{barrier_offsets, generate, predicted_epochs, StreamSpec};
use crate::world::{CommitTracker, Counters, Fault, FaultPlan, Method, Point, SimWorld, SinkKind, SlowSink, Trigger};
use nc_abi::{bytemuck, status, SavepointHeader, WireRecord};
use nc_core::pipeline::StopReason;
use nc_core::savepoint::{merkle_root, validate_bytes};
use nc_datagen::SplitMix64;
use proptest::prelude::*;
use std::time::Duration;

/// The batch sizes a run draws from.
pub const BATCHES: [usize; 7] = [1, 2, 3, 7, 64, 333, 4096];
/// The ring capacities a run draws from.
pub const RINGS: [usize; 5] = [1, 2, 4, 16, 1024];
/// Run settings drawn per case: the first run and its restarts take them in turn.
pub const RUNS_PER_CASE: usize = 6;
/// Runs after which a case that has not reached the end of its stream fails.
pub const MAX_RUNS: usize = 12;

/// A region of a savepoint image (state LLD §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    /// The 128-byte header.
    Header,
    /// Bytes `128..4096` of the header page.
    HeaderTail,
    /// The slots.
    Slots,
    /// The slot region's zero tail.
    SlotTail,
    /// The Merkle leaves.
    Leaves,
    /// The trailer's zero tail.
    TrailerTail,
}

impl Region {
    /// The six regions.
    pub const ALL: [Region; 6] = [Region::Header, Region::HeaderTail, Region::Slots, Region::SlotTail, Region::Leaves, Region::TrailerTail];

    /// The byte range of the region in an image of `slot_count` slots (possibly empty).
    pub fn range(self, slot_count: u64) -> std::ops::Range<usize> {
        let slot_bytes = slot_count as usize * 64;
        let slot_end = 4096 + slot_bytes.div_ceil(4096) * 4096;
        let leaves = nc_core::savepoint::chunk_count(slot_count) as usize * 32;
        let file = nc_core::savepoint::file_size(slot_count) as usize;
        match self {
            Region::Header => 0..128,
            Region::HeaderTail => 128..4096,
            Region::Slots => 4096..4096 + slot_bytes,
            Region::SlotTail => 4096 + slot_bytes..slot_end,
            Region::Leaves => slot_end..slot_end + leaves,
            Region::TrailerTail => slot_end + leaves..file,
        }
    }
}

/// A storage fault as drawn, placed against the baseline run's log when the case runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FaultDraw {
    /// A `TornWrite` (else a `Crash`).
    pub torn: bool,
    /// At a named point of the baseline's commit path (else at `Op(n)`).
    pub at_point: bool,
    /// Selects the operation or point.
    pub pick: u64,
    /// Selects `at_byte`.
    pub byte_pick: u64,
}

/// A bit flip as drawn (sim-design §7.2): stop the run with index `run` (or the next one that
/// can stop) at a drawn epoch, then flip one bit of one region of a valid image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlipDraw {
    /// The first run allowed to stop.
    pub run: usize,
    /// Selects `stop_at_epoch` among the run's predicted epochs.
    pub epoch_pick: u64,
    /// With two valid images, flip the newer one (else the older).
    pub newer: bool,
    /// The region flipped.
    pub region: Region,
    /// Selects the byte and the bit.
    pub bit_pick: u64,
}

/// One property case: every random choice, drawn from the case seed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    /// The stream.
    pub stream: StreamSpec,
    /// The first run's settings and each restart's, in turn.
    pub runs: Vec<RunCfg>,
    /// Zero to three storage faults.
    pub faults: Vec<FaultDraw>,
    /// A bit flip, with probability ¼.
    pub flip: Option<FlipDraw>,
    /// Seed of the garbage appended to the sinks before each restart.
    pub garbage_seed: u64,
}

impl Case {
    /// One line describing the case.
    pub fn summary(&self) -> String {
        format!(
            "{} positions, {} slots, {} domains, barrier gap {}, runs {:?}, faults {:?}, flip {:?}",
            self.stream.positions,
            self.stream.slot_count,
            if self.stream.zipf { "zipf" } else { "uniform" },
            self.stream.barrier_gap,
            self.runs.iter().map(|r| format!("{:?}/b{}/r{}/v{}/t{}", r.partition, r.batch, r.ring, r.verify as u8, r.tick as u8)).collect::<Vec<_>>(),
            self.faults,
            self.flip
        )
    }
}

/// The strategy of one run's settings (sim-design §7.2).
// @spec NC-DST-SIM-ORACLE-008
pub fn run_strategy() -> impl Strategy<Value = RunCfg> {
    (prop::sample::select(Partition::ALL.to_vec()), prop::sample::select(BATCHES.to_vec()), prop::sample::select(RINGS.to_vec()), any::<bool>(), any::<bool>())
        .prop_map(|(partition, batch, ring, verify, tick)| RunCfg { partition, batch, ring, verify, tick })
}

/// The case strategy (sim-design §7.2).
// @spec NC-DST-SIM-RUN-005, NC-DST-SIM-FAULT-022, NC-DST-SIM-FAULT-025
pub fn case_strategy() -> impl Strategy<Value = Case> {
    let slots = prop_oneof![1u64..=64, 65u64..=1024, 1025u64..=3000];
    let stream = (any::<u64>(), 0usize..=2000, slots, any::<bool>(), prop::sample::select(vec![50u64, 200, 1000]))
        .prop_map(|(seed, positions, slot_count, zipf, barrier_gap)| StreamSpec { seed, positions, slot_count, zipf, barrier_gap, poison_per_mille: 20, tick_per_mille: 10 });
    let fault = (any::<bool>(), any::<bool>(), any::<u64>(), any::<u64>()).prop_map(|(torn, at_point, pick, byte_pick)| FaultDraw { torn, at_point, pick, byte_pick });
    let flip = prop::option::weighted(
        0.25,
        (0usize..3, any::<u64>(), any::<bool>(), prop::sample::select(Region::ALL.to_vec()), any::<u64>())
            .prop_map(|(run, epoch_pick, newer, region, bit_pick)| FlipDraw { run, epoch_pick, newer, region, bit_pick }),
    );
    (stream, prop::collection::vec(run_strategy(), RUNS_PER_CASE), prop::collection::vec(fault, 0..=3), flip, any::<u64>())
        .prop_map(|(stream, runs, faults, flip, garbage_seed)| Case { stream, runs, faults, flip, garbage_seed })
}

/// What a case (or scenario) found.
#[derive(Clone, Debug, Default)]
pub struct CaseResult {
    /// Every violation, in the order found.
    pub failures: Vec<String>,
    /// Faults injected and flips detected.
    pub counters: Counters,
}

impl CaseResult {
    /// The case failed.
    pub fn failed(&self) -> bool {
        !self.failures.is_empty()
    }
    fn fail(&mut self, m: impl Into<String>) {
        self.failures.push(m.into());
    }
}

/// Places the drawn faults against the baseline run's log (sim-design §7.2): `Op(n)` with `n`
/// below its operation count, a `Point` it hit, and a `TornWrite { at_byte }` only at a
/// `write_at` longer than `at_byte`.
// @spec NC-DST-SIM-FAULT-022, NC-DST-SIM-FAULT-024
pub fn place_faults(draws: &[FaultDraw], base: &crate::scenario::RunResult, slot_count: u64) -> Vec<(Trigger, Fault)> {
    let log = &base.obs.log;
    let points = CommitTracker::points_of(log, base.obs.restore_ops.unwrap_or(0), base.epochs.clone(), slot_count);
    let writes: Vec<usize> = log.iter().enumerate().filter(|(_, o)| o.method == Method::WriteAt && o.length > 0).map(|(i, _)| i).collect();
    let torn_at = |i: usize, pick: u64| Fault::TornWrite { at_byte: (pick % log[i].length) as usize };
    let mut v = Vec::new();
    for d in draws {
        if d.at_point && !points.is_empty() {
            let (p, e, idx) = points[(d.pick % points.len() as u64) as usize];
            let fault = if d.torn && log[idx as usize].method == Method::WriteAt && log[idx as usize].length > 0 { torn_at(idx as usize, d.byte_pick) } else { Fault::Crash };
            v.push((Trigger::Point(p, e), fault));
        } else if d.torn && !writes.is_empty() {
            let i = writes[(d.pick % writes.len() as u64) as usize];
            v.push((Trigger::Op(log[i].index), torn_at(i, d.byte_pick)));
        } else if !log.is_empty() {
            v.push((Trigger::Op(d.pick % log.len() as u64), Fault::Crash));
        }
    }
    v
}

/// Appends zero to three records of arbitrary bytes to each sink (the tail an interrupted sink
/// write leaves).
// @spec NC-DST-SIM-FAULT-006
pub fn append_garbage(world: &SimWorld, g: &mut SplitMix64) {
    let mut w = world.lock();
    for kind in [SinkKind::Egress, SinkKind::Dlq] {
        for _ in 0..g.next() % 4 {
            let mut b = [0u8; 128];
            b.chunks_mut(8).for_each(|c| c.copy_from_slice(&g.next().to_le_bytes()));
            let r: WireRecord = bytemuck::pod_read_unaligned(&b);
            match kind {
                SinkKind::Egress => w.egress.push(r),
                SinkKind::Dlq => w.dlq.push(r),
            }
        }
    }
}

/// The valid images of a world: (path, header).
pub fn valid_images(world: &SimWorld) -> Vec<(std::path::PathBuf, SavepointHeader)> {
    image_paths().into_iter().filter_map(|p| world.file(&p).and_then(|b| validate_bytes(&b).ok()).map(|h| (p, h))).collect()
}

/// What restore must do after a flip (sim-design §6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlipExpect {
    /// The only valid image was flipped: `NC-E-SAVEPOINT-INVALID`, sinks unchanged.
    Invalid,
    /// Two were valid: restore the other one, seeking to its `ingress_record_offset`.
    Restores(u64),
}

/// Flips one bit of `region` of a valid image of `world` (the newer with two valid when
/// `newer`), chosen by `pick`; returns what the next restore must do.
// @spec NC-DST-SIM-FAULT-025
pub fn flip_bit(world: &SimWorld, newer: bool, region: Region, pick: u64, slot_count: u64) -> Option<FlipExpect> {
    let mut valid = valid_images(world);
    valid.sort_by_key(|(_, h)| h.epoch_id);
    let ((path, _), expect) = match valid.as_slice() {
        [] => return None,
        [one] => (one.clone(), FlipExpect::Invalid),
        [old, new] if newer => (new.clone(), FlipExpect::Restores(old.1.ingress_record_offset)),
        [old, new] => (old.clone(), FlipExpect::Restores(new.1.ingress_record_offset)),
        _ => unreachable!(),
    };
    // A region that is empty for this slot count gives way to the next non-empty one.
    let i = Region::ALL.iter().position(|r| *r == region).unwrap();
    let range = (0..6).map(|k| Region::ALL[(i + k) % 6].range(slot_count)).find(|r| !r.is_empty())?;
    let byte = range.start + (pick % range.len() as u64) as usize;
    let bit = (pick >> 40) % 8;
    let mut w = world.lock();
    w.files.get_mut(&path)?[byte] ^= 1 << bit;
    w.counters.flips += 1;
    Some(expect)
}

/// The oracle comparisons of sim-design §7.3 over a world after a case's last run.
// @spec NC-DST-SIM-ORACLE-009, NC-DST-SIM-ORACLE-010, NC-DST-SIM-ORACLE-011, NC-DST-SIM-ORACLE-012, NC-DST-SIM-ORACLE-013
pub fn oracle_violations(world: &SimWorld, stream: &[WireRecord], slot_count: u64) -> Vec<String> {
    let x = oracle(stream, slot_count);
    let mut bad = Vec::new();
    let (egress, dlq) = {
        let w = world.lock();
        (w.egress.clone(), w.dlq.clone())
    };
    let alerts: Vec<u64> = egress.iter().map(|r| r.sequence_id).collect();
    if alerts != x.alerts {
        bad.push(format!("egress sequence ids differ from the oracle's alerts ({} vs {} records; first difference at {:?})", alerts.len(), x.alerts.len(), alerts.iter().zip(&x.alerts).position(|(a, b)| a != b)));
    }
    if let Some(r) = egress.iter().find(|r| r.status_flag != status::ALERT) {
        bad.push(format!("egress record {} has status {:#04x}, not ALERT", r.sequence_id, r.status_flag));
    }
    let dead: Vec<(u64, u16)> = dlq.iter().map(|r| (r.sequence_id, r.dlq_reason)).collect();
    if dead != x.dead {
        bad.push(format!("DLQ (sequence_id, reason) pairs differ from the oracle's ({} vs {}; first difference at {:?})", dead.len(), x.dead.len(), dead.iter().zip(&x.dead).position(|(a, b)| a != b)));
    }
    let Some((image, h)) = export(world) else {
        bad.push("no valid image to export".into());
        return bad;
    };
    let want = slot_array(&x, slot_count);
    let got = &image[4096..4096 + want.len()];
    if let Some(d) = (0..slot_count as usize).find(|&d| got[d * 64..d * 64 + 64] != want[d * 64..d * 64 + 64]) {
        bad.push(format!("export slot {d} differs from the oracle's"));
    }
    if h.state_root != merkle_root(&want) {
        bad.push("export state_root differs from merkle_root over the oracle's slots".into());
    }
    bad
}

/// Runs one property case with `chain` (sim-design §7): the baseline, the determinism run, the
/// faulted runs with restarts until one reaches the end of the stream, then the crash-window and
/// oracle comparisons.
// @spec NC-DST-SIM-FAULT-004, NC-DST-SIM-FAULT-005, NC-DST-SIM-FAULT-007, NC-DST-SIM-FAULT-028, NC-DST-SIM-STOR-013
pub fn run_case(case: &Case, chain: &Chain, limit: Option<Duration>) -> CaseResult {
    let mut res = CaseResult::default();
    let scen = Scenario::new(generate(&case.stream), case.stream.slot_count, chain.clone());
    let n = scen.slot_count;
    let (base_world, base) = match baseline(&scen, limit) {
        Ok(x) => x,
        Err(e) => {
            res.fail(e);
            return res;
        }
    };
    for v in run_violations(&base, &scen) {
        res.fail(format!("baseline: {v}"));
    }
    let want = outputs(&base_world);
    // Determinism: the first run's partition, batch size and ring capacity give the same log.
    let first = RunCfg { verify: false, tick: false, ..case.runs[0] };
    let det_world = SimWorld::new();
    let det = run_once(&det_world, &scen, first, None, limit);
    match &det.outcome {
        Outcome::Returned(Ok(_)) => {
            if log_shape(&det.obs.log) != log_shape(&base.obs.log) {
                res.fail(format!("operation log under {first:?} differs from the baseline's ({} vs {} operations)", det.obs.log.len(), base.obs.log.len()));
            }
            let d = differing(&outputs(&det_world), &want);
            if !d.is_empty() {
                res.fail(format!("uninterrupted run under {first:?}: {} differ from the baseline", d.join(", ")));
            }
        }
        o => res.fail(format!("uninterrupted run under {first:?} failed: {o:?}")),
    }
    let world = SimWorld::new();
    world.lock().plan = FaultPlan::new(place_faults(&case.faults, &base, n));
    let mut garbage = SplitMix64::new(case.garbage_seed);
    let mut flip = case.flip;
    let mut expect: Option<FlipExpect> = None;
    let mut finished = false;
    for k in 0..MAX_RUNS {
        let cfg = case.runs[k % RUNS_PER_CASE];
        let stop = match flip {
            Some(f) if k >= f.run && expect.is_none() => {
                let (start, e) = export(&world).map_or((0, 0), |(_, h)| (h.ingress_record_offset, h.epoch_id));
                let future = predicted_epochs(&scen.stream, n, start, e, None);
                (!future.is_empty()).then(|| future[(f.epoch_pick % future.len() as u64) as usize])
            }
            _ => None,
        };
        let sinks_before = {
            let w = world.lock();
            (w.egress.clone(), w.dlq.clone())
        };
        let r = run_once(&world, &scen, cfg, stop, limit);
        for v in run_violations(&r, &scen) {
            res.fail(format!("run {k}: {v}"));
        }
        if let Some(e) = expect.take() {
            match (e, &r.outcome) {
                (FlipExpect::Invalid, Outcome::Returned(Err(err))) if err.code == "NC-E-SAVEPOINT-INVALID" => {
                    world.lock().counters.detected += 1;
                    let w = world.lock();
                    if (w.egress.clone(), w.dlq.clone()) != sinks_before {
                        res.fail(format!("run {k}: the sinks changed although restore failed"));
                    }
                    // No image is valid: the case ends here, detected (sim-design §6.3, row 1).
                    finished = true;
                    break;
                }
                (FlipExpect::Restores(off), _) if r.obs.last_seek == Some(off) => world.lock().counters.detected += 1,
                (e, o) => {
                    res.fail(format!("run {k}: undetected bit flip: expected {e:?}, restore sought {:?}, run {o:?}", r.obs.last_seek));
                    break;
                }
            }
        }
        match r.outcome {
            Outcome::Hang => {
                res.fail(format!("run {k}: hang ({cfg:?})"));
                break;
            }
            Outcome::Panicked(m) => {
                res.fail(format!("run {k}: panicked: {m}"));
                break;
            }
            Outcome::Returned(Err(_)) if r.crashed => {
                world.clear_crash();
                append_garbage(&world, &mut garbage);
            }
            Outcome::Returned(Err(e)) => {
                res.fail(format!("run {k}: {e} with the world not crashed ({cfg:?})"));
                break;
            }
            Outcome::Returned(Ok(rep)) => match rep.stop {
                StopReason::StopAtEpoch(_) => {
                    let f = flip.take().unwrap();
                    expect = flip_bit(&world, f.newer, f.region, f.bit_pick, n);
                }
                _ => {
                    let d = differing(&outputs(&world), &want);
                    if !d.is_empty() {
                        res.fail(format!("run {k} reached the end of the stream: {} differ from the baseline", d.join(", ")));
                    }
                    res.failures.extend(oracle_violations(&world, &scen.stream, n));
                    finished = true;
                    break;
                }
            },
        }
    }
    if !finished && !res.failed() {
        res.fail(format!("no run reached the end of the stream in {MAX_RUNS} runs"));
    }
    res.counters = world.lock().counters;
    res
}

/// One torn-header scenario of the sweep (sim-design §6.2): tear the header write of epoch `n`'s
/// in-place commit at byte `k`, restart with `restart`, check which epoch restore selects, and run
/// to the end of the stream under the crash-window guarantee. `want` is the baseline's outputs.
// @spec NC-DST-SIM-FAULT-009, NC-DST-SIM-FAULT-010, NC-DST-SIM-FAULT-011
pub fn torn_header(scen: &Scenario, want: &Outputs, n: u64, k: usize, restart: RunCfg, limit: Option<Duration>) -> CaseResult {
    let mut res = CaseResult::default();
    let world = SimWorld::new();
    world.lock().plan = FaultPlan::new([(Trigger::Point(Point::HeaderWritten, n), Fault::TornWrite { at_byte: k })]);
    let r = run_once(&world, scen, crate::scenario::BASELINE, None, limit);
    if !(r.crashed && matches!(r.outcome, Outcome::Returned(Err(_)))) {
        res.fail(format!("N={n} k={k}: the torn header write did not crash the run: {:?}", r.outcome));
        return res;
    }
    let Some(h) = r.obs.header_writes.iter().find(|h| h.epoch_id == n) else {
        res.fail(format!("N={n} k={k}: no header write of epoch {n}"));
        return res;
    };
    let target = world.file(&h.path).unwrap_or_default();
    let offsets = barrier_offsets(&scen.stream, scen.slot_count);
    let off = |e: u64| offsets.iter().find(|(x, _)| *x == e).map(|(_, o)| *o);
    let whole = target.len() >= 128 && target[..128] == h.header[..];
    let want_epoch = if whole { n } else { n - 1 };
    world.clear_crash();
    let r2 = run_once(&world, scen, restart, None, limit);
    if r2.obs.last_seek != off(want_epoch) {
        res.fail(format!("N={n} k={k}: restore sought {:?}, want epoch {want_epoch} at {:?} (first 128 bytes {} the new header)", r2.obs.last_seek, off(want_epoch), if whole { "equal" } else { "differ from" }));
    }
    for v in run_violations(&r2, scen) {
        res.fail(format!("N={n} k={k} restart: {v}"));
    }
    match &r2.outcome {
        Outcome::Returned(Ok(_)) => {
            let d = differing(&outputs(&world), want);
            if !d.is_empty() {
                res.fail(format!("N={n} k={k}: {} differ from the baseline", d.join(", ")));
            }
        }
        o => res.fail(format!("N={n} k={k}: restart failed: {o:?}")),
    }
    res.counters = world.lock().counters;
    res
}

/// The rows of the restore bit-flip table (sim-design §6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlipRow {
    /// Stop at epoch 1, flip the only valid image.
    OnlyImage,
    /// Stop at epoch `n ≥ 2`, flip the older image.
    Older(u64),
    /// Stop at epoch `n ≥ 2`, flip the newer image.
    Newer(u64),
}

/// One restore bit-flip scenario on the sweep fixture: stop cleanly, flip one seeded bit of
/// `region`, run with `next` (no `stop_at_epoch`) and check the restore outcome, then the
/// crash-window guarantee when restore selected an image.
// @spec NC-DST-SIM-FAULT-013, NC-DST-SIM-FAULT-014, NC-DST-SIM-FAULT-015, NC-DST-SIM-FAULT-016, NC-DST-SIM-FAULT-017, NC-DST-SIM-FAULT-027, NC-DST-SIM-FAULT-028
pub fn restore_flip(scen: &Scenario, want: &Outputs, row: FlipRow, region: Region, pick: u64, next: RunCfg, limit: Option<Duration>) -> CaseResult {
    let mut res = CaseResult::default();
    let world = SimWorld::new();
    let stop = match row {
        FlipRow::OnlyImage => 1,
        FlipRow::Older(n) | FlipRow::Newer(n) => n,
    };
    let r = run_once(&world, scen, crate::scenario::BASELINE, Some(stop), limit);
    if !matches!(&r.outcome, Outcome::Returned(Ok(rep)) if rep.stop == StopReason::StopAtEpoch(stop)) {
        res.fail(format!("{row:?}: the run did not stop at epoch {stop}: {:?}", r.outcome));
        return res;
    }
    let before = {
        let w = world.lock();
        (w.egress.clone(), w.dlq.clone())
    };
    let Some(expect) = flip_bit(&world, matches!(row, FlipRow::Newer(_)), region, pick, scen.slot_count) else {
        res.fail(format!("{row:?}: no valid image to flip"));
        return res;
    };
    let r2 = run_once(&world, scen, next, None, limit);
    for v in run_violations(&r2, scen) {
        res.fail(format!("{row:?} {region:?}: {v}"));
    }
    match (expect, &r2.outcome) {
        (FlipExpect::Invalid, Outcome::Returned(Err(e))) if e.code == "NC-E-SAVEPOINT-INVALID" => {
            world.lock().counters.detected += 1;
            let w = world.lock();
            if (w.egress.clone(), w.dlq.clone()) != before {
                res.fail(format!("{row:?} {region:?}: restore failed but the sinks changed"));
            }
        }
        (FlipExpect::Restores(off), Outcome::Returned(Ok(_))) if r2.obs.last_seek == Some(off) => {
            world.lock().counters.detected += 1;
            let d = differing(&outputs(&world), want);
            if !d.is_empty() {
                res.fail(format!("{row:?} {region:?}: {} differ from the baseline", d.join(", ")));
            }
        }
        (e, o) => res.fail(format!("{row:?} {region:?}: undetected flip: expected {e:?}, restore sought {:?}, run {o:?}", r2.obs.last_seek)),
    }
    res.counters = world.lock().counters;
    res
}

/// A slow-sink stream (sim-design §5.2): the case stream generator with at least one poison
/// record in every eight data positions.
pub fn slow_sink_stream(seed: u64) -> StreamSpec {
    StreamSpec { seed, positions: 1500, slot_count: 500, zipf: false, barrier_gap: 200, poison_per_mille: 160, tick_per_mille: 10 }
}

/// One slow-sink case: `stalls` on the run under `cfg`; the run must return `Ok` and match the
/// baseline's bytes.
// @spec NC-DST-SIM-FAULT-021
pub fn slow_sink(scen: &Scenario, want: &Outputs, cfg: RunCfg, stalls: &[SlowSink], limit: Option<Duration>) -> CaseResult {
    let mut res = CaseResult::default();
    let world = SimWorld::new();
    world.lock().plan = FaultPlan::default().with_stalls(stalls.iter().copied());
    let r = run_once(&world, scen, cfg, None, limit);
    for v in run_violations(&r, scen) {
        res.fail(format!("{cfg:?} {stalls:?}: {v}"));
    }
    match &r.outcome {
        Outcome::Returned(Ok(_)) => {
            let d = differing(&outputs(&world), want);
            if !d.is_empty() {
                res.fail(format!("{cfg:?} {stalls:?}: {} differ from the baseline", d.join(", ")));
            }
        }
        o => res.fail(format!("{cfg:?} {stalls:?}: the run failed: {o:?}")),
    }
    res.counters = world.lock().counters;
    res
}
