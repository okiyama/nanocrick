//! Host validation of ingress records (abi-design §5).
use nc_abi::{dlq, layout, status, WireRecord, NC_RECFLAG_CRC_PRESENT};
#[cfg(test)]
use nc_abi::record_crc32;

/// Pipeline facts the validation contract depends on.
#[derive(Clone, Copy, Debug)]
pub struct ValidationCtx {
    /// The pipeline's configured `layout_id`.
    pub layout_id: u8,
    /// The pipeline's slot count; a data record's `domain_id` must be below it.
    pub slot_count: u64,
    /// Last committed epoch; a CHECKPOINT with `sequence_id <=` this is a regression.
    pub last_committed_epoch: u64,
}

/// True for the control statuses TICK, END_OF_STREAM and CHECKPOINT.
pub fn is_control(status_flag: u8) -> bool {
    matches!(status_flag, status::TICK | status::END_OF_STREAM | status::CHECKPOINT)
}

/// `record_crc32` of `rec`, the value of `nc_abi::record_crc32`, computed with `crc32fast` over a
/// copy with bytes 40..43 cleared: PCLMULQDQ folding where the CPU has it (abi-design §12).
pub(crate) fn fast_record_crc32(rec: &WireRecord) -> u32 {
    let mut b = [0u8; 128];
    b.copy_from_slice(nc_abi::bytemuck::bytes_of(rec));
    b[40..44].fill(0);
    let mut h = crc32fast::Hasher::new();
    h.update(&b);
    h.finalize()
}

/// True when the record's CRC is absent or matches.
pub fn crc_ok(rec: &WireRecord) -> bool {
    rec.record_flags & NC_RECFLAG_CRC_PRESENT == 0 || fast_record_crc32(rec) == rec.record_crc32
}

/// True when every field of the control zero-list (abi-design §4) is zero.
pub fn control_fields_zero(rec: &WireRecord) -> bool {
    rec.layout_id == 0
        && rec.domain_id == 0
        && rec.category_code == 0
        && rec.primary_value == 0
        && rec.secondary_value == 0
        && rec.payload.iter().all(|&b| b == 0)
}

/// `Ok(())` if the record passes host validation, else the DLQ reason of the
/// first failing check in the normative order.
// @spec NC-CORE-ABI-020, NC-CORE-ABI-021, NC-CORE-ABI-022, NC-CORE-ABI-023, NC-CORE-ABI-024, NC-CORE-ABI-025, NC-CORE-ABI-026, NC-CORE-ABI-027, NC-CORE-ABI-028, NC-CORE-ABI-029, NC-CORE-ABI-030, NC-CORE-ABI-072, NC-CORE-ABI-073
pub fn validate(rec: &WireRecord, ctx: &ValidationCtx) -> Result<(), u16> {
    // 1. CRC.
    if !crc_ok(rec) {
        return Err(dlq::CRC_MISMATCH);
    }
    // 2. Status.
    match rec.status_flag {
        status::NORMAL | status::TICK | status::END_OF_STREAM | status::CHECKPOINT => {}
        status::ALERT => return Err(dlq::UNEXPECTED_STATUS),
        status::POISON => return Err(dlq::POISON_MARKED),
        _ => return Err(dlq::UNKNOWN_STATUS),
    }
    // 3. Reserved bytes.
    if rec.record_flags & !NC_RECFLAG_CRC_PRESENT != 0
        || rec.dlq_op_index != 0
        || rec.dlq_reason != 0
        || rec.op_scratch.iter().any(|&b| b != 0)
    {
        return Err(dlq::RESERVED_NONZERO);
    }
    if is_control(rec.status_flag) {
        // 4. Control record.
        if !control_fields_zero(rec) {
            return Err(dlq::MALFORMED_CONTROL);
        }
        if rec.status_flag == status::CHECKPOINT && rec.sequence_id <= ctx.last_committed_epoch {
            return Err(dlq::BARRIER_REGRESSION);
        }
    } else {
        // 5. Data record. A layout is known when it is a catalogue data layout, or the
        // application layout this pipeline runs (abi-design §5, §7.1); no check below reads the
        // payload.
        let catalogue = (layout::FRAUD_AUTH..=layout::CLEARING_SETTLE).contains(&rec.layout_id);
        let own_application = layout::is_application(ctx.layout_id) && rec.layout_id == ctx.layout_id;
        if !catalogue && !own_application {
            return Err(dlq::UNKNOWN_LAYOUT);
        }
        if rec.layout_id != ctx.layout_id {
            return Err(dlq::LAYOUT_MISMATCH);
        }
        if rec.domain_id as u64 >= ctx.slot_count {
            return Err(dlq::DOMAIN_OUT_OF_RANGE);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SplitMix64, for reproducible pseudo-random records.
    fn mix(x: &mut u64) -> u64 {
        *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    // @spec NC-CORE-ABI-012
    #[test]
    fn the_hot_path_crc_equals_the_abi_definition() {
        let mut x = 11u64;
        for _ in 0..20_000 {
            let mut b = [0u8; 128];
            b.iter_mut().for_each(|v| *v = mix(&mut x) as u8);
            let r: WireRecord = nc_abi::bytemuck::pod_read_unaligned(&b);
            assert_eq!(fast_record_crc32(&r), record_crc32(&r));
        }
    }
}
