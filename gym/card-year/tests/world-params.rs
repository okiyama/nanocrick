// lane: world-params
//! The parameters, the manifest and the two files of a stream (`world-design.md` §2, §5.4, §6), through the
//! public interface. The steps of writing a file are tested in `src/world/files/tests.rs`.

use nc_gym_card::wire::{RecordClass, RecordKind};
use nc_gym_card::world::{
    check, generate, generate_with, manifest_for_edited, mutate, ActivityClass, Applied, Category, Derivation, HoldParams, Kind, LateFeeParams, LimitBand, LimitParams, Manifest, ModelAnswer,
    MutationRequest, OracleModel, PaymentParams, RecordCountChoice, RecordCounts, ReferenceModel, Rules, StatementAsked, WorldCounts, WorldError, WorldParams,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Rules version 2: the payment settings, the sets that have them, and their manifest.
#[path = "world-params/pay.rs"]
mod pay;
/// Rules version 3: the late fee amounts, the set that has them, their two lines of the manifest and the commands over
/// a manifest that lacks them.
#[path = "world-params/fees.rs"]
mod fees;
/// Rules version 4: the term of a hold and the share never cleared, the set that has them, their three lines of the
/// manifest and the commands over a manifest that lacks them.
#[path = "world-params/holds.rs"]
mod holds;
/// Rules version 5: the settings of the request limits, the set that has them, their seven lines of the manifest and the
/// commands over a manifest that lacks them.
#[path = "world-params/limits.rs"]
mod limits;

/// The manifest of the default world, as `world-design.md` §6.1 prints it, without its last line. The texts of this
/// file are changed in this form and get the line `identity` that belongs to them afterwards, by [`stated`], so that
/// a refusal is one of the grammar and not of the hash.
const SLICE_MANIFEST: &str = "\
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
";

// ---------------------------------------------------------------------------------------------- helpers

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("world-params-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Every entry of a directory with its content, inode and time of change, so that a file that was written
/// again with the same bytes shows as well.
fn snapshot(dir: &Path) -> BTreeMap<String, (Vec<u8>, u64, i64, i64)> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            let m = e.metadata().unwrap();
            (e.file_name().into_string().unwrap(), (std::fs::read(e.path()).unwrap_or_default(), m.ino(), m.mtime(), m.mtime_nsec()))
        })
        .collect()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn unhex(text: &str) -> [u8; 32] {
    std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
}

#[track_caller]
fn refused<T: std::fmt::Debug>(result: Result<T, WorldError>, exit: i32, what: &str) -> String {
    let e = result.expect_err(what);
    assert_eq!(e.exit, exit, "{what}: {e:?}");
    e.message
}

/// Whether `message` names `word` as a word of its own, so that `accounts` is not found in `accounts_x`.
fn names(message: &str, word: &str) -> bool {
    message.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(|w| w == word)
}

/// A manifest's text from the lines before `identity`: with that line, whatever the others say.
fn stated(lines: &str) -> String {
    let hex: String = sha256(lines.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    format!("{lines}identity = {hex}\n")
}

/// The lines before `identity` of a manifest that states its hash.
#[track_caller]
fn unstated(manifest: Vec<u8>) -> String {
    let text = String::from_utf8(manifest).unwrap();
    let lines = &text[..text.rfind("identity = ").expect("a line identity")];
    assert_eq!(text, stated(lines));
    lines.to_owned()
}

/// What the reader's message says when the line `identity` is missing or wrong, and never otherwise.
const DAMAGED: &str = "generate the stream again into another directory";

/// The value of a line of a manifest's text.
fn line<'a>(text: &'a str, name: &str) -> &'a str {
    text.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(" = ")).unwrap_or_else(|| panic!("no line {name}"))
}

/// `text` with the value of one line replaced.
fn with(text: &str, name: &str, value: &str) -> String {
    let old = format!("\n{name} = {}\n", line(text, name));
    assert_eq!(text.matches(&old).count(), 1, "{name}");
    text.replace(&old, &format!("\n{name} = {value}\n"))
}

fn slice_literal() -> WorldParams {
    let band = |weight, low, high| LimitBand { weight, low, high };
    let class = |weight, rate| ActivityClass { weight, rate };
    let category = |code, weight, low, high| Category { code, weight, low, high };
    WorldParams {
        rules: Rules::V1,
        seed: 0x4341_5244_5945_4152,
        accounts: 1_000,
        start_date: 21_184,
        end_date: 21_214,
        settlement_period_s: 3_600,
        approvals_per_account: 256,
        issuers: 4,
        merchants: 500,
        limit_bands: vec![band(40, 50_000, 150_000), band(40, 160_000, 800_000), band(20, 810_000, 2_500_000)],
        limit_step: 10_000,
        cycle_day_min: 1,
        cycle_day_max: 28,
        activity_classes: vec![class(60, 300), class(30, 1_200), class(10, 4_000)],
        candidates_per_day: 24,
        hour_weights: vec![1, 1, 1, 1, 1, 2, 4, 8, 10, 10, 10, 12, 16, 14, 10, 10, 12, 16, 18, 16, 12, 8, 5, 3],
        burst_permille: 5,
        burst_size_min: 2,
        burst_size_max: 20,
        burst_gap_max_s: 90,
        categories: vec![
            category(5411, 30, 500, 20_000),
            category(5812, 22, 800, 12_000),
            category(5541, 12, 1_500, 9_000),
            category(5999, 12, 500, 25_000),
            category(4111, 10, 200, 1_000),
            category(4899, 8, 500, 6_000),
            category(5732, 4, 2_000, 150_000),
            category(4511, 2, 8_000, 120_000),
        ],
        submission_step_s: 900,
        clearing_lag_weights: vec![55, 30, 10, 3, 2],
        prompt_permille: 20,
        prompt_max_s: 600,
    }
}

/// The values of [`SLICE_MANIFEST`].
fn slice_manifest() -> Manifest {
    Manifest {
        generator_version: 1,
        params: slice_literal(),
        statements_per_account: 1,
        slot_count: 259_001,
        records: RecordCounts {
            total: 81_955,
            account_open: 1_000,
            auth_decide: 30_131,
            auth_record: 30_131,
            clearing: 19_915,
            payment: 0,
            limit_set: 0,
            tick: 745,
            checkpoint: 32,
            end_of_stream: 1,
            other: 0,
        },
        world: WorldCounts {
            requests: 30_131,
            requests_expected_approved: 20_734,
            requests_expected_declined: 9_397,
            clearings: 19_915,
            clearings_beyond_range: 819,
            payments: 0,
            payments_beyond_range: 0,
            approvals_never_cleared: 0,
            limits_beyond_range: 0,
        },
        ingress_bytes: 10_490_240,
        ingress_sha256: unhex("d55d63687c64e00bbf8bf71dc135bbacb0e59ee2b9c81198e206e9844a4597b2"),
        derivation: Derivation::None,
    }
}

/// The further lines of a mutated manifest that a request of two kinds gives.
const MUTATED_LINES: &str = "\
base_ingress_sha256 = 00000000000000000000000000000000000000000000000000000000000000ab
mutation_seed = 00000000000000ff
mutation = drop_leg:2
mutation = corrupt_tick:1
applied = drop_leg:0:1500
applied = drop_leg:1:1200
applied = corrupt_tick:0:2000
";

const EDITED_LINES: &str = "\
base_ingress_sha256 = 00000000000000000000000000000000000000000000000000000000000000ab
base_kind = mutated
edit = cut-after-epoch-3
";

fn base_sha() -> [u8; 32] {
    let mut sha = [0; 32];
    sha[31] = 0xab;
    sha
}

fn mutated_text(further: &str) -> String {
    with(SLICE_MANIFEST, "kind", "mutated") + further
}

fn edited_text(further: &str) -> String {
    with(SLICE_MANIFEST, "kind", "edited") + further
}

fn mutated_manifest() -> Manifest {
    let applied = |kind: &str, application, position| Applied { kind: kind.into(), application, position };
    let derivation = Derivation::Mutated {
        base_ingress_sha256: base_sha(),
        request: MutationRequest { seed: 0xff, kinds: vec![("drop_leg".into(), 2), ("corrupt_tick".into(), 1)] },
        applied: vec![applied("drop_leg", 0, 1_500), applied("drop_leg", 1, 1_200), applied("corrupt_tick", 0, 2_000)],
    };
    Manifest { derivation, ..slice_manifest() }
}

fn edited_manifest() -> Manifest {
    let derivation = Derivation::Edited { base_ingress_sha256: base_sha(), base_kind: Kind::Mutated, label: "cut-after-epoch-3".into() };
    Manifest { derivation, ..slice_manifest() }
}

/// Three accounts, two days, seven purchases on each: every account makes exactly 14 requests.
fn small() -> WorldParams {
    WorldParams {
        accounts: 3,
        end_date: 21_185,
        settlement_period_s: 43_200,
        approvals_per_account: 14,
        merchants: 5,
        activity_classes: vec![ActivityClass { weight: 1, rate: 7_000 }],
        candidates_per_day: 7,
        burst_permille: 0,
        ..slice_literal()
    }
}

/// Approves two of every three `AUTH_DECIDE` legs, sends nothing else to egress and rejects nothing.
#[derive(Default)]
struct TwoOfThree {
    asked: u64,
    approved: u64,
}

impl ReferenceModel for TwoOfThree {
    fn last_statement(&self, _account: u32) -> Option<StatementAsked> {
        None
    }
    fn push(&mut self, record: &[u8; 128]) -> ModelAnswer {
        let mut egress = false;
        if class(record) == RecordClass::Data(RecordKind::AuthDecide) {
            egress = self.asked % 3 != 2;
            self.asked += 1;
            self.approved += u64::from(egress);
        }
        ModelAnswer { egress, dead_lettered: false }
    }
}

fn make(params: &WorldParams, dir: &Path) -> Result<Manifest, WorldError> {
    generate_with(params, dir, &mut TwoOfThree::default())
}

/// The class of 128 file bytes, written out here so that no other lane's code judges the files.
fn class(record: &[u8; 128]) -> RecordClass {
    match (record[22], u16::from_le_bytes([record[20], record[21]])) {
        (0xFC, _) => RecordClass::Tick,
        (0xFF, _) => RecordClass::Checkpoint,
        (0xFE, _) => RecordClass::EndOfStream,
        (_, 1) => RecordClass::Data(RecordKind::AccountOpen),
        (_, 2) => RecordClass::Data(RecordKind::AuthDecide),
        (_, 3) => RecordClass::Data(RecordKind::AuthRecord),
        (_, 4) => RecordClass::Data(RecordKind::Clearing),
        (_, 5) => RecordClass::Data(RecordKind::Payment),
        _ => RecordClass::Other,
    }
}

fn file_records(path: &Path) -> Vec<[u8; 128]> {
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(bytes.len() % 128, 0);
    bytes.chunks_exact(128).map(|c| c.try_into().unwrap()).collect()
}

// ------------------------------------------------------------------------------------------- parameters

// @spec NC-GYM-CARD-WORLD-001
#[test]
fn the_set_slice_has_every_default_of_the_two_parameter_tables() {
    assert_eq!(WorldParams::slice(), slice_literal());
}

