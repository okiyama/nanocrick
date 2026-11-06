//! Application layouts and profiles in `nc-core` (abi-design §5, §7.1, §8.1; state-design §4;
//! runtime-design §3): host validation, the record forms, the builder's id check, a pipeline over
//! an application layout and profile, and its savepoints.
mod common;
use common::*;
use nc_core::forms::{dlq_record, egress_record};
use nc_core::nc_abi::{bytemuck, dlq, layout, profile, status, OpCtx, WireRecord, NC_ABI_VERSION, NC_RECFLAG_CRC_PRESENT};
use nc_core::pipeline::*;
use nc_core::savepoint;
use nc_core::validate::{validate, ValidationCtx};
use nc_core::NcError;
use std::path::Path;

const APP_LAYOUT: u8 = 0x80;
const APP_PROFILE: u16 = 0x8000;

fn app_ctx() -> ValidationCtx {
    ValidationCtx { layout_id: APP_LAYOUT, slot_count: SLOTS, last_committed_epoch: 2 }
}

/// A data record of `layout_id` whose payload is filled from `seed`.
fn rec_of(layout_id: u8, seq: u64, domain: u32, seed: u64) -> WireRecord {
    let mut r = data(seq, domain);
    r.layout_id = layout_id;
    let mut x = seed;
    for b in r.payload.iter_mut() {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *b = (x >> 56) as u8;
    }
    r
}

// @spec NC-CORE-ABI-072, NC-CORE-ABI-027
#[test]
fn an_application_layout_is_known_only_to_the_pipeline_configured_with_it() {
    let app = app_ctx();
    assert_eq!(validate(&rec_of(APP_LAYOUT, 1, 7, 1), &app), Ok(()));
    for other in [0x81u8, 0xC0, 0xFF, 0, 6, 0x7F, 99] {
        assert_eq!(validate(&rec_of(other, 1, 7, 1), &app), Err(dlq::UNKNOWN_LAYOUT), "layout {other:#x} in an application pipeline");
    }
    for catalogue in [layout::FRAUD_AUTH, layout::LOB_ORDER, layout::ECS_COMMAND, layout::CLEARING_SETTLE] {
        assert_eq!(validate(&rec_of(catalogue, 1, 7, 1), &app), Err(dlq::LAYOUT_MISMATCH), "layout {catalogue} in an application pipeline");
    }
    // In a catalogue pipeline every application id stays unknown, as before.
    let fraud = ValidationCtx { layout_id: layout::FRAUD_AUTH, ..app };
    for id in [0x80u8, 0x81, 0xFF] {
        assert_eq!(validate(&rec_of(id, 1, 7, 1), &fraud), Err(dlq::UNKNOWN_LAYOUT), "layout {id:#x} in a fraud pipeline");
    }
}

// @spec NC-CORE-ABI-072
#[test]
fn application_records_keep_every_other_envelope_rule_in_order() {
    let app = app_ctx();
    let mut r = rec_of(APP_LAYOUT, 1, 7, 2);
    r.record_flags = NC_RECFLAG_CRC_PRESENT;
    r.record_crc32 = oracle_record_crc(&r) ^ 1;
    r.status_flag = status::POISON;
    assert_eq!(validate(&r, &app), Err(dlq::CRC_MISMATCH));
    let mut r = rec_of(APP_LAYOUT, 1, 7, 2);
    r.status_flag = status::POISON;
    r.op_scratch[2] = 1;
    assert_eq!(validate(&r, &app), Err(dlq::POISON_MARKED));
    let mut r = rec_of(APP_LAYOUT, 1, SLOTS as u32, 2);
    r.dlq_reason = 3;
    assert_eq!(validate(&r, &app), Err(dlq::RESERVED_NONZERO));
    assert_eq!(validate(&rec_of(APP_LAYOUT, 1, SLOTS as u32, 2), &app), Err(dlq::DOMAIN_OUT_OF_RANGE));
    assert_eq!(validate(&rec_of(0x81, 1, SLOTS as u32, 2), &app), Err(dlq::UNKNOWN_LAYOUT));
    // Control records still carry layout 0; an application id there is malformed.
    let mut c = checkpoint(3);
    c.layout_id = APP_LAYOUT;
    assert_eq!(validate(&c, &app), Err(dlq::MALFORMED_CONTROL));
    assert_eq!(validate(&checkpoint(3), &app), Ok(()));
    assert_eq!(validate(&checkpoint(2), &app), Err(dlq::BARRIER_REGRESSION));
}

