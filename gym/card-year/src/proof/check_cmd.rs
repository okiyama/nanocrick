// lane: proof-check
//! `card-year check` (`proof-design.md` §2, §8).

use super::report_cmd::manifest_file;
use super::args::{CheckArgs, ImageSource};
use super::check::{at_version, check_image, io_error, kept_epochs, stream_notes_of, transitions, Barrier, CheckInput, Invariant, StreamNotes, NOT_FOLLOWED};
use super::image::{check_belongs, choose, Choice, Image, RunTag, Standing, Wanted, UNTAGGED};
use super::epochs::version_that_committed;
use super::rundir::EPOCHS;
use super::{rundir, CommandEnd, ProofError};
use crate::run::{check_inputs, files, run_constants, Options};
use crate::wire::RunConstants;
use crate::world::{Kind, Manifest};
use nanocrick::{NcError, SavepointHeader};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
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
    pub barriers: Option<&'a BTreeMap<u64, Barrier>>,
    /// The notes of the ingress; `None` outside a run directory.
    pub notes: Option<&'a StreamNotes>,
    /// The egress file; `None` outside a run directory.
    pub egress: Option<&'a [u8]>,
    /// The image given by `--previous`.
    pub previous: Option<Bytes<'a>>,
    /// The other images of the run directory, in any order and of any epoch: `images/` and the other savepoint file.
    pub others: Vec<Bytes<'a>>,
}

/// The command after its reading: evaluates, prints to `out`, and lists each violation as a failed check.
// @spec NC-GYM-CARD-PROOF-180, NC-GYM-CARD-PROOF-181, NC-GYM-CARD-PROOF-182, NC-GYM-CARD-PROOF-183, NC-GYM-CARD-PROOF-185, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-189, NC-GYM-CARD-PROOF-465, NC-GYM-CARD-PROOF-466, NC-GYM-CARD-PROOF-723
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
    let own = subject.barriers.map(|b| b.get(&position).filter(|barrier| barrier.epoch_id == epoch));
    let input = CheckInput {
        constants: subject.constants,
        well_formed: subject.well_formed,
        header,
        slots,
        clean: own.flatten().map(|barrier| barrier.clean),
        egress: subject.egress,
        previous: subject.previous.or(latest).map(|(_, slots)| slots),
        notes: subject.notes,
    };
    let mut report = check_image(&input);
    // The named image and the latest of the directory are both compared.
    if let (Some(_), Some((_, slots))) = (subject.previous, latest) {
        let seen: BTreeSet<String> = report.violations.iter().map(ToString::to_string).collect();
        report.violations.extend(transitions(&input, slots).into_iter().filter(|violation| !seen.contains(&violation.to_string())));
    }

    let names = |list: &[Invariant]| match list {
        [] => "none".into(),
        _ => list.iter().map(|i| i.name()).collect::<Vec<_>>().join(", "),
    };
    let mut end = CommandEnd::default();
    if report.evaluated.is_empty() {
        end.unavailable.push(format!("no invariant was evaluated; {NOT_FOLLOWED}"));
    }
    let mut text = format!("epoch      {epoch}\nevaluated  {}\n", names(&report.evaluated));
    for (invariant, why) in &report.skipped {
        text += &format!("skipped    {}: {why}\n", invariant.name());
    }
    if let Some(barriers) = subject.barriers {
        let unclean: Vec<u64> = barriers.iter().filter(|(_, barrier)| !barrier.clean).map(|(position, _)| *position).collect();
        text += &format!("barriers   {} clean, {} not\n", barriers.len() - unclean.len(), unclean.len());
        if let (true, Some(first)) = (subject.well_formed, unclean.first()) {
            end.failed.push(format!("clean barriers of a well-formed stream: expected {}, found {}; the first that is not is record {first}", barriers.len(), barriers.len() - unclean.len()));
        }
    }
    if own == Some(None) {
        end.failed.push(format!("barrier of the image: it gives offset {} and epoch {epoch}, and no accepted CHECKPOINT of the ingress has both", header.ingress_record_offset));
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
    if check_belongs(image, manifest)? == RunTag::Absent {
        print(out, &format!("{}: {UNTAGGED}\n", path.display()))?;
    }
    Ok(())
}

