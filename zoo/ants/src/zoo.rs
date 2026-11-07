//! The run driver: pipeline wiring, headless runs and the hot-swap (ants-design §5.1, §8, §9.3).
use crate::consts::{Params, RuleSet};
use crate::controls::Controls;
use crate::dvr::DvrRing;
use crate::frames::Frames;
use crate::command::AntsCommand;
use crate::rules::{AntRules, Probe};
use crate::slots::{LAYOUT_ANT_COMMAND, PROFILE_ANT};
use crate::source::{last_logged_tick, AntSource, SourceOpts, SourceStats};
use nanocrick::prelude::*;
use nanocrick::{savepoint, SavepointHeader};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// The six run files (ants-design §5.4).
pub const RUN_FILES: [&str; 6] = ["ants.a", "ants.b", "ingress.bin", "egress.bin", "dlq.bin", "manifest"];

/// A run directory, its parameters and the process-wide DVR ring, frame buffer and controls.
pub struct Zoo {
    pub dir: PathBuf,
    pub params: Params,
    pub controls: Controls,
}

/// A hook called between the two pipelines of a hot-swap (tests).
pub type BetweenRuns = Box<dyn FnOnce(&Zoo) + Send>;

/// Options of a headless run.
#[derive(Default)]
pub struct HeadlessOpts {
    /// `--ticks T`; `None` runs until another stop condition.
    pub ticks: Option<u64>,
    /// `--swap-at E`.
    pub swap_at: Option<u64>,
    /// `stop_at_epoch(k)` on every pipeline of the run.
    pub stop_at_epoch: Option<u64>,
    /// Called after the first pipeline returns for a hot-swap, before the manifest is rewritten.
    pub between_runs: Option<BetweenRuns>,
    /// A probe for the first pipeline's handler.
    pub probe: Option<Probe>,
    /// A probe for the handler of the pipeline built by the hot-swap.
    pub probe_after_swap: Option<Probe>,
}

/// The headless JSON line's values (ants-design §9.3).
#[derive(Clone, Debug)]
pub struct HeadlessReport {
    pub ants: u32,
    pub slot_count: u64,
    pub rules: RuleSet,
    pub ticks: u64,
    pub last_epoch: u64,
    pub state_root: [u8; 32],
    pub tick_p50: u64,
    pub tick_p99: u64,
    pub tick_max: u64,
    pub wall_ns: u64,
    pub swap_resume_ns: Option<u64>,
    pub stop: StopReason,
}

impl HeadlessReport {
    /// The JSON line.
    // @spec NC-ZOO-ANTS-CLI-005, NC-ZOO-ANTS-SWAP-006
    pub fn json(&self) -> String {
        let root: String = self.state_root.iter().map(|b| format!("{b:02x}")).collect();
        let mut s = format!(
            "{{\"ants\":{},\"slot_count\":{},\"rules\":\"{}\",\"ticks\":{},\"last_epoch\":{},\"state_root\":\"{}\",\"tick_ns\":{{\"p50\":{},\"p99\":{},\"max\":{}}},\"wall_ns\":{}",
            self.ants,
            self.slot_count,
            self.rules.name(),
            self.ticks,
            self.last_epoch,
            root,
            self.tick_p50,
            self.tick_p99,
            self.tick_max,
            self.wall_ns
        );
        if let Some(r) = self.swap_resume_ns {
            s.push_str(&format!(",\"swap_resume_ns\":{r}"));
        }
        s.push('}');
        s
    }
}

impl Zoo {
    /// A zoo over `dir` with `params` and a DVR ring of `dvr_depth` entries; writes nothing.
    pub fn new(dir: &Path, params: Params, dvr_depth: usize) -> Zoo {
        let bytes = params.slot_count() as usize * 64;
        let dvr = Arc::new(Mutex::new(DvrRing::new(dvr_depth, bytes)));
        let frames = Arc::new(Frames::new(bytes));
        let controls = Controls::new(params, dvr, frames);
        Zoo { dir: dir.to_path_buf(), params, controls }
    }
    /// Writes `<dir>/manifest` for `params` (creating the directory).
    pub fn write_manifest(&self, params: &Params) -> Result<(), NcError> {
        let io = |e| NcError::io(self.dir.display(), e);
        std::fs::create_dir_all(&self.dir).map_err(io)?;
        let tmp = self.dir.join("manifest.tmp");
        {
            let mut f = std::fs::File::create(&tmp).map_err(io)?;
            f.write_all(params.manifest_text().as_bytes()).map_err(io)?;
            f.sync_data().map_err(io)?;
        }
        std::fs::rename(&tmp, self.dir.join("manifest")).map_err(io)?;
        std::fs::File::open(&self.dir).and_then(|d| d.sync_all()).map_err(io)
    }
    /// The simulation pipeline (ants-design §5.1) with the `rules` handler.
    // @spec NC-ZOO-ANTS-SIM-002
    pub fn pipeline(&self, rules: RuleSet, opts: SourceOpts, stop_at_epoch: Option<u64>, probe: Option<Probe>) -> Result<(Pipeline, Arc<SourceStats>), NcError> {
        let p = &self.params;
        let sc = p.slot_count();
        let consts = p.consts();
        let source = AntSource::open(&self.dir.join("ingress.bin"), p, self.controls.clone(), opts)?;
        let stats = source.stats();
        let mut handler = AntRules::new(rules, consts, sc, u64::from(p.checkpoint_every), self.controls.dvr().clone(), self.controls.frames().clone());
        if let Some(f) = probe {
            handler = handler.with_probe(f);
        }
        let mut b = Pipeline::builder()
            .layout(LAYOUT_ANT_COMMAND)
            .profile(PROFILE_ANT)
            .slot_count(sc)
            .operators(vec![Box::new(AntsCommand::new(consts))])
            .partition(&[1])
            .tick_handler(handler)
            .source(source)
            .sink(FileSink::open(&self.dir.join("egress.bin"))?)
            .dlq(FileSink::open(&self.dir.join("dlq.bin"))?)
            .savepoint(self.dir.join("ants"));
        if let Some(k) = stop_at_epoch {
            b = b.stop_at_epoch(k);
        }
        Ok((b.build()?, stats))
    }

