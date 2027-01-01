// lane: run-assemble
//! `assemble`, `check_images` and the run constants through the public interface. The behaviour that needs no
//! other lane's code is tested beside the code, in `src/run/*_tests.rs`.

use nanocrick::savepoint::{image, CommitHeader, FsStorage};
use nanocrick::{FileSink, FileSource, NcError, RunReport, SavepointHeader, StateTable, WireRecord};
use nc_abi::{bytemuck, bytemuck::Zeroable, status};
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use nc_gym_card::run::{assemble, check_images, run_constants, run_tag, start, Expected, Images, NoWrappers, Options, Seams, Topology, Verdict, Wrappers};
use nc_gym_card::settle::Settlement;
use nc_gym_card::wire::record::{account_open, checkpoint, end_of_stream, seal, tick};
use nc_gym_card::wire::{Leg, RunConstants, RunParams, DAY_NS};
use nc_gym_card::world::params::{HoldParams, LateFeeParams, LimitParams};
use nc_gym_card::world::{ActivityClass, Behaviour, Category, Derivation, LimitBand, Manifest, PayerClass, PaymentParams, RecordCounts, Rules, WorldCounts, WorldParams};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::Arc;

/// 2028-01-01.
const START_DAY: u32 = 21_184;
/// A base in a directory that does not exist.
const BASE: &str = "/run-assemble/no-such-directory/sp";

/// `A = 3`, two days of one month, `N = 2`, `I = 2`: AUTH 1 to 3, LEDGER 4 to 6, STATEMENT 7 to 9, APPROVAL 10 to 15.
/// The lines `statements_per_account` and `slot_count` are wrong on purpose.
fn manifest() -> Manifest {
    Manifest {
        generator_version: 1,
        params: WorldParams {
            rules: Rules::V1,
            seed: 7,
            accounts: 3,
            start_date: START_DAY,
            end_date: START_DAY + 1,
            settlement_period_s: 3_600,
            approvals_per_account: 2,
            issuers: 2,
            merchants: 5,
            limit_bands: vec![LimitBand { weight: 1, low: 10_000, high: 10_000 }],
            limit_step: 10_000,
            cycle_day_min: 1,
            cycle_day_max: 28,
            activity_classes: vec![ActivityClass { weight: 1, rate: 1_000 }],
            candidates_per_day: 24,
            hour_weights: vec![1; 24],
            burst_permille: 0,
            burst_size_min: 2,
            burst_size_max: 2,
            burst_gap_max_s: 1,
            categories: vec![Category { code: 5_411, weight: 1, low: 1, high: 100 }],
            submission_step_s: 900,
            clearing_lag_weights: vec![1],
            prompt_permille: 0,
            prompt_max_s: 60,
        },
        statements_per_account: 9,
        slot_count: 999,
        records: RecordCounts::default(),
        world: WorldCounts::default(),
        ingress_bytes: 0,
        ingress_sha256: [0; 32],
        derivation: Derivation::None,
    }
}

/// [`manifest`] under rules version 2: the same parameters, and the payment settings that version always has.
fn manifest_2() -> Manifest {
    under(Rules::V2(payments()))
}

/// [`manifest`] under rules version 3 with these late fee amounts.
fn manifest_3(late_fee_first: u32, late_fee_repeat: u32) -> Manifest {
    under(Rules::V3(payments(), LateFeeParams { late_fee_first, late_fee_repeat }))
}

/// [`manifest`] under rules version 4 with these late fee amounts and this term of a hold.
fn manifest_4(late_fee_first: u32, late_fee_repeat: u32, hold_days: u32) -> Manifest {
    under(Rules::V4(payments(), LateFeeParams { late_fee_first, late_fee_repeat }, HoldParams { hold_days, uncleared_permille: 10 }))
}

fn manifest_5() -> Manifest {
    let Rules::V4(payments, fees, holds) = manifest_4(3_000, 4_100, 7).params.rules else { unreachable!() };
    under(Rules::V5(payments, fees, holds, LimitParams::default()))
}

fn under(rules: Rules) -> Manifest {
    let mut m = manifest();
    m.params.rules = rules;
    m
}

fn payments() -> PaymentParams {
    PaymentParams {
        payer_classes: vec![PayerClass { behaviour: Behaviour::Full, weight: 1 }],
        payment_lead_weights: vec![1],
        payment_late_max_days: 10,
        payment_stop_max: 6,
        payment_over_max: 20_000,
        payment_split_permille: 100,
        payment_edge_permille: 100,
    }
}

/// The rules versions this program has no rules for: both neighbours of the known ones, and far away.
const UNKNOWN: [u32; 4] = [0, 6, 99, u32::MAX];

fn manifest_of(rules_version: u32) -> Manifest {
    let mut m = manifest();
    m.params.rules = Rules::of(rules_version);
    m
}

fn first_eight(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[..8].try_into().unwrap())
}

/// The default world's manifest as `world-design.md` §6.1 prints it.
const PRINTED: &str = "\
format = 1
kind = well-formed
generator_version = 1
rules_version = 1
seed = 4341524459454152
accounts = 1000
start_date = 2028-01-01
end_date = 2028-01-31
settlement_period_s = 3600
approvals_per_account = 256
issuers = 4
merchants = 500
limit_bands = 40:50000:150000,40:160000:800000,20:810000:2500000
limit_step = 10000
cycle_day_min = 1
cycle_day_max = 28
activity_classes = 60:300,30:1200,10:4000
candidates_per_day = 24
hour_weights = 1,1,1,1,1,2,4,8,10,10,10,12,16,14,10,10,12,16,18,16,12,8,5,3
burst_permille = 5
burst_size_min = 2
burst_size_max = 20
burst_gap_max_s = 90
categories = 5411:30:500:20000,5812:22:800:12000,5541:12:1500:9000,5999:12:500:25000,4111:10:200:1000,4899:8:500:6000,5732:4:2000:150000,4511:2:8000:120000
submission_step_s = 900
clearing_lag_weights = 55,30,10,3,2
prompt_permille = 20
prompt_max_s = 600
statements_per_account = 1
slot_count = 259001
records_total = 81955
records_account_open = 1000
records_auth_decide = 30131
records_auth_record = 30131
records_clearing = 19915
records_tick = 745
records_checkpoint = 32
records_end_of_stream = 1
records_other = 0
requests = 30131
requests_expected_approved = 20734
requests_expected_declined = 9397
clearings = 19915
clearings_beyond_range = 819
ingress_bytes = 10490240
ingress_sha256 = d55d63687c64e00bbf8bf71dc135bbacb0e59ee2b9c81198e206e9844a4597b2
identity = a2da5c64d2e904dbdb296c92de9fc20db6baf87cac294cb31644be7e5d8a37fb
";

