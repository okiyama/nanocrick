// lane: proof-sim
//! A file system in memory behind the `Storage` and `Sink` seams that knows what was synced (`proof-design.md` §6.4).

use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::{NcError, Sink, WireRecord};
use nc_abi::bytemuck;
use nc_datagen::SplitMix64;
use nc_dst::world::{Method, Mode};
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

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
    /// Every one but the creations of the files with these paths (PROOF-355).
    ButCreations(&'static [&'static str]),
}

/// A call after which the power can fail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    /// A call of the storage seam, with the path it names.
    Storage(Method, PathBuf),
    /// A `sync` of the sink with this path.
    SinkSync(PathBuf),
    /// A `push` of at least one record to it.
    SinkPush(PathBuf),
    /// A `truncate` of it.
    SinkTruncate(PathBuf),
}

/// What a power cut took and what it spared of the effects no sync had covered, read off the files and names left.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Loss {
    /// The files whose content is not what the running program saw, by the names it saw.
    pub content: Vec<PathBuf>,
    /// The sinks that lack a record which a push of the running program wrote, by the same names.
    pub pushed: Vec<PathBuf>,
    /// The directory is not as the running program saw it.
    pub names: bool,
    /// Some file's content is not what was durable: an unsynced effect on it was kept.
    pub content_kept: bool,
    /// The directory is not what was durable.
    pub names_kept: bool,
}

/// An effect on the content of a file.
#[derive(Clone, Debug)]
enum Effect {
    SetLen(u64),
    /// One page piece of a write.
    Piece(u64, Vec<u8>),
}

impl Effect {
    // @spec NC-GYM-CARD-PROOF-510
    fn apply(&self, content: &mut Vec<u8>) {
        match self {
            Effect::SetLen(len) => content.resize(*len as usize, 0),
            Effect::Piece(offset, bytes) => {
                let (from, to) = (*offset as usize, *offset as usize + bytes.len());
                if content.len() < to {
                    content.resize(to, 0);
                }
                content[from..to].copy_from_slice(bytes);
            }
        }
    }
}

/// A change of the directory.
#[derive(Clone, Debug)]
enum NameChange {
    Create(PathBuf, usize),
    /// The file, by number, gets the second name and loses the first.
    Rename(PathBuf, PathBuf, usize),
    Remove(PathBuf),
}

type Names = BTreeMap<PathBuf, usize>;

impl NameChange {
    // @spec NC-GYM-CARD-PROOF-511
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

/// A file: what a program sees, what is durable, and the effects between the two in the order of their issue.
#[derive(Clone, Debug, Default)]
struct Content {
    seen: Vec<u8>,
    durable: Vec<u8>,
    pending: Vec<Effect>,
    /// The bytes that pushes wrote, synced or not.
    pushed: Vec<Range<usize>>,
}

impl Content {
    fn durable(bytes: Vec<u8>) -> Content {
        Content { seen: bytes.clone(), durable: bytes, ..Content::default() }
    }
    /// Whether a file with the bytes `left` lacks a record that a push wrote and that this one holds.
    fn lacks_pushed(&self, left: &[u8]) -> bool {
        self.pushed.iter().filter_map(|range| Some((range, self.seen.get(range.clone())?))).any(|(range, bytes)| left.get(range.clone()) != Some(bytes))
    }
    fn issue(&mut self, effect: Effect) {
        effect.apply(&mut self.seen);
        self.pending.push(effect);
    }
    /// A write, split at the page boundaries of the file.
    fn write(&mut self, mut offset: u64, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            let (piece, rest) = bytes.split_at(bytes.len().min((PAGE - offset % PAGE) as usize));
            self.issue(Effect::Piece(offset, piece.to_vec()));
            offset += piece.len() as u64;
            bytes = rest;
        }
    }
    fn sync(&mut self) {
        self.durable.clone_from(&self.seen);
        self.pending.clear();
    }
}

#[derive(Debug)]
struct State {
    syncs: Syncs,
    /// Files by number; one without a name stays reachable for who has it open.
    files: Vec<Content>,
    names: Names,
    durable_names: Names,
    pending_names: Vec<NameChange>,
    calls: Vec<Call>,
    cut_at: Option<u64>,
    cut: bool,
}

