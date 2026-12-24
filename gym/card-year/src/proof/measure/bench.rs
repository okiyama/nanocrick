// lane: proof-measure
//! The order of the runs, their digests and the end of the command (`proof-design.md` §12.3).

use super::gate::{hundredths, Gate, Machine, TooBusy, DEFAULT_LOCK, DEFAULT_MAX_LOAD, DEFAULT_WAIT_S};
use super::platform::{resolved, Platform};
use super::samples::Values;
use super::section::{render, Report, TABLES};
use super::stats::{Spread, MIN_RUNS};
use crate::proof::args::{MeasureArgs, MeasuredWorld};
use crate::proof::{CommandEnd, ProofError};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

/// The kinds of timed run. One run of a kind feeds every table that names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Timed {
    /// A process of `card-year run`: P1, P5.
    Whole,
    /// In memory at batch size 1: P2(a).
    WithoutFiles,
    /// Files, batch size 1: P2(b).
    BatchOfOne,
    /// Files, default batch: P2(b), P3.
    DefaultBatch,
    /// A process that recovers a killed directory: P4.
    Recovery,
}

impl Timed {
    /// Every kind, in the order of a round.
    pub const ALL: [Timed; 5] = [Timed::Whole, Timed::WithoutFiles, Timed::BatchOfOne, Timed::DefaultBatch, Timed::Recovery];
}

/// One timed run.
#[derive(Clone, Debug)]
pub struct Sample {
    /// The digest it ended with.
    pub digest: [u8; 32],
    /// Its numbers.
    pub values: Values,
}

/// The stream the runs are made over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamFacts {
    /// Its name.
    pub name: String,
    /// Authorizations, approved and declined.
    pub authorizations: u64,
    /// Records.
    pub records: u64,
    /// The rules version of its manifest.
    pub rules_version: u32,
}

/// Readings of the two clocks, or what passed between two of them, in nanoseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clocks {
    /// `CLOCK_MONOTONIC_RAW`, by which everything is timed.
    pub raw_ns: u64,
    /// `CLOCK_MONOTONIC`, whose rate the kernel adjusts.
    pub adjusted_ns: u64,
}

/// What makes the runs. The command uses real ones; the tests a script.
pub trait Bench: Machine {
    /// Makes the stream, or finds it. Nothing is timed.
    fn stream(&mut self) -> Result<StreamFacts, ProofError>;
    /// Runs the stream untimed and returns the digest (PROOF-383).
    fn untimed(&mut self) -> Result<[u8; 32], ProofError>;
    /// Makes one timed run.
    fn timed(&mut self, kind: Timed) -> Result<Sample, ProofError>;
    /// The step of the clock the runs are timed with, measured now, in nanoseconds (PROOF-670).
    fn clock_step_ns(&mut self) -> Result<u64, ProofError>;
    /// Both clocks, read now (PROOF-755).
    fn clocks(&mut self) -> Clocks;
    /// The platform lines.
    fn platform(&mut self) -> Result<Platform, ProofError>;
    /// Writes the section into `--results`.
    fn write(&mut self, section: &str) -> Result<(), ProofError>;
}

