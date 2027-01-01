// lane: proof-attacks
//! How the two halves of an engine attack run (`proof-design.md` §10), behind a trait, so that a test can
//! put an engine without the break or a guard that does not guard in their place.

use super::super::args::{EpochSelection, RunArgs, WorldChoice};
use super::super::check::io_error;
use super::super::compare::{compare_with, Difference, SinkName, Subject};
use super::super::compare_cmd::compare_dir;
use super::super::epochs::Epochs;
use super::super::fixtures::{self, Fixture};
use super::super::image::{self, Image};
use super::super::life::LifeArgs;
use super::super::plan::{Kill, Plan, PlanTopology, Tail};
use super::super::predict::{self, Prediction};
use super::super::probe::{Probe, ProbeOptions};
use super::super::run_cmd::{self, run_directory};
use super::super::{digest, rundir, CommandEnd, ProofError};
use crate::run::{assemble, files, run_constants, Options, Seams, Topology, Wrappers};
use crate::world::{manifest_for_edited, Manifest, RecordCountChoice};
use nanocrick::savepoint::FsStorage;
use nanocrick::{FileSink, FileSource, NcError, RunReport, Source, WireRecord};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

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
        fixtures::make(fixture, dir)
    }
    // @spec NC-GYM-CARD-PROOF-495
    fn describe(&mut self, base: &Manifest, dir: &Path, label: &str) -> Result<Manifest, ProofError> {
        Ok(manifest_for_edited(base, dir, label, RecordCountChoice::Base)?)
    }
    fn run_to(&mut self, dir: &Path, epoch: u64) -> Result<(), ProofError> {
        let options = Options { stop_at_epoch: Some(epoch), ..Options::default() };
        // The checks that such a run fails are about the whole stream.
        run_directory(dir, &options, ProbeOptions::default())?;
        let found = image::newest(dir)?.map(|(_, image)| image.header.epoch_id);
        if found != Some(epoch) {
            return Err(ProofError::new(1, format!("{}: a first life was to commit epoch {epoch} last, found {found:?}", dir.display())));
        }
        Ok(())
    }
    fn whole(&mut self, dir: &Path) -> Result<(), ProofError> {
        let end = run_directory(dir, &Options::default(), ProbeOptions::default())?.end;
        match end.exit_code() {
            0 => Ok(()),
            exit => Err(ProofError::new(exit, format!("{}: the undisturbed run fails: {:?}", dir.display(), end))),
        }
    }
    // @spec NC-GYM-CARD-PROOF-301
    fn raw(&mut self, dir: &Path) -> RawEnd {
        let failed = |e: ProofError| RawEnd { result: Err(NcError { exit_code: e.exit, ..NcError::new(e.code.unwrap_or("NC-E-INVARIANT"), e.message) }), first_record: None };
        let probe = Manifest::read(&dir.join(files::MANIFEST)).map_err(ProofError::from).and_then(|manifest| {
            let options = ProbeOptions { keep_images: Some(EpochSelection::All), ..ProbeOptions::default() };
            Ok((Probe::new(dir, &manifest, options)?, manifest))
        });
        match probe {
            Ok((mut probe, manifest)) => raw_run(dir, &manifest, &Options::default(), &mut probe),
            Err(e) => failed(e),
        }
    }
    // @spec NC-GYM-CARD-PROOF-302
    fn guarded(&mut self, dir: &Path, fresh: bool) -> GuardedEnd {
        let mut text = Vec::new();
        let ended = run_cmd::run(&run_args(dir, fresh, None), &mut text);
        let text = String::from_utf8_lossy(&text).into_owned();
        match ended {
            Ok(end) => {
                let exit = end.exit_code();
                let CommandEnd { failed, unavailable } = end;
                GuardedEnd { exit, code: None, message: unavailable.join("; "), failed, text }
            }
            Err(e) => GuardedEnd { exit: e.exit, code: e.code.map(str::to_owned), message: e.message, failed: Vec::new(), text },
        }
    }
    fn digest(&mut self, dir: &Path) -> Result<[u8; 32], ProofError> {
        digest_of(dir)
    }
    fn compare(&mut self, dir: &Path) -> Result<Option<(SinkName, u64)>, ProofError> {
        match compare_dir(dir, &EpochSelection::Last)?.difference {
            Some(Difference::Sink { sink, index, .. }) => Ok(Some((sink, index))),
            None => Ok(None),
            Some(other) => Err(ProofError::new(1, format!("{}: compare found another difference first: {}", dir.display(), other.summary()))),
        }
    }
    fn oracle(&mut self, dir: &Path, manifest: &Manifest, ingress: &[u8], after: u64) -> Result<Option<String>, ProofError> {
        let mut prediction = Prediction::default();
        let mut model = predict::model(manifest)?;
        let mut ended = false;
        for record in ingress.as_chunks::<128>().0 {
            prediction.push(&mut model, &mut ended, record);
        }
        let ids: Vec<u64> = prediction.barriers.iter().map(|b| b.epoch_id).filter(|id| *id > after).collect();
        if ids.is_empty() {
            return Ok(Some(format!("the oracle has no barrier after epoch {after}, so nothing was compared")));
        }
        let mut epochs = Epochs::read(dir)?;
        epochs.epochs.retain(|line| line.epoch_id > after);
        let mut left = Left { dir, ingress, epochs };
        let found = compare_with(&mut predict::model(manifest)?, &run_constants(manifest)?, &mut left, &EpochSelection::Ids(ids.clone()))?;
        Ok(if let Some(difference) = &found.difference {
            Some(difference.summary())
        } else if !found.passed() || found.compared != ids || found.sinks_whole != Some(true) {
            Some(format!("required the slots at epochs {ids:?} and both sinks whole, compared those at {:?}, sinks {:?}", found.compared, found.sinks_whole))
        } else {
            None
        })
    }
}

