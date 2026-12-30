// lane: world-check
//! `world::check` on small streams written out by hand (`world-design.md` §7): one clean stream, and for
//! each property streams that break it at a known position.
//!
//! The clean stream: 3 accounts, 2 days from 2028-01-01, a TICK every 12 hours, 4 approvals per account,
//! 2 issuers, 3 merchants. `S` is 00:00 UTC of the first day; `a0 n1` is request 1 of account 0.
//!
//! | Position | Record | Time | Message |
//! |---|---|---|---|
//! | 0, 1, 2 | openings of a0, a1, a2 | S − 12 h | 1, 2, 3 |
//! | 3, 4 | TICK 1, CHECKPOINT 1 | S | |
//! | 5, 6 | request a0 n0 | S + 100 s | 4 |
//! | 7, 8 | request a1 n0 | S + 200 s | 5 |
//! | 9 | TICK 2 | S + 12 h | |
//! | 10 | clearing of a0 n0 | S + 12 h 10 s | 6 |
//! | 11, 12 | request a0 n1 | S + 12 h 20 s | 7 |
//! | 13, 14 | TICK 3, CHECKPOINT 2 | S + 24 h | |
//! | 15, 16 | request a0 n2 | S + 24 h 5 s | 8 |
//! | 17, 18 | request a2 n0 | S + 24 h 5 s | 9 |
//! | 19 | TICK 4 | S + 36 h | |
//! | 20 | clearing of a0 n1 | S + 36 h 30 s | 10 |
//! | 21 | clearing of a1 n0 | S + 36 h 30 s | 11 |
//! | 22, 23, 24 | TICK 5, CHECKPOINT 3, END_OF_STREAM | S + 48 h | |

use nanocrick::WireRecord;
use nc_datagen::SplitMix64;
use nc_gym_card::wire::{self, record, AccountOpenPayload, Leg, LegPayload, DAY_NS, MAX_AMOUNT, SECOND_NS};
use nc_gym_card::world::{
    self, ActivityClass, Applied, Category, Derivation, HoldParams, Kind, LateFeeParams, LimitBand, LimitParams, Manifest, MutationRequest, RecordCounts, Rules, WorldCounts, WorldParams,
};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[path = "world-check/payments.rs"]
mod payments;
#[path = "world-check/holds.rs"]
mod holds;
#[path = "world-check/limits.rs"]
mod limits;

const TICK: u8 = 0xFC;
const END: u8 = 0xFE;
const CHECKPOINT: u8 = 0xFF;

const START_DAY: u32 = 21_184;
const S: u64 = START_DAY as u64 * DAY_NS;
const HALF_DAY: u64 = DAY_NS / 2;

/// A property number and its position.
type Finding = (u8, Option<u64>);

fn at(property: u8, position: u64) -> Finding {
    (property, Some(position))
}

// ---- the clean stream ----

fn auth(a: u32) -> u32 {
    1 + a
}

fn approval(a: u32, n: u32) -> u32 {
    10 + 4 * a + n
}

fn params() -> WorldParams {
    WorldParams {
        rules: Rules::V1,
        seed: 1,
        accounts: 3,
        start_date: START_DAY,
        end_date: START_DAY + 1,
        settlement_period_s: 43_200,
        approvals_per_account: 4,
        issuers: 2,
        merchants: 3,
        limit_bands: vec![LimitBand { weight: 1, low: 50_000, high: 150_000 }, LimitBand { weight: 1, low: 160_000, high: 805_000 }],
        limit_step: 10_000,
        cycle_day_min: 2,
        cycle_day_max: 27,
        activity_classes: vec![ActivityClass { weight: 1, rate: 300 }],
        candidates_per_day: 24,
        hour_weights: vec![1; 24],
        burst_permille: 0,
        burst_size_min: 1,
        burst_size_max: 1,
        burst_gap_max_s: 1,
        categories: vec![Category { code: 5411, weight: 1, low: 500, high: 20_000 }, Category { code: 5812, weight: 1, low: 800, high: 12_000 }],
        submission_step_s: 900,
        clearing_lag_weights: vec![1],
        prompt_permille: 0,
        prompt_max_s: 600,
    }
}

/// The leg fields of request `n` of account `a`; merchant 1 sells 5812, merchants 0 and 2 sell 5411.
fn leg(message: u64, offset_ns: u64, a: u32, n: u32, amount: i64, merchant: u32) -> Leg {
    Leg {
        sequence_id: message,
        timestamp_ns: S + offset_ns,
        amount,
        account_slot: auth(a),
        approval_slot: approval(a, n),
        merchant,
        mcc: if merchant == 1 { 5812 } else { 5411 },
        issuer: 1 + (a % 2) as u16,
    }
}

const SEC: u64 = SECOND_NS;

fn request(l: Leg) -> [WireRecord; 2] {
    [l.auth_decide(), l.auth_record()]
}

fn open(message: u64, a: u32, limit: i64, cycle_day: u8) -> WireRecord {
    record::account_open(message, S - HALF_DAY, auth(a), limit, cycle_day)
}

fn clean() -> Vec<WireRecord> {
    let mut r = vec![open(1, 0, 50_000, 2), open(2, 1, 150_000, 15), open(3, 2, 800_000, 27)];
    r.extend([record::tick(1, S), record::checkpoint(1, S)]);
    r.extend(request(leg(4, 100 * SEC, 0, 0, 1_000, 0)));
    r.extend(request(leg(5, 200 * SEC, 1, 0, 2_000, 1)));
    r.push(record::tick(2, S + HALF_DAY));
    r.push(leg(6, HALF_DAY + 10 * SEC, 0, 0, 1_000, 0).clearing());
    r.extend(request(leg(7, HALF_DAY + 20 * SEC, 0, 1, 3_000, 0)));
    r.extend([record::tick(3, S + DAY_NS), record::checkpoint(2, S + DAY_NS)]);
    r.extend(request(leg(8, DAY_NS + 5 * SEC, 0, 2, 4_000, 0)));
    r.extend(request(leg(9, DAY_NS + 5 * SEC, 2, 0, 5_000, 2)));
    r.push(record::tick(4, S + DAY_NS + HALF_DAY));
    r.push(leg(10, DAY_NS + HALF_DAY + 30 * SEC, 0, 1, 3_000, 0).clearing());
    r.push(leg(11, DAY_NS + HALF_DAY + 30 * SEC, 1, 0, 2_000, 1).clearing());
    r.extend([record::tick(5, S + 2 * DAY_NS), record::checkpoint(3, S + 2 * DAY_NS), record::end_of_stream(S + 2 * DAY_NS)]);
    assert_eq!(r.len(), 25);
    r
}

/// The clean stream after `edit`. Every CRC is made valid again and no other byte is touched.
fn edited(edit: impl FnOnce(&mut Vec<WireRecord>)) -> Vec<WireRecord> {
    let mut r = clean();
    edit(&mut r);
    r.iter_mut().for_each(record::reseal);
    r
}

/// Numbers the messages 1, 2, 3, … again. An inserted message needs a number its neighbours do not have.
fn renumber(records: &mut [WireRecord]) {
    let (mut before, mut number) = (None, 0);
    for r in records {
        if is_control(r.status_flag) {
            before = None;
            continue;
        }
        if before != Some(r.sequence_id) {
            number += 1;
        }
        before = Some(r.sequence_id);
        r.sequence_id = number;
    }
}

fn is_control(status: u8) -> bool {
    matches!(status, TICK | END | CHECKPOINT)
}

