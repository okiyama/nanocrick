// lane: proof-check
//! `card-year check` (`proof-design.md` §2, §8).

use super::args::{CheckArgs, ImageSource};
use super::check::{check_image, clean_barriers_of, io_error, kept_epochs, transitions, CheckInput, Invariant};
use super::image::{newest, Image};
use super::{rundir, CommandEnd, ProofError};
use crate::run::{check_inputs, files, run_constants, Options};
use crate::wire::RunConstants;
use crate::world::{Kind, Manifest};
use nanocrick::{NcError, SavepointHeader};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

/// The header and the slot region of an image.
pub(crate) type Bytes<'a> = (&'a SavepointHeader, &'a [u8]);

/// Everything the command judges, once its files are read and accepted as the manifest's.
pub(crate) struct Subject<'a> {
    /// From the manifest.
    pub constants: &'a RunConstants,
    /// Whether the manifest's kind is `well-formed`.
    pub well_formed: bool,
    /// The checked image.
    pub image: Bytes<'a>,
    /// The barriers of the ingress, each clean or not; `None` outside a run directory.
    pub barriers: Option<&'a BTreeMap<u64, bool>>,
    /// The egress file; `None` outside a run directory.
    pub egress: Option<&'a [u8]>,
    /// The image given by `--previous`.
    pub previous: Option<Bytes<'a>>,
    /// The other images of the run directory, in any order and of any epoch: `images/` and the other savepoint file.
    pub others: Vec<Bytes<'a>>,
}

/// The command after its reading: evaluates, prints to `out`, and lists each violation as a failed check.
// @spec NC-GYM-CARD-PROOF-180, NC-GYM-CARD-PROOF-181, NC-GYM-CARD-PROOF-182, NC-GYM-CARD-PROOF-183, NC-GYM-CARD-PROOF-185, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-189, NC-GYM-CARD-PROOF-465, NC-GYM-CARD-PROOF-466
pub(crate) fn judge(subject: &Subject<'_>, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let (header, slots) = subject.image;
    let epoch = header.epoch_id;
    if let Some((previous, _)) = subject.previous {
        if previous.epoch_id >= epoch {
            return Err(ProofError::usage(format!("--previous holds epoch {}, which is not before epoch {epoch}", previous.epoch_id)));
        }
    }
    let latest = subject.others.iter().filter(|(h, _)| h.epoch_id < epoch).max_by_key(|(h, _)| h.epoch_id).copied();
    let position = header.ingress_record_offset.wrapping_sub(1);
    let input = CheckInput {
        constants: subject.constants,
        well_formed: subject.well_formed,
        header,
        slots,
        clean: subject.barriers.and_then(|b| b.get(&position).copied()),
        egress: subject.egress,
        previous: subject.previous.or(latest).map(|(_, slots)| slots),
    };
    let mut report = check_image(&input);
    // The named image and the latest of the directory are both compared.
    if let (Some(_), Some((_, slots))) = (subject.previous, latest) {
        for violation in transitions(&input, slots) {
            if !report.violations.contains(&violation) {
                report.violations.push(violation);
            }
        }
    }

    let names = |list: &[Invariant]| list.iter().map(|i| i.name()).collect::<Vec<_>>().join(", ");
    let mut end = CommandEnd::default();
    let mut text = format!("epoch      {epoch}\nevaluated  {}\n", names(&report.evaluated));
    for (invariant, why) in &report.skipped {
        text += &format!("skipped    {}: {why}\n", invariant.name());
    }
    if let Some(barriers) = subject.barriers {
        let unclean: Vec<u64> = barriers.iter().filter(|(_, clean)| !**clean).map(|(position, _)| *position).collect();
        text += &format!("barriers   {} clean, {} not\n", barriers.len() - unclean.len(), unclean.len());
        if let (true, Some(first)) = (subject.well_formed, unclean.first()) {
            end.failed.push(format!("clean barriers of a well-formed stream: expected {}, found {}; the first that is not is record {first}", barriers.len(), barriers.len() - unclean.len()));
        }
    }
    text += &format!("violations {}\n", report.violations.len());
    end.failed.extend(report.violations.iter().map(ToString::to_string));
    print(out, &text)?;
    Ok(end)
}

fn print(out: &mut dyn Write, text: &str) -> Result<(), ProofError> {
    out.write_all(text.as_bytes()).map_err(|e| io_error(Path::new("stdout"), &e))
}

/// Refuses an image that is not the manifest's, and says aloud when one carries no run tag (PROOF-536 to PROOF-538).
fn accept(image: &Image, manifest: &Manifest, path: &Path, out: &mut dyn Write) -> Result<(), ProofError> {
    // TODO: lane proof-core brings `image::check_belongs`, `RunTag` and `UNTAGGED`:
    //     if check_belongs(image, manifest)? == RunTag::Absent { print(out, &format!("{}: {UNTAGGED}\n", path.display()))?; }
    let _ = (image, manifest, path, out);
    todo!("image::check_belongs of lane proof-core")
}

