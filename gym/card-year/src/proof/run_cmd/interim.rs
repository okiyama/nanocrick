// lane: proof-core
//! Stands in for `probe::Probe` until lane proof-kill has written it: the evidence every run keeps
//! (`proof-design.md` §5.2), without kills and without instants, which it refuses.
//!
//! Sinks and settlement pass through unwrapped, so a pause stops the thread that pulls and the storage, not a
//! push that another stage makes meanwhile.

use crate::proof::args::EpochSelection;
use crate::proof::check::{check_image, clean_barriers_of, io_error, CheckInput};
use crate::proof::cli::error_line;
use crate::proof::epochs::{EpochLine, Epochs, EpochsWriter, LifeLine, Mark};
use crate::proof::image::{newest, Image};
use crate::proof::probe::{Observed, ProbeOptions};
use crate::proof::{rundir, ProofError};
use crate::run::{files, run_constants, Wrappers};
use crate::settle::Settlement;
use crate::wire::RunConstants;
use crate::world::{Kind, Manifest};
use nanocrick::savepoint::{FsStorage, OpenMode, Storage};
use nanocrick::{FileSink, FileSource, NcError, Source, WireRecord};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The interface of `Probe`.
pub(super) struct Interim {
    shared: Arc<Mutex<Shared>>,
}

struct Shared {
    dir: PathBuf,
    options: ProbeOptions,
    constants: RunConstants,
    well_formed: bool,
    /// From the first wrapper on, so under the pipeline's lock.
    evidence: Option<Evidence>,
    /// The slots of the epoch checked last.
    previous: Option<Vec<u8>>,
    observed: Observed,
}

struct Evidence {
    writer: EpochsWriter,
    life: u64,
    /// Epoch ids that have a line.
    recorded: BTreeSet<u64>,
    /// The barriers by position, each clean or not; empty without `--check-invariants`.
    clean: BTreeMap<u64, bool>,
}