// @spec NC-CORE-ABI-073
#[test]
fn validation_and_the_record_forms_neither_read_nor_change_the_payload() {
    for (layout_id, ctx) in [(APP_LAYOUT, app_ctx()), (layout::FRAUD_AUTH, ValidationCtx { layout_id: layout::FRAUD_AUTH, ..app_ctx() })] {
        for domain in [7u32, SLOTS as u32] {
            let zero = rec_of(layout_id, 1, domain, 0);
            let mut zero = zero;
            zero.payload = [0; 64];
            let want = validate(&zero, &ctx);
            for seed in 1..64 {
                let r = rec_of(layout_id, 1, domain, seed);
                assert_eq!(validate(&r, &ctx), want, "layout {layout_id:#x} seed {seed}");
                assert_eq!(dlq_record(&r, 0xFF, 6).payload, r.payload);
                assert_eq!(egress_record(&r).payload, r.payload);
            }
        }
    }
}

/// Counts events per key with a `Pod` view of the application slot: `count` (u64, bytes 0..7)
/// and `last_units` (u32, bytes 8..11, from payload bytes 0..3). Emits every record. It
/// declares the application profile it holds.
struct Count(u16);

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct CountSlot {
    count: u64,
    last_units: u32,
    rest: [u8; 52],
}

impl Operator for Count {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "app.count",
            abi_version: NC_ABI_VERSION,
            layout_id: APP_LAYOUT,
            profile_id: self.0,
            owned_slot_bytes: 0x0FFF,
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let units = rec.payload_u32(0);
        slot.update(|s: &mut CountSlot| {
            s.count += 1;
            s.last_units = units;
        });
        EMIT
    }
}

fn run_app(dir: &Path, profile_id: u16) -> Result<RunReport, NcError> {
    Pipeline::builder()
        .source(nc_core::pipeline::FileSource::open(&dir.join("in.bin"))?)
        .sink(nc_core::pipeline::FileSink::open(&dir.join("out.bin"))?)
        .dlq(nc_core::pipeline::FileSink::open(&dir.join("dlq.bin"))?)
        .savepoint(dir.join("sp"))
        .layout(APP_LAYOUT)
        .profile(profile_id)
        .slot_count(SLOTS)
        .operators(vec![Box::new(Count(profile_id))])
        .build()?
        .run()
}

fn app_input() -> Vec<WireRecord> {
    let mut v = vec![rec_of(APP_LAYOUT, 1, 5, 11), rec_of(0x81, 2, 5, 12), rec_of(layout::FRAUD_AUTH, 3, 5, 13), rec_of(APP_LAYOUT, 4, 5, 14)];
    v.push(checkpoint(1));
    v.push(rec_of(APP_LAYOUT, 6, 9, 15));
    v.push(eos());
    v
}

// @spec NC-CORE-ABI-072, NC-CORE-ABI-073, NC-CORE-RT-046
#[test]
fn a_pipeline_runs_an_application_layout_and_profile_end_to_end() {
    let dir = tmpdir("app-run");
    let input = app_input();
    write_records(&dir.join("in.bin"), &input);
    let r = run_app(&dir, APP_PROFILE).unwrap();
    assert_eq!((r.records_in, r.records_out, r.records_dlq, r.records_control, r.epochs_committed), (7, 3, 2, 2, 1));
    let out = read_records(&dir.join("out.bin"));
    for (e, i) in out.iter().zip([0usize, 3, 5]) {
        assert_eq!(e.payload, input[i].payload, "egress keeps the payload of record {i}");
        assert_eq!(e.status_flag, status::ALERT);
    }
    let dl = read_records(&dir.join("dlq.bin"));
    assert_eq!(dl.iter().map(|d| (d.sequence_id, d.dlq_reason, d.dlq_op_index)).collect::<Vec<_>>(), [(2, dlq::UNKNOWN_LAYOUT, 0xFF), (3, dlq::LAYOUT_MISMATCH, 0xFF)]);
    assert_eq!(dl[0].payload, input[1].payload);
    // The savepoint of epoch 1 holds slot 5 after two counted records; the last record (slot 9)
    // came after the barrier.
    let file = std::fs::read(dir.join("sp.a")).unwrap();
    let slot5 = &file[4096 + 5 * 64..4096 + 6 * 64];
    assert_eq!(u64::from_le_bytes(slot5[0..8].try_into().unwrap()), 2);
    assert_eq!(&slot5[8..12], &input[3].payload[0..4]);
    assert!(slot5[12..].iter().all(|&b| b == 0), "bytes outside the operator's view stay zero");
}

