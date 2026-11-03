//! NC-MUSEUM-HS-070..073: what a failed comparison prints.
mod common;
use common::*;

fn mismatch(name: &str, artifact: &str, edit: impl Fn(Vec<u8>) -> Vec<u8>) -> Outcome {
    let env = Env::new(name);
    let bytes = env.get("g1", "leg1", artifact);
    env.put("g1", "leg1", artifact, edit(bytes));
    let o = env.run();
    o.assert_code(1);
    o
}

fn flipped(offset: usize) -> impl Fn(Vec<u8>) -> Vec<u8> {
    move |mut b| {
        b[offset] ^= 0xFF;
        b
    }
}

// @spec NC-MUSEUM-HS-070
#[test]
fn a_digest_mismatch_prints_the_fixture_the_leg_the_artifact_and_both_digests() {
    let env = Env::new("hs070");
    let mut bad = env.get("g2", "leg2", "egress");
    bad[130] ^= 1;
    env.put("g2", "leg2", "egress", &bad);
    let o = env.run();
    o.assert_code(1);
    let lines: Vec<&str> = o.stderr.lines().collect();
    for want in [
        "handshake: MISMATCH fixture=G2 run=leg2 artifact=egress".to_string(),
        format!("handshake:   expected sha256={} (ref-e2 egress)", sha256(&env.get("g2", "ref-e2", "egress"))),
        format!("handshake:   actual   sha256={} (leg2.egress)", sha256(&bad)),
    ] {
        assert!(lines.contains(&want.as_str()), "missing line {want:?}\n{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-070
#[test]
fn a_golden_mismatch_prints_the_fixture_ref_full_the_artifact_and_both_digests() {
    let env = Env::new("hs070-golden");
    env.set_golden("g3", "dlq", &"a".repeat(64));
    let o = env.run();
    o.assert_code(1);
    let lines: Vec<&str> = o.stderr.lines().collect();
    for want in [
        "handshake: MISMATCH fixture=G3 run=ref-full artifact=dlq".to_string(),
        format!("handshake:   expected sha256={} (libraries/conformance/fixtures/g3/dlq.sha256)", "a".repeat(64)),
        format!("handshake:   actual   sha256={} (ref-full dlq)", sha256(&env.get("g3", "ref-full", "dlq"))),
    ] {
        assert!(lines.contains(&want.as_str()), "missing line {want:?}\n{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-071
#[test]
fn an_egress_mismatch_prints_the_zero_based_index_of_the_first_differing_128_byte_record() {
    for (offset, index) in [(0, 0), (127, 0), (128, 1), (7 * 128 + 50, 7), (20 * 128 - 1, 19)] {
        let o = mismatch(&format!("hs071-egress-{offset}"), "egress", flipped(offset));
        o.assert_stderr_has(&format!("handshake:   first differing record index: {index}\n"));
    }
}

// @spec NC-MUSEUM-HS-071
#[test]
fn the_first_of_several_differing_records_is_the_one_reported() {
    let o = mismatch("hs071-first", "dlq", |mut b| {
        b[2 * 128 + 5] ^= 1;
        b[2 * 128 + 6] ^= 1;
        b[0] ^= 0xFF;
        b
    });
    o.assert_stderr_has("handshake:   first differing record index: 0\n");
}

// @spec NC-MUSEUM-HS-071
#[test]
fn a_dlq_mismatch_prints_the_first_differing_record_index_too() {
    let o = mismatch("hs071-dlq", "dlq", flipped(2 * 128 + 5));
    o.assert_stderr_has("MISMATCH fixture=G1 run=leg1 artifact=dlq");
    o.assert_stderr_has("handshake:   first differing record index: 2\n");
}

// @spec NC-MUSEUM-HS-071
#[test]
fn when_the_actual_file_is_a_strict_prefix_the_index_is_its_record_count() {
    let o = mismatch("hs071-short", "egress", |b| b[..15 * 128].to_vec());
    o.assert_stderr_has("handshake:   first differing record index: 15\n");
}

// @spec NC-MUSEUM-HS-071
#[test]
fn a_partial_trailing_record_belongs_to_the_record_it_starts() {
    // 15 whole records and 40 bytes of the 16th: the shorter file holds 15 records.
    let o = mismatch("hs071-partial", "egress", |b| b[..15 * 128 + 40].to_vec());
    o.assert_stderr_has("handshake:   first differing record index: 15\n");
    // A difference inside the 16th record, 40 bytes in, is record 15 too.
    let o = mismatch("hs071-inside", "egress", flipped(15 * 128 + 40));
    o.assert_stderr_has("handshake:   first differing record index: 15\n");
}

// @spec NC-MUSEUM-HS-071
#[test]
fn when_the_reference_file_is_a_strict_prefix_the_index_is_its_record_count() {
    let o = mismatch("hs071-long", "dlq", |mut b| {
        b.extend_from_slice(&pattern(77, 2 * 128));
        b
    });
    o.assert_stderr_has("handshake:   first differing record index: 3\n");
}

// @spec NC-MUSEUM-HS-072
#[test]
fn an_export_mismatch_in_the_header_page_prints_the_header_page_region_only() {
    for offset in [100, 4095] {
        let o = mismatch(&format!("hs072-header-{offset}"), "export", flipped(offset));
        o.assert_stderr_has("handshake:   first differing region: header page\n");
        assert!(!o.stderr.contains("64 KiB chunk"), "no chunk or slot is printed for the header page\n{}", o.all());
        assert!(!o.stderr.contains("slot index"), "{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-072
#[test]
fn an_export_mismatch_in_the_merkle_trailer_prints_the_merkle_trailer_region() {
    for offset in [TRAILER_OFFSET, TRAILER_OFFSET + 5, EXPORT_LEN - 1] {
        let o = mismatch(&format!("hs072-trailer-{offset}"), "export", flipped(offset));
        o.assert_stderr_has("handshake:   first differing region: Merkle trailer\n");
        assert!(!o.stderr.contains("slot index"), "{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-072, NC-MUSEUM-HS-073
#[test]
fn the_region_offsets_are_derived_from_the_slot_count_in_the_reference_header() {
    // Offset 196,607 is the last byte of the slot region's zero padding for 3000 slots; 196,608 starts the trailer.
    let o = mismatch("hs072-last-slot-byte", "export", flipped(TRAILER_OFFSET - 1));
    o.assert_stderr_has("handshake:   first differing region: slot region\n");
    let o = mismatch("hs072-first-trailer-byte", "export", flipped(TRAILER_OFFSET));
    o.assert_stderr_has("handshake:   first differing region: Merkle trailer\n");

    // With slot_count 5000 in the reference header the slot region is align4096(320,000) = 323,584 bytes, so the
    // trailer starts at 327,680 and offset 196,608 (the trailer for 3000 slots) is slot 3008 of chunk 2.
    let slots = 5000;
    let trailer = trailer_offset(slots);
    assert_eq!(trailer, 327_680);
    for (offset, want) in [
        (TRAILER_OFFSET, Some((2, 3008))),
        (4096 + 5000 * 64 - 1, Some((4, 4999))),
        (trailer - 1, Some((4, 5055))),
        (trailer, None),
        (trailer + 4095, None),
    ] {
        let env = Env::new(&format!("hs072-slots-5000-{offset}"));
        let image = export_image_slots(4242, slots, 1, 2500, 20, 3);
        env.put("g1", "ref-e1", "export", &image);
        let mut leg = image.clone();
        leg[offset] ^= 0xFF;
        env.put("g1", "leg1", "export", leg);
        let o = env.run();
        o.assert_code(1);
        o.assert_stderr_has("MISMATCH fixture=G1 run=leg1 artifact=export");
        match want {
            Some((chunk, slot)) => {
                o.assert_stderr_has("handshake:   first differing region: slot region\n");
                o.assert_stderr_has(&format!("handshake:   first differing 64 KiB chunk: {chunk}\n"));
                o.assert_stderr_has(&format!("handshake:   first differing slot index (domain_id): {slot}\n"));
            }
            None => {
                o.assert_stderr_has("handshake:   first differing region: Merkle trailer\n");
                assert!(!o.stderr.contains("slot index"), "{}", o.all());
            }
        }
    }
}

// @spec NC-MUSEUM-HS-072
#[test]
fn a_truncated_or_extended_export_differs_at_the_shorter_files_length() {
    let o = mismatch("hs072-truncated-header", "export", |b| b[..2000].to_vec());
    o.assert_stderr_has("handshake:   first differing region: header page\n");
    let o = mismatch("hs072-truncated-slots", "export", |b| b[..100_000].to_vec());
    o.assert_stderr_has("handshake:   first differing region: slot region\n");
    o.assert_stderr_has("handshake:   first differing 64 KiB chunk: 1\n");
    o.assert_stderr_has("handshake:   first differing slot index (domain_id): 1498\n");
    let o = mismatch("hs072-extended", "export", |mut b| {
        b.extend_from_slice(&[0u8; 10]);
        b
    });
    o.assert_stderr_has("handshake:   first differing region: Merkle trailer\n");
}

// @spec NC-MUSEUM-HS-073
#[test]
fn a_slot_region_mismatch_prints_the_first_differing_chunk_and_slot_index() {
    for (offset, chunk, slot) in [
        (4096, 0, 0),
        (4096 + 5 * 64 + 17, 0, 5),
        (4096 + 1023 * 64 + 63, 0, 1023),
        (4096 + 1024 * 64, 1, 1024),
        (4096 + 1030 * 64 + 3, 1, 1030),
        (4096 + 2055 * 64 + 63, 2, 2055),
        (4096 + 3000 * 64 - 1, 2, 2999),
        (TRAILER_OFFSET - 1, 2, 3007),
    ] {
        let o = mismatch(&format!("hs073-{offset}"), "export", flipped(offset));
        o.assert_stderr_has("handshake:   first differing region: slot region\n");
        o.assert_stderr_has(&format!("handshake:   first differing 64 KiB chunk: {chunk}\n"));
        o.assert_stderr_has(&format!("handshake:   first differing slot index (domain_id): {slot}\n"));
    }
}

// @spec NC-MUSEUM-HS-073
#[test]
fn only_the_first_differing_slot_is_reported() {
    let o = mismatch("hs073-first", "export", |mut b| {
        b[4096 + 2000 * 64] ^= 1;
        b[4096 + 9 * 64 + 40] ^= 1;
        b
    });
    o.assert_stderr_has("handshake:   first differing 64 KiB chunk: 0\n");
    o.assert_stderr_has("handshake:   first differing slot index (domain_id): 9\n");
}