/// Ends the process when evidence cannot be written: a run that went on could not be told from one that was checked.
// @spec NC-GYM-CARD-PROOF-029, NC-GYM-CARD-PROOF-033
fn must<T>(done: Result<T, ProofError>) -> T {
    done.unwrap_or_else(|e| {
        let _ = writeln!(std::io::stderr(), "{}", error_line(&e));
        std::process::exit(74)
    })
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Interim {
    pub(super) fn new(dir: &Path, manifest: &Manifest, options: ProbeOptions) -> Result<Interim, ProofError> {
        if options.kill.is_some() || options.timed {
            return Err(ProofError::new(70, "kills and measurements need the probe of the kill schedule, which is not built yet"));
        }
        let shared = Shared {
            dir: dir.to_owned(),
            options,
            constants: run_constants(manifest)?,
            well_formed: manifest.kind() == Kind::WellFormed,
            evidence: None,
            previous: None,
            observed: Observed::default(),
        };
        Ok(Interim { shared: Arc::new(Mutex::new(shared)) })
    }
    pub(super) fn observed(&self) -> Observed {
        lock(&self.shared).observed.clone()
    }
}

impl Shared {
    fn open(&mut self) -> Result<(), ProofError> {
        let writer = EpochsWriter::open(&self.dir)?;
        let epochs = Epochs::read(&self.dir)?;
        let clean = if self.options.check_invariants { clean_barriers_of(&self.dir, &self.constants)? } else { BTreeMap::new() };
        self.evidence = Some(Evidence {
            writer,
            life: self.options.life.unwrap_or(epochs.lives.len() as u64),
            recorded: epochs.epochs.iter().map(|line| line.epoch_id).collect(),
            clean,
        });
        Ok(())
    }
    fn evidence(&mut self) -> &mut Evidence {
        self.evidence.as_mut().expect("the source is wrapped before anything runs")
    }
    /// The restore ended and left the cursor at `offset`; 0 is a fresh start, since an image counts its barrier.
    // @spec NC-GYM-CARD-PROOF-024, NC-GYM-CARD-PROOF-026, NC-GYM-CARD-PROOF-028, NC-GYM-CARD-PROOF-032, NC-GYM-CARD-PROOF-191
    fn restored(&mut self, offset: u64) -> Result<(), ProofError> {
        let found = if offset == 0 { None } else { newest(&self.dir)? };
        let epoch_id = found.as_ref().map_or(0, |(_, image)| image.header.epoch_id);
        let evidence = self.evidence();
        evidence.writer.life(&LifeLine { life: evidence.life, epoch_id, ingress: offset })?;
        let Some((path, image)) = found else { return Ok(()) };
        if !self.evidence().recorded.contains(&epoch_id) {
            self.installed(Mark::Restored, &path, image)?;
        } else if !rundir::image_path(&self.dir, epoch_id).exists() {
            self.keep(&path, epoch_id)?;
        }
        Ok(())
    }
    /// An epoch is installed in the file `path` and has no line from this life yet.
    // @spec NC-GYM-CARD-PROOF-025, NC-GYM-CARD-PROOF-190, NC-GYM-CARD-PROOF-192
    fn installed(&mut self, mark: Mark, path: &Path, image: Image) -> Result<(), ProofError> {
        let header = image.header;
        let evidence = self.evidence();
        let line = EpochLine::from_header(mark, evidence.life, &header);
        evidence.writer.epoch(&line)?;
        evidence.recorded.insert(header.epoch_id);
        if mark == Mark::Closed {
            self.observed.committed.push(line);
        }
        self.keep(path, header.epoch_id)?;
        if self.options.check_invariants {
            let egress = self.dir.join(files::EGRESS);
            let egress = std::fs::read(&egress).map_err(|e| io_error(&egress, &e))?;
            let clean = self.evidence().clean.get(&header.ingress_record_offset.wrapping_sub(1)).copied();
            let report = check_image(&CheckInput {
                constants: &self.constants,
                well_formed: self.well_formed,
                header: &header,
                slots: &image.slots,
                clean,
                egress: Some(&egress),
                previous: self.previous.as_deref(),
            });
            self.observed.checked.push(header.epoch_id);
            self.observed.violations.extend(report.violations);
            self.previous = Some(image.slots);
        }
        Ok(())
    }
    /// Copies the image of a selected epoch under a temporary name and renames it.
    // @spec NC-GYM-CARD-PROOF-030, NC-GYM-CARD-PROOF-031, NC-GYM-CARD-PROOF-423
    fn keep(&self, image: &Path, epoch_id: u64) -> Result<(), ProofError> {
        let selected = match &self.options.keep_images {
            Some(EpochSelection::All) => true,
            Some(EpochSelection::Ids(ids)) => ids.contains(&epoch_id),
            Some(EpochSelection::Last) | None => false,
        };
        if !selected {
            return Ok(());
        }
        let to = rundir::image_path(&self.dir, epoch_id);
        let temporary = to.with_extension("img.tmp");
        let made = std::fs::create_dir_all(self.dir.join(rundir::IMAGES));
        let copied = made.and_then(|()| std::fs::copy(image, &temporary)).and_then(|_| std::fs::rename(&temporary, &to));
        copied.map_err(|e| NcError::io(to.display(), e).into())
    }
    /// A commit closed in the file `path`; the image is read back from disk.
    fn closed(&mut self, path: &Path) -> Result<(), ProofError> {
        let gone = |why: &str| Err(NcError::new("NC-E-IO", format!("{}: read back after its commit: {why}", path.display())).into());
        match Image::read(path)? {
            Some(Ok(image)) => self.installed(Mark::Closed, path, image),
            Some(Err(why)) => gone(&why),
            None => gone("no such file"),
        }
    }
    /// Says that the run has paused and waits, with every other wrapped call shut out, for the file that ends it.
    fn pause(&self) -> Result<(), ProofError> {
        let paused = self.dir.join(rundir::PAUSED);
        std::fs::write(&paused, "").map_err(|e| NcError::io(paused.display(), e))?;
        while !self.dir.join(rundir::CONTINUE).exists() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Ok(())
    }
}

impl Wrappers for Interim {
    type Source = InterimSource;
    type Egress = FileSink;
    type Dlq = FileSink;
    type Storage = InterimStorage;
    type Tick = Settlement;
    fn source(&mut self, inner: FileSource) -> Result<InterimSource, NcError> {
        let mut shared = lock(&self.shared);
        must(shared.open());
        Ok(InterimSource { inner, shared: self.shared.clone(), position: 0, restored: false, pause_at: shared.options.pause_at })
    }
    fn egress(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        Ok(inner)
    }
    fn dlq(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        Ok(inner)
    }
    fn storage(&mut self, inner: FsStorage) -> Result<InterimStorage, NcError> {
        Ok(InterimStorage { inner, shared: self.shared.clone(), renamed: None })
    }
    fn tick(&mut self, inner: Settlement) -> Result<Settlement, NcError> {
        Ok(inner)
    }
}

pub(super) struct InterimSource {
    inner: FileSource,
    shared: Arc<Mutex<Shared>>,
    /// Ingress position of the next pull.
    position: u64,
    restored: bool,
    pause_at: Option<u64>,
}

impl Source for InterimSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let mut most = buf.len();
        if let Some(at) = self.pause_at.filter(|at| self.restored && *at >= self.position) {
            if at == self.position {
                self.pause_at = None;
                must(lock(&self.shared).pause());
            } else {
                // The pull that would cross the position ends there, so that the next one starts at it.
                most = usize::try_from(at.wrapping_sub(self.position)).map_or(most, |n| n.min(most));
            }
        }
        let pulled = self.inner.pull(&mut buf[..most])?;
        self.position = self.position.wrapping_add(pulled as u64);
        Ok(pulled)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.position = record_index;
        self.inner.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.inner.len_records()
    }
    fn sidecar_offset(&self) -> u64 {
        self.inner.sidecar_offset()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.inner.restore_sidecar(committed)?;
        // The last call of a restore.
        self.restored = true;
        must(lock(&self.shared).restored(self.position));
        Ok(())
    }
}

