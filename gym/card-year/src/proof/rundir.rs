// lane: proof-core
//! The run directory: names, the default directory, `command.lock`, removal of results (`proof-design.md`
//! §2, §2.1, §2.3). The names of the pipeline's own files are in `run::files`.

use super::{ProofError, Scale};
use crate::world::{MutationRequest, WorldParams};
use std::fs::File;
use std::path::{Path, PathBuf};

/// What was committed (§2.1).
pub const EPOCHS: &str = "epochs.tsv";
/// Kept images.
pub const IMAGES: &str = "images";
/// The export of the newest valid image.
pub const EXPORT: &str = "export.bin";
/// The text printed to stdout.
pub const DIGEST: &str = "digest.txt";
/// The lock of a command.
pub const COMMAND_LOCK: &str = "command.lock";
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
    let _ = (dir, epoch_id);
    todo!()
}

/// `life-<j>.tsv` below `dir` (§2.1).
pub fn life_path(dir: &Path, life: u64) -> PathBuf {
    let _ = (dir, life);
    todo!()
}

/// `kill-<K>-<M>` (§2.1).
pub fn seeded_kill_dir(dir: &Path, seed: u64, kills: u32) -> PathBuf {
    let _ = (dir, seed, kills);
    todo!()
}

/// `kill-at-<16 hex>` from the plans (§2.1).
pub fn planned_kill_dir(dir: &Path, plans: &[super::plan::Plan]) -> PathBuf {
    let _ = (dir, plans);
    todo!()
}

/// The default directory's name, `<name>-<16 hex>`, without `target/card-year/` (§2; PROOF-004, PROOF-005).
pub fn default_name(name: &str, params: &WorldParams, mutations: Option<&MutationRequest>) -> Result<String, ProofError> {
    let _ = (name, params, mutations);
    todo!()
}

/// The lock on `command.lock`; dropping it releases the lock.
#[derive(Debug)]
pub struct CommandLock {
    _file: File,
}

/// Takes `command.lock` exclusively and without waiting, exit 75 when it is held (§2.1; PROOF-017, PROOF-020, PROOF-021).
pub fn lock_command(dir: &Path) -> Result<CommandLock, ProofError> {
    let _ = dir;
    todo!()
}

/// Removes the results of earlier runs in the order of §2.3 and syncs the directory (PROOF-058 to PROOF-060,
/// PROOF-430). The caller has made the refusals and holds both locks.
pub fn remove_results(dir: &Path) -> Result<(), ProofError> {
    let _ = dir;
    todo!()
}

/// The file operations of [`remove_results`], so that a test can record their order.
pub trait DirOps {
    /// Removes a file, or a directory with all it holds. A path that does not exist is no error.
    fn remove(&mut self, path: &Path) -> std::io::Result<()>;
    /// Makes the entries of a directory durable.
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()>;
}

/// [`DirOps`] over the file system.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsDir;

impl DirOps for OsDir {
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        let _ = path;
        todo!()
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        let _ = dir;
        todo!()
    }
}

/// [`remove_results`] through the given operations.
pub fn remove_results_with(dir: &Path, ops: &mut dyn DirOps) -> Result<(), ProofError> {
    let _ = (dir, ops);
    todo!()
}

/// A run directory over the same stream: the ingress as a hard link, the manifest as a copy (§2.1).
pub fn link_stream(from: &Path, to: &Path) -> Result<(), ProofError> {
    let _ = (from, to);
    todo!()
}

/// The time limit of one life (§5.1; PROOF-117).
pub fn life_time_limit(scale: Option<Scale>) -> Result<std::time::Duration, ProofError> {
    let _ = scale;
    todo!()
}
