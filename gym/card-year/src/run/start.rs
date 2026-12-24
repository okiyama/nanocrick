// lane: run-start
//! `start`, the only way a run directory is run (`engine-design.md` §5.4, §5.5).

use super::error::{refusal, SINK_MISSING};
use super::files::{self, RECORD_BYTES};
use super::lock::resolve;
use super::outcome::{judge, read_end_facts};
use super::{assemble_witnessed, check_images, check_inputs, create_sinks, lock_dir};
use super::{Expected, Images, Options, Outcome, Seams, Wrappers};
use nanocrick::savepoint::FsStorage;
use nanocrick::{FileSink, FileSource, NcError};
use std::path::Path;

mod resume;
#[cfg(test)]
mod tests;

/// Starts or resumes the run of `dir`: lock, start checks, the caller's wrappers, `assemble`, sinks, the
/// run, the end checks (§5.4, §5.5; RUN-020 to RUN-047, RUN-063 to RUN-096, RUN-101 to RUN-133, RUN-153, RUN-154).
/// A failed end check is a verdict in the outcome, never an error.
// @spec NC-GYM-CARD-ENGINE-RUN-021, NC-GYM-CARD-ENGINE-RUN-025, NC-GYM-CARD-ENGINE-RUN-026, NC-GYM-CARD-ENGINE-RUN-028, NC-GYM-CARD-ENGINE-RUN-043, NC-GYM-CARD-ENGINE-RUN-045, NC-GYM-CARD-ENGINE-RUN-046, NC-GYM-CARD-ENGINE-RUN-047, NC-GYM-CARD-ENGINE-RUN-063, NC-GYM-CARD-ENGINE-RUN-064, NC-GYM-CARD-ENGINE-RUN-065, NC-GYM-CARD-ENGINE-RUN-068, NC-GYM-CARD-ENGINE-RUN-069, NC-GYM-CARD-ENGINE-RUN-070, NC-GYM-CARD-ENGINE-RUN-071, NC-GYM-CARD-ENGINE-RUN-072, NC-GYM-CARD-ENGINE-RUN-073, NC-GYM-CARD-ENGINE-RUN-074, NC-GYM-CARD-ENGINE-RUN-079, NC-GYM-CARD-ENGINE-RUN-092, NC-GYM-CARD-ENGINE-RUN-093, NC-GYM-CARD-ENGINE-RUN-096, NC-GYM-CARD-ENGINE-RUN-117, NC-GYM-CARD-ENGINE-RUN-118, NC-GYM-CARD-ENGINE-RUN-119, NC-GYM-CARD-ENGINE-RUN-120, NC-GYM-CARD-ENGINE-RUN-121, NC-GYM-CARD-ENGINE-RUN-122, NC-GYM-CARD-ENGINE-RUN-123, NC-GYM-CARD-ENGINE-RUN-124, NC-GYM-CARD-ENGINE-RUN-125, NC-GYM-CARD-ENGINE-RUN-126, NC-GYM-CARD-ENGINE-RUN-127, NC-GYM-CARD-ENGINE-RUN-153, NC-GYM-CARD-ENGINE-RUN-154, NC-GYM-CARD-ENGINE-RUN-144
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
    let manifest = check_inputs(dir, options)?;
    let (ingress, base) = (dir.join(files::INGRESS), dir.join(files::SAVEPOINT_BASE));
    let images = check_images(&mut FsStorage, &base, &manifest, &mut FileSource::open(&ingress)?)?;
    if images == Images::Valid {
        check_sinks(dir)?;
    }
    crate::limits::check_limits(manifest.params.slot_count(), &options.topology)?;

    let (source, observation) = resume::observe(wrappers.source(FileSource::open(&ingress)?)?);
    let seams = Seams {
        source,
        egress: wrappers.egress(FileSink::open_lazy(&dir.join(files::EGRESS))?)?,
        dlq: wrappers.dlq(FileSink::open_lazy(&dir.join(files::DLQ))?)?,
        storage: wrappers.storage(FsStorage)?,
    };
    let (pipeline, topology) = assemble_witnessed(&manifest, options, &base, seams, |settlement| wrappers.tick(settlement))?;
    // The names of the sinks are durable before a savepoint can count their records.
    create_sinks(&mut FsStorage, dir, images)?;
    let report = pipeline.run()?;

    let resume = observation.resume_point();
    let facts = read_end_facts(dir, options, expected, manifest.ingress_bytes / RECORD_BYTES)?;
    let verdict = judge(options, expected, &report, &resume, &facts);
    Ok(Outcome { report, topology, resume, verdict })
}

/// Step 8: with a valid image, both sinks must exist (RUN-112).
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
