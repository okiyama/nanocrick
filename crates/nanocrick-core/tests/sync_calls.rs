//! What the file sinks and `FsStorage` ask of the kernel (runtime-design §5 and characteristic C11; state-design §5).
//! A process that is killed loses nothing the kernel holds, synced or not, so neither a kill nor a probe at the `Sink`
//! seam shows a sync that is left out. This binary therefore defines `fsync` and `fdatasync` itself: the linker resolves
//! the standard library's references to them here. Each call is noted with the file behind its descriptor and then made,
//! or refused with `EIO` when a test asked for that. Notes are filed by path, and every test works in a directory of its
//! own, so the tests may run side by side.
//!
//! The checks of a file sink run over `FileSink` and over sinks with a planted defect (`Plant`), each of which has to
//! fail the check that is meant for it.
#![cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod common;
use common::storage::{MemStorage, Recording};
use common::*;
use nc_core::nc_abi::{bytemuck, layout, profile, status, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::{Algebra, FileSink, FileSource, OpInfo, Operator, Pipeline, PipelineBuilder, Sink, SlotRef, StopReason, Verdict, EMIT, PASS};
use nc_core::savepoint::validate_bytes;
use nc_core::NcError;
use std::ffi::{c_int, c_long};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Once};

// ---------------------------------------------------------------- the calls

#[cfg(target_arch = "x86_64")]
const NUMBERS: [c_long; 2] = [74, 75];
#[cfg(target_arch = "aarch64")]
const NUMBERS: [c_long; 2] = [82, 83];
const EIO: c_int = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Call {
    Fsync,
    Fdatasync,
}

#[derive(Clone, Debug)]
struct Note {
    call: Call,
    file: PathBuf,
    refused: bool,
}

static NOTES: Mutex<Vec<Note>> = Mutex::new(Vec::new());
/// Calls to refuse, each once: a caller that tries again succeeds, as it can on a real kernel.
static REFUSE: Mutex<Vec<(Call, PathBuf)>> = Mutex::new(Vec::new());

extern "C" {
    fn syscall(number: c_long, ...) -> c_long;
    fn __errno_location() -> *mut c_int;
}

fn noted(call: Call, fd: c_int) -> c_int {
    let Ok(file) = std::fs::read_link(format!("/proc/self/fd/{fd}")) else {
        // SAFETY: the call takes a descriptor and no memory; the kernel answers a bad one with an error.
        return unsafe { syscall(NUMBERS[call as usize], fd) } as c_int;
    };
    let refused = {
        let mut refuse = REFUSE.lock().unwrap();
        let hit = refuse.iter().position(|(c, f)| (*c, f) == (call, &file));
        hit.map(|i| refuse.remove(i)).is_some()
    };
    NOTES.lock().unwrap().push(Note { call, file, refused });
    if refused {
        // SAFETY: the C library's pointer to this thread's `errno`, always valid.
        unsafe { *__errno_location() = EIO };
        return -1;
    }
    // SAFETY: as above.
    unsafe { syscall(NUMBERS[call as usize], fd) as c_int }
}

/// In the place of the C library's.
#[no_mangle]
pub extern "C" fn fsync(fd: c_int) -> c_int {
    noted(Call::Fsync, fd)
}

/// In the place of the C library's.
#[no_mangle]
pub extern "C" fn fdatasync(fd: c_int) -> c_int {
    noted(Call::Fdatasync, fd)
}

/// The calls on `root` and below it since the last time, as `fdatasync o/s.bin` or `refused fsync o`.
fn calls(root: &Path) -> Vec<String> {
    let mut notes = NOTES.lock().unwrap();
    let (here, others) = std::mem::take(&mut *notes).into_iter().partition(|n| n.file.starts_with(root));
    *notes = others;
    let text = |n: Note| {
        let call = if n.call == Call::Fsync { "fsync" } else { "fdatasync" };
        format!("{}{call} {}", if n.refused { "refused " } else { "" }, n.file.strip_prefix(root).unwrap().display())
    };
    Vec::<Note>::into_iter(here).map(text).collect()
}

fn refuse_once(call: Call, file: &Path) {
    REFUSE.lock().unwrap().push((call, file.to_path_buf()));
}

