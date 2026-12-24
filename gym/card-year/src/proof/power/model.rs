// lane: proof-sim
//! A file system in memory behind the `Storage` and `Sink` seams that knows what was synced (`proof-design.md` §6.4).

use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::{NcError, Sink, WireRecord};
use nc_dst::world::Method;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// A page piece of a write is kept or lost as a whole.
pub const PAGE: u64 = 4096;

/// What `sync_data` and a sink's `sync` do. `sync_dir` always works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Syncs {
    /// They make the file's effects durable.
    Honest,
    /// They make nothing durable (PROOF-357).
    Ignored,
}

/// What a power cut keeps of the effects no sync covered (PROOF-350).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// None.
    Nothing,
    /// Every one.
    Everything,
    /// Each one or not, by a draw of its own.
    Seeded(u64),
}

/// A call after which the power can fail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    /// A call of the storage seam, with the path it names.
    Storage(Method, PathBuf),
    /// A `sync` of the sink with this path.
    SinkSync(PathBuf),
}

#[derive(Debug, Default)]
struct State {}

/// The file system. A clone is another handle on the same files.
#[derive(Clone, Debug)]
pub struct LostWrites {
    state: Arc<Mutex<State>>,
}

impl LostWrites {
    /// No files, and nothing counted.
    pub fn new(syncs: Syncs) -> LostWrites {
        let _ = syncs;
        todo!()
    }
    /// Its storage seam.
    pub fn storage(&self) -> LostStorage {
        LostStorage { files: self.clone() }
    }
    /// The sink at `path`, which creates its file at the first push, `sync` or `truncate`, as `FileSink` does.
    pub fn sink(&self, path: &Path) -> LostSink {
        LostSink { files: self.clone(), path: path.to_owned() }
    }
    /// Counts calls from 0 from here on. After call `cut` has taken effect every later one fails.
    pub fn count_calls(&self, cut: Option<u64>) {
        let _ = (cut, &self.state);
        todo!()
    }
    /// The calls counted.
    pub fn calls(&self) -> Vec<Call> {
        todo!()
    }
    /// Whether the power has failed.
    pub fn is_cut(&self) -> bool {
        todo!()
    }
    /// The file system as the next start finds it when the power fails now. Everything in it is durable.
    pub fn after_cut(&self, keep: Keep) -> LostWrites {
        let _ = keep;
        todo!()
    }
    /// The bytes of the file at `path` as a running program sees them.
    pub fn read(&self, path: &Path) -> Option<Vec<u8>> {
        let _ = path;
        todo!()
    }
    /// The names of all files, sorted.
    pub fn names(&self) -> Vec<PathBuf> {
        todo!()
    }
}

/// The storage seam of [`LostWrites`].
#[derive(Clone, Debug)]
pub struct LostStorage {
    files: LostWrites,
}

/// An open file: it follows the file across a rename, as a descriptor does.
#[derive(Clone, Debug)]
pub struct LostFile {
    /// The path it was opened with.
    pub path: PathBuf,
}

impl Storage for LostStorage {
    type File = LostFile;

    fn open(&mut self, path: &Path, mode: OpenMode) -> io::Result<LostFile> {
        let _ = (path, mode, &self.files);
        todo!()
    }
    fn exists(&mut self, path: &Path) -> io::Result<bool> {
        let _ = path;
        todo!()
    }
    fn len(&mut self, f: &mut LostFile) -> io::Result<u64> {
        let _ = f;
        todo!()
    }
    fn set_len(&mut self, f: &mut LostFile, len: u64) -> io::Result<()> {
        let _ = (f, len);
        todo!()
    }
    fn write_at(&mut self, f: &mut LostFile, offset: u64, buf: &[u8]) -> io::Result<()> {
        let _ = (f, offset, buf);
        todo!()
    }
    fn read_at(&mut self, f: &mut LostFile, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        let _ = (f, offset, buf);
        todo!()
    }
    fn sync_data(&mut self, f: &mut LostFile) -> io::Result<()> {
        let _ = f;
        todo!()
    }
    fn start_writeback(&mut self, f: &mut LostFile) -> io::Result<()> {
        let _ = f;
        todo!()
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        let _ = (from, to);
        todo!()
    }
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        let _ = dir;
        todo!()
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        let _ = path;
        todo!()
    }
}

/// A sink over a file of [`LostWrites`].
#[derive(Clone, Debug)]
pub struct LostSink {
    files: LostWrites,
    path: PathBuf,
}

impl Sink for LostSink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        let _ = (recs, &self.files, &self.path);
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
