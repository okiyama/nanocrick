//! The run driver: pipeline wiring (petri-design §5.1) and headless runs (§7.3).
use crate::bitmap::SeedHints;
use crate::colour::picture_into;
use crate::command::PetriCommand;
use crate::consts::Params;
use crate::controls::Controls;
use crate::frames::{Publisher, DEFAULT_FRAME_QUEUE};
use crate::png::{write_png, Pixels};
use crate::rules::{HandlerOut, PetriRules, Probe, RulesOpts};
use crate::slots::{kind, LAYOUT_PETRI_COMMAND, PROFILE_CELL};
use crate::source::{PacingClock, PetriSource, SourceOpts, SourceStats};
use nanocrick::prelude::*;
use nanocrick::{savepoint, SavepointHeader};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

/// The six run files (petri-design §5.4).
pub const RUN_FILES: [&str; 6] = ["petri.a", "petri.b", "ingress.bin", "egress.bin", "dlq.bin", "manifest"];

/// A run directory, its run constants, and the process's controls and seed-hint buffer.
pub struct Zoo {
    pub dir: PathBuf,
    pub params: Params,
    pub controls: Controls,
    pub hints: Arc<SeedHints>,
}

/// Options of one run of the pipeline.
pub struct RunOpts {
    /// Headless `--ticks T`; `None` runs until another stop condition.
    pub ticks: Option<u64>,
    /// `stop_at_epoch(k)` on the pipeline.
    pub stop_at_epoch: Option<u64>,
    /// Headless `--png PATH`: the picture of the final-tick copy, written after `run` returns `Ok`.
    pub png: Option<PathBuf>,
    /// `--timelapse-every N` (`0` off); headless, the handler writes the PNGs.
    pub timelapse_every: u64,
    /// `--frame-queue Q` (windowed).
    pub frame_queue: usize,
    /// Windowed pacing of generated frames.
    pub paced: bool,
    /// The source's pacing clock (tests); the monotonic clock when `None`.
    pub clock: Option<Box<dyn PacingClock>>,
    /// A probe for the handler (tests).
    pub probe: Option<Probe>,
}

impl Default for RunOpts {
    fn default() -> Self {
        RunOpts { ticks: None, stop_at_epoch: None, png: None, timelapse_every: 0, frame_queue: DEFAULT_FRAME_QUEUE, paced: false, clock: None, probe: None }
    }
}

/// The values of the headless JSON line (§7.3).
#[derive(Clone, Debug)]
pub struct HeadlessReport {
    pub w: u32,
    pub h: u32,
    pub slot_count: u64,
    pub ticks: u64,
    pub last_epoch: u64,
    pub state_root: [u8; 32],
    pub live: u64,
    pub remains: u64,
    pub spawns: u64,
    pub tick_p50: u64,
    pub tick_p99: u64,
    pub tick_max: u64,
    pub wall_ns: u64,
    pub stop: StopReason,
    /// The PNGs the handler wrote (timelapse and `P`).
    pub pngs: Vec<PathBuf>,
}

impl HeadlessReport {
    /// The JSON line.
    // @spec NC-ZOO-PETRI-CLI-010
    pub fn json(&self) -> String {
        let root: String = self.state_root.iter().map(|b| format!("{b:02x}")).collect();
        format!(
            "{{\"w\":{},\"h\":{},\"slot_count\":{},\"ticks\":{},\"last_epoch\":{},\"state_root\":\"{}\",\"live\":{},\"remains\":{},\"spawns\":{},\"tick_ns\":{{\"p50\":{},\"p99\":{},\"max\":{}}},\"wall_ns\":{}}}",
            self.w, self.h, self.slot_count, self.ticks, self.last_epoch, root, self.live, self.remains, self.spawns, self.tick_p50, self.tick_p99, self.tick_max, self.wall_ns
        )
    }
}

/// A pipeline, ready to run, with the handles on what it measures.
pub struct Built {
    pub pipeline: Pipeline,
    pub stats: Arc<SourceStats>,
    pub out: Arc<HandlerOut>,
}