/// A fresh directory with these subdirectories, its path free of links. The first call proves that the standard
/// library's syncs come through this binary, and that a refused one is an error: without that, a toolchain that binds
/// them elsewhere would look like a sink that syncs nothing.
fn root(name: &str, dirs: &[&str]) -> PathBuf {
    static CONTROL: Once = Once::new();
    let fresh = |name: &str| tmpdir(name).canonicalize().unwrap();
    CONTROL.call_once(|| {
        let root = fresh("control");
        let own = File::create(root.join("own")).unwrap();
        own.sync_data().unwrap();
        own.sync_all().unwrap();
        refuse_once(Call::Fsync, &root.join("own"));
        assert_eq!(own.sync_all().unwrap_err().raw_os_error(), Some(EIO));
        own.sync_all().unwrap();
        assert_eq!(calls(&root), ["fdatasync own", "fsync own", "refused fsync own", "fsync own"], "the standard library's syncs do not come through this binary");
    });
    let root = fresh(name);
    for dir in dirs {
        std::fs::create_dir(root.join(dir)).unwrap();
    }
    root
}

// ---------------------------------------------------------------- the sinks under test

/// One defect of a file sink that is otherwise as runtime-design §5 describes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plant {
    None,
    NoDataSync,
    NoDataSyncWhenNothingWasPushed,
    FsyncInPlaceOfFdatasync,
    NoDirectorySync,
    DirectorySyncOnlyWhenCreated,
    DirectoryBeforeFile,
    DirectorySyncEveryTime,
    DirectoryErrorSwallowed,
    ErrorNamesNothing,
    DirectoryOfTheLink,
    DirectoryResolvedAtSync,
    /// The directory counts as synced before the attempt, so the `sync` after a refused one skips it and succeeds.
    DoneMarkTooEarly,
    TriesAgainAfterAFailure,
    PushesAfterAFailure,
    UnreadableDirectoryIgnored,
    UnreadableDirectoryReportedAtSync,
}

struct Planted {
    plant: Plant,
    path: PathBuf,
    file: File,
    created: bool,
    directory: PathBuf,
    /// The directory, until it is synced.
    unsynced: Option<std::io::Result<File>>,
    records: u64,
    pushed: bool,
    failed: bool,
}

impl Planted {
    fn open(plant: Plant, path: &Path) -> Result<Planted, NcError> {
        let created = !path.exists();
        let file = OpenOptions::new().append(true).create(true).open(path).map_err(|e| NcError::io(path.display(), e))?;
        let records = file.metadata().unwrap().len() / 128;
        let directory = path.canonicalize().unwrap().parent().unwrap().to_path_buf();
        let unsynced = match File::open(&directory) {
            Err(e) if plant != Plant::UnreadableDirectoryIgnored && plant != Plant::UnreadableDirectoryReportedAtSync => return Err(NcError::io(directory.display(), e)),
            Err(_) if plant == Plant::UnreadableDirectoryIgnored => None,
            opened => Some(opened),
        };
        Ok(Planted { plant, path: path.to_path_buf(), file, created, directory, unsynced, records, pushed: false, failed: false })
    }
    fn error(&self, what: &Path, e: std::io::Error) -> NcError {
        if self.plant == Plant::ErrorNamesNothing {
            return NcError::io("sink", e);
        }
        NcError::io(what.display(), e)
    }
    fn sync_file(&mut self) -> Result<(), NcError> {
        let done = match self.plant {
            Plant::NoDataSync => Ok(()),
            Plant::NoDataSyncWhenNothingWasPushed if !self.pushed => Ok(()),
            Plant::FsyncInPlaceOfFdatasync => self.file.sync_all(),
            _ => self.file.sync_data(),
        };
        self.pushed = false;
        done.map_err(|e| self.error(&self.path, e))
    }
    fn sync_directory(&mut self) -> Result<(), NcError> {
        if self.plant == Plant::NoDirectorySync || (self.plant == Plant::DirectorySyncOnlyWhenCreated && !self.created) {
            return Ok(());
        }
        let Some(opened) = self.unsynced.take() else { return Ok(()) };
        let elsewhere = |file: PathBuf| {
            let dir = file.parent().unwrap();
            File::open(if dir.as_os_str().is_empty() { Path::new(".") } else { dir })
        };
        let opened = match self.plant {
            Plant::DirectoryOfTheLink => elsewhere(self.path.clone()),
            Plant::DirectoryResolvedAtSync => self.path.canonicalize().and_then(elsewhere),
            _ => opened,
        };
        let done = opened.and_then(|dir| {
            let done = dir.sync_all();
            if self.plant == Plant::DirectorySyncEveryTime || (done.is_err() && self.plant != Plant::DoneMarkTooEarly) {
                self.unsynced = Some(Ok(dir));
            }
            done
        });
        if self.plant == Plant::DirectoryErrorSwallowed {
            return Ok(());
        }
        done.map_err(|e| self.error(&self.directory, e))
    }
    fn refused(&self) -> NcError {
        NcError::new("NC-E-IO", format!("{}: an earlier sync failed", self.path.display()))
    }
}

