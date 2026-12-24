//! The persistent world of one case (sim-design §4): files, sink records, the operation log, the
//! fault plan, the crashed flag, the ingress clock and the case's counters.
use nc_abi::WireRecord;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// The simulated-crash error a crashed operation carries (`io::Error` of kind `Other`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimCrash;

impl std::fmt::Display for SimCrash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("simulated crash")
    }
}

impl std::error::Error for SimCrash {}

/// The simulated-crash error.
pub fn sim_crash() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::Other, SimCrash)
}

/// How a file was opened, as the operation log records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    /// `OpenMode::Read`.
    Read,
    /// `OpenMode::ReadWrite`.
    ReadWrite,
    /// `OpenMode::CreateTruncate`.
    CreateTruncate,
}

/// The method of one `Storage` call.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    /// `open` in a mode.
    Open(Mode),
    /// `exists`.
    Exists,
    /// `len`.
    Len,
    /// `set_len` (the new length is the entry's `length`).
    SetLen,
    /// `write_at`.
    WriteAt,
    /// `read_at`.
    ReadAt,
    /// `sync_data`.
    SyncData,
    /// `start_writeback`.
    StartWriteback,
    /// `rename` to the given path (the entry's `path` is the source).
    Rename(PathBuf),
    /// `sync_dir`.
    SyncDir,
    /// `remove`.
    Remove,
}

/// One operation of the log: `(index, method, path, offset, length)` (sim-design §4.1).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OpEntry {
    /// The operation's index in its run (restarting at 0 every run).
    pub index: u64,
    /// The call.
    pub method: Method,
    /// The path the call names, or the path the file was opened with.
    pub path: PathBuf,
    /// The byte offset of `write_at` / `read_at`, else 0.
    pub offset: u64,
    /// The buffer length of `write_at` / `read_at`, the new length of `set_len`, else 0.
    pub length: u64,
}

/// A named fault point (sim-design §4.4), defined over the operation log.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Point {
    /// The `write_at` at offset 0 to `X.tmp` (the header write of a creation commit).
    TmpWritten,
    /// The `sync_data` of `X.tmp`.
    TmpSynced,
    /// The `rename(X.tmp, X)`.
    Renamed,
    /// The `sync_dir` after that rename.
    DirSynced,
    /// The `j`-th (from 1) `write_at` into the slot region of an in-place commit.
    PayloadPartial(u32),
    /// The header write of an in-place commit.
    HeaderWritten,
    /// The `sync_data` after that header write.
    Synced,
}

impl Point {
    /// The crash harness's name of the point (`NC-DST-CONF-023`).
    pub fn name(self) -> &'static str {
        match self {
            Point::TmpWritten => "tmp_written",
            Point::TmpSynced => "tmp_synced",
            Point::Renamed => "renamed",
            Point::DirSynced => "dir_synced",
            Point::PayloadPartial(_) => "payload_partial",
            Point::HeaderWritten => "header_written",
            Point::Synced => "synced",
        }
    }
}

/// A fault trigger (sim-design §6.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// The operation with this index of the current run.
    Op(u64),
    /// The operation the named point names within the commit of the epoch.
    Point(Point, u64),
}

/// A storage fault (sim-design §6.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Apply the operation, then crash.
    Crash,
    /// Apply only the first `at_byte` bytes of a longer `write_at`, then crash.
    TornWrite {
        /// Bytes of the buffer that reach the file.
        at_byte: usize,
    },
}

/// Which sink of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SinkKind {
    /// The egress sink.
    Egress,
    /// The DLQ sink.
    Dlq,
}

/// A slow-sink fault (sim-design §5.2): hold the `at_push`-th push of a run on `sink` for `ticks`
/// records of the ingress clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlowSink {
    /// The stalled sink.
    pub sink: SinkKind,
    /// The push of the run, counting from 1, that stalls.
    pub at_push: u64,
    /// `K`: the ingress records the stall waits for.
    pub ticks: u64,
}

/// A case's fault plan: storage faults and stalls, each firing at most once in the case.
#[derive(Clone, Debug, Default)]
pub struct FaultPlan {
    /// `(trigger, fault, fired)`.
    pub storage: Vec<(Trigger, Fault, bool)>,
    /// `(stall, fired)`.
    pub stalls: Vec<(SlowSink, bool)>,
}

