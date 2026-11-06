mod common;
use common::*;
use nc_core::nc_abi::{bytemuck, SavepointHeader, NC_SAVEPOINT_MAGIC};
use nc_core::savepoint::{chunk_count, file_size, header_crc32, merkle_leaf, merkle_leaves, merkle_root, validate_bytes, Invalid};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

// @spec NC-CORE-STATE-010
#[test]
fn file_size_and_region_offsets() {
    assert_eq!(chunk_count(3000), 3);
    assert_eq!(chunk_count(1024), 1);
    assert_eq!(chunk_count(1025), 2);
    assert_eq!(chunk_count(1_000_000), 977);
    assert_eq!(file_size(1_000_000), 64_036_864);
    assert_eq!(file_size(3000), 4096 + 192_512 + 4096);
    assert_eq!(file_size(1), 4096 + 4096 + 4096);
    let dir = tmpdir("size");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 1);
    assert_eq!(std::fs::metadata(file_a(&base)).unwrap().len(), file_size(3000));
}

// @spec NC-CORE-STATE-011
#[test]
fn padding_regions_are_written_zero_and_verified_zero() {
    let dir = tmpdir("padding");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 1);
    let good = std::fs::read(file_a(&base)).unwrap();
    let slot_end = 4096 + 3000 * 64;
    let trailer = 4096 + 192_512;
    assert!(good[112..124].iter().all(|&b| b == 0), "header _reserved");
    assert!(good[128..4096].iter().all(|&b| b == 0), "header page tail");
    assert!(good[slot_end..trailer].iter().all(|&b| b == 0), "slot-region tail");
    assert!(good[trailer + 3 * 32..].iter().all(|&b| b == 0), "trailer tail");
    for (at, want) in [(112usize, Invalid::HeaderReserved), (118, Invalid::HeaderReserved), (123, Invalid::HeaderReserved), (2000, Invalid::HeaderPadding), (slot_end + 5, Invalid::SlotTailPadding), (trailer + 3 * 32 + 1, Invalid::TrailerTailPadding)] {
        let mut bad = good.clone();
        bad[at] = 1;
        if at < 124 {
            // keep the header CRC valid so the padding check itself must catch it
            let mut h: SavepointHeader = bytemuck::pod_read_unaligned(&bad[..128]);
            h.header_crc32 = oracle_crc32(&bad[..124]);
            bad[..128].copy_from_slice(bytemuck::bytes_of(&h));
        }
        assert_eq!(validate_bytes(&bad).err(), Some(want), "byte {at}");
    }
}

// @spec NC-CORE-STATE-012
#[test]
fn leaf_is_sha256_of_0x00_and_unpadded_chunk() {
    let zero = vec![0u8; 3000 * 64];
    let leaves = merkle_leaves(&zero);
    assert_eq!(leaves.len(), 3);
    assert_eq!(hex(&leaves[0]), "3266304f31be278d06c3bd3eb9aa3e00c59bedec0a890de466568b0b90b0e01f");
    assert_eq!(hex(&leaves[2]), "4f06a201ddda7aed9c2514fe8df80be05872bfa1e4178175db2ef1b7163036a1");
    assert_eq!(leaves[2], merkle_leaf(&zero[2 * 65536..]), "last chunk is 60,928 bytes, unpadded");
    let mut changed = zero.clone();
    changed[65536 + 7] = 1;
    let l2 = merkle_leaves(&changed);
    assert_eq!((l2[0], l2[2]), (leaves[0], leaves[2]));
    assert_ne!(l2[1], leaves[1]);
}

// @spec NC-CORE-STATE-013
#[test]
fn root_is_sha256_of_0x01_and_leaves() {
    let root = merkle_root(&vec![0u8; 3000 * 64]);
    assert_eq!(hex(&root), "54812d574e387ec5c3598322003ca1324e1ec1dc5de30bef96e7e098e08e35bb");
}

