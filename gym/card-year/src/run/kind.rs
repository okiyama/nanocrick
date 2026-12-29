// lane: fix-files
//! What stands at a name before it is opened (`engine-design.md` §5.4, *Plain files*).

use super::error::{refusal, FILE_KIND};
use nanocrick::NcError;
use std::fs::Metadata;
use std::io::ErrorKind;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::Path;

fn other(path: &Path, what: &str) -> NcError {
    refusal(FILE_KIND, format!("{}: {what}", path.display()))
}

/// What stands at the name itself, links not followed; `None` when nothing does.
pub(crate) fn entry(path: &Path) -> Result<Option<Metadata>, NcError> {
    match std::fs::symlink_metadata(path) {
        Ok(found) => Ok(Some(found)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(NcError::io(path.display(), e)),
    }
}

/// Refuses what is neither a regular file nor a directory, and a directory as a failed opening.
fn require_file(path: &Path, found: &Metadata) -> Result<(), NcError> {
    let kind = found.file_type();
    if kind.is_dir() {
        return Err(NcError::io(path.display(), ErrorKind::IsADirectory.into()));
    }
    if kind.is_file() {
        return Ok(());
    }
    Err(other(path, if kind.is_symlink() { "a symbolic link, not a file of this directory" } else if kind.is_fifo() { "a FIFO, not a regular file" } else { "not a regular file" }))
}

/// A file that a run only reads: regular once links are followed, under any number of names (RUN-158, RUN-159).
// @spec NC-GYM-CARD-ENGINE-RUN-158, NC-GYM-CARD-ENGINE-RUN-159
pub(crate) fn input(path: &Path) -> Result<(), NcError> {
    match std::fs::metadata(path) {
        Ok(found) => require_file(path, &found),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(NcError::new("NC-E-INPUT-MISSING", format!("{}: {e}", path.display()))),
        Err(e) => Err(NcError::io(path.display(), e)),
    }
}

/// Whether there is a file to read: regular once links are followed, under any number of names. A link that leads nowhere is none.
pub(crate) fn readable(path: &Path) -> Result<bool, NcError> {
    match std::fs::metadata(path) {
        Ok(found) => require_file(path, &found).map(|()| true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(NcError::io(path.display(), e)),
    }
}

/// A regular file that is not reached through a link, or nothing.
pub(crate) fn unlinked(path: &Path) -> Result<Option<Metadata>, NcError> {
    let found = entry(path)?;
    found.as_ref().map_or(Ok(()), |found| require_file(path, found))?;
    Ok(found)
}

/// A file that a run writes: plain, or absent (RUN-157, RUN-160).
// @spec NC-GYM-CARD-ENGINE-RUN-157, NC-GYM-CARD-ENGINE-RUN-160
pub(crate) fn plain(path: &Path) -> Result<(), NcError> {
    match unlinked(path)?.map(|found| found.nlink()) {
        Some(names) if names > 1 => Err(other(path, &format!("the file has {names} names, and writing it would change them all; a copy of it in its place has one (cp f f.copy, then mv f.copy f)"))),
        _ => Ok(()),
    }
}

/// A directory that is not reached through a link, or nothing.
pub(crate) fn directory(path: &Path) -> Result<(), NcError> {
    match entry(path)? {
        Some(found) if !found.is_dir() => Err(other(path, if found.is_symlink() { "a symbolic link, not a directory" } else { "not a directory" })),
        _ => Ok(()),
    }
}
