// lane: run-start
//! `start`, the only way a run directory is run (`engine-design.md` §5.4, §5.5).

use super::error::{refusal, CHANGED, SINK_MISSING};
use super::files::{self, RECORD_BYTES};
use super::images::read_images;
use super::lock::resolve;
use super::outcome::{judge, read_end_facts};
use super::{assemble_witnessed, check_inputs, create_sinks, kind, lock_dir};
use super::{Expected, Images, Options, Outcome, Seams, Wrappers, Written};
use length::Compared;
use nanocrick::savepoint::FsStorage;
use crate::world::Manifest;
use nanocrick::{FileSink, FileSource, NcError, SavepointHeader};
use std::path::Path;

mod length;
mod restore;
mod resume;
#[cfg(test)]
mod tests;

/// The files a run writes, `lock` aside (§5.4, step 7).
const WRITTEN: [&str; 6] = [files::IMAGE_A, files::IMAGE_B, files::IMAGE_A_TMP, files::IMAGE_B_TMP, files::EGRESS, files::DLQ];

/// Starts or resumes the run of `dir`: lock, start checks, the caller's wrappers, `assemble`, sinks, the
/// run, the end checks (§5.4, §5.5; RUN-020 to RUN-047, RUN-063 to RUN-096, RUN-101 to RUN-133, RUN-153, RUN-154).
/// A failed end check is a verdict in the outcome, never an error.
// @spec NC-GYM-CARD-ENGINE-RUN-021, NC-GYM-CARD-ENGINE-RUN-025, NC-GYM-CARD-ENGINE-RUN-026, NC-GYM-CARD-ENGINE-RUN-028, NC-GYM-CARD-ENGINE-RUN-043, NC-GYM-CARD-ENGINE-RUN-045, NC-GYM-CARD-ENGINE-RUN-046, NC-GYM-CARD-ENGINE-RUN-047, NC-GYM-CARD-ENGINE-RUN-063, NC-GYM-CARD-ENGINE-RUN-064, NC-GYM-CARD-ENGINE-RUN-065, NC-GYM-CARD-ENGINE-RUN-068, NC-GYM-CARD-ENGINE-RUN-069, NC-GYM-CARD-ENGINE-RUN-070, NC-GYM-CARD-ENGINE-RUN-071, NC-GYM-CARD-ENGINE-RUN-072, NC-GYM-CARD-ENGINE-RUN-073, NC-GYM-CARD-ENGINE-RUN-074, NC-GYM-CARD-ENGINE-RUN-079, NC-GYM-CARD-ENGINE-RUN-092, NC-GYM-CARD-ENGINE-RUN-093, NC-GYM-CARD-ENGINE-RUN-096, NC-GYM-CARD-ENGINE-RUN-117, NC-GYM-CARD-ENGINE-RUN-118, NC-GYM-CARD-ENGINE-RUN-119, NC-GYM-CARD-ENGINE-RUN-120, NC-GYM-CARD-ENGINE-RUN-121, NC-GYM-CARD-ENGINE-RUN-122, NC-GYM-CARD-ENGINE-RUN-123, NC-GYM-CARD-ENGINE-RUN-124, NC-GYM-CARD-ENGINE-RUN-125, NC-GYM-CARD-ENGINE-RUN-126, NC-GYM-CARD-ENGINE-RUN-127, NC-GYM-CARD-ENGINE-RUN-153, NC-GYM-CARD-ENGINE-RUN-154, NC-GYM-CARD-ENGINE-RUN-144, NC-GYM-CARD-ENGINE-RUN-160, NC-GYM-CARD-ENGINE-RUN-166, NC-GYM-CARD-ENGINE-RUN-175, NC-GYM-CARD-ENGINE-RUN-176, NC-GYM-CARD-ENGINE-RUN-210, NC-GYM-CARD-ENGINE-RUN-224
pub fn start<W: Wrappers>(
    dir: &Path,
    options: &Options,
    expected: &Expected,
    wrappers: &mut W,
) -> Result<Outcome, NcError> {
    // The only path used from here on: a link turned later leads nowhere else.
    let dir = resolve(dir)?;
    let dir = dir.as_path();
    // Held to the end of this function, the end checks included.
    let _lock = lock_dir(dir)?;

    // Every start check, before a wrapper is called or a file is changed.
    let Found { manifest, mut stream, images, valid } = look(dir, options)?;
    let (ingress, base) = (dir.join(files::INGRESS), dir.join(files::SAVEPOINT_BASE));
    restore::check(dir, options, images, &valid, &mut stream)?;
    crate::limits::check_limits(manifest.params.slot_count(), &options.topology)?;

    let (source, observation) = resume::observe(wrappers.source(FileSource::open(&ingress)?)?);
    let seams = Seams {
        source,
        egress: Compared::new(wrappers.egress(FileSink::open_lazy(&dir.join(files::EGRESS))?)?, dir.join(files::EGRESS)),
        dlq: Compared::new(wrappers.dlq(FileSink::open_lazy(&dir.join(files::DLQ))?)?, dir.join(files::DLQ)),
        storage: wrappers.storage(FsStorage)?,
    };
    let (pipeline, topology) = assemble_witnessed(&manifest, options, &base, seams, |settlement| wrappers.tick(settlement))?;
    // The names of the sinks are durable before a savepoint can count their records.
    create_sinks(&mut FsStorage, dir, images)?;
    let report = pipeline.run()?;

    let resume = observation.resume_point();
    let written = restore::written(&valid, resume.resumed.then_some(resume.epoch), &report)
        .ok_or_else(|| refusal(CHANGED, format!("{}: the run resumed from epoch {}, which no image held when the start checked them", base.display(), resume.epoch)))?;
    let facts = read_end_facts(dir, options, expected, manifest.ingress_bytes / RECORD_BYTES)?;
    let verdict = judge(options, expected, &report, &resume, &facts);
    Ok(Outcome { report, topology, resume, written, verdict })
}