impl FaultPlan {
    /// A plan of storage faults.
    pub fn new(faults: impl IntoIterator<Item = (Trigger, Fault)>) -> FaultPlan {
        FaultPlan { storage: faults.into_iter().map(|(t, f)| (t, f, false)).collect(), stalls: Vec::new() }
    }
    /// Adds stalls.
    pub fn with_stalls(mut self, stalls: impl IntoIterator<Item = SlowSink>) -> FaultPlan {
        self.stalls.extend(stalls.into_iter().map(|s| (s, false)));
        self
    }
}

/// How a stall ended (sim-design §5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StallEnd {
    /// The source handed out `K` records.
    Ticks,
    /// The source was exhausted.
    Exhausted,
    /// The ingress clock did not move across 10,000 polls.
    Saturated,
}

/// One stall as observed: the ingress clock at its start and end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stall {
    /// The stall's fault.
    pub fault: SlowSink,
    /// `t0`.
    pub t0: u64,
    /// `t` when the stall ended.
    pub t1: u64,
    /// Why it ended.
    pub end: StallEnd,
}

/// Fault and detection counters of a case.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    /// `Crash` faults that fired.
    pub crashes: u64,
    /// `TornWrite` faults that fired.
    pub torn: u64,
    /// Bit flips applied.
    pub flips: u64,
    /// Stalls that fired.
    pub stalls: u64,
    /// Bit flips detected.
    pub detected: u64,
}

impl std::ops::AddAssign for Counters {
    fn add_assign(&mut self, o: Counters) {
        self.crashes += o.crashes;
        self.torn += o.torn;
        self.flips += o.flips;
        self.stalls += o.stalls;
        self.detected += o.detected;
    }
}

/// A header write of a commit as observed: the ingress clock and the header's
/// `ingress_record_offset`, plus the 128 header bytes it was writing and its offset in the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderWrite {
    /// The log index of the `write_at`.
    pub index: u64,
    /// The file written.
    pub path: PathBuf,
    /// The ingress clock at the write.
    pub t: u64,
    /// The header's `ingress_record_offset`.
    pub ingress_record_offset: u64,
    /// The header's `epoch_id`.
    pub epoch_id: u64,
    /// The first 128 bytes of the buffer (the header the commit was writing).
    pub header: [u8; 128],
}

/// A savepoint file as a commit left it (sim-design §7.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// The epoch in the header the commit wrote.
    pub epoch: u64,
    /// `B.a` or `B.b`.
    pub path: PathBuf,
    /// The log index of the commit's last operation.
    pub index: u64,
    /// The whole file.
    pub bytes: Vec<u8>,
}

/// What the harness observed in one run.
#[derive(Clone, Debug, Default)]
pub struct RunObs {
    /// The run's operation log.
    pub log: Vec<OpEntry>,
    /// The position of the run's last `seek` (`NC-DST-SIM-STOR-008`).
    pub last_seek: Option<u64>,
    /// Header writes (`NC-DST-SIM-RUN-010`).
    pub header_writes: Vec<HeaderWrite>,
    /// Tick handler calls: (ingress clock, tick id) (`NC-DST-SIM-RUN-011`).
    pub tick_calls: Vec<(u64, u64)>,
    /// Stalls (`NC-DST-SIM-FAULT-020`).
    pub stalls: Vec<Stall>,
    /// Pushes per sink in this run.
    pub pushes: HashMap<SinkKind, u64>,
    /// Named points that the run's operations hit, with their epoch and log index.
    pub points: Vec<(Point, u64, u64)>,
    /// Operations issued before the run's first `seek` (restore's operations).
    pub restore_ops: Option<u64>,
    /// The file each commit left, where the world keeps images.
    pub images: Vec<Image>,
}

/// The files: paths name inodes, so an open handle follows its file across `rename` and
/// `remove`, as a POSIX descriptor does.
#[derive(Clone, Debug, Default)]
pub struct Files {
    /// Path → inode.
    pub paths: BTreeMap<PathBuf, u64>,
    /// Inode → bytes.
    pub inodes: HashMap<u64, Vec<u8>>,
    next_inode: u64,
}

