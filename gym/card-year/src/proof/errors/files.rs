// lane: proof-errors
//! Files in memory behind the `Storage` and `Sink` seams that number every call, make one of them fail and know what is
//! durable (`proof-design.md` §6.6).

use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::{NcError, Sink, WireRecord};
use nc_abi::bytemuck;
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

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
    // @spec NC-GYM-CARD-PROOF-1116
    pub const fn name(self) -> &'static str {
        match self {
            Kind::Exists => "exists",
            Kind::OpenRead => "open-read",
            Kind::OpenRewrite => "open-rewrite",
            Kind::OpenCreate => "open-create",
            Kind::Len => "len",
            Kind::SetLen => "set-len",
            Kind::ReadAt => "read-at",
            Kind::WriteAt => "write-at",
            Kind::SyncData => "sync-data",
            Kind::SyncDir => "sync-dir",
            Kind::StartWriteback => "start-writeback",
            Kind::Rename => "rename",
            Kind::Remove => "remove",
            Kind::EgressPush => "egress-push",
            Kind::EgressSync => "egress-sync",
            Kind::EgressTruncate => "egress-truncate",
            Kind::EgressLen => "egress-len",
            Kind::DlqPush => "dlq-push",
            Kind::DlqSync => "dlq-sync",
            Kind::DlqTruncate => "dlq-truncate",
            Kind::DlqLen => "dlq-len",
        }
    }
    /// The errors a call of this kind is made to return, in the order of the table of §6.6.
    // @spec NC-GYM-CARD-PROOF-938
    pub const fn faults(self) -> &'static [Fault] {
        match self {
            Kind::WriteAt | Kind::EgressPush | Kind::DlqPush => &[Fault::Full, Fault::Io, Fault::Late, Fault::Short],
            _ if self.changes() => &[Fault::Full, Fault::Io, Fault::Late],
            _ => &[Fault::Io],
        }
    }
    /// Whether it changes or syncs a file or a name.
    const fn changes(self) -> bool {
        !matches!(self, Kind::Exists | Kind::OpenRead | Kind::OpenRewrite | Kind::Len | Kind::ReadAt | Kind::StartWriteback | Kind::EgressLen | Kind::DlqLen)
    }
    /// Whether it is a call of the storage seam and not of a sink.
    pub const fn is_storage(self) -> bool {
        !matches!(self, Kind::EgressPush | Kind::EgressSync | Kind::EgressTruncate | Kind::EgressLen | Kind::DlqPush | Kind::DlqSync | Kind::DlqTruncate | Kind::DlqLen)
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
    pub const fn name(self) -> &'static str {
        match self {
            Fault::Full => "full",
            Fault::Io => "io",
            Fault::Late => "late",
            Fault::Short => "short",
        }
    }
    /// What call `number` returns. The text ends the number with a bracket, so that 7 is not found in 71.
    fn error(self, number: u64) -> io::Error {
        match self {
            Fault::Full | Fault::Short => io::Error::new(ErrorKind::StorageFull, format!("injected: no space left on the device [call {number}]")),
            Fault::Io | Fault::Late => io::Error::other(format!("injected: input/output error [call {number}]")),
        }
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
    pub const fn name(self) -> &'static str {
        match self {
            After::WorksAgain => "works-again",
            After::KeepsFailing => "keeps-failing",
        }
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

/// An effect on the content of a file.
#[derive(Clone, Debug)]
enum Effect {
    SetLen(u64),
    Write(u64, Vec<u8>),
}

impl Effect {
    fn apply(&self, content: &mut Vec<u8>) {
        match self {
            Effect::SetLen(len) => content.resize(*len as usize, 0),
            Effect::Write(offset, bytes) => {
                let (from, to) = (*offset as usize, *offset as usize + bytes.len());
                if content.len() < to {
                    content.resize(to, 0);
                }
                content[from..to].copy_from_slice(bytes);
            }
        }
    }
}

type Names = BTreeMap<PathBuf, usize>;

/// A change of the directory.
#[derive(Clone, Debug)]
enum NameChange {
    Create(PathBuf, usize),
    /// The file, by number, gets the second name and loses the first.
    Rename(PathBuf, PathBuf, usize),
    Remove(PathBuf),
}

impl NameChange {
    fn apply(&self, names: &mut Names) {
        match self {
            NameChange::Create(path, file) => drop(names.insert(path.clone(), *file)),
            NameChange::Rename(from, to, file) => {
                names.remove(from);
                names.insert(to.clone(), *file);
            }
            NameChange::Remove(path) => drop(names.remove(path)),
        }
    }
}

/// A file: what a program sees, what is durable, and the effects that a sync would make durable.
#[derive(Clone, Debug, Default)]
struct Content {
    seen: Vec<u8>,
    durable: Vec<u8>,
    pending: Vec<Effect>,
}

impl Content {
    fn issue(&mut self, effect: Effect) {
        effect.apply(&mut self.seen);
        self.pending.push(effect);
    }
    /// Makes the pending effects durable, or, when the sync fails, forgets them for good.
    // @spec NC-GYM-CARD-PROOF-940
    fn sync(&mut self, works: bool) {
        for effect in self.pending.drain(..).filter(|_| works) {
            effect.apply(&mut self.durable);
        }
    }
}

/// What strikes the calls being counted.
#[derive(Clone, Copy, Debug)]
enum Strike {
    Inject(Injection),
    KillAfter(u64),
}

/// How much of a call happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Extent {
    Nothing,
    Half,
    Whole,
}

