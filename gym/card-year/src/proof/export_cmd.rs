// lane: proof-core
//! `card-year export` (`proof-design.md` §2).

use super::common::print;
use super::{rundir, CommandEnd, ProofError};
use crate::run::files;
use nanocrick::savepoint;
use std::io::Write;
use std::path::Path;

/// Every file that the design names for a run directory (§2.1, `../engine/engine-design.md` §5.3) but `export.bin`,
/// the export's own.
const OWN_FILES: [&str; 12] = [
    files::INGRESS,
    files::MANIFEST,
    files::IMAGE_A,
    files::IMAGE_B,
    "sp.a.tmp",
    "sp.b.tmp",
    files::EGRESS,
    files::DLQ,
    files::LOCK,
    rundir::EPOCHS,
    rundir::DIGEST,
    rundir::COMMAND_LOCK,
];

/// Whether `file` is one of the own files of the run directory `dir`, or lies in one of its directories of
/// other files, `images/`, `base/`, `compare.tmp/` and `kill-…/`. Links in the directory part of `file` are resolved.
fn is_own_file(file: &Path, dir: &Path) -> bool {
    let parent = file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    // A directory that does not exist holds no file to replace, and nothing can be written there.
    let (Ok(parent), Ok(dir), Some(name)) = (parent.canonicalize(), dir.canonicalize(), file.file_name()) else { return false };
    let path = parent.join(name);
    let Ok(below) = path.strip_prefix(&dir) else { return false };
    let first = below.iter().next().unwrap_or_default().to_string_lossy();
    let in_own_directory = [rundir::IMAGES, super::fixtures::BASE_DIR, rundir::COMPARE_SCRATCH].contains(&&*first) || first.starts_with("kill-");
    in_own_directory || OWN_FILES.iter().any(|own| below == Path::new(own))
}

/// The steps after the temporary file was made, in their order (§2, *How `export` writes*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Its bytes are written.
    Write,
    /// It is synced.
    Sync,
    /// It is read back and validated.
    ReadBack,
    /// It is renamed onto the target.
    Rename,
    /// The directory is synced.
    SyncDir,
}

/// Puts the bytes of an image under the name `target` by way of a temporary file of its own. `before` is called before
/// each step with the path of the temporary file, and an error it returns is the error of that step.
pub fn write_whole(_target: &Path, _image: &[u8], _before: &mut dyn FnMut(Step, &Path) -> std::io::Result<()>) -> Result<(), ProofError> {
    todo!()
}

/// Writes the export of the newest valid image of `dir` to `to`, or to `export.bin` (PROOF-009, PROOF-417, PROOF-418).
/// A `to` that names a file of the run itself is a usage error: no such command may replace one (PROOF-063, PROOF-573).
// @spec NC-GYM-CARD-PROOF-009, NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-020, NC-GYM-CARD-PROOF-063, NC-GYM-CARD-PROOF-417, NC-GYM-CARD-PROOF-418, NC-GYM-CARD-PROOF-573
pub fn export(dir: &Path, _epoch: Option<u64>, to: Option<&Path>, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    if let Some(file) = to.filter(|file| is_own_file(file, dir)) {
        return Err(ProofError::usage(format!("--out {} names a file of the run directory itself", file.display())));
    }
    let _lock = rundir::lock_command(dir)?;
    let target = to.map_or_else(|| dir.join(rundir::EXPORT), Path::to_path_buf);
    let header = savepoint::export(&dir.join(files::SAVEPOINT_BASE), &target)?;
    print(out, &format!("epoch {}, {} bytes, {}\n", header.epoch_id, savepoint::file_size(header.slot_count), target.display()))?;
    Ok(CommandEnd::default())
}
