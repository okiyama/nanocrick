// lane: proof-core
//! The run directory: names, the default directory, `command.lock`, removal of results (`proof-design.md`
//! §2, §2.1, §2.3). The names of the pipeline's own files are in `run::files`.

use super::check::io_error;
use super::common::{code, hex};
use super::digest::sha256;
use super::{ProofError, Scale};
use super::run_cmd::entries::refuse_foreign;
use crate::run::{files, kind};
use crate::world::{MutationRequest, WorldParams, GENERATOR_VERSION};
use nanocrick::NcError;
use std::fs::{File, TryLockError};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub mod process;

/// What was committed (§2.1).
pub const EPOCHS: &str = "epochs.tsv";
/// Kept images.
pub const IMAGES: &str = "images";
/// The export of the newest valid image.
pub const EXPORT: &str = "export.bin";
/// The text printed to stdout.
pub const DIGEST: &str = "digest.txt";
/// The export while it is written.
pub const EXPORT_TMP: &str = "export.bin.tmp";
/// The text while it is written.
pub const DIGEST_TMP: &str = "digest.txt.tmp";
/// The lock of a command.
pub const COMMAND_LOCK: &str = "command.lock";
/// The lock of a life, which the life inherits from the process that starts it (§5.1).
pub const LIFE_LOCK: &str = "life.lock";
/// The scratch directory in which `compare` runs the pipeline again.
pub const COMPARE_SCRATCH: &str = "compare.tmp";
/// Of a kill run: the uninterrupted run.
pub const REFERENCE: &str = "reference";
/// Of a kill run: the run that is killed.
pub const KILLED: &str = "killed";
/// Of a kill run: the kill list.
pub const KILLS: &str = "kills.txt";
/// Created by a paused probe (§5.2).
pub const PAUSED: &str = "paused";
/// Ends a pause.
pub const CONTINUE: &str = "continue";

/// `images/epoch-<epoch id>.img` below `dir` (PROOF-030).
pub fn image_path(dir: &Path, epoch_id: u64) -> PathBuf {
    dir.join(IMAGES).join(format!("epoch-{epoch_id}.img"))
}

/// `life-<j>.tsv` below `dir` (§2.1).
pub fn life_path(dir: &Path, life: u64) -> PathBuf {
    dir.join(format!("life-{life}.tsv"))
}

/// `kill-<K>-<M>` (§2.1).
pub fn seeded_kill_dir(dir: &Path, seed: u64, kills: u32) -> PathBuf {
    dir.join(format!("kill-{seed}-{kills}"))
}

/// `kill-at-<16 hex>` from the plans (§2.1).
pub fn planned_kill_dir(dir: &Path, plans: &[super::plan::Plan]) -> PathBuf {
    let text: String = plans.iter().map(|plan| format!("{plan}\n")).collect();
    dir.join(format!("kill-at-{}", first_16_digits(&text)))
}

/// The first 16 lowercase hexadecimal digits of the SHA-256 of a text.
fn first_16_digits(text: &str) -> String {
    hex(&sha256(text.as_bytes())[..8])
}

/// The default directory's name, `<name>-<16 hex>`, without `target/card-year/` (§2; PROOF-004, PROOF-005).
// @spec NC-GYM-CARD-PROOF-004, NC-GYM-CARD-PROOF-005
pub fn default_name(name: &str, params: &WorldParams, mutations: Option<&MutationRequest>) -> Result<String, ProofError> {
    let mut text = params.lines();
    text += &format!("generator_version = {GENERATOR_VERSION}\n");
    if params.rules.version() == 2 {
        text += "rules_version = 2\n";
    }
    if let Some(request) = mutations {
        text += &request.lines()?;
    }
    Ok(format!("{name}-{}", first_16_digits(&text)))
}

/// The lock on `command.lock`, or on another file that serves the same purpose; dropping it releases the lock.
#[derive(Debug)]
pub struct CommandLock {
    pub(super) file: File,
}

impl Drop for CommandLock {
    /// Unlocks instead of only closing the handle: a process that this one is starting holds a copy of the
    /// handle until it runs its own program.
    fn drop(&mut self) {
        // Closing the handle, which follows, is all that is left to try.
        let _ = self.file.unlock();
    }
}

/// Takes `command.lock` exclusively and without waiting, exit 75 when it is held (§2.1; PROOF-017, PROOF-020, PROOF-021).
/// 66 for a directory that does not exist, which is not created.
// @spec NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-020, NC-GYM-CARD-PROOF-021
pub fn lock_command(dir: &Path) -> Result<CommandLock, ProofError> {
    let path = dir.join(COMMAND_LOCK);
    let taken = lock_file(&path).map_err(|e| match e.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => ProofError::from(NcError::new("NC-E-INPUT-MISSING", format!("{}: the run directory does not exist", dir.display()))),
        _ => io_error(&path, &e),
    })?;
    taken.ok_or_else(|| ProofError::refusal(code::LOCKED, format!("{}: another command works on this directory", path.display())))
}