/// What every call after the power failed returns, the one it failed at included.
fn power_cut() -> io::Error {
    io::Error::other("the power was cut")
}

fn not_found(path: &Path) -> io::Error {
    io::Error::new(ErrorKind::NotFound, format!("{}: no such file", path.display()))
}

impl State {
    /// Makes a counted call: it takes effect, then the power fails if this is the call to cut after.
    // @spec NC-GYM-CARD-PROOF-349, NC-GYM-CARD-PROOF-770
    fn call<T>(&mut self, call: Call, effect: impl FnOnce(&mut State) -> io::Result<T>) -> io::Result<T> {
        if self.cut {
            return Err(power_cut());
        }
        let number = self.calls.len() as u64;
        self.calls.push(call);
        let done = effect(self);
        if self.cut_at == Some(number) {
            self.cut = true;
            return Err(power_cut());
        }
        done
    }
    fn change_names(&mut self, change: NameChange) {
        change.apply(&mut self.names);
        self.pending_names.push(change);
    }
    /// The number of the file at `path`, which is created when it is missing.
    fn open_or_create(&mut self, path: &Path) -> usize {
        if let Some(&file) = self.names.get(path) {
            return file;
        }
        self.files.push(Content::default());
        let file = self.files.len() - 1;
        self.change_names(NameChange::Create(path.to_owned(), file));
        file
    }
    // @spec NC-GYM-CARD-PROOF-344
    fn sync_file(&mut self, file: usize) {
        if self.syncs == Syncs::Honest {
            self.files[file].sync();
        }
    }
}

/// The file system. A clone is another handle on the same files.
#[derive(Clone, Debug)]
pub struct LostWrites {
    state: Arc<Mutex<State>>,
}