#[derive(Clone, Debug, Default)]
struct State {
    /// Files by number; one without a name stays reachable for who has it open.
    files: Vec<Content>,
    names: Names,
    durable_names: Names,
    pending_names: Vec<NameChange>,
    calls: Vec<CallMade>,
    strike: Option<Strike>,
    returned: Option<String>,
}

fn not_found(path: &Path) -> io::Error {
    io::Error::new(ErrorKind::NotFound, format!("{}: no such file", path.display()))
}

impl State {
    /// What becomes of the call with this number: how much of it happens, and the error it returns.
    // @spec NC-GYM-CARD-PROOF-938, NC-GYM-CARD-PROOF-939
    fn fate(&mut self, number: u64, kind: Kind) -> (Extent, Option<io::Error>) {
        match self.strike {
            Some(Strike::Inject(Injection { call, fault, .. })) if call == number => {
                let error = fault.error(number);
                self.returned = Some(error.to_string());
                let extent = match fault {
                    Fault::Full | Fault::Io => Extent::Nothing,
                    Fault::Short => Extent::Half,
                    Fault::Late => Extent::Whole,
                };
                (extent, Some(error))
            }
            Some(Strike::Inject(Injection { call, fault, after: After::KeepsFailing })) if call < number && kind.changes() => (Extent::Nothing, Some(fault.error(number))),
            Some(Strike::KillAfter(call)) if call <= number => (if call == number { Extent::Whole } else { Extent::Nothing }, Some(io::Error::other("the process was killed"))),
            _ => (Extent::Whole, None),
        }
    }
    /// Makes a call. `effect` is asked for the whole or half of it; a sync is also told that nothing of it happens, since
    /// a failed one leaves its mark.
    fn call<T>(&mut self, made: CallMade, effect: impl FnOnce(&mut State, Extent) -> io::Result<T>) -> io::Result<T> {
        let (number, kind) = (self.calls.len() as u64, made.kind);
        self.calls.push(made);
        let (extent, error) = self.fate(number, kind);
        let killed = matches!(self.strike, Some(Strike::KillAfter(call)) if call < number);
        let syncs = matches!(kind, Kind::SyncData | Kind::SyncDir | Kind::EgressSync | Kind::DlqSync) && !killed;
        let done = (extent != Extent::Nothing || syncs).then(|| effect(self, extent));
        match (error, done) {
            (Some(error), _) => Err(error),
            (None, Some(done)) => done,
            (None, None) => Err(io::Error::other("a call without effect and without error")),
        }
    }
    fn change_names(&mut self, change: NameChange) {
        change.apply(&mut self.names);
        self.pending_names.push(change);
    }
    fn open_or_create(&mut self, path: &Path) -> usize {
        if let Some(&file) = self.names.get(path) {
            return file;
        }
        self.files.push(Content::default());
        let file = self.files.len() - 1;
        self.change_names(NameChange::Create(path.to_owned(), file));
        file
    }
    fn write(&mut self, file: usize, offset: u64, bytes: &[u8], extent: Extent) {
        let kept = if extent == Extent::Half { &bytes[..bytes.len() / 2] } else { bytes };
        if !kept.is_empty() {
            self.files[file].issue(Effect::Write(offset, kept.to_vec()));
        }
    }
}

/// The files. A clone is another handle on the same ones.
#[derive(Clone, Debug, Default)]
pub struct Files {
    state: Arc<Mutex<State>>,
}

