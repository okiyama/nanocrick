use nc_abi::*;

/// Independent bitwise CRC-32/ISO-HDLC oracle.
fn oracle_crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// The fraud known-answer record of abi-design §11.
fn kat_record() -> WireRecord {
    let hex = concat!(
        "010000000000000000002a36fe9c97172a000000231501013930000000000000",
        "efbeadde00000000e7bc863c0100000000000000000000000000000000000000",
        "0903000000000000090000004803050100000000000000000000000000000000",
        "0000000000000000000000000000000000000000000000000000000000000000"
    );
    let mut b = [0u8; 128];
    for i in 0..128 {
        b[i] = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    bytemuck::pod_read_unaligned(&b)
}

// @spec NC-LIB-ABI-012
#[test]
fn record_crc_covers_all_bytes_with_crc_field_as_zero() {
    let mut r = kat_record();
    r.record_crc32 = 0xDEAD_BEEF;
    let mut zeroed = r;
    zeroed.record_crc32 = 0;
    let want = oracle_crc32(bytemuck::bytes_of(&zeroed));
    assert_eq!(record_crc32(&r), want, "bytes 40..43 must be taken as zero");
    r.payload[63] ^= 1;
    assert_ne!(record_crc32(&r), want, "every other byte is covered");
    assert_eq!(crc32_iso_hdlc(b"123456789"), 0xCBF4_3926, "CRC-32/ISO-HDLC check value");
}

// @spec NC-LIB-ABI-013
#[test]
fn fraud_known_answer_record_crc() {
    let r = kat_record();
    assert_eq!((r.sequence_id, r.domain_id, r.category_code, r.primary_value), (1, 42, 5411, 12345));
    assert_eq!(r.record_crc32, 0x3c86_bce7);
    assert_eq!(record_crc32(&r), 0x3c86_bce7);
}
