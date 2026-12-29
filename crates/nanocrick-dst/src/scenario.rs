//! Running pipelines over a `SimWorld` and checking what the harness observes (sim-design §3.2,
//! §4.2–§4.3, §5.2, §6.1).
use crate::io::{SimSink, SimSource};
use crate::storage::SimStorage;
use crate::stream::{predicted_epochs, tick_indices};
use crate::world::{Method, OpEntry, RunObs, SimWorld, SinkKind};
use nc_abi::{bytemuck, layout, profile, SavepointHeader, WireRecord};
use nc_core::pipeline::{Operator, Pipeline, RunReport};
use nc_core::savepoint::validate_bytes;
use nc_core::NcError;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Builds a fresh operator chain for each run.
pub type Chain = Arc<dyn Fn() -> Vec<Box<dyn Operator>> + Send + Sync>;

/// The savepoint base of every simulated pipeline.
pub const BASE: &str = "/sim/sp";

/// The two images of the A/B pair.
pub fn image_paths() -> [PathBuf; 2] {
    [PathBuf::from(format!("{BASE}.a")), PathBuf::from(format!("{BASE}.b"))]
}

/// A stage partition of the three-operator chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Partition {
    /// `3`: one stage (holding the whole chain, whatever its length).
    P3,
    /// `2,1`: two stages.
    P21,
    /// `1,1,1`: three stages.
    P111,
}

impl Partition {
    /// All three.
    pub const ALL: [Partition; 3] = [Partition::P3, Partition::P21, Partition::P111];
    /// The stage sizes.
    pub fn sizes(self) -> &'static [usize] {
        match self {
            Partition::P3 => &[3],
            Partition::P21 => &[2, 1],
            Partition::P111 => &[1, 1, 1],
        }
    }
    /// `S`, the stage count.
    pub fn stages(self) -> u64 {
        self.sizes().len() as u64
    }
}

/// The settings of one pipeline run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunCfg {
    /// The stage partition.
    pub partition: Partition,
    /// `batch_size`.
    pub batch: usize,
    /// `ring_capacity`.
    pub ring: usize,
    /// Ownership verification.
    pub verify: bool,
    /// A no-op tick handler is registered.
    pub tick: bool,
}

/// The baseline run's settings (sim-design §6.1): partition `3`, batch size `4096`, ring capacity
/// `1024`, ownership verification off, no tick handler.
pub const BASELINE: RunCfg = RunCfg { partition: Partition::P3, batch: 4096, ring: 1024, verify: false, tick: false };

/// A stream with its slot count and chain.
#[derive(Clone)]
pub struct Scenario {
    /// The ingress records.
    pub stream: Arc<[WireRecord]>,
    /// The pipeline's slot count.
    pub slot_count: u64,
    /// The operator chain.
    pub chain: Chain,
    /// Valid TICK ids → ingress index.
    pub ticks: Arc<HashMap<u64, u64>>,
}

impl Scenario {
    /// A scenario over `stream`.
    pub fn new(stream: Vec<WireRecord>, slot_count: u64, chain: Chain) -> Scenario {
        let ticks = Arc::new(tick_indices(&stream, slot_count));
        Scenario { stream: stream.into(), slot_count, chain, ticks }
    }
}

/// How a run ended.
#[derive(Debug)]
pub enum Outcome {
    /// `Pipeline::run` returned.
    Returned(Result<RunReport, NcError>),
    /// The run panicked.
    Panicked(String),
    /// The run had not returned after the time limit.
    Hang,
}

/// One run: how it ended, whether the world was crashed at its end, and what was observed.
#[derive(Debug)]
pub struct RunResult {
    /// How it ended.
    pub outcome: Outcome,
    /// The world was crashed when it ended.
    pub crashed: bool,
    /// The run's observations.
    pub obs: RunObs,
    /// The settings it ran with.
    pub cfg: RunCfg,
    /// The epochs it was predicted to commit.
    pub epochs: Vec<u64>,
}

/// Wall time after which a run is a `hang` (sim-design §3.1).
pub const HANG_LIMIT: Duration = Duration::from_secs(120);