// ---------------------------------------------------------------- the run constants

// @spec NC-GYM-CARD-ENGINE-RUN-005
#[test]
fn the_run_tag_of_a_manifest_comes_from_the_hash_of_its_lines_before_the_last() {
    let hash = Sha256::digest(&PRINTED.as_bytes()[..PRINTED.find("identity = ").unwrap()]);
    let parsed = Manifest::parse(PRINTED.as_bytes()).unwrap();
    assert_eq!(run_tag(&parsed), first_eight(&hash));
    // The same value, computed once with another program.
    assert_eq!(run_tag(&parsed), 0xdb04_e9d2_645c_daa2);
}

// @spec NC-GYM-CARD-ENGINE-RUN-002, NC-GYM-CARD-ENGINE-RUN-003, NC-GYM-CARD-ENGINE-RUN-098
#[test]
fn the_run_constants_come_from_the_parameters_and_not_from_the_derived_lines() {
    let mut m = manifest();
    let c = run_constants(&m).unwrap();
    let want = RunParams { accounts: 3, start_day: START_DAY, days: 2, approvals: 2, issuers: 2, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: run_tag(&m) };
    assert_eq!(*c.params(), want);
    assert_eq!((c.statements(), c.slot_count()), (1, 16));
    // 2028-01-31 to 2028-03-01: 31 days that touch three months.
    m.params.start_date = START_DAY + 30;
    m.params.end_date = START_DAY + 60;
    let c = run_constants(&m).unwrap();
    assert_eq!((c.params().days, c.statements(), c.slot_count()), (31, 3, 1 + 3 * (2 + 3 + 2)));
}

/// A manifest of each rules version that has rules, in their order.
fn known() -> [Manifest; 5] {
    [manifest(), manifest_2(), manifest_3(3_000, 4_100), manifest_4(3_000, 4_100, 7), manifest_5()]
}