impl Sink for Planted {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        if self.failed && self.plant != Plant::PushesAfterAFailure {
            return Err(self.refused());
        }
        self.file.write_all(bytemuck::cast_slice(recs)).map_err(|e| NcError::io(self.path.display(), e))?;
        self.records += recs.len() as u64;
        self.pushed |= !recs.is_empty();
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        if self.failed {
            return Err(self.refused());
        }
        let done = if self.plant == Plant::DirectoryBeforeFile {
            self.sync_directory().and_then(|()| self.sync_file())
        } else {
            let file = self.sync_file();
            if file.is_err() && self.plant == Plant::DoneMarkTooEarly {
                self.failed = true;
            }
            file.and_then(|()| self.sync_directory())
        };
        if done.is_err() && !matches!(self.plant, Plant::TriesAgainAfterAFailure | Plant::DoneMarkTooEarly) {
            self.failed = true;
        }
        done.map(|()| self.records)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.records = record_count;
        self.file.set_len(record_count * 128).map_err(|e| NcError::io(self.path.display(), e))
    }
    fn len_records(&self) -> Result<u64, NcError> {
        Ok(self.records)
    }
}

/// A sink under test: how to open it at a path.
#[derive(Clone, Copy, Debug)]
enum Subject {
    Open,
    OpenLazy,
    Planted(Plant),
}

impl Subject {
    fn open(self, path: &Path) -> Result<Box<dyn Sink>, NcError> {
        Ok(match self {
            Subject::Open => Box::new(FileSink::open(path)?),
            Subject::OpenLazy => Box::new(FileSink::open_lazy(path)?),
            Subject::Planted(plant) => Box::new(Planted::open(plant, path)?),
        })
    }
}

// ---------------------------------------------------------------- the checks of a file sink

/// `Err` says what is wrong with the sink.
type Checked = Result<(), String>;
type Check = fn(Subject) -> Checked;

fn same<T: PartialEq + std::fmt::Debug>(what: &str, is: T, want: T) -> Checked {
    if is == want { Ok(()) } else { Err(format!("{what}: is {is:?}, want {want:?}")) }
}

/// `done` failed with `NC-E-IO` and names `file`; a directory is told from the files in it.
fn io_error<T>(what: &str, done: Result<T, NcError>, file: Option<&Path>) -> Checked {
    let Err(e) = done else { return Err(format!("{what}: succeeded")) };
    same(what, (e.code, e.exit_code), ("NC-E-IO", 74))?;
    match file {
        Some(file) if !e.detail.contains(&file.display().to_string()) => Err(format!("{what}: {:?} does not name {}", e.detail, file.display())),
        Some(file) if file.is_dir() && e.detail.contains("s.bin") => Err(format!("{what}: {:?} names the file, not its directory", e.detail)),
        _ => Ok(()),
    }
}