/// Reads an image the user named: 66 when it does not exist, 65 when it is not valid.
fn named(path: &Path, manifest: &Manifest) -> Result<Image, ProofError> {
    match Image::read_for(path, Some(manifest))? {
        Some(Ok(image)) => Ok(image),
        Some(Err(why)) => Err(NcError::new("NC-E-SAVEPOINT-INVALID", format!("{}: {why}", path.display())).into()),
        None => Err(NcError::new("NC-E-INPUT-MISSING", format!("{}: no such file", path.display())).into()),
    }
}

/// Checks a run directory, or an image outside one (PROOF-182 to PROOF-189, PROOF-465, PROOF-466).
// @spec NC-GYM-CARD-PROOF-533, NC-GYM-CARD-PROOF-534, NC-GYM-CARD-PROOF-536, NC-GYM-CARD-PROOF-537, NC-GYM-CARD-PROOF-538
pub fn check(args: &CheckArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    match &args.source {
        ImageSource::Dir(dir) => check_dir(dir, args.epoch, args.previous.as_deref(), out),
        ImageSource::Image { image, manifest } => {
            let manifest = manifest_file(manifest)?;
            let constants = run_constants(&manifest)?;
            let checked = named(image, &manifest)?;
            accept(&checked, &manifest, image, out)?;
            let previous = read_previous(args.previous.as_deref(), &manifest, out)?;
            let subject = Subject {
                constants: &constants,
                well_formed: manifest.kind() == Kind::WellFormed,
                image: bytes(&checked),
                barriers: None,
                notes: None,
                egress: None,
                previous: previous.as_ref().map(bytes),
                others: Vec::new(),
            };
            let end = judge(&subject, out)?;
            print(out, &format!("judged     the state at epoch {}, one image alone; the outputs of its run are for compare to judge\n", checked.header.epoch_id))?;
            Ok(end)
        }
    }
}

fn bytes(image: &Image) -> Bytes<'_> {
    (&image.header, &image.slots)
}

fn read_previous(path: Option<&Path>, manifest: &Manifest, out: &mut dyn Write) -> Result<Option<Image>, ProofError> {
    let Some(path) = path else { return Ok(None) };
    let image = named(path, manifest)?;
    accept(&image, manifest, path, out)?;
    Ok(Some(image))
}

/// The complete records of an output file, links followed: 66 when it does not exist, 74 when it is no regular file.
// @spec NC-GYM-CARD-PROOF-1014
fn records_in(path: &Path) -> Result<u64, ProofError> {
    // Looked at before it is opened: the open of a pipe would wait for a writer.
    let found = std::fs::metadata(path).map_err(|e| io_error(path, &e))?;
    if !found.is_file() {
        return Err(io_error(path, &std::io::Error::other("not a regular file")));
    }
    Ok(found.len() / RECORD)
}

/// Bytes of an egress record and of a dead letter.
const RECORD: u64 = 128;

/// The egress records an image counts, as far as the file has them. What follows them is a tail the run would cut.
fn counted_egress(path: &Path, records: u64) -> Result<Vec<u8>, ProofError> {
    let mut bytes = Vec::new();
    let file = std::fs::File::open(path).map_err(|e| io_error(path, &e))?;
    file.take(records.saturating_mul(RECORD)).read_to_end(&mut bytes).map_err(|e| io_error(path, &e))?;
    Ok(bytes)
}