/// The whole command over a bench: usage, lock, the untimed run, the timed runs, the section (PROOF-383 to PROOF-387,
/// PROOF-520). Any end but a pass leaves `--results` alone.
// @spec NC-GYM-CARD-PROOF-383, NC-GYM-CARD-PROOF-384, NC-GYM-CARD-PROOF-385, NC-GYM-CARD-PROOF-386, NC-GYM-CARD-PROOF-387, NC-GYM-CARD-PROOF-519, NC-GYM-CARD-PROOF-520, NC-GYM-CARD-PROOF-755
pub fn run(args: &MeasureArgs, bench: &mut dyn Bench, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let lock = args.lock.as_deref().unwrap_or(Path::new(DEFAULT_LOCK));
    let runs = check_request(args, lock)?;
    let max_load = args.max_load_hundredths.unwrap_or(DEFAULT_MAX_LOAD);
    let mut gate = match Gate::lock(lock, max_load, args.wait_s.unwrap_or(DEFAULT_WAIT_S), bench)? {
        Ok(gate) => gate,
        Err(busy) => return Ok(unavailable(busy)),
    };
    let printed = |e: std::io::Error| ProofError::new(74, format!("standard output: {e}"));
    let before = bench.clocks();
    let stream = bench.stream()?;
    let platform = bench.platform()?;
    let clock_step_ns = bench.clock_step_ns()?;
    let digest = bench.untimed()?;
    let mut values: BTreeMap<&'static str, Vec<u64>> = BTreeMap::new();
    for round in 1..=runs {
        for kind in Timed::ALL {
            if let Err(busy) = gate.wait_until_quiet(bench)? {
                return Ok(unavailable(busy));
            }
            let sample = bench.timed(kind)?;
            gate.observe(bench)?;
            if sample.digest != digest {
                let hex = |d: [u8; 32]| d.iter().map(|b| format!("{b:02x}")).collect::<String>();
                let why = format!("timed run {round} ({kind:?}): digest {} required, {} found", hex(digest), hex(sample.digest));
                return Ok(CommandEnd { failed: vec![why], ..CommandEnd::default() });
            }
            for (key, value) in sample.values {
                values.entry(key).or_default().push(value);
            }
            writeln!(out, "timed run {round} of {runs}: {kind:?}").map_err(printed)?;
        }
    }
    let after = bench.clocks();
    let mut numbers = BTreeMap::new();
    for (key, ..) in TABLES.iter().flat_map(|t| t.rows) {
        let spread = Spread::over(values.get(key).map_or(&[], Vec::as_slice), least_runs(args))?;
        if spread.runs != runs {
            return Err(ProofError::new(70, format!("{key} was measured in {} of {runs} runs", spread.runs)));
        }
        numbers.insert(*key, spread);
    }
    let report = Report {
        clock_step_ns,
        passed: Clocks {
            raw_ns: after.raw_ns.saturating_sub(before.raw_ns),
            adjusted_ns: after.adjusted_ns.saturating_sub(before.adjusted_ns),
        },
        platform,
        command: command_line(args),
        stream: stream.name,
        authorizations: stream.authorizations,
        records: stream.records,
        rules_version: stream.rules_version,
        lock: lock.display().to_string(),
        max_load,
        highest_after_runs: gate.highest_after_runs(),
        highest_waiting: gate.highest_waiting(),
        digest,
        numbers,
    };
    drop(gate);
    let section = render(&report);
    if let Err(e) = bench.write(&section) {
        // Hours of work may be in it.
        writeln!(out, "{section}").map_err(printed)?;
        return Err(e);
    }
    writeln!(out, "written to {}", args.results.display()).map_err(printed)?;
    Ok(CommandEnd::default())
}

/// The fewest runs `--runs` may ask for: a run over the year takes minutes, so one is accepted there.
// @spec NC-GYM-CARD-PROOF-385, NC-GYM-CARD-PROOF-672
fn least_runs(args: &MeasureArgs) -> u32 {
    match args.world {
        None | Some(MeasuredWorld::Slice) => MIN_RUNS,
        Some(MeasuredWorld::Year) => 1,
    }
}

/// The refusals made before anything is touched: too few runs, no directory for the results, a lock file that is the
/// results file.
fn check_request(args: &MeasureArgs, lock: &Path) -> Result<u32, ProofError> {
    let (runs, least) = (args.runs.unwrap_or(MIN_RUNS), least_runs(args));
    if runs < least {
        return Err(ProofError::usage(format!("--runs {runs}: a number needs at least {least} runs")));
    }
    let results = resolved(&args.results).map_err(|e| ProofError::new(66, format!("{}: {e}", args.results.display())))?;
    // A lock file whose directory does not exist yet is no existing file.
    if resolved(lock).is_ok_and(|lock| lock == results) {
        return Err(ProofError::usage(format!("--lock and --results are one file, {}", results.display())));
    }
    Ok(runs)
}

fn unavailable(busy: TooBusy) -> CommandEnd {
    CommandEnd { unavailable: vec![busy.0], ..CommandEnd::default() }
}

/// The command line with every flag given (PROOF-399).
// @spec NC-GYM-CARD-PROOF-399
pub fn command_line(args: &MeasureArgs) -> String {
    let mut line = format!("card-year measure --results {}", args.results.display());
    let mut flag = |name: &str, value: Option<String>| {
        if let Some(value) = value {
            line += &format!(" --{name} {value}");
        }
    };
    flag("world", args.world.map(|w| w.name().to_owned()));
    flag("lock", args.lock.as_ref().map(|p| p.display().to_string()));
    flag("max-load", args.max_load_hundredths.map(hundredths));
    flag("wait", args.wait_s.map(|s| s.to_string()));
    flag("runs", args.runs.map(|r| r.to_string()));
    line
}
