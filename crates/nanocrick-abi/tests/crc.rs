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

// @spec NC-CORE-ABI-012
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

// @spec NC-CORE-ABI-013
#[test]
fn fraud_known_answer_record_crc() {
    let r = kat_record();
    assert_eq!((r.sequence_id, r.domain_id, r.category_code, r.primary_value), (1, 42, 5411, 12345));
    assert_eq!(r.record_crc32, 0x3c86_bce7);
    assert_eq!(record_crc32(&r), 0x3c86_bce7);
}

/// SplitMix64, for reproducible pseudo-random test inputs.
fn mix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

// @spec NC-CORE-ABI-012
#[test]
fn the_word_at_a_time_crc_equals_the_bitwise_definition_for_every_length_and_offset() {
    let mut x = 7u64;
    let buf: Vec<u8> = (0..1024).map(|_| mix(&mut x) as u8).collect();
    for len in 0..=300 {
        for start in [0, 1, 3, 7, 8, 13] {
            let s = &buf[start..start + len];
            assert_eq!(crc32_iso_hdlc(s), oracle_crc32(s), "len {len} start {start}");
        }
    }
    for _ in 0..2000 {
        let mut b = [0u8; 128];
        b.iter_mut().for_each(|v| *v = mix(&mut x) as u8);
        let r: WireRecord = bytemuck::pod_read_unaligned(&b);
        b[40..44].fill(0);
        assert_eq!(record_crc32(&r), oracle_crc32(&b));
    }
}
