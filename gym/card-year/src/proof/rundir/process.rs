// lane: fix-life
//! Processes and the locks that show they are there: how a suite starts one, how a life is watched, and how a
//! command waits for those an earlier one left behind (`proof-design.md` §2, §2.1, §5.1).
//!
//! A lock belongs to the open file, so a process that inherits the handle holds it as long as it lives, whatever
//! becomes of the process that took it. An explicit unlock through any copy frees it for all of them.

use super::super::common::code;
use super::super::parent::Ended;
use super::super::probe::monotonic_raw_ns;
use super::super::ProofError;
use super::{CommandLock, DirOps, COMMAND_LOCK, LIFE_LOCK};
use crate::run::files;
use nanocrick::NcError;
use nc_conformance::cell::{kill_group, spawn_in_group, Finished};
use std::collections::BTreeMap;
use std::fs::{File, TryLockError};
use std::io::{ErrorKind, Read};
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{mpsc, Mutex, PoisonError};
use std::time::Duration;

#[cfg(test)]
mod tests;

/// The variable that gives another length of the waits for locks, in whole seconds.
const WAIT_VARIABLE: &str = "CARD_YEAR_WAIT_S";
/// The variable by which a life learns that its standard input ends with its parent, and its value.
const PARENT_VARIABLE: (&str, &str) = ("CARD_YEAR_PARENT", "stdin");
/// The time between two tries to take a lock.
const TRY_AGAIN: Duration = Duration::from_millis(20);
/// The time between two looks at a running process.
const LOOK: Duration = Duration::from_secs(1);

fn io_error(path: &Path, e: std::io::Error) -> ProofError {
    NcError::io(path.display(), e).into()
}

/// What is left of the time a command waits for others. It is counted in tries, and no clock is read.
#[derive(Clone, Copy, Debug)]
pub struct Waiting {
    /// The whole wait.
    limit: Duration,
    left: Duration,
}

impl Waiting {
    /// A wait of this length, over all locks together.
    pub fn new(limit: Duration) -> Waiting {
        Waiting { limit, left: limit }
    }
    /// The wait of a command: 60 seconds, or what `CARD_YEAR_WAIT_S` says.
    pub fn of_command() -> Result<Waiting, ProofError> {
        let given = std::env::var_os(WAIT_VARIABLE);
        let seconds = match &given {
            None => Some(60),
            Some(text) => text.to_str().and_then(|text| text.parse().ok()),
        };
        let usage = || ProofError::usage(format!("{WAIT_VARIABLE} takes a whole number of seconds, not {given:?}"));
        Ok(Waiting::new(Duration::from_secs(seconds.ok_or_else(usage)?)))
    }
    /// Takes the lock on an open file, and waits for a holder as long as there is time. `false` when it is still held.
    pub fn lock(&mut self, file: &File) -> std::io::Result<bool> {
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(true),
                Err(TryLockError::Error(e)) => return Err(e),
                Err(TryLockError::WouldBlock) if self.left.is_zero() => return Ok(false),
                Err(TryLockError::WouldBlock) => {
                    std::thread::sleep(TRY_AGAIN);
                    self.left = self.left.saturating_sub(TRY_AGAIN);
                }
            }
        }
    }
    /// The refusal that names `what`, whose lock `held` was not to be had.
    pub fn refusal(&self, what: &Path, held: &Path) -> ProofError {
        let (what, held) = (what.display(), held.display());
        ProofError::refusal(code::LOCKED, format!("{what}: another process still works here after {} s of waiting: it holds the lock on {held}", self.limit.as_secs()))
    }
}

/// The lock files below `dir`, at any depth. Symbolic links are not followed, and what goes away meanwhile is left out.
fn lock_files(dir: &Path, found: &mut Vec<PathBuf>) -> Result<(), ProofError> {
    let gone = |e: &std::io::Error| e.kind() == ErrorKind::NotFound;
    let entries = match std::fs::read_dir(dir) {
        Err(e) if gone(&e) => return Ok(()),
        entries => entries.map_err(|e| io_error(dir, e))?,
    };
    for entry in entries {
        let entry = entry.map_err(|e| io_error(dir, e))?;
        let kind = match entry.file_type() {
            Err(e) if gone(&e) => continue,
            kind => kind.map_err(|e| io_error(&entry.path(), e))?,
        };
        if kind.is_dir() {
            lock_files(&entry.path(), found)?;
        } else if kind.is_file() && [LIFE_LOCK, files::LOCK, COMMAND_LOCK].iter().any(|name| entry.file_name() == *name) {
            found.push(entry.path());
        }
    }
    Ok(())
}

