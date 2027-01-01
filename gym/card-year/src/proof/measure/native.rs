// lane: proof-measure
//! The real runs of `card-year measure`, and `card-year timed-life`, the internal command that is the recovering
//! process of P4 (`proof-design.md` §12.3).

use super::bench::{Bench, Clocks, Sample, StreamFacts, Timed};
use super::gate::{parse_loadavg, Machine};
use super::platform::{children_ticks, Platform};
use super::samples::*;
use super::seams::{clock_cost_ps, clock_step_ns, run_without_files, Clock, Pull, TimedSource};
use crate::proof::args::MeasuredWorld;
use crate::proof::digest::digest;
use crate::proof::fixtures::{fixture, Fixture, hash_of_hex, make, read};
use crate::proof::image::{export_bytes, newest, Image};
use crate::proof::life::LifeArgs;
use crate::proof::plan::KillIndex;
use crate::proof::probe::{monotonic_adjusted_ns, monotonic_raw_ns, Probe, ProbeOptions, ProbeSink, ProbeSource, ProbeStorage, ProbeTick, Timing};
use crate::proof::rundir::{link_stream, lock_command, CommandLock, EPOCHS};
use crate::proof::{evidence, ProofError};
use crate::run::files::{DLQ, EGRESS, IMAGE_A, IMAGE_B, INGRESS, MANIFEST};
use crate::run::{start, Expected, Options, Topology, Verdict, Wrappers};
use crate::settle::Settlement;
use crate::wire::record;
use crate::world::{Manifest, WorldParams};
use nanocrick::savepoint::FsStorage;
use nanocrick::{FileSink, FileSource, NcError, WireRecord};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex, PoisonError};

// ---- the process that recovers ----

/// What the recovering process is told, as arguments of `card-year timed-life`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimedLifeArgs {
    /// The killed run directory.
    pub dir: PathBuf,
    /// The record of the kill, at which a pull has to start.
    pub split_at: u64,
    /// Where to write [`Recovery::to_text`].
    pub report: PathBuf,
}

impl TimedLifeArgs {
    /// The arguments, `timed-life` first.
    pub fn to_args(&self) -> Vec<String> {
        let path = |p: &Path| p.display().to_string();
        ["timed-life", "--dir", &path(&self.dir), "--split-at", &self.split_at.to_string(), "--report", &path(&self.report)]
            .map(str::to_owned)
            .to_vec()
    }
    /// Reads the arguments after `timed-life`, in the order [`TimedLifeArgs::to_args`] gives them.
    pub fn parse(args: &[String]) -> Result<TimedLifeArgs, ProofError> {
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        if let ["--dir", dir, "--split-at", split_at, "--report", report] = words[..] {
            if let Ok(split_at) = split_at.parse() {
                return Ok(TimedLifeArgs { dir: dir.into(), split_at, report: report.into() });
            }
        }
        Err(ProofError::usage(format!("timed-life takes --dir DIR --split-at N --report FILE, not {words:?}")))
    }
}

/// The probe, with a source around its own that notes the pulls and ends one at the record of the kill.
struct Recovering {
    probe: Probe,
    split_at: u64,
    log: Arc<Mutex<Vec<Pull>>>,
}

impl Wrappers for Recovering {
    type Source = TimedSource<ProbeSource>;
    type Egress = ProbeSink;
    type Dlq = ProbeSink;
    type Storage = ProbeStorage;
    type Tick = ProbeTick;
    fn source(&mut self, inner: FileSource) -> Result<Self::Source, NcError> {
        let inner = self.probe.source(inner)?;
        Ok(TimedSource { inner, split_at: Some(self.split_at), at: 0, clock: raw_clock(), log: self.log.clone() })
    }
    fn egress(&mut self, inner: FileSink) -> Result<ProbeSink, NcError> {
        self.probe.egress(inner)
    }
    fn dlq(&mut self, inner: FileSink) -> Result<ProbeSink, NcError> {
        self.probe.dlq(inner)
    }
    fn storage(&mut self, inner: FsStorage) -> Result<ProbeStorage, NcError> {
        self.probe.storage(inner)
    }
    fn tick(&mut self, inner: Settlement) -> Result<ProbeTick, NcError> {
        self.probe.tick(inner)
    }
}