// @spec NC-GYM-CARD-WORLD-002
#[test]
fn the_set_year_is_the_slice_with_a_later_end_more_approvals_payments_and_a_population_of_its_own() {
    let band = |weight, low, high| LimitBand { weight, low, high };
    let class = |weight, rate| ActivityClass { weight, rate };
    let expected = WorldParams {
        rules: Rules::V2(PaymentParams { payer_classes: pay::payers([65, 6, 10, 2, 10, 3, 4]), ..pay::defaults() }),
        // 2028 is a leap year: its last day is 365 days after its first.
        end_date: 21_184 + 365,
        approvals_per_account: 2_048,
        limit_bands: vec![band(20, 300_000, 800_000), band(40, 810_000, 2_000_000), band(40, 2_010_000, 4_000_000)],
        activity_classes: vec![class(60, 300), class(30, 900), class(10, 2_000)],
        ..slice_literal()
    };
    assert_eq!(WorldParams::year(), expected);
}

type Change = fn(&mut WorldParams);

fn changed(change: Change) -> WorldParams {
    let mut p = slice_literal();
    change(&mut p);
    p
}

/// `params`, which are of version 1, at each rules version, with the default settings of the later four. The term is
/// longer than the default where the clearing lags are.
fn at_each_version(params: &WorldParams) -> [WorldParams; 5] {
    let term = u32::try_from(params.clearing_lag_weights.len()).unwrap().max(7);
    let holds = HoldParams { hold_days: term, ..holds::default_holds() };
    let of_4 = Rules::V4(pay::defaults(), fees::default_fees(), holds.clone());
    let of_5 = Rules::V5(pay::defaults(), fees::default_fees(), holds, limits::default_limits());
    [slice_manifest().params.rules, pay::manifest_2().params.rules, fees::manifest_3().params.rules, of_4, of_5].map(|rules| WorldParams { rules, ..params.clone() })
}

fn rows<T: Clone>(row: T, n: usize) -> Vec<T> {
    vec![row; n]
}

fn codes(n: u16) -> Vec<Category> {
    (1..=n).map(|code| Category { code, weight: 1, low: 1, high: 1 }).collect()
}

/// One value outside the accepted ones, with the names the message must hold.
const REFUSED: &[(&[&str], Change)] = &[
    (&["accounts"], |p| p.accounts = 0),
    (&["start_date"], |p| p.start_date = 10_956),
    (&["start_date"], |p| (p.start_date, p.end_date) = (47_482, 47_482)),
    (&["start_date"], |p| (p.start_date, p.end_date) = (u32::MAX, u32::MAX)),
    (&["end_date"], |p| p.end_date = 21_183),
    (&["end_date"], |p| p.end_date = 21_184 + 3_660),
    (&["end_date"], |p| (p.start_date, p.end_date) = (47_481, 47_482)),
    (&["end_date"], |p| p.end_date = u32::MAX),
    (&["settlement_period_s"], |p| p.settlement_period_s = 0),
    (&["settlement_period_s"], |p| p.settlement_period_s = 50),
    (&["settlement_period_s"], |p| p.settlement_period_s = 61),
    (&["settlement_period_s"], |p| p.settlement_period_s = 86_399),
    (&["settlement_period_s"], |p| p.settlement_period_s = 172_800),
    (&["approvals_per_account"], |p| p.approvals_per_account = 0),
    (&["approvals_per_account"], |p| p.approvals_per_account = 65_536),
    (&["issuers"], |p| p.issuers = 0),
    (&["issuers"], |p| p.issuers = 65_536),
    (&["merchants"], |p| p.merchants = 0),
    (&["merchants"], |p| p.merchants = 1_048_577),
    (&["limit_bands"], |p| p.limit_bands.clear()),
    (&["limit_bands"], |p| p.limit_bands = rows(LimitBand { weight: 1, low: 1, high: 1 }, 17)),
    (&["limit_bands"], |p| p.limit_bands[1].weight = 0),
    (&["limit_bands"], |p| p.limit_bands[1].weight = 1_000_001),
    (&["limit_bands"], |p| p.limit_bands[1].low = 0),
    (&["limit_bands"], |p| p.limit_bands[1].low = i64::MIN),
    (&["limit_bands"], |p| p.limit_bands[1].low = 800_001),
    (&["limit_bands"], |p| p.limit_bands[1].high = 100_000_000),
    (&["limit_step"], |p| p.limit_step = 0),
    (&["limit_step"], |p| p.limit_step = -1),
    (&["limit_step"], |p| p.limit_step = 100_000_000),
    (&["cycle_day_min"], |p| p.cycle_day_min = 0),
    (&["cycle_day_max"], |p| p.cycle_day_max = 29),
    (&["cycle_day_min", "cycle_day_max"], |p| (p.cycle_day_min, p.cycle_day_max) = (6, 5)),
    (&["activity_classes"], |p| p.activity_classes.clear()),
    (&["activity_classes"], |p| p.activity_classes = rows(ActivityClass { weight: 1, rate: 1 }, 17)),
    (&["activity_classes"], |p| p.activity_classes[2].weight = 0),
    (&["activity_classes"], |p| p.activity_classes[2].weight = 1_000_001),
    (&["activity_classes"], |p| p.activity_classes[2].rate = 24_001),
    (&["candidates_per_day"], |p| p.candidates_per_day = 0),
    (&["candidates_per_day"], |p| p.candidates_per_day = 1_441),
    (&["candidates_per_day"], |p| p.candidates_per_day = u32::MAX),
    (&["hour_weights"], |p| p.hour_weights.clear()),
    (&["hour_weights"], |p| p.hour_weights = rows(1, 23)),
    (&["hour_weights"], |p| p.hour_weights = rows(1, 25)),
    (&["hour_weights"], |p| p.hour_weights[23] = 0),
    (&["hour_weights"], |p| p.hour_weights[23] = 1_000_001),
    (&["burst_permille"], |p| p.burst_permille = 1_001),
    (&["burst_size_min"], |p| p.burst_size_min = 0),
    (&["burst_size_max"], |p| (p.burst_size_max, p.burst_gap_max_s) = (1_001, 1)),
    (&["burst_size_max"], |p| p.burst_size_max = u32::MAX),
    (&["burst_size_min", "burst_size_max"], |p| (p.burst_size_min, p.burst_size_max) = (4, 3)),
    (&["burst_gap_max_s"], |p| p.burst_gap_max_s = 0),
    (&["burst_gap_max_s"], |p| (p.burst_size_min, p.burst_size_max, p.burst_gap_max_s) = (1, 1, 86_401)),
    (&["burst_gap_max_s"], |p| (p.burst_size_max, p.burst_gap_max_s) = (3, 43_201)),
    (&["burst_gap_max_s"], |p| p.burst_gap_max_s = u32::MAX),
    (&["categories"], |p| p.categories.clear()),
    (&["categories"], |p| p.categories = codes(65)),
    (&["categories"], |p| p.categories[7].code = 0),
    (&["categories"], |p| p.categories[7].code = 10_000),
    (&["categories"], |p| p.categories[7].code = 5411),
    (&["categories"], |p| p.categories[7].weight = 0),
    (&["categories"], |p| p.categories[7].weight = 1_000_001),
    (&["categories"], |p| p.categories[7].low = 0),
    (&["categories"], |p| p.categories[7].low = 120_001),
    (&["categories"], |p| p.categories[7].high = 100_000_000),
    (&["submission_step_s"], |p| p.submission_step_s = 0),
    (&["submission_step_s"], |p| p.submission_step_s = 7),
    (&["submission_step_s"], |p| p.submission_step_s = 172_800),
    (&["clearing_lag_weights"], |p| p.clearing_lag_weights.clear()),
    (&["clearing_lag_weights"], |p| p.clearing_lag_weights = rows(1, 32)),
    (&["clearing_lag_weights"], |p| p.clearing_lag_weights[0] = 0),
    (&["clearing_lag_weights"], |p| p.clearing_lag_weights[0] = 1_000_001),
    (&["prompt_permille"], |p| p.prompt_permille = 1_001),
    (&["prompt_max_s"], |p| p.prompt_max_s = 0),
    (&["prompt_max_s"], |p| p.prompt_max_s = 86_401),
];

/// Values on the edge of the accepted ones.
const ACCEPTED: &[Change] = &[
    |_| (),
    |p| p.seed = 0,
    |p| p.seed = u64::MAX,
    |p| p.accounts = 1,
    |p| (p.start_date, p.end_date) = (10_957, 10_957),
    |p| (p.start_date, p.end_date) = (47_481, 47_481),
    |p| p.end_date = 21_184 + 3_659,
    |p| p.settlement_period_s = 60,
    |p| p.settlement_period_s = 86_400,
    |p| p.approvals_per_account = 1,
    |p| p.approvals_per_account = 65_535,
    |p| p.issuers = 1,
    |p| p.issuers = 65_535,
    |p| p.merchants = 1,
    |p| p.merchants = 1_048_576,
    |p| p.limit_bands = rows(LimitBand { weight: 1_000_000, low: 1, high: 99_999_999 }, 16),
    |p| p.limit_step = 1,
    |p| p.limit_step = 99_999_999,
    |p| (p.cycle_day_min, p.cycle_day_max) = (28, 28),
    |p| p.activity_classes = rows(ActivityClass { weight: 1_000_000, rate: 24_000 }, 16),
    |p| p.activity_classes = rows(ActivityClass { weight: 1, rate: 0 }, 1),
    |p| (p.candidates_per_day, p.activity_classes[0].rate) = (1_440, 1_440_000),
    |p| (p.candidates_per_day, p.activity_classes) = (1, rows(ActivityClass { weight: 1, rate: 1_000 }, 1)),
    |p| p.hour_weights = rows(1_000_000, 24),
    |p| p.burst_permille = 0,
    |p| p.burst_permille = 1_000,
    |p| (p.burst_size_min, p.burst_size_max, p.burst_gap_max_s) = (1_000, 1_000, 86),
    |p| (p.burst_size_min, p.burst_size_max, p.burst_gap_max_s) = (1, 1, 86_400),
    |p| (p.burst_size_max, p.burst_gap_max_s) = (3, 43_200),
    |p| p.categories = codes(64),
    |p| p.categories[0].code = 9_999,
    |p| p.categories = rows(Category { code: 1, weight: 1_000_000, low: 99_999_999, high: 99_999_999 }, 1),
    |p| p.submission_step_s = 1,
    |p| p.submission_step_s = 86_400,
    |p| p.clearing_lag_weights = rows(1_000_000, 31),
    |p| p.clearing_lag_weights = rows(1, 1),
    |p| p.prompt_permille = 0,
    |p| p.prompt_permille = 1_000,
    |p| p.prompt_max_s = 1,
    |p| p.prompt_max_s = 86_400,
];

