// lane: proof-core
//! `card-year export` (`proof-design.md` §2).

use super::check::io_error;
use super::common::print;
use super::image::{choose, Image, Wanted};
use super::{rundir, CommandEnd, ProofError};
use crate::run::files;
use nanocrick::{savepoint, NcError};
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Every file that the design names for a run directory (§2.1, `../engine/engine-design.md` §5.3) but `export.bin`,
/// the export's own.
const OWN_FILES: [&str; 13] = [
    files::INGRESS,
    files::MANIFEST,
    files::IMAGE_A,
    files::IMAGE_B,
    "sp.a.tmp",
    "sp.b.tmp",
    "export.bin.tmp",
    files::EGRESS,
    files::DLQ,
    files::LOCK,
    rundir::EPOCHS,
    rundir::DIGEST,
    rundir::COMMAND_LOCK,
];

/// Whether a path below a run directory is one of its own files, or lies in one of its directories of other files,
/// `images/`, `base/`, `compare.tmp/` and `kill-…/`.
fn is_own(below: &Path) -> bool {
    let first = below.iter().next().unwrap_or_default().to_string_lossy();
    let in_own_directory = [rundir::IMAGES, super::fixtures::BASE_DIR, rundir::COMPARE_SCRATCH].contains(&&*first) || first.starts_with("kill-");
    in_own_directory || OWN_FILES.iter().any(|own| below == Path::new(own))
}

/// Whether `file`, whose directory part is resolved, belongs to a run: to `dir`, or else to a directory above it that holds a
/// manifest. Of `dir` alone `export.bin` is free.
// @spec NC-GYM-CARD-PROOF-063, NC-GYM-CARD-PROOF-573, NC-GYM-CARD-PROOF-1009
fn belongs_to_a_run(file: &Path, dir: &Path) -> bool {
    // A directory that does not exist holds no file to replace; the command ends at its lock.
    if let Some(below) = dir.canonicalize().ok().and_then(|dir| file.strip_prefix(dir).ok()) {
        return is_own(below);
    }
    let runs = file.ancestors().skip(1).filter(|above| above.join(files::MANIFEST).symlink_metadata().is_ok());
    runs.filter_map(|run| file.strip_prefix(run).ok()).any(|below| is_own(below) || below == Path::new(rundir::EXPORT))
}

/// The path to write, its directory part resolved and its last name not followed. Refused with 64, before anything is
/// written, are a target that is neither a plain file nor a link, and a file of a run (§2.1).
// @spec NC-GYM-CARD-PROOF-1008
fn target(dir: &Path, to: Option<&Path>) -> Result<PathBuf, ProofError> {
    let given = to.map_or_else(|| dir.join(rundir::EXPORT), Path::to_path_buf);
    let text = given.as_os_str().as_encoded_bytes();
    let name = given.file_name().filter(|_| !text.ends_with(b"/") && !text.ends_with(b"/."));
    let Some(name) = name else { return Err(ProofError::usage(format!("{} names a directory, not a file to write", given.display()))) };
    let parent = given.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let path = parent.canonicalize().map_err(|e| io_error(parent, &e))?.join(name);
    match path.symlink_metadata() {
        Ok(found) if !found.is_file() && !found.is_symlink() => return Err(ProofError::usage(format!("{} exists and is no plain file", given.display()))),
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(io_error(&given, &e)),
    }
    if to.is_some() && belongs_to_a_run(&path, dir) {
        return Err(ProofError::usage(format!("--out {} names a file of a run directory", given.display())));
    }
    Ok(path)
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

/// A temporary file of this process alone, removed when it is dropped before its rename.
struct Temporary {
    path: PathBuf,
    renamed: bool,
}

impl Drop for Temporary {
    fn drop(&mut self) {
        if !self.renamed {
            // The command ends with the error that led here; nothing is left to try for this file.
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// Makes `card-year-export-<process id>-<n>.tmp` with the first `n` that is free. The open fails for a name that anything
/// has, a link that leads nowhere included.
// @spec NC-GYM-CARD-PROOF-1006
fn make_temporary(directory: &Path) -> Result<(Temporary, File), ProofError> {
    let mut n = 0u64;
    loop {
        let path = directory.join(format!("card-year-export-{}-{n}.tmp", std::process::id()));
        match File::options().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((Temporary { path, renamed: false }, file)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => n = n.wrapping_add(1),
            Err(e) => return Err(NcError::io(path.display(), e).into()),
        }
    }
}

/// Puts the bytes of an image under the name `target` by way of a temporary file of its own. `before` is called before
/// each step with the path of the temporary file, and an error it returns is the error of that step.
// @spec NC-GYM-CARD-PROOF-1007, NC-GYM-CARD-PROOF-1010, NC-GYM-CARD-PROOF-1023
pub fn write_whole(target: &Path, image: &[u8], before: &mut dyn FnMut(Step, &Path) -> std::io::Result<()>) -> Result<(), ProofError> {
    let directory = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let (mut temporary, mut file) = make_temporary(directory)?;
    let path = temporary.path.clone();
    let failed = |e| ProofError::from(NcError::io(path.display(), e));
    before(Step::Write, &path).and_then(|()| file.write_all(image)).map_err(failed)?;
    before(Step::Sync, &path).and_then(|()| file.sync_data()).map_err(failed)?;
    before(Step::ReadBack, &path).map_err(failed)?;
    let lost = |why: &str| NcError::new("NC-E-SAVEPOINT-INVALID", format!("{}: read back, {why}", path.display()));
    Image::read(&path)?.ok_or_else(|| lost("it is gone"))?.map_err(|why| lost(&why))?;
    before(Step::Rename, &path).and_then(|()| std::fs::rename(&path, target)).map_err(|e| NcError::io(target.display(), e))?;
    temporary.renamed = true;
    before(Step::SyncDir, &path).and_then(|()| File::open(directory)?.sync_all()).map_err(|e| NcError::io(directory.display(), e).into())
}

/// Writes the export of the last recorded state of `dir`, or of the epoch asked for, to `to`, or to `export.bin`.
// @spec NC-GYM-CARD-PROOF-009, NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-020, NC-GYM-CARD-PROOF-1001, NC-GYM-CARD-PROOF-1003, NC-GYM-CARD-PROOF-1022
pub fn export(dir: &Path, epoch: Option<u64>, to: Option<&Path>, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let file = match to {
        // The lock names a run directory that does not exist.
        None if !dir.exists() => dir.join(rundir::EXPORT),
        _ => target(dir, to)?,
    };
    let _lock = rundir::lock_command(dir)?;
    let whole = choose(dir, &Wanted { epoch, manifest: None, older: false, by_name: "`--epoch`" })?.chosen?.whole;
    write_whole(&file, &whole.bytes, &mut |_, _| Ok(()))?;
    let shown = to.map_or_else(|| dir.join(rundir::EXPORT), Path::to_path_buf);
    print(out, &format!("epoch {}, {} bytes, {}\n", whole.header.epoch_id, savepoint::file_size(whole.header.slot_count), shown.display()))?;
    Ok(CommandEnd::default())
}