impl LostWrites {
    /// No files, and no call to cut after.
    pub fn new(syncs: Syncs) -> LostWrites {
        LostWrites::with(syncs, Vec::new(), Names::new())
    }
    /// These files, all durable.
    fn with(syncs: Syncs, files: Vec<Content>, names: Names) -> LostWrites {
        let state = State { syncs, files, durable_names: names.clone(), names, pending_names: Vec::new(), calls: Vec::new(), cut_at: None, cut: false };
        LostWrites { state: Arc::new(Mutex::new(state)) }
    }
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// Its storage seam.
    pub fn storage(&self) -> LostStorage {
        LostStorage { files: self.clone() }
    }
    /// The sink at `path`, which creates its file at the first push, `sync` or `truncate`, as `FileSink` does.
    pub fn sink(&self, path: &Path) -> LostSink {
        LostSink { files: self.clone(), path: path.to_owned(), open: None }
    }
    /// Counts calls from 0 from here on. After call `cut` has taken effect every later one fails.
    pub fn count_calls(&self, cut: Option<u64>) {
        let mut state = self.lock();
        state.calls.clear();
        state.cut_at = cut;
    }
    /// The calls counted.
    pub fn calls(&self) -> Vec<Call> {
        self.lock().calls.clone()
    }
    /// Whether the power has failed.
    pub fn is_cut(&self) -> bool {
        self.lock().cut
    }
    /// The file system as the next start finds it when the power fails now. Everything in it is durable.
    // @spec NC-GYM-CARD-PROOF-344, NC-GYM-CARD-PROOF-345, NC-GYM-CARD-PROOF-346, NC-GYM-CARD-PROOF-347, NC-GYM-CARD-PROOF-509
    pub fn after_cut(&self, keep: Keep) -> LostWrites {
        let state = self.lock();
        let mut draws = SplitMix64::new(if let Keep::Seeded(seed) = keep { seed } else { 0 });
        let mut kept = || match keep {
            Keep::Nothing => false,
            Keep::Everything | Keep::ButCreations(_) => true,
            Keep::Seeded(_) => draws.next() >> 63 == 1,
        };
        let mut files = Vec::with_capacity(state.files.len());
        for file in &state.files {
            let mut content = file.durable.clone();
            for effect in &file.pending {
                if kept() {
                    effect.apply(&mut content);
                }
            }
            files.push(Content::durable(content));
        }
        let mut names = state.durable_names.clone();
        for change in &state.pending_names {
            let excepted = matches!((keep, change), (Keep::ButCreations(paths), NameChange::Create(path, _)) if paths.iter().any(|p| Path::new(p) == path));
            if kept() && !excepted {
                change.apply(&mut names);
            }
        }
        LostWrites::with(state.syncs, files, names)
    }
    /// What the cut that left `left` of this file system took and spared.
    // @spec NC-GYM-CARD-PROOF-776
    pub fn loss(&self, left: &LostWrites) -> Loss {
        let (state, left) = (self.lock(), left.lock());
        let name = |file: usize| state.names.iter().find(|(_, &f)| f == file).map_or_else(|| PathBuf::from("a file without a name"), |(path, _)| path.clone());
        let pairs = || state.files.iter().zip(&left.files).enumerate();
        Loss {
            content: pairs().filter(|(_, (was, is))| was.seen != is.seen).map(|(file, _)| name(file)).collect(),
            pushed: pairs().filter(|(_, (was, is))| was.lacks_pushed(&is.seen)).map(|(file, _)| name(file)).collect(),
            names: state.names != left.names,
            content_kept: pairs().any(|(_, (was, is))| was.durable != is.seen),
            names_kept: state.durable_names != left.names,
        }
    }
    /// Appends bytes that are durable at once to the file at `path`: what an earlier life left there.
    pub fn append_durable(&self, path: &Path, bytes: &[u8]) {
        let mut state = self.lock();
        let Some(&file) = state.names.get(path) else { return };
        let content = &mut state.files[file];
        content.seen.extend_from_slice(bytes);
        content.durable.extend_from_slice(bytes);
    }
    /// Puts bytes that are durable at once in place of the file at `path`.
    pub fn replace_durable(&self, _path: &Path, _bytes: &[u8]) {
        todo!("PROOF-1120")
    }
    /// Removes a name, durably.
    pub fn remove_durable(&self, _path: &Path) {
        todo!("PROOF-1120")
    }
    /// Makes the `sync` of the sink at `path` with this number, counted from 0 from here on, cover nothing.
    pub fn forget_sync(&self, _path: &Path, _number: u64) {
        todo!("PROOF-1120")
    }
    /// Makes every effect durable at once from here on.
    pub fn all_durable(&self) {
        todo!("PROOF-1120")
    }
    /// Whether a cut now could lose anything.
    pub fn at_stake(&self) -> bool {
        let state = self.lock();
        !state.pending_names.is_empty() || state.files.iter().any(|f| !f.pending.is_empty())
    }
    /// The bytes of the file at `path` as a running program sees them.
    pub fn read(&self, path: &Path) -> Option<Vec<u8>> {
        let state = self.lock();
        state.names.get(path).map(|&file| state.files[file].seen.clone())
    }
    /// The names of all files, sorted.
    pub fn names(&self) -> Vec<PathBuf> {
        self.lock().names.keys().cloned().collect()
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
    file: usize,
    /// The path it was opened with.
    pub path: PathBuf,
}

impl LostStorage {
    fn call<T>(&mut self, method: Method, path: &Path, effect: impl FnOnce(&mut State) -> io::Result<T>) -> io::Result<T> {
        self.files.lock().call(Call::Storage(method, path.to_owned()), effect)
    }
}

impl Storage for LostStorage {
    type File = LostFile;

