// lane: proof-kill
//! The probe: wrappers over the four seams and the tick handler that record commits, copy images, check
//! invariants and carry out one planned kill (`proof-design.md` §5.2). The one module of the crate that
//! may hold `unsafe` code, for the foreign calls `kill` and `clock_gettime`.

use super::args::EpochSelection;
use super::check::Violation;
use super::epochs::{EpochLine, LifeLine, Mark};
use super::life::Phase;
use super::plan::Kill;
use super::ProofError;
use crate::run::Wrappers;
use crate::settle::Settlement;
use crate::world::Manifest;
use nanocrick::savepoint::{FsStorage, OpenMode, Storage};
use nanocrick::{FileSink, FileSource, NcError, SavepointHeader, Sink, Source, StateTable, TickHandler, WireRecord};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) mod toy;

/// What the probe does besides forwarding (§5.2; PROOF-071 to PROOF-081).
#[derive(Clone, Debug, Default)]
pub struct ProbeOptions {
    /// The life's number; `None`: the count of `life` lines in `epochs.tsv` (PROOF-028).
    pub life: Option<u64>,
    /// The planned kill, and the evidence file `life-<j>.tsv` it is recorded in.
    pub kill: Option<(Kill, PathBuf)>,
    /// Ingress position of `--pause-at`.
    pub pause_at: Option<u64>,
    /// `--keep-images`; never [`EpochSelection::Last`].
    pub keep_images: Option<EpochSelection>,
    /// `--check-invariants`.
    pub check_invariants: bool,
    /// Record the instants the measurements read (§12.3).
    pub timed: bool,
}

/// An instant recorded for `measure`, in nanoseconds of [`monotonic_raw_ns`] (§12.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timing {
    /// A pull returned; it started at this ingress position and delivered this many records.
    Pulled {
        /// Ingress position of the first record.
        at: u64,
        /// Records delivered.
        records: u64,
        /// The instant.
        ns: u64,
    },
    /// An egress push returned; the sink then held this many records.
    Pushed {
        /// Records in egress.
        records: u64,
        /// The instant.
        ns: u64,
    },
    /// The egress `sync` that opens a commit began.
    CommitOpened {
        /// The instant.
        ns: u64,
    },
    /// The commit closed.
    CommitClosed {
        /// The instant.
        ns: u64,
    },
    /// The settlement handler ran.
    Settled {
        /// The TICK's timestamp.
        timestamp_ns: u64,
        /// The duration.
        took_ns: u64,
    },
}

/// What the probe saw in a life that ended by itself.
#[derive(Clone, Debug, Default)]
pub struct Observed {
    /// The epochs whose commits closed, in order.
    pub committed: Vec<EpochLine>,
    /// Epoch ids whose invariants were checked.
    pub checked: Vec<u64>,
    /// Violations found, in order (PROOF-192, PROOF-193).
    pub violations: Vec<Violation>,
    /// Instants, with [`ProbeOptions::timed`].
    pub timings: Vec<Timing>,
}

/// Where the probe keeps its evidence, apart from the evidence file of a kill. A run directory's is
/// `epochs.tsv` with `images/` and the invariant checker; the seam lets a test keep its own or refuse a write.
/// An error of any method but `open` ends the process with 74 (PROOF-029, PROOF-033).
pub(crate) trait Records: Send {
    /// Opens the files, when the first wrapper is applied. Returns the number of `life` lines there (PROOF-028).
    fn open(&mut self) -> Result<u64, ProofError>;
    /// A restore ended (PROOF-024).
    fn life(&mut self, line: &LifeLine) -> Result<(), ProofError>;
    /// Whether an `epoch` line exists for this epoch id.
    fn has_epoch(&self, epoch_id: u64) -> bool;
    /// A commit closed, or a restore ended at an epoch without a line (PROOF-025, PROOF-026).
    fn epoch(&mut self, mark: Mark, life: u64, header: &SavepointHeader) -> Result<(), ProofError>;
    /// Whether a kept image exists for this epoch id.
    fn has_image(&self, epoch_id: u64) -> bool;
    /// Keeps a copy of the image file `image` (PROOF-030 to PROOF-032).
    fn keep(&mut self, image: &Path, epoch_id: u64) -> Result<(), ProofError>;
    /// Checks the invariants of the image file `image`.
    fn check(&mut self, image: &Path, header: &SavepointHeader) -> Result<Vec<Violation>, ProofError>;
}

/// One seam call as the probe placed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SeenCall {
    /// `Restore` up to and including `restore_sidecar`, `Commit` within a commit, else the seam's own phase.
    pub phase: Phase,
    /// As the field `epoch` of the evidence file.
    pub epoch_id: u64,
    /// The number of the call in its restore or commit; 0 in every other phase.
    pub ordinal: u64,
    /// The method's name; `header` for a `write_at` at offset 0, and `sync_header` for the `sync_data` after the
    /// header write of a commit in place.
    pub call: &'static str,
    /// The file's name, `-` when the call has none.
    pub file: String,
}

/// State shared by all wrappers of one life.
#[derive(Default)]
struct Shared {
    observed: Observed,
}

/// Copies an image file under a temporary name beside `to` and renames it to `to` (PROOF-423).
pub(crate) fn copy_image(from: &Path, to: &Path) -> std::io::Result<()> {
    let _ = (from, to);
    todo!()
}

/// The probe of one life. `start` applies it as [`Wrappers`]; `card-year life --raw` applies the same methods
/// around `assemble` (§5.2, §10).
pub struct Probe {
    shared: Arc<Mutex<Shared>>,
}