/// Whether `path` still names this open file. The lock on a file that was removed keeps nobody out.
pub(super) fn is_named(file: &File, path: &Path) -> std::io::Result<bool> {
    let held = file.metadata()?;
    match std::fs::metadata(path) {
        Ok(named) => Ok((named.dev(), named.ino()) == (held.dev(), held.ino())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Opens the lock file at `path` and takes the lock on it, and starts over when the file was removed or made again
/// meanwhile. `None` when there is no file and `create` is not set. A refusal names `what`.
// @spec NC-GYM-CARD-PROOF-106, NC-GYM-CARD-PROOF-966
fn take(path: &Path, create: bool, waiting: &mut Waiting, what: &Path) -> Result<Option<File>, ProofError> {
    loop {
        let file = match File::options().read(true).write(true).create(create).truncate(false).open(path) {
            Err(e) if e.kind() == ErrorKind::NotFound && !create => return Ok(None),
            file => file.map_err(|e| io_error(path, e))?,
        };
        if !waiting.lock(&file).map_err(|e| io_error(path, e))? {
            return Err(waiting.refusal(what, path));
        }
        if is_named(&file, path).map_err(|e| io_error(path, e))? {
            return Ok(Some(file));
        }
    }
}

/// Takes the lock on a lock file below a run directory; `None` when the file is gone.
fn take_below(path: &Path, waiting: &mut Waiting) -> Result<Option<CommandLock>, ProofError> {
    Ok(take(path, false, waiting, path.parent().unwrap_or(path))?.map(|file| CommandLock { file }))
}

/// [`take`] of a file that is created when it does not exist.
fn take_or_create(path: &Path, waiting: &mut Waiting, what: &Path) -> Result<File, ProofError> {
    take(path, true, waiting, what)?.ok_or_else(|| io_error(path, ErrorKind::NotFound.into()))
}

/// Takes the lock on every file `life.lock`, `lock` and `command.lock` below `root`, at any depth, until a further
/// look finds no other one. They are held until the result is dropped.
// @spec NC-GYM-CARD-PROOF-106, NC-GYM-CARD-PROOF-965
pub fn lock_below(root: &Path, waiting: &mut Waiting) -> Result<Vec<CommandLock>, ProofError> {
    let mut held: BTreeMap<PathBuf, CommandLock> = BTreeMap::new();
    loop {
        let mut found = Vec::new();
        lock_files(root, &mut found)?;
        found.retain(|path| !held.contains_key(path));
        if found.is_empty() {
            return Ok(held.into_values().collect());
        }
        for path in found {
            if let Some(lock) = take_below(&path, waiting)? {
                held.insert(path, lock);
            }
        }
    }
}

/// Removes the directory of an earlier kill run while it holds every lock below it: a process that an earlier parent
/// left behind may still work there. `judge` looks at the directory under the locks, and what it refuses stays. What is
/// no directory holds no lock file and goes to `judge` at once.
// @spec NC-GYM-CARD-PROOF-106, NC-GYM-CARD-PROOF-998
pub fn remove_held(dir: &Path, waiting: &mut Waiting, judge: impl FnOnce(&Path) -> Result<(), ProofError>, ops: &mut dyn DirOps) -> Result<(), ProofError> {
    let _held = if dir.is_dir() { lock_below(dir, waiting)? } else { Vec::new() };
    judge(dir)?;
    ops.remove(dir).map_err(|e| io_error(dir, e))
}

/// Waits until nobody holds a lock file below `root`, one after another: a large suite has more of them than a process
/// may have open files. Enough only where nobody is left who could start another process there.
pub fn wait_below(root: &Path, waiting: &mut Waiting) -> Result<(), ProofError> {
    let mut found = Vec::new();
    lock_files(root, &mut found)?;
    found.iter().try_for_each(|path| take_below(path, waiting).map(drop))
}

/// The lock file whose handle the processes of the running suite inherit. `card-year attack` runs one suite at a time.
static SUITE: Mutex<Option<File>> = Mutex::new(None);

/// While it lives, [`input`] hands on the lock of a suite. Dropping it closes the handle and does not unlock, so a
/// process that is still there keeps the lock.
#[derive(Debug)]
pub struct SuiteProcesses(());

/// Takes the lock at `path` for the processes of a suite, once those of an earlier command are gone.
// @spec NC-GYM-CARD-PROOF-975, NC-GYM-CARD-PROOF-979
pub fn hold_for_suite(path: &Path, waiting: &mut Waiting) -> Result<SuiteProcesses, ProofError> {
    let file = take_or_create(path, waiting, path)?;
    *SUITE.lock().unwrap_or_else(PoisonError::into_inner) = Some(file);
    Ok(SuiteProcesses(()))
}

impl Drop for SuiteProcesses {
    fn drop(&mut self) {
        *SUITE.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

/// The standard input of a process that a suite starts: the suite's lock file, or nothing outside `card-year attack`.
// @spec NC-GYM-CARD-PROOF-979
pub fn input() -> Result<Stdio, ProofError> {
    let suite = SUITE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(file) = suite.as_ref() else { return Ok(Stdio::null()) };
    file.try_clone().map(Stdio::from).map_err(|e| ProofError::new(74, format!("the lock file of the suite: {e}")))
}

/// How a process ended that was watched.
struct Watched {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: String,
    /// `expired` said so, and its process group was killed.
    stopped: bool,
}

/// Waits until a child has ended and its output is closed. `expired` is asked at every look; once it says yes, the
/// child's process group is killed.
fn watch(child: &mut Child, look: Duration, expired: &mut dyn FnMut() -> bool) -> std::io::Result<Watched> {
    fn reader<R: Read + Send + 'static>(from: Option<R>, done: mpsc::Sender<()>) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut from) = from {
                let _ = from.read_to_end(&mut bytes);
            }
            drop(done);
            bytes
        })
    }
    let (sender, closed) = mpsc::channel();
    let (out, err) = (reader(child.stdout.take(), sender.clone()), reader(child.stderr.take(), sender));
    let mut stopped = false;
    let mut stop = |stopped: &mut bool, id: u32| {
        if !*stopped && expired() {
            *stopped = true;
            kill_group(id);
        }
    };
    while closed.recv_timeout(look) == Err(mpsc::RecvTimeoutError::Timeout) {
        stop(&mut stopped, child.id());
    }
    // The output is closed; most children are gone by then.
    let (pause, mut since) = (Duration::from_millis(1), Duration::ZERO);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        std::thread::sleep(pause);
        since += pause;
        if since >= look {
            since = Duration::ZERO;
            stop(&mut stopped, child.id());
        }
    };
    let stderr = String::from_utf8_lossy(&err.join().unwrap_or_default()).into_owned();
    Ok(Watched { status, stdout: out.join().unwrap_or_default(), stderr, stopped })
}