/// The image among `B.a` and `B.b` that `validate_bytes` accepts with the greatest `epoch_id`,
/// with its header (sim-design §6.1).
// @spec NC-DST-SIM-FAULT-008
pub fn export(world: &SimWorld) -> Option<(Vec<u8>, SavepointHeader)> {
    image_paths()
        .iter()
        .filter_map(|p| world.file(p))
        .filter_map(|b| validate_bytes(&b).ok().map(|h| (b, h)))
        .max_by_key(|(_, h)| h.epoch_id)
}

/// The pipeline of `cfg` over `world` and `scen`.
pub fn pipeline(world: &SimWorld, scen: &Scenario, cfg: RunCfg, stop_at: Option<u64>) -> Result<Pipeline, NcError> {
    let ops = (scen.chain)();
    let sizes = match cfg.partition {
        Partition::P3 => vec![ops.len()],
        p => p.sizes().to_vec(),
    };
    let mut b = Pipeline::builder()
        .source(SimSource::new(world, scen.stream.clone()))
        .sink(SimSink::new(world, SinkKind::Egress))
        .dlq(SimSink::new(world, SinkKind::Dlq))
        .savepoint(BASE)
        .storage(SimStorage::new(world))
        .operators(ops)
        .partition(&sizes)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(scen.slot_count)
        .batch_size(cfg.batch)
        .ring_capacity(cfg.ring)
        .verify_ownership(cfg.verify);
    if cfg.tick {
        let w = world.clone();
        b = b.tick_handler(move |tick_id: u64, _ts: u64, _state: &nc_core::state::StateTable| {
            let t = w.clock();
            w.lock().run.tick_calls.push((t, tick_id));
        });
    }
    if let Some(e) = stop_at {
        b = b.stop_at_epoch(e);
    }
    b.build()
}

/// Runs one pipeline over `world`: predicts the epochs it commits, starts the run's operation
/// log, runs the pipeline on its own thread and waits for it at most `limit` (`None`: no limit,
/// on the calling thread), and returns what happened.
// @spec NC-DST-SIM-RUN-008
pub fn run_once(world: &SimWorld, scen: &Scenario, cfg: RunCfg, stop_at: Option<u64>, limit: Option<Duration>) -> RunResult {
    let (start, restored_epoch) = export(world).map_or((0, 0), |(_, h)| (h.ingress_record_offset, h.epoch_id));
    let epochs = predicted_epochs(&scen.stream, scen.slot_count, start, restored_epoch, stop_at);
    world.begin_run(epochs.clone(), scen.slot_count);
    let outcome = match pipeline(world, scen, cfg, stop_at) {
        Err(e) => Outcome::Returned(Err(e)),
        Ok(p) => match limit {
            None => match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| p.run())) {
                Ok(r) => Outcome::Returned(r),
                Err(e) => Outcome::Panicked(panic_text(&e)),
            },
            Some(limit) => {
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| p.run()));
                    let _ = tx.send(r.map_err(|e| panic_text(&e)));
                });
                match rx.recv_timeout(limit) {
                    Ok(Ok(r)) => Outcome::Returned(r),
                    Ok(Err(m)) => Outcome::Panicked(m),
                    Err(_) => Outcome::Hang,
                }
            }
        },
    };
    let crashed = world.crashed();
    RunResult { outcome, crashed, obs: world.take_run(), cfg, epochs }
}

fn panic_text(e: &Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_else(|| "panic".into())
}

/// The bytes of a record vector.
pub fn bytes_of(recs: &[WireRecord]) -> Vec<u8> {
    bytemuck::cast_slice(recs).to_vec()
}

/// A world's egress bytes, DLQ bytes and export bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outputs {
    /// Egress bytes.
    pub egress: Vec<u8>,
    /// DLQ bytes.
    pub dlq: Vec<u8>,
    /// Export bytes (empty when no image is valid).
    pub export: Vec<u8>,
}

/// The outputs of `world`.
pub fn outputs(world: &SimWorld) -> Outputs {
    let (egress, dlq) = {
        let w = world.lock();
        (bytes_of(&w.egress), bytes_of(&w.dlq))
    };
    Outputs { egress, dlq, export: export(world).map(|(b, _)| b).unwrap_or_default() }
}

/// Which outputs differ.
pub fn differing(a: &Outputs, b: &Outputs) -> Vec<&'static str> {
    let mut v = Vec::new();
    if a.egress != b.egress {
        v.push("egress");
    }
    if a.dlq != b.dlq {
        v.push("dlq");
    }
    if a.export != b.export {
        v.push("export");
    }
    v
}