/// The last recorded state of a run directory, or the epoch asked for, against its ingress, its egress and its earlier images.
/// A savepoint file that is no valid image is named, and an image older than the last recorded epoch is no pass. The image is
/// judged by the rules version of the life that committed it.
// @spec NC-GYM-CARD-PROOF-720, NC-GYM-CARD-PROOF-721, NC-GYM-CARD-PROOF-722, NC-GYM-CARD-PROOF-1011, NC-GYM-CARD-PROOF-1012, NC-GYM-CARD-PROOF-1013, NC-GYM-CARD-PROOF-1015, NC-GYM-CARD-PROOF-1154, NC-GYM-CARD-PROOF-1156, NC-GYM-CARD-PROOF-1157, NC-GYM-CARD-PROOF-1277, NC-GYM-CARD-PROOF-685
fn check_dir(dir: &Path, epoch: Option<u64>, previous: Option<&Path>, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let manifest = check_inputs(dir, &Options::default())?;
    let constants = run_constants(&manifest)?;
    let Choice { damaged, chosen } = choose(dir, &Wanted { epoch, manifest: Some(&manifest), older: true, by_name: "`--epoch`" })?;
    for (path, why) in &damaged {
        print(out, &format!("invalid    {}: {why}\n", path.display()))?;
    }
    let (path, checked, standing) = chosen?.into_image();
    let pair = [files::IMAGE_A, files::IMAGE_B].map(|f| dir.join(f));
    accept(&checked, &manifest, &path, out)?;
    let previous = read_previous(previous, &manifest, out)?;

    // Of the kept images only the latest earlier one matters; the other savepoint file may be torn by a kill.
    let mut others = Vec::new();
    let mut unreadable = None;
    if let Some(epoch) = kept_epochs(dir)?.into_iter().rfind(|&e| e < checked.header.epoch_id) {
        let path = rundir::image_path(dir, epoch);
        match named(&path, &manifest) {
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
        if let Some(Ok(image)) = Image::read_for(other, Some(&manifest))? {
            accept(&image, &manifest, other, out)?;
            others.push(image);
        }
    }

    let counted = [(files::EGRESS, checked.header.egress_record_offset), (files::DLQ, checked.header.dlq_record_offset)];
    let mut short = Vec::new();
    for (name, required) in counted {
        let found = records_in(&dir.join(name))?;
        if found < required {
            short.push(format!("records of {name}: required {required} records, which the image counts, found {found}"));
        }
    }
    let egress = counted_egress(&dir.join(files::EGRESS), checked.header.egress_record_offset)?;
    let notes = stream_notes_of(dir, &constants)?;
    let version = match version_that_committed(dir, &checked.header, &manifest) {
        Ok(Some(version)) => version,
        // An epoch asked for by its id is judged whatever is recorded of it.
        Err(e) if epoch.is_none() => return Err(e),
        _ => {
            let version = manifest.rules_version();
            print(out, &format!("version    {version}, that of the manifest: {EPOCHS} does not say which version committed the epoch\n"))?;
            version
        }
    };
    let constants = at_version(&constants, version)?;
    let subject = Subject {
        constants: &constants,
        well_formed: manifest.kind() == Kind::WellFormed,
        image: bytes(&checked),
        barriers: Some(&notes.barriers),
        notes: Some(&notes),
        egress: Some(&egress),
        previous: previous.as_ref().map(bytes),
        others: others.iter().map(bytes).collect(),
    };
    let mut end = judge(&subject, out)?;
    end.failed.extend(short);
    end.failed.extend(unreadable);
    let epoch = checked.header.epoch_id;
    let which = match standing {
        Standing::Last => format!("the last that {EPOCHS} records"),
        Standing::Asked => "as asked".into(),
        Standing::Older(recorded) => {
            end.failed.push(format!("newest valid savepoint: {EPOCHS} records epoch {recorded}, and the image judged is of epoch {epoch}"));
            format!("not the last that {EPOCHS} records")
        }
    };
    print(out, &format!("judged     the state at epoch {epoch}, {which}; the contents of {} and {} are for compare to judge\n", files::EGRESS, files::DLQ))?;
    Ok(end)
}

#[cfg(test)]
mod tests;