impl Files {
    /// The bytes of the file at `path`.
    pub fn get(&self, path: &Path) -> Option<&Vec<u8>> {
        self.paths.get(path).and_then(|i| self.inodes.get(i))
    }
    /// The bytes of the file at `path`, mutably.
    pub fn get_mut(&mut self, path: &Path) -> Option<&mut Vec<u8>> {
        let i = *self.paths.get(path)?;
        self.inodes.get_mut(&i)
    }
    /// A new empty file at `path` (replacing any there); returns its inode.
    pub fn create(&mut self, path: &Path) -> u64 {
        self.next_inode += 1;
        let i = self.next_inode;
        self.inodes.insert(i, Vec::new());
        self.paths.insert(path.to_path_buf(), i);
        i
    }
    /// Sets the file at `path` to `bytes`.
    pub fn put(&mut self, path: &Path, bytes: Vec<u8>) {
        let i = self.create(path);
        self.inodes.insert(i, bytes);
    }
}

/// Mutable world state behind the mutex.
#[derive(Debug, Default)]
pub struct WorldState {
    /// The files `SimStorage` holds.
    pub files: Files,
    /// The egress sink's records.
    pub egress: Vec<WireRecord>,
    /// The DLQ sink's records.
    pub dlq: Vec<WireRecord>,
    /// The fault plan.
    pub plan: FaultPlan,
    /// Set by a crash fault; every storage and sink call is refused while set.
    pub crashed: bool,
    /// The next operation index of the current run.
    pub next_op: u64,
    /// The current run's observations.
    pub run: RunObs,
    /// Commit attribution of the current run.
    pub tracker: CommitTracker,
    /// The case's counters.
    pub counters: Counters,
    /// Keep the file of every commit in `RunObs::images`.
    pub keep_images: bool,
}

struct Shared {
    state: Mutex<WorldState>,
    /// The ingress clock `t` (the source position).
    clock: AtomicU64,
    /// The source's record count.
    source_len: AtomicU64,
}

/// The world of one case, shared by every object the harness hands to a pipeline.
#[derive(Clone)]
pub struct SimWorld(Arc<Shared>);

impl Default for SimWorld {
    fn default() -> Self {
        SimWorld::new()
    }
}

impl SimWorld {
    /// An empty world.
    pub fn new() -> SimWorld {
        SimWorld(Arc::new(Shared { state: Mutex::new(WorldState::default()), clock: AtomicU64::new(0), source_len: AtomicU64::new(0) }))
    }
    /// Locks the world state.
    pub fn lock(&self) -> MutexGuard<'_, WorldState> {
        self.0.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// The ingress clock.
    pub fn clock(&self) -> u64 {
        self.0.clock.load(Ordering::SeqCst)
    }
    pub(crate) fn set_clock(&self, t: u64) {
        self.0.clock.store(t, Ordering::SeqCst)
    }
    /// The record count of the source.
    pub fn source_len(&self) -> u64 {
        self.0.source_len.load(Ordering::SeqCst)
    }
    pub(crate) fn set_source_len(&self, n: u64) {
        self.0.source_len.store(n, Ordering::SeqCst)
    }
    /// Starts a run: operation indices restart at 0, the observations are cleared, and commits
    /// are attributed to `epochs` (the epochs the run is predicted to commit) over a store of
    /// `slot_count` slots.
    pub fn begin_run(&self, epochs: Vec<u64>, slot_count: u64) {
        let mut w = self.lock();
        w.next_op = 0;
        w.run = RunObs::default();
        w.tracker = CommitTracker::new(epochs, slot_count);
    }
    /// The current run's observations.
    pub fn take_run(&self) -> RunObs {
        std::mem::take(&mut self.lock().run)
    }
    /// Whether the world is crashed.
    pub fn crashed(&self) -> bool {
        self.lock().crashed
    }
    /// Clears the crashed flag (a restart).
    pub fn clear_crash(&self) {
        self.lock().crashed = false;
    }
    /// The bytes of the file at `path`.
    pub fn file(&self, path: &Path) -> Option<Vec<u8>> {
        self.lock().files.get(path).cloned()
    }
}