fn every_sync_is_one_fdatasync_of_the_file(subject: Subject) -> Checked {
    let root = root("data-sync", &["o"]);
    let mut sink = subject.open(&root.join("o/s.bin")).unwrap();
    for (push, count) in [(1u64, 1), (0, 1), (2, 3)] {
        let recs: Vec<WireRecord> = (0..push).map(|i| data(i + 1, 0)).collect();
        sink.push(&recs).unwrap();
        same("the count", sink.sync().map_err(|e| e.detail), Ok(count))?;
        let on_file: Vec<String> = calls(&root).into_iter().filter(|c| c.ends_with("o/s.bin")).collect();
        same(&format!("the calls on the file after a push of {push}"), on_file, vec!["fdatasync o/s.bin".to_owned()])?;
    }
    Ok(())
}

fn the_first_sync_syncs_the_file_and_then_its_directory(subject: Subject) -> Checked {
    for found in [false, true] {
        let root = root("directory-sync", &["o"]);
        if found {
            write_records(&root.join("o/s.bin"), &[data(1, 0)]);
        }
        let mut sink = subject.open(&root.join("o/s.bin")).unwrap();
        sink.push(&[data(2, 0)]).unwrap();
        same("the count", sink.sync().map_err(|e| e.detail), Ok(1 + found as u64))?;
        same(&format!("the calls of the first sync, file found: {found}"), calls(&root), vec!["fdatasync o/s.bin".to_owned(), "fsync o".to_owned()])?;
    }
    Ok(())
}

fn the_directory_is_synced_once(subject: Subject) -> Checked {
    let root = root("directory-once", &["o"]);
    let mut sink = subject.open(&root.join("o/s.bin")).unwrap();
    for i in 1..=4 {
        sink.push(&[data(i, 0)]).unwrap();
        sink.sync().map_err(|e| e.detail)?;
    }
    same("the directory syncs of four syncs", calls(&root).iter().filter(|c| *c == "fsync o").count(), 1)
}

/// The calls on anything but the sink's file.
fn on_directories(root: &Path) -> Vec<String> {
    calls(root).into_iter().filter(|c| !c.ends_with("s.bin")).collect()
}

fn a_link_is_followed_when_the_file_is_opened(subject: Subject) -> Checked {
    // The link's target does not exist yet: opening creates the file there.
    let r = root("linked", &["link", "target", "other"]);
    symlink(r.join("target/s.bin"), r.join("link/s.bin")).unwrap();
    let mut sink = subject.open(&r.join("link/s.bin")).unwrap();
    sink.push(&[data(1, 0)]).unwrap();
    // The link is turned to another file before the first sync.
    std::fs::write(r.join("other/s.bin"), b"").unwrap();
    std::fs::remove_file(r.join("link/s.bin")).unwrap();
    symlink(r.join("other/s.bin"), r.join("link/s.bin")).unwrap();
    sink.sync().map_err(|e| e.detail)?;
    same("the directory synced for a linked sink", on_directories(&r), vec!["fsync target".to_owned()])
}

/// The working directory belongs to the whole process.
static WORKING_DIRECTORY: Mutex<()> = Mutex::new(());

/// The working directory is another one by the first sync, and has a file of the same name.
fn a_relative_path_is_resolved_when_the_file_is_opened(subject: Subject) -> Checked {
    let r = root("relative", &["first", "second"]);
    std::fs::write(r.join("second/s.bin"), b"").unwrap();
    let synced = {
        let _lock = WORKING_DIRECTORY.lock().unwrap_or_else(|e| e.into_inner());
        let before = std::env::current_dir().unwrap();
        std::env::set_current_dir(r.join("first")).unwrap();
        let mut sink = subject.open(Path::new("s.bin")).unwrap();
        sink.push(&[data(1, 0)]).unwrap();
        std::env::set_current_dir(r.join("second")).unwrap();
        let synced = sink.sync();
        std::env::set_current_dir(before).unwrap();
        synced
    };
    synced.map_err(|e| e.detail)?;
    same("the directory synced for a relative path", on_directories(&r), vec!["fsync first".to_owned()])
}

/// The call refused and the file it is on, relative to the root.
const REFUSED: [(Call, &str); 2] = [(Call::Fdatasync, "o/s.bin"), (Call::Fsync, "o")];

