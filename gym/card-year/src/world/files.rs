// lane: world-params
//! The one seam through which the module writes files, and the steps `generate`, `mutate` and
//! `manifest_for_edited` share (`world-design.md` §5.4). Visible inside the crate only.

use super::manifest::input_error;
use super::{Manifest, WorldError};
use crate::run::files::{INGRESS, MANIFEST};
use nanocrick::WireRecord;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// `ingress.bin` while it is being written (§5.4).
const INGRESS_TMP: &str = "ingress.bin.tmp";
/// `ingress.manifest` while it is being written (§5.4).
const MANIFEST_TMP: &str = "ingress.manifest.tmp";
/// Bytes gathered before they are written, and read at a time.
const CHUNK: usize = 1 << 16;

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
        std::fs::create_dir_all(dir)
    }
    fn create(&mut self, path: &Path) -> io::Result<Box<dyn OutFile>> {
        Ok(Box::new(File::create(path)?))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        std::fs::rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        File::open(dir)?.sync_all()
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }
}

impl OutFile for File {
    fn sync(&mut self) -> io::Result<()> {
        self.sync_all()
    }
}

/// [`Files`] that take everything and keep nothing: a stream written through them leaves only its facts.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Nowhere;

impl Files for Nowhere {
    fn create_dir(&mut self, _: &Path) -> io::Result<()> {
        Ok(())
    }
    fn create(&mut self, _: &Path) -> io::Result<Box<dyn OutFile>> {
        Ok(Box::new(io::sink()))
    }
    fn rename(&mut self, _: &Path, _: &Path) -> io::Result<()> {
        Ok(())
    }
    fn sync_dir(&mut self, _: &Path) -> io::Result<()> {
        Ok(())
    }
    fn remove(&mut self, _: &Path) -> io::Result<()> {
        Ok(())
    }
}

