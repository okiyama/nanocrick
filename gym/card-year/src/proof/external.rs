// lane: proof-evidence
//! Kills from outside the process; not replayable (`proof-design.md` §5.7).
//!
//! [`drive`] holds the rules of one run and sees the lives through [`Lives`]; [`Processes`] is the
//! implementation over real `card-year run` processes. No clock is read here: the length of an uninterrupted
//! run is the wall time `nc_conformance::cell::run_limited` returns, and a delay is slept, not measured.

use super::epochs::Epochs;
use super::suite::AssertionCount;
use super::{ProofError, Scale, SuiteContext, SuiteReport};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// The streams, the same at every scale (PROOF-359).
pub const STREAMS: [&str; 2] = ["hostile", "dense"];
/// Runs over each stream (PROOF-359).
pub const RUNS_PER_STREAM: u32 = 2;
/// Kills that must land in a run (PROOF-359).
pub const PLANNED_KILLS: u32 = 10;
/// Draws a run may make for each planned kill (PROOF-362).
pub const DRAWS_PER_KILL: u32 = 10;
/// What the output says of the suite (PROOF-368).
pub const LABEL: &str = "not replayable";

/// The planned kills landed within the bound of draws (PROOF-362); once per run.
pub const KILLS_LANDED: &str = "the planned kills landed";
/// A life that got past its restore resumed at the survivor (PROOF-363); conditional.
pub const RESUME_POINT: &str = "resumed at the survivor";
/// The survivor's offsets and root are the reference's (PROOF-364); conditional.
pub const SURVIVOR_HEADER: &str = "the surviving header equals the reference";
/// The first epoch a life committed follows the survivor (PROOF-365); conditional.
pub const NEXT_EPOCH: &str = "the first epoch committed follows the survivor";
/// A kill landed after the first commit (PROOF-366); once per run.
pub const PAST_FIRST_COMMIT: &str = "a kill landed after the first commit";
/// The life after the last kill reached END_OF_STREAM with the reference digest (PROOF-367); once per run.
pub const FINISHED: &str = "the last life finished with the reference digest";

/// The assertions with a condition, each with the floors it needs in [`super::scale::FLOORS`]. Every run has
/// a finishing life, which restores, and a kill past the first commit, so none can be below one per run.
pub const CONDITIONAL: [(&str, [u64; 3]); 3] = [(RESUME_POINT, [4; 3]), (SURVIVOR_HEADER, [4; 3]), (NEXT_EPOCH, [1; 3])];

/// One run of the suite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalCase {
    /// The fixture.
    pub stream: &'static str,
    /// The run over it, from 1.
    pub run: u32,
    /// The seed of its delays.
    pub seed: u64,
}

impl ExternalCase {
    /// `<stream>-<run>`, the id `--case` takes.
    pub fn id(&self) -> String {
        todo!()
    }
}

/// The runs of the suite at a scale.
pub fn cases(scale: Scale) -> Vec<ExternalCase> {
    let _ = scale;
    todo!()
}

/// The seeded delays of a run, each below the length of the uninterrupted run (PROOF-360).
pub struct Delays;

impl Delays {
    /// The delays of a seed.
    pub fn new(seed: u64, uninterrupted: Duration) -> Delays {
        let _ = (seed, uninterrupted);
        todo!()
    }
}

impl Iterator for Delays {
    type Item = Duration;
    fn next(&mut self) -> Option<Duration> {
        todo!()
    }
}

/// How a life met its kill.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    /// It died of signal 9: the kill landed.
    Killed,
    /// It had exited with 0 before the kill.
    Finished,
    /// It had ended in any other way before the kill; the text says how.
    Failed(String),
}

/// The savepoint pair after a kill.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnDisk {
    /// Neither image exists.
    Nothing,
    /// The newest valid image.
    Image {
        /// Its epoch id.
        epoch_id: u64,
        /// Ingress records consumed.
        ingress: u64,
        /// Egress records.
        egress: u64,
        /// Dead letters.
        dlq: u64,
        /// The Merkle root.
        state_root: [u8; 32],
    },
    /// An image exists and none is valid.
    Invalid(String),
}

