// lane: proof-core
//! `card-year export` (`proof-design.md` §2).

use super::check::io_error;
use super::common::print;
use super::image::{choose, Image, Wanted};
use super::{rundir, CommandEnd, ProofError};
use crate::run::files;
use nanocrick::{savepoint, NcError};
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// The files of a run directory that are no results: the stream, the temporary files of the generator, and the locks.
const STREAM_AND_LOCKS: [&str; 7] = [files::INGRESS, files::MANIFEST, "ingress.bin.tmp", "ingress.manifest.tmp", files::LOCK, rundir::COMMAND_LOCK, rundir::LIFE_LOCK];

/// Every file that the design names for a run directory (§2.1, `../engine/engine-design.md` §5.3) but `export.bin`,
/// the export's own. The results are those that `--fresh` removes, so that no second list of them has to follow the first.
fn own_files() -> impl Iterator<Item = &'static str> {
    STREAM_AND_LOCKS.into_iter().chain(rundir::RESULT_FILES).filter(|name| *name != rundir::EXPORT)
}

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

/// The longest chain of links that is followed, the limit of the operating system.
const LINKS: u32 = 40;

/// A directory by its device and file number, the same by whatever path it is found.
type Identity = (u64, u64);

fn identity(directory: &Path) -> std::io::Result<Identity> {
    directory.metadata().map(|found| (found.dev(), found.ino()))
}

/// Whether an error says that nothing is there. Any other leaves open what is.
fn is_absent(e: &std::io::Error) -> bool {
    matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

/// Follows `path` from the directory `at`, which has no link in it, and calls `pass` at every lookup that the system makes on the
/// way, with the directory it is made in and the part looked up, a name or `..`. Returns the place at the end, without a link in
/// it, or `None` when nothing is there.
///
/// It is no copy of the system's walk. It can go further: `..` after a plain file leads to the file's directory, the links are
/// counted from 0 in each call, and the callers give a relative path from the root. And it goes by text, so it goes elsewhere where
/// the text of a link in `/proc`, or of the path of the current directory, is not where the system goes (§2.1).
fn follow(mut at: PathBuf, path: &Path, pass: &mut dyn FnMut(&Path, &OsStr)) -> Result<Option<PathBuf>, ProofError> {
    let parts = |path: &Path| path.components().rev().map(|part| part.as_os_str().to_owned()).collect::<Vec<_>>();
    let mut rest = parts(path);
    let mut links = 0;
    while let Some(part) = rest.pop() {
        if part == "/" {
            at = PathBuf::from("/");
            continue;
        }
        // Before the kinds of parts are told apart: a directory is passed whichever way the path leaves it.
        pass(&at, &part);
        if part == ".." {
            at.pop();
        } else if part != "." {
            let next = at.join(&part);
            let to = match next.symlink_metadata() {
                Ok(found) if found.is_symlink() => next.read_link().map(Some),
                Ok(_) => Ok(None),
                Err(e) => Err(e),
            };
            match to {
                Ok(None) => at = next,
                Ok(Some(_)) if links == LINKS => return Ok(None),
                Ok(Some(to)) => {
                    links += 1;
                    rest.extend(parts(&to));
                }
                Err(e) if is_absent(&e) => return Ok(None),
                Err(e) => return Err(NcError::io(next.display(), e).into()),
            }
        }
    }
    Ok(Some(at))
}

/// The names that run directories reach (§2.1): what an export may not replace.
#[derive(Default)]
struct Reached {
    /// Single names, each with its directory.
    names: BTreeSet<(Identity, OsString)>,
    /// Directories of which every name is reached.
    whole: BTreeSet<Identity>,
    /// Those of `whole` that are still to be listed.
    to_list: Vec<PathBuf>,
    /// The first place that could not be read.
    unread: Option<ProofError>,
}

impl Reached {
    /// The value, or `None` where nothing is there or the place cannot be read; the second is noted.
    fn noted<T>(&mut self, at: &Path, result: std::io::Result<T>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(e) => {
                if !is_absent(&e) {
                    self.unread.get_or_insert_with(|| NcError::io(at.display(), e).into());
                }
                None
            }
        }
    }

    /// Adds every name passed on the way of `path` from `at`, and returns the place at its end.
    fn add_way(&mut self, at: &Path, path: &Path) -> Option<PathBuf> {
        let mut passed = Vec::new();
        let end = follow(at.to_path_buf(), path, &mut |directory, name| passed.push((directory.to_path_buf(), name.to_owned())));
        for (directory, name) in passed {
            if let Some(directory) = self.noted(&directory, identity(&directory)) {
                self.names.insert((directory, name));
            }
        }
        end.unwrap_or_else(|e| {
            self.unread.get_or_insert(e);
            None
        })
    }

    /// Adds a name of `directory`, and all that it leads to or holds; but not what the directory `spared` holds, when the name is that
    /// directory itself and no link to it.
    fn add(&mut self, directory: &Path, name: &OsStr, spared: Option<Identity>) {
        let Some(end) = self.add_way(directory, Path::new(name)) else { return };
        if !self.noted(&end, end.symlink_metadata()).is_some_and(|found| found.is_dir()) {
            return;
        }
        let Some(found) = self.noted(&end, identity(&end)) else { return };
        let is_link = end != directory.join(name);
        if (is_link || spared != Some(found)) && self.whole.insert(found) {
            self.to_list.push(end);
        }
    }

    /// The names in a directory.
    fn list(&mut self, directory: &Path) -> Vec<OsString> {
        let names = std::fs::read_dir(directory).and_then(|entries| entries.map(|entry| Ok(entry?.file_name())).collect());
        self.noted(directory, names).unwrap_or_default()
    }

    /// Adds what the run directory `run` reaches. `name` is the name to write, which may be that of a kill directory to come.
    /// `spared` is a directory whose names the run does not reach by finding it in a directory that it lists. The directories that the
    /// run has by name are never spared: what is in them is its own.
    fn add_run(&mut self, run: &Path, name: &OsStr, spared: Option<Identity>) {
        for own in own_files().chain(OWN_DIRECTORIES) {
            self.add(run, OsStr::new(own), None);
        }
        for kill in self.list(run).iter().map(OsString::as_os_str).chain([name]).filter(|name| is_kill_directory(&name.to_string_lossy())) {
            self.add(run, kill, None);
        }
        while let Some(directory) = self.to_list.pop() {
            for name in self.list(&directory) {
                self.add(&directory, &name, spared);
            }
        }
    }
}

