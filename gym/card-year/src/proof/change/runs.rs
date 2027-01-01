// lane: proof-change
//! The runs of a comparison (`proof-design.md` §9.7, *The runs*): which lives each has, and how they are made, each a process
//! of its own.

use super::facts::{Barrier, Facts};
use super::record::{LifePhase, LifeText, Sha};
use crate::ops::chain::chain_len;
use crate::proof::args::EpochSelection;
use crate::proof::check::{at_version, check_image, io_error, stream_notes_of, CheckInput, StreamNotes};
use crate::proof::digest::sha256;
use crate::proof::epochs::version_that_committed;
use crate::proof::fixtures::read;
use crate::proof::image::{self, Image};
use crate::proof::life::{Evidence, LifeArgs, Phase};
use crate::proof::parent::Ended;
use crate::proof::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use crate::proof::predict::{self, PaymentModel};
use crate::proof::rundir::{self, process::run_life};
use crate::proof::{ProofError, Scale};
use crate::run::change::{AFTER, BEFORE};
use crate::run::{files, run_constants};
use crate::wire::record::{from_bytes, to_bytes};
use crate::wire::{response, ApprovalSlot, AuthSlot, RecordKind, RunConstants, SlotKind};
use crate::world::{Kind, Manifest};
use nanocrick::abi::dlq;
use nanocrick::WireRecord;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::{self, Display};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Where a run of T2 is killed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KillPlace {
    /// In the first part while it reads the records before `E`.
    Reading,
    /// In the commit of `E`.
    Commit,
    /// In the restore of `E` by the second part.
    Restore,
    /// Right after the first commit with a count above 0.
    After,
}

/// A run of the table in §9.7.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RunId {
    /// The throughout run.
    T0,
    /// Changed at this epoch.
    T1(u64),
    /// Changed at the last offered epoch, with a kill.
    T2(KillPlace),
    /// Back and forth.
    T3,
    /// One of N1 to N5.
    N(u32),
}

impl Display for RunId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunId::T0 => f.write_str("T0"),
            RunId::T1(epoch) => write!(f, "T1-{epoch}"),
            RunId::T2(KillPlace::Reading) => f.write_str("T2-reading"),
            RunId::T2(KillPlace::Commit) => f.write_str("T2-commit"),
            RunId::T2(KillPlace::Restore) => f.write_str("T2-restore"),
            RunId::T2(KillPlace::After) => f.write_str("T2-after"),
            RunId::T3 => f.write_str("T3"),
            RunId::N(n) => write!(f, "N{n}"),
        }
    }
}

/// What is done to the image on disk before a life begins.
pub type Edit = fn(&RunConstants, &mut [u8]);

/// A life to start.
#[derive(Clone, Copy, Debug)]
pub struct PlannedLife {
    /// The version it applies.
    pub version: u32,
    /// The epoch at which it stops.
    pub stop: Option<u64>,
    /// Where it is killed.
    pub kill: Option<Kill>,
    /// What is done to its table before.
    pub edit: Option<Edit>,
}

/// A run to make.
#[derive(Clone, Debug)]
pub struct PlannedRun {
    /// Which one.
    pub id: RunId,
    /// Its lives.
    pub lives: Vec<PlannedLife>,
}

/// Sets every count of requests to 0 (N2).
pub fn without_counts(constants: &RunConstants, table: &mut [u8]) {}

/// Sets every byte to 0 but those of the run tag, which the start checks ask for (N3).
pub fn blank(_: &RunConstants, table: &mut [u8]) {}

/// An orderly life.
pub fn whole(version: u32, stop: Option<u64>) -> PlannedLife {
    PlannedLife { version, stop, kill: None, edit: None }
}

/// What a stream is called that the rules' example Y1 gives.
pub const Y1: &str = "Y1";
/// The stream of the example Y16, which the page calls Z.
pub const Z: &str = "Z";
/// The well-formed stream.
pub const LIMITS: &str = "limits";

/// The runs of a stream at a scale, T0 first. A run whose barriers the stream does not have is left out, and the judge then
/// finds it missing.
// @spec NC-GYM-CARD-PROOF-1300, NC-GYM-CARD-PROOF-1301, NC-GYM-CARD-PROOF-1302
pub fn plan(stream: &str, facts: &Facts, scale: Scale) -> Vec<PlannedRun> {
    vec![]
}

/// A stream of a comparison, in a directory of its own.
pub struct Stream {
    /// Its name.
    pub name: String,
    /// The directory.
    pub dir: PathBuf,
    /// Its manifest.
    pub manifest: Manifest,
    /// The constants of the manifest.
    pub constants: RunConstants,
    /// Its records.
    pub records: Vec<WireRecord>,
    /// The SHA-256 of `ingress.bin`.
    pub sha256: Sha,
    /// What the checker notes of it.
    pub notes: StreamNotes,
}

impl Stream {
    /// Reads the stream of a directory.
    pub fn read(name: &str, dir: &Path) -> Result<Stream, ProofError> {
        let manifest = Manifest::read(&dir.join(files::MANIFEST))?;
        let constants = run_constants(&manifest)?;
        let bytes = read(&dir.join(files::INGRESS))?;
        let records = bytes.as_chunks::<128>().0.iter().map(from_bytes).collect();
        let notes = stream_notes_of(dir, &constants)?;
        Ok(Stream { name: name.to_owned(), dir: dir.to_owned(), manifest, constants, records, sha256: sha256(&bytes), notes })
    }
}

/// The SHA-256 of everything a run leaves.
// @spec NC-GYM-CARD-RULES-SWITCH-012
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outputs {
    /// The table at each barrier.
    pub tables: BTreeMap<u64, Sha>,
    /// The last table.
    pub last: Option<Sha>,
    /// Egress.
    pub egress: Sha,
    /// The dead letters.
    pub dlq: Sha,
    /// Records in egress and among the dead letters.
    pub records: (u64, u64),
}

