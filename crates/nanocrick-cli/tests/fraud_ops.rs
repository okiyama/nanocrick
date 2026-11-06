use nc_cli::fraud::{geo, spend, velocity};
use nc_core::nc_abi::{bytemuck, OpCtx, WireRecord};
use nc_core::pipeline::{EMIT, PASS, REJECT};
use nc_core::state::StateTable;

const D: u32 = 3;

fn ctx(i: u32) -> OpCtx {
    OpCtx { epoch_id: 0, op_index: i, op_count: 3, abi_version: 1, _reserved: 0 }
}

fn rec(ts: u64, amount: i64, geo_hash: u64) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = 1;
    r.timestamp_ns = ts;
    r.domain_id = D;
    r.status_flag = 1;
    r.layout_id = 1;
    r.primary_value = amount;
    r.secondary_value = geo_hash;
    r
}

fn slot(t: &StateTable) -> [u8; 64] {
    t.as_bytes()[D as usize * 64..D as usize * 64 + 64].try_into().unwrap()
}

fn u64_at(s: &[u8; 64], at: usize) -> u64 {
    u64::from_le_bytes(s[at..at + 8].try_into().unwrap())
}

fn with_slot(f: impl FnOnce(&mut [u8; 64])) -> StateTable {
    let t = StateTable::new(10);
    let mut s = [0u8; 64];
    f(&mut s);
    t.write_slot(D, &s);
    t
}

const T: u64 = 1_700_000_000_000_000_000;

// @spec NC-DST-CONF-002
#[test]
fn reference_chain_descriptors() {
    let infos = [spend().info(), velocity().info(), geo().info()];
    let names: Vec<_> = infos.iter().map(|i| i.name).collect();
    assert_eq!(names, ["fraud.spend", "fraud.velocity", "fraud.geo"]);
    let masks: Vec<_> = infos.iter().map(|i| (i.owned_slot_bytes, i.owned_scratch_bytes)).collect();
    assert_eq!(masks, [(0x0000_0001_0000_00FF, 1), (0x0000_0002_0000_FF00, 2), (0x0000_0004_FFFF_0000, 0)]);
    for i in &infos {
        assert_eq!((i.layout_id, i.profile_id, i.abi_version), (1, 1, 1));
    }
    let alg: Vec<_> = infos.iter().map(|i| (i.algebra.associative, i.algebra.commutative, i.algebra.sticky_only)).collect();
    assert_eq!(alg, [(true, true, true), (true, true, true), (false, false, true)]);
}

// @spec NC-DST-CONF-003
#[test]
fn spend_rejects_zero_timestamp_before_writing() {
    let t = with_slot(|s| s[0] = 9);
    let before = slot(&t);
    let mut r = rec(0, 900_000, 1);
    let v = spend().apply(&ctx(0), &mut r, t.slot(D));
    assert_eq!(v, REJECT);
    assert_eq!(slot(&t), before, "no slot write");
    assert_eq!(r.op_scratch, [0; 16], "no scratch write");
}

// @spec NC-DST-CONF-004
#[test]
fn spend_accumulates_wrapping_and_flags_strictly_above_500000() {
    let t = with_slot(|s| s[0..8].copy_from_slice(&i64::MAX.to_le_bytes()));
    let mut op = spend();
    let mut r = rec(T, 1, 1);
    assert_eq!(op.apply(&ctx(0), &mut r, t.slot(D)), PASS);
    assert_eq!(u64_at(&slot(&t), 0) as i64, i64::MIN, "wrapping i64 add");
    assert_eq!((slot(&t)[32], r.op_scratch[0]), (0, 0));
    let mut r = rec(T, 500_000, 1);
    op.apply(&ctx(0), &mut r, t.slot(D));
    assert_eq!((slot(&t)[32], r.op_scratch[0]), (0, 0), "500,000 is not > 500,000");
    let mut r = rec(T, 500_001, 1);
    op.apply(&ctx(0), &mut r, t.slot(D));
    assert_eq!((slot(&t)[32], r.op_scratch[0]), (1, 1));
    let mut r = rec(T, -50, 1);
    op.apply(&ctx(0), &mut r, t.slot(D));
    assert_eq!((slot(&t)[32], r.op_scratch[0]), (1, 1), "sticky; scratch carries the flag as of this record");
}

