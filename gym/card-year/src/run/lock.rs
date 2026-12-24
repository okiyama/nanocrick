// lane: run-start
//! The lock on a run directory (`engine-design.md` §5.4, *The lock*).

use super::error::{refusal, LOCKED};
use super::files;
use nanocrick::NcError;
use std::fs::{File, TryLockError};
use std::io::ErrorKind;
use std::path::Path;

#[cfg(test)]
mod tests;

/// The lock on a run directory; dropping it releases the lock (§5.1; RUN-103, RUN-104).
#[derive(Debug)]
pub struct DirLock {
    /// The open file `lock`; the kernel ties the lock to this handle.
    file: File,
}

/// Step 1 of a start: the directory test and the lock, without waiting (§5.4; RUN-020 to RUN-024, RUN-027,
/// RUN-101 to RUN-105).
// @spec NC-GYM-CARD-ENGINE-RUN-020, NC-GYM-CARD-ENGINE-RUN-022, NC-GYM-CARD-ENGINE-RUN-023, NC-GYM-CARD-ENGINE-RUN-024, NC-GYM-CARD-ENGINE-RUN-027, NC-GYM-CARD-ENGINE-RUN-101, NC-GYM-CARD-ENGINE-RUN-102, NC-GYM-CARD-ENGINE-RUN-103, NC-GYM-CARD-ENGINE-RUN-105
pub fn lock_dir(dir: &Path) -> Result<DirLock, NcError> {
    require_dir(dir)?;
    let path = dir.join(files::LOCK);
    let opened = File::options().read(true).write(true).create(true).truncate(false).open(&path);
    let file = opened.map_err(|e| NcError::io(path.display(), e))?;
    match file.try_lock() {
        Ok(()) => Ok(DirLock { file }),
        Err(TryLockError::WouldBlock) => Err(refusal(LOCKED, format!("{}: another run holds the lock on this directory", path.display()))),
        Err(TryLockError::Error(e)) => Err(NcError::io(path.display(), e)),
    }
}

impl Drop for DirLock {
    /// Unlocks instead of only closing the handle: the lock lasts as long as any copy of the handle, and a
    /// process that this one is starting holds a copy until it runs its own program.
    // @spec NC-GYM-CARD-ENGINE-RUN-026, NC-GYM-CARD-ENGINE-RUN-104
    fn drop(&mut self) {
        // Closing the handle, which follows, is all that is left to try.
        let _ = self.file.unlock();
    }
}

/// The directory test of step 1, which `check_inputs` makes as well (RUN-020, RUN-101, RUN-138).
pub(super) fn require_dir(dir: &Path) -> Result<(), NcError> {
    let missing = |why: &str| Err(NcError::new("NC-E-INPUT-MISSING", format!("{}: {why}", dir.display())));
    match std::fs::metadata(dir) {
        Ok(meta) if meta.is_dir() => Ok(()),
        Ok(_) => missing("the run directory is not a directory"),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => missing("the run directory does not exist"),
        Err(e) => Err(NcError::io(dir.display(), e)),
    }
}