/// `nc_conformance::cell::run_limited` for the processes of a suite: with [`input`] as the standard input. A process
/// past its limit is killed with its group and reported as `timeout after <N> s`.
// @spec NC-GYM-CARD-PROOF-979
pub fn run_limited(command: &mut Command, limit: Option<Duration>) -> Result<Finished, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    command.stdin(input().map_err(|e| e.to_string())?).stdout(Stdio::piped()).stderr(Stdio::piped());
    let begun = monotonic_raw_ns();
    let wall = || Duration::from_nanos(monotonic_raw_ns().saturating_sub(begun));
    let mut child = spawn_in_group(command).map_err(|e| format!("spawn {program}: {e}"))?;
    let look = limit.map_or(LOOK, |limit| limit.min(LOOK / 10));
    let ended = watch(&mut child, look, &mut || limit.is_some_and(|limit| wall() >= limit)).map_err(|e| format!("wait {program}: {e}"))?;
    if ended.stopped {
        return Err(format!("timeout after {} s", limit.unwrap_or_default().as_secs()));
    }
    Ok(Finished { status: ended.status, stdout: ended.stdout, stderr: ended.stderr, wall: wall() })
}

/// A life that was started, with what the parent holds of it: the write end of the pipe on its standard input and a
/// handle of its lock. Dropping them ends the life by the pipe and leaves it the lock.
#[derive(Debug)]
pub(crate) struct StartedLife {
    child: Child,
    lock: File,
    /// Never written to. `Child::wait` would close it if it stayed in `child`.
    _input: Option<std::process::ChildStdin>,
}

