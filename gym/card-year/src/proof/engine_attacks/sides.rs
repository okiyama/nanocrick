// lane: proof-attacks
//! How the two halves of an engine attack run (`proof-design.md` §10), behind a trait, so that a test can
//! put an engine without the break or a guard that does not guard in their place.

use super::super::args::RunArgs;
use super::super::compare::SinkName;
use super::super::fixtures::Fixture;
use super::super::life::LifeArgs;
use super::super::ProofError;
use crate::run::{Options, Wrappers};
use crate::world::Manifest;
use nanocrick::{NcError, RunReport};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// How a raw run ended.
#[derive(Clone, Debug)]
pub struct RawEnd {
    /// What the engine returned.
    pub result: Result<RunReport, NcError>,
    /// The first record it processed; `None` when it ended before it had positioned the source.
    pub first_record: Option<u64>,
}

/// How a guarded run ended, as its caller sees it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuardedEnd {
    /// The exit code.
    pub exit: i32,
    /// The code name of the error that ended it.
    pub code: Option<String>,
    /// The message of that error.
    pub message: String,
    /// Its failed checks.
    pub failed: Vec<String>,
    /// What it printed to stdout.
    pub text: String,
}

/// What the attacks need done.
pub trait Sides {
    /// Makes the stream of a fixture in `dir`.
    fn stream(&mut self, fixture: &Fixture, dir: &Path) -> Result<Manifest, ProofError>;
    /// Writes the manifest of the altered `ingress.bin` in `dir` (PROOF-495).
    fn describe(&mut self, base: &Manifest, dir: &Path, label: &str) -> Result<Manifest, ProofError>;
    /// Runs `dir` from its start to the commit of `epoch`, and leaves what a sound run leaves there.
    fn run_to(&mut self, dir: &Path, epoch: u64) -> Result<(), ProofError>;
    /// Runs `dir` undisturbed from its start to its end. Anything but a whole, sound run is an error.
    fn whole(&mut self, dir: &Path) -> Result<(), ProofError>;
    /// One raw run of `dir` to its end (PROOF-301).
    fn raw(&mut self, dir: &Path) -> RawEnd;
    /// One guarded run of `dir`, with `--fresh` or without (PROOF-302).
    fn guarded(&mut self, dir: &Path, fresh: bool) -> GuardedEnd;
    /// The digest of the outputs in `dir`.
    fn digest(&mut self, dir: &Path) -> Result<[u8; 32], ProofError>;
    /// The first damaged sink record `compare` names.
    fn compare(&mut self, dir: &Path) -> Result<Option<(SinkName, u64)>, ProofError>;
    /// Compares what the runs in `dir` committed and left with the oracle's answer to `ingress`, a sequence of
    /// complete records, under `manifest`: the slots at every barrier with a greater epoch than `after`, and
    /// every byte of egress and DLQ. `Some` is the difference, or why not all of it was compared.
    fn oracle(&mut self, dir: &Path, manifest: &Manifest, ingress: &[u8], after: u64) -> Result<Option<String>, ProofError>;
}

/// The sides the suite uses: the probe around `assemble`, and the command `run`.
#[derive(Clone, Debug)]
pub struct CardYear {
    /// The `card-year` binary.
    pub binary: PathBuf,
}

impl Sides for CardYear {
    fn stream(&mut self, fixture: &Fixture, dir: &Path) -> Result<Manifest, ProofError> {
        let _ = (fixture, dir, &self.binary);
        todo!()
    }
    fn describe(&mut self, base: &Manifest, dir: &Path, label: &str) -> Result<Manifest, ProofError> {
        let _ = (base, dir, label);
        todo!()
    }
    fn run_to(&mut self, dir: &Path, epoch: u64) -> Result<(), ProofError> {
        let _ = (dir, epoch);
        todo!()
    }
    fn whole(&mut self, dir: &Path) -> Result<(), ProofError> {
        let _ = dir;
        todo!()
    }
    fn raw(&mut self, dir: &Path) -> RawEnd {
        let _ = dir;
        todo!()
    }
    fn guarded(&mut self, dir: &Path, fresh: bool) -> GuardedEnd {
        let _ = (dir, fresh);
        todo!()
    }
    fn digest(&mut self, dir: &Path) -> Result<[u8; 32], ProofError> {
        let _ = dir;
        todo!()
    }
    fn compare(&mut self, dir: &Path) -> Result<Option<(SinkName, u64)>, ProofError> {
        let _ = dir;
        todo!()
    }
    fn oracle(&mut self, dir: &Path, manifest: &Manifest, ingress: &[u8], after: u64) -> Result<Option<String>, ProofError> {
        let _ = (dir, manifest, ingress, after);
        todo!()
    }
}

/// `assemble` over the files of `dir` with the wrappers of the caller, and nothing before or after it: no lock,
/// no start check, no end check (PROOF-301).
pub fn raw_run<W: Wrappers>(dir: &Path, manifest: &Manifest, options: &Options, wrappers: &mut W) -> RawEnd {
    let _ = (dir, manifest, options, wrappers);
    todo!()
}

/// The arguments of a guarded run: `card-year run --dir DIR` with the default topology (PROOF-302).
pub fn run_args(dir: &Path, fresh: bool, pause_at: Option<u64>) -> RunArgs {
    let _ = (dir, fresh, pause_at);
    todo!()
}

/// A life of N11, raw or through `start`, that finishes unless `plan` kills it.
pub fn life_args(dir: &Path, raw: bool, pause_at: Option<u64>, kill: Option<super::super::plan::Kill>) -> LifeArgs {
    let _ = (dir, raw, pause_at, kill);
    todo!()
}

/// The files directly in a directory, with their bytes.
pub type Snapshot = BTreeMap<String, Vec<u8>>;

/// Reads every file of `dir`, below subdirectories too, by its path relative to `dir`.
pub fn snapshot(dir: &Path) -> Result<Snapshot, ProofError> {
    let _ = dir;
    todo!()
}

/// The files that differ, are missing or are new. An empty lock file that is new does not count: a refusal may
/// leave one.
pub fn changed(before: &Snapshot, after: &Snapshot) -> Vec<String> {
    let _ = (before, after);
    todo!()
}
