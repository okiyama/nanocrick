//! The conformance application chain `tally.count`, `tally.limit` (conformance-design §3.4) in its
//! native and Tier-1 C forms, the `nc-rust` CLI over application ids (runtime-design §7), and the
//! `A1` artifacts against an oracle that replays the stream sequentially.
mod common;
use common::*;
use nc_core::forms::{dlq_record, egress_record};
use nc_core::nc_abi::{bytemuck, dlq, status, OpCtx, WireRecord};
use nc_core::pipeline::{Operator, DROP, EMIT, PASS, REJECT};
use nc_core::savepoint::{image, CommitHeader};
use nc_core::state::StateTable;
use nc_core::validate::{validate, ValidationCtx};
use std::process::Command;

const D: u32 = 3;
const IMPLS: [bool; 2] = [false, true];

fn op(name: &str, c_ffi: bool) -> Box<dyn Operator> {
    nc_cli::operator_by_name(name, c_ffi).unwrap_or_else(|| panic!("{name} (c_ffi {c_ffi}) is not registered"))
}

fn ctx(i: u32) -> OpCtx {
    OpCtx { epoch_id: 0, op_index: i, op_count: 2, abi_version: 1, _reserved: 0 }
}

fn event(category: u16, amount: i64, units: u32, tag: u16) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = 1;
    r.timestamp_ns = 1;
    r.domain_id = D;
    r.status_flag = status::NORMAL;
    r.layout_id = 0x80;
    r.category_code = category;
    r.primary_value = amount;
    r.payload = [0x5A; 64];
    r.set_payload_u32(0, units);
    r.set_payload_u16(5, tag);
    r
}

fn slot(t: &StateTable) -> [u8; 64] {
    t.read_slot(D)
}

// @spec NC-DST-CONF-030
#[test]
fn the_tally_chain_declares_its_ids_masks_and_algebra_natively_and_in_c() {
    for c in IMPLS {
        let (a, b) = (op("tally.count", c).info(), op("tally.limit", c).info());
        assert_eq!((a.name, b.name), ("tally.count", "tally.limit"), "c_ffi {c}");
        for i in [a, b] {
            assert_eq!((i.layout_id, i.profile_id, i.abi_version), (0x80, 0x8000, 1), "c_ffi {c}");
        }
        assert_eq!((a.owned_slot_bytes, a.owned_scratch_bytes), (0xFFFF, 0x1), "c_ffi {c}");
        assert_eq!((b.owned_slot_bytes, b.owned_scratch_bytes), (0x7F_0000, 0x0), "c_ffi {c}");
        assert_eq!((a.algebra.associative, a.algebra.commutative, a.algebra.sticky_only), (true, true, false), "c_ffi {c}");
        assert_eq!((b.algebra.associative, b.algebra.commutative, b.algebra.sticky_only), (false, false, false), "c_ffi {c}");
    }
}

// @spec NC-DST-CONF-031
#[test]
fn tally_count_rejects_counts_flags_and_drops() {
    for c in IMPLS {
        let t = StateTable::new(10);
        let mut count = op("tally.count", c);
        let mut r = event(0, 50, 1, 1);
        assert_eq!(count.apply(&ctx(0), &mut r, t.slot(D).with_owned(0xFFFF)), REJECT, "c_ffi {c}");
        assert_eq!((slot(&t), r.op_scratch), ([0; 64], [0; 16]), "REJECT writes nothing (c_ffi {c})");
        let mut r = event(1, 10_000, 1, 1);
        assert_eq!(count.apply(&ctx(0), &mut r, t.slot(D).with_owned(0xFFFF)), PASS);
        assert_eq!((t.slot(D).get_u64(0), t.slot(D).get_i64(8), r.op_scratch[0]), (1, 10_000, 0), "10,000 is not > 10,000 (c_ffi {c})");
        let mut r = event(2, 1, 1, 1);
        assert_eq!(count.apply(&ctx(0), &mut r, t.slot(D).with_owned(0xFFFF)), DROP, "count-only (c_ffi {c})");
        assert_eq!((t.slot(D).get_u64(0), t.slot(D).get_i64(8), r.op_scratch[0]), (2, 10_001, 1), "c_ffi {c}");
        let mut r = event(3, -5, 1, 1);
        assert_eq!(count.apply(&ctx(0), &mut r, t.slot(D).with_owned(0xFFFF)), PASS);
        assert_eq!((t.slot(D).get_i64(8), r.op_scratch[0]), (9_996, 0), "c_ffi {c}");
        // Wrapping arithmetic at both fields' widths.
        t.slot(D).set_u64(0, u64::MAX);
        t.slot(D).set_i64(8, i64::MAX);
        let mut r = event(1, 1, 1, 1);
        count.apply(&ctx(0), &mut r, t.slot(D).with_owned(0xFFFF));
        assert_eq!((t.slot(D).get_u64(0), t.slot(D).get_i64(8), r.op_scratch[0]), (0, i64::MIN, 0), "c_ffi {c}");
        assert!(slot(&t)[16..].iter().all(|&b| b == 0), "tally.count writes only bytes 0..15 (c_ffi {c})");
    }
}