/// The last table a run had committed when a life began, as the suite found it on disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stood {
    /// Its epoch.
    pub epoch: u64,
    /// The position after its barrier.
    pub position: u64,
    /// Its SHA-256.
    pub table: Sha,
    /// The SHA-256 it has without its counts.
    pub without_counts: Sha,
    /// The SHA-256 it has with nothing but the run tag.
    pub blank: Sha,
}

/// The record of a life (`SWITCH-018`, `SWITCH-045`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Life {
    /// Whether the suite started it.
    pub started: bool,
    /// The SHA-256 of the file it was started from.
    pub executable: Sha,
    /// Its arguments.
    pub arguments: Vec<String>,
    /// The phase in which it was to be killed.
    pub killed_in: Option<LifePhase>,
    /// Whether its evidence names the planned place.
    pub landed: bool,
    /// The signal that ended it.
    pub signal: Option<i32>,
    /// The code it exited with.
    pub exit: Option<i32>,
    /// What it wrote down; `None` where that is missing or no life record.
    pub text: Option<LifeText>,
    /// The SHA-256 of that when the life had ended.
    pub record_sha256: Sha,
    /// The same when the comparison is judged, `None` where the file is gone.
    pub record_now: Option<Sha>,
    /// What it began with by the files.
    pub stood: Option<Stood>,
    /// What it printed as its errors.
    pub stderr: String,
}

/// A run that was made.
#[derive(Clone, Debug)]
pub struct Run {
    /// Which one.
    pub id: RunId,
    /// Whether its directory held the stream alone before its first life.
    pub fresh: bool,
    /// Its lives.
    pub lives: Vec<Life>,
    /// What it left.
    pub outputs: Outputs,
    /// The response of each request in the last table, by APPROVAL slot.
    pub responses: BTreeMap<u32, u8>,
    /// Whether the first `LIMIT_SET` that version 5 accepts is a dead letter of reason 11 at operator 0.
    pub limit_dead: bool,
    /// The violations of the invariants in its images; looked for in T1, T2 and T3.
    pub violations: Vec<String>,
}

/// A program and its hash. It is hashed again only when its file has changed.
pub struct Executable {}

impl Executable {
    /// Hashes the file.
    // @spec NC-GYM-CARD-PROOF-1298, NC-GYM-CARD-RULES-SWITCH-047
    pub fn of(path: &Path) -> Result<Executable, ProofError> {
        Ok(Executable {})
    }
}

/// What every run of a comparison is made with.
pub struct Maker {
    /// The program of the lives.
    pub executable: Executable,
    /// The directory of the runs.
    pub scratch: PathBuf,
    /// The quiet limit of a life.
    pub quiet: Duration,
}

impl Maker {
    /// The directory of a run.
    pub fn dir(&self, stream: &Stream, id: &str) -> PathBuf {
        self.scratch.join(format!("{}-{id}", stream.name))
    }
    /// Makes a run from nothing and reads what it left. The directory stays.
    // @spec NC-GYM-CARD-PROOF-1298, NC-GYM-CARD-PROOF-1299, NC-GYM-CARD-PROOF-1308
    pub fn make(&self, stream: &Stream, planned: &PlannedRun) -> Result<Run, ProofError> {
        Err(ProofError::new(70, "no run is made yet"))
    }
    /// [`Maker::make`] in the directory of another name.
    pub fn make_as(&self, stream: &Stream, planned: &PlannedRun, name: &str) -> Result<Run, ProofError> {
        Err(ProofError::new(70, "no run is made yet"))
    }

    /// Hashes the records of a run again, before the comparison is judged.
    pub fn look_again(&self, stream: &Stream, name: &str, run: &mut Run) {}
}

/// The kept image of an epoch, `None` where the run has none.
fn kept(dir: &Path, epoch: u64) -> Result<Option<Image>, ProofError> {
    let path = rundir::image_path(dir, epoch);
    match Image::read(&path)? {
        None => Ok(None),
        Some(Ok(image)) => Ok(Some(image)),
        Some(Err(why)) => Err(ProofError::new(1, format!("{}: {why}", path.display()))),
    }
}

/// The table of an epoch that a run left; the run has to have one.
pub fn table_of(dir: &Path, epoch: u64) -> Result<Vec<u8>, ProofError> {
    let missing = || ProofError::new(1, format!("{}: the run left no image of epoch {epoch}", dir.display()));
    Ok(kept(dir, epoch)?.ok_or_else(missing)?.slots)
}

/// What the oracle makes of a stream, in the same form.
// @spec NC-GYM-CARD-RULES-SWITCH-044
pub fn outputs_of_the_oracle(stream: &Stream) -> Result<Outputs, ProofError> {
    Ok(Outputs::default())
}

/// What a model makes of these records.
pub fn outputs_of_a_model(model: &mut dyn PaymentModel, records: &[WireRecord]) -> Outputs {
    Outputs::default()
}

/// The response of every request that has one.
pub fn responses_of(table: &[u8], constants: &RunConstants) -> BTreeMap<u32, u8> {
    let slots = table.as_chunks::<64>().0;
    let code = |id: u64| slots.get(id as usize).map_or(response::NONE, |slot| ApprovalSlot(slot).response());
    constants.slots(SlotKind::Approval).map(|id| (id as u32, code(id))).filter(|(_, code)| *code != response::NONE).collect()
}

/// The facts of a stream from the directory of its throughout run.
pub fn facts_of(stream: &Stream, dir: &Path) -> Result<Facts, ProofError> {
    Facts::of(&stream.constants, &stream.records, &stream.notes, &mut |epoch| table_of(dir, epoch))
}