// @spec NC-CORE-STATE-053
#[test]
fn savepoints_carry_the_application_profile_and_restore_compares_it() {
    let dir = tmpdir("app-profile");
    write_records(&dir.join("in.bin"), &app_input());
    run_app(&dir, APP_PROFILE).unwrap();
    let h = savepoint::verify(&dir.join("sp.a")).unwrap();
    assert_eq!((h.profile_id, h.epoch_id), (APP_PROFILE, 1));
    assert!(savepoint::inspect(&dir.join("sp.a")).unwrap().contains("32768"));
    // The same profile restores and finishes the stream; another one is a configuration error.
    let again = run_app(&dir, APP_PROFILE).unwrap();
    assert_eq!((again.records_in, again.last_epoch), (2, 1));
    let e = run_app(&dir, APP_PROFILE + 1).unwrap_err();
    assert_eq!((e.code, e.exit_code), ("NC-E-SAVEPOINT-CONFIG", 78));
}

struct Declares(u8, u16, u64);

impl Operator for Declares {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "declares",
            abi_version: NC_ABI_VERSION,
            layout_id: self.0,
            profile_id: self.1,
            owned_slot_bytes: self.2,
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        PASS
    }
}

fn build_with(layout_id: u8, profile_id: u16, ops: Vec<Box<dyn Operator>>) -> Result<Pipeline, NcError> {
    let dir = tmpdir("app-build");
    write_records(&dir.join("in.bin"), &[eos()]);
    Pipeline::builder()
        .source(nc_core::pipeline::FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(nc_core::pipeline::FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(nc_core::pipeline::FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .layout(layout_id)
        .profile(profile_id)
        .slot_count(SLOTS)
        .operators(ops)
        .build()
}

// @spec NC-CORE-RT-005
#[test]
fn layout_and_profile_ids_outside_the_catalogue_and_application_ranges_are_usage_errors() {
    for (l, p) in [(0u8, 1u16), (6, 1), (0x7F, 1), (1, 0), (1, 5), (1, 0x7FFF), (0x80, 0), (0, 0x8000)] {
        let e = build_with(l, p, vec![Box::new(Declares(l, p, 0xFF))]).err().unwrap_or_else(|| panic!("layout {l:#x} profile {p:#x} built"));
        assert_eq!((e.code, e.exit_code), ("NC-E-USAGE", 64), "layout {l:#x} profile {p:#x}");
    }
    for (l, p) in [(1u8, 1u16), (5, 4), (0x80, 0x8000), (0xFF, 0xFFFF), (1, 0x8000), (0x80, 1)] {
        assert!(build_with(l, p, vec![Box::new(Declares(l, p, 0xFF))]).is_ok(), "layout {l:#x} profile {p:#x}");
    }
    // The id check comes before the build-time configuration checks (exit 78).
    let overlapping: Vec<Box<dyn Operator>> = vec![Box::new(Declares(6, 1, 0xFF)), Box::new(Declares(6, 1, 0xFF))];
    assert_eq!(build_with(6, 1, overlapping).err().unwrap().code, "NC-E-USAGE");
    let mismatched: Vec<Box<dyn Operator>> = vec![Box::new(Declares(0x81, 0x8000, 0xFF))];
    assert_eq!(build_with(0x80, 0x8000, mismatched).err().unwrap().code, "NC-E-PROFILE-MISMATCH");
    let _ = profile::ACCOUNT;
}
