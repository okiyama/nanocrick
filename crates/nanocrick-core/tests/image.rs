//! `savepoint::image`, `StateTable::slots_mut` and `StateTable::load` (NC-CORE-STATE-048, 049).
mod common;
use common::*;
use nc_core::nc_abi::{bytemuck, profile, SavepointHeader};
use nc_core::savepoint::{image, validate_bytes, CommitHeader, Expect, Store};
use nc_core::state::StateTable;

fn pattern_slot(k: u32) -> [u8; 64] {
    let mut s = [0u8; 64];
    for (i, b) in s.iter_mut().enumerate() {
        *b = (k as u8).wrapping_mul(31).wrapping_add(i as u8) | 1;
    }
    s
}

// @spec NC-CORE-STATE-048
#[test]
fn image_equals_the_file_a_creation_commit_writes_and_validates() {
    for slot_count in [1u64, 63, 64, 1000, 1024, 1025, 3000, 70_000] {
        let dir = tmpdir("image");
        let base = dir.join("sp");
        let state = StateTable::new(slot_count);
        let ex = Expect { slot_count, profile_id: profile::ENTITY };
        let (mut store, restored) = Store::open(&base, &ex, &state).unwrap();
        assert!(restored.is_none());
        for k in [0u64, 1.min(slot_count - 1), slot_count / 2, slot_count - 1] {
            state.write_slot(k as u32, &pattern_slot(k as u32));
        }
        let h = CommitHeader {
            epoch_id: 7,
            ingress_record_offset: 123,
            egress_record_offset: 0,
            dlq_record_offset: 5,
            barrier_timestamp_ns: 350_000_000,
            slab_write_offset: 0,
        };
        let stats = store.commit(&state, &h).unwrap();
        assert!(stats.created, "first commit must be a creation commit");
        let on_disk = std::fs::read(file_a(&base)).unwrap();
        let mem = image(&state, profile::ENTITY, &h);
        assert!(mem == on_disk, "slot_count {slot_count}: image() differs from the creation-commit file");
        let hdr: SavepointHeader = validate_bytes(&mem).unwrap_or_else(|e| panic!("slot_count {slot_count}: {e:?}"));
        assert_eq!(hdr.profile_id, profile::ENTITY);
        assert_eq!(hdr.epoch_id, 7);
        assert_eq!(hdr.slot_count, slot_count);
        let parsed: SavepointHeader = bytemuck::pod_read_unaligned(&mem[..128]);
        assert_eq!(parsed.dlq_record_offset, 5);
        assert_eq!(parsed.barrier_timestamp_ns, 350_000_000);
    }
}

// @spec NC-CORE-STATE-049
#[test]
fn slots_mut_is_exactly_slot_count_slots_and_aliases_the_table_bytes() {
    let mut state = StateTable::new(3000);
    {
        let slots = state.slots_mut();
        assert_eq!(slots.len(), 3000, "slots_mut must not expose the zero tail");
        for (k, s) in slots.iter_mut().enumerate() {
            s.bytes = pattern_slot(k as u32);
        }
    }
    let bytes = state.as_bytes();
    assert_eq!(bytes.len(), 47 * 4096);
    for k in 0..3000usize {
        assert_eq!(&bytes[k * 64..k * 64 + 64], &pattern_slot(k as u32), "slot {k}");
    }
    assert!(bytes[3000 * 64..].iter().all(|&b| b == 0), "tail must stay zero");
}

// @spec NC-CORE-STATE-049
#[test]
fn load_copies_the_slot_region_and_keeps_the_tail_zero() {
    let state = StateTable::new(3000);
    let mut region = Vec::new();
    for k in 0..3000u32 {
        region.extend_from_slice(&pattern_slot(k));
    }
    state.load(&region);
    let bytes = state.as_bytes();
    assert_eq!(&bytes[..3000 * 64], &region[..]);
    assert!(bytes[3000 * 64..].iter().all(|&b| b == 0));
    // A second load fully replaces the first.
    let zeros = vec![0u8; 3000 * 64];
    state.load(&zeros);
    assert!(state.as_bytes().iter().all(|&b| b == 0));
}