// @spec NC-DST-CONF-032
#[test]
fn tally_limit_keeps_the_maximum_and_the_tag_and_emits_on_the_first_crossing_or_an_alert() {
    for c in IMPLS {
        let t = StateTable::new(10);
        let mut limit = op("tally.limit", c);
        let s = || t.slot(D).with_owned(0x7F_0000);
        let mut r = event(1, 0, 500, 0xBEEF);
        assert_eq!(limit.apply(&ctx(1), &mut r, s()), PASS, "c_ffi {c}");
        assert_eq!((t.slot(D).get_u32(16), t.slot(D).get_u8(20), t.slot(D).get_u16(21)), (500, 0, 0xBEEF), "c_ffi {c}");
        let mut r = event(1, 0, 400, 0x0102);
        r.op_scratch[0] = 1;
        assert_eq!(limit.apply(&ctx(1), &mut r, s()), EMIT, "first crossing (c_ffi {c})");
        assert_eq!((t.slot(D).get_u32(16), t.slot(D).get_u8(20), t.slot(D).get_u16(21)), (500, 1, 0x0102), "c_ffi {c}");
        let mut r = event(1, 0, 64_999, 7);
        r.op_scratch[0] = 1;
        assert_eq!(limit.apply(&ctx(1), &mut r, s()), PASS, "already over, no alert (c_ffi {c})");
        let mut r = event(1, 0, 65_000, 8);
        assert_eq!(limit.apply(&ctx(1), &mut r, s()), EMIT, "units alert (c_ffi {c})");
        assert_eq!((t.slot(D).get_u32(16), t.slot(D).get_u16(21)), (65_000, 8), "c_ffi {c}");
        let b = slot(&t);
        assert!(b[..16].iter().chain(&b[23..]).all(|&x| x == 0), "tally.limit writes only bytes 16..22 (c_ffi {c})");
    }
}

/// `nc-rust run` over `recs` with the tally chain; `extra` adds flags.
fn tally_run(d: &RunDir, partition: &str, extra: &[&str]) -> std::process::Output {
    let mut a = d.run_args(partition, &[]);
    let set = |a: &mut Vec<String>, flag: &str, v: &str| {
        let i = a.iter().position(|x| x == flag).unwrap();
        a[i + 1] = v.to_string();
    };
    set(&mut a, "--profile", "32768");
    set(&mut a, "--layout", "128");
    set(&mut a, "--slots", "2000");
    set(&mut a, "--operators", "tally.count,tally.limit");
    a.extend(extra.iter().map(|s| s.to_string()));
    Command::new(EXE).args(a).output().unwrap()
}