// @spec NC-GYM-CARD-ENGINE-RUN-149
#[test]
fn parameters_the_rules_refuse_give_the_manifest_error() {
    type Edit = fn(&mut WorldParams);
    let refused: [(&str, Edit); 10] = [
        ("A = 0", |p| p.accounts = 0),
        ("START_DAY = 0", |p| (p.start_date, p.end_date) = (0, 1)),
        ("START_DAY = 60,001", |p| (p.start_date, p.end_date) = (60_001, 60_002)),
        ("DAYS = 0", |p| p.end_date = p.start_date - 1),
        ("DAYS = 3,661", |p| p.end_date = p.start_date + 3_660),
        ("N = 0", |p| p.approvals_per_account = 0),
        ("N = 65,536", |p| p.approvals_per_account = 65_536),
        ("I = 0", |p| p.issuers = 0),
        ("I = 65,536", |p| p.issuers = 65_536),
        // 1 + 65,535 × (2 + 1 + 65,534) is 2^32, one above the limit.
        ("slot_count", |p| (p.accounts, p.approvals_per_account) = (65_535, 65_534)),
    ];
    for ((what, edit), mut m) in refused.into_iter().flat_map(|r| known().map(|m| (r, m))) {
        edit(&mut m.params);
        let e = run_constants(&m).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("CARD-E-MANIFEST", 65), "{what}: {e}");
        // `assemble` has no check of its own, so it gives the same refusal, and before it calls the tick function.
        assert_eq!(refusal_of_assemble(&m, &Options::default()), ("CARD-E-MANIFEST", 65, 0), "{what}");
    }
    let accepted: [(&str, Edit); 5] = [
        ("START_DAY = 1", |p| (p.start_date, p.end_date) = (1, 1)),
        ("START_DAY = 60,000", |p| (p.start_date, p.end_date) = (60_000, 60_000)),
        ("DAYS = 3,660", |p| p.end_date = p.start_date + 3_659),
        ("N and I = 65,535", |p| (p.approvals_per_account, p.issuers) = (65_535, 65_535)),
        // 1 + 69,762 × (2 + 1 + 61,563) is 2^32 − 3; no two-day range gives the two values between.
        ("slot_count", |p| (p.accounts, p.approvals_per_account) = (69_762, 61_563)),
    ];
    for ((what, edit), mut m) in accepted.into_iter().flat_map(|a| known().map(|m| (a, m))) {
        edit(&mut m.params);
        assert!(run_constants(&m).is_ok(), "{what}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-149
#[test]
fn a_late_fee_amount_or_a_term_that_the_rules_refuse_gives_the_manifest_error_and_its_name() {
    for (m, name) in [
        (manifest_4(65_536, 65_536, 0), "LATE_FEE_FIRST"),
        (manifest_4(65_535, 65_536, 0), "LATE_FEE_REPEAT"),
        (manifest_4(65_535, 65_535, 0), "HOLD_DAYS"),
        (manifest_4(0, 0, 3_661), "HOLD_DAYS"),
        (manifest_4(0, 0, u32::MAX), "HOLD_DAYS"),
    ] {
        let e = run_constants(&m).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("CARD-E-MANIFEST", 65), "{e}");
        assert!(e.detail.contains(&format!("{name} must lie in")), "{name}: {e}");
        assert_eq!(refusal_of_assemble(&m, &Options::default()), ("CARD-E-MANIFEST", 65, 0), "{name}");
    }
}

/// The two amounts differ, and no value is a default or that of its neighbour.
// @spec NC-GYM-CARD-ENGINE-RUN-200, NC-GYM-CARD-ENGINE-RUN-205
#[test]
fn the_late_fee_amounts_and_the_term_of_a_hold_come_from_the_manifest_from_the_version_on_that_has_them() {
    let of = |m: &Manifest| {
        let c = run_constants(m).unwrap();
        (c.late_fees().map(|fees| (fees.first, fees.repeat)), c.hold_days())
    };
    assert_eq!(of(&manifest()), (None, None));
    assert_eq!(of(&manifest_2()), (None, None));
    assert_eq!(of(&manifest_3(1_234, 567)), (Some((1_234, 567)), None));
    for hold_days in [1, 9, 3_660] {
        assert_eq!(of(&manifest_4(1_234, 567, hold_days)), (Some((1_234, 567)), Some(hold_days)));
    }
}

/// Between the ends of what the reader accepts and those of the rules nothing is left that only the run constants refuse
/// (`engine-design.md` §5.1): the version is the one exception.
// @spec NC-GYM-CARD-ENGINE-RUN-037
#[test]
fn every_manifest_the_reader_accepts_at_a_known_version_gives_run_constants_also_at_the_ends_of_its_ranges() {
    type Edit = fn(&mut WorldParams);
    let ends: [(&str, Edit); 8] = [
        ("as it is", |_| ()),
        ("the first day", |p| (p.start_date, p.end_date) = (10_957, 10_957)),
        ("the last day", |p| (p.start_date, p.end_date) = (47_481, 47_481)),
        ("the longest range", |p| p.end_date = p.start_date + 3_659),
        ("the fewest", |p| (p.accounts, p.approvals_per_account, p.issuers) = (1, 1, 1)),
        ("the most approvals and issuers", |p| (p.approvals_per_account, p.issuers) = (65_535, 65_535)),
        ("the most slots", |p| (p.accounts, p.approvals_per_account) = (69_762, 61_563)),
        ("the most accounts", |p| (p.accounts, p.approvals_per_account) = (1_073_741_823, 1)),
    ];
    for (what, edit) in ends {
        for mut m in known().into_iter().chain([manifest_4(0, 65_535, 1), manifest_4(65_535, 0, 3_660)]) {
            edit(&mut m.params);
            (m.statements_per_account, m.slot_count) = (m.params.statements_per_account(), m.params.slot_count());
            let read = Manifest::parse(&m.to_bytes()).unwrap_or_else(|e| panic!("{what}, version {}: {e}", m.rules_version()));
            assert!(run_constants(&read).is_ok(), "{what}, version {}", m.rules_version());
        }
    }
    // One step past each end the reader refuses by itself.
    let beyond: [(&str, Edit); 5] = [
        ("the day before the first", |p| (p.start_date, p.end_date) = (10_956, 10_957)),
        ("the day after the last", |p| (p.start_date, p.end_date) = (47_481, 47_482)),
        ("a day more than the longest", |p| p.end_date = p.start_date + 3_660),
        ("no approvals", |p| p.approvals_per_account = 0),
        ("too many slots", |p| (p.accounts, p.approvals_per_account) = (65_535, 65_534)),
    ];
    for (what, edit) in beyond {
        for mut m in known() {
            edit(&mut m.params);
            assert!(Manifest::parse(&m.to_bytes()).is_err(), "{what}, version {}", m.rules_version());
        }
    }
    for m in [manifest_4(65_536, 0, 1), manifest_4(0, 65_536, 1), manifest_4(0, 0, 0), manifest_4(0, 0, 3_661)] {
        assert!(Manifest::parse(&m.to_bytes()).is_err(), "{:?}", m.params.rules);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-146
#[test]
fn a_rules_version_without_rules_gives_the_manifest_error() {
    for version in UNKNOWN {
        let e = run_constants(&manifest_of(version)).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("CARD-E-MANIFEST", 65), "{version}: {e}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-143
#[test]
fn the_run_constants_of_the_two_versions_differ_in_the_version_and_the_tag_alone() {
    let (one, two) = (run_constants(&manifest()).unwrap(), run_constants(&manifest_2()).unwrap());
    assert_eq!((one.rules_version(), two.rules_version()), (1, 2));
    assert_ne!(one.run_tag(), two.run_tag());
    assert_eq!(*two.params(), RunParams { rules_version: 2, run_tag: run_tag(&manifest_2()), ..*one.params() });
    assert_eq!(two.slot_count(), one.slot_count());
}

// ---------------------------------------------------------------- the signatures

/// The text between `open` and `close` after `from`, without comments and with single spaces.
fn section(source: &str, from: &str, open: char, close: &str) -> String {
    let rest = &source[source.find(from).unwrap_or_else(|| panic!("{from} is missing"))..];
    let rest = &rest[rest.find(open).unwrap() + 1..];
    let body = &rest[..rest.find(close).unwrap()];
    let lines = body.lines().map(str::trim).filter(|l| !l.starts_with("//"));
    lines.flat_map(str::split_whitespace).collect::<Vec<_>>().join(" ").trim_end_matches(',').to_string()
}

// @spec NC-GYM-CARD-ENGINE-RUN-004
#[test]
fn no_parameter_but_the_manifest_or_the_run_directory_carries_a_run_constant() {
    let (assemble, images) = (include_str!("../src/run/assemble.rs"), include_str!("../src/run/images.rs"));
    let (start, options) = (include_str!("../src/run/start.rs"), include_str!("../src/run/options.rs"));
    let parameters = |source, name| section(source, &format!("pub fn {name}<"), '(', ") ->");
    assert_eq!(
        parameters(assemble, "assemble"),
        "manifest: &Manifest, options: &Options, base: &Path, seams: Seams<S, E, D, St>, wrap_tick: F"
    );
    assert_eq!(parameters(images, "check_images"), "storage: &mut St, base: &Path, manifest: &Manifest, ingress: &mut dyn Source");
    assert_eq!(parameters(start, "start"), "dir: &Path, options: &Options, expected: &Expected, wrappers: &mut W");
    let fields = |source, name| section(source, &format!("pub struct {name}"), '{', "\n}");
    assert_eq!(fields(assemble, "Seams"), "pub source: S, pub egress: E, pub dlq: D, pub storage: St");
    assert_eq!(
        fields(options, "Options"),
        "pub topology: Topology, pub stop_at_epoch: Option<u64>, pub apply_version: Option<u32>, pub unchecked_change: bool"
    );
    assert_eq!(
        fields(options, "Topology"),
        "pub partition: Option<Vec<usize>>, pub batch_size: Option<usize>, pub ring_capacity: Option<usize>, pub verify_ownership: bool"
    );
    assert_eq!(fields(options, "Expected"), "pub last_epoch: Option<u64>, pub egress_records: Option<u64>, pub dead_letters: Option<u64>");
}

// ---------------------------------------------------------------- assemble

fn sim_seams(world: &SimWorld, records: Vec<WireRecord>) -> Seams<SimSource, SimSink, SimSink, SimStorage> {
    Seams {
        source: SimSource::new(world, records.into()),
        egress: SimSink::new(world, SinkKind::Egress),
        dlq: SimSink::new(world, SinkKind::Dlq),
        storage: SimStorage::new(world),
    }
}

/// One TICK, the CHECKPOINT of epoch 1 and the end.
fn shortest_stream() -> Vec<WireRecord> {
    let at = u64::from(START_DAY) * DAY_NS;
    let control = |status_flag, sequence_id, timestamp_ns| {
        let mut r = WireRecord::zeroed();
        r.status_flag = status_flag;
        r.sequence_id = sequence_id;
        r.timestamp_ns = timestamp_ns;
        r
    };
    vec![control(status::TICK, 1, at), control(status::CHECKPOINT, 1, at + 1), control(status::END_OF_STREAM, 0, at + 2)]
}

fn run_in(world: &SimWorld, m: &Manifest, records: Vec<WireRecord>) -> RunReport {
    assemble(m, &Options::default(), Path::new(BASE), sim_seams(world, records), Ok).unwrap().run().unwrap()
}

/// Code name and exit code with which `assemble` refuses, and how often it called the tick function.
fn refusal_of_assemble(m: &Manifest, options: &Options) -> (&'static str, i32, u32) {
    let calls = AtomicU32::new(0);
    let wrap = |settlement: Settlement| {
        calls.fetch_add(1, SeqCst);
        Ok(settlement)
    };
    match assemble(m, options, Path::new(BASE), sim_seams(&SimWorld::new(), shortest_stream()), wrap) {
        Ok(_) => panic!("a pipeline was built"),
        Err(e) => (e.code, e.exit_code, calls.load(SeqCst)),
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-145
#[test]
fn an_unknown_rules_version_is_refused_before_the_tick_function_and_before_the_options() {
    let bad_partition = Options { topology: Topology { partition: Some(vec![5]), ..Topology::default() }, ..Options::default() };
    let bad_epoch = Options { stop_at_epoch: Some(0), ..Options::default() };
    for version in UNKNOWN {
        for options in [Options::default(), bad_partition.clone(), bad_epoch.clone()] {
            assert_eq!(refusal_of_assemble(&manifest_of(version), &options), ("CARD-E-MANIFEST", 65, 0), "{version}, {options:?}");
        }
    }
}

/// A `PAYMENT` for `account` of a run with `accounts` accounts, byte for byte by hand.
fn a_payment(sequence_id: u64, timestamp_ns: u64, accounts: u32, account: u32, number: u16, cents: i64) -> WireRecord {
    let mut r = WireRecord::zeroed();
    r.sequence_id = sequence_id;
    r.timestamp_ns = timestamp_ns;
    r.domain_id = 1 + accounts + account;
    r.category_code = 5;
    r.status_flag = status::NORMAL;
    r.layout_id = 0xA0;
    r.primary_value = cents;
    r.set_payload_u32(0, 1 + account);
    r.set_payload_u16(4, number);
    seal(&mut r);
    r
}

/// The savepoint image of `epoch` in the world.
fn image_of_epoch(world: &SimWorld, epoch: u64) -> Vec<u8> {
    let files = ["a", "b"].map(|x| world.file(Path::new(&format!("{BASE}.{x}"))));
    let of_epoch = |bytes: &Vec<u8>| bytemuck::pod_read_unaligned::<SavepointHeader>(&bytes[..128]).epoch_id == epoch;
    files.into_iter().flatten().find(of_epoch).unwrap_or_else(|| panic!("no image of epoch {epoch}"))
}

fn slot_of(image: &[u8], slot: u32) -> &[u8] {
    &image[4_096 + 64 * slot as usize..][..64]
}

/// Bytes `32..40` of a LEDGER slot: `payments_window` in six bytes, `payment_next` in two.
fn payment_bytes(window: u64, next: u16) -> [u8; 8] {
    (window | u64::from(next) << 48).to_le_bytes()
}

// @spec NC-GYM-CARD-ENGINE-RUN-143
#[test]
fn under_version_1_the_operators_know_no_payment() {
    let at = u64::from(START_DAY) * DAY_NS;
    let world = SimWorld::new();
    run_in(&world, &manifest(), vec![a_payment(1, at, 3, 2, 0, 700), checkpoint(1, at + 1), end_of_stream(at + 2)]);
    let dead: Vec<(u64, u16)> = world.lock().dlq.iter().map(|r| (r.sequence_id, r.dlq_reason)).collect();
    assert_eq!(dead, [(1, nc_abi::dlq::OPERATOR_REJECT)]);
    assert_eq!(slot_of(&image_of_epoch(&world, 1), 6), [0; 64]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-143
#[test]
fn under_version_2_the_operators_take_a_payment_in() {
    let at = u64::from(START_DAY) * DAY_NS;
    let world = SimWorld::new();
    run_in(&world, &manifest_2(), vec![a_payment(1, at, 3, 2, 0, 700), checkpoint(1, at + 1), end_of_stream(at + 2)]);
    assert!(world.lock().dlq.is_empty());
    assert_eq!(slot_of(&image_of_epoch(&world, 1), 6)[32..40], payment_bytes(700, 1));
}

/// Both image files exist when the payments arrive, so their commits write changed pages only; a TICK would
/// mark every page. The two accounts lie on different pages of the table.
// @spec NC-GYM-CARD-ENGINE-OPS-048
#[test]
fn a_payment_taken_in_is_part_of_the_next_commit_without_a_tick_between_them() {
    let mut m = manifest_2();
    m.params.accounts = 200;
    let at = u64::from(START_DAY) * DAY_NS;
    let pay = |sequence_id, account, number, cents| a_payment(sequence_id, at + sequence_id, 200, account, number, cents);
    let records = vec![
        tick(1, at),
        checkpoint(1, at),
        checkpoint(2, at),
        pay(1, 0, 4, 700),
        pay(2, 199, 0, 99_999_999),
        // Overtaken, so not taken; then taken in the same window.
        pay(3, 0, 3, 50),
        pay(4, 0, 9, 25),
        checkpoint(3, at + 10),
        pay(5, 199, 1, 1),
        checkpoint(4, at + 20),
        end_of_stream(at + 21),
    ];
    for partition in [vec![3], vec![2, 1], vec![1, 2], vec![1, 1, 1]] {
        let options = Options { topology: Topology { partition: Some(partition.clone()), ..Topology::default() }, ..Options::default() };
        let world = SimWorld::new();
        assemble(&m, &options, Path::new(BASE), sim_seams(&world, records.clone()), Ok).unwrap().run().unwrap();
        let want = [(3, payment_bytes(99_999_999, 1)), (4, payment_bytes(100_000_000, 2))];
        for (epoch, last_account) in want {
            let image = image_of_epoch(&world, epoch);
            assert_eq!(slot_of(&image, 201)[32..40], payment_bytes(725, 10), "epoch {epoch}, partition {partition:?}");
            assert_eq!(slot_of(&image, 400)[32..40], last_account, "epoch {epoch}, partition {partition:?}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-001, NC-GYM-CARD-ENGINE-RUN-002, NC-GYM-CARD-ENGINE-RUN-003
#[test]
fn the_operators_and_settlement_work_under_the_constants_of_the_manifest() {
    let m = manifest();
    let (start_ns, end_ns) = (u64::from(START_DAY) * DAY_NS, u64::from(START_DAY + 2) * DAY_NS);
    let open_ns = start_ns - DAY_NS;
    let request = |sequence_id, account_slot, approval_slot, issuer| {
        Leg { sequence_id, timestamp_ns: start_ns, amount: 100, account_slot, approval_slot, merchant: 1, mcc: 5_411, issuer }.auth_decide()
    };
    let records = vec![
        // The last account, at the first moment of the day before the range.
        account_open(1, open_ns, 3, 10_000, 1),
        // One past the last account; just before that moment; at the end of the range; just before it.
        account_open(2, open_ns, 4, 10_000, 1),
        account_open(3, open_ns - 1, 2, 10_000, 1),
        account_open(4, end_ns, 2, 10_000, 1),
        account_open(5, end_ns - 1, 2, 10_000, 1),
        // Account 2's last approval, routed to issuer 1 + 2 mod 2.
        request(6, 3, 15, 1),
        // Account 1 belongs to issuer 2: declined, then approved.
        request(7, 2, 12, 1),
        request(8, 2, 13, 2),
        // The first approval of account 2 is not in the block of account 1.
        request(9, 2, 14, 2),
        tick(1, start_ns),
        checkpoint(1, start_ns + 1),
        end_of_stream(start_ns + 2),
    ];
    let world = SimWorld::new();
    let report = run_in(&world, &m, records);
    assert_eq!(report.last_epoch, 1);
    let w = world.lock();
    assert_eq!(w.egress.iter().map(|r| r.sequence_id).collect::<Vec<_>>(), [6, 8]);
    let dead: Vec<(u64, u16)> = w.dlq.iter().map(|r| (r.sequence_id, r.dlq_reason)).collect();
    assert_eq!(dead, [2, 3, 4, 9].map(|id| (id, nc_abi::dlq::OPERATOR_REJECT)));
    let bytes = w.files.get(Path::new(&format!("{BASE}.a"))).or(w.files.get(Path::new(&format!("{BASE}.b")))).unwrap();
    let header: SavepointHeader = bytemuck::pod_read_unaligned(&bytes[..128]);
    assert_eq!((header.profile_id, header.slot_count), (0x8020, 16));
    assert_eq!(first_eight(&bytes[4096..]), run_tag(&m), "slot 0 carries the run tag");
}

// @spec NC-GYM-CARD-ENGINE-RUN-003, NC-GYM-CARD-ENGINE-RUN-098, NC-GYM-CARD-ENGINE-RUN-016, NC-GYM-CARD-ENGINE-RUN-143
#[test]
fn the_tick_function_is_called_once_with_a_settlement_under_the_manifests_constants() {
    settlement_is_wrapped_once(&manifest(), 1);
}

// @spec NC-GYM-CARD-ENGINE-RUN-016, NC-GYM-CARD-ENGINE-RUN-143
#[test]
fn the_tick_function_is_called_once_with_a_settlement_under_version_2() {
    settlement_is_wrapped_once(&manifest_2(), 2);
}

// @spec NC-GYM-CARD-ENGINE-RUN-016, NC-GYM-CARD-ENGINE-RUN-143, NC-GYM-CARD-ENGINE-RUN-200
#[test]
fn the_tick_function_is_called_once_with_a_settlement_under_version_3_and_its_late_fee_amounts() {
    settlement_is_wrapped_once_with(&manifest_3(1_234, 567), 3, [1_234, 567, 0]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-016, NC-GYM-CARD-ENGINE-RUN-143, NC-GYM-CARD-ENGINE-RUN-200, NC-GYM-CARD-ENGINE-RUN-205
#[test]
fn the_tick_function_is_called_once_with_a_settlement_under_version_4_its_late_fee_amounts_and_its_term() {
    for hold_days in [1, 9, 3_660] {
        settlement_is_wrapped_once_with(&manifest_4(1_234, 567, hold_days), 4, [1_234, 567, hold_days]);
    }
}

fn settlement_is_wrapped_once(m: &Manifest, rules_version: u32) {
    settlement_is_wrapped_once_with(m, rules_version, [0; 3]);
}

/// `of_the_version`: the two late fee amounts and the term of a hold, 0 where the version has none.
fn settlement_is_wrapped_once_with(m: &Manifest, rules_version: u32, of_the_version: [u32; 3]) {
    let [late_fee_first, late_fee_repeat, hold_days] = of_the_version;
    let days = RunParams { accounts: 3, start_day: START_DAY, days: 2, approvals: 2, issuers: 2, rules_version, late_fee_first, late_fee_repeat, hold_days, run_tag: run_tag(m) };
    let want = Settlement::new(RunConstants::new(&days).unwrap());
    let (calls, ticks) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicU32::new(0)));
    let (counted, seen) = (calls.clone(), ticks.clone());
    let wrap = move |mut inner: Settlement| {
        counted.fetch_add(1, SeqCst);
        assert_eq!(format!("{inner:?}"), format!("{want:?}"));
        Ok(move |tick: u64, timestamp_ns: u64, table: &StateTable| {
            seen.fetch_add(1, SeqCst);
            nanocrick::TickHandler::on_tick(&mut inner, tick, timestamp_ns, table)
        })
    };
    let world = SimWorld::new();
    let pipeline = assemble(m, &Options::default(), Path::new(BASE), sim_seams(&world, shortest_stream()), wrap).unwrap();
    assert_eq!((calls.load(SeqCst), ticks.load(SeqCst)), (1, 0));
    pipeline.run().unwrap();
    assert_eq!((calls.load(SeqCst), ticks.load(SeqCst)), (1, 1));
}

// @spec NC-GYM-CARD-ENGINE-RUN-100
#[test]
fn an_error_of_the_tick_function_is_returned_as_it_is() {
    let wrap = |_: Settlement| -> Result<Settlement, NcError> {
        let mut e = NcError::new("NC-E-USAGE", "the wrapper's own words");
        (e.code, e.exit_code, e.sequence_id) = ("TEST-E-WRAPPER", 99, Some(5));
        Err(e)
    };
    let Err(e) = assemble(&manifest(), &Options::default(), Path::new(BASE), sim_seams(&SimWorld::new(), Vec::new()), wrap) else {
        panic!("a pipeline was built");
    };
    assert_eq!((e.code, e.exit_code, e.detail.as_str(), e.sequence_id), ("TEST-E-WRAPPER", 99, "the wrapper's own words", Some(5)));
}

// @spec NC-GYM-CARD-ENGINE-RUN-011
#[test]
fn assemble_returns_the_engines_partition_error() {
    let options = Options { topology: Topology { partition: Some(vec![2, 2]), ..Topology::default() }, ..Options::default() };
    let Err(e) = assemble(&manifest(), &options, Path::new(BASE), sim_seams(&SimWorld::new(), Vec::new()), Ok) else {
        panic!("a pipeline was built");
    };
    assert_eq!((e.code, e.exit_code), ("NC-E-PARTITION", 78));
}

// @spec NC-GYM-CARD-ENGINE-RUN-018
#[test]
fn assembling_over_files_creates_opens_and_locks_nothing_in_the_run_directory() {
    let dir = fresh_dir("assembling-touches-nothing");
    std::fs::write(dir.join("ingress.bin"), b"").unwrap();
    let seams = Seams {
        source: FileSource::open(&dir.join("ingress.bin")).unwrap(),
        egress: FileSink::open_lazy(&dir.join("egress.bin")).unwrap(),
        dlq: FileSink::open_lazy(&dir.join("dlq.bin")).unwrap(),
        storage: FsStorage,
    };
    let pipeline = assemble(&manifest(), &Options::default(), &dir.join("sp"), seams, Ok).unwrap();
    assert_eq!(listing(&dir), ["ingress.bin"]);
    drop(pipeline);
    assert_eq!(listing(&dir), ["ingress.bin"]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-019
#[test]
fn what_start_would_refuse_is_still_assembled() {
    assembles_what_start_refuses(&manifest());
}

// @spec NC-GYM-CARD-ENGINE-RUN-019, NC-GYM-CARD-ENGINE-RUN-011
#[test]
fn what_start_would_refuse_is_still_assembled_under_version_2_and_a_bad_partition_is_not() {
    assembles_what_start_refuses(&manifest_2());
    let options = Options { topology: Topology { partition: Some(vec![2, 2]), ..Topology::default() }, ..Options::default() };
    assert_eq!(refusal_of_assemble(&manifest_2(), &options), ("NC-E-PARTITION", 78, 1));
}

/// `m` has wrong derived lines and describes a stream of no bytes; `run_constants` accepts it.
fn assembles_what_start_refuses(m: &Manifest) {
    // A stream without an end, no stream, and a stream beside an image of another run and one that is not valid.
    for records in [shortest_stream()[..1].to_vec(), Vec::new(), shortest_stream()] {
        let world = SimWorld::new();
        world.lock().files.put(Path::new(&format!("{BASE}.a")), an_image(17, 2, 5, 1));
        world.lock().files.put(Path::new(&format!("{BASE}.b")), b"not an image".to_vec());
        assert!(assemble(m, &Options::default(), Path::new(BASE), sim_seams(&world, records), Ok).is_ok());
    }
}

// ---------------------------------------------------------------- check_images

/// An image of epoch 1 whose slot 0 begins with `tag`.
fn an_image(slot_count: u64, offset: u64, barrier_timestamp_ns: u64, tag: u64) -> Vec<u8> {
    let table = StateTable::new(slot_count);
    let mut world = [0; 64];
    world[..8].copy_from_slice(&tag.to_le_bytes());
    table.write_slot(0, &world);
    let header = CommitHeader {
        epoch_id: 1,
        ingress_record_offset: offset,
        egress_record_offset: 0,
        dlq_record_offset: 0,
        barrier_timestamp_ns,
        slab_write_offset: 0,
    };
    image(&table, 0x8020, &header)
}

fn check(world: &SimWorld, base: &Path) -> Result<Images, (&'static str, i32, String)> {
    check_for(&manifest(), world, base)
}

fn check_for(m: &Manifest, world: &SimWorld, base: &Path) -> Result<Images, (&'static str, i32, String)> {
    let mut source = SimSource::new(world, shortest_stream().into());
    check_images(&mut SimStorage::new(world), base, m, &mut source).map_err(|e| (e.code, e.exit_code, e.detail))
}

// @spec NC-GYM-CARD-ENGINE-RUN-148
#[test]
fn an_unknown_rules_version_is_refused_before_any_image_file_is_looked_for() {
    let barrier = shortest_stream()[1].timestamp_ns;
    for version in UNKNOWN {
        let m = manifest_of(version);
        let images = [
            None,
            Some(b"not an image".to_vec()),
            Some(an_image(17, 2, barrier, 1)),
            Some(an_image(16, 2, barrier, 0)),
            Some(an_image(16, 2, barrier, run_tag(&m))),
        ];
        for (i, bytes) in images.into_iter().enumerate() {
            let world = SimWorld::new();
            if let Some(bytes) = bytes {
                world.lock().files.put(Path::new(&format!("{BASE}.a")), bytes);
            }
            let (code, exit_code, _) = check_for(&m, &world, Path::new(BASE)).unwrap_err();
            assert_eq!((code, exit_code), ("CARD-E-MANIFEST", 65), "version {version}, image {i}");
            assert!(world.lock().run.log.is_empty(), "version {version}, image {i}: the storage was used");
        }
    }
}

/// The lines of a manifest that each of the rules versions 2, 3, 4 and 5 adds to those of the version before
/// (`world-design.md` §6.1).
const ADDED: [&[&str]; 4] = [
    &[
        "payer_classes",
        "payment_lead_weights",
        "payment_late_max_days",
        "payment_stop_max",
        "payment_over_max",
        "payment_split_permille",
        "payment_edge_permille",
        "records_payment",
        "payments",
        "payments_beyond_range",
    ],
    &["late_fee_first", "late_fee_repeat"],
    &["hold_days", "uncleared_permille", "approvals_never_cleared"],
    &[
        "request_limit_permille",
        "request_limit_min",
        "request_limit_max",
        "request_limit_first_day",
        "request_limit_spread_days",
        "records_limit_set",
        "limits_beyond_range",
    ],
];

/// The names of the lines in which the texts of two manifests differ, a line that only one of them has among them.
fn differing(one: &Manifest, other: &Manifest) -> Vec<String> {
    let lines = |m: &Manifest| -> Vec<(String, String)> {
        let text = String::from_utf8(m.to_bytes()).unwrap();
        text.lines().map(|l| l.split_once(" = ").unwrap()).map(|(name, value)| (name.to_string(), value.to_string())).collect()
    };
    let (a, b) = (lines(one), lines(other));
    let mut names: Vec<String> = a.iter().filter(|l| !b.contains(l)).chain(b.iter().filter(|l| !a.contains(l))).map(|l| l.0.clone()).collect();
    names.sort();
    names.dedup();
    names
}

/// Settlement handles a TICK of the stream under `ran`; the image it leaves is valid there and foreign to `other`.
fn an_image_of_the_one_is_foreign_to_the_other(ran: &Manifest, other: &Manifest) {
    let world = SimWorld::new();
    run_in(&world, ran, shortest_stream());
    assert_eq!(check_for(ran, &world, Path::new(BASE)), Ok(Images::Valid));
    let (code, exit_code, _) = check_for(other, &world, Path::new(BASE)).unwrap_err();
    assert_eq!((code, exit_code), ("CARD-E-IMAGE-FOREIGN", 65), "ran under {:?}, given {:?}", ran.params.rules, other.params.rules);
}

// @spec NC-GYM-CARD-ENGINE-RUN-147
#[test]
fn an_image_of_the_same_stream_under_another_rules_version_is_foreign() {
    let known = known();
    for (i, lower) in known.iter().enumerate() {
        for (j, higher) in known.iter().enumerate().skip(i + 1) {
            // The two manifests differ as the requirement says, and in nothing else.
            let mut want: Vec<&str> = ADDED[i..j].concat();
            want.extend(["rules_version", "identity"]);
            want.sort();
            assert_eq!(differing(lower, higher), want);
            an_image_of_the_one_is_foreign_to_the_other(lower, higher);
            an_image_of_the_one_is_foreign_to_the_other(higher, lower);
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-201
#[test]
fn an_image_of_the_same_stream_with_another_late_fee_amount_is_foreign() {
    let of_3 = |[first, repeat]: [u32; 2]| manifest_3(first, repeat);
    let of_4 = |[first, repeat]: [u32; 2]| manifest_4(first, repeat, 7);
    for of in [&of_3 as &dyn Fn([u32; 2]) -> Manifest, &of_4] {
        let ran = of([3_000, 4_100]);
        for (amounts, line) in [([3_001, 4_100], "late_fee_first"), ([0, 4_100], "late_fee_first"), ([3_000, 4_099], "late_fee_repeat")] {
            let other = of(amounts);
            assert_eq!(differing(&ran, &other), ["identity", line]);
            an_image_of_the_one_is_foreign_to_the_other(&ran, &other);
            an_image_of_the_one_is_foreign_to_the_other(&other, &ran);
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-206
#[test]
fn an_image_of_the_same_stream_with_another_term_of_a_hold_is_foreign() {
    let ran = manifest_4(3_000, 4_100, 7);
    for hold_days in [1, 6, 8, 3_660] {
        let other = manifest_4(3_000, 4_100, hold_days);
        assert_eq!(differing(&ran, &other), ["hold_days", "identity"]);
        an_image_of_the_one_is_foreign_to_the_other(&ran, &other);
        an_image_of_the_one_is_foreign_to_the_other(&other, &ran);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-201
#[test]
fn an_image_of_the_same_stream_under_another_late_fee_is_foreign() {
    let of = |late_fee_first, late_fee_repeat| {
        let mut m = manifest_2();
        let Rules::V2(payments) = m.params.rules else { panic!("a manifest of version 2") };
        m.params.rules = Rules::V3(payments, LateFeeParams { late_fee_first, late_fee_repeat });
        m
    };
    let ran = of(3_000, 4_100);
    let lines = |m: &Manifest| String::from_utf8(m.to_bytes()).unwrap().lines().map(str::to_owned).collect::<Vec<_>>();
    for (line, other) in [("late_fee_first", of(3_001, 4_100)), ("late_fee_repeat", of(3_000, 4_101)), ("late_fee_first", of(0, 4_100)), ("late_fee_repeat", of(3_000, 0))] {
        // The two manifests differ as the requirement says, and in nothing else.
        let differ: Vec<String> = lines(&ran).iter().zip(lines(&other)).filter(|(a, b)| *a != b).map(|(_, b)| b.split(" = ").next().unwrap().to_owned()).collect();
        assert_eq!(differ, [line, "identity"]);
        for (ran, other) in [(&ran, &other), (&other, &ran)] {
            let world = SimWorld::new();
            run_in(&world, ran, shortest_stream());
            assert_eq!(check_for(ran, &world, Path::new(BASE)), Ok(Images::Valid));
            let (code, exit_code, _) = check_for(other, &world, Path::new(BASE)).unwrap_err();
            assert_eq!((code, exit_code), ("CARD-E-IMAGE-FOREIGN", 65), "{line}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-048, NC-GYM-CARD-ENGINE-RUN-049, NC-GYM-CARD-ENGINE-RUN-108, NC-GYM-CARD-ENGINE-RUN-050, NC-GYM-CARD-ENGINE-RUN-052, NC-GYM-CARD-ENGINE-RUN-053, NC-GYM-CARD-ENGINE-RUN-054, NC-GYM-CARD-ENGINE-RUN-055, NC-GYM-CARD-ENGINE-RUN-056
#[test]
fn check_images_answers_for_the_manifest_with_the_names_and_exit_codes_of_the_leaf() {
    let tag = run_tag(&manifest());
    let barrier = shortest_stream()[1].timestamp_ns;
    let judge = |bytes: Option<Vec<u8>>| {
        let world = SimWorld::new();
        if let Some(bytes) = bytes {
            world.lock().files.put(Path::new(&format!("{BASE}.b")), bytes);
        }
        check(&world, Path::new(BASE))
    };
    assert_eq!(judge(None), Ok(Images::Absent));
    assert_eq!(judge(Some(b"not an image".to_vec())), Ok(Images::Invalid));
    assert_eq!(judge(Some(an_image(16, 2, barrier, tag))), Ok(Images::Valid));
    let foreign = [
        // The slot count of the manifest's own line is not the run's.
        an_image(999, 2, barrier, tag),
        an_image(16, 0, barrier, tag),
        an_image(16, 4, barrier, tag),
        an_image(16, 2, barrier + 1, tag),
        an_image(16, 2, barrier, tag ^ 1),
    ];
    for (i, bytes) in foreign.into_iter().enumerate() {
        let (code, exit_code, _) = judge(Some(bytes)).unwrap_err();
        assert_eq!((code, exit_code), ("CARD-E-IMAGE-FOREIGN", 65), "image {i}");
    }
    let (code, exit_code, detail) = judge(Some(an_image(16, 2, barrier, 0))).unwrap_err();
    assert_eq!((code, exit_code), ("CARD-E-IMAGE-UNTAGGED", 65));
    assert!(detail.contains("started over from the first record"), "{detail}");
}

// @spec NC-GYM-CARD-ENGINE-RUN-059
#[test]
fn image_files_the_given_storage_does_not_show_are_not_found() {
    let dir = fresh_dir("images-only-through-the-storage");
    std::fs::write(dir.join("sp.a"), an_image(17, 2, 5, 1)).unwrap();
    std::fs::write(dir.join("sp.b"), b"not an image").unwrap();
    assert_eq!(check(&SimWorld::new(), &dir.join("sp")), Ok(Images::Absent));
}

// ---------------------------------------------------------------- through `start`

fn fresh_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("run-assemble").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

/// A run directory `start` accepts, with the shortest stream, and its manifest.
fn run_dir(name: &str) -> (PathBuf, Manifest) {
    let dir = fresh_dir(name);
    let records = shortest_stream();
    let bytes: Vec<u8> = records.iter().flat_map(|r| bytemuck::bytes_of(r).to_vec()).collect();
    let mut m = manifest();
    m.statements_per_account = 1;
    m.slot_count = 16;
    m.records = RecordCounts { total: 3, tick: 1, checkpoint: 1, end_of_stream: 1, ..RecordCounts::default() };
    m.ingress_bytes = bytes.len() as u64;
    m.ingress_sha256 = Sha256::digest(&bytes).into();
    std::fs::write(dir.join("ingress.bin"), bytes).unwrap();
    std::fs::write(dir.join("ingress.manifest"), m.to_bytes()).unwrap();
    (dir, m)
}

fn refusal_of_start(dir: &Path) -> (&'static str, i32) {
    let e = start(dir, &Options::default(), &Expected::default(), &mut NoWrappers).unwrap_err();
    (e.code, e.exit_code)
}

/// Compiles only when `NoWrappers` hands on the plain files, storage and settlement.
fn wraps_nothing<W>(_: &W)
where
    W: Wrappers<Source = FileSource, Egress = FileSink, Dlq = FileSink, Storage = FsStorage, Tick = Settlement>,
{
}

// @spec NC-GYM-CARD-ENGINE-RUN-017
#[test]
fn without_wrappers_the_run_uses_the_plain_files_and_settlement_itself() {
    wraps_nothing(&NoWrappers);
    let (dir, m) = run_dir("no-wrappers");
    let outcome = start(&dir, &Options::default(), &Expected::default(), &mut NoWrappers).unwrap();
    assert_eq!(outcome.verdict, Verdict::Pass);
    assert_eq!(outcome.report.records_in, 3);
    let image = std::fs::read(dir.join("sp.a")).or_else(|_| std::fs::read(dir.join("sp.b"))).unwrap();
    assert_eq!(first_eight(&image[4096..]), run_tag(&m), "settlement ran");
}

// @spec NC-GYM-CARD-ENGINE-RUN-063
#[test]
fn start_checks_both_images_of_the_run_directory_after_the_end_of_the_stream() {
    for name in ["sp.a", "sp.b"] {
        let (dir, m) = run_dir(&format!("foreign-{name}"));
        std::fs::write(dir.join(name), an_image(16, 2, shortest_stream()[1].timestamp_ns, run_tag(&m) ^ 1)).unwrap();
        assert_eq!(refusal_of_start(&dir), ("CARD-E-IMAGE-FOREIGN", 65), "{name}");
        // The same directory with a stream that lacks its end is refused for that.
        let short: Vec<u8> = shortest_stream()[..2].iter().flat_map(|r| bytemuck::bytes_of(r).to_vec()).collect();
        let mut m = m;
        m.ingress_bytes = short.len() as u64;
        m.ingress_sha256 = Sha256::digest(&short).into();
        std::fs::write(dir.join("ingress.bin"), short).unwrap();
        std::fs::write(dir.join("ingress.manifest"), m.to_bytes()).unwrap();
        assert_eq!(refusal_of_start(&dir), ("CARD-E-STREAM-END", 65), "{name}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-112
#[test]
fn start_refuses_a_valid_image_without_both_sinks() {
    for (i, present) in [&[][..], &["egress.bin"], &["dlq.bin"]].into_iter().enumerate() {
        let (dir, m) = run_dir(&format!("missing-sink-{i}"));
        std::fs::write(dir.join("sp.a"), an_image(16, 2, shortest_stream()[1].timestamp_ns, run_tag(&m))).unwrap();
        for name in present {
            std::fs::write(dir.join(name), b"").unwrap();
        }
        assert_eq!(refusal_of_start(&dir), ("CARD-E-SINK-MISSING", 65), "present: {present:?}");
    }
}
