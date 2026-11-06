mod common;
use common::*;
use nc_core::forms::{dlq_record, egress_record};
use nc_core::nc_abi::{bytemuck, dlq, status, NC_DLQ_OP_HOST};

// @spec NC-CORE-ABI-031
#[test]
fn dlq_record_is_byte_exact_except_bytes_45_to_47() {
    let mut original = with_crc(data(7, 12));
    original.op_scratch = [9; 16]; // ingress scratch is preserved, never zeroed
    original.payload[10] = 0xAB;
    let crc = original.record_crc32;
    let d = dlq_record(&original, NC_DLQ_OP_HOST, dlq::RESERVED_NONZERO);
    let (o, b) = (bytemuck::bytes_of(&original), bytemuck::bytes_of(&d));
    assert_eq!(&b[..45], &o[..45]);
    assert_eq!(&b[48..], &o[48..]);
    assert_eq!(b[45], 0xFF);
    assert_eq!(u16::from_le_bytes([b[46], b[47]]), dlq::RESERVED_NONZERO);
    assert_eq!(d.record_crc32, crc, "record_crc32 is never recomputed");

    let d = dlq_record(&data(8, 1), 0, dlq::OPERATOR_REJECT);
    assert_eq!((d.dlq_op_index, d.dlq_reason), (0, dlq::OPERATOR_REJECT));
}

// @spec NC-CORE-ABI-040
#[test]
fn egress_record_sets_alert_zeroes_scratch_and_recomputes_crc() {
    let mut r = with_crc(data(3, 4));
    r.op_scratch[0] = 1;
    r.op_scratch[1] = 1;
    let e = egress_record(&r);
    assert_eq!(e.status_flag, status::ALERT);
    assert_eq!(e.op_scratch, [0; 16]);
    assert_eq!(e.record_crc32, oracle_record_crc(&e));
    let mut expect = r;
    expect.status_flag = status::ALERT;
    expect.op_scratch = [0; 16];
    expect.record_crc32 = e.record_crc32;
    assert_eq!(e, expect, "no other byte changes");

    let mut r = data(3, 4); // CRC_PRESENT clear: CRC field left as is
    r.record_crc32 = 0x0BAD_F00D;
    assert_eq!(egress_record(&r).record_crc32, 0x0BAD_F00D);
}