/// `card-year timed-life`: recovers the directory, runs to the end of the stream and reports two instants. Returns the
/// exit code.
// @spec NC-GYM-CARD-PROOF-395
pub fn timed_life(args: &TimedLifeArgs) -> i32 {
    match recover(args) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{e}");
            e.exit
        }
    }
}

fn recover(args: &TimedLifeArgs) -> Result<(), ProofError> {
    let manifest = Manifest::read(&args.dir.join(MANIFEST))?;
    let probe = Probe::new(&args.dir, &manifest, ProbeOptions::default())?;
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut wrappers = Recovering { probe, split_at: args.split_at, log: log.clone() };
    let outcome = start(&args.dir, &Options::default(), &Expected::default(), &mut wrappers)?;
    passed(&outcome.verdict)?;
    let recovery = Recovery::of(&log.lock().unwrap_or_else(PoisonError::into_inner), args.split_at)?;
    std::fs::write(&args.report, recovery.to_text()).map_err(|e| io(&args.report, e))
}

// ---- what a run is judged by ----

/// An error unless a process exited with 0.
pub fn finished(what: &str, output: &Output) -> Result<(), ProofError> {
    if output.status.success() {
        return Ok(());
    }
    Err(ProofError::new(70, format!("{what}: {}: {}", output.status, String::from_utf8_lossy(&output.stderr).trim())))
}

/// The digest in the last line `card-year run` prints.
pub fn printed_digest(stdout: &str) -> Option<[u8; 32]> {
    hash_of_hex(stdout.lines().last()?.strip_prefix("digest ")?.trim_start().as_bytes())
}

fn passed(verdict: &Verdict) -> Result<(), ProofError> {
    match verdict {
        Verdict::Pass => Ok(()),
        Verdict::Fail(checks) => Err(ProofError::new(70, format!("a timed run failed its end checks: {checks:?}"))),
    }
}

/// The digest of the files of a finished run.
fn digest_of(dir: &Path) -> Result<[u8; 32], ProofError> {
    let (_, image) = newest(dir)?.ok_or_else(|| ProofError::new(70, format!("{}: no valid image after the run", dir.display())))?;
    Ok(digest(&read(&dir.join(EGRESS))?, &read(&dir.join(DLQ))?, &export_bytes(&image)))
}

// ---- the bench ----

fn io(path: &Path, e: std::io::Error) -> ProofError {
    ProofError::new(74, format!("{}: {e}", path.display()))
}

// @spec NC-GYM-CARD-PROOF-388
fn raw_clock() -> Clock {
    Arc::new(monotonic_raw_ns)
}

fn records_of(bytes: &[u8]) -> Vec<WireRecord> {
    bytes.chunks_exact(128).map(|r| record::from_bytes(r.try_into().expect("a chunk of 128 bytes"))).collect()
}

fn cpu_ticks() -> Result<(u64, u64), ProofError> {
    let path = Path::new("/proc/self/stat");
    let text = std::fs::read_to_string(path).map_err(|e| io(path, e))?;
    children_ticks(&text).ok_or_else(|| ProofError::new(74, "/proc/self/stat: no CPU time of the children"))
}

/// The stream, once it is made.
struct Loaded {
    /// Two commands with different `--lock` files do not meet in the scratch directory.
    _lock: CommandLock,
    dir: PathBuf,
    manifest: Manifest,
    ingress: Arc<[WireRecord]>,
    /// The directory killed for P4 and the record of the kill.
    killed: Option<(PathBuf, u64)>,
}