/// Starts a life in a process group of its own that holds `life.lock` in `dir` from its beginning to its end.
// @spec NC-GYM-CARD-PROOF-966
pub(crate) fn start_life(command: &mut Command, dir: &Path, waiting: &mut Waiting) -> Result<StartedLife, ProofError> {
    let path = dir.join(LIFE_LOCK);
    let lock = take_or_create(&path, waiting, dir)?;
    let inherited = lock.try_clone().map_err(|e| io_error(&path, e))?;
    command.env(PARENT_VARIABLE.0, PARENT_VARIABLE.1);
    command.stdin(Stdio::piped()).stdout(Stdio::from(inherited)).stderr(Stdio::piped());
    let spawned = spawn_in_group(command);
    // The command keeps its own copy of the handle until it is given another output.
    command.stdout(Stdio::null());
    let mut child = spawned.map_err(|e| ProofError::new(74, format!("{}: {e}", command.get_program().to_string_lossy())))?;
    Ok(StartedLife { _input: child.stdin.take(), child, lock })
}

/// Size, modification time and inode of every file below a directory, but for those that go away meanwhile.
type Look = BTreeMap<PathBuf, (u64, i64, i64, u64)>;

fn look_at(dir: &Path, found: &mut Look) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            look_at(&entry.path(), found);
        } else {
            found.insert(entry.path(), (meta.len(), meta.mtime(), meta.mtime_nsec(), meta.ino()));
        }
    }
}

/// The looks at the run directory of a life, one after another.
struct Looks<'a> {
    dir: &'a Path,
    /// So many looks in a row without a change are the quiet limit.
    limit: u64,
    before: Look,
    still: u64,
}

impl Looks<'_> {
    /// The first look, with a limit of one look for each second of `quiet`.
    fn new(dir: &Path, quiet: Duration) -> Looks<'_> {
        let mut before = Look::new();
        look_at(dir, &mut before);
        Looks { dir, limit: quiet.as_secs().max(1), before, still: 0 }
    }
    /// Looks again, and says whether the limit is reached.
    // @spec NC-GYM-CARD-PROOF-115, NC-GYM-CARD-PROOF-978
    fn stands_still(&mut self) -> bool {
        let mut now = Look::new();
        look_at(self.dir, &mut now);
        self.still = if now == self.before { self.still + 1 } else { 0 };
        self.before = now;
        self.still >= self.limit
    }
}

/// Runs a life in its own process group and returns how it ended, with its stderr. It is stopped when nothing in its
/// run directory `dir` changed for `quiet`, counted in looks; how long it runs does not matter.
// @spec NC-GYM-CARD-PROOF-115, NC-GYM-CARD-PROOF-970, NC-GYM-CARD-PROOF-971, NC-GYM-CARD-PROOF-978
pub(crate) fn run_life(command: &mut Command, dir: &Path, quiet: Duration) -> Result<(Ended, String), ProofError> {
    let mut looks = Looks::new(dir, quiet);
    let mut life = start_life(command, dir, &mut Waiting::of_command()?)?;
    let ended = watch(&mut life.child, LOOK, &mut || looks.stands_still());
    let ended = ended.map_err(|e| ProofError::new(74, format!("wait for a life: {e}")))?;
    // The life is gone. A process that another thread is starting may still hold a copy of the handle.
    let _ = life.lock.unlock();
    if ended.stopped {
        let why = format!(
            "no file in {} appeared, went away or changed for {} s, its quiet limit: a life that stands still for that time counts as hung",
            dir.display(),
            quiet.as_secs()
        );
        let lf = if ended.stderr.is_empty() || ended.stderr.ends_with('\n') { "" } else { "\n" };
        return Ok((Ended::TimedOut, format!("{}{lf}{why}\n", ended.stderr)));
    }
    let how = ended.status.signal().map(Ended::Signal).or(ended.status.code().map(Ended::Exit));
    Ok((how.ok_or_else(|| ProofError::new(74, "a life ended with neither a signal nor an exit code"))?, ended.stderr))
}

/// In a life whose parent asked for it: ends this process with `kill` as soon as the standard input is closed, which
/// is when the parent is gone.
// @spec NC-GYM-CARD-PROOF-967, NC-GYM-CARD-PROOF-968
pub(crate) fn end_with_the_parent(kill: fn() -> !) -> Result<(), ProofError> {
    if std::env::var_os(PARENT_VARIABLE.0).is_none_or(|value| value != PARENT_VARIABLE.1) {
        return Ok(());
    }
    let wait = move || {
        let mut byte = [0];
        loop {
            match std::io::stdin().read(&mut byte) {
                Ok(1..) => {}
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                _ => kill(),
            }
        }
    };
    std::thread::Builder::new().spawn(wait).map(drop).map_err(|e| ProofError::new(74, format!("the thread that watches the parent: {e}")))
}