/// The digest of the outputs in `dir`, computed from the files (§4).
pub(super) fn digest_of(dir: &Path) -> Result<[u8; 32], ProofError> {
    let sink = |name| fixtures::read(&dir.join(name));
    let (_, newest) = image::newest(dir)?.ok_or_else(|| ProofError::new(1, format!("{}: no valid savepoint image", dir.display())))?;
    Ok(digest::digest(&sink(files::EGRESS)?, &sink(files::DLQ)?, &image::export_bytes(&newest)))
}

/// What runs left in a directory, beside an ingress that need not be the one there.
struct Left<'a> {
    dir: &'a Path,
    ingress: &'a [u8],
    epochs: Epochs,
}

impl Subject for Left<'_> {
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError> {
        Ok(Box::new(self.ingress))
    }
    fn epochs(&self) -> &Epochs {
        &self.epochs
    }
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError> {
        Ok(match Image::read(&rundir::image_path(self.dir, epoch_id))? {
            Some(kept) => kept,
            None => Err("the run kept no image of it".into()),
        })
    }
    fn egress(&self) -> Result<Vec<u8>, ProofError> {
        fixtures::read(&self.dir.join(files::EGRESS))
    }
    fn dlq(&self) -> Result<Vec<u8>, ProofError> {
        fixtures::read(&self.dir.join(files::DLQ))
    }
}

/// Notes where the engine positions the source before its first pull.
struct First<S> {
    inner: S,
    first: Arc<Mutex<Option<u64>>>,
}

impl<S: Source> Source for First<S> {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.first.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert(0);
        self.inner.pull(buf)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        // The engine seeks in its restore alone; the last target is where it begins.
        *self.first.lock().unwrap_or_else(PoisonError::into_inner) = Some(record_index);
        self.inner.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.inner.len_records()
    }
    fn sidecar_offset(&self) -> u64 {
        self.inner.sidecar_offset()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.inner.restore_sidecar(committed)
    }
}