/// Reads an image the user named: 66 when it does not exist, 65 when it is not valid.
fn named(path: &Path) -> Result<Image, ProofError> {
    match Image::read(path)? {
        Some(Ok(image)) => Ok(image),
        Some(Err(why)) => Err(NcError::new("NC-E-SAVEPOINT-INVALID", format!("{}: {why}", path.display())).into()),
        None => Err(NcError::new("NC-E-INPUT-MISSING", format!("{}: no such file", path.display())).into()),
    }
}

/// Checks a run directory, or an image outside one (PROOF-182 to PROOF-189, PROOF-465, PROOF-466).
// @spec NC-GYM-CARD-PROOF-533, NC-GYM-CARD-PROOF-534, NC-GYM-CARD-PROOF-536, NC-GYM-CARD-PROOF-537, NC-GYM-CARD-PROOF-538
pub fn check(args: &CheckArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    match &args.source {
        ImageSource::Dir(dir) => check_dir(dir, args.previous.as_deref(), out),
        ImageSource::Image { image, manifest } => {
            let manifest = Manifest::read(manifest)?;
            let constants = run_constants(&manifest)?;
            let checked = named(image)?;
            accept(&checked, &manifest, image, out)?;
            let previous = read_previous(args.previous.as_deref(), &manifest, out)?;
            let subject = Subject {
                constants: &constants,
                well_formed: manifest.kind() == Kind::WellFormed,
                image: bytes(&checked),
                barriers: None,
                egress: None,
                previous: previous.as_ref().map(bytes),
                others: Vec::new(),
            };
            judge(&subject, out)
        }
    }
}

fn bytes(image: &Image) -> Bytes<'_> {
    (&image.header, &image.slots)
}

fn read_previous(path: Option<&Path>, manifest: &Manifest, out: &mut dyn Write) -> Result<Option<Image>, ProofError> {
    let Some(path) = path else { return Ok(None) };
    let image = named(path)?;
    accept(&image, manifest, path, out)?;
    Ok(Some(image))
}

/// The newest valid image of a run directory, against its ingress, its egress and its earlier images.
fn check_dir(dir: &Path, previous: Option<&Path>, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let manifest = check_inputs(dir, &Options::default())?;
    let constants = run_constants(&manifest)?;
    let pair = [files::IMAGE_A, files::IMAGE_B].map(|f| dir.join(f));
    let Some((path, checked)) = newest(dir)? else {
        let (code, why) = match pair.iter().any(|p| p.exists()) {
            true => ("NC-E-SAVEPOINT-INVALID", "no savepoint image is valid"),
            false => ("NC-E-INPUT-MISSING", "no savepoint image"),
        };
        return Err(NcError::new(code, format!("{}: {why}", dir.display())).into());
    };
    accept(&checked, &manifest, &path, out)?;
    let previous = read_previous(previous, &manifest, out)?;

    // Of the kept images only the latest earlier one matters; the other savepoint file may be torn by a kill.
    let mut others = Vec::new();
    let mut unreadable = None;
    if let Some(epoch) = kept_epochs(dir)?.into_iter().rfind(|&e| e < checked.header.epoch_id) {
        let path = rundir::image_path(dir, epoch);
        match named(&path) {
            Ok(image) if image.header.epoch_id == epoch => {
                accept(&image, &manifest, &path, out)?;
                others.push(image);
            }
            Ok(image) => unreadable = Some(format!("{}: expected epoch {epoch}, found {}", path.display(), image.header.epoch_id)),
            Err(e) if e.exit == 65 => unreadable = Some(format!("expected a valid image, found {}", e.message)),
            Err(e) => return Err(e),
        }
    }
    for other in pair.iter().filter(|p| **p != path) {
        if let Some(Ok(image)) = Image::read(other)? {
            accept(&image, &manifest, other, out)?;
            others.push(image);
        }
    }

    let barriers = clean_barriers_of(dir, &constants)?;
    let path = dir.join(files::EGRESS);
    let egress = std::fs::read(&path).map_err(|e| io_error(&path, &e))?;
    let subject = Subject {
        constants: &constants,
        well_formed: manifest.kind() == Kind::WellFormed,
        image: bytes(&checked),
        barriers: Some(&barriers),
        egress: Some(&egress),
        previous: previous.as_ref().map(bytes),
        others: others.iter().map(bytes).collect(),
    };
    let mut end = judge(&subject, out)?;
    end.failed.extend(unreadable);
    Ok(end)
}

#[cfg(test)]
mod tests;
