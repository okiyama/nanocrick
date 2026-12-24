// lane: run-start
//! The lock on a run directory (`engine-design.md` §5.4, *The lock*).

use nanocrick::NcError;
use std::fs::File;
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
pub fn lock_dir(dir: &Path) -> Result<DirLock, NcError> {
    let _ = dir;
    todo!()
}
