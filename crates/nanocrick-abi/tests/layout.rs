use core::mem::{align_of, offset_of, size_of};
use nc_abi::*;

fn repo_file(rel: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

// @spec NC-CORE-ABI-001
#[test]
fn wire_record_is_128_bytes_with_copybook_offsets() {
    assert_eq!(size_of::<WireRecord>(), 128);
    assert_eq!(align_of::<WireRecord>(), 64);
    let expect = [
        (offset_of!(WireRecord, sequence_id), 0),
        (offset_of!(WireRecord, timestamp_ns), 8),
        (offset_of!(WireRecord, domain_id), 16),
        (offset_of!(WireRecord, category_code), 20),
        (offset_of!(WireRecord, status_flag), 22),
        (offset_of!(WireRecord, layout_id), 23),
        (offset_of!(WireRecord, primary_value), 24),
        (offset_of!(WireRecord, secondary_value), 32),
        (offset_of!(WireRecord, record_crc32), 40),
        (offset_of!(WireRecord, record_flags), 44),
        (offset_of!(WireRecord, dlq_op_index), 45),
        (offset_of!(WireRecord, dlq_reason), 46),
        (offset_of!(WireRecord, op_scratch), 48),
        (offset_of!(WireRecord, payload), 64),
    ];
    for (i, (got, want)) in expect.iter().enumerate() {
        assert_eq!(got, want, "field #{i}");
    }
}

// @spec NC-CORE-ABI-002
#[test]
fn savepoint_header_is_128_bytes_with_copybook_offsets() {
    assert_eq!(size_of::<SavepointHeader>(), 128);
    let expect = [
        (offset_of!(SavepointHeader, magic), 0),
        (offset_of!(SavepointHeader, layout_version), 8),
        (offset_of!(SavepointHeader, header_size), 10),
        (offset_of!(SavepointHeader, slot_size), 12),
        (offset_of!(SavepointHeader, profile_id), 14),
        (offset_of!(SavepointHeader, chunk_size), 16),
        (offset_of!(SavepointHeader, chunk_count), 20),
        (offset_of!(SavepointHeader, slot_count), 24),
        (offset_of!(SavepointHeader, epoch_id), 32),
        (offset_of!(SavepointHeader, ingress_record_offset), 40),
        (offset_of!(SavepointHeader, egress_record_offset), 48),
        (offset_of!(SavepointHeader, dlq_record_offset), 56),
        (offset_of!(SavepointHeader, state_root), 64),
        (offset_of!(SavepointHeader, barrier_timestamp_ns), 96),
        (offset_of!(SavepointHeader, slab_write_offset), 104),
        (offset_of!(SavepointHeader, _reserved), 112),
        (offset_of!(SavepointHeader, header_crc32), 124),
    ];
    for (i, (got, want)) in expect.iter().enumerate() {
        assert_eq!(got, want, "field #{i}");
    }
    assert_eq!(NC_SAVEPOINT_MAGIC, *b"NCRKSVPT");
}

// @spec NC-CORE-ABI-003
#[test]
fn state_slot_is_64_bytes_with_account_profile_offsets() {
    assert_eq!(size_of::<StateSlot>(), 64);
    assert_eq!(align_of::<StateSlot>(), 64);
    assert_eq!(size_of::<AccountState>(), 64);
    assert_eq!(offset_of!(AccountState, total_spend_cents), 0);
    assert_eq!(offset_of!(AccountState, tx_count), 8);
    assert_eq!(offset_of!(AccountState, last_timestamp_ns), 16);
    assert_eq!(offset_of!(AccountState, last_geo_hash), 24);
    assert_eq!(offset_of!(AccountState, risk_flags), 32);
    assert_eq!(offset_of!(AccountState, _reserved0) - offset_of!(AccountState, risk_flags), 3);
    assert_eq!(offset_of!(AccountState, _reserved0), 35);
    assert_eq!(offset_of!(AccountState, _reserved), 40);
}

// @spec NC-CORE-ABI-004
#[test]
fn op_info_and_op_ctx_have_copybook_sizes_and_offsets() {
    assert_eq!(size_of::<OpInfoRaw>(), 64);
    assert_eq!(offset_of!(OpInfoRaw, abi_version), 0);
    assert_eq!(offset_of!(OpInfoRaw, layout_id), 4);
    assert_eq!(offset_of!(OpInfoRaw, profile_id), 6);
    assert_eq!(offset_of!(OpInfoRaw, owned_slot_bytes), 8);
    assert_eq!(offset_of!(OpInfoRaw, algebra_flags), 16);
    assert_eq!(offset_of!(OpInfoRaw, owned_scratch_bytes), 20);
    assert_eq!(offset_of!(OpInfoRaw, name), 24);
    assert_eq!(offset_of!(OpInfoRaw, _reserved), 56);
    assert_eq!(size_of::<OpCtx>(), 24);
    assert_eq!(offset_of!(OpCtx, epoch_id), 0);
    assert_eq!(offset_of!(OpCtx, op_index), 8);
    assert_eq!(offset_of!(OpCtx, op_count), 12);
    assert_eq!(offset_of!(OpCtx, abi_version), 16);
}

// @spec NC-CORE-ABI-005
#[test]
fn ring_header_is_384_bytes_with_separated_cursors() {
    assert_eq!(size_of::<RingHeader>(), 384);
    assert_eq!(offset_of!(RingHeader, producer_cursor), 128);
    assert_eq!(offset_of!(RingHeader, consumer_cursor), 256);
}

// @spec NC-CORE-ABI-006
#[test]
fn multi_byte_fields_are_little_endian_twos_complement() {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = 0x0102_0304_0506_0708;
    r.domain_id = 0x0A0B_0C0D;
    r.primary_value = -2;
    r.dlq_reason = 0x1122;
    let b = bytemuck::bytes_of(&r);
    assert_eq!(&b[0..8], &[8, 7, 6, 5, 4, 3, 2, 1]);
    assert_eq!(&b[16..20], &[0x0D, 0x0C, 0x0B, 0x0A]);
    assert_eq!(&b[24..32], &[0xFE, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
    assert_eq!(&b[46..48], &[0x22, 0x11]);
}

// @spec NC-CORE-ABI-061
#[test]
fn dlq_op_host_constant_is_0xff_in_rust_header_and_copybook() {
    assert_eq!(NC_DLQ_OP_HOST, 0xFF);
    let header = repo_file("crates/nanocrick-abi/include/nanocrick_abi.h");
    assert!(header.lines().any(|l| l.trim_start().starts_with("#define NC_DLQ_OP_HOST") && l.contains("0xFF")));
    let copybook = repo_file("crates/nanocrick-abi/copybooks/NCCONST.cpy");
    assert!(copybook.lines().any(|l| l.contains("NC-DLQ-OP-HOST") && l.contains("VALUE 255.")));
}

// @spec NC-CORE-ABI-016
#[test]
fn tubulin_dimer_profile_has_copybook_offsets() {
    assert_eq!(size_of::<TubulinDimerState>(), 64);
    assert_eq!(profile::TUBULIN_DIMER, 4);
    assert_eq!(offset_of!(TubulinDimerState, disorder_seed), 0);
    assert_eq!(offset_of!(TubulinDimerState, frame_index), 8);
    assert_eq!(offset_of!(TubulinDimerState, site_present), 12);
    assert_eq!(offset_of!(TubulinDimerState, dimer_flags), 20);
    assert_eq!(offset_of!(TubulinDimerState, _reserved), 21);
}

// @spec NC-CORE-ABI-015
#[test]
fn entity_profile_has_z_fields_at_copybook_offsets() {
    let row = |rec: &str, field: &str| {
        layout_listing()
            .iter()
            .find(|(r, f, _, _)| *r == rec && *f == field)
            .copied()
            .unwrap_or_else(|| panic!("layout_listing has no row {rec} {field}"))
    };
    assert_eq!(row("NC-STATE-SLOT", "SSE-POS-Z-UM"), ("NC-STATE-SLOT", "SSE-POS-Z-UM", 40, 4));
    assert_eq!(row("NC-STATE-SLOT", "SSE-VEL-Z-MM-S"), ("NC-STATE-SLOT", "SSE-VEL-Z-MM-S", 44, 4));
    assert_eq!(row("NC-WIRE-RECORD", "WRE-POS-Z-UM"), ("NC-WIRE-RECORD", "WRE-POS-Z-UM", 64 + 24, 4));
    assert_eq!(row("NC-WIRE-RECORD", "WRE-VEL-Z-MM-S"), ("NC-WIRE-RECORD", "WRE-VEL-Z-MM-S", 64 + 28, 4));
    assert_eq!(row("NC-AUDIO-EVENT", "AE-POS-Z-MM"), ("NC-AUDIO-EVENT", "AE-POS-Z-MM", 28, 4));

    assert_eq!(size_of::<EntityState>(), 64);
    assert_eq!(offset_of!(EntityState, pos_z_um), 40);
    assert_eq!(offset_of!(EntityState, vel_z_mm_s), 44);
    assert_eq!(offset_of!(EntityState, _reserved), 48);
    assert_eq!(size_of::<EcsCommandPayload>(), 64);
    assert_eq!(offset_of!(EcsCommandPayload, pos_z_um), 24);
    assert_eq!(offset_of!(EcsCommandPayload, vel_z_mm_s), 28);
    assert_eq!(offset_of!(EcsCommandPayload, _reserved), 32);
    assert_eq!(size_of::<AudioEvent>(), 32);
    assert_eq!(offset_of!(AudioEvent, pos_z_mm), 28);
}

// @spec NC-CORE-ABI-014
#[test]
fn account_windowed_profile_places_window_head_reserved_and_buckets_at_copybook_bytes() {
    assert_eq!(profile::ACCOUNT_WINDOWED, 3);
    assert_eq!(size_of::<AccountWindowedState>(), 64);
    assert_eq!(offset_of!(AccountWindowedState, total_spend_cents), 0);
    assert_eq!(offset_of!(AccountWindowedState, tx_count), 8);
    assert_eq!(offset_of!(AccountWindowedState, last_timestamp_ns), 16);
    assert_eq!(offset_of!(AccountWindowedState, last_geo_hash), 24);
    assert_eq!(offset_of!(AccountWindowedState, risk_flags), 32);
    assert_eq!(offset_of!(AccountWindowedState, window_head), 35);
    assert_eq!(offset_of!(AccountWindowedState, _reserved0), 37);
    assert_eq!(size_of::<[u8; 3]>(), offset_of!(AccountWindowedState, window_buckets) - offset_of!(AccountWindowedState, _reserved0));
    assert_eq!(offset_of!(AccountWindowedState, window_buckets), 40);

    // window_head is a little-endian u16 at bytes 35..36; bucket i is a little-endian u16 at 40 + 2i.
    let mut s: AccountWindowedState = bytemuck::Zeroable::zeroed();
    s.set_window_head(0x0B0A);
    s.window_buckets[0] = 0x2211;
    s.window_buckets[11] = 0xBEEF;
    let slot: StateSlot = bytemuck::cast(s);
    let b = &slot.bytes;
    assert_eq!(&b[35..37], &[0x0A, 0x0B]);
    assert_eq!(&b[37..40], &[0, 0, 0], "reserved bytes stay zero");
    assert_eq!(&b[40..42], &[0x11, 0x22]);
    assert_eq!(&b[62..64], &[0xEF, 0xBE]);
    let back: AccountWindowedState = bytemuck::cast(slot);
    assert_eq!(back.window_head(), 0x0B0A);

    // The C header asserts the same three offsets.
    let header = repo_file("crates/nanocrick-abi/include/nanocrick_abi.h");
    for (field, off) in [("window_head", 35), ("_reserved0", 37), ("window_buckets", 40)] {
        let line = format!("NC_ASSERT_OFF(nc_account_windowed_state_t, {field}, {off});");
        assert!(header.lines().any(|l| l.trim() == line), "nanocrick_abi.h lacks `{line}`");
    }
}
