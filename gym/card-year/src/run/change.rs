// lane: run-start
//! A year that changes its rules: when a process may apply the version before that of the manifest
//! (`engine-design.md` §5.7).

use super::error::{refusal, VERSION};
use super::files::{self, RECORD_BYTES};
use super::Options;
use crate::wire::RecordKind;
use nanocrick::abi::{bytemuck, status};
use nanocrick::validate::{is_control, validate, ValidationCtx};
use nanocrick::{NcError, WireRecord};
use std::io::{Read, Seek};

/// The version whose rules a process may apply to a stream of [`AFTER`].
pub(crate) const BEFORE: u32 = 4;
/// The version a stream names that may begin under [`BEFORE`].
pub(crate) const AFTER: u32 = 5;

/// Judges control records as the host does, in ingress order.
#[derive(Default)]
pub(crate) struct Host {
    /// The last epoch id among the CHECKPOINTs accepted, or the epoch restored.
    pub(crate) accepted: u64,
    /// An END_OF_STREAM was accepted; the host looks at nothing after it.
    ended: bool,
}

impl Host {
    /// The status of a control record that the host accepts; `None` for every other record.
    pub(crate) fn accept(&mut self, record: &WireRecord) -> Option<u8> {
        // The layout and the slot count matter for data records only.
        let context = ValidationCtx { layout_id: 0, slot_count: 0, last_committed_epoch: self.accepted };
        if self.ended || !is_control(record.status_flag) || validate(record, &context).is_err() {
            return None;
        }
        match record.status_flag {
            status::CHECKPOINT => self.accepted = record.sequence_id,
            status::END_OF_STREAM => self.ended = true,
            _ => {}
        }
        Some(record.status_flag)
    }
}

/// Whether the options ask for [`BEFORE`] on a stream whose manifest names [`AFTER`]. In every other run nothing of this
/// module acts, whatever `unchecked_change` says.
pub(super) fn applies_the_version_before(manifest_version: u32, options: &Options) -> bool {
    manifest_version == AFTER && options.apply_version == Some(BEFORE)
}

/// The version whose rules a process applies to a stream that names this one: that version itself, or [`BEFORE`] where the
/// options ask for it and the stream names [`AFTER`].
// @spec NC-GYM-CARD-ENGINE-RUN-216, NC-GYM-CARD-ENGINE-RUN-227, NC-GYM-CARD-RULES-SWITCH-037, NC-GYM-CARD-RULES-SWITCH-039
pub(crate) fn applied_version(manifest_version: u32, options: &Options) -> Result<u32, NcError> {
    match options.apply_version {
        Some(asked) if asked != manifest_version && !applies_the_version_before(manifest_version, options) => {
            let why = format!("rules version {asked} is not applied to a stream of rules version {manifest_version}; a process applies the version of its stream, or {BEFORE} to a stream of {AFTER}");
            Err(refusal(VERSION, why))
        }
        asked => Ok(asked.unwrap_or(manifest_version)),
    }
}

/// The refusal of step 4 that needs no stream: the version before is applied up to a barrier.
// @spec NC-GYM-CARD-ENGINE-RUN-217, NC-GYM-CARD-ENGINE-RUN-220, NC-GYM-CARD-RULES-SWITCH-009, NC-GYM-CARD-RULES-SWITCH-043
pub(super) fn check_stop_is_given(manifest_version: u32, options: &Options) -> Result<(), NcError> {
    if applies_the_version_before(manifest_version, options) && options.stop_at_epoch.is_none() && !options.unchecked_change {
        return Err(refusal(VERSION, format!("rules version {BEFORE} is applied to a stream of rules version {AFTER} up to a barrier, and no epoch to stop at is given")));
    }
    Ok(())
}

/// The refusals of step 6: the stop is a barrier of the run, and no `LIMIT_SET` stands before it. Reads the stream from
/// its beginning up to the barrier.
// @spec NC-GYM-CARD-ENGINE-RUN-218, NC-GYM-CARD-ENGINE-RUN-219, NC-GYM-CARD-ENGINE-RUN-220, NC-GYM-CARD-RULES-SWITCH-010, NC-GYM-CARD-RULES-SWITCH-011
pub(super) fn check_stream_allows<R: Read + Seek>(ingress: &mut R, manifest_version: u32, options: &Options) -> Result<(), NcError> {
    let Some(stop) = options.stop_at_epoch.filter(|_| applies_the_version_before(manifest_version, options)) else { return Ok(()) };
    let io = |e| NcError::io(files::INGRESS, e);
    let refuse = |why: String| Err(refusal(VERSION, format!("{}: {why}", files::INGRESS)));
    ingress.rewind().map_err(io)?;
    let mut bytes = vec![0; RECORD_BYTES as usize * 2_048];
    let (mut host, mut position, mut first_limit) = (Host::default(), 0u64, None);
    loop {
        let read = fill(ingress, &mut bytes).map_err(io)?;
        for record in bytes[..read].chunks_exact(RECORD_BYTES as usize) {
            let record: WireRecord = bytemuck::pod_read_unaligned(record);
            // By its two bytes alone: also a limit that a check of the host or of the application fails counts.
            if record.status_flag == status::NORMAL && record.category_code == RecordKind::LimitSet.code() {
                first_limit = first_limit.or(Some(position));
            }
            if host.accept(&record) == Some(status::CHECKPOINT) && record.sequence_id == stop {
                return match first_limit.filter(|_| !options.unchecked_change) {
                    Some(limit) => refuse(format!("record {limit} sets a request limit, which rules version {BEFORE} does not know, and stands before the CHECKPOINT of epoch {stop}")),
                    None => Ok(()),
                };
            }
            position = position.wrapping_add(1);
        }
        if read < bytes.len() {
            return refuse(format!("epoch {stop} is that of no CHECKPOINT the run accepts"));
        }
    }
}

/// Reads until the buffer is full or the file ends.
fn fill<R: Read>(from: &mut R, buffer: &mut [u8]) -> std::io::Result<usize> {
    let mut filled = 0;
    while filled < buffer.len() {
        match from.read(&mut buffer[filled..]) {
            Ok(0) => break,
            Ok(n) => filled = filled.wrapping_add(n),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(filled)
}