/// The baseline of a scenario (sim-design §6.1): a fresh world and [`BASELINE`], run to the end
/// of the stream. Returns the world and the run.
// @spec NC-DST-SIM-FAULT-026
pub fn baseline(scen: &Scenario, limit: Option<Duration>) -> Result<(SimWorld, RunResult), String> {
    let world = SimWorld::new();
    let r = run_once(&world, scen, BASELINE, None, limit);
    match &r.outcome {
        Outcome::Returned(Ok(_)) => Ok((world, r)),
        o => Err(format!("baseline run failed: {o:?}")),
    }
}

fn is_image(p: &Path) -> bool {
    image_paths().iter().any(|i| i == p)
}

fn is_savepoint_file(p: &Path) -> bool {
    p.to_string_lossy().starts_with(BASE) && p != Path::new(BASE)
}

/// The in-place commits of one run's log that came without a completed commit to the other image
/// just before them (sim-design §4.3). A commit begins at its first `write_at` or `set_len` and need
/// not have been completed to be judged.
fn unfounded_in_place(log: &[OpEntry]) -> Vec<String> {
    let mut bad = Vec::new();
    // The image the last commit was to, and whether that commit completed.
    let mut last: Option<(PathBuf, bool)> = None;
    // The image of the in-place commit whose header is still to come.
    let mut writing: Option<PathBuf> = None;
    // The image whose installing call was made and whose closing sync is still to come.
    let (mut renamed, mut headed): (Option<PathBuf>, Option<PathBuf>) = (None, None);
    let image_of_tmp = |p: &Path| image_paths().into_iter().find(|i| p == Path::new(&format!("{}.tmp", i.display())));
    for op in log {
        match &op.method {
            Method::WriteAt | Method::SetLen if is_image(&op.path) => {
                if writing.as_ref() != Some(&op.path) {
                    if !last.as_ref().is_some_and(|(file, completed)| *completed && *file != op.path) {
                        let before = last.as_ref().map_or("no commit".into(), |(f, done)| format!("{} commit to {}", if *done { "a completed" } else { "an incomplete" }, f.display()));
                        bad.push(format!("in-place commit of {}: {before} came before it in the run, not a completed one to the other image", op.path.display()));
                    }
                    (last, writing, renamed, headed) = (Some((op.path.clone(), false)), Some(op.path.clone()), None, None);
                }
                if op.method == Method::WriteAt && op.offset == 0 && op.length == 4096 {
                    headed = writing.take();
                }
            }
            Method::WriteAt | Method::SetLen => {
                if let Some(image) = image_of_tmp(&op.path) {
                    (last, writing, renamed, headed) = (Some((image, false)), None, None, None);
                }
            }
            Method::Rename(to) if image_of_tmp(&op.path).as_ref() == Some(to) => {
                (last, writing, renamed, headed) = (Some((to.clone(), false)), None, Some(to.clone()), None);
            }
            Method::SyncData if headed.as_ref() == Some(&op.path) => last = headed.take().map(|f| (f, true)),
            Method::SyncDir if renamed.as_ref().is_some_and(|f| f.parent() == Some(&*op.path)) => last = renamed.take().map(|f| (f, true)),
            _ => {}
        }
    }
    bad
}

