//! The undefined-behaviour target (sim-design §8): `cargo +nightly miri test -p nanocrick-dst
//! --test ub`. It reaches no file system, no environment variable and no host clock, so it runs
//! under miri's default isolation; it also runs as an ordinary test under `cargo test`.
use nc_abi::{bytemuck, layout, profile, OpCtx, SavepointHeader, StateSlot, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::{Algebra, OpInfo, Operator, SlotRef, Verdict, EMIT, PASS};
use nc_dst::scenario::{outputs, run_once, Chain, Outcome, Partition, RunCfg, Scenario};
use nc_dst::stream::{self, StreamSpec};
use nc_dst::SimWorld;
use std::sync::Arc;

/// At most 64 slots under miri (Merkle hashing then stays on the calling thread).
const SLOTS: u64 = if cfg!(miri) { 64 } else { 500 };
/// Data and control positions of a stream; with the final CHECKPOINT and END_OF_STREAM, at most
/// 256 records under miri.
const POSITIONS: usize = if cfg!(miri) { 254 } else { 1500 };

fn spec(seed: u64) -> StreamSpec {
    StreamSpec { seed, positions: POSITIONS, slot_count: SLOTS, zipf: false, barrier_gap: 50, poison_per_mille: 20, tick_per_mille: 10 }
}

// @spec NC-DST-SIM-UB-001
#[test]
fn the_target_reaches_no_file_system_environment_or_clock() {
    let src = include_str!("ub.rs");
    let code: String = src.lines().filter(|l| !l.trim_start().starts_with("//")).map(|l| format!("{l}\n")).collect();
    for banned in ["std::fs", "std::env", "env::var", "Instant", "SystemTime", "File::", "current_exe", "HANG_LIMIT", "from_env"] {
        assert_eq!(code.matches(banned).count(), usize::from(code.contains(&format!("\"{banned}\""))), "ub.rs uses {banned}");
    }
}

// @spec NC-DST-SIM-UB-002
#[test]
fn pod_casts_to_and_from_bytes_aligned_and_unaligned() {
    let mut rec: WireRecord = bytemuck::Zeroable::zeroed();
    rec.sequence_id = 0x0102_0304_0506_0708;
    rec.domain_id = 7;
    rec.payload[63] = 9;
    let bytes: [u8; 128] = bytemuck::cast(rec);
    assert_eq!(bytemuck::bytes_of(&rec), &bytes[..]);
    let back: WireRecord = bytemuck::cast(bytes);
    assert_eq!(back.sequence_id, rec.sequence_id);
    // Unaligned: one byte into a larger buffer.
    let mut buf = vec![0u8; 129 + 64 + 128];
    buf[1..129].copy_from_slice(&bytes);
    let un: WireRecord = bytemuck::pod_read_unaligned(&buf[1..129]);
    assert_eq!((un.sequence_id, un.domain_id, un.payload[63]), (rec.sequence_id, 7, 9));
    let mut slot = StateSlot { bytes: [0; 64] };
    slot.bytes[33] = 1;
    let sb: [u8; 64] = bytemuck::cast(slot);
    buf[129..193].copy_from_slice(&sb);
    let su: StateSlot = bytemuck::pod_read_unaligned(&buf[129..193]);
    assert_eq!(su.bytes[33], 1);
    let aligned: &[StateSlot] = bytemuck::cast_slice(std::slice::from_ref(&slot));
    assert_eq!(aligned[0].bytes, slot.bytes);
    let mut h: SavepointHeader = bytemuck::Zeroable::zeroed();
    h.epoch_id = 3;
    h.state_root[31] = 0xAA;
    let hb: [u8; 128] = bytemuck::cast(h);
    buf[193..321].copy_from_slice(&hb);
    let hu: SavepointHeader = bytemuck::pod_read_unaligned(&buf[193..321]);
    assert_eq!((hu.epoch_id, hu.state_root[31]), (3, 0xAA));
    let hr: &SavepointHeader = bytemuck::from_bytes(bytemuck::bytes_of(&h));
    assert_eq!(hr.epoch_id, 3);
    // Slices of records through the same casts the pipeline uses.
    let recs = vec![rec; 3];
    let rb: &[u8] = bytemuck::cast_slice(&recs);
    let third: WireRecord = bytemuck::pod_read_unaligned(&rb[256..384]);
    assert_eq!(third.sequence_id, rec.sequence_id);
}

/// An operator that owns every slot byte and uses every `SlotRef` accessor.
struct Accessors;
impl Operator for Accessors {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "ub.accessors",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: u64::MAX,
            owned_scratch_bytes: 0x1,
            algebra: Algebra { associative: false, commutative: false, sticky_only: false },
        }
    }
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let before: StateSlot = slot.load();
        slot.store(&before);
        let n = slot.update(|s: &mut StateSlot| {
            s.bytes[0] = s.bytes[0].wrapping_add(1);
            s.bytes[0]
        });
        slot.set_u8(1, rec.status_flag);
        slot.set_i8(2, slot.get_i8(2).wrapping_sub(1));
        slot.set_u16(3, slot.get_u16(3).wrapping_add(rec.domain_id as u16));
        slot.set_i16(5, slot.get_i16(5) ^ 0x55);
        slot.set_u32(7, slot.get_u32(7).wrapping_add(rec.sequence_id as u32));
        slot.set_i32(11, slot.get_i32(11).wrapping_mul(3).wrapping_add(1));
        slot.set_u64(15, slot.get_u64(15).wrapping_add(rec.timestamp_ns));
        slot.set_i64(41, slot.get_i64(41).wrapping_add(rec.primary_value));
        // SAFETY: the slot is this record's, owned by this operator for the duration of `apply`.
        let last = unsafe { (*slot.as_ptr()).bytes[63] };
        slot.set_u8(63, last.wrapping_add(n));
        assert!(slot.owned() == u64::MAX);
        let _ = slot.account().tx_count();
        rec.op_scratch[0] = n & 1;
        if n % 5 == 0 {
            EMIT
        } else {
            PASS
        }
    }
}

