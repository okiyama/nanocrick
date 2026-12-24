// lane: proof-compare
//! `card-year compare`, and a run directory as the subject of a comparison (`proof-design.md` §2, §9.2).

use super::args::{CompareArgs, EpochSelection};
use super::compare::{compare_with, Comparison, Subject};
use super::epochs::Epochs;
use super::image::Image;
use super::predict::{self, read_error};
use super::probe::ProbeOptions;
use super::run_cmd::run_directory;
use super::rundir::{image_path, link_stream, lock_command};
use super::{CommandEnd, ProofError};
use crate::run::{check_inputs, files, run_constants, Options};
use crate::world::Manifest;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Compares a finished run directory with the oracle; makes missing images in a scratch directory (§9.2;
/// PROOF-222, PROOF-475). Takes no `command.lock`. The suites call it.
pub fn compare_dir(dir: &Path, epochs: &EpochSelection) -> Result<Comparison, ProofError> {
    Ok(compare_run(dir, epochs)?.0)
}

/// The comparison of a run directory, and the directory to render it from.
// @spec NC-GYM-CARD-PROOF-216, NC-GYM-CARD-PROOF-533
fn compare_run(dir: &Path, epochs: &EpochSelection) -> Result<(Comparison, RunDir), ProofError> {
    let manifest = check_inputs(dir, &Options::default())?;
    let mut model = predict::model(&manifest)?;
    let constants = run_constants(&manifest)?;
    let mut subject =
        RunDir { dir: dir.into(), epochs: Epochs::read(dir)?, manifest, selection: epochs.clone(), again: None, notes: vec![] };
    let mut comparison = compare_with(&mut model, &constants, &mut subject, epochs)?;
    comparison.notes.append(&mut subject.notes);
    Ok((comparison, subject))
}

/// `card-year compare` (PROOF-216 to PROOF-229).
// @spec NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-224, NC-GYM-CARD-PROOF-534
pub fn compare(args: &CompareArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    if !args.dir.is_dir() {
        // Before the lock file would be made. The check names the error.
        check_inputs(&args.dir, &Options::default())?;
        return Err(ProofError::new(66, format!("{} is no directory", args.dir.display())));
    }
    let _lock = lock_command(&args.dir)?;
    let (comparison, subject) = compare_run(&args.dir, &args.epochs)?;
    let text = comparison.render(&subject)?;
    out.write_all(text.as_bytes()).map_err(|e| ProofError::new(74, format!("the report cannot be written: {e}")))?;
    Ok(command_end(&comparison))
}

/// What a comparison means for the exit code: a difference is a failed check, an epoch the run did not commit
/// or a comparison of nothing is something that could not be done (§2; PROOF-224, PROOF-471).
// @spec NC-GYM-CARD-PROOF-224, NC-GYM-CARD-PROOF-471
pub fn command_end(comparison: &Comparison) -> CommandEnd {
    let failed: Vec<String> = comparison.difference.iter().map(|d| d.summary()).collect();
    let mut unavailable: Vec<String> =
        comparison.not_committed.iter().map(|id| format!("epoch {id} was not committed by this run")).collect();
    // Whatever kept the comparison from passing, it is never exit 0.
    if failed.is_empty() && unavailable.is_empty() && !comparison.passed() {
        let what = if comparison.compared.is_empty() { "no epoch was compared" } else { "the sinks were not compared" };
        unavailable.push(what.into());
    }
    CommandEnd { failed, unavailable }
}

/// A run directory whose inputs were checked.
struct RunDir {
    dir: PathBuf,
    manifest: Manifest,
    epochs: Epochs,
    /// The request, which tells a run made again which images to keep.
    selection: EpochSelection,
    /// The run made again, once an image was missing.
    again: Option<Again>,
    notes: Vec<String>,
}

impl RunDir {
    /// Judges one file as the image of an epoch: `None` when it does not exist, the inner `Err` when it is no
    /// valid image. An image of another run is refused.
    fn read(&mut self, path: &Path) -> Result<Option<Result<Image, String>>, ProofError> {
        let Some(found) = Image::read(path)? else { return Ok(None) };
        let image = match found {
            Ok(image) => image,
            Err(why) => return Ok(Some(Err(format!("{}: {why}", path.display())))),
        };
        if let Some(note) = run_tag_note(&image, &self.manifest)? {
            self.notes.push(format!("{}: {note}", path.display()));
        }
        Ok(Some(Ok(image)))
    }
}

/// The line to print about an image that carries no run tag. An image of another run is refused with
/// `CARD-E-IMAGE-FOREIGN` (PROOF-536 to PROOF-538).
fn run_tag_note(image: &Image, manifest: &Manifest) -> Result<Option<&'static str>, ProofError> {
    // TODO: `Ok((image::check_belongs(image, manifest)? == RunTag::Absent).then_some(image::UNTAGGED))`, once
    // the lane proof-core is merged.
    let _ = (image, manifest);
    todo!("image::check_belongs of the lane proof-core")
}

