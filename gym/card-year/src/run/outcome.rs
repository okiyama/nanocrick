// lane: run-start
//! What `start` returns for a run the engine finished (`engine-design.md` §5.1, §5.5).

use super::files::{self, RECORD_BYTES};
use super::{Expected, Options, Topology};
use nanocrick::savepoint::validate_bytes;
use nanocrick::{NcError, RunReport, StopReason};
use std::io::ErrorKind;
use std::path::Path;

#[cfg(test)]
mod tests;

/// The engine's report, where the run began, and the verdict of the end checks (§5.5; RUN-079, RUN-092).
#[derive(Clone, Debug)]
pub struct Outcome {
    /// The engine's report, unchanged.
    pub report: RunReport,
    /// The topology the engine's builder was given; `None` stands for its default.
    pub topology: Topology,
    /// Where the run began, as the engine used it.
    pub resume: ResumePoint,
    /// What the sinks hold by the engine's count.
    pub written: Written,
    /// The end checks.
    pub verdict: Verdict,
}

/// The records each sink holds by the engine's count: those committed at the resume point and those of this run
/// (§5.5; RUN-165).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Written {
    /// Records in `egress.bin`.
    pub egress: u64,
    /// Records in `dlq.bin`.
    pub dead_letters: u64,
}

/// The epoch a run starts from and the first record it processes; all zero and `false` for a fresh start
/// (§5.4; RUN-075 to RUN-078, RUN-128).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResumePoint {
    /// Whether the engine restored an image.
    pub resumed: bool,
    /// The epoch of that image.
    pub epoch: u64,
    /// The index of the first record processed.
    pub first_record: u64,
}

/// The result of the end checks (§5.5; RUN-080 to RUN-092, RUN-130, RUN-131).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Every check made held.
    Pass,
    /// Never empty; one entry for each failed check, in the order of `EndCheck`.
    Fail(Vec<FailedCheck>),
}

/// One failed end check (RUN-091).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FailedCheck {
    /// Which check.
    pub check: EndCheck,
    /// The value required.
    pub required: EndValue,
    /// The value found.
    pub found: EndValue,
}

/// The end checks of §5.5, in the order a verdict lists them (RUN-130).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndCheck {
    /// The run stopped where it had to.
    Stop,
    /// First record plus `records_in` is the length of the ingress.
    RecordsRead,
    /// The newest valid image covers everything before the final END_OF_STREAM.
    LastCommit,
    /// `Expected::last_epoch`.
    LastEpoch,
    /// `Expected::egress_records`.
    EgressRecords,
    /// `Expected::dead_letters`.
    DeadLetters,
}

/// A value required or found by an end check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndValue {
    /// A count, an offset or an epoch.
    Number(u64),
    /// Why the run stopped.
    Stop(StopReason),
    /// `LastCommit` found no valid image (RUN-083).
    NoImage,
}

/// What the end checks compare the run with. A field that no check of the run needs is left at its
/// default and its file is not read (§5.5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct EndFacts {
    /// Records in `ingress.bin`.
    pub ingress_records: u64,
    /// `ingress_record_offset` of the valid image with the greatest epoch; `None` without a valid image.
    pub last_commit: Option<u64>,
    /// Records in `egress.bin`.
    pub egress_records: u64,
    /// Records in `dlq.bin`.
    pub dead_letters: u64,
}

/// Reads the plain files of the run directory that the end checks need (§5.5; RUN-132, RUN-133, RUN-142).
/// `ingress_records` is known from the start checks.
// @spec NC-GYM-CARD-ENGINE-RUN-132, NC-GYM-CARD-ENGINE-RUN-133, NC-GYM-CARD-ENGINE-RUN-142
pub(super) fn read_end_facts(dir: &Path, options: &Options, expected: &Expected, ingress_records: u64) -> Result<EndFacts, NcError> {
    let mut facts = EndFacts { ingress_records, ..EndFacts::default() };
    if options.stop_at_epoch.is_none() {
        facts.last_commit = last_commit(dir)?;
    }
    if expected.egress_records.is_some() {
        facts.egress_records = records_in(&dir.join(files::EGRESS))?;
    }
    if expected.dead_letters.is_some() {
        facts.dead_letters = records_in(&dir.join(files::DLQ))?;
    }
    Ok(facts)
}