/// The commit-order checks over one run's log (sim-design §4.3): the order of syncs in every commit
/// the run completed, and before every commit in place a completed one to the other image; returns
/// the violations.
// @spec NC-DST-SIM-STOR-011, NC-DST-SIM-STOR-012, NC-DST-SIM-STOR-078
pub fn order_violations(log: &[OpEntry]) -> Vec<String> {
    let mut bad = Vec::new();
    let tmp_of = |p: &Path| PathBuf::from(format!("{}.tmp", p.display()));
    // Creation commits: each rename(X.tmp, X).
    let mut prev_rename = 0;
    for (k, op) in log.iter().enumerate() {
        let Method::Rename(to) = &op.method else { continue };
        if op.path != tmp_of(to) {
            continue;
        }
        let from = &op.path;
        let window = &log[prev_rename..k];
        prev_rename = k + 1;
        let writes: Vec<usize> = window.iter().enumerate().filter(|(_, o)| o.method == Method::WriteAt && &o.path == from).map(|(i, _)| i).collect();
        let Some(&last) = writes.last() else {
            bad.push(format!("creation commit of {}: no write_at to {} before the rename", to.display(), from.display()));
            continue;
        };
        if !window[last + 1..].iter().any(|o| o.method == Method::SyncData && &o.path == from) {
            bad.push(format!("creation commit of {}: no sync_data of {} after its last write and before the rename", to.display(), from.display()));
        }
        let dir = to.parent().unwrap_or(Path::new("")).to_path_buf();
        let next_write = log[k + 1..].iter().position(|o| o.method == Method::WriteAt && is_savepoint_file(&o.path)).map_or(log.len(), |j| k + 1 + j);
        // A commit the run crashed within ends the log without its sync_dir: not completed.
        let synced = log[k + 1..next_write].iter().any(|o| o.method == Method::SyncDir && o.path == dir);
        if !synced && next_write < log.len() {
            bad.push(format!("creation commit of {}: no sync_dir({}) after the rename and before the next savepoint write", to.display(), dir.display()));
        }
    }
    // In-place commits: each 4096-byte write_at at offset 0 to B.a or B.b (the header write).
    let mut commit_start = 0;
    for (k, op) in log.iter().enumerate() {
        if !(op.method == Method::WriteAt && op.offset == 0 && op.length == 4096 && is_image(&op.path)) {
            continue;
        }
        let file = &op.path;
        let window = &log[commit_start..k];
        let others: Vec<usize> = window.iter().enumerate().filter(|(_, o)| &o.path == file && matches!(o.method, Method::WriteAt | Method::SetLen)).map(|(i, _)| i).collect();
        if let Some(&last) = others.last() {
            if !window[last + 1..].iter().any(|o| o.method == Method::SyncData && &o.path == file) {
                bad.push(format!("in-place commit of {}: no sync_data after its last data write and before the header write", file.display()));
            }
        }
        let next_commit = log[k + 1..].iter().position(|o| matches!(o.method, Method::WriteAt | Method::SetLen) && is_savepoint_file(&o.path)).map_or(log.len(), |j| k + 1 + j);
        let synced = log[k + 1..next_commit].iter().any(|o| o.method == Method::SyncData && &o.path == file);
        if !synced && next_commit < log.len() {
            bad.push(format!("in-place commit of {}: no sync_data after the header write and before the next commit's first write", file.display()));
        }
        commit_start = k + 1;
    }
    bad.extend(unfounded_in_place(log));
    bad
}

/// The drain checks of one run (sim-design §3.2), the stall bound (§5.2) and the order checks;
/// returns the violations.
// @spec NC-DST-SIM-RUN-010, NC-DST-SIM-RUN-011, NC-DST-SIM-FAULT-020
pub fn run_violations(r: &RunResult, scen: &Scenario) -> Vec<String> {
    let mut bad = order_violations(&r.obs.log);
    let b = r.cfg.batch as u64;
    for h in &r.obs.header_writes {
        if h.t.saturating_sub(h.ingress_record_offset) >= b {
            bad.push(format!("header write of epoch {} at ingress clock {}: ingress_record_offset {}, batch size {b}", h.epoch_id, h.t, h.ingress_record_offset));
        }
    }
    for &(t, id) in &r.obs.tick_calls {
        match scen.ticks.get(&id) {
            None => bad.push(format!("tick handler called with unknown tick id {id}")),
            Some(&i) if t.saturating_sub(i + 1) >= b => bad.push(format!("tick {id} at index {i}: handler called at ingress clock {t}, batch size {b}")),
            Some(_) => {}
        }
    }
    let s = r.cfg.partition.stages();
    let bound = (s - 1) * r.cfg.ring as u64 + s * b;
    for st in &r.obs.stalls {
        if st.t1 - st.t0 > bound {
            bad.push(format!("stall {:?}: the ingress clock advanced {} records, bound {bound}", st.fault, st.t1 - st.t0));
        }
    }
    bad
}

/// The log without indices, for comparing two runs' operation sequences.
pub fn log_shape(log: &[OpEntry]) -> Vec<(Method, PathBuf, u64, u64)> {
    log.iter().map(|o| (o.method.clone(), o.path.clone(), o.offset, o.length)).collect()
}