fn a_refused_call_fails_the_sync_and_is_named(subject: Subject) -> Checked {
    for (call, file) in REFUSED {
        let root = root("refused", &["o"]);
        let mut sink = subject.open(&root.join("o/s.bin")).unwrap();
        sink.push(&[data(1, 0)]).unwrap();
        refuse_once(call, &root.join(file));
        io_error(&format!("the sync with a refused {call:?}"), sink.sync(), Some(&root.join(file)))?;
    }
    Ok(())
}

fn after_a_failed_sync_the_sink_refuses(subject: Subject) -> Checked {
    for (call, file) in REFUSED {
        let root = root("refuses", &["o"]);
        let path = root.join("o/s.bin");
        let mut sink = subject.open(&path).unwrap();
        sink.push(&[data(1, 0)]).unwrap();
        refuse_once(call, &root.join(file));
        let what = |s: &str| format!("{s} after a refused {call:?}");
        io_error(&what("the sync"), sink.sync(), None)?;
        calls(&root);
        // The kernel would answer the next call with success.
        io_error(&what("the second sync"), sink.sync(), None)?;
        io_error(&what("a push"), sink.push(&[data(2, 0)]), None)?;
        io_error(&what("the third sync"), sink.sync(), None)?;
        same(&what("the length"), std::fs::metadata(&path).unwrap().len(), 128)?;
        same(&what("the calls"), calls(&root), vec![])?;
    }
    Ok(())
}

/// Gives a directory its permissions back.
struct Unreadable(PathBuf);
impl Unreadable {
    /// `None` when this process may read any directory (a superuser), so that nothing can be shown.
    fn new(dir: PathBuf) -> Option<Unreadable> {
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o300)).unwrap();
        let made = Unreadable(dir);
        File::open(&made.0).is_err().then_some(made)
    }
}
impl Drop for Unreadable {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o700));
    }
}

fn a_directory_that_cannot_be_opened_fails_the_opening_call(subject: Subject) -> Checked {
    let root = root("unreadable", &["o"]);
    let Some(dir) = Unreadable::new(root.join("o")) else {
        eprintln!("unavailable: this user may read every directory, so an unreadable one is not checked");
        return if matches!(subject, Subject::Planted(p) if p != Plant::None) { Err("not checked".into()) } else { Ok(()) };
    };
    // `truncate` is the first call of a restore on a sink opened lazily.
    let opened = subject.open(&dir.0.join("s.bin")).and_then(|mut sink| sink.truncate(0));
    io_error("opening a file in an unreadable directory", opened, Some(&dir.0))
}

fn holds(check: Check) {
    for subject in [Subject::Open, Subject::OpenLazy] {
        assert_eq!(check(subject), Ok(()), "{subject:?}");
    }
}

// @spec NC-CORE-RT-110
#[test]
fn every_sync_of_a_file_sink_is_one_fdatasync_of_its_file() {
    holds(every_sync_is_one_fdatasync_of_the_file);
}

// @spec NC-CORE-RT-111
#[test]
fn the_first_sync_of_a_file_sink_syncs_its_directory_after_its_file() {
    holds(the_first_sync_syncs_the_file_and_then_its_directory);
}

// @spec NC-CORE-RT-115
#[test]
fn the_directory_of_a_file_sink_is_synced_once() {
    holds(the_directory_is_synced_once);
}

// @spec NC-CORE-RT-114
#[test]
fn the_directory_synced_is_that_of_the_link_target_when_the_file_was_opened() {
    holds(a_link_is_followed_when_the_file_is_opened);
}

// @spec NC-CORE-RT-114
#[test]
fn the_directory_synced_does_not_follow_a_change_of_the_working_directory() {
    holds(a_relative_path_is_resolved_when_the_file_is_opened);
}

// @spec NC-CORE-RT-112
#[test]
fn a_sync_the_kernel_refuses_fails_and_names_the_file_or_the_directory() {
    holds(a_refused_call_fails_the_sync_and_is_named);
}

// @spec NC-CORE-RT-116
#[test]
fn a_file_sink_whose_sync_failed_refuses_every_later_push_and_sync() {
    holds(after_a_failed_sync_the_sink_refuses);
}