impl OutFile for io::Sink {
    fn sync(&mut self) -> io::Result<()> {
        Ok(())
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
// @spec NC-GYM-CARD-WORLD-104, NC-GYM-CARD-WORLD-210, NC-GYM-CARD-WORLD-211
pub(crate) fn file_facts(path: &Path) -> Result<FileFacts, WorldError> {
    let mut file = File::open(path).map_err(|e| input_error(path, &e))?;
    let (mut bytes, mut hash, mut chunk) = (0u64, Sha256::new(), vec![0; CHUNK]);
    loop {
        match file.read(&mut chunk) {
            Ok(0) => return Ok(FileFacts { bytes, sha256: hash.finalize().into() }),
            Ok(n) => {
                hash.update(&chunk[..n]);
                bytes = bytes.wrapping_add(n as u64);
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            // The file was there when it was opened, so this is never a missing input.
            Err(e) => return Err(failed("read", path, &e)),
        }
    }
}

/// Reads a whole stream file through one open: its bytes, and the facts of these bytes. 66 and 74 as [`file_facts`].
// @spec NC-GYM-CARD-WORLD-104, NC-GYM-CARD-WORLD-210, NC-GYM-CARD-WORLD-211, NC-GYM-CARD-WORLD-320
pub(crate) fn read_stream(path: &Path) -> Result<(Vec<u8>, FileFacts), WorldError> {
    let mut file = File::open(path).map_err(|e| input_error(path, &e))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(|e| failed("read", path, &e))?;
    let facts = FileFacts { bytes: bytes.len() as u64, sha256: Sha256::digest(&bytes).into() };
    Ok((bytes, facts))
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
// @spec NC-GYM-CARD-WORLD-083, NC-GYM-CARD-WORLD-084, NC-GYM-CARD-WORLD-085, NC-GYM-CARD-WORLD-086, NC-GYM-CARD-WORLD-087, NC-GYM-CARD-WORLD-088, NC-GYM-CARD-WORLD-089, NC-GYM-CARD-WORLD-212
pub(crate) fn inspect_target(dir: &Path, is_requested: &dyn Fn(&Manifest) -> bool) -> Result<Target, WorldError> {
    let manifest = match Manifest::read(&dir.join(MANIFEST)) {
        Ok(manifest) => manifest,
        Err(e) if e.exit == 66 => return Ok(Target::Write),
        Err(e) => return Err(e),
    };
    if !is_requested(&manifest) {
        return Err(WorldError::new(64, format!("{} already holds another stream", dir.display())));
    }
    let stream = dir.join(INGRESS);
    let facts = match file_facts(&stream) {
        Ok(facts) => facts,
        Err(e) if e.exit == 66 => return Err(WorldError::new(65, format!("{} is missing beside its manifest", stream.display()))),
        Err(e) => return Err(e),
    };
    if facts != (FileFacts { bytes: manifest.ingress_bytes, sha256: manifest.ingress_sha256 }) {
        return Err(WorldError::new(65, format!("{} differs from its manifest in length or SHA-256", stream.display())));
    }
    Ok(Target::Done(manifest))
}

/// The error for a file operation that failed.
fn failed(what: &str, path: &Path, e: &io::Error) -> WorldError {
    WorldError::new(74, format!("cannot {what} {}: {e}", path.display()))
}

/// Steps 1 and 2 of §5.4: writes `ingress.bin.tmp` record by record, then moves it into place.
///
/// It ends with [`StreamWriter::finish`] or [`StreamWriter::abandon`]; one that is only dropped leaves its
/// temporary file, as a killed process does.
pub(crate) struct StreamWriter<'a> {
    files: &'a mut dyn Files,
    dir: PathBuf,
    file: Box<dyn OutFile>,
    /// Records not written yet.
    pending: Vec<u8>,
    bytes: u64,
    hash: Sha256,
}

impl<'a> StreamWriter<'a> {
    /// Creates the directory if it is missing, and the temporary file (WORLD-078, WORLD-083).
    // @spec NC-GYM-CARD-WORLD-078, NC-GYM-CARD-WORLD-083
    pub(crate) fn create(files: &'a mut dyn Files, dir: &Path) -> Result<StreamWriter<'a>, WorldError> {
        let tmp = dir.join(INGRESS_TMP);
        let created = match files.create_dir(dir) {
            Ok(()) => files.create(&tmp).map_err(|e| failed("create", &tmp, &e)),
            Err(e) => Err(failed("create", dir, &e)),
        };
        match created {
            Ok(file) => Ok(StreamWriter { files, dir: dir.to_owned(), file, pending: Vec::with_capacity(CHUNK), bytes: 0, hash: Sha256::new() }),
            Err(e) => {
                remove_temporaries(files, dir);
                Err(e)
            }
        }
    }
    /// Appends one record. 74 when the write fails; the caller then drops the writer through [`StreamWriter::abandon`].
    // @spec NC-GYM-CARD-WORLD-076
    pub(crate) fn push(&mut self, record: &WireRecord) -> Result<(), WorldError> {
        self.pending.extend_from_slice(nc_abi::bytemuck::bytes_of(record));
        if self.pending.len() >= CHUNK {
            self.write_pending()?;
        }
        Ok(())
    }
    fn write_pending(&mut self) -> Result<(), WorldError> {
        self.file.write_all(&self.pending).map_err(|e| failed("write", &self.dir.join(INGRESS_TMP), &e))?;
        self.hash.update(&self.pending);
        self.bytes = self.bytes.wrapping_add(self.pending.len() as u64);
        self.pending.clear();
        Ok(())
    }
    fn put_in_place(&mut self) -> Result<(), WorldError> {
        self.write_pending()?;
        let tmp = self.dir.join(INGRESS_TMP);
        self.file.sync().map_err(|e| failed("sync", &tmp, &e))?;
        self.files.rename(&tmp, &self.dir.join(INGRESS)).map_err(|e| failed("rename to its final name", &tmp, &e))?;
        self.files.sync_dir(&self.dir).map_err(|e| failed("sync", &self.dir, &e))
    }
    /// Syncs, renames to `ingress.bin` and syncs the directory (WORLD-079). On a failure it cleans up as §5.4 says.
    // @spec NC-GYM-CARD-WORLD-079, NC-GYM-CARD-WORLD-080, NC-GYM-CARD-WORLD-082, NC-GYM-CARD-WORLD-208
    pub(crate) fn finish(mut self) -> Result<FileFacts, WorldError> {
        match self.put_in_place() {
            Ok(()) => Ok(FileFacts { bytes: self.bytes, sha256: self.hash.finalize().into() }),
            Err(e) => {
                self.abandon();
                Err(e)
            }
        }
    }
    /// Removes the temporary file (WORLD-055, WORLD-208).
    // @spec NC-GYM-CARD-WORLD-208
    pub(crate) fn abandon(self) {
        let StreamWriter { files, dir, file, .. } = self;
        drop(file);
        remove_temporaries(files, &dir);
    }
}

/// Removes both temporary files, so that a leftover of a killed call goes as well (WORLD-208). A file that
/// is not there is no failure, and one that cannot be removed must not hide the error that led here.
fn remove_temporaries(files: &mut dyn Files, dir: &Path) {
    let _ = files.remove(&dir.join(INGRESS_TMP));
    let _ = files.remove(&dir.join(MANIFEST_TMP));
}

/// Step 3 of §5.4: writes the manifest through `ingress.manifest.tmp` (WORLD-080, WORLD-081, WORLD-208, WORLD-234).
///
/// A failure before the rename leaves an `ingress.manifest` that stood there; one after it leaves none.
// @spec NC-GYM-CARD-WORLD-077, NC-GYM-CARD-WORLD-081, NC-GYM-CARD-WORLD-082, NC-GYM-CARD-WORLD-208, NC-GYM-CARD-WORLD-234, NC-GYM-CARD-WORLD-236
pub(crate) fn write_manifest(files: &mut dyn Files, dir: &Path, manifest: &Manifest) -> Result<(), WorldError> {
    let (tmp, path) = (dir.join(MANIFEST_TMP), dir.join(MANIFEST));
    let mut renamed = false;
    let mut write = || {
        let mut file = files.create(&tmp).map_err(|e| failed("create", &tmp, &e))?;
        file.write_all(&manifest.to_bytes()).map_err(|e| failed("write", &tmp, &e))?;
        file.sync().map_err(|e| failed("sync", &tmp, &e))?;
        files.rename(&tmp, &path).map_err(|e| failed("rename to its final name", &tmp, &e))?;
        renamed = true;
        files.sync_dir(dir).map_err(|e| failed("sync", dir, &e))
    };
    let written = write();
    if written.is_err() {
        let _ = files.remove(if renamed { &path } else { &tmp });
    }
    written
}

#[cfg(test)]
mod tests;