fn patch_legs(records: &mut [WireRecord], positions: &[usize], edit: impl Fn(&mut LegPayload<&mut [u8; 64]>)) {
    for &i in positions {
        edit(&mut LegPayload(&mut records[i].payload));
    }
}

// ---- manifest and run ----

fn file_bytes(records: &[WireRecord]) -> Vec<u8> {
    records.iter().flat_map(|r| *record::to_bytes(r)).collect()
}

/// A manifest for `bytes` with these counts; its expectations add up.
fn manifest(bytes: &[u8], records: RecordCounts) -> Manifest {
    Manifest {
        generator_version: 1,
        params: params(),
        statements_per_account: 1,
        slot_count: 22,
        world: WorldCounts {
            requests: records.auth_decide,
            requests_expected_approved: records.auth_decide,
            requests_expected_declined: 0,
            clearings: records.clearing,
            clearings_beyond_range: 0,
            payments: 0,
            payments_beyond_range: 0,
            approvals_never_cleared: 0,
            limits_beyond_range: 0,
        },
        records,
        ingress_bytes: bytes.len() as u64,
        ingress_sha256: Sha256::digest(bytes).into(),
        derivation: Derivation::None,
    }
}

/// The true counts of a stream, taken here and not through `wire::classify`.
fn counts(records: &[WireRecord]) -> RecordCounts {
    let of = |f: &dyn Fn(&WireRecord) -> bool| records.iter().filter(|r| f(r)).count() as u64;
    let data = |code: u16| of(&|r| !is_control(r.status_flag) && r.category_code == code);
    RecordCounts {
        total: records.len() as u64,
        account_open: data(1),
        auth_decide: data(2),
        auth_record: data(3),
        clearing: data(4),
        payment: 0,
        limit_set: 0,
        tick: of(&|r| r.status_flag == TICK),
        checkpoint: of(&|r| r.status_flag == CHECKPOINT),
        end_of_stream: of(&|r| r.status_flag == END),
        other: of(&|r| !is_control(r.status_flag) && !(1..=4).contains(&r.category_code)),
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("world-check");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

/// The manifest of rules version 2 at version 3, with late fee amounts that no other version has.
fn at_3(m: &Manifest) -> Option<Manifest> {
    let Rules::V2(payments) = &m.params.rules else { return None };
    let rules = Rules::V3(payments.clone(), LateFeeParams { late_fee_first: 65_535, late_fee_repeat: 0 });
    Some(Manifest { params: WorldParams { rules, ..m.params.clone() }, ..m.clone() })
}

/// The manifest of rules version 3 at version 4 with a term that ends beyond every range of this file, so W19, which has
/// tests of its own, says nothing. The count that only version 4 has is not judged.
fn at_4(m: &Manifest) -> Option<Manifest> {
    let Rules::V3(payments, fees) = &m.params.rules else { return None };
    let rules = Rules::V4(payments.clone(), fees.clone(), HoldParams { hold_days: 3_660, uncleared_permille: 0 });
    let world = WorldCounts { approvals_never_cleared: 77, ..m.world.clone() };
    Some(Manifest { params: WorldParams { rules, ..m.params.clone() }, world, ..m.clone() })
}

/// The manifest of rules version 4 at version 5, for a stream without a data record of `category_code` 6. That code is all
/// that the properties W1 to W16 treat otherwise at version 5, and W20 judges limits alone.
fn at_5(bytes: &[u8], m: &Manifest) -> Option<Manifest> {
    let Rules::V4(payments, fees, holds) = &m.params.rules else { return None };
    if has_code(bytes, 6) {
        return None;
    }
    let limits = LimitParams {
        request_limit_permille: 1_000,
        request_limit_min: 65_535,
        request_limit_max: 65_535,
        request_limit_first_day: 0,
        request_limit_spread_days: 366,
    };
    let rules = Rules::V5(payments.clone(), fees.clone(), holds.clone(), limits);
    let world = WorldCounts { limits_beyond_range: 55, ..m.world.clone() };
    Some(Manifest { params: WorldParams { rules, ..m.params.clone() }, world, ..m.clone() })
}

/// Whether a complete data record of these bytes has this `category_code`.
fn has_code(bytes: &[u8], code: u8) -> bool {
    bytes.chunks_exact(128).any(|r| !is_control(r[22]) && r[20..22] == [code, 0])
}

/// The manifest of rules version 1 at version 2, for a stream without a data record of `category_code` 5. That code is all
/// that the properties W1 to W16 treat otherwise at version 2 (§7), and W17 and W18 judge payments alone, so the findings
/// are those of version 1.
fn at_2(bytes: &[u8], m: &Manifest) -> Option<Manifest> {
    if m.params.rules != Rules::V1 || has_code(bytes, 5) {
        return None;
    }
    let mut params = m.params.clone();
    params.set_rules_version(2).unwrap();
    Some(Manifest { params, ..m.clone() })
}

/// What `check` finds in these bytes under this manifest. A manifest of version 1 is tried at version 2 as well where
/// [`at_2`] allows it, one of version 2 at versions 3 and 4, and one of version 4 at version 5 where [`at_5`] allows it. The findings have to be the same, so what a test says of the
/// lowest of these versions holds at the others.
// @spec NC-GYM-CARD-WORLD-362, NC-GYM-CARD-WORLD-439
fn check_bytes(name: &str, bytes: &[u8], manifest: &Manifest) -> Vec<Finding> {
    let found = check_bytes_once(name, bytes, manifest);
    let two = at_2(bytes, manifest);
    if let Some(two) = &two {
        assert_eq!(check_bytes_once(name, bytes, two), found, "version 2 is judged otherwise than version 1");
    }
    let mut four = Some(manifest.clone());
    if let Some(three) = at_3(two.as_ref().unwrap_or(manifest)) {
        assert_eq!(check_bytes_once(name, bytes, &three), found, "version 3 is judged otherwise than version 2");
        four = at_4(&three);
        assert_eq!(check_bytes_once(name, bytes, four.as_ref().expect("a manifest of version 3")), found, "version 4 is judged otherwise than version 3");
    }
    if let Some(five) = four.and_then(|four| at_5(bytes, &four)) {
        assert_eq!(check_bytes_once(name, bytes, &five), found, "version 5 is judged otherwise than version 4");
    }
    found
}

// A guard of the harness: without it the tests of this file would say nothing of versions 2 to 5.
#[test]
fn a_stream_without_a_record_of_code_5_or_6_is_judged_at_all_five_versions_and_one_with_code_5_at_its_own() {
    let bytes = file_bytes(&clean());
    let two = at_2(&bytes, &manifest(&bytes, counts(&clean()))).expect("no data record of code 5");
    let three = at_3(&two).expect("a manifest of version 2");
    let four = at_4(&three).expect("a manifest of version 3");
    let five = at_5(&bytes, &four).expect("no data record of code 6");
    assert_eq!([two, three, four.clone(), five].map(|m| m.rules_version()), [2, 3, 4, 5]);
    assert_eq!(at_5(&file_bytes(&edited(|r| r[21].category_code = 6)), &four), None);
    let bytes = file_bytes(&edited(|r| r[21].category_code = 5));
    assert_eq!(at_2(&bytes, &manifest(&bytes, RecordCounts::default())), None);
}

/// Every call has a file of its own: the tests run side by side.
fn check_bytes_once(name: &str, bytes: &[u8], manifest: &Manifest) -> Vec<Finding> {
    static CALL: AtomicU64 = AtomicU64::new(0);
    let path = scratch(&format!("{name}-{}", CALL.fetch_add(1, Relaxed)));
    std::fs::write(&path, bytes).unwrap();
    let found = world::check(&path, manifest);
    std::fs::remove_file(&path).unwrap();
    found.unwrap().iter().map(|b| (b.property, b.position)).collect()
}

/// What `check` finds in `records` under a manifest that describes them truthfully.
fn findings(name: &str, records: &[WireRecord]) -> Vec<Finding> {
    let bytes = file_bytes(records);
    check_bytes(name, &bytes, &manifest(&bytes, counts(records)))
}

/// What `check` finds in the clean stream under a manifest changed by `edit`.
fn findings_with(name: &str, edit: impl FnOnce(&mut Manifest)) -> Vec<Finding> {
    let records = clean();
    let bytes = file_bytes(&records);
    let mut m = manifest(&bytes, counts(&records));
    edit(&mut m);
    check_bytes(name, &bytes, &m)
}

const W1: Finding = (1, None);
const W16: Finding = (16, None);

// ---- the function as a whole ----

// @spec NC-GYM-CARD-WORLD-106
#[test]
fn a_generated_stream_breaks_no_property_for_several_seeds_periods_and_date_ranges() {
    for (i, (seed, period, start, end)) in
        [(1, 3_600, "2028-01-01", "2028-01-04"), (2, 86_400, "2028-02-27", "2028-03-02"), (3, 43_200, "2028-12-31", "2028-12-31")].iter().enumerate()
    {
        let mut p = WorldParams::slice();
        p.seed = *seed;
        p.accounts = 40;
        p.settlement_period_s = *period;
        p.start_date = wire::parse_date(start).unwrap();
        p.end_date = wire::parse_date(end).unwrap();
        let dir = scratch(&format!("generated-{i}"));
        let _ = std::fs::remove_dir_all(&dir);
        let m = world::generate(&p, &dir).unwrap();
        assert!(m.records.auth_decide > 0, "a stream without requests shows little: {m:?}");
        assert_eq!(world::check(&dir.join("ingress.bin"), &m).unwrap(), vec![], "seed {seed}, period {period}, {start} to {end}");
    }
}

// The hand-written stream every other test damages has to be clean itself.
// @spec NC-GYM-CARD-WORLD-106
#[test]
fn the_clean_hand_written_stream_breaks_no_property() {
    assert_eq!(findings("clean", &clean()), vec![]);
}

// @spec NC-GYM-CARD-WORLD-107
#[test]
fn the_source_of_the_checker_names_neither_the_oracle_crate_nor_the_generators_file() {
    let source = include_str!("../src/world/check.rs");
    for name in ["nc_gym_card_oracle", "generate"] {
        assert!(!source.contains(name), "check.rs names {name}");
    }
}

// @spec NC-GYM-CARD-WORLD-108
#[test]
fn an_empty_file_is_judged_and_lacks_its_openings_its_ticks_and_its_end() {
    let m = manifest(&[], RecordCounts::default());
    assert_eq!(check_bytes("empty", &[], &m), vec![at(5, 0), at(7, 0), at(8, 0)]);
}

/// Bytes of no kind of stream, with the fields `check` branches on drawn from values that lead somewhere.
fn garbage(rng: &mut SplitMix64, len: usize) -> Vec<u8> {
    let mut bytes: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
    let mut pick = |values: &[u64]| values[(rng.next() % values.len() as u64) as usize];
    for r in bytes.chunks_exact_mut(128) {
        if pick(&[0, 1, 2, 3]) == 0 {
            continue;
        }
        let slots = [0, 1, 2, 3, 4, 10, 14, 21, 22, u32::MAX as u64];
        r[0..8].copy_from_slice(&pick(&[0, 1, 2, 3, u64::MAX]).to_le_bytes());
        r[8..16].copy_from_slice(&pick(&[0, S - HALF_DAY, S, S + HALF_DAY, S + 2 * DAY_NS, u64::MAX]).to_le_bytes());
        r[16..20].copy_from_slice(&(pick(&slots) as u32).to_le_bytes());
        r[20..22].copy_from_slice(&(pick(&[0, 1, 2, 3, 4, 5]) as u16).to_le_bytes());
        r[22] = pick(&[0x01, 0x01, 0x01, 0x02, 0xFC, 0xFE, 0xFF]) as u8;
        r[24..32].copy_from_slice(&pick(&[0, 1, 50_000, i64::MAX as u64, i64::MIN as u64, u64::MAX]).to_le_bytes());
        r[64..68].copy_from_slice(&(pick(&slots) as u32).to_le_bytes());
        r[68..72].copy_from_slice(&(pick(&slots) as u32).to_le_bytes());
        r[72..76].copy_from_slice(&(pick(&[0, 1, 3, u32::MAX as u64]) as u32).to_le_bytes());
    }
    bytes
}

/// What holds of every answer of W1 to W16, whatever the file.
fn assert_answer_has_the_promised_form(found: &[Finding], complete_records: u64, context: &str) {
    assert!(found.windows(2).all(|w| w[0].0 < w[1].0), "ascending, each once: {found:?} ({context})");
    for (property, position) in found {
        assert!((1..=16).contains(property), "{found:?} ({context})");
        assert_eq!(position.is_none(), [1, 16].contains(property), "{found:?} ({context})");
        assert!(position.is_none_or(|p| p <= complete_records), "{found:?} in {complete_records} records ({context})");
    }
}

// @spec NC-GYM-CARD-WORLD-108
#[test]
fn arbitrary_bytes_of_any_length_are_judged_without_a_panic() {
    let mut rng = SplitMix64::new(0x5748_4543_4B31);
    let m = manifest(&[], RecordCounts::default());
    for round in 0..600 {
        let len = match round {
            0..=299 => round,
            _ => (rng.next() % 6_000) as usize,
        };
        let bytes = garbage(&mut rng, len);
        let found = check_bytes("garbage", &bytes, &m);
        assert_answer_has_the_promised_form(&found, len as u64 / 128, &format!("round {round}, {len} bytes"));
        assert!(len == 0 || found.contains(&W1), "round {round}: the manifest describes an empty file");
    }
}

// @spec NC-GYM-CARD-WORLD-108
#[test]
fn a_manifest_at_the_limits_of_the_reader_is_judged_without_a_panic() {
    let mut rng = SplitMix64::new(0x5748_4543_4B32);
    let bytes = garbage(&mut rng, 128 * 40 + 7);
    let max = u64::MAX;
    let all_max = RecordCounts {
        total: max,
        account_open: max,
        auth_decide: max,
        auth_record: max,
        clearing: max,
        payment: 0,
        limit_set: 0,
        tick: max,
        checkpoint: max,
        end_of_stream: max,
        other: max,
    };
    let mut m = manifest(&bytes, all_max);
    m.world.requests_expected_declined = max;
    m.world.clearings_beyond_range = max;
    m.ingress_bytes = max;
    m.slot_count = max;
    m.statements_per_account = u32::MAX;
    m.generator_version = u32::MAX;
    let many_accounts = |p: &mut WorldParams| (p.accounts, p.approvals_per_account) = (1_073_741_823, 1);
    let many_approvals = |p: &mut WorldParams| (p.accounts, p.approvals_per_account) = (65_536, 65_532);
    let last_days = |p: &mut WorldParams| (p.start_date, p.end_date, p.settlement_period_s) = (47_481 - 3_659, 47_481, 60);
    let edits: [&dyn Fn(&mut WorldParams); 3] = [&many_accounts, &many_approvals, &last_days];
    for (i, edit) in edits.iter().enumerate() {
        m.params = params();
        edit(&mut m.params);
        let found = check_bytes("limits", &bytes, &m);
        assert_answer_has_the_promised_form(&found, 40, &format!("edit {i}"));
        assert!(found.contains(&W1) && found.contains(&W16), "{found:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-108
#[test]
fn a_stream_is_judged_alike_under_a_manifest_of_every_kind() {
    let mutated = Derivation::Mutated {
        base_ingress_sha256: [7; 32],
        request: MutationRequest { seed: 9, kinds: vec![("drop_leg".into(), 1)] },
        applied: vec![Applied { kind: "drop_leg".into(), application: 0, position: 5 }],
    };
    let edit = |base_kind| Derivation::Edited { base_ingress_sha256: [7; 32], base_kind, label: "cut-1".into() };
    for derivation in [mutated, edit(Kind::WellFormed), edit(Kind::Mutated)] {
        assert_eq!(findings_with("kinds", |m| m.derivation = derivation.clone()), vec![], "{derivation:?}");
        assert_eq!(findings_with("kinds", |m| (m.derivation, m.slot_count) = (derivation.clone(), 23)), vec![W16], "{derivation:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-109
#[test]
fn a_stream_that_breaks_all_sixteen_properties_is_reported_with_all_sixteen() {
    let records = {
        let mut r = edited(|r| {
            AccountOpenPayload(&mut r[2].payload).set_cycle_day(28); // W13
            r[1].domain_id = auth(2); // W8
            r[3].payload[0] = 1; // W3
            r[6].domain_id = 0; // W11
            r[10].timestamp_ns = 0; // W4, W5, W14
            r[12].primary_value += 1; // W9
            r[14].sequence_id = 7; // W6
            r[15..19].rotate_left(2); // W10, W15
            r[21].primary_value = 0; // W12
            r[24].sequence_id = 1; // W7
        });
        r[7].record_crc32 ^= 1; // W2
        r
    };
    let bytes = file_bytes(&records);
    let mut m = manifest(&bytes, counts(&records));
    m.records.total += 1; // W1
    m.slot_count += 1; // W16
    let properties: Vec<u8> = check_bytes("all", &bytes, &m).iter().map(|f| f.0).collect();
    assert_eq!(properties, (1..=16).collect::<Vec<u8>>());
}

// Cutting the clean stream after n records damages nothing that is left: what is missing is reported at n.
// @spec NC-GYM-CARD-WORLD-110
#[test]
fn a_stream_cut_after_any_record_is_reported_at_the_number_of_its_complete_records() {
    let all = clean();
    for n in 0..all.len() {
        let mut expected = Vec::new();
        if n <= 22 {
            expected.push(at(5, n as u64)); // a TICK is still to come
        }
        if [4, 14, 23].contains(&n) {
            expected.push(at(6, n as u64)); // the last record is a TICK at midnight
        }
        expected.push(at(7, n as u64));
        if n < 3 {
            expected.push(at(8, n as u64));
        }
        if [6, 8, 12, 16, 18].contains(&n) {
            expected.push(at(9, n as u64)); // the last record is an AUTH_DECIDE
        }
        assert_eq!(findings("cut", &all[..n]), expected, "cut after {n} records");
    }
}

// @spec NC-GYM-CARD-WORLD-110
#[test]
fn of_several_records_that_break_one_property_the_first_is_reported() {
    let r = edited(|r| {
        for i in [15, 16, 17, 18] {
            r[i].primary_value = 0;
        }
        for i in [9, 19, 22] {
            r[i].domain_id = 1;
        }
    });
    assert_eq!(findings("first", &r), vec![at(3, 9), at(12, 15)]);
}

// @spec NC-GYM-CARD-WORLD-224
#[test]
fn w1_and_w16_carry_no_position() {
    let found = findings_with("no-position", |m| {
        m.records.total += 1;
        m.slot_count += 1;
    });
    assert_eq!(found, vec![(1, None), (16, None)]);
}

// ---- W1 ----

// @spec NC-GYM-CARD-WORLD-111
#[test]
fn w1_is_reported_for_a_length_a_hash_or_any_record_count_that_is_not_the_manifests() {
    let edits: [(&str, fn(&mut Manifest)); 12] = [
        ("sha256", |m| m.ingress_sha256[31] ^= 1),
        ("bytes", |m| m.ingress_bytes += 128),
        ("total", |m| m.records.total -= 1),
        ("a total whose length in bytes wraps to the right one", |m| m.records.total += 1 << 57),
        ("account_open", |m| m.records.account_open += 1),
        ("auth_decide", |m| m.records.auth_decide -= 1),
        ("auth_record", |m| m.records.auth_record += 1),
        ("clearing", |m| m.records.clearing -= 1),
        ("tick", |m| m.records.tick += 1),
        ("checkpoint", |m| m.records.checkpoint -= 1),
        ("end_of_stream", |m| m.records.end_of_stream = 0),
        ("other", |m| m.records.other = 1),
    ];
    for (name, edit) in edits {
        assert_eq!(findings_with("w1", edit), vec![W1], "{name}");
    }
}

// @spec NC-GYM-CARD-WORLD-111, NC-GYM-CARD-WORLD-108
#[test]
fn an_incomplete_last_record_breaks_w1_alone_even_when_the_manifest_has_its_length_and_hash() {
    let records = clean();
    for extra in [1, 50, 127] {
        let mut bytes = file_bytes(&records);
        bytes.extend(vec![0xFC; extra]);
        assert_eq!(check_bytes("partial", &bytes, &manifest(&bytes, counts(&records))), vec![W1], "{extra} bytes more");
    }
}

// @spec NC-GYM-CARD-WORLD-223
#[test]
fn records_are_counted_by_status_then_by_category_whatever_their_crc() {
    let mut r = edited(|r| {
        r[3].category_code = 2; // still a TICK
        r[5].status_flag = 0x02; // still an AUTH_DECIDE
        r[21].category_code = 9; // no kind
    });
    r[17].record_crc32 ^= 1; // still an AUTH_DECIDE
    let bytes = file_bytes(&r);
    let right = RecordCounts {
        total: 25,
        account_open: 3,
        auth_decide: 5,
        auth_record: 5,
        clearing: 2,
        payment: 0,
        limit_set: 0,
        tick: 5,
        checkpoint: 3,
        end_of_stream: 1,
        other: 1,
    };
    let rest = [at(2, 17), at(3, 3), at(9, 21)];
    assert_eq!(check_bytes("kinds-counted", &bytes, &manifest(&bytes, right.clone())), rest);

    let as_in_the_base = RecordCounts { clearing: 3, other: 0, ..right };
    let mut m = manifest(&bytes, as_in_the_base);
    m.world.clearings = 2;
    assert_eq!(check_bytes("kinds-counted", &bytes, &m), [&[W1][..], &rest].concat());
}

// ---- W2, W3 ----

// @spec NC-GYM-CARD-WORLD-112
#[test]
fn w2_is_reported_for_a_wrong_crc_and_for_a_missing_crc_flag_on_data_and_control_records() {
    for i in [0, 3, 4, 7, 21, 24] {
        let mut r = clean();
        r[i].record_crc32 ^= 1 << 31;
        assert_eq!(findings("w2", &r), vec![at(2, i as u64)], "wrong CRC at {i}");

        let r = edited(|r| r[i].record_flags = 0);
        assert_eq!(findings("w2", &r), vec![at(2, i as u64)], "matching CRC without the flag at {i}");

        let mut r = clean();
        (r[i].record_flags, r[i].record_crc32) = (0, 0);
        assert_eq!(findings("w2", &r), vec![at(2, i as u64)], "neither flag nor CRC at {i}");
    }
}

// @spec NC-GYM-CARD-WORLD-113
#[test]
fn w3_is_reported_for_a_status_a_layout_or_a_secondary_value_no_data_record_has() {
    for status in [0x00, 0x02, 0x7F, 0xEE, 0xFD] {
        assert_eq!(findings("w3", &edited(|r| r[5].status_flag = status)), vec![at(3, 5)], "status {status:#04x}");
    }
    for layout in [0x00, 0x01, 0x05, 0xA1] {
        assert_eq!(findings("w3", &edited(|r| r[5].layout_id = layout)), vec![at(3, 5)], "layout {layout:#04x}");
    }
    assert_eq!(findings("w3", &edited(|r| r[21].secondary_value = 1 << 63)), vec![at(3, 21)]);
}

// @spec NC-GYM-CARD-WORLD-113
#[test]
fn w3_is_reported_for_a_category_no_rule_defines() {
    for category in [0, 5, 65_535] {
        let r = edited(|r| r[21].category_code = category);
        assert_eq!(findings("w3", &r), vec![at(3, 21), at(9, 21)], "category {category}");
    }
}

// @spec NC-GYM-CARD-WORLD-113
#[test]
fn w3_is_reported_for_a_payload_byte_the_rules_list_as_zero_for_the_records_kind() {
    for byte in [1, 14, 63] {
        assert_eq!(findings("w3", &edited(|r| r[1].payload[byte] = 1)), vec![at(3, 1)], "ACCOUNT_OPEN byte {byte}");
    }
    for byte in [16, 40, 63] {
        let r = edited(|r| (r[15].payload[byte], r[16].payload[byte]) = (1, 1));
        assert_eq!(findings("w3", &r), vec![at(3, 15)], "AUTH_DECIDE byte {byte}");
        // On one leg alone the byte also makes it differ from its partner, or from the request it clears.
        let r = edited(|r| r[16].payload[byte] = 1);
        assert_eq!(findings("w3", &r), vec![at(3, 16), at(9, 16)], "AUTH_RECORD byte {byte}");
        let r = edited(|r| r[20].payload[byte] = 1);
        assert_eq!(findings("w3", &r), vec![at(3, 20), at(14, 20)], "CLEARING byte {byte}");
    }
}

// @spec NC-GYM-CARD-WORLD-114
#[test]
fn w3_is_reported_for_a_non_zero_field_of_a_control_record() {
    let edits: [(&str, fn(&mut WireRecord)); 7] = [
        ("domain_id", |r| r.domain_id = 1),
        ("category_code", |r| r.category_code = 1),
        ("layout_id", |r| r.layout_id = 0xA0),
        ("primary_value", |r| r.primary_value = 1),
        ("secondary_value", |r| r.secondary_value = 1),
        ("payload byte 0", |r| r.payload[0] = 1),
        ("payload byte 63", |r| r.payload[63] = 1),
    ];
    for i in [9, 14, 24] {
        for (name, edit) in edits {
            assert_eq!(findings("w3", &edited(|r| edit(&mut r[i]))), vec![at(3, i as u64)], "{name} at {i}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-114
#[test]
fn w3_is_reported_for_a_non_zero_dead_letter_field_reserved_flag_or_scratch_byte_of_any_record() {
    let edits: [(&str, fn(&mut WireRecord)); 7] = [
        ("dlq_op_index", |r| r.dlq_op_index = 1),
        ("dlq_reason, low byte", |r| r.dlq_reason = 1),
        ("dlq_reason, high byte", |r| r.dlq_reason = 0x100),
        ("flag bit 1", |r| r.record_flags = 0x03),
        ("flag bit 7", |r| r.record_flags = 0x81),
        ("scratch byte 0", |r| r.op_scratch[0] = 1),
        ("scratch byte 15", |r| r.op_scratch[15] = 1),
    ];
    for i in [0, 5, 6, 9, 14, 21, 24] {
        for (name, edit) in edits {
            assert_eq!(findings("w3", &edited(|r| edit(&mut r[i]))), vec![at(3, i as u64)], "{name} at {i}");
        }
    }
}

// ---- W4 to W7 ----

// @spec NC-GYM-CARD-WORLD-115
#[test]
fn w4_is_reported_at_the_record_stamped_before_the_one_in_front_of_it() {
    let r = edited(|r| (r[7].timestamp_ns, r[8].timestamp_ns) = (S + 100 * SEC - 1, S + 100 * SEC - 1));
    assert_eq!(findings("w4", &r), vec![at(4, 7)]);
}

// @spec NC-GYM-CARD-WORLD-116
#[test]
fn w5_is_reported_for_a_tick_with_a_wrong_stamp_or_number() {
    assert_eq!(findings("w5", &edited(|r| r[9].timestamp_ns += 1)), vec![at(5, 9)]);
    assert_eq!(findings("w5", &edited(|r| r[9].sequence_id = 3)), vec![at(5, 9)]);
    assert_eq!(findings("w5", &edited(|r| r[3].sequence_id = 0)), vec![at(5, 3)]);
}

// @spec NC-GYM-CARD-WORLD-116
#[test]
fn w5_is_reported_where_a_tick_is_missing_and_at_one_too_many() {
    let missing = edited(|r| { r.remove(9); });
    assert_eq!(findings("w5", &missing), vec![at(5, 9)]);
    let extra = edited(|r| r.insert(11, record::tick(3, S + HALF_DAY + 15 * SEC)));
    assert_eq!(findings("w5", &extra), vec![at(5, 11)]);
}

// @spec NC-GYM-CARD-WORLD-117
#[test]
fn w5_is_reported_for_a_data_record_outside_the_window_it_stands_in() {
    let boundary = S + DAY_NS + HALF_DAY;
    let stamp = |t: u64| move |r: &mut Vec<WireRecord>| (r[17].timestamp_ns, r[18].timestamp_ns) = (t, t);
    assert_eq!(findings("w5", &edited(stamp(boundary - 1))), vec![], "the last nanosecond of the window");
    assert_eq!(findings("w5", &edited(stamp(boundary))), vec![at(5, 17), at(15, 19)], "the next boundary, before its TICK");

    assert_eq!(findings("w5", &edited(|r| r[10].timestamp_ns = S + HALF_DAY)), vec![], "the first nanosecond of the window");
    let early = edited(|r| r[10].timestamp_ns = S + HALF_DAY - 1);
    assert_eq!(findings("w5", &early), vec![at(4, 10), at(5, 10)], "just before the boundary, after its TICK");
}

// @spec NC-GYM-CARD-WORLD-118
#[test]
fn w6_is_reported_where_the_checkpoint_after_a_midnight_tick_is_missing_or_misstamped() {
    assert_eq!(findings("w6", &edited(|r| { r.remove(14); })), vec![at(6, 14)]);
    assert_eq!(findings("w6", &edited(|r| r[14].timestamp_ns += 1)), vec![at(6, 14)]);
    // A TICK owes a CHECKPOINT by its stamp, whichever boundary it stands for.
    let r = edited(|r| r[9].timestamp_ns = S + DAY_NS);
    assert_eq!(findings("w6", &r), vec![at(4, 10), at(5, 9), at(6, 10)]);
}

// @spec NC-GYM-CARD-WORLD-118
#[test]
fn w6_is_reported_for_a_checkpoint_elsewhere_and_for_a_wrong_epoch() {
    let r = edited(|r| r.insert(10, record::checkpoint(2, S + HALF_DAY)));
    assert_eq!(findings("w6", &r), vec![at(6, 10)], "after a TICK at noon");
    let r = edited(|r| r.insert(15, record::checkpoint(3, S + DAY_NS)));
    assert_eq!(findings("w6", &r), vec![at(6, 15)], "a second one after the same TICK");
    assert_eq!(findings("w6", &edited(|r| r[14].sequence_id = 3)), vec![at(6, 14)]);
    assert_eq!(findings("w6", &edited(|r| r[4].sequence_id = 0)), vec![at(6, 4)]);
}

// @spec NC-GYM-CARD-WORLD-119
#[test]
fn w7_is_reported_for_an_end_that_is_misstamped_numbered_missing_or_repeated() {
    assert_eq!(findings("w7", &edited(|r| r[24].timestamp_ns += 1)), vec![at(7, 24)]);
    assert_eq!(findings("w7", &edited(|r| r[24].sequence_id = 6)), vec![at(7, 24)]);
    assert_eq!(findings("w7", &edited(|r| { r.pop(); })), vec![at(7, 24)]);
    assert_eq!(findings("w7", &edited(|r| r.push(record::end_of_stream(S + 2 * DAY_NS)))), vec![at(7, 25)]);
}

// @spec NC-GYM-CARD-WORLD-119, NC-GYM-CARD-WORLD-110
#[test]
fn w7_is_reported_for_an_end_not_preceded_by_tick_and_checkpoint_and_for_a_record_after_the_end() {
    let r = edited(|r| { r.remove(23); });
    assert_eq!(findings("w7", &r), vec![at(6, 23), at(7, 23)], "TICK, END_OF_STREAM");
    let r = edited(|r| r.swap(22, 23));
    assert_eq!(findings("w7", &r), vec![at(6, 22), at(7, 24), at(15, 23)], "CHECKPOINT, TICK, END_OF_STREAM");
    // Up to position 15 this could be a whole file as far as W7 goes; the record after it says otherwise.
    let r = edited(|r| r.insert(15, record::end_of_stream(S + 2 * DAY_NS)));
    assert_eq!(findings("w7", &r), vec![at(4, 16), at(7, 16)]);
}

// ---- W8 to W10 ----

// @spec NC-GYM-CARD-WORLD-120
#[test]
fn w8_is_reported_for_openings_missing_misstamped_or_out_of_account_order() {
    let r = edited(|r| {
        r.remove(2);
        renumber(r);
    });
    assert_eq!(findings("w8", &r), vec![at(8, 2)], "the TICK stands where the opening of account 2 belongs");
    assert_eq!(findings("w8", &edited(|r| r[2].timestamp_ns += 1)), vec![at(8, 2)]);
    assert_eq!(findings("w8", &edited(|r| r[0].timestamp_ns = S - DAY_NS)), vec![at(8, 0)], "a day before the range, not a period");
    let r = edited(|r| (r[0].domain_id, r[1].domain_id) = (auth(1), auth(0)));
    assert_eq!(findings("w8", &r), vec![at(8, 0), at(15, 1)]);
}

// @spec NC-GYM-CARD-WORLD-120
#[test]
fn w8_is_reported_for_one_record_too_many_before_the_first_tick_and_for_an_opening_after_it() {
    let insert = |i: usize, t: u64| {
        edited(|r| {
            let mut again = open(1_000, 2, 800_000, 27);
            again.timestamp_ns = t;
            r.insert(i, again);
            renumber(r);
        })
    };
    assert_eq!(findings("w8", &insert(3, S - 1)), vec![at(8, 3)]);
    assert_eq!(findings("w8", &insert(5, S + 50 * SEC)), vec![at(8, 5)]);
    let r = edited(|r| r.insert(3, record::checkpoint(1, S - 1)));
    assert_eq!(findings("w8", &r), vec![at(6, 3), at(8, 3)], "a CHECKPOINT among the openings");
}

// @spec NC-GYM-CARD-WORLD-121
#[test]
fn w9_is_reported_for_a_leg_that_is_missing_repeated_or_out_of_order() {
    assert_eq!(findings("w9", &edited(|r| { r.remove(8); })), vec![at(9, 8)], "no AUTH_RECORD");
    assert_eq!(findings("w9", &edited(|r| { r.remove(7); })), vec![at(9, 7)], "no AUTH_DECIDE");
    assert_eq!(findings("w9", &edited(|r| r.swap(7, 8))), vec![at(9, 7)], "legs exchanged");
    assert_eq!(findings("w9", &edited(|r| r.insert(8, r[7]))), vec![at(9, 8)], "AUTH_DECIDE twice");
    assert_eq!(findings("w9", &edited(|r| r.insert(9, r[8]))), vec![at(9, 9)], "AUTH_RECORD twice");
    assert_eq!(findings("w9", &edited(|r| r.insert(11, r[10]))), vec![at(9, 11), at(14, 11)], "CLEARING twice");
}

// @spec NC-GYM-CARD-WORLD-121
#[test]
fn w9_is_reported_for_two_openings_in_one_message_and_for_a_request_cut_short_by_the_next_message() {
    let openings = edited(|r| {
        r[1].sequence_id = 1;
        renumber(r);
    });
    assert_eq!(findings("w9", &openings), vec![at(9, 1)]);
    assert_eq!(findings("w9", &edited(|r| { r.remove(16); })), vec![at(9, 16)], "another request follows the AUTH_DECIDE");
}

// @spec NC-GYM-CARD-WORLD-121
#[test]
fn w9_is_reported_for_legs_that_differ_in_time_amount_or_payload() {
    assert_eq!(findings("w9", &edited(|r| r[8].timestamp_ns += 1)), vec![at(9, 8)]);
    assert_eq!(findings("w9", &edited(|r| r[8].primary_value += 1)), vec![at(9, 8)]);
    assert_eq!(findings("w9", &edited(|r| patch_legs(r, &[16], |p| p.set_merchant(2)))), vec![at(9, 16)]);
}

// @spec NC-GYM-CARD-WORLD-121
#[test]
fn w9_is_reported_at_the_control_record_that_splits_a_message() {
    let r = edited(|r| r.swap(8, 9));
    // The second half is a message of its own, with a number and a request number already used.
    assert_eq!(findings("w9", &r), vec![at(4, 9), at(5, 9), at(9, 8), at(10, 9)]);
}

// @spec NC-GYM-CARD-WORLD-122
#[test]
fn w10_is_reported_for_a_message_number_that_does_not_follow() {
    assert_eq!(findings("w10", &edited(|r| r[0].sequence_id = 0)), vec![at(10, 0)]);
    assert_eq!(findings("w10", &edited(|r| r[10].sequence_id = 5)), vec![at(10, 10)], "a TICK stands between it and message 5");
    assert_eq!(findings("w10", &edited(|r| (r[17].sequence_id, r[18].sequence_id) = (u64::MAX, u64::MAX))), vec![at(10, 17)]);
}

/// Gives the request at `i` another approval slot in both legs.
fn readdress(r: &mut [WireRecord], i: usize, approval_slot: u32) {
    patch_legs(r, &[i, i + 1], |p| p.set_approval_slot(approval_slot));
    r[i + 1].domain_id = approval_slot;
}

// @spec NC-GYM-CARD-WORLD-122
#[test]
fn w10_is_reported_for_a_request_number_skipped_or_repeated() {
    assert_eq!(findings("w10", &edited(|r| readdress(r, 15, approval(0, 3)))), vec![at(10, 15)]);
    // The clearing of a0 n1 now finds the repeated request first, whose amount is another.
    assert_eq!(findings("w10", &edited(|r| readdress(r, 15, approval(0, 1)))), vec![at(10, 15), at(14, 20)]);
}

// @spec NC-GYM-CARD-WORLD-122
#[test]
fn w10_leaves_a_request_whose_account_slot_is_no_auth_slot_to_w11() {
    let r = edited(|r| patch_legs(r, &[17, 18], |p| p.set_account_slot(4)));
    assert_eq!(findings("w10", &r), vec![at(11, 17)]);
}

// @spec NC-GYM-CARD-WORLD-122
#[test]
fn w10_judges_the_request_number_of_a_request_that_has_only_its_auth_record() {
    let r = edited(|r| {
        readdress(r, 15, approval(0, 3));
        r.remove(15);
    });
    assert_eq!(findings("w10", &r), vec![at(9, 15), at(10, 15)]);
}

// The fifth request of an account with four approval slots has no slot. `approval(0, 4)` is, by the
// formula alone, the first slot of account 1.
// @spec NC-GYM-CARD-WORLD-122
#[test]
fn w10_is_reported_for_a_request_beyond_the_accounts_approval_slots_whatever_slot_it_names() {
    let r = edited(|r| {
        let fourth = request(leg(1_000, DAY_NS + 6 * SEC, 0, 3, 100, 0));
        let fifth = request(leg(1_001, DAY_NS + 7 * SEC, 0, 4, 100, 0));
        r.splice(19..19, [fourth, fifth].concat());
        renumber(r);
    });
    // The clearing of a1 n0, now at 25, finds the fifth request first.
    assert_eq!(findings("w10", &r), vec![at(10, 21), at(11, 21), at(14, 25)]);
}

// ---- W11 to W13 ----

// @spec NC-GYM-CARD-WORLD-123
#[test]
fn w11_is_reported_for_a_domain_id_that_is_not_the_slot_of_the_records_kind() {
    for slot in [0, auth(0), 6, approval(2, 0), 22, u32::MAX] {
        assert_eq!(findings("w11", &edited(|r| r[17].domain_id = slot)), vec![at(11, 17)], "AUTH_DECIDE at slot {slot}");
    }
    for slot in [0, auth(2), approval(2, 1), 22] {
        assert_eq!(findings("w11", &edited(|r| r[18].domain_id = slot)), vec![at(11, 18)], "AUTH_RECORD at slot {slot}");
        assert_eq!(findings("w11", &edited(|r| r[21].domain_id = slot)), vec![at(11, 21)], "CLEARING at slot {slot}");
    }
    for slot in [4, approval(2, 0), 22] {
        assert_eq!(findings("w11", &edited(|r| r[2].domain_id = slot)), vec![at(8, 2), at(11, 2)], "ACCOUNT_OPEN at slot {slot}");
    }
}

// @spec NC-GYM-CARD-WORLD-123
#[test]
fn w11_is_reported_for_slots_of_two_accounts_and_for_another_accounts_issuer() {
    // Slot 5 is the ledger of the right account: still no `account_slot`.
    for slot in [auth(0), 5, 0, 22] {
        let r = edited(|r| patch_legs(r, &[21], |p| p.set_account_slot(slot)));
        assert_eq!(findings("w11", &r), vec![at(11, 21), at(14, 21)], "account_slot {slot}");
    }
    for issuer in [0, 2, 3] {
        let r = edited(|r| patch_legs(r, &[17, 18], |p| p.set_issuer(issuer)));
        assert_eq!(findings("w11", &r), vec![at(11, 17)], "issuer {issuer} for account 2 of issuer 1");
    }
}

// @spec NC-GYM-CARD-WORLD-124
#[test]
fn w12_is_reported_for_an_amount_outside_one_to_max_amount() {
    let amounts = |v: i64| edited(|r| (r[17].primary_value, r[18].primary_value) = (v, v));
    for v in [1, MAX_AMOUNT] {
        assert_eq!(findings("w12", &amounts(v)), vec![], "{v}");
    }
    for v in [0, -1, MAX_AMOUNT + 1, i64::MAX, i64::MIN] {
        assert_eq!(findings("w12", &amounts(v)), vec![at(12, 17)], "{v}");
    }
    assert_eq!(findings("w12", &edited(|r| r[2].primary_value = 0)), vec![at(12, 2), at(13, 2)], "a credit limit");
    let r = edited(|r| (r[21].category_code, r[21].primary_value) = (5, 0));
    assert_eq!(findings("w12", &r), vec![at(3, 21), at(9, 21), at(12, 21)], "a data record of no known kind");
}

// @spec NC-GYM-CARD-WORLD-125
#[test]
fn w13_is_reported_for_a_credit_limit_no_band_gives_and_a_cycle_day_out_of_range() {
    for limit in [50_000, 60_000, 150_000, 160_000, 800_000] {
        assert_eq!(findings("w13", &edited(|r| r[1].primary_value = limit)), vec![], "limit {limit}");
    }
    for limit in [49_999, 40_000, 55_000, 150_001, 155_000, 805_000, 810_000] {
        assert_eq!(findings("w13", &edited(|r| r[1].primary_value = limit)), vec![at(13, 1)], "limit {limit}");
    }
    let cycle_day = |d: u8| edited(|r| AccountOpenPayload(&mut r[1].payload).set_cycle_day(d));
    for d in [2, 27] {
        assert_eq!(findings("w13", &cycle_day(d)), vec![], "cycle day {d}");
    }
    for d in [0, 1, 28, 255] {
        assert_eq!(findings("w13", &cycle_day(d)), vec![at(13, 1)], "cycle day {d}");
    }
}

// @spec NC-GYM-CARD-WORLD-126
#[test]
fn w13_is_reported_for_an_unknown_merchant_an_unknown_mcc_and_a_merchant_with_two_mccs() {
    let sale = |merchant: u32, mcc: u16| {
        edited(|r| {
            patch_legs(r, &[17, 18], |p| {
                p.set_merchant(merchant);
                p.set_mcc(mcc);
            })
        })
    };
    assert_eq!(findings("w13", &sale(2, 5812)), vec![], "merchant 2 sells nothing else");
    assert_eq!(findings("w13", &sale(3, 5411)), vec![at(13, 17)]);
    assert_eq!(findings("w13", &sale(u32::MAX, 5411)), vec![at(13, 17)]);
    assert_eq!(findings("w13", &sale(2, 5999)), vec![at(13, 17)]);
    assert_eq!(findings("w13", &sale(0, 5812)), vec![at(13, 17)], "merchant 0 sold under 5411 before");
    let clearing = edited(|r| patch_legs(r, &[21], |p| p.set_merchant(3)));
    assert_eq!(findings("w13", &clearing), vec![at(13, 21), at(14, 21)]);
}

// @spec NC-GYM-CARD-WORLD-123, NC-GYM-CARD-WORLD-124, NC-GYM-CARD-WORLD-126
#[test]
fn w11_w12_and_w13_judge_the_auth_record_leg_by_itself() {
    // Each edit also makes the leg differ from its AUTH_DECIDE.
    let issuer = edited(|r| patch_legs(r, &[18], |p| p.set_issuer(2)));
    assert_eq!(findings("auth-record", &issuer), vec![at(9, 18), at(11, 18)]);
    assert_eq!(findings("auth-record", &edited(|r| r[18].primary_value = 0)), vec![at(9, 18), at(12, 18)]);
    let merchant = edited(|r| patch_legs(r, &[18], |p| p.set_merchant(3)));
    assert_eq!(findings("auth-record", &merchant), vec![at(9, 18), at(13, 18)]);
}

// ---- W14 to W16 ----

/// The clean stream with one more clearing at position `i`, messages numbered again.
fn with_clearing(i: usize, l: Leg) -> Vec<WireRecord> {
    edited(|r| {
        r.insert(i, l.clearing());
        renumber(r);
    })
}

// @spec NC-GYM-CARD-WORLD-127
#[test]
fn w14_is_reported_for_a_clearing_without_an_earlier_request_or_not_after_it_in_time() {
    let never_made = edited(|r| {
        patch_legs(r, &[21], |p| p.set_approval_slot(approval(1, 1)));
        r[21].domain_id = approval(1, 1);
    });
    assert_eq!(findings("w14", &never_made), vec![at(14, 21)]);
    let before = with_clearing(5, leg(1_000, 50 * SEC, 2, 0, 5_000, 2));
    assert_eq!(findings("w14", &before), vec![at(14, 5)], "the request comes later in the file");
    let same_time = with_clearing(19, leg(1_000, DAY_NS + 5 * SEC, 2, 0, 5_000, 2));
    assert_eq!(findings("w14", &same_time), vec![at(14, 19)]);
    let after = with_clearing(19, leg(1_000, DAY_NS + 5 * SEC + 1, 2, 0, 5_000, 2));
    assert_eq!(findings("w14", &after), vec![]);
}

// @spec NC-GYM-CARD-WORLD-127
#[test]
fn w14_is_reported_for_another_amount_another_payload_and_a_second_clearing() {
    assert_eq!(findings("w14", &edited(|r| r[21].primary_value += 1)), vec![at(14, 21)]);
    let other_merchant = edited(|r| {
        patch_legs(r, &[21], |p| {
            p.set_merchant(0);
            p.set_mcc(5411);
        })
    });
    assert_eq!(findings("w14", &other_merchant), vec![at(14, 21)]);
    let second = with_clearing(22, leg(1_000, DAY_NS + HALF_DAY + 31 * SEC, 1, 0, 2_000, 1));
    assert_eq!(findings("w14", &second), vec![at(14, 22)]);
}

// @spec NC-GYM-CARD-WORLD-128
#[test]
fn w15_is_reported_for_records_of_one_timestamp_out_of_rank_or_out_of_order_within_a_rank() {
    let requests = edited(|r| {
        r[15..19].rotate_left(2);
        renumber(r);
    });
    assert_eq!(findings("w15", &requests), vec![at(15, 17)]);
    let clearings = edited(|r| {
        r.swap(20, 21);
        renumber(r);
    });
    assert_eq!(findings("w15", &clearings), vec![at(15, 21)]);
    let clearing_before_request = edited(|r| (r[11].timestamp_ns, r[12].timestamp_ns) = (r[10].timestamp_ns, r[10].timestamp_ns));
    assert_eq!(findings("w15", &clearing_before_request), vec![at(15, 11)]);
    let openings = edited(|r| (r[1].domain_id, r[2].domain_id) = (auth(2), auth(1)));
    assert_eq!(findings("w15", &openings), vec![at(8, 1), at(15, 2)]);
    let no_account = edited(|r| r[2].domain_id = 0);
    assert_eq!(findings("w15", &no_account), vec![at(8, 2), at(11, 2), at(15, 2)], "an opening is placed by its domain_id as a number");
    let end_first = edited(|r| r.insert(10, record::end_of_stream(r[10].timestamp_ns)));
    assert_eq!(findings("w15", &end_first), vec![at(7, 10), at(15, 11)], "END_OF_STREAM before a clearing");
}

// @spec NC-GYM-CARD-WORLD-127
#[test]
fn w14_counts_the_clearings_of_a_request_and_not_those_of_its_slot() {
    // a0 n0 is requested and cleared, then its number is used again and that request is cleared too.
    let r = edited(|r| {
        let again = request(leg(1_000, HALF_DAY + 12 * SEC, 0, 0, 1_000, 0));
        r.splice(11..11, again);
        r.insert(13, leg(1_001, HALF_DAY + 13 * SEC, 0, 0, 1_000, 0).clearing());
        renumber(r);
    });
    assert_eq!(findings("w14", &r), vec![at(10, 11)]);
}

/// A data record of no known kind made from `r`.
fn unknown(mut r: WireRecord, message: u64) -> WireRecord {
    (r.category_code, r.sequence_id) = (9, message);
    r
}

// @spec NC-GYM-CARD-WORLD-128
#[test]
fn w15_passes_over_a_data_record_of_no_known_kind() {
    // The clearings stand in the wrong order; they are compared across the record between them.
    let r = edited(|r| {
        r.swap(20, 21);
        r.insert(21, unknown(r[20], 1_000));
        renumber(r);
    });
    assert_eq!(findings("w15", &r), vec![at(3, 21), at(9, 21), at(15, 22)]);
}

// @spec NC-GYM-CARD-WORLD-129
#[test]
fn w16_is_reported_for_every_derived_line_that_does_not_follow_from_parameters_and_stream() {
    let edits: [(&str, fn(&mut Manifest)); 7] = [
        ("statements_per_account", |m| m.statements_per_account = 2),
        ("slot_count", |m| m.slot_count = 21),
        ("requests, with a matching sum", |m| (m.world.requests, m.world.requests_expected_approved) = (6, 6)),
        ("the sum", |m| m.world.requests_expected_declined = 1),
        ("a sum that wraps to the right one", |m| (m.world.requests_expected_approved, m.world.requests_expected_declined) = (u64::MAX, 6)),
        ("clearings", |m| m.world.clearings = 2),
        ("clearings, far off", |m| m.world.clearings = u64::MAX),
    ];
    for (name, edit) in edits {
        assert_eq!(findings_with("w16", edit), vec![W16], "{name}");
    }
    let split = |m: &mut Manifest| (m.world.requests_expected_approved, m.world.requests_expected_declined) = (2, 3);
    assert_eq!(findings_with("w16", split), vec![], "any two expectations that add up");
}

// @spec NC-GYM-CARD-WORLD-225
#[test]
fn w11_w13_and_w14_pass_over_a_data_record_of_no_known_kind() {
    let wild = edited(|r| {
        r[21].category_code = 9;
        r[21].domain_id = u32::MAX;
        r[21].payload = [0xFF; 64];
    });
    assert_eq!(findings("passed-over", &wild), vec![at(3, 21), at(9, 21)]);

    // It fixes no mcc for the merchant it seems to name, and it is no clearing of the request it seems to name.
    let r = edited(|r| {
        let mut sale = unknown(r[5], 1_000);
        LegPayload(&mut sale.payload).set_merchant(2);
        LegPayload(&mut sale.payload).set_mcc(5812);
        r.insert(5, sale);
        r.insert(11, unknown(r[11], 1_001));
        renumber(r);
    });
    assert_eq!(findings("passed-over", &r), vec![at(3, 5), at(9, 5)]);
}

// ---- files ----

// The lines belong to the group "Files and durability"; these are their clauses about `world::check`.
// @spec NC-GYM-CARD-WORLD-211, NC-GYM-CARD-WORLD-210
#[test]
fn a_missing_stream_file_is_exit_66_and_an_unreadable_one_exit_74() {
    let m = manifest(&[], RecordCounts::default());
    let missing = scratch("there-is-no-such-file");
    assert_eq!(world::check(&missing, &m).unwrap_err().exit, 66);
    let directory = scratch("a-directory");
    std::fs::create_dir_all(&directory).unwrap();
    assert_eq!(world::check(&directory, &m).unwrap_err().exit, 74);
}
