//! Restore of the ingress cursor and the sinks (state-design §6 steps 2, 8, 9).
use crate::validate::{control_fields_zero, crc_ok};
use crate::NcError;
use nc_abi::{bytemuck, status, SavepointHeader, WireRecord};
use std::fs::OpenOptions;
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::path::Path;

/// True when `rec` is the committed barrier of `epoch_id` (state-design §6 step 8): CRC
/// (when present), CHECKPOINT status, zero control fields and `sequence_id == epoch_id`.
/// No `BARRIER_REGRESSION` or reserved-byte check is applied.
pub(crate) fn is_committed_barrier(rec: &WireRecord, epoch_id: u64) -> bool {
    crc_ok(rec) && rec.status_flag == status::CHECKPOINT && control_fields_zero(rec) && rec.sequence_id == epoch_id
}

pub(crate) fn input_mismatch(detail: impl Into<String>) -> NcError {
    NcError::new("NC-E-INPUT-MISMATCH", detail)
}

/// Verifies the barrier before the cursor and returns the absolute `ingress_index`
/// to resume at. A `None` header is a fresh start and returns 0.
// @spec NC-LIB-STATE-036, NC-LIB-STATE-039
pub fn check_ingress(ingress: &Path, restored: Option<&SavepointHeader>) -> Result<u64, NcError> {
    let Some(h) = restored else { return Ok(0) };
    let mut f = std::fs::File::open(ingress).map_err(|e| match e.kind() {
        ErrorKind::NotFound => NcError::new("NC-E-INPUT-MISSING", format!("{}: {e}", ingress.display())),
        _ => NcError::io(ingress.display(), e),
    })?;
    let len = f.metadata().map_err(|e| NcError::io(ingress.display(), e))?.len();
    let off = h.ingress_record_offset;
    if off.checked_mul(128).is_none_or(|need| len < need) {
        return Err(input_mismatch(format!("{}: {len} bytes, savepoint cursor is record {off}", ingress.display())));
    }
    if h.epoch_id > 0 {
        if off == 0 {
            return Err(input_mismatch("savepoint with epoch > 0 has ingress_record_offset 0"));
        }
        let mut b = [0u8; 128];
        f.seek(SeekFrom::Start((off - 1) * 128)).and_then(|_| f.read_exact(&mut b)).map_err(|e| NcError::io(ingress.display(), e))?;
        let rec: WireRecord = bytemuck::pod_read_unaligned(&b);
        if !is_committed_barrier(&rec, h.epoch_id) {
            return Err(input_mismatch(format!("{}: record {} is not the CHECKPOINT of epoch {}", ingress.display(), off - 1, h.epoch_id)));
        }
    }
    Ok(off)
}

fn parent_exists(p: &Path) -> bool {
    match p.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.is_dir(),
        _ => true,
    }
}

/// Prepares egress and DLQ sinks: created and truncated to 0 on a fresh start
/// (`None`), or checked and truncated to the committed offsets on restore.
// @spec NC-LIB-STATE-030, NC-LIB-STATE-037, NC-LIB-STATE-044
pub fn prepare_sinks(egress: &Path, dlq: &Path, restored: Option<&SavepointHeader>) -> Result<(), NcError> {
    for p in [egress, dlq] {
        if !parent_exists(p) {
            return Err(NcError::new("NC-E-IO", format!("{}: parent directory does not exist", p.display())));
        }
    }
    let offsets = restored.map_or([0, 0], |h| [h.egress_record_offset, h.dlq_record_offset]);
    // Check both sinks before truncating either.
    for (p, off) in [egress, dlq].into_iter().zip(offsets) {
        let len = match std::fs::metadata(p) {
            Ok(m) => m.len(),
            Err(e) if e.kind() == ErrorKind::NotFound => 0,
            Err(e) => return Err(NcError::io(p.display(), e)),
        };
        if off.checked_mul(128).is_none_or(|need| need > len) {
            return Err(NcError::new("NC-E-SINK-SHORT", format!("{}: {len} bytes, committed offset is record {off}", p.display())));
        }
    }
    for (p, off) in [egress, dlq].into_iter().zip(offsets) {
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(p)
            .and_then(|f| f.set_len(off * 128))
            .map_err(|e| NcError::io(p.display(), e))?;
    }
    Ok(())
}