// @spec NC-DST-CONF-005
#[test]
fn velocity_counts_wrapping_and_flags_strictly_above_25() {
    let t = with_slot(|s| s[8..16].copy_from_slice(&24u64.to_le_bytes()));
    let mut op = velocity();
    let mut r = rec(T, 1, 1);
    assert_eq!(op.apply(&ctx(1), &mut r, t.slot(D)), PASS);
    assert_eq!((u64_at(&slot(&t), 8), slot(&t)[33], r.op_scratch[1]), (25, 0, 0));
    let mut r = rec(T, 1, 1);
    op.apply(&ctx(1), &mut r, t.slot(D));
    assert_eq!((u64_at(&slot(&t), 8), slot(&t)[33], r.op_scratch[1]), (26, 1, 1));
    let t = with_slot(|s| s[8..16].copy_from_slice(&u64::MAX.to_le_bytes()));
    op.apply(&ctx(1), &mut rec(T, 1, 1), t.slot(D));
    assert_eq!(u64_at(&slot(&t), 8), 0, "wrapping u64 add");
}

// @spec NC-DST-CONF-006
#[test]
fn geo_flags_a_jump_within_60_seconds_then_updates() {
    let mut op = geo();
    let t = StateTable::new(10);
    op.apply(&ctx(2), &mut rec(T, 1, 0xAA), t.slot(D)); // first record: no rule
    assert_eq!((slot(&t)[34], u64_at(&slot(&t), 16), u64_at(&slot(&t), 24)), (0, T, 0xAA));
    op.apply(&ctx(2), &mut rec(T + 60_000_000_000, 1, 0xBB), t.slot(D)); // exactly 60 s: not < 60 s
    assert_eq!(slot(&t)[34], 0);
    assert_eq!(u64_at(&slot(&t), 24), 0xBB);
    op.apply(&ctx(2), &mut rec(T + 60_000_000_000 + 59_999_999_999, 1, 0xBB), t.slot(D)); // same geo
    assert_eq!(slot(&t)[34], 0);
    op.apply(&ctx(2), &mut rec(T + 120_000_000_000, 1, 0xCC), t.slot(D)); // 1 ns later, new geo
    assert_eq!(slot(&t)[34], 1);
    assert_eq!((u64_at(&slot(&t), 16), u64_at(&slot(&t), 24)), (T + 120_000_000_000, 0xCC));
}

// @spec NC-DST-CONF-007
#[test]
fn geo_ignores_late_records() {
    let mut op = geo();
    let t = StateTable::new(10);
    op.apply(&ctx(2), &mut rec(T, 1, 0xAA), t.slot(D));
    let before = slot(&t);
    op.apply(&ctx(2), &mut rec(T - 1, 1, 0xBB), t.slot(D));
    assert_eq!(slot(&t), before, "a late record changes neither field and skips the rule");
}

// @spec NC-DST-CONF-008
#[test]
fn geo_emits_when_any_flag_is_set() {
    let mut op = geo();
    let t = StateTable::new(10);
    assert_eq!(op.apply(&ctx(2), &mut rec(T, 1, 0xAA), t.slot(D)), PASS);
    let mut r = rec(T + 1, 1, 0xAA);
    r.op_scratch[0] = 1;
    assert_eq!(op.apply(&ctx(2), &mut r, t.slot(D)), EMIT);
    let mut r = rec(T + 2, 1, 0xAA);
    r.op_scratch[1] = 1;
    assert_eq!(op.apply(&ctx(2), &mut r, t.slot(D)), EMIT);
    assert_eq!(op.apply(&ctx(2), &mut rec(T + 3, 1, 0xAA), t.slot(D)), PASS);
    assert_eq!(op.apply(&ctx(2), &mut rec(T + 4, 1, 0xBB), t.slot(D)), EMIT, "geo jump");
}