/// Replays `recs` sequentially from the definitions alone: host validation and record forms
/// from `nc-core`, the tally rules written out here, a commit image at every CHECKPOINT.
/// Returns (egress, DLQ, the image of the last committed epoch).
fn oracle(recs: &[WireRecord]) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    const SLOTS: u64 = 2000;
    let mut state = vec![[0u8; 64]; SLOTS as usize];
    let (mut egress, mut dl) = (Vec::<WireRecord>::new(), Vec::<WireRecord>::new());
    let mut last_epoch = 0;
    let mut export = Vec::new();
    for (i, r) in recs.iter().enumerate() {
        let vctx = ValidationCtx { layout_id: 0x80, slot_count: SLOTS, last_committed_epoch: last_epoch };
        if let Err(reason) = validate(r, &vctx) {
            dl.push(dlq_record(r, 0xFF, reason));
            continue;
        }
        match r.status_flag {
            status::END_OF_STREAM => break,
            status::CHECKPOINT => {
                last_epoch = r.sequence_id;
                let t = StateTable::new(SLOTS);
                t.load(&state.concat());
                let h = CommitHeader {
                    epoch_id: r.sequence_id,
                    ingress_record_offset: i as u64 + 1,
                    egress_record_offset: egress.len() as u64,
                    dlq_record_offset: dl.len() as u64,
                    barrier_timestamp_ns: r.timestamp_ns,
                    slab_write_offset: 0,
                };
                export = image(&t, 0x8000, &h);
                continue;
            }
            status::TICK => continue,
            _ => {}
        }
        let s = &mut state[r.domain_id as usize];
        if r.category_code == 0 {
            dl.push(dlq_record(r, 0, dlq::OPERATOR_REJECT));
            continue;
        }
        let count = u64::from_le_bytes(s[0..8].try_into().unwrap()).wrapping_add(1);
        let sum = i64::from_le_bytes(s[8..16].try_into().unwrap()).wrapping_add(r.primary_value);
        s[0..8].copy_from_slice(&count.to_le_bytes());
        s[8..16].copy_from_slice(&sum.to_le_bytes());
        let crossed = sum > 10_000;
        if r.category_code == 2 {
            continue;
        }
        let units = u32::from_le_bytes(r.payload[0..4].try_into().unwrap());
        let tag = [r.payload[5], r.payload[6]];
        let max = u32::from_le_bytes(s[16..20].try_into().unwrap());
        if units > max {
            s[16..20].copy_from_slice(&units.to_le_bytes());
        }
        s[21..23].copy_from_slice(&tag);
        let emit = if crossed && s[20] == 0 {
            s[20] = 1;
            true
        } else {
            units >= 65_000
        };
        if emit {
            egress.push(egress_record(r));
        }
    }
    let bytes = |v: &[WireRecord]| bytemuck::cast_slice::<WireRecord, u8>(v).to_vec();
    (bytes(&egress), bytes(&dl), export)
}

// @spec NC-DST-CONF-031, NC-DST-CONF-032, NC-DST-CONF-034, NC-CORE-RT-047
#[test]
fn a1_gives_the_oracle_bytes_natively_and_in_c_in_both_partitions() {
    let a1 = nc_datagen::a1();
    let want = oracle(&a1);
    assert!(!want.0.is_empty() && !want.1.is_empty(), "A1 emits and dead-letters");
    for (p, imp) in [("2", "native"), ("1,1", "native"), ("2", "c-ffi"), ("1,1", "c-ffi")] {
        let d = RunDir::new("a1", &a1);
        let o = tally_run(&d, p, &["--operator-impl", imp, "--batch", "7", "--ring", "2"]);
        assert!(o.status.success(), "{p} {imp}: {}", String::from_utf8_lossy(&o.stderr));
        let line = stop_line(&o);
        assert_eq!(json_field(&line, "epochs_committed").as_deref(), Some("4"), "{line}");
        let got = d.artifacts();
        assert!(got.0 == want.0, "egress differs from the oracle ({p} {imp})");
        assert!(got.1 == want.1, "DLQ differs from the oracle ({p} {imp})");
        assert!(got.2 == want.2, "export differs from the oracle ({p} {imp})");
    }
}

// @spec NC-CORE-RT-044, NC-CORE-RT-045, NC-CORE-RT-047
#[test]
fn the_cli_accepts_application_ids_and_rejects_ids_outside_both_ranges() {
    let d = RunDir::new("ids", &nc_datagen::a1()[..10]);
    let code = |flag: &str, v: &str| {
        let mut a = d.run_args("1,1", &[]);
        let set = |a: &mut Vec<String>, f: &str, v: &str| {
            let i = a.iter().position(|x| x == f).unwrap();
            a[i + 1] = v.to_string();
        };
        set(&mut a, "--profile", "32768");
        set(&mut a, "--layout", "128");
        set(&mut a, "--slots", "2000");
        set(&mut a, "--operators", "tally.count,tally.limit");
        set(&mut a, flag, v);
        let o = Command::new(EXE).args(a).output().unwrap();
        (o.status.code(), json_field(&stop_line(&o), "code").unwrap_or_default())
    };
    for (flag, v) in [
        ("--layout", "127"),
        ("--layout", "256"),
        ("--layout", "0x80"),
        ("--layout", "+128"),
        ("--layout", "0128"),
        ("--profile", "32767"),
        ("--profile", "65536"),
        ("--profile", "4"),
        ("--profile", "+32768"),
        ("--profile", "032768"),
    ] {
        assert_eq!(code(flag, v), (Some(64), "NC-E-USAGE".to_string()), "{flag} {v}");
    }
    // In range but not what the tally operators declare: a configuration error, not a usage error.
    assert_eq!(code("--layout", "255"), (Some(78), "NC-E-PROFILE-MISMATCH".to_string()));
    assert_eq!(code("--profile", "65535"), (Some(78), "NC-E-PROFILE-MISMATCH".to_string()));
    assert_eq!(code("--layout", "128"), (Some(0), "NC-OK".to_string()));
}