impl Files {
    /// No files.
    pub fn new() -> Files {
        Files::default()
    }
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
    fn of(state: State) -> Files {
        Files { state: Arc::new(Mutex::new(state)) }
    }
    /// The storage seam.
    pub fn storage(&self) -> FaultyStorage {
        FaultyStorage { files: self.clone() }
    }
    /// The egress sink.
    pub fn egress(&self) -> FaultySink {
        FaultySink { files: self.clone(), path: EGRESS.into(), open: None, kinds: SinkKinds { push: Kind::EgressPush, sync: Kind::EgressSync, truncate: Kind::EgressTruncate, len: Kind::EgressLen } }
    }
    /// The DLQ sink.
    pub fn dlq(&self) -> FaultySink {
        FaultySink { files: self.clone(), path: DLQ.into(), open: None, kinds: SinkKinds { push: Kind::DlqPush, sync: Kind::DlqSync, truncate: Kind::DlqTruncate, len: Kind::DlqLen } }
    }
    fn count_from_here(&self, strike: Option<Strike>) {
        let mut state = self.lock();
        state.calls.clear();
        state.returned = None;
        state.strike = strike;
    }
    /// Numbers the calls from 0 from here on and makes one of them fail, or none.
    pub fn inject(&self, injection: Option<Injection>) {
        self.count_from_here(injection.map(Strike::Inject));
    }
    /// Numbers the calls from 0 from here on. After the effect of `call` the process is dead: that call and every later
    /// one fail, without a further effect.
    pub fn kill_after(&self, call: u64) {
        self.count_from_here(Some(Strike::KillAfter(call)));
    }
    /// The calls since the numbering began.
    pub fn calls(&self) -> Vec<CallMade> {
        self.lock().calls.clone()
    }
    /// The text of the injected error, once its call has returned it.
    // @spec NC-GYM-CARD-PROOF-1115
    pub fn returned(&self) -> Option<String> {
        self.lock().returned.clone()
    }
    /// The files as the next process finds them on a machine that kept running. What a sync could still make durable, it
    /// still can; what a failed one left behind stays lost.
    // @spec NC-GYM-CARD-PROOF-940
    pub fn next_process(&self) -> Files {
        Files::of(State { calls: Vec::new(), strike: None, returned: None, ..self.lock().clone() })
    }
    /// The files after a power cut that loses every effect that is not durable.
    pub fn after_power_cut(&self) -> Files {
        let state = self.lock();
        let files = state.files.iter().map(|f| Content { seen: f.durable.clone(), durable: f.durable.clone(), pending: Vec::new() }).collect();
        Files::of(State { files, names: state.durable_names.clone(), durable_names: state.durable_names.clone(), ..State::default() })
    }
    /// The bytes a program sees at `path`.
    pub fn read(&self, path: &Path) -> Option<Vec<u8>> {
        let state = self.lock();
        state.names.get(path).map(|&file| state.files[file].seen.clone())
    }
    /// The durable bytes at `path`; `None` when its name is not durable.
    pub fn durable(&self, path: &Path) -> Option<Vec<u8>> {
        let state = self.lock();
        state.durable_names.get(path).map(|&file| state.files[file].durable.clone())
    }
    /// Appends bytes that are durable at once, as an earlier life left them. For a file without unsynced effects.
    pub fn append_durable(&self, path: &Path, bytes: &[u8]) {
        let mut state = self.lock();
        if let Some(&file) = state.names.get(path) {
            state.files[file].seen.extend_from_slice(bytes);
            state.files[file].durable.extend_from_slice(bytes);
        }
    }
}

/// The storage seam of [`Files`].
#[derive(Clone, Debug)]
pub struct FaultyStorage {
    files: Files,
}

/// An open file. It follows the file across a rename.
#[derive(Clone, Debug)]
pub struct FaultyFile {
    file: usize,
    path: PathBuf,
}

impl FaultyStorage {
    fn call<T>(&mut self, kind: Kind, path: &Path, effect: impl FnOnce(&mut State, Extent) -> io::Result<T>) -> io::Result<T> {
        self.files.lock().call(CallMade { kind, path: path.to_owned(), offset: 0, len: 0 }, effect)
    }
}

impl Storage for FaultyStorage {
    type File = FaultyFile;