pub(super) struct InterimStorage {
    inner: FsStorage,
    shared: Arc<Mutex<Shared>>,
    /// The image a creation commit has renamed into place and whose directory is not synced yet.
    renamed: Option<PathBuf>,
}

/// An open file, and whether a header was written to it since it was opened.
pub(super) struct InterimFile {
    inner: File,
    path: PathBuf,
    header_written: bool,
}

impl Storage for InterimStorage {
    type File = InterimFile;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<InterimFile> {
        Ok(InterimFile { inner: self.inner.open(path, mode)?, path: path.to_owned(), header_written: false })
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut InterimFile) -> std::io::Result<u64> {
        self.inner.len(&mut f.inner)
    }
    fn set_len(&mut self, f: &mut InterimFile, len: u64) -> std::io::Result<()> {
        self.inner.set_len(&mut f.inner, len)
    }
    fn write_at(&mut self, f: &mut InterimFile, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        self.inner.write_at(&mut f.inner, offset, buf)?;
        f.header_written |= offset == 0;
        Ok(())
    }
    fn read_at(&mut self, f: &mut InterimFile, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.inner.read_at(&mut f.inner, offset, buf)
    }
    /// The sync after the header write closes a commit in place. The first commit of a file writes the header
    /// of a temporary file, and closes in `sync_dir`.
    fn sync_data(&mut self, f: &mut InterimFile) -> std::io::Result<()> {
        self.inner.sync_data(&mut f.inner)?;
        if f.header_written && f.path.extension().is_none_or(|e| e != "tmp") {
            must(lock(&self.shared).closed(&f.path));
        }
        Ok(())
    }
    fn start_writeback(&mut self, f: &mut InterimFile) -> std::io::Result<()> {
        self.inner.start_writeback(&mut f.inner)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.inner.rename(from, to)?;
        self.renamed = Some(to.to_owned());
        Ok(())
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.inner.sync_dir(dir)?;
        if let Some(path) = self.renamed.take() {
            must(lock(&self.shared).closed(&path));
        }
        Ok(())
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.inner.remove(path)
    }
}