impl Probe {
    /// A probe for the run in `dir`. Opens no file before `start` applies the first wrapper, so under `lock` (§2.1).
    pub fn new(dir: &Path, manifest: &Manifest, options: ProbeOptions) -> Result<Probe, ProofError> {
        let _ = (dir, manifest, options);
        todo!()
    }
    /// A probe that keeps its evidence in `records`; the kill's evidence file and `paused` stay plain files.
    pub(crate) fn with_records(dir: &Path, options: ProbeOptions, records: Box<dyn Records>) -> Probe {
        let _ = (dir, options, records);
        todo!()
    }
    /// Remembers every call from here on, for [`Probe::calls`].
    pub(crate) fn trace_calls(&mut self) {
        todo!()
    }
    /// The calls seen since [`Probe::trace_calls`], in order.
    pub(crate) fn calls(&self) -> Vec<SeenCall> {
        todo!()
    }
    /// Wraps an ingress and opens the records.
    pub(crate) fn wrap_source<S: Source>(&mut self, inner: S) -> Result<ProbeSource<S>, NcError> {
        let _ = inner;
        todo!()
    }
    /// Wraps the sink that appends to the file `egress.bin` of the run directory.
    pub(crate) fn wrap_egress<K: Sink>(&mut self, inner: K) -> ProbeSink<K> {
        let _ = inner;
        todo!()
    }
    /// Wraps the sink that appends to the file `dlq.bin` of the run directory.
    pub(crate) fn wrap_dlq<K: Sink>(&mut self, inner: K) -> ProbeSink<K> {
        let _ = inner;
        todo!()
    }
    /// Wraps the savepoint store's file operations.
    pub(crate) fn wrap_storage<St: Storage>(&mut self, inner: St) -> ProbeStorage<St> {
        let _ = inner;
        todo!()
    }
    /// Wraps a tick handler.
    pub(crate) fn wrap_tick<T: TickHandler>(&mut self, inner: T) -> ProbeTick<T> {
        let _ = inner;
        todo!()
    }
    /// What was observed so far; called after `start` returned.
    pub fn observed(&self) -> Observed {
        let _ = &self.shared;
        todo!()
    }
}

impl Wrappers for Probe {
    type Source = ProbeSource;
    type Egress = ProbeSink;
    type Dlq = ProbeSink;
    type Storage = ProbeStorage;
    type Tick = ProbeTick;
    fn source(&mut self, inner: FileSource) -> Result<ProbeSource, NcError> {
        let _ = inner;
        todo!()
    }
    fn egress(&mut self, inner: FileSink) -> Result<ProbeSink, NcError> {
        let _ = inner;
        todo!()
    }
    fn dlq(&mut self, inner: FileSink) -> Result<ProbeSink, NcError> {
        let _ = inner;
        todo!()
    }
    fn storage(&mut self, inner: FsStorage) -> Result<ProbeStorage, NcError> {
        let _ = inner;
        todo!()
    }
    fn tick(&mut self, inner: Settlement) -> Result<ProbeTick, NcError> {
        let _ = inner;
        todo!()
    }
}

/// The wrapped ingress.
pub struct ProbeSource<S = FileSource> {
    inner: S,
    shared: Arc<Mutex<Shared>>,
}

impl<S: Source> Source for ProbeSource<S> {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let _ = (buf, &mut self.inner, &self.shared);
        todo!()
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        let _ = record_index;
        todo!()
    }
    fn len_records(&self) -> Option<u64> {
        todo!()
    }
    fn sidecar_offset(&self) -> u64 {
        todo!()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        let _ = committed;
        todo!()
    }
}

/// A wrapped sink, egress or DLQ.
pub struct ProbeSink<K = FileSink> {
    inner: K,
    shared: Arc<Mutex<Shared>>,
}

impl<K: Sink> Sink for ProbeSink<K> {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        let _ = (recs, &mut self.inner, &self.shared);
        todo!()
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        todo!()
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        let _ = record_count;
        todo!()
    }
    fn len_records(&self) -> Result<u64, NcError> {
        todo!()
    }
}

/// The wrapped file system.
pub struct ProbeStorage<St = FsStorage> {
    inner: St,
    shared: Arc<Mutex<Shared>>,
}

/// An open savepoint file, with its path.
pub struct ProbeFile<F = File> {
    /// The file.
    pub inner: F,
    /// Its path.
    pub path: PathBuf,
}

impl<St: Storage> Storage for ProbeStorage<St> {
    type File = ProbeFile<St::File>;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File> {
        let _ = (path, mode, &mut self.inner, &self.shared);
        todo!()
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        let _ = path;
        todo!()
    }
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64> {
        let _ = f;
        todo!()
    }
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()> {
        let _ = (f, len);
        todo!()
    }
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        let _ = (f, offset, buf);
        todo!()
    }
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        let _ = (f, offset, buf);
        todo!()
    }
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        let _ = f;
        todo!()
    }
    fn start_writeback(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        let _ = f;
        todo!()
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        let _ = (from, to);
        todo!()
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        let _ = dir;
        todo!()
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        let _ = path;
        todo!()
    }
}

/// The wrapped settlement handler.
pub struct ProbeTick<T = Settlement> {
    inner: T,
    shared: Arc<Mutex<Shared>>,
}

impl<T: TickHandler> TickHandler for ProbeTick<T> {
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        let _ = (tick_id, timestamp_ns, state, &mut self.inner, &self.shared);
        todo!()
    }
}

/// `CLOCK_MONOTONIC_RAW` in nanoseconds; used by the probe's timings and by `measure` only (§12.3).
pub fn monotonic_raw_ns() -> u64 {
    todo!()
}
