// lane: proof-errors
//! Files in memory behind the `Storage` and `Sink` seams that number every call, make one of them fail and know what is
//! durable (`proof-design.md` §6.6).

use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::{NcError, Sink, WireRecord};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The run directory in memory.
pub const DIR: &str = "/sim";
/// Its sinks.
pub const EGRESS: &str = "/sim/egress.bin";
/// The dead letters.
pub const DLQ: &str = "/sim/dlq.bin";

/// The kinds of call, each counted by itself (PROOF-1116).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Exists,
    OpenRead,
    OpenRewrite,
    OpenCreate,
    Len,
    SetLen,
    ReadAt,
    WriteAt,
    SyncData,
    SyncDir,
    StartWriteback,
    Rename,
    Remove,
    EgressPush,
    EgressSync,
    EgressTruncate,
    EgressLen,
    DlqPush,
    DlqSync,
    DlqTruncate,
    DlqLen,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Kind; 21] = [
        Kind::Exists,
        Kind::OpenRead,
        Kind::OpenRewrite,
        Kind::OpenCreate,
        Kind::Len,
        Kind::SetLen,
        Kind::ReadAt,
        Kind::WriteAt,
        Kind::SyncData,
        Kind::SyncDir,
        Kind::StartWriteback,
        Kind::Rename,
        Kind::Remove,
        Kind::EgressPush,
        Kind::EgressSync,
        Kind::EgressTruncate,
        Kind::EgressLen,
        Kind::DlqPush,
        Kind::DlqSync,
        Kind::DlqTruncate,
        Kind::DlqLen,
    ];
    /// The name in case ids and counts.
    pub fn name(self) -> &'static str {
        todo!()
    }
    /// The errors a call of this kind is made to return, in the order of the table of §6.6.
    pub fn faults(self) -> &'static [Fault] {
        todo!()
    }
    /// Whether it is a call of the storage seam and not of a sink.
    pub fn is_storage(self) -> bool {
        todo!()
    }
}

/// An injected error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fault {
    /// A full disk, without effect.
    Full,
    /// An input/output error, without effect.
    Io,
    /// An input/output error after the whole effect.
    Late,
    /// A full disk after the first half of the bytes.
    Short,
}

impl Fault {
    /// The name in case ids and counts.
    pub fn name(self) -> &'static str {
        todo!()
    }
}

/// How the storage goes on after the error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum After {
    /// Later calls work.
    WorksAgain,
    /// Every later call that changes or syncs a file fails without effect.
    KeepsFailing,
}

impl After {
    /// The name in case ids.
    pub fn name(self) -> &'static str {
        todo!()
    }
}

/// The error to inject: at which call, counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Injection {
    pub call: u64,
    pub fault: Fault,
    pub after: After,
}

/// A call as it was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallMade {
    pub kind: Kind,
    /// The path it names; of a rename the new one.
    pub path: PathBuf,
    /// Where a write or a push begins in its file; 0 for any other call.
    pub offset: u64,
    /// The bytes of a write or a push; 0 for any other call.
    pub len: u64,
}

#[derive(Debug, Default)]
struct State;

/// The files. A clone is another handle on the same ones.
#[derive(Clone, Debug, Default)]
pub struct Files {
    #[allow(dead_code)]
    state: Arc<Mutex<State>>,
}

impl Files {
    /// No files.
    pub fn new() -> Files {
        Files::default()
    }
    /// The storage seam.
    pub fn storage(&self) -> FaultyStorage {
        FaultyStorage { files: self.clone() }
    }
    /// The egress sink.
    pub fn egress(&self) -> FaultySink {
        FaultySink { files: self.clone(), path: EGRESS.into() }
    }
    /// The DLQ sink.
    pub fn dlq(&self) -> FaultySink {
        FaultySink { files: self.clone(), path: DLQ.into() }
    }
    /// Numbers the calls from 0 from here on and makes one of them fail, or none.
    pub fn inject(&self, _injection: Option<Injection>) {
        todo!()
    }
    /// Numbers the calls from 0 from here on. After the effect of `call` the process is dead: that call and every later
    /// one fail, without a further effect.
    pub fn kill_after(&self, _call: u64) {
        todo!()
    }
    /// The calls since the numbering began.
    pub fn calls(&self) -> Vec<CallMade> {
        todo!()
    }
    /// The text of the injected error, once its call has returned it.
    pub fn returned(&self) -> Option<String> {
        todo!()
    }
    /// The files as the next process finds them on a machine that kept running. What a sync could still make durable, it
    /// still can; what a failed one left behind stays lost.
    pub fn next_process(&self) -> Files {
        todo!()
    }
    /// The files after a power cut that loses every effect that is not durable.
    pub fn after_power_cut(&self) -> Files {
        todo!()
    }
    /// The bytes a program sees at `path`.
    pub fn read(&self, _path: &Path) -> Option<Vec<u8>> {
        todo!()
    }
    /// The durable bytes at `path`; `None` when its name is not durable.
    pub fn durable(&self, _path: &Path) -> Option<Vec<u8>> {
        todo!()
    }
    /// Appends bytes that are durable at once, as an earlier life left them.
    pub fn append_durable(&self, _path: &Path, _bytes: &[u8]) {
        todo!()
    }
}

/// The storage seam of [`Files`].
#[derive(Clone, Debug)]
pub struct FaultyStorage {
    #[allow(dead_code)]
    files: Files,
}

/// An open file. It follows the file across a rename.
#[derive(Clone, Debug)]
pub struct FaultyFile;

impl Storage for FaultyStorage {
    type File = FaultyFile;

    fn open(&mut self, _path: &Path, _mode: OpenMode) -> io::Result<FaultyFile> {
        todo!()
    }
    fn exists(&mut self, _path: &Path) -> io::Result<bool> {
        todo!()
    }
    fn len(&mut self, _f: &mut FaultyFile) -> io::Result<u64> {
        todo!()
    }
    fn set_len(&mut self, _f: &mut FaultyFile, _len: u64) -> io::Result<()> {
        todo!()
    }
    fn write_at(&mut self, _f: &mut FaultyFile, _offset: u64, _buf: &[u8]) -> io::Result<()> {
        todo!()
    }
    fn read_at(&mut self, _f: &mut FaultyFile, _offset: u64, _buf: &mut [u8]) -> io::Result<()> {
        todo!()
    }
    fn sync_data(&mut self, _f: &mut FaultyFile) -> io::Result<()> {
        todo!()
    }
    fn start_writeback(&mut self, _f: &mut FaultyFile) -> io::Result<()> {
        todo!()
    }
    fn rename(&mut self, _from: &Path, _to: &Path) -> io::Result<()> {
        todo!()
    }
    fn sync_dir(&mut self, _dir: &Path) -> io::Result<()> {
        todo!()
    }
    fn remove(&mut self, _path: &Path) -> io::Result<()> {
        todo!()
    }
}

/// A sink over a file of [`Files`]. It creates its file at the first push, `sync` or `truncate`, as `FileSink` does.
#[derive(Clone, Debug)]
pub struct FaultySink {
    #[allow(dead_code)]
    files: Files,
    #[allow(dead_code)]
    path: PathBuf,
}

impl Sink for FaultySink {
    fn push(&mut self, _recs: &[WireRecord]) -> Result<(), NcError> {
        todo!()
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        todo!()
    }
    fn truncate(&mut self, _record_count: u64) -> Result<(), NcError> {
        todo!()
    }
    fn len_records(&self) -> Result<u64, NcError> {
        todo!()
    }
}
