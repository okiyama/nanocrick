//! Restore of the ingress cursor and the sinks (state-design §6 steps 2, 8, 9): the single
//! implementation `Pipeline::run` calls, over any `Source` and `Sink`.
use crate::pipeline::{Sink, Source};
use crate::validate::{control_fields_zero, crc_ok};
use crate::NcError;
use nc_abi::{bytemuck, status, SavepointHeader, WireRecord};

/// True when `rec` is the committed barrier of `epoch_id` (state-design §6 step 8): CRC
/// (when present), CHECKPOINT status, zero control fields and `sequence_id == epoch_id`.
/// No `BARRIER_REGRESSION` or reserved-byte check is applied.
fn is_committed_barrier(rec: &WireRecord, epoch_id: u64) -> bool {
    crc_ok(rec) && rec.status_flag == status::CHECKPOINT && control_fields_zero(rec) && rec.sequence_id == epoch_id
}

fn input_mismatch(detail: impl Into<String>) -> NcError {
    NcError::new("NC-E-INPUT-MISMATCH", detail)
}

/// Restores the ingress cursor through `source` (state-design §6 step 8): verifies the barrier
/// before the cursor, seeks `source` to the cursor and returns the absolute `ingress_index` to
/// resume at. A `None` header is a fresh start: the source is seeked to 0 and 0 is returned.
/// A header of epoch 0 is refused before the source is read: no run commits epoch 0, so no
/// barrier vouches for the cursor it names.
// @spec NC-CORE-STATE-036, NC-CORE-STATE-039, NC-CORE-STATE-043, NC-CORE-STATE-097, NC-CORE-STATE-098
pub fn check_ingress(source: &mut dyn Source, h: Option<&SavepointHeader>) -> Result<u64, NcError> {
    let Some(h) = h else {
        source.seek(0)?;
        return Ok(0);
    };
    if h.epoch_id == 0 {
        return Err(input_mismatch("the savepoint has epoch 0, which no run commits"));
    }
    let off = h.ingress_record_offset;
    if source.len_records().is_some_and(|len| len < off) {
        return Err(input_mismatch(format!("ingress holds fewer than {off} records")));
    }
    if off == 0 {
        return Err(input_mismatch("savepoint with epoch > 0 has ingress_record_offset 0"));
    }
    source.seek(off - 1)?;
    let mut one = [<WireRecord as bytemuck::Zeroable>::zeroed()];
    let got = match source.pull(&mut one) {
        Ok(n) => n,
        Err(e) if e.code == "NC-E-INPUT-TRUNCATED" => 0,
        Err(e) => return Err(e),
    };
    if got != 1 || !is_committed_barrier(&one[0], h.epoch_id) {
        return Err(input_mismatch(format!("record {} is not the CHECKPOINT of epoch {}", off - 1, h.epoch_id)));
    }
    source.seek(off)?;
    Ok(off)
}

/// Restores the sinks to the committed offsets (state-design §6 steps 2 and 9): a fresh start
/// (`None`) truncates both to 0; a restore checks that both hold at least their committed
/// number of records and only then truncates each to its offset.
// @spec NC-CORE-STATE-030, NC-CORE-STATE-037
pub fn prepare_sinks(sink: &mut dyn Sink, dlq: &mut dyn Sink, h: Option<&SavepointHeader>) -> Result<(), NcError> {
    let offs = h.map_or([0, 0], |h| [h.egress_record_offset, h.dlq_record_offset]);
    for (s, off, name) in [(&*sink, offs[0], "egress"), (&*dlq, offs[1], "DLQ")] {
        let len = s.len_records()?;
        if len < off {
            return Err(NcError::new("NC-E-SINK-SHORT", format!("{name} holds {len} records, committed offset is {off}")));
        }
    }
    sink.truncate(offs[0])?;
    dlq.truncate(offs[1])?;
    Ok(())
}