/// Whether the run in `dir` has committed `Options::stop_at_epoch` and nothing after it (§5.7): steps 1 to 8 of §5.4 with
/// their errors, and nothing else. A process that is told to end at a barrier can be killed after the commit there; `start`
/// refuses the same request made again, so who offers such stops asks here first.
// @spec NC-GYM-CARD-ENGINE-RUN-222, NC-GYM-CARD-ENGINE-RUN-223
pub fn stands_at_stop(dir: &Path, options: &Options) -> Result<bool, NcError> {
    let dir = resolve(dir)?;
    let _lock = lock_dir(&dir)?;
    let newest = look(&dir, options)?.valid.iter().map(|header| header.epoch_id).max();
    Ok(newest.is_some() && newest == options.stop_at_epoch)
}

/// What steps 2 to 8 of §5.4 found.
struct Found {
    manifest: Manifest,
    stream: FileSource,
    images: Images,
    /// The headers of the valid images.
    valid: Vec<SavepointHeader>,
}

/// Steps 2 to 8 of §5.4, in a resolved directory whose lock is held.
fn look(dir: &Path, options: &Options) -> Result<Found, NcError> {
    let manifest = check_inputs(dir, options)?;
    for file in WRITTEN {
        kind::plain(&dir.join(file))?;
    }
    let mut stream = FileSource::open(&dir.join(files::INGRESS))?;
    let (images, valid) = read_images(&mut FsStorage, &dir.join(files::SAVEPOINT_BASE), &manifest, &mut stream)?;
    if images == Images::Valid {
        check_sinks(dir)?;
    }
    Ok(Found { manifest, stream, images, valid })
}

/// Step 8: with a valid image, both sinks must exist (RUN-112). Their kind has been judged by then.
// @spec NC-GYM-CARD-ENGINE-RUN-112
fn check_sinks(dir: &Path) -> Result<(), NcError> {
    for sink in [files::EGRESS, files::DLQ] {
        let path = dir.join(sink);
        // Follows links, so a dangling one is missing; `FsStorage::exists` would call it present.
        if !path.try_exists().map_err(|e| NcError::io(path.display(), e))? {
            return Err(refusal(SINK_MISSING, format!("{}: the file is gone and a savepoint counts its records", path.display())));
        }
    }
    Ok(())
}