/// Runs over a fixture, each in a directory of its own below `root` that is removed after the run.
pub struct Native {
    fixture: String,
    binary: PathBuf,
    root: PathBuf,
    results: PathBuf,
    /// Whose section is written.
    world: Option<MeasuredWorld>,
    loaded: Option<Loaded>,
}

impl Native {
    /// Touches nothing.
    pub fn new(fixture: &str, binary: &Path, root: &Path, results: &Path, world: Option<MeasuredWorld>) -> Native {
        Native { fixture: fixture.to_owned(), binary: binary.to_owned(), root: root.to_owned(), results: results.to_owned(), world, loaded: None }
    }

    fn loaded(&self) -> Result<&Loaded, ProofError> {
        self.loaded.as_ref().ok_or_else(|| ProofError::new(70, "a run before the stream was made"))
    }

    /// A new directory that holds the stream and nothing else.
    fn fresh(&self, name: &str) -> Result<PathBuf, ProofError> {
        let dir = self.root.join(name);
        remove(&dir)?;
        link_stream(&self.loaded()?.dir, &dir)?;
        // Without them `card-year run` would generate the stream inside the timed process.
        for file in [INGRESS, MANIFEST] {
            std::fs::metadata(dir.join(file)).map_err(|e| io(&dir.join(file), e))?;
        }
        Ok(dir)
    }

    /// `card-year run` as a process over a new directory: its digest, wall time and CPU ticks.
    fn whole(&self) -> Result<([u8; 32], u64, (u64, u64)), ProofError> {
        let dir = self.fresh("run")?;
        let mut command = Command::new(&self.binary);
        command.arg("run").arg("--dir").arg(&dir).stdin(Stdio::null());
        let before = cpu_ticks()?;
        let started = monotonic_raw_ns();
        let output = command.output().map_err(|e| io(&self.binary, e))?;
        let ended = monotonic_raw_ns();
        let cpu = cpu_between(before, cpu_ticks()?)?;
        finished("card-year run", &output)?;
        let epochs = dir.join(EPOCHS);
        let lines = std::fs::read_to_string(&epochs).map_err(|e| io(&epochs, e))?;
        did_all_the_work(&lines, self.loaded()?.manifest.records.checkpoint)?;
        let digest = printed_digest(&String::from_utf8_lossy(&output.stdout))
            .ok_or_else(|| ProofError::new(70, "card-year run printed no digest"))?;
        remove(&dir)?;
        Ok((digest, ended.saturating_sub(started), cpu))
    }

    fn without_files(&self) -> Result<Sample, ProofError> {
        let Loaded { manifest, ingress, .. } = self.loaded()?;
        let clock = raw_clock();
        let run = run_without_files(manifest, ingress.clone(), clock.clone())?;
        let image = Image::from_bytes(&run.image).map_err(|why| ProofError::new(70, format!("no valid image after the run in memory: {why}")))?;
        Ok(Sample {
            digest: digest(&run.egress, &run.dlq, &export_bytes(&image)),
            values: decision_values(&decision_latencies(&run.pulls, ingress)?, clock_cost_ps(&clock))?,
        })
    }

    /// A run with files in this process, at partition `3`, with the instants of the probe.
    fn with_files(&self, batch_of_one: bool) -> Result<Sample, ProofError> {
        let Loaded { manifest, ingress, .. } = self.loaded()?;
        let dir = self.fresh("run")?;
        let topology = Topology { partition: Some(vec![3]), batch_size: batch_of_one.then_some(1), ..Topology::default() };
        let mut probe = Probe::new(&dir, manifest, ProbeOptions { timed: true, ..ProbeOptions::default() })?;
        let outcome = start(&dir, &Options { topology, ..Options::default() }, &Expected::default(), &mut probe)?;
        passed(&outcome.verdict)?;
        let timings: Vec<Timing> = probe.observed().timings;
        check_batches(&timings, batch_of_one)?;
        let egress = records_of(&read(&dir.join(EGRESS))?);
        let mut values = answer_values(&answer_latencies(&timings, ingress, &egress)?, batch_of_one)?;
        if !batch_of_one {
            values.extend(pause_values(&commit_pauses(&timings)?, &settlement_pauses(&timings, ingress, manifest.params.start_date))?);
        }
        let digest = digest_of(&dir)?;
        remove(&dir)?;
        Ok(Sample { digest, values })
    }