// @spec NC-GYM-CARD-WORLD-004, NC-GYM-CARD-WORLD-005
#[test]
fn a_parameter_outside_its_accepted_values_is_exit_64_and_named() {
    for (i, (expected, change)) in REFUSED.iter().enumerate() {
        for params in at_each_version(&changed(*change)) {
            let version = params.rules.version();
            let message = refused(params.validate(), 64, &format!("case {i} at version {version}, {expected:?}"));
            for name in *expected {
                assert!(names(&message, name), "case {i} at version {version}: {message:?} does not name {name}");
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-004
#[test]
fn a_parameter_on_the_edge_of_its_accepted_values_is_accepted() {
    for (i, change) in ACCEPTED.iter().enumerate() {
        for params in at_each_version(&changed(*change)) {
            assert_eq!(params.validate(), Ok(()), "case {i} at version {}", params.rules.version());
        }
    }
    assert_eq!(WorldParams::year().validate(), Ok(()));
}

// @spec NC-GYM-CARD-WORLD-007, NC-GYM-CARD-WORLD-198
#[test]
fn a_slot_count_above_the_largest_u32_is_exit_64_and_names_what_it_is_made_of() {
    let plan = |accounts, approvals_per_account| WorldParams { accounts, approvals_per_account, ..slice_literal() };
    // One statement slot each: 1 + 65,536 * 65,535 is below the limit, 1 + 65,537 * 65,535 = 2^32 one above it.
    assert_eq!(plan(65_536, 65_532).slot_count(), 4_294_901_761);
    assert_eq!(plan(65_536, 65_532).validate(), Ok(()));
    assert_eq!(plan(65_537, 65_532).slot_count(), 1 << 32);
    for p in [plan(65_537, 65_532), plan(65_536, 65_533), plan(u32::MAX, 1), plan(u32::MAX, 65_535)] {
        let message = refused(p.validate(), 64, "slot_count");
        for name in ["slot_count", "accounts", "approvals_per_account"] {
            assert!(names(&message, name), "{message:?} does not name {name}");
        }
    }
    // The statement slots count: 12 of them push a year over the limit where a month fits.
    let year = WorldParams { end_date: 21_549, ..plan(65_536, 65_532) };
    refused(year.validate(), 64, "a year of the same accounts");
}

// @spec NC-GYM-CARD-WORLD-008
#[test]
fn the_slot_count_of_the_largest_accepted_values_does_not_overflow() {
    let p = WorldParams { accounts: u32::MAX, approvals_per_account: 65_535, end_date: 21_184 + 3_659, ..slice_literal() };
    // 3,660 days from 2028-01-01 end on 2038-01-07: 121 months.
    assert_eq!(p.days(), 3_660);
    assert_eq!(p.statements_per_account(), 121);
    assert_eq!(p.slot_count(), 1 + 4_294_967_295 * (2 + 121 + 65_535));
    refused(p.validate(), 64, "far too many slots");
}

// @spec NC-GYM-CARD-WORLD-012
#[test]
fn dates_are_days_since_1970_in_the_proleptic_gregorian_calendar() {
    let mut p = slice_literal();
    for (text, day) in [
        ("2028-01-01", 21_184),
        ("2028-02-28", 21_242),
        ("2028-02-29", 21_243),
        ("2028-03-01", 21_244),
        ("2028-12-31", 21_549),
        ("2000-01-01", 10_957),
        ("2000-02-29", 11_016),
        ("2099-12-31", 47_481),
    ] {
        p.set("start_date", text).unwrap();
        p.set("end_date", text).unwrap();
        assert_eq!((p.start_date, p.end_date), (day, day), "{text}");
    }
}

// @spec NC-GYM-CARD-WORLD-201
#[test]
fn set_refuses_a_name_that_is_no_parameter_line_with_exit_64() {
    for name in ["", "Seed", "seed ", "account", "format", "kind", "generator_version", "rules_version", "statements_per_account", "slot_count", "requests", "ingress_sha256", "mutation_seed"] {
        let mut p = slice_literal();
        refused(p.set(name, "1"), 64, name);
    }
}

/// Values that are not in the text form of the named parameter.
const MALFORMED: &[(&str, &[&str])] = &[
    ("seed", &["", "1", "4341524459454", "434152445945415", "04341524459454152", "0x43415244594541", "ABCDEF0123456789", "434152445945415g", " 341524459454152", "+341524459454152", "43415244594541\u{e9}"]),
    ("accounts", &["", " ", "-1", "+1", "01", "00", " 1", "1 ", "1\n", "1_000", "1,000", "0x10", "ten", "4294967296", "99999999999999999999999"]),
    ("limit_step", &["", "-1", "+1", "010", "1e4", "9223372036854775808"]),
    ("cycle_day_min", &["", "01", "256", "-1"]),
    ("limit_bands", &["", "40", "40:1", "40:1:2:3", "40:1:2,", ",40:1:2", "40:1:2,,40:1:2", "40:1:2;40:1:2", "40: 1:2", "40:1:2, 40:1:2", "040:1:2", "40::2", "40:-1:2", "+40:1:2", "40:+1:2"]),
    ("activity_classes", &["", "60", "60:300:1", "60:300,", "60:0300", "60:+300"]),
    ("categories", &["", "5411:30:500", "5411:30:500:20000:1", "65536:30:500:20000", "05411:30:500:20000", "5411:30:500:20000,", "5411:+30:500:20000", "5411:30:0500:20000"]),
    ("hour_weights", &["", "1,", ",1", "1,,1", "1:1", "1, 1", "1,01", "+1", "1,+1"]),
    ("clearing_lag_weights", &["", "55,30,", "55 30", "55,-30", "+1", "55,030"]),
];

// @spec NC-GYM-CARD-WORLD-201
#[test]
fn set_refuses_a_value_that_is_not_in_the_manifests_text_form_with_exit_64() {
    for (name, values) in MALFORMED {
        for value in *values {
            let mut p = slice_literal();
            refused(p.set(name, value), 64, &format!("{name} = {value:?}"));
        }
    }
}

// @spec NC-GYM-CARD-WORLD-201
#[test]
fn set_refuses_a_date_that_does_not_exist_or_is_written_otherwise_with_exit_64() {
    for value in ["", "21184", "2028-1-1", "2028-01-1", "28-01-01", "2028/01/01", "20280101", " 2028-01-01", "2028-01-01 ", "2028-00-01", "2028-13-01", "2028-01-00", "2028-01-32", "2028-02-30", "2027-02-29", "2100-02-29", "+028-01-01"] {
        for name in ["start_date", "end_date"] {
            let mut p = slice_literal();
            refused(p.set(name, value), 64, &format!("{name} = {value:?}"));
        }
    }
}

// @spec NC-GYM-CARD-WORLD-201
#[test]
fn set_judges_the_form_of_a_value_and_leaves_its_range_to_validate() {
    let mut p = slice_literal();
    p.set("accounts", "0").unwrap();
    p.set("hour_weights", "7").unwrap();
    p.set("limit_bands", "0:5:4").unwrap();
    p.set("seed", "00000000000000ab").unwrap();
    assert_eq!((p.accounts, p.hour_weights.clone(), p.seed), (0, vec![7], 0xab));
    assert_eq!(p.limit_bands, [LimitBand { weight: 0, low: 5, high: 4 }]);
    refused(p.validate(), 64, "accounts = 0");
}

// @spec NC-GYM-CARD-WORLD-201, NC-GYM-CARD-WORLD-219
#[test]
fn setting_every_parameter_line_of_a_manifest_gives_the_parameters_of_that_manifest() {
    let mut p = WorldParams { limit_bands: vec![], hour_weights: vec![], categories: vec![], ..small() };
    (p.seed, p.issuers, p.limit_step, p.cycle_day_min, p.cycle_day_max) = (0, 1, 1, 2, 2);
    (p.burst_size_min, p.burst_size_max, p.burst_gap_max_s, p.submission_step_s) = (1, 1, 1, 1);
    (p.clearing_lag_weights, p.prompt_permille, p.prompt_max_s, p.start_date) = (vec![], 0, 1, 0);
    let lines = parameter_lines();
    assert_eq!(lines.lines().count(), 24);
    for l in lines.lines() {
        let (name, value) = l.split_once(" = ").unwrap();
        p.set(name, value).unwrap();
    }
    assert_eq!(p, slice_literal());
}

/// The lines from `seed` to `prompt_max_s` of the printed manifest.
fn parameter_lines() -> &'static str {
    let from = SLICE_MANIFEST.find("seed = ").unwrap();
    let to = SLICE_MANIFEST.find("statements_per_account = ").unwrap();
    &SLICE_MANIFEST[from..to]
}

// @spec NC-GYM-CARD-WORLD-219
#[test]
fn the_parameter_lines_are_those_of_the_printed_manifest() {
    assert_eq!(slice_literal().lines(), parameter_lines());
}

// --------------------------------------------------------------------------------- the manifest's writer

// @spec NC-GYM-CARD-WORLD-090, NC-GYM-CARD-WORLD-091, NC-GYM-CARD-WORLD-214
#[test]
fn the_default_worlds_manifest_is_written_as_the_design_prints_it() {
    assert_eq!(unstated(slice_manifest().to_bytes()), SLICE_MANIFEST);
}

// @spec NC-GYM-CARD-WORLD-090
#[test]
fn every_line_of_every_kind_of_manifest_is_a_name_an_equals_sign_between_spaces_and_a_value() {
    for m in [slice_manifest(), mutated_manifest(), edited_manifest()] {
        let text = String::from_utf8(m.to_bytes()).unwrap();
        assert!(text.ends_with('\n') && text.is_ascii());
        for l in text.strip_suffix('\n').unwrap().split('\n') {
            let (name, value) = l.split_once(" = ").unwrap_or_else(|| panic!("{l:?}"));
            assert!(!name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'), "{l:?}");
            assert!(!value.is_empty() && value.bytes().all(|b| b.is_ascii_graphic()), "{l:?}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-092, NC-GYM-CARD-WORLD-093, NC-GYM-CARD-WORLD-094, NC-GYM-CARD-WORLD-095
#[test]
fn small_and_large_values_are_written_without_padding_and_hashes_and_seeds_with_it() {
    let mut m = slice_manifest();
    m.params.seed = 0xab;
    m.params.start_date = 11_020;
    m.params.end_date = 11_020;
    m.records = RecordCounts { total: u64::MAX, ..RecordCounts::default() };
    m.ingress_sha256 = base_sha();
    let text = String::from_utf8(m.to_bytes()).unwrap();
    assert_eq!(line(&text, "seed"), "00000000000000ab");
    assert_eq!(line(&text, "start_date"), "2000-03-04");
    assert_eq!(line(&text, "end_date"), "2000-03-04");
    assert_eq!(line(&text, "records_total"), "18446744073709551615");
    assert_eq!(line(&text, "records_tick"), "0");
    assert_eq!(line(&text, "ingress_sha256"), "00000000000000000000000000000000000000000000000000000000000000ab");
}

// @spec NC-GYM-CARD-WORLD-096
#[test]
fn a_table_is_its_rows_joined_by_commas_and_a_row_its_columns_joined_by_colons() {
    let p = WorldParams {
        limit_bands: vec![LimitBand { weight: 1, low: 2, high: 3 }, LimitBand { weight: 4, low: 5, high: 6 }],
        activity_classes: vec![ActivityClass { weight: 7, rate: 8 }],
        categories: vec![Category { code: 9, weight: 10, low: 11, high: 12 }, Category { code: 13, weight: 14, low: 15, high: 16 }],
        ..slice_literal()
    };
    let text = p.lines();
    assert_eq!(line(&text, "limit_bands"), "1:2:3,4:5:6");
    assert_eq!(line(&text, "activity_classes"), "7:8");
    assert_eq!(line(&text, "categories"), "9:10:11:12,13:14:15:16");
}

// @spec NC-GYM-CARD-WORLD-091, NC-GYM-CARD-WORLD-093, NC-GYM-CARD-WORLD-215, NC-GYM-CARD-WORLD-221
#[test]
fn a_derived_manifest_continues_with_its_further_lines_and_is_read_back() {
    for (manifest, text) in [(mutated_manifest(), mutated_text(MUTATED_LINES)), (edited_manifest(), edited_text(EDITED_LINES))] {
        assert_eq!(unstated(manifest.to_bytes()), text);
        assert_eq!(Manifest::parse(stated(&text).as_bytes()).unwrap(), manifest);
        assert_eq!(manifest.identity(), sha256(text.as_bytes()));
    }
}

// @spec NC-GYM-CARD-WORLD-220
#[test]
fn a_mutation_requests_lines_are_those_of_the_mutated_manifest_whatever_the_order_of_the_request() {
    let expected = "mutation_seed = 00000000000000ff\nmutation = drop_leg:2\nmutation = corrupt_tick:1\n";
    assert!(MUTATED_LINES.contains(expected));
    let mut kinds = vec![("drop_leg".to_owned(), 2), ("corrupt_tick".to_owned(), 1)];
    for _ in 0..2 {
        assert_eq!(MutationRequest { seed: 0xff, kinds: kinds.clone() }.lines().unwrap(), expected);
        kinds.reverse();
    }
}

// @spec NC-GYM-CARD-WORLD-215
#[test]
fn a_manifests_kind_follows_from_what_it_was_derived_from() {
    assert_eq!((slice_manifest().kind(), slice_manifest().base_kind()), (Kind::WellFormed, None));
    assert_eq!((mutated_manifest().kind(), mutated_manifest().base_kind()), (Kind::Mutated, None));
    assert_eq!((edited_manifest().kind(), edited_manifest().base_kind()), (Kind::Edited, Some(Kind::Mutated)));
}

// @spec NC-GYM-CARD-WORLD-099, NC-GYM-CARD-WORLD-100
#[test]
fn statements_per_account_counts_the_months_touched_and_the_slot_count_follows() {
    let range = |start_date, end_date| WorldParams { start_date, end_date, ..slice_literal() };
    for (p, days, months) in [
        (range(21_184, 21_214), 31, 1),
        (range(21_184, 21_184), 1, 1),
        (range(21_214, 21_215), 2, 2),  // 31 January and 1 February
        (range(21_243, 21_244), 2, 2),  // 29 February and 1 March
        (range(21_549, 21_550), 2, 2),  // 31 December and 1 January
        (range(21_214, 21_549), 336, 12),
        (range(21_184, 21_550), 367, 13),
    ] {
        assert_eq!((p.days(), p.statements_per_account()), (days, months), "{} to {}", p.start_date, p.end_date);
        assert_eq!(p.slot_count(), 1 + 1_000 * (2 + u64::from(months) + 256));
    }
    assert_eq!(slice_literal().slot_count(), 259_001);
    assert_eq!(WorldParams::year().slot_count(), 2_062_001);
}

// @spec NC-GYM-CARD-WORLD-101
#[test]
fn a_record_is_counted_in_its_own_line_and_in_the_total() {
    let mut counts = RecordCounts::default();
    let mut classes = vec![(RecordClass::Tick, 1), (RecordClass::Checkpoint, 2), (RecordClass::EndOfStream, 3), (RecordClass::Other, 4)];
    classes.extend(RecordKind::all(1).iter().zip(5..).map(|(kind, n)| (RecordClass::Data(*kind), n)));
    for (class, times) in classes {
        for _ in 0..times {
            counts.add(class);
        }
    }
    let expected = RecordCounts { total: 36, tick: 1, checkpoint: 2, end_of_stream: 3, other: 4, account_open: 5, auth_decide: 6, auth_record: 7, clearing: 8, payment: 0, limit_set: 0 };
    assert_eq!(counts, expected);
}

// --------------------------------------------------------------------------------- the manifest's reader

// @spec NC-GYM-CARD-WORLD-097, NC-GYM-CARD-WORLD-105, NC-GYM-CARD-WORLD-221
#[test]
fn the_printed_manifest_is_read_written_again_to_the_same_bytes_and_identified_by_the_hash_of_the_lines_before_the_last() {
    let m = Manifest::parse(stated(SLICE_MANIFEST).as_bytes()).unwrap();
    assert_eq!(m, slice_manifest());
    assert_eq!(m.to_bytes(), stated(SLICE_MANIFEST).as_bytes());
    assert_eq!(m.identity(), sha256(SLICE_MANIFEST.as_bytes()));
}

/// Asserts that the reader accepts `base` and refuses every changed text with exit 65, each with the line `identity`
/// that belongs to it, and for another reason than that line.
fn all_refused(base: &str, changed: impl IntoIterator<Item = (String, String)>) {
    Manifest::parse(stated(base).as_bytes()).expect("the unchanged text is accepted");
    for (what, text) in changed {
        assert_ne!(text, base, "{what} changes nothing");
        let message = refused(Manifest::parse(stated(&text).as_bytes()), 65, &what);
        assert!(!message.contains(DAMAGED), "{what}: {message}");
    }
}

/// A text of version 1 with the default lines of version 2, of version 3, of version 4 and of version 5, each behind the line it follows
/// in a manifest. None if such a line or the line `rules_version` is itself what a test took out or respelled.
fn at_the_later_versions(text: &str) -> Option<[String; 4]> {
    let behind = |text: &str, name: &str, further: &str| {
        let line = text.rfind(&format!("\n{name} = "))? + 1;
        let end = line + text[line..].find('\n')? + 1;
        Some(format!("{}{further}{}", &text[..end], &text[end..]))
    };
    if !text.contains("\nrules_version = 1\n") {
        return None;
    }
    let text = behind(text, "prompt_max_s", pay::PAYMENT_LINES)?;
    let text = behind(&text, "records_clearing", "records_payment = 1500\n")?;
    let text = behind(&text, "clearings_beyond_range", "payments = 1499\npayments_beyond_range = 37\n")?;
    let fees = behind(&text, "payment_edge_permille", fees::FEE_LINES)?;
    let holds = behind(&fees, "late_fee_repeat", holds::HOLD_LINES)?;
    let holds = behind(&holds, "payments_beyond_range", holds::NEVER_CLEARED_LINE)?;
    let limits = behind(&holds, "uncleared_permille", limits::LIMIT_LINES)?;
    let limits = behind(&limits, "records_payment", limits::LIMIT_SET_LINE)?;
    let limits = behind(&limits, "approvals_never_cleared", limits::BEYOND_LINE)?;
    let of = |text: String, version| text.replace("\nrules_version = 1\n", &format!("\nrules_version = {version}\n"));
    Some([of(text, 2), of(fees, 3), of(holds, 4), of(limits, 5)])
}

/// [`all_refused`] for texts of version 1, and for the same texts at versions 2 to 5.
fn all_refused_at_each_version(base: &str, changed: impl IntoIterator<Item = (String, String)>) {
    let changed: Vec<_> = changed.into_iter().collect();
    let bases = at_the_later_versions(base).expect("a whole text of version 1");
    for (i, base) in bases.iter().enumerate() {
        let later: Vec<_> = changed.iter().filter_map(|(what, text)| Some((format!("{what} at version {}", i + 2), at_the_later_versions(text)?[i].clone()))).collect();
        assert!(!later.is_empty());
        all_refused(base, later);
    }
    all_refused(base, changed);
}

// @spec NC-GYM-CARD-WORLD-097
#[test]
fn a_manifest_with_a_line_missing_repeated_or_out_of_order_is_exit_65() {
    for base in [SLICE_MANIFEST.to_owned(), mutated_text(MUTATED_LINES), edited_text(EDITED_LINES)] {
        let lines: Vec<&str> = base.split_inclusive('\n').collect();
        let mut changed = Vec::new();
        for i in 0..lines.len() {
            let what = lines[i].trim_end();
            let mut l = lines.clone();
            l.remove(i);
            changed.push((format!("without {what:?}"), l.concat()));
            let mut l = lines.clone();
            l.insert(i, lines[i]);
            changed.push((format!("twice {what:?}"), l.concat()));
            if i + 1 < lines.len() {
                let mut l = lines.clone();
                l.swap(i, i + 1);
                changed.push((format!("{what:?} after its successor"), l.concat()));
            }
        }
        all_refused_at_each_version(&base, changed);
    }
}

// @spec NC-GYM-CARD-WORLD-097
#[test]
fn a_manifest_with_any_other_white_space_or_line_ending_is_exit_65() {
    let s = SLICE_MANIFEST;
    let one = |from: &str, to: &str| s.replacen(from, to, 1);
    let changed = vec![
        ("CR LF everywhere", s.replace('\n', "\r\n")),
        ("CR LF once", one("accounts = 1000\n", "accounts = 1000\r\n")),
        ("a trailing space", one("accounts = 1000\n", "accounts = 1000 \n")),
        ("a trailing tab", one("accounts = 1000\n", "accounts = 1000\t\n")),
        ("a leading space", one("accounts = 1000", " accounts = 1000")),
        ("two spaces before the value", one("accounts = 1000", "accounts =  1000")),
        ("no spaces", one("accounts = 1000", "accounts=1000")),
        ("a tab for a space", one("accounts = 1000", "accounts\t= 1000")),
        ("a space in a table", one("40:50000:150000,", "40:50000:150000, ")),
        ("a blank line inside", one("issuers", "\nissuers")),
        ("a blank line at the end", format!("{s}\n")),
        ("a blank line at the start", format!("\n{s}")),
        ("a comment", one("issuers", "# four\nissuers")),
        ("an unknown line", one("issuers", "colour = 3\nissuers")),
        ("an unknown line at the end", format!("{s}colour = 3\n")),
        ("a byte order mark", format!("\u{feff}{s}")),
        ("a NUL at the end", format!("{s}\0\n")),
        ("a digit of another script", one("accounts = 1000", "accounts = 100\u{0660}")),
        ("an upper-case name", one("accounts", "Accounts")),
        ("the text twice", format!("{s}{s}")),
        ("nothing", String::new()),
        ("a line feed", "\n".to_owned()),
    ];
    all_refused_at_each_version(s, changed.into_iter().map(|(what, text)| (what.to_owned(), text)));
    let mut not_utf8 = s.as_bytes().to_vec();
    not_utf8[60] = 0xff;
    let hex: String = sha256(&not_utf8).iter().map(|b| format!("{b:02x}")).collect();
    not_utf8.extend(format!("identity = {hex}\n").bytes());
    let message = refused(Manifest::parse(&not_utf8), 65, "a byte that is no text");
    assert!(!message.contains(DAMAGED), "{message}");
}

// @spec NC-GYM-CARD-WORLD-097
#[test]
fn a_manifest_with_a_number_seed_hash_or_date_in_another_form_is_exit_65() {
    let s = SLICE_MANIFEST;
    let mut changed = Vec::new();
    for l in s.lines() {
        let (name, value) = l.split_once(" = ").unwrap();
        if value.bytes().all(|b| b.is_ascii_digit()) && name != "seed" && name != "format" {
            for other in [format!("0{value}"), format!("+{value}"), format!("-{value}"), format!("{value}_0"), String::new(), "18446744073709551616".to_owned()] {
                changed.push((name, other));
            }
        }
    }
    assert!(changed.len() > 6 * 30);
    for (name, value) in [
        ("seed", "0x43415244594541"),
        ("seed", "434152445945415"),
        ("seed", "04341524459454152"),
        ("seed", "434152445945415A"),
        ("ingress_sha256", "d55d63687c64e00bbf8bf71dc135bbacb0e59ee2b9c81198e206e9844a4597b"),
        ("ingress_sha256", "0d55d63687c64e00bbf8bf71dc135bbacb0e59ee2b9c81198e206e9844a4597b2"),
        ("ingress_sha256", "D55d63687c64e00bbf8bf71dc135bbacb0e59ee2b9c81198e206e9844a4597b2"),
        ("ingress_sha256", "g55d63687c64e00bbf8bf71dc135bbacb0e59ee2b9c81198e206e9844a4597b2"),
        ("end_date", "2028-1-31"),
        ("end_date", "2028-01-32"),
        ("end_date", "2028-02-30"),
        ("limit_bands", "40:50000:150000,"),
        ("limit_bands", "40:050000:150000"),
        ("activity_classes", "60:300:1"),
        ("hour_weights", "1,1,1,1,1,2,4,8,10,10,10,12,16,14,10,10,12,16,18,16,12,8,5,03"),
    ] {
        changed.push((name, value.to_owned()));
    }
    all_refused_at_each_version(s, changed.into_iter().map(|(name, value)| (format!("{name} = {value:?}"), with(s, name, &value))));
}

// @spec NC-GYM-CARD-WORLD-097, NC-GYM-CARD-WORLD-221
#[test]
fn a_manifest_with_any_one_byte_deleted_inserted_or_replaced_is_exit_65_or_canonical_itself() {
    let others = ["+", "-", "0", "1", "a", "F", " ", "\t", "\r", "\n", ",", ":", "\0", "\u{e9}"];
    for base in [SLICE_MANIFEST.to_owned(), mutated_text(MUTATED_LINES), edited_text(EDITED_LINES)] {
        assert!(base.is_ascii());
        let (mut accepted, mut refused) = (0, 0);
        for at in 0..=base.len() {
            let (before, after) = base.split_at(at);
            let mut texts: Vec<String> = others.iter().map(|o| format!("{before}{o}{after}")).collect();
            if let Some(rest) = after.get(1..) {
                texts.push(format!("{before}{rest}"));
                texts.extend(others.iter().map(|o| format!("{before}{o}{rest}")));
            }
            for text in texts {
                let text = stated(&text);
                match Manifest::parse(text.as_bytes()) {
                    Ok(m) => {
                        assert!(m.to_bytes() == text.as_bytes(), "accepted, but not canonical: byte {at} of\n{text}");
                        accepted += 1;
                    }
                    Err(e) => {
                        assert_eq!(e.exit, 65, "byte {at}: {e:?}");
                        refused += 1;
                    }
                }
            }
        }
        // Another digit in a seed, a hash or a count is another manifest; most changes are none.
        assert!(accepted > 100 && refused > 10 * accepted, "{accepted} accepted, {refused} refused");
    }
}

// @spec NC-GYM-CARD-WORLD-097
#[test]
fn a_manifest_with_a_number_that_would_fit_after_cutting_its_high_bits_is_exit_65() {
    let mut changed = Vec::new();
    for (name, bits) in [
        ("generator_version", 32),
        ("rules_version", 32),
        ("accounts", 32),
        ("settlement_period_s", 32),
        ("approvals_per_account", 32),
        ("issuers", 32),
        ("merchants", 32),
        ("cycle_day_min", 8),
        ("cycle_day_max", 8),
        ("candidates_per_day", 32),
        ("burst_permille", 32),
        ("burst_size_min", 32),
        ("burst_size_max", 32),
        ("burst_gap_max_s", 32),
        ("submission_step_s", 32),
        ("prompt_permille", 32),
        ("prompt_max_s", 32),
        ("statements_per_account", 32),
    ] {
        let value: u64 = line(SLICE_MANIFEST, name).parse().unwrap();
        changed.push((name.to_owned(), with(SLICE_MANIFEST, name, &(value + (1 << bits)).to_string())));
    }
    all_refused_at_each_version(SLICE_MANIFEST, changed);
    let mutated = mutated_text(MUTATED_LINES);
    all_refused_at_each_version(&mutated, [("a count".to_owned(), mutated.replace("mutation = drop_leg:2", "mutation = drop_leg:4294967298"))]);
}

// @spec NC-GYM-CARD-WORLD-214
#[test]
fn a_manifest_of_any_format_but_1_is_exit_65() {
    let formats = ["0", "2", "10", "01", "", "one"];
    all_refused_at_each_version(SLICE_MANIFEST, formats.map(|f| (format!("format {f:?}"), SLICE_MANIFEST.replacen("format = 1\n", &format!("format = {f}\n"), 1))));
}

// @spec NC-GYM-CARD-WORLD-215
#[test]
fn a_manifest_of_an_unknown_kind_or_with_the_further_lines_of_another_kind_is_exit_65() {
    let s = SLICE_MANIFEST;
    all_refused_at_each_version(s, ["", "well_formed", "Well-Formed", "wellformed", "broken", "mutated", "edited"].map(|k| (format!("kind {k:?}"), with(s, "kind", k))));
    all_refused_at_each_version(s, [("mutated lines", MUTATED_LINES), ("edited lines", EDITED_LINES)].map(|(what, l)| (what.to_owned(), format!("{s}{l}"))));
    all_refused_at_each_version(&mutated_text(MUTATED_LINES), [("edited lines".to_owned(), mutated_text(EDITED_LINES))]);
    let edited = edited_text(EDITED_LINES);
    all_refused_at_each_version(&edited, ["edited", "", "broken", "Mutated"].map(|k| (format!("base_kind {k:?}"), with(&edited, "base_kind", k))));
    all_refused_at_each_version(&edited, [("mutated lines".to_owned(), edited_text(MUTATED_LINES))]);
    let well_formed_base = Manifest::parse(stated(&with(&edited, "base_kind", "well-formed")).as_bytes()).unwrap();
    assert_eq!(well_formed_base.base_kind(), Some(Kind::WellFormed));
}

// @spec NC-GYM-CARD-WORLD-216
#[test]
fn a_manifest_with_a_parameter_outside_its_accepted_values_is_exit_65() {
    for base in [slice_manifest(), pay::manifest_2(), fees::manifest_3(), holds::manifest_4(), limits::manifest_5()] {
        let version = base.params.rules.version();
        let text = |params| unstated(Manifest { params: WorldParams { rules: base.params.rules.clone(), ..params }, ..base.clone() }.to_bytes());
        // Every refused value that has a text form at all: a negative amount and an epoch day beyond the year 9999 have none.
        let writable = REFUSED.iter().map(|(names, change)| (names, changed(*change))).filter(|(_, p)| {
            p.limit_step >= 0 && p.limit_bands.iter().all(|b| b.low >= 0) && p.start_date < 100_000 && p.end_date < 100_000
        });
        let texts: Vec<_> = writable.map(|(names, params)| (format!("{names:?} at version {version}"), text(params))).collect();
        assert_eq!(texts.len(), REFUSED.len() - 4);
        let good = text(slice_literal());
        all_refused(&good, texts);
        let too_many_slots = with(&with(&good, "accounts", "65537"), "approvals_per_account", "65532");
        all_refused(&good, [(format!("slot_count at version {version}"), with(&too_many_slots, "slot_count", "4294967296"))]);
    }
}

// @spec NC-GYM-CARD-WORLD-217
#[test]
fn a_manifest_with_mutation_or_applied_lines_that_no_request_produces_is_exit_65() {
    let m = MUTATED_LINES;
    let base = mutated_text(m);
    let one = |from: &str, to: &str| {
        assert_eq!(m.matches(from).count(), 1, "{from:?}");
        mutated_text(&m.replace(from, to))
    };
    let kinds = "mutation = drop_leg:2\nmutation = corrupt_tick:1\n";
    let applied = "applied = drop_leg:0:1500\napplied = drop_leg:1:1200\napplied = corrupt_tick:0:2000\n";
    all_refused_at_each_version(
        &base,
        [
            ("an unknown kind", one("mutation = drop_leg:2", "mutation = drop_legs:2")),
            ("an unknown kind throughout", mutated_text(&m.replace("drop_leg", "drop_legs"))),
            ("a count of 0", one("mutation = corrupt_tick:1\n", "mutation = corrupt_tick:0\n")),
            ("a count of 0 without its application", one(&format!("mutation = corrupt_tick:1\n{applied}"), "mutation = corrupt_tick:0\napplied = drop_leg:0:1500\napplied = drop_leg:1:1200\n")),
            ("no kind at all", one(&format!("{kinds}{applied}"), "")),
            ("kinds out of table order", one(kinds, "mutation = corrupt_tick:1\nmutation = drop_leg:2\n")),
            ("both out of table order", one(&format!("{kinds}{applied}"), "mutation = corrupt_tick:1\nmutation = drop_leg:2\napplied = corrupt_tick:0:2000\napplied = drop_leg:0:1500\napplied = drop_leg:1:1200\n")),
            ("a kind twice", one("mutation = drop_leg:2\n", "mutation = drop_leg:1\nmutation = drop_leg:1\n")),
            ("a count above the applications", one("mutation = drop_leg:2", "mutation = drop_leg:3")),
            ("a count below the applications", one("mutation = drop_leg:2", "mutation = drop_leg:1")),
            ("a count no list could match", one("mutation = drop_leg:2", "mutation = drop_leg:4294967295")),
            ("no applications", one(applied, "")),
            ("an application of a kind not requested", one("applied = corrupt_tick:0:2000", "applied = swap_legs:0:2000")),
            ("applications out of table order", one(applied, "applied = corrupt_tick:0:2000\napplied = drop_leg:0:1500\napplied = drop_leg:1:1200\n")),
            ("application numbers out of order", one("applied = drop_leg:0:1500\napplied = drop_leg:1:1200\n", "applied = drop_leg:1:1200\napplied = drop_leg:0:1500\n")),
            ("an application number twice", one("drop_leg:1:1200", "drop_leg:0:1200")),
            ("application numbers from 1", one("corrupt_tick:0:2000", "corrupt_tick:1:2000")),
            ("an application without a position", one("corrupt_tick:0:2000", "corrupt_tick:0")),
            ("a padded position", one("corrupt_tick:0:2000", "corrupt_tick:0:02000")),
            ("a short mutation seed", one("mutation_seed = 00000000000000ff", "mutation_seed = ff")),
        ]
        .map(|(what, text)| (what.to_owned(), text)),
    );
}

// @spec NC-GYM-CARD-WORLD-218
#[test]
fn a_manifest_with_an_edit_label_outside_its_grammar_is_exit_65() {
    let base = edited_text(EDITED_LINES);
    let labels = ["", "Cut", "cut_after", "cut after", "cut.", "caf\u{e9}", " cut", &"a".repeat(65)].map(str::to_owned);
    all_refused_at_each_version(&base, labels.map(|l| (format!("label {l:?}"), with(&base, "edit", &l))));
    for label in ["-", "0", "z", &"a-9".repeat(21), &"a".repeat(64)] {
        Manifest::parse(stated(&with(&base, "edit", label)).as_bytes()).unwrap_or_else(|e| panic!("{label}: {e:?}"));
    }
}

// The reader judges neither versions nor counts nor the slot plan (`world-design.md` §6.1): `check` reports them
// (WORLD-111, WORLD-129), and `generate` keeps a finished stream without comparing them (WORLD-212).
// @spec NC-GYM-CARD-WORLD-212
#[test]
fn a_manifest_whose_versions_counts_or_slot_plan_do_not_add_up_is_read_as_it_stands() {
    for (name, value) in [
        ("generator_version", "2"),
        ("rules_version", "4294967295"),
        ("statements_per_account", "0"),
        ("slot_count", "1"),
        ("records_total", "81956"),
        ("records_tick", "0"),
        ("records_other", "7"),
        ("requests", "0"),
        ("requests_expected_approved", "18446744073709551615"),
        ("ingress_bytes", "1"),
    ] {
        let text = stated(&with(SLICE_MANIFEST, name, value));
        let m = Manifest::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{name} = {value}: {e:?}"));
        assert_eq!(m.to_bytes(), text.as_bytes(), "{name}");
    }
}

// @spec NC-GYM-CARD-WORLD-210, NC-GYM-CARD-WORLD-211
#[test]
fn reading_a_manifest_file_is_exit_66_when_missing_74_when_unreadable_and_65_when_it_is_no_manifest() {
    let dir = scratch("read");
    refused(Manifest::read(&dir.join("missing")), 66, "missing");
    refused(Manifest::read(&dir), 74, "a directory");
    std::fs::write(dir.join("empty"), b"").unwrap();
    refused(Manifest::read(&dir.join("empty")), 65, "empty");
    std::fs::write(dir.join("binary"), [0xffu8; 300]).unwrap();
    refused(Manifest::read(&dir.join("binary")), 65, "binary");
}

/// One manifest of each kind at each rules version, with no two fields of one value where a mix-up would show.
fn one_of_each() -> Vec<(String, Manifest)> {
    let mut all = Vec::new();
    for (version, base) in [(1, slice_manifest()), (2, pay::manifest_2()), (3, fees::manifest_3()), (4, holds::manifest_4()), (5, limits::manifest_5())] {
        for derivation in [Derivation::None, mutated_manifest().derivation, edited_manifest().derivation] {
            let m = Manifest { derivation, ..base.clone() };
            all.push((format!("{:?} at version {version}", m.kind()), m));
        }
    }
    all
}

// @spec NC-GYM-CARD-WORLD-321
#[test]
fn every_manifest_ends_with_the_hash_of_the_lines_before_and_the_default_worlds_is_the_one_computed_elsewhere() {
    for (what, m) in one_of_each() {
        let text = String::from_utf8(m.to_bytes()).unwrap();
        let last = text.lines().last().unwrap();
        let hex: String = m.identity().iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(last, format!("identity = {hex}"), "{what}");
        assert_eq!(text, stated(&text[..text.len() - last.len() - 1]), "{what}");
        assert_eq!(text.matches("identity = ").count(), 1, "{what}");
    }
    let text = String::from_utf8(slice_manifest().to_bytes()).unwrap();
    assert_eq!(line(&text, "identity"), "a2da5c64d2e904dbdb296c92de9fc20db6baf87cac294cb31644be7e5d8a37fb");
}

// @spec NC-GYM-CARD-WORLD-322
#[test]
fn a_text_that_does_not_end_with_a_line_identity_is_exit_65_and_the_message_says_what_to_do() {
    let good = stated(SLICE_MANIFEST);
    let hash = line(&good, "identity");
    let last = |line: &str| format!("{SLICE_MANIFEST}{line}");
    for (what, text) in [
        ("no such line", SLICE_MANIFEST.to_owned()),
        ("nothing", String::new()),
        ("a line feed", "\n".to_owned()),
        ("no last line feed", good.strip_suffix('\n').unwrap().to_owned()),
        ("a blank line after it", format!("{good}\n")),
        ("a byte after it", format!("{good}x")),
        ("a line after it", format!("{good}colour = 3\n")),
        ("CR LF line ends", good.replace('\n', "\r\n")),
        ("a CR before its line feed", last(&format!("identity = {hash}\r\n"))),
        ("a digit fewer", last(&format!("identity = {}\n", &hash[1..]))),
        ("a digit more", last(&format!("identity = 0{hash}\n"))),
        ("upper-case digits", last(&format!("identity = {}\n", hash.to_uppercase()))),
        ("a character that is no digit", last(&format!("identity = g{}\n", &hash[1..]))),
        ("no spaces", last(&format!("identity={hash}\n"))),
        ("another name", last(&format!("identitY = {hash}\n"))),
        ("a name of more letters", last(&format!("base_identity = {hash}\n"))),
        ("its line broken", last(&format!("identity\n = {hash}\n"))),
    ] {
        let message = refused(Manifest::parse(text.as_bytes()), 65, what);
        assert!(message.contains(DAMAGED), "{what}: {message}");
    }
}

// @spec NC-GYM-CARD-WORLD-323
#[test]
fn a_manifest_with_another_hash_than_that_of_its_lines_is_exit_65_and_the_message_says_what_to_do() {
    for (what, m) in one_of_each() {
        let good = String::from_utf8(m.to_bytes()).unwrap();
        // Each is a manifest in its own right but for the hash.
        for (name, value) in [("clearings_beyond_range", "61"), ("seed", "0000000000000001"), ("generator_version", "2"), ("requests", "7"), ("identity", &"0".repeat(64))] {
            let message = refused(Manifest::parse(with(&good, name, value).as_bytes()), 65, &format!("{what}, {name}"));
            assert!(message.contains(DAMAGED), "{what}, {name}: {message}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-324
#[test]
fn of_a_wrong_hash_and_another_fault_the_message_is_about_the_hash() {
    let good = stated(SLICE_MANIFEST);
    let missing = refused(Manifest::parse(SLICE_MANIFEST.as_bytes()), 65, "no hash");
    let wrong = refused(Manifest::parse(with(&good, "seed", "0000000000000001").as_bytes()), 65, "a wrong hash");
    assert_ne!(missing, wrong);
    for (from, to) in [("format = 1", "format = 2"), ("kind = well-formed", "kind = broken"), ("accounts = 1000", "accounts = 0"), ("issuers", "colour"), ("accounts = 1000", "accounts = 100\u{0660}")] {
        for (text, message) in [(SLICE_MANIFEST, &missing), (&good, &wrong)] {
            let text = text.replacen(from, to, 1);
            assert_eq!(&refused(Manifest::parse(text.as_bytes()), 65, to), message, "{to}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-325
#[test]
fn a_manifest_of_any_kind_and_version_with_any_one_bit_inverted_is_exit_65() {
    std::thread::scope(|s| {
        for (what, m) in one_of_each() {
            s.spawn(move || {
                let mut bytes = m.to_bytes();
                assert_eq!(Manifest::parse(&bytes).as_ref(), Ok(&m), "{what}");
                for at in 0..bytes.len() {
                    for bit in 0..8 {
                        bytes[at] ^= 1 << bit;
                        refused(Manifest::parse(&bytes), 65, &format!("{what}: bit {bit} of byte {at}"));
                        bytes[at] ^= 1 << bit;
                    }
                }
            });
        }
    });
}

// @spec NC-GYM-CARD-WORLD-326, NC-GYM-CARD-WORLD-338
#[test]
fn a_refusal_of_the_reader_has_a_code_name_and_no_other_error_has_one() {
    let dir = scratch("code-names");
    let good = stated(SLICE_MANIFEST);
    for (what, text) in [
        ("no hash", SLICE_MANIFEST.to_owned()),
        ("a wrong hash", with(&good, "seed", "0000000000000001")),
        ("a wrong line", stated(&with(SLICE_MANIFEST, "accounts", "0"))),
        ("a second line identity", stated(&good)),
    ] {
        assert_eq!(Manifest::parse(text.as_bytes()).unwrap_err().code, Some("CARD-E-MANIFEST"), "{what}");
        std::fs::write(dir.join("m"), text).unwrap();
        assert_eq!(Manifest::read(&dir.join("m")).unwrap_err().code, Some("CARD-E-MANIFEST"), "{what}, from a file");
    }
    make(&small(), &dir.join("base")).unwrap();
    mutate(&dir.join("base"), &dir.join("mutated"), &one_tick()).unwrap();
    let errors = [
        (66, Manifest::read(&dir.join("missing")).unwrap_err()),
        (74, Manifest::read(&dir).unwrap_err()),
        (64, make(&WorldParams { accounts: 0, ..small() }, &dir.join("new")).unwrap_err()),
        (64, make(&WorldParams { seed: 1, ..small() }, &dir.join("base")).unwrap_err()),
        // A base that is a sound manifest of the wrong kind is no damaged manifest.
        (65, mutate(&dir.join("mutated"), &dir.join("new"), &one_tick()).unwrap_err()),
    ];
    for (exit, e) in errors {
        assert_eq!((e.exit, e.code), (exit, None), "{e:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-339
#[test]
fn a_second_line_identity_is_refused_although_the_last_one_is_right() {
    all_refused(SLICE_MANIFEST, [("a second line identity".to_owned(), stated(SLICE_MANIFEST))]);
}

// @spec NC-GYM-CARD-WORLD-221
#[test]
fn a_manifest_file_is_read_to_the_values_it_holds() {
    let dir = scratch("read-good");
    std::fs::write(dir.join("m"), stated(SLICE_MANIFEST)).unwrap();
    assert_eq!(Manifest::read(&dir.join("m")).unwrap(), slice_manifest());
}

// --------------------------------------------------------------------- the two files, through the generator

// @spec NC-GYM-CARD-WORLD-076, NC-GYM-CARD-WORLD-077, NC-GYM-CARD-WORLD-078
#[test]
fn generate_creates_the_directory_and_puts_exactly_the_stream_and_its_manifest_into_it() {
    let dir = scratch("files").join("a/b");
    let m = make(&small(), &dir).unwrap();
    assert_eq!(snapshot(&dir).keys().collect::<Vec<_>>(), ["ingress.bin", "ingress.manifest"]);
    assert_eq!(std::fs::read(dir.join("ingress.manifest")).unwrap(), m.to_bytes());
    let records = file_records(&dir.join("ingress.bin"));
    assert_eq!(class(&records[0]), RecordClass::Data(RecordKind::AccountOpen), "no header");
    assert_eq!(class(records.last().unwrap()), RecordClass::EndOfStream, "no trailer");
}

// @spec NC-GYM-CARD-WORLD-099, NC-GYM-CARD-WORLD-100, NC-GYM-CARD-WORLD-101, NC-GYM-CARD-WORLD-102, NC-GYM-CARD-WORLD-103, NC-GYM-CARD-WORLD-104
#[test]
fn a_generated_manifest_counts_the_records_of_its_file_and_the_answers_of_its_model() {
    let dir = scratch("counts");
    let mut model = TwoOfThree::default();
    let m = generate_with(&small(), &dir, &mut model).unwrap();
    let records = file_records(&dir.join("ingress.bin"));
    let count = |c: RecordClass| records.iter().filter(|r| class(r) == c).count() as u64;
    let data = |k: RecordKind| count(RecordClass::Data(k));
    let expected = RecordCounts {
        total: records.len() as u64,
        account_open: data(RecordKind::AccountOpen),
        auth_decide: data(RecordKind::AuthDecide),
        auth_record: data(RecordKind::AuthRecord),
        clearing: data(RecordKind::Clearing),
        payment: 0,
        limit_set: 0,
        tick: count(RecordClass::Tick),
        checkpoint: count(RecordClass::Checkpoint),
        end_of_stream: 1,
        other: 0,
    };
    assert_eq!(m.records, expected);
    assert_eq!((m.records.account_open, m.records.auth_decide, m.records.tick, m.records.checkpoint), (3, 42, 5, 3));
    assert_eq!((m.world.requests, m.world.clearings), (42, m.records.clearing));
    assert_eq!((m.world.requests_expected_approved, m.world.requests_expected_declined), (model.approved, 42 - model.approved));
    assert_eq!(model.approved, 28);
    assert_eq!(m.world.clearings + m.world.clearings_beyond_range, model.approved);
    let bytes = std::fs::read(dir.join("ingress.bin")).unwrap();
    assert_eq!((m.ingress_bytes, m.ingress_sha256), (bytes.len() as u64, sha256(&bytes)));
    assert_eq!((m.statements_per_account, m.slot_count), (1, 1 + 3 * (2 + 1 + 14)));
    assert_eq!((m.kind(), m.generator_version, m.rules_version()), (Kind::WellFormed, 1, 1));
}

/// Not a test of its own: [`equal_parameters_give_equal_files_in_every_process_directory_and_environment`] runs it
/// in processes of their own, with the directory to write in `CARD_WORLD_CHILD`.
#[test]
#[ignore = "helper of a test that starts it"]
fn child_that_generates_the_small_world() {
    if let Some(dir) = std::env::var_os("CARD_WORLD_CHILD") {
        make(&small(), Path::new(&dir)).unwrap();
    }
}

// @spec NC-GYM-CARD-WORLD-003, NC-GYM-CARD-WORLD-098
#[test]
fn equal_parameters_give_equal_files_in_every_process_directory_and_environment() {
    let root = scratch("same");
    let own = root.join("own");
    make(&small(), &own).unwrap();
    for (i, (zone, locale)) in [("UTC", "C"), ("Asia/Kathmandu", "de_DE.UTF-8"), ("America/St_Johns", "tr_TR.UTF-8")].into_iter().enumerate() {
        let dir = root.join(format!("child {i}"));
        let workdir = root.join(format!("cwd-{i}"));
        std::fs::create_dir(&workdir).unwrap();
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "child_that_generates_the_small_world", "--ignored"])
            .current_dir(&workdir)
            .env("CARD_WORLD_CHILD", &dir)
            .env("TZ", zone)
            .env("LC_ALL", locale)
            .env("LANG", locale)
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
        for file in ["ingress.bin", "ingress.manifest"] {
            assert!(std::fs::read(dir.join(file)).unwrap() == std::fs::read(own.join(file)).unwrap(), "{file} under TZ={zone}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-004, NC-GYM-CARD-WORLD-005, NC-GYM-CARD-WORLD-006, NC-GYM-CARD-WORLD-007, NC-GYM-CARD-WORLD-009, NC-GYM-CARD-WORLD-198, NC-GYM-CARD-WORLD-209
#[test]
fn generate_refuses_parameters_with_exit_64_and_leaves_the_target_as_it_was() {
    let root = scratch("refused");
    let present = root.join("present");
    std::fs::create_dir(&present).unwrap();
    for left in ["ingress.bin", "ingress.bin.tmp", "ingress.manifest.tmp", "notes"] {
        std::fs::write(present.join(left), b"left").unwrap();
    }
    let before = snapshot(&present);
    let absent = root.join("absent/deeper");
    for (params, expected) in [
        (WorldParams { settlement_period_s: 7_000, ..small() }, &["settlement_period_s"][..]),
        (WorldParams { accounts: 65_537, approvals_per_account: 65_532, ..small() }, &["slot_count", "accounts", "approvals_per_account"]),
        (WorldParams { approvals_per_account: 13, ..small() }, &["approvals_per_account"]),
    ] {
        for dir in [&present, &absent] {
            let message = refused(make(&params, dir), 64, &format!("{expected:?}"));
            for name in expected {
                assert!(names(&message, name), "{message:?} does not name {name}");
            }
        }
        assert_eq!(snapshot(&present), before, "{expected:?}");
        assert!(!root.join("absent").exists(), "{expected:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-009, NC-GYM-CARD-WORLD-010, NC-GYM-CARD-WORLD-011
#[test]
fn generate_names_the_smallest_sufficient_approvals_or_says_that_none_suffices() {
    let root = scratch("approvals");
    let message = refused(make(&WorldParams { approvals_per_account: 1, ..small() }, &root.join("a")), 64, "1 of 14");
    assert!(names(&message, "14"), "{message}");
    make(&small(), &root.join("b")).expect("the named value suffices");
    // 1,440 purchases on each of 46 days are 66,240.
    let busy = WorldParams { accounts: 1, end_date: 21_229, candidates_per_day: 1_440, activity_classes: vec![ActivityClass { weight: 1, rate: 1_440_000 }], ..small() };
    let message = refused(make(&busy, &root.join("c")), 64, "66,240 requests");
    assert!(message.contains("no accepted value suffices"), "{message}");
}

fn write_target(dir: &Path, manifest: &[u8], stream: &[u8]) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("ingress.manifest"), manifest).unwrap();
    std::fs::write(dir.join("ingress.bin"), stream).unwrap();
}

// @spec NC-GYM-CARD-WORLD-199, NC-GYM-CARD-WORLD-200
#[test]
fn parameters_are_refused_before_the_target_and_the_target_before_too_few_approvals() {
    let dir = scratch("order").join("t");
    write_target(&dir, b"no manifest", b"");
    let exit = |p: &WorldParams| make(p, &dir).unwrap_err();
    assert_eq!(exit(&WorldParams { merchants: 0, ..small() }).exit, 64);
    assert_eq!(exit(&WorldParams { accounts: 65_537, approvals_per_account: 65_532, ..small() }).exit, 64);
    // A payment setting of version 2, a late fee amount of version 3, a term of version 4 and a request limit of version 5, each outside its accepted values.
    let mut payments = WorldParams { rules: Rules::of(2), ..small() };
    payments.set("payment_late_max_days", "0").unwrap();
    assert_eq!(exit(&payments).exit, 64);
    let mut fees = WorldParams { rules: Rules::of(3), ..small() };
    fees.set("late_fee_first", "65536").unwrap();
    assert_eq!(exit(&fees).exit, 64);
    for (name, value) in [("hold_days", "0"), ("hold_days", "4"), ("uncleared_permille", "1001")] {
        let mut holds = WorldParams { rules: Rules::of(4), ..small() };
        holds.set(name, value).unwrap();
        assert_eq!(exit(&holds).exit, 64, "{name} = {value}");
    }
    for (name, value) in [("request_limit_permille", "1001"), ("request_limit_min", "41"), ("request_limit_spread_days", "0")] {
        let mut limits = WorldParams { rules: Rules::V5(pay::defaults(), fees::default_fees(), holds::default_holds(), limits::default_limits()), ..small() };
        limits.set(name, value).unwrap();
        assert_eq!(exit(&limits).exit, 64, "{name} = {value}");
    }
    let too_few = WorldParams { approvals_per_account: 1, ..small() };
    assert_eq!(exit(&too_few).exit, 65);
    write_target(&dir, stated(SLICE_MANIFEST).as_bytes(), b"");
    let e = exit(&too_few);
    assert_eq!(e.exit, 64);
    assert!(e.message.contains(dir.to_str().unwrap()), "the target decides the message: {e:?}");
}

/// One way to break each rule of `world-design.md` §2.1 and §2.2, as parameters to set, in the order in which
/// `generate` judges the rules: the parameters' own ranges, the rules that join two of them, `slot_count`.
/// Every other parameter keeps its default, with which the change breaks this rule alone.
const BROKEN_RULES: &[&[(&str, &str)]] = &[
    &[("accounts", "0")],
    &[("start_date", "1999-12-31")],
    &[("end_date", "2100-01-01")],
    &[("settlement_period_s", "7000")],
    &[("approvals_per_account", "0")],
    &[("issuers", "0")],
    &[("merchants", "0")],
    &[("limit_bands", "0:1:2")],
    &[("limit_step", "0")],
    &[("cycle_day_min", "0")],
    &[("cycle_day_max", "0")],
    &[("activity_classes", "0:300")],
    &[("candidates_per_day", "0")],
    &[("hour_weights", "1")],
    &[("burst_permille", "1001")],
    &[("burst_size_min", "0")],
    &[("burst_size_max", "0")],
    &[("burst_gap_max_s", "0")],
    &[("categories", "0:1:1:2")],
    &[("submission_step_s", "7")],
    &[("clearing_lag_weights", "0")],
    &[("prompt_permille", "1001")],
    &[("prompt_max_s", "0")],
    &[("end_date", "2027-12-31")],
    &[("end_date", "2038-01-08")],
    &[("cycle_day_min", "20"), ("cycle_day_max", "10")],
    &[("activity_classes", "1:24001")],
    &[("burst_size_min", "20"), ("burst_size_max", "10")],
    &[("burst_gap_max_s", "86400")],
    &[("accounts", "4294967295")],
];

// @spec NC-GYM-CARD-WORLD-235
#[test]
fn of_two_broken_rules_the_first_in_the_order_of_the_design_decides_the_refusal() {
    let dir = scratch("rule-order").join("absent");
    let refusal = |changes: &[(&str, &str)]| {
        let mut p = WorldParams::slice();
        for (name, value) in changes {
            p.set(name, value).expect("the text form is right");
        }
        refused(make(&p, &dir), 64, &format!("{changes:?}"))
    };
    let alone: Vec<String> = BROKEN_RULES.iter().map(|rule| refusal(rule)).collect();
    let mut pairs = 0;
    for (i, first) in BROKEN_RULES.iter().enumerate() {
        assert!(names(&alone[i], first[0].0), "{first:?}: {}", alone[i]);
        for later in &BROKEN_RULES[i + 1..] {
            // Two rules broken through one parameter cannot be broken at once.
            if later.iter().any(|(name, _)| first.iter().any(|(other, _)| name == other)) {
                continue;
            }
            assert_eq!(refusal(&[*first, *later].concat()), alone[i], "{first:?} before {later:?}");
            pairs += 1;
        }
    }
    assert!(pairs > 400, "{pairs} pairs");
}

// @spec NC-GYM-CARD-WORLD-083, NC-GYM-CARD-WORLD-208
#[test]
fn generate_replaces_what_a_killed_call_left() {
    let root = scratch("left");
    make(&small(), &root.join("fresh")).unwrap();
    let dir = root.join("used");
    std::fs::create_dir(&dir).unwrap();
    for left in ["ingress.bin", "ingress.bin.tmp", "ingress.manifest.tmp"] {
        std::fs::write(dir.join(left), vec![9u8; 100_000]).unwrap();
    }
    make(&small(), &dir).unwrap();
    let contents = |d: &Path| snapshot(d).into_iter().map(|(name, f)| (name, f.0)).collect::<Vec<_>>();
    assert!(contents(&dir) == contents(&root.join("fresh")));
}

// @spec NC-GYM-CARD-WORLD-080, NC-GYM-CARD-WORLD-082, NC-GYM-CARD-WORLD-208
#[test]
fn generate_that_cannot_create_or_rename_is_exit_74_and_leaves_no_manifest_and_no_temporary_file() {
    let root = scratch("io");
    std::fs::write(root.join("file"), b"").unwrap();
    refused(make(&small(), &root.join("file/below")), 74, "a directory below a file");
    // A directory in the place of the stream lets everything succeed up to the rename.
    let dir = root.join("t");
    std::fs::create_dir_all(dir.join("ingress.bin/x")).unwrap();
    refused(make(&small(), &dir), 74, "rename onto a directory");
    assert_eq!(snapshot(&dir).keys().collect::<Vec<_>>(), ["ingress.bin"]);
}

// @spec NC-GYM-CARD-WORLD-088, NC-GYM-CARD-WORLD-089, NC-GYM-CARD-WORLD-212
#[test]
fn generate_again_succeeds_and_changes_nothing_even_when_the_manifests_counts_are_wrong() {
    let dir = scratch("again");
    let first = make(&small(), &dir).unwrap();
    // Beside a finished stream even a leftover of a killed call stays.
    std::fs::write(dir.join("ingress.bin.tmp"), b"left").unwrap();
    std::fs::write(dir.join("ingress.manifest.tmp"), b"left").unwrap();
    let before = snapshot(&dir);
    assert_eq!(make(&small(), &dir).unwrap(), first);
    assert_eq!(snapshot(&dir), before);
    let mut odd = first.clone();
    odd.world.requests += 1;
    odd.records.tick = 0;
    odd.slot_count = 5;
    std::fs::write(dir.join("ingress.manifest"), odd.to_bytes()).unwrap();
    let before = snapshot(&dir);
    assert_eq!(make(&small(), &dir).unwrap(), odd);
    assert_eq!(snapshot(&dir), before);
}

// @spec NC-GYM-CARD-WORLD-084, NC-GYM-CARD-WORLD-085, NC-GYM-CARD-WORLD-086, NC-GYM-CARD-WORLD-087, NC-GYM-CARD-WORLD-089, NC-GYM-CARD-WORLD-210
#[test]
fn generate_refuses_a_target_that_holds_anything_but_the_requested_stream_and_changes_no_file() {
    let own_fees = LateFeeParams { late_fee_first: 2_345, late_fee_repeat: 1_234 };
    let own_holds = HoldParams { hold_days: 11, uncleared_permille: 22 };
    let own_limits = LimitParams { request_limit_first_day: 0, request_limit_spread_days: 1, ..limits::default_limits() };
    let of_4 = Rules::V4(pay::defaults(), own_fees.clone(), own_holds.clone());
    let of_5 = Rules::V5(pay::defaults(), own_fees.clone(), own_holds, own_limits);
    for rules in [Rules::V1, Rules::V2(pay::defaults()), Rules::V3(pay::defaults(), own_fees), of_4, of_5] {
        refuses_all_but_the_stream_of(&WorldParams { rules, ..small() });
    }
}

fn refuses_all_but_the_stream_of(requested: &WorldParams) {
    let version = requested.rules.version();
    let root = scratch(&format!("targets-{version}"));
    let write = |dir: &Path| generate_with(requested, dir, &mut pay::SameStatement::default());
    let own = write(&root.join("own")).unwrap();
    let stream = std::fs::read(root.join("own/ingress.bin")).unwrap();
    let text = own.to_bytes();
    let dir = root.join("t");
    let refuses = |exit: i32, what: &str| {
        let before = snapshot(&dir);
        let message = refused(write(&dir), exit, &format!("version {version}: {what}"));
        assert_eq!(snapshot(&dir), before, "version {version}: {what}");
        assert!(exit != 64 || message.contains(dir.to_str().unwrap()), "{what}: {message}");
    };
    write_target(&dir, &text[..text.len() - 1], &stream);
    refuses(65, "a manifest that does not parse");
    let edited = Derivation::Edited { base_ingress_sha256: own.ingress_sha256, base_kind: Kind::WellFormed, label: "x".into() };
    let mutated = Derivation::Mutated {
        base_ingress_sha256: own.ingress_sha256,
        request: one_tick(),
        applied: vec![Applied { kind: "corrupt_tick".into(), application: 0, position: 3 }],
    };
    for (what, other) in [
        ("another seed", Manifest { params: WorldParams { seed: 1, ..requested.clone() }, ..own.clone() }),
        ("another weight", Manifest { params: WorldParams { clearing_lag_weights: vec![1], ..requested.clone() }, ..own.clone() }),
        ("another generator version", Manifest { generator_version: 2, ..own.clone() }),
        ("another rules version", Manifest { params: WorldParams { rules: Rules::of(6), ..requested.clone() }, ..own.clone() }),
        ("the kind edited", Manifest { derivation: edited, ..own.clone() }),
        ("the kind mutated", Manifest { derivation: mutated, ..own.clone() }),
    ] {
        write_target(&dir, &other.to_bytes(), &stream);
        refuses(64, what);
    }
    write_target(&dir, &text, &stream[..stream.len() - 128]);
    std::fs::write(dir.join("ingress.bin.tmp"), b"left").unwrap();
    std::fs::write(dir.join("ingress.manifest.tmp"), b"left").unwrap();
    refuses(65, "a shorter stream, beside leftovers of a killed call");
    let mut flipped = stream.clone();
    flipped[1_000] ^= 1;
    write_target(&dir, &text, &flipped);
    refuses(65, "a changed stream");
    std::fs::remove_file(dir.join("ingress.bin")).unwrap();
    refuses(65, "no stream");
    std::fs::create_dir(dir.join("ingress.bin")).unwrap();
    refuses(74, "an unreadable stream");
    std::fs::remove_file(dir.join("ingress.manifest")).unwrap();
    std::fs::create_dir(dir.join("ingress.manifest")).unwrap();
    refuses(74, "an unreadable manifest");
}

// @spec NC-GYM-CARD-WORLD-213
#[test]
fn generating_the_slice_writes_the_printed_manifest() {
    let dir = scratch("slice");
    generate(&WorldParams::slice(), &dir).unwrap();
    assert_eq!(unstated(std::fs::read(dir.join("ingress.manifest")).unwrap()), SLICE_MANIFEST);
}

// @spec NC-GYM-CARD-WORLD-222
#[test]
fn the_expected_approvals_are_the_egress_records_the_oracle_gives_for_the_finished_file() {
    let dir = scratch("egress");
    // Low limits, so that some requests are declined.
    let params = WorldParams { limit_bands: vec![LimitBand { weight: 1, low: 10_000, high: 30_000 }], accounts: 20, ..small() };
    let m = generate(&params, &dir).unwrap();
    let mut oracle = OracleModel::new(&params).unwrap();
    let egress = file_records(&dir.join("ingress.bin")).iter().filter(|r| oracle.push(r).egress).count() as u64;
    assert_eq!(m.world.requests_expected_approved, egress);
    assert!(m.world.requests_expected_declined > 0 && egress > 0);
}

// ------------------------------------------------------------- the two files, through the other functions

fn one_tick() -> MutationRequest {
    MutationRequest { seed: 1, kinds: vec![("corrupt_tick".into(), 1)] }
}

// @spec NC-GYM-CARD-WORLD-078, NC-GYM-CARD-WORLD-082, NC-GYM-CARD-WORLD-083, NC-GYM-CARD-WORLD-084, NC-GYM-CARD-WORLD-086, NC-GYM-CARD-WORLD-208, NC-GYM-CARD-WORLD-209
#[test]
fn mutate_treats_its_target_directory_as_generate_does() {
    let root = scratch("mutate");
    let base = root.join("base");
    make(&small(), &base).unwrap();
    let new = root.join("new/deeper");
    let m = mutate(&base, &new, &one_tick()).unwrap();
    assert_eq!(snapshot(&new).keys().collect::<Vec<_>>(), ["ingress.bin", "ingress.manifest"]);
    assert_eq!(std::fs::read(new.join("ingress.manifest")).unwrap(), m.to_bytes());

    let left = root.join("left");
    write_target(&left, b"", &[9; 100_000]);
    std::fs::rename(left.join("ingress.manifest"), left.join("ingress.manifest.tmp")).unwrap();
    std::fs::write(left.join("ingress.bin.tmp"), b"left").unwrap();
    assert_eq!(mutate(&base, &left, &one_tick()).unwrap(), m);
    assert_eq!(snapshot(&left).keys().collect::<Vec<_>>(), ["ingress.bin", "ingress.manifest"]);

    let garbage = root.join("garbage");
    write_target(&garbage, b"no manifest", b"");
    refused(mutate(&base, &garbage, &one_tick()), 65, "a manifest that does not parse");
    let message = refused(mutate(&base, &base, &one_tick()), 64, "the base's own directory");
    assert!(message.contains(base.to_str().unwrap()), "{message}");

    let too_many = MutationRequest { seed: 1, kinds: vec![("corrupt_tick".into(), 1_000)] };
    refused(mutate(&base, &root.join("never/made"), &too_many), 64, "more applications than TICKs");
    assert!(!root.join("never").exists());

    let blocked = root.join("blocked");
    std::fs::create_dir_all(blocked.join("ingress.bin/x")).unwrap();
    refused(mutate(&base, &blocked, &one_tick()), 74, "rename onto a directory");
    assert_eq!(snapshot(&blocked).keys().collect::<Vec<_>>(), ["ingress.bin"]);
}

// @spec NC-GYM-CARD-WORLD-210, NC-GYM-CARD-WORLD-211
#[test]
fn a_base_file_of_mutate_is_exit_66_when_missing_and_74_when_unreadable() {
    let root = scratch("base");
    let (base, target) = (root.join("base"), root.join("t"));
    let exit = |exit: i32, what: &str| {
        refused(mutate(&base, &target, &one_tick()), exit, what);
        assert!(!target.exists(), "{what}");
    };
    exit(66, "no base directory");
    std::fs::create_dir(&base).unwrap();
    exit(66, "no base manifest");
    std::fs::create_dir(base.join("ingress.manifest")).unwrap();
    exit(74, "an unreadable base manifest");
    std::fs::remove_dir(base.join("ingress.manifest")).unwrap();
    std::fs::write(base.join("ingress.manifest"), stated(SLICE_MANIFEST)).unwrap();
    exit(66, "no base stream");
    std::fs::create_dir(base.join("ingress.bin")).unwrap();
    exit(74, "an unreadable base stream");
}

// @spec NC-GYM-CARD-WORLD-210, NC-GYM-CARD-WORLD-211
#[test]
fn a_stream_given_to_check_is_exit_66_when_missing_and_74_when_unreadable() {
    let dir = scratch("check");
    refused(check(&dir.join("missing"), &slice_manifest()), 66, "missing");
    refused(check(&dir, &slice_manifest()), 74, "a directory");
}

// @spec NC-GYM-CARD-WORLD-082, NC-GYM-CARD-WORLD-210, NC-GYM-CARD-WORLD-211
#[test]
fn an_edited_stream_is_exit_66_when_missing_and_74_when_it_cannot_be_read_or_its_manifest_not_written() {
    let dir = scratch("edited");
    let describe = || manifest_for_edited(&slice_manifest(), &dir, "cut", RecordCountChoice::Base);
    refused(describe(), 66, "no stream");
    std::fs::create_dir(dir.join("ingress.bin")).unwrap();
    refused(describe(), 74, "an unreadable stream");
    std::fs::remove_dir(dir.join("ingress.bin")).unwrap();
    std::fs::write(dir.join("ingress.bin"), [0; 128]).unwrap();
    // A directory in the place of the manifest lets everything succeed up to the rename.
    std::fs::create_dir_all(dir.join("ingress.manifest/x")).unwrap();
    refused(describe(), 74, "rename onto a directory");
    assert_eq!(snapshot(&dir).keys().collect::<Vec<_>>(), ["ingress.bin", "ingress.manifest"]);
}