impl Zoo {
    /// A zoo over `dir` with `params`; writes nothing.
    pub fn new(dir: &Path, params: Params) -> Zoo {
        Zoo { dir: dir.to_path_buf(), params, controls: Controls::new(params), hints: Arc::new(SeedHints::new()) }
    }
    /// Writes `<dir>/manifest` for the run constants (creating the directory).
    // @spec NC-ZOO-PETRI-CLI-004
    pub fn write_manifest(&self) -> Result<(), NcError> {
        let io = |e| NcError::io(self.dir.display(), e);
        std::fs::create_dir_all(&self.dir).map_err(io)?;
        let tmp = self.dir.join("manifest.tmp");
        {
            let mut f = std::fs::File::create(&tmp).map_err(io)?;
            f.write_all(self.params.manifest_text().as_bytes()).map_err(io)?;
            f.sync_data().map_err(io)?;
        }
        std::fs::rename(&tmp, self.dir.join("manifest")).map_err(io)?;
        std::fs::File::open(&self.dir).and_then(|d| d.sync_all()).map_err(io)
    }

    /// The simulation pipeline (§5.1). `frames` is the publisher when an observer exists.
    // @spec NC-ZOO-PETRI-SIM-003
    pub fn pipeline(&self, src: SourceOpts, rules: RulesOpts, frames: Option<Publisher>, stop_at_epoch: Option<u64>, probe: Option<Probe>, clock: Option<Box<dyn PacingClock>>) -> Result<Built, NcError> {
        let p = &self.params;
        let sc = p.slot_count();
        let mut source = PetriSource::open(&self.dir.join("ingress.bin"), p, self.controls.clone(), self.hints.clone(), src)?;
        if let Some(c) = clock {
            source = source.with_clock(c);
        }
        let stats = source.stats();
        let mut handler = PetriRules::new(p, self.hints.clone(), frames, rules);
        if let Some(f) = probe {
            handler = handler.with_probe(f);
        }
        let out = handler.out();
        let mut b = Pipeline::builder()
            .layout(LAYOUT_PETRI_COMMAND)
            .profile(PROFILE_CELL)
            .slot_count(sc)
            .operators(vec![Box::new(PetriCommand::new(p.cells(), p.spawn_energy))])
            .partition(&[1])
            .tick_handler(handler)
            .source(source)
            .sink(FileSink::open(&self.dir.join("egress.bin"))?)
            .dlq(FileSink::open(&self.dir.join("dlq.bin"))?)
            .savepoint(self.dir.join("petri"));
        if let Some(k) = stop_at_epoch {
            b = b.stop_at_epoch(k);
        }
        Ok(Built { pipeline: b.build()?, stats, out })
    }

    /// The valid file of `petri.a` / `petri.b` with the greater epoch, with its header.
    pub fn restorable(&self) -> Option<(PathBuf, SavepointHeader)> {
        restorable(&self.dir)
    }