/// Locks a file exclusively and without waiting, and creates it when it does not exist. `None` when the lock is held.
pub fn lock_file(path: &Path) -> std::io::Result<Option<CommandLock>> {
    loop {
        let file = File::options().read(true).write(true).create(true).truncate(false).open(path)?;
        match file.try_lock() {
            Ok(()) if process::is_named(&file, path)? => return Ok(Some(CommandLock { file })),
            // Removed between the two steps, perhaps by a kill run that made room for itself.
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Ok(None),
            Err(TryLockError::Error(e)) => return Err(e),
        }
    }
}

/// Removes the results of earlier runs in the order of §2.3 and syncs the directory (PROOF-058 to PROOF-060,
/// PROOF-430). The caller has made the refusals and holds both locks.
pub fn remove_results(dir: &Path) -> Result<(), ProofError> {
    remove_results_with(dir, &mut OsDir)
}

/// The file operations of `run` outside the engine, so that a test can record their order.
pub trait DirOps {
    /// Removes a file, or a directory with all it holds. A path that does not exist is no error.
    fn remove(&mut self, path: &Path) -> std::io::Result<()>;
    /// Makes the entries of a directory durable.
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()>;
    /// Writes a whole file, over what stands there.
    fn write(&mut self, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        std::fs::write(path, bytes)
    }
    /// Puts a file in the place of another.
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::rename(from, to)
    }
    /// Called when the pipeline has ended and before the export is made. Does nothing; a test changes a file here.
    fn stream_run(&mut self, _dir: &Path) {}
    /// Called when the files of a digest have been read for the last time and before they are compared with what the
    /// run wrote. Does nothing; a test changes a file here.
    fn results_read(&mut self, _dir: &Path) {}
}

/// [`DirOps`] over the file system.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsDir;

impl DirOps for OsDir {
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        // Of a symbolic link the link itself goes, never what it names.
        let removed = match std::fs::symlink_metadata(path) {
            Ok(found) if found.is_dir() => std::fs::remove_dir_all(path),
            Ok(_) => std::fs::remove_file(path),
            Err(e) => Err(e),
        };
        removed.or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) })
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        File::open(dir)?.sync_all()
    }
}

/// The results that are files; `epochs.tsv` is last.
pub const RESULT_FILES: [&str; 11] = [
    files::IMAGE_A,
    files::IMAGE_B,
    files::IMAGE_A_TMP,
    files::IMAGE_B_TMP,
    files::EGRESS,
    files::DLQ,
    EXPORT,
    EXPORT_TMP,
    DIGEST,
    DIGEST_TMP,
    EPOCHS,
];

/// What `--fresh` removes. `epochs.tsv` is last: until it is gone, a directory whose images are gone is refused
/// and does not start over by itself (§2.3).
pub const RESULTS: [&str; 13] = [
    IMAGES,
    COMPARE_SCRATCH,
    files::IMAGE_A,
    files::IMAGE_B,
    files::IMAGE_A_TMP,
    files::IMAGE_B_TMP,
    files::EGRESS,
    files::DLQ,
    EXPORT,
    EXPORT_TMP,
    DIGEST,
    DIGEST_TMP,
    EPOCHS,
];

/// [`remove_results`] through the given operations. Refuses, before the first of them, what this program does not make.
// @spec NC-GYM-CARD-PROOF-058, NC-GYM-CARD-PROOF-059, NC-GYM-CARD-PROOF-060, NC-GYM-CARD-PROOF-430, NC-GYM-CARD-PROOF-747, NC-GYM-CARD-PROOF-983, NC-GYM-CARD-PROOF-995, NC-GYM-CARD-PROOF-996
pub fn remove_results_with(dir: &Path, ops: &mut dyn DirOps) -> Result<(), ProofError> {
    refuse_foreign(dir)?;
    for name in RESULTS {
        let path = dir.join(name);
        if kind::entry(&path)?.is_some() {
            ops.remove(&path).map_err(|e| NcError::io(path.display(), e))?;
        }
    }
    ops.sync_dir(dir).map_err(|e| NcError::io(dir.display(), e).into())
}

/// A run directory over the same stream: the ingress as a hard link, the manifest as a copy (§2.1).
pub fn link_stream(from: &Path, to: &Path) -> Result<(), ProofError> {
    std::fs::create_dir_all(to).map_err(|e| NcError::io(to.display(), e))?;
    let [ingress, manifest] = [files::INGRESS, files::MANIFEST].map(|name| (from.join(name), to.join(name)));
    std::fs::hard_link(&ingress.0, &ingress.1).map_err(|e| io_error(&ingress.0, &e))?;
    std::fs::copy(&manifest.0, &manifest.1).map_err(|e| io_error(&manifest.0, &e))?;
    Ok(())
}

/// The quiet limit of one life, and the limit on the whole duration of other processes, for which `scale` is `None`
/// (§5.1, §15; PROOF-116, PROOF-117).
// @spec NC-GYM-CARD-PROOF-116, NC-GYM-CARD-PROOF-117
pub fn life_time_limit(scale: Option<Scale>) -> Result<std::time::Duration, ProofError> {
    match scale {
        Some(Scale::Fast) => Ok(std::time::Duration::from_secs(300)),
        _ => nc_conformance::cell::time_limit().map_err(ProofError::usage),
    }
}