/// `assemble` over the files of `dir` with the wrappers of the caller, and nothing before or after it: no lock,
/// no start check, no end check (PROOF-301).
// @spec NC-GYM-CARD-PROOF-301
pub fn raw_run<W: Wrappers>(dir: &Path, manifest: &Manifest, options: &Options, wrappers: &mut W) -> RawEnd {
    let first = Arc::new(Mutex::new(None));
    let mut run = || {
        let seams = Seams {
            source: First { inner: wrappers.source(FileSource::open(&dir.join(files::INGRESS))?)?, first: first.clone() },
            egress: wrappers.egress(FileSink::open_lazy(&dir.join(files::EGRESS))?)?,
            dlq: wrappers.dlq(FileSink::open_lazy(&dir.join(files::DLQ))?)?,
            storage: wrappers.storage(FsStorage)?,
        };
        assemble(manifest, options, &dir.join(files::SAVEPOINT_BASE), seams, |settlement| wrappers.tick(settlement))?.run()
    };
    let result = run();
    let first_record = *first.lock().unwrap_or_else(PoisonError::into_inner);
    RawEnd { result, first_record }
}

/// The arguments of a guarded run: `card-year run --dir DIR` with the default topology (PROOF-302).
pub fn run_args(dir: &Path, fresh: bool, pause_at: Option<u64>) -> RunArgs {
    RunArgs {
        world: WorldChoice::Unspecified,
        dir: Some(dir.to_owned()),
        topology: Topology::default(),
        check_invariants: false,
        // A fresh run is compared with the oracle at every barrier. One that resumes could not keep them all.
        keep_images: fresh.then_some(EpochSelection::All),
        fresh,
        kill: None,
        pause_at,
        apply_rules: None,
        stop_at_epoch: None,
        unchecked_change: false,
    }
}

/// A life of N11, raw or through `start`, that finishes unless `plan` kills it.
pub fn life_args(dir: &Path, raw: bool, pause_at: Option<u64>, kill: Option<Kill>) -> LifeArgs {
    LifeArgs {
        dir: dir.to_owned(),
        life: None,
        plan: Plan { kill, topology: PlanTopology::default(), tail: Tail::default() },
        // N11 kills its second process, life 1.
        evidence: kill.map(|_| rundir::life_path(dir, 1)),
        pause_at,
        stop_at_epoch: None,
        apply_rules: None,
        unchecked_change: false,
        check_invariants: false,
        keep_images: None,
        raw,
        life_record: None,
    }
}

/// The files directly in a directory, with their bytes.
pub type Snapshot = BTreeMap<String, Vec<u8>>;

/// Reads every file of `dir`, below subdirectories too, by its path relative to `dir`.
pub fn snapshot(dir: &Path) -> Result<Snapshot, ProofError> {
    let mut found = Snapshot::new();
    add_files(dir, "", &mut found)?;
    Ok(found)
}

fn add_files(dir: &Path, below: &str, found: &mut Snapshot) -> Result<(), ProofError> {
    let failed = |e: std::io::Error| io_error(dir, &e);
    for entry in std::fs::read_dir(dir).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let name = format!("{below}{}", entry.file_name().to_string_lossy());
        if entry.file_type().map_err(failed)?.is_dir() {
            add_files(&entry.path(), &format!("{name}/"), found)?;
        } else {
            found.insert(name, fixtures::read(&entry.path())?);
        }
    }
    Ok(())
}

/// The files that differ, are missing or are new. An empty lock file that is new does not count: a refusal may
/// leave one.
pub fn changed(before: &Snapshot, after: &Snapshot) -> Vec<String> {
    let lock = |name: &str, bytes: &[u8]| [files::LOCK, rundir::COMMAND_LOCK].contains(&name) && bytes.is_empty();
    let mut names: Vec<String> = before.iter().filter(|(name, bytes)| after.get(*name) != Some(bytes)).map(|(name, _)| name.clone()).collect();
    names.extend(after.iter().filter(|(name, bytes)| !before.contains_key(*name) && !lock(name, bytes)).map(|(name, _)| name.clone()));
    names.sort();
    names
}
