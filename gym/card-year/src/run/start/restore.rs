// lane: fix-files
//! Step 9 of a start: what the engine's restore would refuse, refused before a wrapper is called or a file is
//! created or cut (`engine-design.md` §5.4).

use super::files::{self, RECORD_BYTES};
use super::{Images, Options, Written};
use nanocrick::{restore, FileSource, NcError, RunReport, SavepointHeader, Sink, StopReason, WireRecord};
use std::fs::File;
use std::io::ErrorKind;
use std::path::Path;

/// A sink that has a length and does nothing.
struct Length(u64);

impl Sink for Length {
    fn push(&mut self, _: &[WireRecord]) -> Result<(), NcError> {
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        Ok(self.0)
    }
    fn truncate(&mut self, _: u64) -> Result<(), NcError> {
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        Ok(self.0)
    }
}

/// The length of a sink that can be opened for writing; an absent one is empty.
fn length(path: &Path) -> Result<Length, NcError> {
    let io = |e| NcError::io(path.display(), e);
    match File::options().read(true).append(true).open(path) {
        Ok(file) => Ok(Length(file.metadata().map_err(io)?.len() / RECORD_BYTES)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Length(0)),
        Err(e) => Err(io(e)),
    }
}

/// Refuses what the restore of the engine would refuse, with its code name, exit code and message, in the order of the
/// table of §5.4. `valid` holds the headers of the valid images, each already found to belong to the run.
// @spec NC-GYM-CARD-ENGINE-RUN-073, NC-GYM-CARD-ENGINE-RUN-074, NC-GYM-CARD-ENGINE-RUN-127, NC-GYM-CARD-ENGINE-RUN-161, NC-GYM-CARD-ENGINE-RUN-162, NC-GYM-CARD-ENGINE-RUN-163, NC-GYM-CARD-ENGINE-RUN-164, NC-GYM-CARD-ENGINE-RUN-173
pub(super) fn check(dir: &Path, options: &Options, images: Images, valid: &[SavepointHeader], ingress: &mut FileSource) -> Result<(), NcError> {
    let base = dir.join(files::SAVEPOINT_BASE);
    if images == Images::Invalid {
        return Err(NcError::new("NC-E-SAVEPOINT-INVALID", format!("{}: no valid savepoint in .a or .b", base.display())));
    }
    if let [a, b] = valid {
        if a.epoch_id == b.epoch_id {
            return Err(NcError::new("NC-E-INVARIANT", format!("{}: .a and .b both hold epoch {}", base.display(), a.epoch_id)));
        }
    }
    let newest = valid.iter().max_by_key(|header| header.epoch_id);
    let restored = newest.map_or(0, |header| header.epoch_id);
    // Once an image is selected, every error of the engine carries the report of a run that did nothing.
    let selected = |e: NcError| NcError { report: Some(Box::new(nothing_done(restored))), ..e };
    restore::check_ingress(ingress, newest).map_err(selected)?;
    let (mut egress, mut dlq) = (length(&dir.join(files::EGRESS))?, length(&dir.join(files::DLQ))?);
    restore::prepare_sinks(&mut egress, &mut dlq, newest).map_err(selected)?;
    match options.stop_at_epoch.filter(|epoch| *epoch <= restored) {
        Some(epoch) => {
            let e = NcError::new("NC-E-USAGE", format!("--stop-at-epoch {epoch} is not after the restored epoch {restored}"));
            Err(NcError { after_restore: true, ..selected(e) })
        }
        None => Ok(()),
    }
}

fn nothing_done(last_epoch: u64) -> RunReport {
    RunReport { records_in: 0, records_out: 0, records_dlq: 0, records_dropped: 0, records_control: 0, epochs_committed: 0, last_epoch, stop: StopReason::Error }
}

/// What the sinks hold by the engine's count (§5.5): the offsets of the image it resumed from, `None` when no header
/// read at the start has that epoch, and the records of this run (RUN-165, RUN-166).
// @spec NC-GYM-CARD-ENGINE-RUN-165
pub(super) fn written(valid: &[SavepointHeader], resumed: Option<u64>, report: &RunReport) -> Option<Written> {
    let (egress, dead_letters) = match resumed {
        None => (0, 0),
        Some(epoch) => valid.iter().find(|h| h.epoch_id == epoch).map(|h| (h.egress_record_offset, h.dlq_record_offset))?,
    };
    Some(Written { egress: egress.wrapping_add(report.records_out), dead_letters: dead_letters.wrapping_add(report.records_dlq) })
}
