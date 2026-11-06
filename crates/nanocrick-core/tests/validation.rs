mod common;
use common::*;
use nc_core::nc_abi::{dlq, layout, status, NC_RECFLAG_CRC_PRESENT};
use nc_core::validate::{validate, ValidationCtx};

const CTX: ValidationCtx = ValidationCtx { layout_id: layout::FRAUD_AUTH, slot_count: SLOTS, last_committed_epoch: 2 };

#[test]
fn valid_data_and_control_records_pass() {
    assert_eq!(validate(&data(1, 0), &CTX), Ok(()));
    assert_eq!(validate(&with_crc(data(1, 2999)), &CTX), Ok(()));
    assert_eq!(validate(&checkpoint(3), &CTX), Ok(()));
    assert_eq!(validate(&control(status::TICK, 9), &CTX), Ok(()));
    assert_eq!(validate(&eos(), &CTX), Ok(()));
}

// @spec NC-CORE-ABI-020
#[test]
fn crc_mismatch_when_crc_present() {
    let mut r = with_crc(data(1, 5));
    r.record_crc32 ^= 1;
    assert_eq!(validate(&r, &CTX), Err(dlq::CRC_MISMATCH));
    let mut r = data(1, 5);
    r.record_crc32 = 0x1234_5678; // CRC_PRESENT clear: not checked
    assert_eq!(validate(&r, &CTX), Ok(()));
}

// @spec NC-CORE-ABI-021
#[test]
fn unknown_status() {
    for s in [0x00u8, 0x03, 0x7F, 0xA0, 0xFD] {
        let mut r = data(1, 5);
        r.status_flag = s;
        assert_eq!(validate(&r, &CTX), Err(dlq::UNKNOWN_STATUS), "status {s:#04x}");
    }
}

// @spec NC-CORE-ABI-022
#[test]
fn alert_status_on_ingress_is_unexpected() {
    let mut r = data(1, 5);
    r.status_flag = status::ALERT;
    assert_eq!(validate(&r, &CTX), Err(dlq::UNEXPECTED_STATUS));
}

// @spec NC-CORE-ABI-023
#[test]
fn poison_marked() {
    let mut r = data(1, 5);
    r.status_flag = status::POISON;
    assert_eq!(validate(&r, &CTX), Err(dlq::POISON_MARKED));
}

// @spec NC-CORE-ABI-024
#[test]
fn reserved_nonzero() {
    let cases: [fn(&mut nc_core::nc_abi::WireRecord); 5] = [
        |r| r.record_flags = 0x02,
        |r| r.record_flags = 0x80,
        |r| r.dlq_op_index = 1,
        |r| r.dlq_reason = 1,
        |r| r.op_scratch[15] = 1,
    ];
    for (i, f) in cases.iter().enumerate() {
        let mut r = data(1, 5);
        f(&mut r);
        assert_eq!(validate(&r, &CTX), Err(dlq::RESERVED_NONZERO), "case {i}");
    }
}

// @spec NC-CORE-ABI-025
#[test]
fn malformed_control() {
    let cases: [fn(&mut nc_core::nc_abi::WireRecord); 6] = [
        |r| r.layout_id = 1,
        |r| r.domain_id = 1,
        |r| r.category_code = 1,
        |r| r.primary_value = -1,
        |r| r.secondary_value = 1,
        |r| r.payload[63] = 1,
    ];
    for st in [status::CHECKPOINT, status::TICK, status::END_OF_STREAM] {
        for (i, f) in cases.iter().enumerate() {
            let mut r = control(st, 3);
            f(&mut r);
            assert_eq!(validate(&r, &CTX), Err(dlq::MALFORMED_CONTROL), "status {st:#04x} case {i}");
        }
    }
}

// @spec NC-CORE-ABI-026
#[test]
fn barrier_regression() {
    assert_eq!(validate(&checkpoint(2), &CTX), Err(dlq::BARRIER_REGRESSION));
    assert_eq!(validate(&checkpoint(1), &CTX), Err(dlq::BARRIER_REGRESSION));
    assert_eq!(validate(&checkpoint(0), &CTX), Err(dlq::BARRIER_REGRESSION));
    assert_eq!(validate(&checkpoint(3), &CTX), Ok(()));
}

// @spec NC-CORE-ABI-027
#[test]
fn unknown_layout() {
    for l in [0u8, 6, 99, 255] {
        let mut r = data(1, 5);
        r.layout_id = l;
        assert_eq!(validate(&r, &CTX), Err(dlq::UNKNOWN_LAYOUT), "layout {l}");
    }
}

// @spec NC-CORE-ABI-028
#[test]
fn layout_mismatch() {
    for l in [layout::LOB_ORDER, layout::ECS_COMMAND, layout::CLEARING_SETTLE] {
        let mut r = data(1, 5);
        r.layout_id = l;
        assert_eq!(validate(&r, &CTX), Err(dlq::LAYOUT_MISMATCH), "layout {l}");
    }
}

// @spec NC-CORE-ABI-029
#[test]
fn domain_out_of_range() {
    assert_eq!(validate(&data(1, 2999), &CTX), Ok(()));
    assert_eq!(validate(&data(1, 3000), &CTX), Err(dlq::DOMAIN_OUT_OF_RANGE));
    assert_eq!(validate(&data(1, u32::MAX), &CTX), Err(dlq::DOMAIN_OUT_OF_RANGE));
}

// @spec NC-CORE-ABI-030
#[test]
fn first_failing_check_wins_in_normative_order() {
    // CRC beats status, reserved and domain.
    let mut r = data(1, 99_999);
    r.status_flag = status::POISON;
    r.dlq_op_index = 9;
    r.record_flags = NC_RECFLAG_CRC_PRESENT;
    r.record_crc32 = oracle_record_crc(&r) ^ 0xFFFF_FFFF;
    assert_eq!(validate(&r, &CTX), Err(dlq::CRC_MISMATCH));
    // Status beats reserved and domain.
    let mut r = data(1, 99_999);
    r.status_flag = status::POISON;
    r.op_scratch[0] = 1;
    assert_eq!(validate(&r, &CTX), Err(dlq::POISON_MARKED));
    // Reserved beats layout, domain.
    let mut r = data(1, 99_999);
    r.layout_id = 99;
    r.op_scratch[3] = 7;
    assert_eq!(validate(&r, &CTX), Err(dlq::RESERVED_NONZERO));
    // Malformed control beats regression.
    let mut r = checkpoint(1);
    r.domain_id = 1;
    assert_eq!(validate(&r, &CTX), Err(dlq::MALFORMED_CONTROL));
    // Unknown layout beats mismatch and domain; mismatch beats domain.
    let mut r = data(1, 99_999);
    r.layout_id = 99;
    assert_eq!(validate(&r, &CTX), Err(dlq::UNKNOWN_LAYOUT));
    let mut r = data(1, 99_999);
    r.layout_id = layout::LOB_ORDER;
    assert_eq!(validate(&r, &CTX), Err(dlq::LAYOUT_MISMATCH));
}
