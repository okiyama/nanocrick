// lane: fix-files
//! What stands in a run directory before `run` opens or removes anything there (`proof-design.md` §2.1, §2.3).

use super::super::common::{code, decimal};
use super::super::fixtures::BASE_DIR;
use super::super::rundir::{self, COMMAND_LOCK, COMPARE_SCRATCH, EPOCHS, IMAGES, RESULT_FILES};
use super::super::ProofError;
use crate::run::{files, kind};
use nanocrick::NcError;
use std::path::Path;

/// What a `run` will open beside its locks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Opens {
    /// The results of earlier runs; not under `--fresh`, which removes them unopened.
    pub results: bool,
    /// The temporary files of the generator and `base/`: the stream has to be made.
    pub stream: bool,
    /// `images/`, for `--keep-images` or `--check-invariants`.
    pub images: bool,
}

/// Refuses a run directory in which something other than a file of a run stands at a name that `run` will open. Creates
/// and changes nothing; a directory that does not exist passes (PROOF-985 to PROOF-987, PROOF-990).
// @spec NC-GYM-CARD-PROOF-985, NC-GYM-CARD-PROOF-986, NC-GYM-CARD-PROOF-987, NC-GYM-CARD-PROOF-990
pub(crate) fn judge_kinds(dir: &Path, opens: Opens) -> Result<(), ProofError> {
    for name in [COMMAND_LOCK, files::LOCK] {
        kind::plain(&dir.join(name))?;
    }
    if opens.results {
        for name in RESULT_FILES {
            kind::plain(&dir.join(name))?;
        }
    }
    if opens.stream {
        let base = dir.join(BASE_DIR);
        kind::directory(&base)?;
        for at in [dir, &base] {
            for name in [files::INGRESS, files::MANIFEST] {
                kind::plain(&at.join(format!("{name}.tmp")))?;
            }
        }
        for name in [files::INGRESS, files::MANIFEST] {
            kind::unlinked(&base.join(name))?;
        }
    }
    if opens.results && opens.images {
        judge_images(dir)?;
    }
    Ok(())
}

/// The names a life opens itself; those of the pipeline are for `start` to judge.
// @spec NC-GYM-CARD-PROOF-985, NC-GYM-CARD-PROOF-987
pub(crate) fn judge_kinds_of_a_life(dir: &Path, images: bool) -> Result<(), ProofError> {
    kind::plain(&dir.join(EPOCHS))?;
    if images {
        judge_images(dir)?;
    }
    Ok(())
}

fn judge_images(dir: &Path) -> Result<(), ProofError> {
    let images = dir.join(IMAGES);
    kind::directory(&images)?;
    for name in names(&images)? {
        match kept_image(&name) {
            Some(false) => kind::unlinked(&images.join(&name)).map(|_| ())?,
            Some(true) => kind::plain(&images.join(&name))?,
            None => {}
        }
    }
    Ok(())
}

/// The names in a directory, sorted; none when it does not exist.
fn names(dir: &Path) -> Result<Vec<String>, NcError> {
    let io = |e| NcError::io(dir.display(), e);
    if kind::entry(dir)?.is_none() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(io)? {
        // A name that is no text is none of this program's.
        names.push(entry.map_err(io)?.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

/// Whether a name is that of a kept image, `Some(true)` for its temporary form. An epoch id has one spelling.
fn kept_image(name: &str) -> Option<bool> {
    let (name, temporary) = name.strip_suffix(".tmp").map_or((name, false), |name| (name, true));
    let id = name.strip_prefix("epoch-")?.strip_suffix(".img")?;
    decimal::<u64>(id).filter(|n| *n > 0 && n.to_string() == id).map(|_| temporary)
}

/// Refuses what `--fresh` would remove and no command of this program makes, with `CARD-E-FOREIGN-FILE`
/// (§2.3; PROOF-983). Changes nothing.
// @spec NC-GYM-CARD-PROOF-983
pub(crate) fn refuse_foreign(dir: &Path) -> Result<(), ProofError> {
    for name in RESULT_FILES {
        require_file(&dir.join(name))?;
    }
    let scratch = dir.join(COMPARE_SCRATCH);
    require_images(&dir.join(IMAGES))?;
    if !require_directory(&scratch)? {
        return Ok(());
    }
    for name in names(&scratch)? {
        let path = scratch.join(&name);
        let file = [files::INGRESS, files::MANIFEST, files::LOCK, COMMAND_LOCK].contains(&&*name) || RESULT_FILES.contains(&&*name);
        match file {
            true => require_file(&path)?,
            false if name == IMAGES => require_images(&path)?,
            false => return Err(foreign(&path)),
        }
    }
    Ok(())
}

fn foreign(path: &Path) -> ProofError {
    ProofError::refusal(code::FOREIGN_FILE, format!("{}: no command of card-year makes this, and --fresh would remove it; nothing was removed", path.display()))
}

/// Nothing, a regular file or a link, which is removed as such.
fn require_file(path: &Path) -> Result<(), ProofError> {
    match kind::entry(path)? {
        Some(found) if !found.is_file() && !found.is_symlink() => Err(foreign(path)),
        _ => Ok(()),
    }
}

/// Whether to look inside: a directory that is no link. Refuses a file.
fn require_directory(path: &Path) -> Result<bool, ProofError> {
    match kind::entry(path)? {
        Some(found) if !found.is_dir() && !found.is_symlink() => Err(foreign(path)),
        found => Ok(found.is_some_and(|found| found.is_dir())),
    }
}

fn require_images(images: &Path) -> Result<(), ProofError> {
    if require_directory(images)? {
        for name in names(images)? {
            let path = images.join(&name);
            if kept_image(&name).is_none() {
                return Err(foreign(&path));
            }
            require_file(&path)?;
        }
    }
    Ok(())
}

/// The first result of a run that stands in the directory, `epochs.tsv` aside, which may hold none.
pub(crate) fn first_result(dir: &Path) -> Result<Option<&'static str>, ProofError> {
    for name in rundir::RESULTS.into_iter().filter(|name| *name != EPOCHS) {
        if kind::entry(&dir.join(name))?.is_some() {
            return Ok(Some(name));
        }
    }
    Ok(None)
}