/// Commit attribution over the operation log (sim-design §4.4): after restore (the run's first
/// source `seek`), a commit opens at the first opening for write (or write) after the previous
/// commit closed, and closes at the `sync_dir`
/// after its rename (creation) or the `sync_data` after its header write (in place). The `k`-th
/// commit of a run is the commit of the `k`-th predicted epoch.
#[derive(Clone, Debug, Default)]
pub struct CommitTracker {
    epochs: Vec<u64>,
    /// End of the slot region (exclusive).
    slot_end: u64,
    /// Commits opened so far.
    opened: usize,
    /// Restore has ended.
    pub restored: bool,
    cur: Option<OpenCommit>,
}

#[derive(Clone, Debug, Default)]
struct OpenCommit {
    epoch: u64,
    /// A creation commit (it writes `X.tmp`).
    creation: Option<bool>,
    renamed: bool,
    header_written: bool,
    payload_writes: u32,
}

fn is_tmp(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "tmp")
}

impl CommitTracker {
    /// A tracker for a run predicted to commit `epochs`, over `slot_count` slots.
    pub fn new(epochs: Vec<u64>, slot_count: u64) -> CommitTracker {
        let slot_pages = (slot_count * 64).div_ceil(4096);
        CommitTracker { epochs, slot_end: 4096 + slot_pages * 4096, opened: 0, restored: false, cur: None }
    }

    /// Feeds one operation; returns the named point it is, with the commit's epoch, if any, and
    /// whether it is the header write of a commit.
    pub fn feed(&mut self, op: &OpEntry) -> (Option<(Point, u64)>, bool) {
        let opens = matches!(op.method, Method::Open(Mode::ReadWrite) | Method::Open(Mode::CreateTruncate) | Method::WriteAt | Method::SetLen);
        if self.cur.is_none() {
            if !opens || !self.restored {
                return (None, false);
            }
            let epoch = self.epochs.get(self.opened).copied().unwrap_or(0);
            self.opened += 1;
            self.cur = Some(OpenCommit { epoch, ..Default::default() });
        }
        let c = self.cur.as_mut().unwrap();
        if c.creation.is_none() && matches!(op.method, Method::Open(_) | Method::WriteAt | Method::SetLen) {
            c.creation = Some(is_tmp(&op.path));
        }
        let epoch = c.epoch;
        let mut point = None;
        let mut header = false;
        let mut close = false;
        match (&op.method, c.creation) {
            (Method::WriteAt, Some(true)) if is_tmp(&op.path) && op.offset == 0 => {
                point = Some(Point::TmpWritten);
                header = true;
            }
            (Method::SyncData, Some(true)) if is_tmp(&op.path) && !c.renamed => point = Some(Point::TmpSynced),
            (Method::Rename(_), Some(true)) if is_tmp(&op.path) => {
                c.renamed = true;
                point = Some(Point::Renamed);
            }
            (Method::SyncDir, Some(true)) if c.renamed => {
                point = Some(Point::DirSynced);
                close = true;
            }
            (Method::WriteAt, Some(false)) if op.offset == 0 && op.length == 4096 => {
                c.header_written = true;
                point = Some(Point::HeaderWritten);
                header = true;
            }
            (Method::WriteAt, Some(false)) if op.offset >= 4096 && op.offset < self.slot_end => {
                c.payload_writes += 1;
                point = Some(Point::PayloadPartial(c.payload_writes));
            }
            (Method::SyncData, Some(false)) if c.header_written => {
                point = Some(Point::Synced);
                close = true;
            }
            _ => {}
        }
        if close {
            self.cur = None;
        }
        (point.map(|p| (p, epoch)), header)
    }

    /// The named points of a whole run log whose first `restore_ops` operations are restore's,
    /// with their epochs and log indices.
    pub fn points_of(log: &[OpEntry], restore_ops: u64, epochs: Vec<u64>, slot_count: u64) -> Vec<(Point, u64, u64)> {
        let mut t = CommitTracker::new(epochs, slot_count);
        t.restored = true;
        log.iter().filter(|op| op.index >= restore_ops).filter_map(|op| t.feed(op).0.map(|(p, e)| (p, e, op.index))).collect()
    }
}