// @spec NC-CORE-RT-117
#[test]
fn a_file_sink_in_a_directory_it_cannot_open_fails_when_it_opens_its_file() {
    holds(a_directory_that_cannot_be_opened_fails_the_opening_call);
}

/// Each check can fail, and for the defect it is meant for; the sink without a defect passes all of them.
// @spec NC-CORE-RT-110, NC-CORE-RT-111, NC-CORE-RT-112, NC-CORE-RT-114, NC-CORE-RT-115, NC-CORE-RT-116, NC-CORE-RT-117
#[test]
fn every_planted_defect_fails_the_check_meant_for_it() {
    let table: [(Check, &[Plant]); 8] = [
        (every_sync_is_one_fdatasync_of_the_file, &[Plant::NoDataSync, Plant::NoDataSyncWhenNothingWasPushed, Plant::FsyncInPlaceOfFdatasync]),
        (the_first_sync_syncs_the_file_and_then_its_directory, &[Plant::NoDirectorySync, Plant::DirectorySyncOnlyWhenCreated, Plant::DirectoryBeforeFile]),
        (the_directory_is_synced_once, &[Plant::DirectorySyncEveryTime]),
        (a_link_is_followed_when_the_file_is_opened, &[Plant::DirectoryOfTheLink, Plant::DirectoryResolvedAtSync]),
        (a_relative_path_is_resolved_when_the_file_is_opened, &[Plant::DirectoryResolvedAtSync]),
        (a_refused_call_fails_the_sync_and_is_named, &[Plant::DirectoryErrorSwallowed, Plant::ErrorNamesNothing]),
        (after_a_failed_sync_the_sink_refuses, &[Plant::DoneMarkTooEarly, Plant::TriesAgainAfterAFailure, Plant::PushesAfterAFailure]),
        (a_directory_that_cannot_be_opened_fails_the_opening_call, &[Plant::UnreadableDirectoryIgnored, Plant::UnreadableDirectoryReportedAtSync]),
    ];
    for (check, plants) in table {
        assert_eq!(check(Subject::Planted(Plant::None)), Ok(()));
        for &plant in plants {
            let found = check(Subject::Planted(plant));
            assert!(found.is_err(), "{plant:?} passes the check meant for it");
            eprintln!("{plant:?}: {}", found.unwrap_err());
        }
    }
}

// ---------------------------------------------------------------- whole runs

/// Operator `k` of a chain: the last one emits.
struct Step {
    k: u32,
    last: bool,
}
impl Operator for Step {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "step",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: 0xFF << (8 * self.k),
            owned_scratch_bytes: 1 << self.k,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _: &OpCtx, r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
        s.set_u64(8 * self.k as usize, r.sequence_id);
        if self.last { EMIT } else { PASS }
    }
}

const PARTITIONS: [&[usize]; 2] = [&[2], &[1, 1]];
const EPOCHS: u64 = 5;

/// Record `seq` that no layout accepts: a dead letter.
fn poison(seq: u64) -> WireRecord {
    WireRecord { status_flag: status::POISON, ..data(seq, 1) }
}

/// One alert, one dead letter and a CHECKPOINT per epoch `e`, with the sequence ids `10 e` and `10 e + 1`; then one of
/// each that no epoch counts.
fn stream() -> Vec<WireRecord> {
    (1..=EPOCHS).flat_map(|e| [data(10 * e, e as u32), poison(10 * e + 1), checkpoint(e)]).chain([data(90, 9), poison(91)]).collect()
}

fn run_over(input: &Path, base: &Path, partition: &[usize], egress: Box<dyn Sink>, dlq: Box<dyn Sink>) -> PipelineBuilder {
    Pipeline::builder()
        .source(FileSource::open(input).unwrap())
        .sink(Boxed(egress))
        .dlq(Boxed(dlq))
        .savepoint(base)
        .operators(vec![Box::new(Step { k: 0, last: false }), Box::new(Step { k: 1, last: true })])
        .partition(partition)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
}

struct Boxed(Box<dyn Sink>);
impl Sink for Boxed {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.0.push(recs)
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.0.sync()
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.0.truncate(record_count)
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.0.len_records()
    }
}