fn read_file(path: &Path) -> Result<Vec<u8>, ProofError> {
    std::fs::read(path).map_err(|e| read_error(&path.display().to_string(), &e))
}

impl Subject for RunDir {
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError> {
        let path = self.dir.join(files::INGRESS);
        let file = std::fs::File::open(&path).map_err(|e| read_error(&path.display().to_string(), &e))?;
        Ok(Box::new(file))
    }
    fn epochs(&self) -> &Epochs {
        &self.epochs
    }
    // @spec NC-GYM-CARD-PROOF-222, NC-GYM-CARD-PROOF-475, NC-GYM-CARD-PROOF-476
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError> {
        let kept = image_path(&self.dir, epoch_id);
        if let Some(found) = self.read(&kept)? {
            return Ok(found.and_then(|image| match image.header.epoch_id {
                id if id == epoch_id => Ok(image),
                id => Err(format!("{}: it is an image of epoch {id}", kept.display())),
            }));
        }
        for name in [files::IMAGE_A, files::IMAGE_B] {
            // One of the pair may be torn or of another epoch; that is no finding about this one.
            if let Some(Ok(image)) = self.read(&self.dir.join(name))? {
                if image.header.epoch_id == epoch_id {
                    return Ok(Ok(image));
                }
            }
        }
        if self.again.is_none() {
            let keep = match &self.selection {
                EpochSelection::Last => EpochSelection::Ids(vec![epoch_id]),
                other => other.clone(),
            };
            self.again = Some(Again::run(&self.dir, keep)?);
        }
        let again = self.again.as_ref().expect("made above").dir.clone();
        let found = self.read(&image_path(&again, epoch_id))?;
        Ok(found.unwrap_or_else(|| Err("none was kept, and the pipeline run again over the same stream did not commit the epoch".into())))
    }
    fn egress(&self) -> Result<Vec<u8>, ProofError> {
        read_file(&self.dir.join(files::EGRESS))
    }
    fn dlq(&self) -> Result<Vec<u8>, ProofError> {
        read_file(&self.dir.join(files::DLQ))
    }
}

/// The scratch directory of a run made again, inside the run directory so that the ingress can be a hard link.
/// It is removed when the comparison ends.
struct Again {
    dir: PathBuf,
}

/// The name of the scratch directory.
const AGAIN: &str = "compare.tmp";

impl Again {
    fn run(of: &Path, keep: EpochSelection) -> Result<Again, ProofError> {
        let dir = of.join(AGAIN);
        let error = |e: std::io::Error| ProofError::new(74, format!("{}: {e}", dir.display()));
        // What a comparison that was killed left.
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(error)?;
        }
        std::fs::create_dir_all(&dir).map_err(error)?;
        let again = Again { dir: dir.clone() };
        link_stream(of, &dir)?;
        // Its own checks are those of `run`. Here only its images count, and they are compared.
        run_directory(&dir, &Options::default(), ProbeOptions { keep_images: Some(keep), ..ProbeOptions::default() })?;
        Ok(again)
    }
}

impl Drop for Again {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[cfg(test)]
mod tests;
