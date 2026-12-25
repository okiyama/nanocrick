// lane: proof-core
//! `card-year export` (`proof-design.md` §2).

use super::check::io_error;
use super::common::print;
use super::image::{choose, Image, Wanted};
use super::{rundir, CommandEnd, ProofError};
use crate::run::files;
use nanocrick::{savepoint, NcError};
use std::ffi::OsString;
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::path::{Component, Path, PathBuf};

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

/// The directories of a run directory that hold other files of it, but the kill directories.
const OWN_DIRECTORIES: [&str; 3] = [rundir::IMAGES, super::fixtures::BASE_DIR, rundir::COMPARE_SCRATCH];

/// Whether a name is `kill-<K>-<M>` or `kill-at-<16 hex>` (§2.1).
fn is_kill_directory(name: &str) -> bool {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let hex = |text: &str| text.len() == 16 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    match name.strip_prefix("kill-").and_then(|rest| rest.split_once('-')) {
        Some(("at", plans)) => hex(plans),
        Some((seed, kills)) => digits(seed) && digits(kills),
        None => false,
    }
}

/// Whether a path below a run directory is one of its own files, or is or lies in one of its directories. A path with `..`
/// says nothing about where it leads.
fn is_own(below: &Path) -> bool {
    if below.components().any(|part| part == Component::ParentDir) {
        return false;
    }
    let first = below.iter().next().unwrap_or_default().to_string_lossy();
    OWN_DIRECTORIES.contains(&&*first) || is_kill_directory(&first) || OWN_FILES.iter().any(|own| below == Path::new(own))
}

/// The longest chain of links that is followed, the limit of the operating system.
const LINKS: u32 = 40;

/// Whether `file` is, or lies in, a place that the link `at` leads to, by way of further links or at the end.
fn leads_to(mut at: PathBuf, file: &Path) -> bool {
    for _ in 0..LINKS {
        let Ok(to) = at.read_link() else { return false };
        let next = at.parent().unwrap_or(Path::new("/")).join(to);
        // The place may not exist yet; its directory then does, or `file` could not be written there.
        let place = match (next.parent().and_then(|p| p.canonicalize().ok()), next.file_name()) {
            (Some(directory), Some(name)) => Ok(directory.join(name)),
            _ => next.canonicalize(),
        };
        let Ok(place) = place else { return false };
        if file.starts_with(&place) {
            return true;
        }
        at = place;
    }
    false
}

/// Whether an entry of `directory`, at any depth, is a link that leads to `file`. Links are not walked into, so the search ends.
fn is_linked_from_inside(directory: &Path, file: &Path) -> bool {
    std::fs::read_dir(directory).into_iter().flatten().flatten().any(|entry| match entry.file_type() {
        Ok(kind) if kind.is_symlink() => leads_to(entry.path(), file),
        Ok(kind) => kind.is_dir() && is_linked_from_inside(&entry.path(), file),
        Err(_) => false,
    })
}

/// Whether a name of the run directory `run`, or an entry of one of its directories, is a link that leads to `file`.
fn is_linked_from(run: &Path, file: &Path) -> bool {
    let kills = std::fs::read_dir(run).into_iter().flatten().flatten().map(|entry| entry.file_name()).filter(|name| is_kill_directory(&name.to_string_lossy()));
    let mut directories = OWN_DIRECTORIES.iter().map(OsString::from).chain(kills).map(|name| run.join(name));
    OWN_FILES.iter().any(|name| leads_to(run.join(name), file))
        || directories.any(|at| match at.symlink_metadata() {
            Ok(found) if found.is_symlink() => leads_to(at, file),
            Ok(found) => found.is_dir() && is_linked_from_inside(&at, file),
            Err(_) => false,
        })
}

/// Whether the file to write belongs to a run: to `dir`, or to another directory on its path that holds a manifest. `file` has
/// its directory part resolved, `given` is absolute and has not. Of `dir` alone `export.bin` is free, and the directories
/// that `dir` lies in do not count for a file in `dir`.
// @spec NC-GYM-CARD-PROOF-063, NC-GYM-CARD-PROOF-573, NC-GYM-CARD-PROOF-1009
fn belongs_to_a_run(file: &Path, given: &Path, dir: &Path) -> bool {
    // A directory that does not exist holds no file to replace; the command ends at its lock.
    let dir = dir.canonicalize().ok();
    for path in [file, given] {
        for above in path.ancestors().skip(1) {
            let is_dir = dir.is_some() && above.canonicalize().ok() == dir;
            if !is_dir && above.join(files::MANIFEST).symlink_metadata().is_err() {
                continue;
            }
            let below = path.strip_prefix(above).unwrap_or(path);
            if is_own(below) || (!is_dir && below == Path::new(rundir::EXPORT)) || is_linked_from(above, file) {
                return true;
            }
            if is_dir {
                break;
            }
        }
    }
    dir.is_some_and(|dir| is_linked_from(&dir, file))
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
    let absolute = std::path::absolute(&given).map_err(|e| io_error(&given, &e))?;
    if to.is_some() && belongs_to_a_run(&path, &absolute, dir) {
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
