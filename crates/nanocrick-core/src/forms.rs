//! DLQ and egress record forms (abi-design §6).
use crate::validate::fast_record_crc32;
use nc_abi::{status, WireRecord, NC_RECFLAG_CRC_PRESENT};

/// The DLQ form of `original`: byte-exact except bytes 45..47.
// @spec NC-CORE-ABI-031
pub fn dlq_record(original: &WireRecord, dlq_op_index: u8, dlq_reason: u16) -> WireRecord {
    let mut d = *original;
    d.dlq_op_index = dlq_op_index;
    d.dlq_reason = dlq_reason;
    d
}

/// The egress form of a record after the operator chain.
// @spec NC-CORE-ABI-040
pub fn egress_record(rec: &WireRecord) -> WireRecord {
    let mut e = *rec;
    e.status_flag = status::ALERT;
    e.op_scratch = [0; 16];
    if e.record_flags & NC_RECFLAG_CRC_PRESENT != 0 {
        e.record_crc32 = fast_record_crc32(&e);
    }
    e
}
