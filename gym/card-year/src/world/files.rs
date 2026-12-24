// lane: world-params
//! The one seam through which the module writes files, and the steps `generate`, `mutate` and
//! `manifest_for_edited` share (`world-design.md` §5.4). Visible inside the crate only.

use super::{Manifest, WorldError};
use nanocrick::WireRecord;
use std::io;
use std::path::Path;

/// The file operations of §5.4, so that a test can record their order and fail any one of them.
pub(crate) trait Files {
    /// Creates a directory and its parents.
    fn create_dir(&mut self, dir: &Path) -> io::Result<()>;
    /// Creates or truncates a file for writing.
    fn create(&mut self, path: &Path) -> io::Result<Box<dyn OutFile>>;
    /// Renames a file, replacing the target.
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>;
    /// Makes the entries of a directory durable.
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()>;
    /// Removes a file.
    fn remove(&mut self, path: &Path) -> io::Result<()>;
}

/// A file being written.
pub(crate) trait OutFile: io::Write {
    /// Makes the file's data durable.
    fn sync(&mut self) -> io::Result<()>;
}

/// [`Files`] over the file system.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct OsFiles;

impl Files for OsFiles {
    fn create_dir(&mut self, dir: &Path) -> io::Result<()> {
        let _ = dir;
        todo!()
    }
    fn create(&mut self, path: &Path) -> io::Result<Box<dyn OutFile>> {
        let _ = path;
        todo!()
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        let _ = (from, to);
        todo!()
    }
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        let _ = dir;
        todo!()
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        let _ = path;
        todo!()
    }
}

/// Length and SHA-256 of a stream file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FileFacts {
    /// Length in bytes.
    pub bytes: u64,
    /// SHA-256 of the bytes.
    pub sha256: [u8; 32],
}

/// Reads a file through once. 66 when it does not exist, 74 when it cannot be read (§5.4, *Inputs*; WORLD-210, WORLD-211).
pub(crate) fn file_facts(path: &Path) -> Result<FileFacts, WorldError> {
    let _ = path;
    todo!()
}

/// What the table of §5.4 says about a target directory, when it does not refuse.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Target {
    /// No manifest: write both files.
    Write,
    /// The requested stream is there and matches its manifest: do nothing.
    Done(Manifest),
}

/// Judges a target directory by the table of §5.4 and changes nothing. `is_requested` compares the
/// manifest found with the request (WORLD-084 to WORLD-089, WORLD-131, WORLD-229, WORLD-230).
pub(crate) fn inspect_target(dir: &Path, is_requested: &dyn Fn(&Manifest) -> bool) -> Result<Target, WorldError> {
    let _ = (dir, is_requested);
    todo!()
}

/// Steps 1 and 2 of §5.4: writes `ingress.bin.tmp` record by record, then moves it into place.
pub(crate) struct StreamWriter<'a> {
    files: &'a mut dyn Files,
}

impl<'a> StreamWriter<'a> {
    /// Creates the directory if it is missing, and the temporary file (WORLD-078, WORLD-083).
    pub(crate) fn create(files: &'a mut dyn Files, dir: &Path) -> Result<StreamWriter<'a>, WorldError> {
        let _ = (files, dir);
        todo!()
    }
    /// Appends one record. 74 when the write fails; the caller then drops the writer through [`StreamWriter::abandon`].
    pub(crate) fn push(&mut self, record: &WireRecord) -> Result<(), WorldError> {
        let _ = (record, &mut self.files);
        todo!()
    }
    /// Syncs, renames to `ingress.bin` and syncs the directory (WORLD-079). On a failure it cleans up as §5.4 says.
    pub(crate) fn finish(self) -> Result<FileFacts, WorldError> {
        todo!()
    }
    /// Removes the temporary file (WORLD-055, WORLD-208).
    pub(crate) fn abandon(self) {
        todo!()
    }
}

/// Step 3 of §5.4: writes the manifest through `ingress.manifest.tmp` (WORLD-080, WORLD-081, WORLD-208, WORLD-234).
pub(crate) fn write_manifest(files: &mut dyn Files, dir: &Path, manifest: &Manifest) -> Result<(), WorldError> {
    let _ = (files, dir, manifest);
    todo!()
}

#[cfg(test)]
mod tests;