    /// A headless run (§7.3): no observer; the handler writes the timelapse and `P` PNGs and
    /// copies the slot region at TICK `T`; after `run` returns `Ok`, the counts, the Merkle root
    /// and the `--png` picture come from that copy. A failed run writes and reports nothing.
    // @spec NC-ZOO-PETRI-CLI-010, NC-ZOO-PETRI-CLI-019, NC-ZOO-PETRI-CLI-020, NC-ZOO-PETRI-VIEW-015
    pub fn run_headless(&self, mut opts: RunOpts) -> Result<HeadlessReport, NcError> {
        let t0 = Instant::now();
        self.controls.set_finished(false);
        let rules = RulesOpts { final_tick: opts.ticks, timelapse_every: opts.timelapse_every, pictures: Some(self.dir.clone()), controls: Some(self.controls.clone()) };
        let src = SourceOpts { last_tick: opts.ticks, paced: opts.paced };
        let r = self.pipeline(src, rules, None, opts.stop_at_epoch, opts.probe.take(), opts.clock.take()).map(|b| (b.pipeline.run(), b.stats, b.out));
        self.controls.set_finished(true);
        let (rep, stats, out) = r?;
        let rep = rep?;
        let wall_ns = t0.elapsed().as_nanos() as u64;
        if let Some(e) = out.png_errors.lock().unwrap_or_else(|e| e.into_inner()).first() {
            return Err(NcError::io("PNG", std::io::Error::other(e.clone())));
        }
        let copy = out.final_copy.lock().unwrap_or_else(|e| e.into_inner());
        let tick = *out.final_tick.lock().unwrap_or_else(|e| e.into_inner());
        let (ticks, state_root, live, remains) = match tick {
            Some(t) => {
                let cells = self.params.cells() as usize;
                let live = (0..cells).filter(|&i| copy[i * 64] == kind::LIVE).count() as u64;
                let remains = (0..cells).filter(|&i| copy[i * 64] != kind::LIVE && copy[i * 64] != kind::EMPTY).count() as u64;
                (t, savepoint::merkle_root(&copy), live, remains)
            }
            // A run stopped before its final tick (stop_at_epoch): the committed savepoint.
            None => {
                let last = stats.last_tick.load(Ordering::SeqCst);
                (if last == u64::MAX { 0 } else { last }, self.restorable().map_or([0; 32], |(_, h)| h.state_root), 0, 0)
            }
        };
        if let (Some(path), Some(_)) = (&opts.png, tick) {
            let mut pic = vec![0u8; self.params.cells() as usize * 3];
            picture_into(&copy, self.params.w, self.params.h, &mut pic);
            write_png(path, self.params.w, self.params.h, &pic, Pixels::Rgb).map_err(|e| NcError::io(path.display(), e))?;
        }
        let mut intervals = std::mem::take(&mut *stats.tick_intervals_ns.lock().unwrap_or_else(|e| e.into_inner()));
        intervals.sort_unstable();
        let pct = |q: usize| if intervals.is_empty() { 0 } else { intervals[(intervals.len() * q).div_ceil(100).max(1) - 1] };
        let pngs = out.pngs.lock().unwrap_or_else(|e| e.into_inner()).clone();
        Ok(HeadlessReport {
            w: self.params.w,
            h: self.params.h,
            slot_count: self.params.slot_count(),
            ticks,
            last_epoch: if rep.epochs_committed > 0 { rep.last_epoch } else { 0 },
            state_root,
            live,
            remains,
            spawns: out.spawns.load(Ordering::Relaxed),
            tick_p50: pct(50),
            tick_p99: pct(99),
            tick_max: intervals.last().copied().unwrap_or(0),
            wall_ns,
            stop: rep.stop,
            pngs,
        })
    }

    /// A windowed run (§7.2): paced, the renderer's `frames` publisher wired into the handler;
    /// returns when the source ends (after a quit). The window thread is the observer.
    pub fn run_windowed(&self, frames: Publisher) -> Result<RunReport, NcError> {
        self.controls.set_finished(false);
        let r = self.pipeline(SourceOpts { last_tick: None, paced: true }, RulesOpts::default(), Some(frames), None, None, None).and_then(|b| b.pipeline.run());
        self.controls.set_finished(true);
        r
    }
}

/// The valid file of `<dir>/petri.a` and `<dir>/petri.b` with the greater `epoch_id`, by
/// `savepoint::verify`, with its header.
pub fn restorable(dir: &Path) -> Option<(PathBuf, SavepointHeader)> {
    ["petri.a", "petri.b"].iter().filter_map(|f| savepoint::verify(&dir.join(f)).ok().map(|h| (dir.join(f), h))).max_by_key(|(_, h)| h.epoch_id)
}

impl std::fmt::Debug for Zoo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Zoo").field("dir", &self.dir).field("params", &self.params).finish_non_exhaustive()
    }
}