/// The uninterrupted run.
#[derive(Clone, Debug)]
pub struct Reference {
    /// Its `epochs.tsv`.
    pub epochs: Epochs,
    /// The digits of its digest.
    pub digest: String,
    /// How long it took.
    pub wall: Duration,
}

/// One run directory and the lives in it, one at a time.
pub trait Lives {
    /// Starts a life and kills its process group `delay` after its start; returns when it has ended.
    fn kill_after(&mut self, delay: Duration) -> Result<Ending, ProofError>;
    /// Reads the savepoint pair.
    fn on_disk(&mut self) -> Result<OnDisk, ProofError>;
    /// Reads `epochs.tsv`.
    fn epochs(&mut self) -> Result<Epochs, ProofError>;
    /// Removes everything but the ingress and its manifest.
    fn clear(&mut self) -> Result<(), ProofError>;
    /// Runs one life to its end. `Ok(Ok(digest))` when it reached END_OF_STREAM, `Ok(Err(why))` when not.
    fn finish(&mut self) -> Result<Result<String, String>, ProofError>;
}

/// What one run found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunResult {
    /// The case id.
    pub id: String,
    /// Kills planned.
    pub planned: u32,
    /// Kills drawn, those that came too late included.
    pub drawn: u32,
    /// Kills that landed.
    pub landed: u32,
    /// Evaluations and failures by assertion; the floors are the suite's.
    pub assertions: BTreeMap<&'static str, AssertionCount>,
    /// Lives that resumed above record 0.
    pub lives_resumed: u64,
    /// Lives that started at record 0.
    pub lives_fresh: u64,
    /// The failed checks.
    pub failures: Vec<String>,
}

/// Makes one run: kills until the planned number has landed, then one life to the end. The first failed check
/// ends the run, so that the directory stays as the failure left it.
pub fn drive(case: &ExternalCase, reference: &Reference, lives: &mut dyn Lives) -> Result<RunResult, ProofError> {
    let _ = (case, reference, lives);
    todo!()
}

/// Starts `command` in a process group of its own, kills the group after `delay` and waits for the child.
pub fn kill_life(command: &mut Command, delay: Duration) -> Result<Ending, ProofError> {
    let _ = (command, delay);
    todo!()
}

/// Removes every entry of a run directory but `ingress.bin` and `ingress.manifest` (PROOF-361).
pub fn clear_directory(dir: &Path) -> Result<(), ProofError> {
    let _ = dir;
    todo!()
}

/// Lives as `card-year run --dir DIR` processes.
#[derive(Clone, Debug)]
pub struct Processes {
    /// The `card-year` binary.
    pub binary: PathBuf,
    /// The run directory.
    pub dir: PathBuf,
}

impl Lives for Processes {
    fn kill_after(&mut self, delay: Duration) -> Result<Ending, ProofError> {
        let _ = delay;
        todo!()
    }
    fn on_disk(&mut self) -> Result<OnDisk, ProofError> {
        todo!()
    }
    fn epochs(&mut self) -> Result<Epochs, ProofError> {
        todo!()
    }
    fn clear(&mut self) -> Result<(), ProofError> {
        todo!()
    }
    fn finish(&mut self) -> Result<Result<String, String>, ProofError> {
        todo!()
    }
}

/// Makes the runs one after another. The run directory of a run that failed is kept, that of any other
/// removed (PROOF-369, PROOF-414). `run` makes the run of a case in the given directory.
pub fn run_all(
    cases: &[ExternalCase],
    scratch: &Path,
    run: &mut dyn FnMut(&ExternalCase, &Path) -> Result<RunResult, ProofError>,
) -> Result<Vec<RunResult>, ProofError> {
    let _ = (cases, scratch, run);
    todo!()
}

/// The suite's report over its runs; `floors` is false for a single `--case`.
pub fn report(scale: Scale, results: &[RunResult], floors: bool) -> SuiteReport {
    let _ = (scale, results, floors);
    todo!()
}

/// `attack external` (PROOF-359 to PROOF-369).
pub fn external(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}