    /// The highest epoch among `ants.a` and `ants.b` that `savepoint::verify` accepts, with its
    /// header (`None` when neither verifies).
    pub fn restorable(&self) -> Option<SavepointHeader> {
        ["ants.a", "ants.b"].iter().filter_map(|f| savepoint::verify(&self.dir.join(f)).ok()).max_by_key(|h| h.epoch_id)
    }
    /// A headless run (ants-design §9.3), with the hot-swap of §8 at `swap_at`.
    // @spec NC-ZOO-ANTS-SWAP-002, NC-ZOO-ANTS-SWAP-003, NC-ZOO-ANTS-SWAP-006, NC-ZOO-ANTS-SWAP-007, NC-ZOO-ANTS-CLI-005, NC-ZOO-ANTS-SIM-025, NC-ZOO-ANTS-SIM-026, NC-ZOO-ANTS-DVR-006, NC-ZOO-ANTS-SWAP-005
    pub fn run_headless(&self, opts: HeadlessOpts) -> Result<HeadlessReport, NcError> {
        let t0 = Instant::now();
        self.controls.set_finished(false);
        let r = self.run_inner(opts, t0, false);
        self.controls.set_finished(true);
        r
    }

    /// The run loop shared by headless and windowed mode: the first pipeline, then, when its
    /// input ended for a hot-swap, the `berserker` pipeline (ants-design §8).
    pub(crate) fn run_inner(&self, mut opts: HeadlessOpts, t0: Instant, paced: bool) -> Result<HeadlessReport, NcError> {
        let rules = self.controls.rules();
        let swap_at = if rules == RuleSet::Basic { opts.swap_at } else { None };
        let src = SourceOpts { last_tick: opts.ticks, end_after_epoch: swap_at, paced, swap_started: None };
        let (p, stats) = self.pipeline(rules, src, opts.stop_at_epoch, opts.probe.take())?;
        let mut rep = p.run()?;
        let returned = Instant::now();
        let mut intervals = std::mem::take(&mut *stats.tick_intervals_ns.lock().unwrap_or_else(|e| e.into_inner()));
        let mut final_rules = rules;
        let mut swap_resume_ns = None;
        if rules == RuleSet::Basic && rep.stop == StopReason::EndOfInput && stats.ended_for_swap.load(Ordering::SeqCst) {
            // 1. The barrier committed epoch E and the pipeline stopped; 2. the manifest; 3. the
            // berserker pipeline over the same files, restoring E with no migration. Its first
            // tick reads zero slack, which every spawn wrote and nothing under basic changed.
            // @spec NC-ZOO-ANTS-SWAP-004
            if let Some(f) = opts.between_runs.take() {
                f(self);
            }
            self.write_manifest(&Params { rules: RuleSet::Berserker, ..self.params })?;
            self.controls.set_rules(RuleSet::Berserker);
            final_rules = RuleSet::Berserker;
            let src = SourceOpts { last_tick: opts.ticks, end_after_epoch: None, paced, swap_started: Some(returned) };
            let (p2, stats2) = self.pipeline(RuleSet::Berserker, src, opts.stop_at_epoch, opts.probe_after_swap.take())?;
            rep = p2.run()?;
            intervals.extend(std::mem::take(&mut *stats2.tick_intervals_ns.lock().unwrap_or_else(|e| e.into_inner())));
            swap_resume_ns = *stats2.swap_resume_ns.lock().unwrap_or_else(|e| e.into_inner());
        }
        intervals.sort_unstable();
        let pct = |q: usize| if intervals.is_empty() { 0 } else { intervals[(intervals.len() * q).div_ceil(100).max(1) - 1] };
        let (ticks, state_root) = match self.controls.frames().with_newest(|t, b| (t, savepoint::merkle_root(b))) {
            Some(x) => x,
            None => {
                let t = last_logged_tick(&self.dir.join("ingress.bin"))?.unwrap_or(0);
                (t, self.restorable().map_or([0; 32], |h| h.state_root))
            }
        };
        Ok(HeadlessReport {
            ants: self.params.ants,
            slot_count: self.params.slot_count(),
            rules: final_rules,
            ticks,
            last_epoch: rep.last_epoch,
            state_root,
            tick_p50: pct(50),
            tick_p99: pct(99),
            tick_max: intervals.last().copied().unwrap_or(0),
            wall_ns: t0.elapsed().as_nanos() as u64,
            swap_resume_ns,
            stop: rep.stop,
        })
    }
}