    /// Makes the killed directory of P4 with a life that kills itself, and checks that it did, where it was told to.
    fn kill(&self) -> Result<(PathBuf, u64), ProofError> {
        let plan = recovery_kill(&self.loaded()?.ingress)?;
        let Some((epoch_id, KillIndex::At(at))) = plan.kill.map(|k| (k.epoch_id, k.index)) else {
            return Err(ProofError::new(70, "the plan of the recovery holds no kill"));
        };
        let dir = self.fresh("killed")?;
        let life = LifeArgs {
            dir: dir.clone(),
            life: Some(0),
            plan,
            evidence: Some(dir.join("life-0.tsv")),
            pause_at: None,
            stop_at_epoch: None,
            apply_rules: None,
            unchecked_change: false,
            check_invariants: false,
            keep_images: None,
            raw: false,
            life_record: None,
        };
        let output = life.command(&self.binary).output().map_err(|e| io(&self.binary, e))?;
        let survivor = newest(&dir)?.map(|(_, image)| image.header.epoch_id);
        if output.status.signal() != Some(9) || survivor.is_none_or(|s| s.checked_add(1) != Some(epoch_id)) {
            let text = String::from_utf8_lossy(&output.stderr);
            return Err(ProofError::new(70, format!("the kill for P4 did not land in epoch {epoch_id}: {}, survivor {survivor:?}: {text}", output.status)));
        }
        Ok((dir, at))
    }

    /// Recovers a copy of the killed directory in a process. The instant before the process is started is read before the
    /// call that starts it, so that starting it counts.
    fn recovery(&mut self) -> Result<Sample, ProofError> {
        if self.loaded()?.killed.is_none() {
            let killed = self.kill()?;
            self.loaded.as_mut().expect("loaded() returned").killed = Some(killed);
        }
        let (killed, split_at) = self.loaded()?.killed.clone().expect("made above");
        let dir = self.fresh("run")?;
        for name in [IMAGE_A, IMAGE_B, EGRESS, DLQ, EPOCHS] {
            let (from, to) = (killed.join(name), dir.join(name));
            if from.exists() {
                std::fs::copy(&from, &to).map_err(|e| io(&to, e))?;
                // So that no write-back of the copy falls into the timed run.
                std::fs::File::open(&to).and_then(|f| f.sync_all()).map_err(|e| io(&to, e))?;
            }
        }
        let report = self.root.join("recovery.tsv");
        if report.exists() {
            std::fs::remove_file(&report).map_err(|e| io(&report, e))?;
        }
        let life = TimedLifeArgs { dir: dir.clone(), split_at, report: report.clone() };
        let mut command = Command::new(&self.binary);
        command.args(life.to_args()).stdin(Stdio::null());
        let started = monotonic_raw_ns();
        let output = command.output().map_err(|e| io(&self.binary, e))?;
        finished("card-year timed-life", &output)?;
        let text = std::fs::read_to_string(&report).map_err(|e| io(&report, e))?;
        let recovery = Recovery::parse(&text).ok_or_else(|| ProofError::new(70, format!("{}: not two instants", report.display())))?;
        let sample = Sample { digest: digest_of(&dir)?, values: recovery_values(started, &recovery)? };
        remove(&dir)?;
        Ok(sample)
    }
}

/// A fixture of §3 or the parameter set `year`, which no suite runs and which therefore is none.
// @spec NC-GYM-CARD-PROOF-671
pub(super) fn stream_named(name: &str) -> Option<Fixture> {
    match name {
        "year" => Some(Fixture { name: name.to_owned(), params: WorldParams::year(), mutations: None }),
        _ => fixture(name),
    }
}