/// `ingress_record_offset` of the valid image with the greatest epoch.
fn last_commit(dir: &Path) -> Result<Option<u64>, NcError> {
    let mut newest = None;
    for image in [files::IMAGE_A, files::IMAGE_B] {
        let path = dir.join(image);
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(NcError::io(path.display(), e)),
        };
        if let Ok(header) = validate_bytes(&bytes) {
            newest = newest.max(Some((header.epoch_id, header.ingress_record_offset)));
        }
    }
    Ok(newest.map(|(_, offset)| offset))
}

/// The number of whole records in a sink file.
fn records_in(path: &Path) -> Result<u64, NcError> {
    let meta = std::fs::metadata(path).map_err(|e| NcError::io(path.display(), e))?;
    Ok(meta.len() / RECORD_BYTES)
}

/// The verdict of the end checks, from values alone (§5.5; RUN-080 to RUN-091, RUN-130, RUN-131).
// @spec NC-GYM-CARD-ENGINE-RUN-080, NC-GYM-CARD-ENGINE-RUN-081, NC-GYM-CARD-ENGINE-RUN-082, NC-GYM-CARD-ENGINE-RUN-083, NC-GYM-CARD-ENGINE-RUN-084, NC-GYM-CARD-ENGINE-RUN-085, NC-GYM-CARD-ENGINE-RUN-086, NC-GYM-CARD-ENGINE-RUN-087, NC-GYM-CARD-ENGINE-RUN-088, NC-GYM-CARD-ENGINE-RUN-089, NC-GYM-CARD-ENGINE-RUN-090, NC-GYM-CARD-ENGINE-RUN-091, NC-GYM-CARD-ENGINE-RUN-130, NC-GYM-CARD-ENGINE-RUN-131
pub(super) fn judge(options: &Options, expected: &Expected, report: &RunReport, resume: &ResumePoint, facts: &EndFacts) -> Verdict {
    use EndValue::{NoImage, Number};
    let mut failed = Vec::new();
    let mut require = |check, holds: bool, required, found| {
        if !holds {
            failed.push(FailedCheck { check, required, found });
        }
    };
    if let Some(epoch) = options.stop_at_epoch {
        let holds = matches!(report.stop, StopReason::StopAtEpoch(at) if at >= epoch);
        require(EndCheck::Stop, holds, EndValue::Stop(StopReason::StopAtEpoch(epoch)), EndValue::Stop(report.stop));
    } else {
        let stop = StopReason::EndOfStream;
        require(EndCheck::Stop, report.stop == stop, EndValue::Stop(stop), EndValue::Stop(report.stop));
        let read = resume.first_record.saturating_add(report.records_in);
        require(EndCheck::RecordsRead, read == facts.ingress_records, Number(facts.ingress_records), Number(read));
        let covered = facts.ingress_records.saturating_sub(1);
        require(EndCheck::LastCommit, facts.last_commit == Some(covered), Number(covered), facts.last_commit.map_or(NoImage, Number));
    }
    let expectations = [
        (EndCheck::LastEpoch, expected.last_epoch, report.last_epoch),
        (EndCheck::EgressRecords, expected.egress_records, facts.egress_records),
        (EndCheck::DeadLetters, expected.dead_letters, facts.dead_letters),
    ];
    for (check, required, found) in expectations {
        if let Some(required) = required {
            require(check, required == found, Number(required), Number(found));
        }
    }
    if failed.is_empty() {
        Verdict::Pass
    } else {
        Verdict::Fail(failed)
    }
}