    fn open(&mut self, path: &Path, mode: OpenMode) -> io::Result<FaultyFile> {
        let kind = match mode {
            OpenMode::Read => Kind::OpenRead,
            OpenMode::ReadWrite => Kind::OpenRewrite,
            OpenMode::CreateTruncate => Kind::OpenCreate,
        };
        self.call(kind, path, |state, _| {
            let file = if mode == OpenMode::CreateTruncate {
                let file = state.open_or_create(path);
                if !state.files[file].seen.is_empty() {
                    state.files[file].issue(Effect::SetLen(0));
                }
                file
            } else {
                *state.names.get(path).ok_or_else(|| not_found(path))?
            };
            Ok(FaultyFile { file, path: path.to_owned() })
        })
    }
    fn exists(&mut self, path: &Path) -> io::Result<bool> {
        self.call(Kind::Exists, path, |state, _| Ok(state.names.contains_key(path)))
    }
    fn len(&mut self, f: &mut FaultyFile) -> io::Result<u64> {
        self.call(Kind::Len, &f.path, |state, _| Ok(state.files[f.file].seen.len() as u64))
    }
    fn set_len(&mut self, f: &mut FaultyFile, len: u64) -> io::Result<()> {
        self.call(Kind::SetLen, &f.path, |state, _| {
            state.files[f.file].issue(Effect::SetLen(len));
            Ok(())
        })
    }
    fn write_at(&mut self, f: &mut FaultyFile, offset: u64, buf: &[u8]) -> io::Result<()> {
        let made = CallMade { kind: Kind::WriteAt, path: f.path.clone(), offset, len: buf.len() as u64 };
        self.files.lock().call(made, |state, extent| {
            state.write(f.file, offset, buf, extent);
            Ok(())
        })
    }
    fn read_at(&mut self, f: &mut FaultyFile, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        self.call(Kind::ReadAt, &f.path, |state, _| {
            let from = offset as usize;
            let bytes = state.files[f.file].seen.get(from..from + buf.len()).ok_or_else(|| io::Error::from(ErrorKind::UnexpectedEof))?;
            buf.copy_from_slice(bytes);
            Ok(())
        })
    }
    fn sync_data(&mut self, f: &mut FaultyFile) -> io::Result<()> {
        self.call(Kind::SyncData, &f.path, |state, extent| {
            state.files[f.file].sync(extent == Extent::Whole);
            Ok(())
        })
    }
    fn start_writeback(&mut self, f: &mut FaultyFile) -> io::Result<()> {
        self.call(Kind::StartWriteback, &f.path, |_, _| Ok(()))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.call(Kind::Rename, to, |state, _| {
            let file = *state.names.get(from).ok_or_else(|| not_found(from))?;
            state.change_names(NameChange::Rename(from.to_owned(), to.to_owned(), file));
            Ok(())
        })
    }
    /// All files are in one directory. A failed sync forgets the pending names, as that of a file its effects.
    // @spec NC-GYM-CARD-PROOF-940
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        self.call(Kind::SyncDir, dir, |state, extent| {
            for change in std::mem::take(&mut state.pending_names) {
                if extent == Extent::Whole {
                    change.apply(&mut state.durable_names);
                }
            }
            Ok(())
        })
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.call(Kind::Remove, path, |state, _| {
            if !state.names.contains_key(path) {
                return Err(not_found(path));
            }
            state.change_names(NameChange::Remove(path.to_owned()));
            Ok(())
        })
    }
}

/// The kinds of the calls of one sink.
#[derive(Clone, Copy, Debug)]
struct SinkKinds {
    push: Kind,
    sync: Kind,
    truncate: Kind,
    len: Kind,
}

/// A sink over a file of [`Files`]. It creates its file at the first push, `sync` or `truncate`, as `FileSink` does.
#[derive(Clone, Debug)]
pub struct FaultySink {
    files: Files,
    path: PathBuf,
    /// The number of its file, once it is open.
    open: Option<usize>,
    kinds: SinkKinds,
}

const RECORD: u64 = 128;

impl FaultySink {
    fn call<T>(&mut self, kind: Kind, len: u64, effect: impl FnOnce(&mut State, usize, u64, Extent) -> T) -> Result<T, NcError> {
        let (path, open) = (&self.path, &mut self.open);
        let mut state = self.files.lock();
        let known = open.or_else(|| state.names.get(path).copied());
        let end = known.map_or(0, |file| state.files[file].seen.len() as u64);
        let made = CallMade { kind, path: path.clone(), offset: if len > 0 { end } else { 0 }, len };
        let done = state.call(made, |state, extent| {
            let file = *open.get_or_insert_with(|| state.open_or_create(path));
            Ok(effect(state, file, end, extent))
        });
        done.map_err(|e| NcError::io(path.display(), e))
    }
}

impl Sink for FaultySink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        if recs.is_empty() {
            return Ok(());
        }
        let bytes: &[u8] = bytemuck::cast_slice(recs);
        self.call(self.kinds.push, bytes.len() as u64, |state, file, end, extent| state.write(file, end, bytes, extent))
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.call(self.kinds.sync, 0, |state, file, end, extent| {
            state.files[file].sync(extent == Extent::Whole);
            end / RECORD
        })
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.call(self.kinds.truncate, 0, |state, file, _, _| state.files[file].issue(Effect::SetLen(record_count * RECORD)))
    }
    fn len_records(&self) -> Result<u64, NcError> {
        let made = CallMade { kind: self.kinds.len, path: self.path.clone(), offset: 0, len: 0 };
        let done = self.files.lock().call(made, |state, _| {
            let file = self.open.or_else(|| state.names.get(&self.path).copied());
            Ok(file.map_or(0, |file| state.files[file].seen.len() as u64 / RECORD))
        });
        done.map_err(|e| NcError::io(self.path.display(), e))
    }
}