fn kat_header() -> SavepointHeader {
    let mut h: SavepointHeader = bytemuck::Zeroable::zeroed();
    h.magic = NC_SAVEPOINT_MAGIC;
    h.layout_version = 1;
    h.header_size = 128;
    h.slot_size = 64;
    h.profile_id = 1;
    h.chunk_size = 65536;
    h.chunk_count = 977;
    h.slot_count = 1_000_000;
    h.epoch_id = 1;
    h.ingress_record_offset = 250_001;
    h.state_root = [
        0xac, 0xc4, 0x8b, 0x09, 0x13, 0x84, 0x48, 0x3d, 0xe0, 0x59, 0x23, 0x59, 0xa8, 0x27, 0xdc, 0xb0, 0xf2, 0x21, 0x31, 0xa9, 0x53, 0xf6, 0xbc, 0x6d,
        0x62, 0xb2, 0x99, 0xda, 0x11, 0x97, 0xf7, 0xcd,
    ];
    h.barrier_timestamp_ns = 1_700_000_000_250_000_000;
    h
}

// @spec NC-CORE-STATE-014
#[test]
fn header_crc_covers_bytes_0_to_123() {
    let mut h = kat_header();
    let want = oracle_crc32(&bytemuck::bytes_of(&h)[..124]);
    h.header_crc32 = 0xFFFF_FFFF;
    assert_eq!(header_crc32(&h), want, "bytes 124..127 are excluded");
}

// @spec NC-CORE-STATE-015
#[test]
fn known_answer_vectors() {
    assert_eq!(chunk_count(3000), 3);
    assert_eq!(hex(&merkle_root(&vec![0u8; 3000 * 64])), "54812d574e387ec5c3598322003ca1324e1ec1dc5de30bef96e7e098e08e35bb");
    assert_eq!(chunk_count(1_000_000), 977);
    assert_eq!(hex(&merkle_root(&vec![0u8; 1_000_000 * 64])), "acc48b091384483de0592359a827dcb0f22131a953f6bc6d62b299da1197f7cd");
    assert_eq!(header_crc32(&kat_header()), 0xc902_d889);
}

/// `slab_write_offset` is the little-endian `u64` at header bytes 104..111, followed by the
/// twelve reserved bytes 112..123.
// @spec NC-CORE-STATE-055
#[test]
fn slab_write_offset_sits_at_header_bytes_104_to_111() {
    let dir = tmpdir("slab-offset");
    let base = dir.join("sp");
    let state = nc_core::state::StateTable::new(3000);
    let (mut store, _) = nc_core::savepoint::Store::open(&base, &expect(3000), &state).unwrap();
    for (e, v) in [(1u64, 0x0102_0304_0506_0708u64), (2, 77), (3, u64::MAX)] {
        let h = nc_core::savepoint::CommitHeader { slab_write_offset: v, ..header(e, e, 0, 0) };
        let s = store.commit(&state, &h).unwrap();
        let file = if s.target == nc_core::savepoint::Which::A { file_a(&base) } else { file_b(&base) };
        let bytes = std::fs::read(&file).unwrap();
        assert_eq!(&bytes[104..112], &v.to_le_bytes(), "epoch {e}");
        assert!(bytes[112..124].iter().all(|&b| b == 0), "epoch {e}: reserved bytes 112..123");
        let h = validate_bytes(&bytes).unwrap();
        assert_eq!((h.epoch_id, h.slab_write_offset), (e, v));
        assert_eq!(h.header_crc32, oracle_crc32(&bytes[..124]), "the header CRC covers the field");
    }
}

/// Validation accepts any value in bytes 104..111, and the header CRC still guards them.
// @spec NC-CORE-STATE-058
#[test]
fn validation_accepts_any_slab_write_offset() {
    let state = nc_core::state::StateTable::new(3000);
    for v in [0u64, 1, 0x80, 1 << 63, u64::MAX] {
        let img = nc_core::savepoint::image(&state, 1, &nc_core::savepoint::CommitHeader { slab_write_offset: v, ..header(1, 1, 0, 0) });
        assert_eq!(validate_bytes(&img).map(|h| h.slab_write_offset), Ok(v), "{v:#x}");
        for at in 104..112 {
            let mut b = img.clone();
            b[at] ^= 0x5A;
            assert_eq!(validate_bytes(&b).err(), Some(Invalid::HeaderCrc), "byte {at} without a new CRC");
            let crc = oracle_crc32(&b[..124]);
            b[124..128].copy_from_slice(&crc.to_le_bytes());
            assert!(validate_bytes(&b).is_ok(), "byte {at} of {v:#x} changed and resealed");
        }
    }
}