fn run(chain: Chain, cfg: RunCfg, seed: u64) -> (SimWorld, Outcome) {
    let s = spec(seed);
    let recs = stream::generate(&s);
    assert!(!cfg!(miri) || (recs.len() <= 256 && s.slot_count <= 64));
    let scen = Scenario::new(recs, s.slot_count, chain);
    let w = SimWorld::new();
    let r = run_once(&w, &scen, cfg, None, None);
    (w, r.outcome)
}

// @spec NC-DST-SIM-UB-003, NC-DST-SIM-UB-005
#[test]
fn a_single_stage_pipeline_over_the_sim_seam_uses_every_slot_accessor() {
    let chain: Chain = Arc::new(|| vec![Box::new(Accessors) as Box<dyn Operator>]);
    let cfg = RunCfg { partition: Partition::P3, batch: 7, ring: 2, verify: false, tick: true };
    let (w, o) = run(chain, cfg, 1);
    assert!(matches!(o, Outcome::Returned(Ok(_))), "{o:?}");
    assert!(!outputs(&w).export.is_empty());
}

fn fraud() -> Chain {
    Arc::new(|| vec![nc_cli::fraud::spend(), nc_cli::fraud::velocity(), nc_cli::fraud::geo()])
}

// @spec NC-DST-SIM-UB-004, NC-DST-SIM-UB-005
#[test]
fn a_three_stage_pipeline_with_rings_of_one_and_two() {
    let mut out = Vec::new();
    for ring in [1, 2] {
        let cfg = RunCfg { partition: Partition::P111, batch: 3, ring, verify: ring == 2, tick: ring == 1 };
        let (w, o) = run(fraud(), cfg, 2);
        assert!(matches!(o, Outcome::Returned(Ok(_))), "ring {ring}: {o:?}");
        out.push(outputs(&w));
    }
    assert_eq!(out[0], out[1]);
}