/// The syncs of two runs, the second from the savepoint of the first, over creation commits, a rewrite after the
/// restart and commits in place. Egress is a link into a directory of its own, and no two files share a directory.
// @spec NC-CORE-RT-110, NC-CORE-RT-111, NC-CORE-RT-114, NC-CORE-RT-115, NC-CORE-RT-022, NC-CORE-RT-025, NC-CORE-STATE-022, NC-CORE-STATE-023, NC-CORE-STATE-065
#[test]
fn a_run_syncs_egress_then_the_dead_letters_then_the_image_and_each_directory_that_gains_a_name() {
    let (egress, dlq) = ("fdatasync target/egress.bin", "fdatasync d/dlq.bin");
    let first_epoch = |image: &[&'static str]| [&[egress, "fsync target", dlq, "fsync d"], image].concat();
    let epoch = |image: &[&'static str]| [&[egress, dlq], image].concat();
    for partition in PARTITIONS {
        let r = root("run", &["link", "target", "d", "s"]);
        symlink(r.join("target/egress.bin"), r.join("link/egress.bin")).unwrap();
        let mut recs = stream();
        recs.push(eos());
        write_records(&r.join("in.bin"), &recs);
        let life = |stop: Option<u64>| {
            let sink = |f: &str| Box::new(FileSink::open_lazy(&r.join(f)).unwrap());
            let mut run = run_over(&r.join("in.bin"), &r.join("s/sp"), partition, sink("link/egress.bin"), sink("d/dlq.bin"));
            if let Some(epoch) = stop {
                run = run.stop_at_epoch(epoch);
            }
            let report = run.build().unwrap().run().unwrap();
            (report.stop, report.epochs_committed, calls(&r))
        };
        let first = [first_epoch(&["fdatasync s/sp.a.tmp", "fsync s"]), epoch(&["fdatasync s/sp.b.tmp", "fsync s"]), epoch(&["fdatasync s/sp.a"; 2])].concat();
        assert_eq!(life(Some(3)), (StopReason::StopAtEpoch(3), 3, first.iter().map(|s| s.to_string()).collect()), "{partition:?}, first run");
        let second = [first_epoch(&["fdatasync s/sp.b"; 2]), epoch(&["fdatasync s/sp.a"; 2]), epoch(&[])].concat();
        assert_eq!(life(None), (StopReason::EndOfStream, 2, second.iter().map(|s| s.to_string()).collect()), "{partition:?}, second run");
    }
}

/// The run over `FileSink`s and the run over sinks that never sync a directory leave the same files.
// @spec NC-CORE-RT-119
#[test]
fn the_directory_sync_changes_no_byte_of_any_output() {
    for partition in PARTITIONS {
        let outputs = |subject: Subject| {
            let r = root("bytes", &["e", "d", "s"]);
            let mut recs = stream();
            recs.push(eos());
            write_records(&r.join("in.bin"), &recs);
            for stop in [Some(3), None] {
                let mut run = run_over(&r.join("in.bin"), &r.join("s/sp"), partition, subject.open(&r.join("e/s.bin")).unwrap(), subject.open(&r.join("d/s.bin")).unwrap());
                if let Some(epoch) = stop {
                    run = run.stop_at_epoch(epoch);
                }
                run.build().unwrap().run().unwrap();
            }
            ["e/s.bin", "d/s.bin", "s/sp.a", "s/sp.b"].map(|f| std::fs::read(r.join(f)).unwrap())
        };
        let want = outputs(Subject::Planted(Plant::NoDirectorySync));
        assert_eq!([want[0].len(), want[1].len()], [128 * (EPOCHS as usize + 1); 2]);
        for subject in [Subject::Open, Subject::OpenLazy] {
            assert!(outputs(subject) == want, "{partition:?}, {subject:?}");
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fails {
    /// The push that holds the record with this sequence id.
    Push(u64),
    /// The `sync` with this number, counted from 1.
    Sync(u64),
}

/// A sink in memory that fails once and notes how many storage operations had been made by then.
struct FailingSink {
    name: &'static str,
    fails: Option<Fails>,
    records: u64,
    syncs: u64,
    storage: Arc<Mutex<common::storage::Control>>,
    operations: Arc<Mutex<Option<usize>>>,
}
impl FailingSink {
    fn fail(&mut self, now: Fails) -> Result<(), NcError> {
        if self.fails != Some(now) {
            return Ok(());
        }
        self.fails = None;
        *self.operations.lock().unwrap() = Some(self.storage.lock().unwrap().log.len());
        Err(NcError::new("NC-E-IO", format!("{} refuses {now:?}", self.name)))
    }
}
impl Sink for FailingSink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        for r in recs {
            self.fail(Fails::Push(r.sequence_id))?;
        }
        self.records += recs.len() as u64;
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.syncs += 1;
        self.fail(Fails::Sync(self.syncs))?;
        Ok(self.records)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.records = record_count;
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        Ok(self.records)
    }
}

/// Runs `recs` with one sink failing as told. The error the run returned, the epochs it had committed by its report,
/// the greatest epoch in the storage, and the storage operations made after the failure.
fn run_with_a_failing_sink(recs: &[WireRecord], partition: &[usize], in_egress: bool, fails: Fails) -> (String, u64, u64, usize) {
    let r = root("failing", &[]);
    write_records(&r.join("in.bin"), recs);
    let memory = MemStorage::default();
    let (storage, control) = Recording::new(memory.clone());
    let operations = Arc::new(Mutex::new(None));
    let sink = |name: &'static str, fails: Option<Fails>| Box::new(FailingSink { name, fails, records: 0, syncs: 0, storage: control.clone(), operations: operations.clone() });
    let (egress, dlq) = (sink("egress", in_egress.then_some(fails)), sink("dlq", (!in_egress).then_some(fails)));
    let e = run_over(&r.join("in.bin"), &r.join("sp"), partition, egress, dlq).storage(storage).build().unwrap().run().expect_err("a sink failed");
    assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74), "{e:?}");
    let committed = memory.files.lock().unwrap().values().filter_map(|f| validate_bytes(f).ok()).map(|h| h.epoch_id).max().unwrap_or(0);
    let at_failure = operations.lock().unwrap().expect("the sink was asked to fail");
    let after = control.lock().unwrap().log.len() - at_failure;
    (e.detail, e.report.expect("the run had started").epochs_committed, committed, after)
}

/// At the first, second and fourth barrier: both creation commits and one in place.
// @spec NC-CORE-RT-113
#[test]
fn a_push_or_sync_that_fails_at_a_checkpoint_ends_the_run_before_any_savepoint_operation() {
    let recs: Vec<WireRecord> = stream().into_iter().chain([eos()]).collect();
    for partition in PARTITIONS {
        for epoch in [1, 2, 4] {
            for (in_egress, name, fails) in [
                (true, "egress", Fails::Push(10 * epoch)),
                (true, "egress", Fails::Sync(epoch)),
                (false, "dlq", Fails::Push(10 * epoch + 1)),
                (false, "dlq", Fails::Sync(epoch)),
            ] {
                let got = run_with_a_failing_sink(&recs, partition, in_egress, fails);
                assert_eq!(got, (format!("{name} refuses {fails:?}"), epoch - 1, epoch - 1, 0), "{partition:?}, epoch {epoch}, {name}, {fails:?}");
            }
        }
    }
}

// @spec NC-CORE-RT-118
#[test]
fn a_push_or_sync_that_fails_at_the_end_of_the_stream_is_the_error_of_the_run() {
    for end in [Some(eos()), None] {
        let recs: Vec<WireRecord> = stream().into_iter().chain(end).collect();
        for partition in PARTITIONS {
            for (in_egress, name, fails) in [
                (true, "egress", Fails::Push(90)),
                (true, "egress", Fails::Sync(EPOCHS + 1)),
                (false, "dlq", Fails::Push(91)),
                (false, "dlq", Fails::Sync(EPOCHS + 1)),
            ] {
                let got = run_with_a_failing_sink(&recs, partition, in_egress, fails);
                assert_eq!(got, (format!("{name} refuses {fails:?}"), EPOCHS, EPOCHS, 0), "{partition:?}, END_OF_STREAM: {}, {name}, {fails:?}", end.is_some());
            }
        }
    }
}