/// Removes a run directory, or finds it gone.
fn remove(dir: &Path) -> Result<(), ProofError> {
    match std::fs::remove_dir_all(dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(dir, e)),
        _ => Ok(()),
    }
}

impl Machine for Native {
    fn load(&mut self) -> Result<u32, ProofError> {
        let path = Path::new("/proc/loadavg");
        let text = std::fs::read_to_string(path).map_err(|e| io(path, e))?;
        parse_loadavg(&text).ok_or_else(|| ProofError::new(74, format!("/proc/loadavg: {text:?} holds no load average")))
    }
    fn now_ns(&mut self) -> u64 {
        monotonic_raw_ns()
    }
    fn pause(&mut self) {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

impl Bench for Native {
    fn stream(&mut self) -> Result<StreamFacts, ProofError> {
        let fixture = stream_named(&self.fixture).ok_or_else(|| ProofError::usage(format!("no fixture is named {:?}", self.fixture)))?;
        std::fs::create_dir_all(&self.root).map_err(|e| io(&self.root, e))?;
        // The child processes write below it, and they are given the path as it is.
        self.root = self.root.canonicalize().map_err(|e| io(&self.root, e))?;
        let lock = lock_command(&self.root)?;
        // Named, so that another fixture in the same scratch directory is not taken for this one.
        let dir = self.root.join(format!("stream-{}", self.fixture));
        let manifest = make(&fixture, &dir)?;
        let ingress: Arc<[WireRecord]> = records_of(&read(&dir.join(INGRESS))?).into();
        let facts = StreamFacts {
            name: self.fixture.clone(),
            authorizations: manifest.world.requests,
            records: ingress.len() as u64,
            rules_version: manifest.rules_version(),
        };
        self.loaded = Some(Loaded { _lock: lock, dir, manifest, ingress, killed: None });
        Ok(facts)
    }
    fn untimed(&mut self) -> Result<[u8; 32], ProofError> {
        Ok(self.whole()?.0)
    }
    // @spec NC-GYM-CARD-PROOF-389, NC-GYM-CARD-PROOF-390, NC-GYM-CARD-PROOF-391, NC-GYM-CARD-PROOF-393, NC-GYM-CARD-PROOF-394, NC-GYM-CARD-PROOF-395, NC-GYM-CARD-PROOF-396
    fn timed(&mut self, kind: Timed) -> Result<Sample, ProofError> {
        match kind {
            Timed::Whole => {
                let (digest, wall_ns, (user, system)) = self.whole()?;
                let Loaded { manifest, ingress, .. } = self.loaded()?;
                Ok(Sample { digest, values: whole_values(manifest.world.requests, ingress.len() as u64, wall_ns, user, system)? })
            }
            Timed::WithoutFiles => self.without_files(),
            Timed::BatchOfOne => self.with_files(true),
            Timed::DefaultBatch => self.with_files(false),
            Timed::Recovery => self.recovery(),
        }
    }
    // @spec NC-GYM-CARD-PROOF-670
    fn clock_step_ns(&mut self) -> Result<u64, ProofError> {
        clock_step_ns(&raw_clock())
    }
    // @spec NC-GYM-CARD-PROOF-755
    fn clocks(&mut self) -> Clocks {
        Clocks { raw_ns: monotonic_raw_ns(), adjusted_ns: monotonic_adjusted_ns() }
    }
    fn platform(&mut self) -> Result<Platform, ProofError> {
        Platform::read(&self.root, &self.results)
    }
    fn write(&mut self, section: &str) -> Result<(), ProofError> {
        match self.world {
            None | Some(MeasuredWorld::Slice) => evidence::write_measurements(&self.results, section),
            Some(MeasuredWorld::Year) => evidence::write_year_measurements(&self.results, section),
        }
    }
}