    fn open(&mut self, path: &Path, mode: OpenMode) -> io::Result<LostFile> {
        let logged = match mode {
            OpenMode::Read => Mode::Read,
            OpenMode::ReadWrite => Mode::ReadWrite,
            OpenMode::CreateTruncate => Mode::CreateTruncate,
        };
        self.call(Method::Open(logged), path, |state| {
            let file = if mode == OpenMode::CreateTruncate {
                let file = state.open_or_create(path);
                if !state.files[file].seen.is_empty() {
                    state.files[file].issue(Effect::SetLen(0));
                }
                file
            } else {
                *state.names.get(path).ok_or_else(|| not_found(path))?
            };
            Ok(LostFile { file, path: path.to_owned() })
        })
    }
    fn exists(&mut self, path: &Path) -> io::Result<bool> {
        self.call(Method::Exists, path, |state| Ok(state.names.contains_key(path)))
    }
    fn len(&mut self, f: &mut LostFile) -> io::Result<u64> {
        self.call(Method::Len, &f.path, |state| Ok(state.files[f.file].seen.len() as u64))
    }
    fn set_len(&mut self, f: &mut LostFile, len: u64) -> io::Result<()> {
        self.call(Method::SetLen, &f.path, |state| {
            state.files[f.file].issue(Effect::SetLen(len));
            Ok(())
        })
    }
    fn write_at(&mut self, f: &mut LostFile, offset: u64, buf: &[u8]) -> io::Result<()> {
        self.call(Method::WriteAt, &f.path, |state| {
            state.files[f.file].write(offset, buf);
            Ok(())
        })
    }
    fn read_at(&mut self, f: &mut LostFile, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        self.call(Method::ReadAt, &f.path, |state| {
            let from = offset as usize;
            let bytes = state.files[f.file].seen.get(from..from + buf.len()).ok_or_else(|| io::Error::from(ErrorKind::UnexpectedEof))?;
            buf.copy_from_slice(bytes);
            Ok(())
        })
    }
    fn sync_data(&mut self, f: &mut LostFile) -> io::Result<()> {
        self.call(Method::SyncData, &f.path, |state| {
            state.sync_file(f.file);
            Ok(())
        })
    }
    // @spec NC-GYM-CARD-PROOF-348
    fn start_writeback(&mut self, f: &mut LostFile) -> io::Result<()> {
        self.call(Method::StartWriteback, &f.path, |_| Ok(()))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.call(Method::Rename(to.to_owned()), from, |state| {
            let file = *state.names.get(from).ok_or_else(|| not_found(from))?;
            state.change_names(NameChange::Rename(from.to_owned(), to.to_owned(), file));
            Ok(())
        })
    }
    /// All files are in one directory.
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        self.call(Method::SyncDir, dir, |state| {
            state.durable_names.clone_from(&state.names);
            state.pending_names.clear();
            Ok(())
        })
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.call(Method::Remove, path, |state| {
            if !state.names.contains_key(path) {
                return Err(not_found(path));
            }
            state.change_names(NameChange::Remove(path.to_owned()));
            Ok(())
        })
    }
}

/// A sink over a file of [`LostWrites`].
#[derive(Clone, Debug)]
pub struct LostSink {
    files: LostWrites,
    path: PathBuf,
    /// The number of its file, once it is open.
    open: Option<usize>,
}

const RECORD: u64 = 128;

impl LostSink {
    /// Makes a counted call on the file, which it opens first when it is not open.
    fn with_file<T>(&mut self, call: fn(PathBuf) -> Call, effect: impl FnOnce(&mut State, usize) -> T) -> Result<T, NcError> {
        let (path, open) = (&self.path, &mut self.open);
        let done = self.files.lock().call(call(path.clone()), |state| {
            let file = *open.get_or_insert_with(|| state.open_or_create(path));
            Ok(effect(state, file))
        });
        done.map_err(|e| NcError::io(self.path.display(), e))
    }
}

impl Sink for LostSink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        if recs.is_empty() {
            return Ok(());
        }
        self.with_file(Call::SinkPush, |state, file| {
            let end = state.files[file].seen.len() as u64;
            let bytes: &[u8] = bytemuck::cast_slice(recs);
            state.files[file].write(end, bytes);
            state.files[file].pushed.push(end as usize..end as usize + bytes.len());
        })
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.with_file(Call::SinkSync, |state, file| {
            state.sync_file(file);
            state.files[file].seen.len() as u64 / RECORD
        })
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.with_file(Call::SinkTruncate, |state, file| state.files[file].issue(Effect::SetLen(record_count * RECORD)))
    }
    fn len_records(&self) -> Result<u64, NcError> {
        let state = self.files.lock();
        if state.cut {
            return Err(NcError::io(self.path.display(), power_cut()));
        }
        let file = self.open.or_else(|| state.names.get(&self.path).copied());
        Ok(file.map_or(0, |file| state.files[file].seen.len() as u64 / RECORD))
    }
}
