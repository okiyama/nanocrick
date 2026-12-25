// lane: run-start
//! The lock on a run directory (`engine-design.md` §5.4, *The lock*).

use super::error::{refusal, LOCKED};
use super::{files, kind};
use nanocrick::NcError;
use std::fs::{File, TryLockError};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// The lock on a run directory; dropping it releases the lock (§5.1; RUN-103, RUN-104).
#[derive(Debug)]
pub struct DirLock {
    /// The open file `lock`.
    _file: Locked,
    /// The directory itself, which stays the same when some other program removes the file `lock`.
    _dir: Locked,
}

/// An open file or directory with an exclusive lock, which the kernel ties to the handle.
#[derive(Debug)]
struct Locked(File);

/// Step 1 of a start: the directory test and the two locks, without waiting (§5.4; RUN-020 to RUN-024, RUN-027,
/// RUN-101 to RUN-105, RUN-150 to RUN-152).
// @spec NC-GYM-CARD-ENGINE-RUN-020, NC-GYM-CARD-ENGINE-RUN-022, NC-GYM-CARD-ENGINE-RUN-023, NC-GYM-CARD-ENGINE-RUN-024, NC-GYM-CARD-ENGINE-RUN-027, NC-GYM-CARD-ENGINE-RUN-101, NC-GYM-CARD-ENGINE-RUN-102, NC-GYM-CARD-ENGINE-RUN-103, NC-GYM-CARD-ENGINE-RUN-105, NC-GYM-CARD-ENGINE-RUN-150, NC-GYM-CARD-ENGINE-RUN-151, NC-GYM-CARD-ENGINE-RUN-152, NC-GYM-CARD-ENGINE-RUN-157
pub fn lock_dir(dir: &Path) -> Result<DirLock, NcError> {
    require_dir(dir)?;
    let path = dir.join(files::LOCK);
    kind::plain(&path)?;
    let opened = File::options().read(true).write(true).create(true).truncate(false).open(&path);
    let _file = Locked::take(opened, &path)?;
    let _dir = Locked::take(File::open(dir), dir)?;
    Ok(DirLock { _file, _dir })
}

impl Locked {
    /// Locks what was opened at `path`, without waiting.
    fn take(opened: io::Result<File>, path: &Path) -> Result<Locked, NcError> {
        let file = opened.map_err(|e| NcError::io(path.display(), e))?;
        match file.try_lock() {
            Ok(()) => Ok(Locked(file)),
            Err(TryLockError::WouldBlock) => Err(refusal(LOCKED, format!("{}: another run holds the lock on this directory", path.display()))),
            Err(TryLockError::Error(e)) => Err(NcError::io(path.display(), e)),
        }
    }
}

impl Drop for Locked {
    /// Unlocks instead of only closing the handle: the lock lasts as long as any copy of the handle, and a
    /// process that this one is starting holds a copy until it runs its own program.
    // @spec NC-GYM-CARD-ENGINE-RUN-026, NC-GYM-CARD-ENGINE-RUN-104
    fn drop(&mut self) {
        // Closing the handle, which follows, is all that is left to try.
        let _ = self.0.unlock();
    }
}

/// The directory test of step 1, which `check_inputs` makes as well (RUN-020, RUN-101, RUN-138).
pub(super) fn require_dir(dir: &Path) -> Result<(), NcError> {
    match std::fs::metadata(dir) {
        Ok(meta) if meta.is_dir() => Ok(()),
        Ok(_) => Err(missing(dir, "the run directory is not a directory")),
        Err(e) => Err(unreachable(dir, e)),
    }
}

/// The run directory's path without symbolic links, as it is at this moment (RUN-154). What stands there is
/// for [`require_dir`] to judge.
pub(super) fn resolve(dir: &Path) -> Result<PathBuf, NcError> {
    std::fs::canonicalize(dir).map_err(|e| unreachable(dir, e))
}

fn missing(dir: &Path, why: &str) -> NcError {
    NcError::new("NC-E-INPUT-MISSING", format!("{}: {why}", dir.display()))
}

/// Why nothing could be reached at the path of the run directory.
fn unreachable(dir: &Path, e: io::Error) -> NcError {
    match e.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => missing(dir, "the run directory does not exist"),
        _ => NcError::io(dir.display(), e),
    }
}