/// Whether a run directory reaches the name to write: `dir`, or another that the path to it passes. `file` has its directory
/// part resolved, `given` is absolute and has not. A place that cannot be read is an error, unless the name is reached anyway.
// @spec NC-GYM-CARD-PROOF-063, NC-GYM-CARD-PROOF-573, NC-GYM-CARD-PROOF-1009, NC-GYM-CARD-PROOF-1140, NC-GYM-CARD-PROOF-1141, NC-GYM-CARD-PROOF-1142
fn is_reached(file: &Path, given: &Path, dir: &Path) -> Result<bool, ProofError> {
    let (Some(parent), Some(name)) = (file.parent(), file.file_name()) else { return Ok(false) };
    let target = identity(parent).map_err(|e| NcError::io(parent.display(), e))?;
    let mut reached = Reached::default();
    let absolute = std::path::absolute(dir).map_err(|e| io_error(dir, &e))?;
    // A `DIR` that does not exist holds no file to replace; the command ends at its lock.
    let dir = reached.add_way(Path::new("/"), &absolute);
    let own = dir.as_ref().and_then(|dir| reached.noted(dir, identity(dir)));
    // Every directory above one that is passed is passed too, since the way begins at the root.
    let mut passed = BTreeSet::from([parent.to_path_buf()]);
    follow(PathBuf::from("/"), given.parent().unwrap_or(given), &mut |directory, _| {
        passed.insert(directory.to_path_buf());
    })?;
    if let Some(dir) = &dir {
        reached.add_run(dir, name, None);
    }
    // A run that a kill run kept inside another can be exported into itself.
    let spared = own.filter(|own| parent.ancestors().any(|above| identity(above).ok() == Some(*own)));
    for run in passed {
        let manifest = run.join(files::MANIFEST);
        let is_other = reached.noted(&run, identity(&run)).is_some_and(|found| Some(found) != own);
        if is_other && reached.noted(&manifest, manifest.symlink_metadata()).is_some() {
            reached.add(&run, OsStr::new(rundir::EXPORT), None);
            reached.add_run(&run, name, spared);
        }
    }
    if reached.whole.contains(&target) || reached.names.contains(&(target, name.to_owned())) {
        return Ok(true);
    }
    reached.unread.map_or(Ok(false), Err)
}

/// The path to write, its directory part resolved and its last name not followed. Refused with 64, before anything is
/// written, are a target that is neither a plain file nor a link, and a name that a run reaches (§2.1).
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
    if to.is_some() && is_reached(&path, &absolute, dir)? {
        return Err(ProofError::usage(format!("--out {} names a file that a run directory needs", given.display())));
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
