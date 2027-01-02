// lane: proof-matrix
//! The topology matrix, the fixtures with their coverage floor, and determinism (`proof-design.md` §3, §7,
//! §11.1). The source scan's tests are beside the scanner, the one file that may spell what it forbids.

use nc_gym_card::proof::args::{GenerateArgs, WorldChoice};
use nc_gym_card::proof::determinism::{self, different_ingress, same_kill_list, same_run, same_stream, ProcessRun, StreamFiles};
use nc_gym_card::proof::epochs::{EpochLine, Epochs, LifeLine, Mark};
use nc_gym_card::proof::fixtures::{fixture, fixture_over, hostile_kinds, make, Fixture, Golden, Stream, NAMES};
use nc_gym_card::proof::image::Image;
use nc_gym_card::proof::matrix::{self, cells, differing_outputs, expectation, golden_failures, process_partitions, write_agreed, wrong_cell_count, Candidate, Cell, Expectation};
use nc_gym_card::proof::memory::{run_in_memory, MemoryRun};
use nc_gym_card::proof::predict::{self, PaymentModel};
use nc_gym_card::proof::rundir::COMMAND_LOCK;
use nc_gym_card::proof::{digest, generate_cmd, ProofError, Scale, SuiteContext, SuiteReport};
use nc_gym_card::run::{files, run_constants, Topology};
use nc_gym_card::wire::{self, record, ApprovalSlot, RecordClass, RecordKind, SlotKind, StatementSlot, WorldSlot};
use nc_gym_card::world::{mutation_kinds, ActivityClass, Category, Derivation, Kind, LimitBand, Manifest, Rules, WorldParams};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[path = "proof-matrix/payments.rs"]
mod payments;
#[path = "proof-matrix/fees.rs"]
mod fees;
#[path = "proof-matrix/expiry.rs"]
mod expiry;
#[path = "proof-matrix/limits.rs"]
mod limits;

const SCALES: [Scale; 3] = [Scale::Fast, Scale::Release, Scale::Long];

/// An empty directory of this test.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-matrix-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn context(name: &str, scale: Scale) -> SuiteContext {
    SuiteContext { scale, binary: PathBuf::from(env!("CARGO_BIN_EXE_card-year")), scratch: scratch(name), case: None }
}

/// The names of the entries of a directory.
fn entries(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
}

fn committed(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(name)
}

// ---- Matrix -------------------------------------------------------------------------------------

const PARTITIONS: [&[usize]; 4] = [&[3], &[2, 1], &[1, 2], &[1, 1, 1]];

fn distinct(cells: &[Cell]) -> BTreeSet<Cell> {
    cells.iter().copied().collect()
}

/// A cell with the engine's defaults written out, so that cells of different scales can be compared.
fn resolved(cell: &Cell) -> (&'static [usize], usize, usize, bool) {
    (cell.partition, cell.batch_size.unwrap_or(4096), cell.ring_capacity.unwrap_or(1024), cell.verify_ownership)
}

// @spec NC-GYM-CARD-PROOF-165
#[test]
fn the_full_matrix_is_every_combination_of_its_axes_with_one_ring_capacity_for_the_single_stage() {
    for scale in [Scale::Release, Scale::Long] {
        let all = cells(scale, 1);
        assert_eq!((all.len(), distinct(&all).len()), (60, 60));
        for partition in PARTITIONS {
            for batch in [1, 7, 4096] {
                for verify in [false, true] {
                    let rings: BTreeSet<usize> = all.iter().filter(|c| c.partition == partition && c.batch_size == Some(batch) && c.verify_ownership == verify).map(|c| c.ring_capacity.unwrap()).collect();
                    if partition == [3] {
                        assert_eq!(rings.len(), 1, "{batch} {verify}");
                    } else {
                        assert_eq!(rings, BTreeSet::from([1, 2, 1024]), "{partition:?} {batch} {verify}");
                    }
                }
            }
        }
    }
}

/// Every composition of the four operators of rules version 5.
const PARTITIONS_OF_FOUR: [&[usize]; 8] = [&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]];

// @spec NC-GYM-CARD-PROOF-1254
#[test]
fn from_version_5_on_the_full_matrix_is_every_combination_over_the_eight_partitions_of_four_operators() {
    let mut expected = BTreeSet::new();
    for partition in PARTITIONS_OF_FOUR {
        for batch in [1, 7, 4096] {
            for &ring in if partition == [4] { &[1024][..] } else { &[1, 2, 1024] } {
                for verify_ownership in [false, true] {
                    expected.insert(Cell { partition, batch_size: Some(batch), ring_capacity: Some(ring), verify_ownership });
                }
            }
        }
    }
    assert_eq!(expected.len(), 132);
    for scale in [Scale::Release, Scale::Long] {
        let all = cells(scale, 5);
        assert_eq!((all.len(), distinct(&all)), (132, expected.clone()));
    }
}

// @spec NC-GYM-CARD-PROOF-1255
#[test]
fn from_version_5_on_the_fast_matrix_is_eight_default_cells_one_verified_stage_and_sixteen_corner_cells() {
    let mut expected = BTreeSet::from([Cell { partition: &[4], batch_size: None, ring_capacity: None, verify_ownership: true }]);
    for partition in PARTITIONS_OF_FOUR {
        expected.insert(Cell { partition, batch_size: None, ring_capacity: None, verify_ownership: false });
    }
    for partition in [&[3, 1][..], &[1, 1, 1, 1]] {
        for batch in [1, 4096] {
            for ring in [1, 1024] {
                for verify_ownership in [false, true] {
                    expected.insert(Cell { partition, batch_size: Some(batch), ring_capacity: Some(ring), verify_ownership });
                }
            }
        }
    }
    let all = cells(Scale::Fast, 5);
    assert_eq!((all.len(), distinct(&all)), (25, expected));
    let full: BTreeSet<_> = cells(Scale::Release, 5).iter().map(resolved).collect();
    assert!(all.iter().all(|c| full.contains(&resolved(c))), "a larger scale runs every case of the smaller one");
}

/// The versions before keep the cells and the processes that they had.
// @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166, NC-GYM-CARD-PROOF-173
#[test]
fn below_version_5_every_rules_version_has_the_cells_and_the_processes_of_three_operators() {
    for version in 1..=4 {
        for scale in SCALES {
            assert_eq!(cells(scale, version), cells(scale, 1), "{scale:?}, version {version}");
            assert!(cells(scale, version).iter().all(|c| c.partition.iter().sum::<usize>() == 3));
        }
        assert_eq!(process_partitions(version), [&[3][..], &[2, 1], &[1, 1, 1]], "version {version}");
    }
}

// At the engine's defaults, 4096 and 1024, two of the four default cells repeat a cell of the
// product. The line says 21 cells, so 21 run, of which 19 differ.
// @spec NC-GYM-CARD-PROOF-166
#[test]
fn the_fast_matrix_is_four_default_cells_sixteen_corner_cells_and_one_verified_stage() {
    let all = cells(Scale::Fast, 1);
    assert_eq!(all.len(), 21);
    let mut expected = BTreeSet::from([Cell { partition: PARTITIONS[0], batch_size: None, ring_capacity: None, verify_ownership: true }]);
    for partition in PARTITIONS {
        expected.insert(Cell { partition, batch_size: None, ring_capacity: None, verify_ownership: false });
    }
    for partition in [PARTITIONS[1], PARTITIONS[3]] {
        for batch in [1, 4096] {
            for ring in [1, 1024] {
                for verify_ownership in [false, true] {
                    expected.insert(Cell { partition, batch_size: Some(batch), ring_capacity: Some(ring), verify_ownership });
                }
            }
        }
    }
    assert_eq!(distinct(&all), expected);
    let full: BTreeSet<_> = cells(Scale::Release, 1).iter().map(resolved).collect();
    assert!(all.iter().all(|c| full.contains(&resolved(c))), "a larger scale runs every case of the smaller one");
}

// @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166
#[test]
fn a_cell_is_assembled_with_its_own_partition_batch_ring_and_verification() {
    let t = Cell { partition: &[2, 1], batch_size: Some(7), ring_capacity: Some(2), verify_ownership: true }.topology();
    assert_eq!((t.partition, t.batch_size, t.ring_capacity, t.verify_ownership), (Some(vec![2, 1]), Some(7), Some(2), true));
    let t = Cell { partition: &[1, 2], batch_size: None, ring_capacity: None, verify_ownership: false }.topology();
    assert_eq!((t.partition, t.batch_size, t.ring_capacity, t.verify_ownership), (Some(vec![1, 2]), None, None, false));
}

// @spec NC-GYM-CARD-PROOF-167
#[test]
fn a_stream_with_one_cell_too_few_or_too_many_fails_the_suite() {
    for (scale, right) in [(Scale::Fast, 21), (Scale::Release, 60), (Scale::Long, 60)] {
        assert_eq!(wrong_cell_count("dense", scale, right), None);
        for wrong in [0, right - 1, right + 1, 80 - right] {
            let failure = wrong_cell_count("dense", scale, wrong).unwrap_or_else(|| panic!("{scale:?} accepts {wrong} cells"));
            assert!(failure.contains("dense") && failure.contains(&format!("{wrong} cells ran, {right} required")), "{failure}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1256
#[test]
fn a_stream_of_version_5_with_another_number_of_cells_than_25_or_132_fails_the_suite() {
    for (scale, right) in [(Scale::Fast, 25), (Scale::Release, 132), (Scale::Long, 132)] {
        assert_eq!(wrong_cell_count("limits", scale, right), None, "{scale:?}");
        // Those of the versions before among them.
        for wrong in [0, 21, 60, right - 1, right + 1, 157 - right] {
            let failure = wrong_cell_count("limits", scale, wrong).unwrap_or_else(|| panic!("{scale:?} accepts {wrong} cells"));
            assert!(failure.contains("limits") && failure.contains(&format!("{wrong} cells ran, {right} required")), "{failure}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-170, NC-GYM-CARD-PROOF-171, NC-GYM-CARD-PROOF-172, NC-GYM-CARD-PROOF-618, NC-GYM-CARD-PROOF-619, NC-GYM-CARD-PROOF-1090, NC-GYM-CARD-PROOF-1268
#[test]
fn each_scale_of_the_matrix_adds_streams_to_the_one_before() {
    assert_eq!(matrix::streams(Scale::Fast), ["golden", "hostile", "dense", "hostile-payments", "limits"]);
    assert_eq!(matrix::streams(Scale::Release), ["golden", "hostile", "dense", "dense-hostile", "payments", "fees", "expiry", "hostile-payments", "limits"]);
    assert_eq!(matrix::streams(Scale::Long), ["golden", "hostile", "dense", "dense-hostile", "payments", "fees", "expiry", "hostile-payments", "limits", "slice"]);
}

fn outputs(n: u8) -> Golden {
    Golden { ingress: [n; 32], egress: [n + 1; 32], dlq: [n + 2; 32], export: [n + 3; 32], digest: [n + 4; 32] }
}

// @spec NC-GYM-CARD-PROOF-168, NC-GYM-CARD-PROOF-169
#[test]
fn a_cell_that_differs_in_one_output_fails_by_the_name_of_that_output() {
    let right = outputs(1);
    assert_eq!(differing_outputs(&right, &right), Vec::<&str>::new());
    assert_eq!(differing_outputs(&right, &Golden { egress: [9; 32], ..right }), ["egress"]);
    assert_eq!(differing_outputs(&right, &Golden { dlq: [9; 32], ..right }), ["dlq"]);
    assert_eq!(differing_outputs(&right, &Golden { export: [9; 32], ..right }), ["export"]);
    assert_eq!(differing_outputs(&right, &Golden { digest: [9; 32], ..right }), ["digest"]);
}

// @spec NC-GYM-CARD-PROOF-168, NC-GYM-CARD-PROOF-169
#[test]
fn streams_with_committed_goldens_are_held_to_them_and_every_other_to_a_separate_run() {
    for name in ["golden", "hostile"] {
        assert_eq!(expectation(name), Expectation::Committed, "{name}");
    }
    for name in ["dense", "dense-hostile", "slice"] {
        assert_eq!(expectation(name), Expectation::SeparateRun, "{name}");
    }
}

fn assert_clean(report: &SuiteReport, assertion: &str, evaluated: u64) {
    let count = report.assertions.get(assertion).unwrap_or_else(|| panic!("{assertion} was never evaluated"));
    assert_eq!((count.evaluated, count.failed), (evaluated, 0), "{assertion}: {:?}", report.failures);
}

// The processes run over every stream of the scale.
// @spec NC-GYM-CARD-PROOF-167, NC-GYM-CARD-PROOF-168, NC-GYM-CARD-PROOF-169, NC-GYM-CARD-PROOF-170, NC-GYM-CARD-PROOF-173, NC-GYM-CARD-PROOF-812, NC-GYM-CARD-PROOF-813, NC-GYM-CARD-RULES-INV-027
// @spec NC-GYM-CARD-PROOF-1255, NC-GYM-CARD-PROOF-1256, NC-GYM-CARD-PROOF-1257, NC-GYM-CARD-PROOF-1258, NC-GYM-CARD-PROOF-1268
#[test]
fn the_matrix_passes_at_the_fast_scale_in_memory_and_through_the_binary() {
    let report = matrix::matrix(&context("suite", Scale::Fast)).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_clean(&report, "cells-equal", 4 * 21 + 25);
    for assertion in ["topology-witnessed", "epochs-equal"] {
        assert_clean(&report, assertion, 4 * (21 + 3) + 25 + 3);
    }
    assert_clean(&report, "cell-count", 5);
    assert_clean(&report, "processes-equal", 4 * 3 + 3);
}

// @spec NC-GYM-CARD-PROOF-810
#[test]
fn a_run_in_memory_witnesses_the_topology_it_was_asked_for() {
    let s = stream("witness", "short");
    let whole = Topology { partition: Some(vec![1, 2]), batch_size: Some(7), ring_capacity: Some(2), verify_ownership: true };
    for asked in [whole, Topology::default()] {
        assert_eq!(run_in_memory(&s.manifest, s.records.clone(), &asked, false).unwrap().topology, asked);
    }
}

// @spec NC-GYM-CARD-PROOF-811, NC-GYM-CARD-PROOF-035
#[test]
fn the_command_run_prints_the_topology_it_was_given_and_nothing_of_the_engines_default_one() {
    let dir = scratch("topology-line");
    let printed = |name: &str, flags: &[&str]| {
        let dir = dir.join(name);
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_card-year")).args(["run", "--fixture", "short", "--dir", dir.to_str().unwrap()]).args(flags).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        (String::from_utf8(output.stdout).unwrap(), std::fs::read_to_string(dir.join("digest.txt")).unwrap())
    };
    let (default, kept) = printed("default", &[]);
    assert_eq!(default, kept);
    assert!(!default.contains("topology"), "{default}");
    for (name, flags, line) in [
        ("all", &["--partition", "2,1", "--batch", "7", "--ring", "2", "--verify-ownership"][..], "topology   partition 2,1, batch 7, ring 2, ownership verification on\n"),
        ("one", &["--partition", "3"], "topology   partition 3, batch -, ring -, ownership verification off\n"),
        ("other", &["--batch", "9"], "topology   partition -, batch 9, ring -, ownership verification off\n"),
    ] {
        assert_eq!(printed(name, flags), (format!("{line}{default}"), default.clone()), "one line more on stdout and none in digest.txt");
    }
}

// @spec NC-GYM-CARD-PROOF-173
#[test]
fn the_partitions_that_run_as_processes_are_one_two_and_three_stages() {
    assert_eq!(process_partitions(1), [&[3][..], &[2, 1], &[1, 1, 1]]);
}

// @spec NC-GYM-CARD-PROOF-1258
#[test]
fn the_partitions_of_version_5_that_run_as_processes_are_one_two_and_four_stages() {
    assert_eq!(process_partitions(5), [&[4][..], &[3, 1], &[1, 1, 1, 1]]);
}

// ---- Fixtures -----------------------------------------------------------------------------------

/// A stand-in for the set `slice` of `world-design.md` §2, so that these tests need no other module: its
/// scalars are the set's, its four tables are shortened.
fn slice() -> WorldParams {
    WorldParams {
        rules: Rules::V1,
        seed: 0x4341_5244_5945_4152,
        accounts: 1000,
        start_date: 21_184,
        end_date: 21_214,
        settlement_period_s: 3600,
        approvals_per_account: 256,
        issuers: 4,
        merchants: 500,
        limit_bands: vec![LimitBand { weight: 40, low: 50_000, high: 150_000 }],
        limit_step: 10_000,
        cycle_day_min: 1,
        cycle_day_max: 28,
        activity_classes: vec![ActivityClass { weight: 60, rate: 300 }],
        candidates_per_day: 24,
        hour_weights: vec![1; 24],
        burst_permille: 5,
        burst_size_min: 2,
        burst_size_max: 20,
        burst_gap_max_s: 90,
        categories: vec![Category { code: 5411, weight: 1, low: 100, high: 20_000 }],
        submission_step_s: 900,
        clearing_lag_weights: vec![55, 30, 10, 3, 2],
        prompt_permille: 20,
        prompt_max_s: 600,
    }
}

fn named(name: &str) -> Fixture {
    let f = fixture_over(&slice(), name).unwrap_or_else(|| panic!("no fixture {name}"));
    assert_eq!(f.name, name);
    f
}

fn golden_params() -> WorldParams {
    WorldParams { accounts: 24, burst_permille: 50, ..slice() }
}

fn short_params() -> WorldParams {
    // 2028-01-08 is seven days after 2028-01-01.
    WorldParams { accounts: 24, end_date: 21_191, settlement_period_s: 14_400, approvals_per_account: 64, burst_permille: 100, cycle_day_min: 5, cycle_day_max: 7, ..slice() }
}

fn dense_params() -> WorldParams {
    WorldParams { accounts: 200, approvals_per_account: 128, end_date: 21_186, settlement_period_s: 86_400, burst_permille: 1000, ..slice() }
}

// @spec NC-GYM-CARD-PROOF-247, NC-GYM-CARD-PROOF-248, NC-GYM-CARD-PROOF-249
#[test]
fn golden_short_and_dense_are_the_slice_with_exactly_their_own_parameters_changed() {
    for (name, params) in [("golden", golden_params()), ("short", short_params()), ("dense", dense_params()), ("slice", slice())] {
        let f = named(name);
        assert_eq!(f.params, params, "{name}");
        assert_eq!(f.mutations, None, "{name}");
    }
    let other = WorldParams { seed: 7, merchants: 9, ..slice() };
    for name in ["golden", "short", "dense"] {
        let f = fixture_over(&other, name).unwrap();
        assert_eq!((f.params.seed, f.params.merchants), (7, 9), "{name} takes what it does not name from the set");
    }
}

/// The request in table order, whatever order the fixture lists it in.
fn request_of(f: &Fixture) -> (u64, Vec<(String, u32)>) {
    let request = f.mutations.as_ref().unwrap_or_else(|| panic!("{} is not mutated", f.name));
    let mut kinds = request.kinds.clone();
    kinds.sort_by_key(|(k, _)| mutation_kinds(1).iter().position(|m| m == k));
    (request.seed, kinds)
}

fn every_kind(count: u32) -> Vec<(String, u32)> {
    mutation_kinds(1).iter().map(|k| (k.to_string(), count)).collect()
}

// @spec NC-GYM-CARD-PROOF-250, NC-GYM-CARD-PROOF-251
#[test]
fn hostile_and_hostile_short_apply_every_mutation_kind_in_one_request_under_seed_one() {
    let (hostile, short) = (named("hostile"), named("hostile-short"));
    assert_eq!((&hostile.params, request_of(&hostile)), (&golden_params(), (1, every_kind(2))));
    assert_eq!((&short.params, request_of(&short)), (&short_params(), (1, every_kind(1))));
}

// @spec NC-GYM-CARD-PROOF-252
#[test]
fn every_mutation_kind_has_a_fixture_of_its_own_with_three_applications_over_golden() {
    let names: Vec<String> = mutation_kinds(1).iter().map(|k| format!("hostile-{k}")).collect();
    assert_eq!(hostile_kinds(), names);
    for (name, kind) in names.iter().zip(mutation_kinds(1).iter().copied()) {
        let f = named(name);
        assert_eq!((&f.params, request_of(&f)), (&golden_params(), (1, vec![(kind.to_owned(), 3)])), "{name}");
    }
}

// @spec NC-GYM-CARD-PROOF-253
#[test]
fn dense_hostile_is_dense_with_two_hundred_corrupted_records() {
    let f = named("dense-hostile");
    assert_eq!((&f.params, request_of(&f)), (&dense_params(), (1, vec![("corrupt_record".to_owned(), 200)])));
}

/// SHA-256 of `ingress.bin` of these fixtures.
const INGRESS_PINS: [(&str, &str); 5] = [
    ("short", "261be2910735187a25c606f6fa6af9a86f285d1e1de82ffbf363475b746cc147"),
    ("hostile-short", "d6d60229064fd8355624dd3385577f2b10bfd42afa6d51d34076cccb6a744add"),
    ("hostile", "47f9ccde3dc6610b2324ab720fcde91e1daefea3de3d19389bec37f7ac05ac99"),
    ("dense", "9587fce3eff5dcca6a78760d71ca6b84ab254ff252a3665078f373d02386515f"),
    ("dense-hostile", "a9186fccdece6c3606604140aefb8514d839b8799c4a9a48569f3784f127f6da"),
];

/// SHA-256 over the 33 ingress hashes of the fixtures `hostile-<kind>`, in the order of the kinds of rules version 1.
const HOSTILE_KINDS_PIN: &str = "eef85221c06de120ef6f9b45d70eaa6c9fa94622f2a274f9738039ddfa062cb9";

fn hex(hash: [u8; 32]) -> String {
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

// @spec NC-GYM-CARD-PROOF-756
#[test]
fn the_ingress_of_the_named_fixtures_of_rules_version_1_has_the_hashes_held_here() {
    let found = INGRESS_PINS.map(|(name, _)| (name, hex(stream("pin", name).ingress_sha256)));
    assert_eq!(found, INGRESS_PINS.map(|(name, held)| (name, held.to_owned())));
}

// @spec NC-GYM-CARD-PROOF-756
#[test]
fn the_ingress_of_the_fixtures_of_one_mutation_kind_has_the_one_hash_held_here() {
    let hashes: Vec<u8> = hostile_kinds().iter().flat_map(|name| stream("pin", name).ingress_sha256).collect();
    assert_eq!(hex(digest::sha256(&hashes)), HOSTILE_KINDS_PIN);
}

/// The arguments of `card-year run` for a set, and the digest the README shows for it.
const README_DIGESTS: [(&str, &[&str], &str); 4] = [
    ("slice", &[], "fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c"),
    ("payments", &["--world", "payments"], "9d2750f6d6bf6d5bd4eb553ee6f964e3e76d6c4eca96d6ed379278951681f962"),
    ("fees", &["--world", "fees"], "07d6462a06c58519558a2e6290513d20b6efc29278e55dd01dcb08cc42aa9041"),
    ("limits", &["--world", "limits"], "a06ff7accc787fac5dc5588ce4ff7da3c2bd6a3d74e33bcce27133aecae73142"),
];

// @spec NC-GYM-CARD-PROOF-757
#[test]
fn a_run_of_slice_of_payments_of_fees_and_of_limits_prints_the_digests_the_readme_shows() {
    let readme = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md")).unwrap();
    for (name, world, held) in README_DIGESTS {
        let around = scratch(&format!("readme-{name}"));
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_card-year")).arg("run").args(world).arg("--dir").arg(around.join("run")).output().unwrap();
        assert!(output.status.success(), "{name}: {}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8(output.stdout).unwrap();
        let printed = stdout.lines().rev().find_map(|line| line.strip_prefix("digest")).map(str::trim);
        assert_eq!(printed, Some(held), "{name}");
        assert!(readme.contains(held), "README.md does not show the digest of {name}");
        std::fs::remove_dir_all(&around).unwrap();
    }
}

#[test]
fn a_name_that_is_no_fixture_has_none() {
    for name in ["", "year", "Golden", "hostile-", "hostile-nothing", "golden-hostile"] {
        assert_eq!(fixture_over(&slice(), name), None, "{name:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-247, NC-GYM-CARD-PROOF-248, NC-GYM-CARD-PROOF-249
#[test]
fn the_fixtures_are_built_over_the_slice_of_the_world_leaf_and_their_parameters_are_accepted() {
    let of_later_versions = [&payments::OF_VERSION_TWO[..], &fees::OF_VERSION_THREE, &expiry::OF_VERSION_FOUR, &limits::OF_VERSION_FIVE].concat();
    for name in NAMES.iter().filter(|n| !of_later_versions.contains(n)).map(|n| n.to_string()).chain(hostile_kinds()) {
        let f = fixture(&name).unwrap();
        assert_eq!(Some(&f), fixture_over(&WorldParams::slice(), &name).as_ref());
        assert_eq!(f.params.validate(), Ok(()), "{name}");
    }
}

// @spec NC-GYM-CARD-PROOF-254
#[test]
fn golden_and_short_have_two_merkle_chunks_or_more_and_a_zero_tail() {
    for name in ["golden", "short"] {
        let slots = fixture(name).unwrap().params.slot_count();
        assert!(slots > 1024 && slots % 64 != 0, "{name}: {slots}");
    }
}

/// A fixture's stream made in a directory of its own.
fn stream(test: &str, name: &str) -> Stream {
    let s = Stream::load(name, &scratch(&format!("{test}-{name}"))).unwrap();
    assert_eq!(std::fs::metadata(s.dir.join(files::INGRESS)).unwrap().len(), 128 * s.records.len() as u64, "{name}");
    s
}

fn run(stream: &Stream, keep_images: bool) -> MemoryRun {
    run_in_memory(&stream.manifest, stream.records.clone(), &Topology::default(), keep_images).unwrap()
}

/// The slots of one kind in an image.
fn slots(image: &Image, manifest: &Manifest, kind: SlotKind) -> Vec<[u8; 64]> {
    run_constants(manifest).unwrap().slots(kind).map(|s| *image.slot(u32::try_from(s).unwrap())).collect()
}

fn cut_statements(image: &Image, manifest: &Manifest) -> usize {
    slots(image, manifest, SlotKind::Statement).iter().filter(|s| StatementSlot(*s).status() == wire::STATEMENT_IS_CUT).count()
}

// @spec NC-GYM-CARD-PROOF-531, NC-GYM-CARD-PROOF-532
#[test]
fn a_mutated_fixture_keeps_its_base_inside_its_own_directory_and_writes_nowhere_else() {
    let around = scratch("base");
    let dir = around.join("run");
    let made = fixture("hostile-short").unwrap();
    let manifest = make(&made, &dir).unwrap();
    let pair = BTreeSet::from([files::INGRESS.to_owned(), files::MANIFEST.to_owned()]);
    assert_eq!(entries(&around), BTreeSet::from(["run".to_owned()]));
    assert_eq!(entries(&dir), pair.iter().cloned().chain(["base".to_owned()]).collect());
    assert_eq!(entries(&dir.join("base")), pair, "the base has its stream and manifest and no lock file");

    let base = Manifest::read(&dir.join("base").join(files::MANIFEST)).unwrap();
    assert_eq!((base.kind(), &base.params), (Kind::WellFormed, &made.params));
    assert_eq!(digest::sha256(&std::fs::read(dir.join("base").join(files::INGRESS)).unwrap()), base.ingress_sha256);
    let Derivation::Mutated { base_ingress_sha256, .. } = &manifest.derivation else { panic!("{:?}", manifest.derivation) };
    assert_eq!(*base_ingress_sha256, base.ingress_sha256);
    assert_eq!(make(&made, &dir).unwrap(), manifest, "a second call finds the stream");
}

// @spec NC-GYM-CARD-PROOF-531
#[test]
fn a_well_formed_fixture_has_no_base() {
    let s = stream("no-base", "short");
    assert_eq!(entries(&s.dir), BTreeSet::from([files::INGRESS.to_owned(), files::MANIFEST.to_owned()]));
}

// @spec NC-GYM-CARD-PROOF-531, NC-GYM-CARD-PROOF-532
#[test]
fn the_command_generate_locks_the_run_directory_alone_and_makes_nothing_beside_it() {
    let around = scratch("base-command");
    let dir = around.join("run");
    let args = GenerateArgs { world: WorldChoice::Fixture("hostile-short".to_owned()), dir: Some(dir.clone()) };
    generate_cmd::generate(&args, &mut Vec::new()).unwrap();
    assert_eq!(entries(&around), BTreeSet::from(["run".to_owned()]));
    assert!(entries(&dir).contains(COMMAND_LOCK) && entries(&dir).contains("base"));
    assert!(!entries(&dir.join("base")).contains(COMMAND_LOCK));
}

// @spec NC-GYM-CARD-PROOF-255
#[test]
fn dense_has_a_window_that_overflows_the_largest_batch_and_the_largest_ring() {
    let s = stream("window", "dense");
    let ticks: Vec<usize> = s.records.iter().enumerate().filter(|(_, r)| record::classify(r, 1) == RecordClass::Tick).map(|(i, _)| i).collect();
    let largest = ticks.windows(2).map(|w| w[1] - w[0] - 1).max().unwrap();
    assert!(largest > 4096, "{largest}");
}

// @spec NC-GYM-CARD-PROOF-256
#[test]
fn the_first_statements_of_short_are_cut_in_epoch_six() {
    let s = stream("first-statement", "short");
    let images = run(&s, true).images;
    let cut = |epoch: u64| cut_statements(&images.iter().find(|(e, _)| *e == epoch).unwrap_or_else(|| panic!("no image of epoch {epoch}")).1, &s.manifest);
    assert_eq!(cut(5), 0);
    assert!(cut(6) >= 1);
}

// @spec NC-GYM-CARD-PROOF-257
#[test]
fn golden_and_short_hold_a_record_of_every_kind() {
    for name in ["golden", "short"] {
        let s = stream("kinds", name);
        let mut wanted: Vec<RecordClass> = RecordKind::all(1).iter().map(|k| RecordClass::Data(*k)).collect();
        wanted.extend([RecordClass::Tick, RecordClass::Checkpoint, RecordClass::EndOfStream]);
        for class in wanted {
            assert!(s.records.iter().any(|r| record::classify(r, 1) == class), "{name} has no {class:?}");
        }
    }
}

/// The response codes, states and flags the approvals of an export hold.
fn approvals(export: &Image, manifest: &Manifest) -> (BTreeSet<u8>, BTreeSet<u8>, u8) {
    let slots = slots(export, manifest, SlotKind::Approval);
    let views = || slots.iter().map(ApprovalSlot);
    (views().map(|a| a.response()).collect(), views().map(|a| a.state()).collect(), views().fold(0, |all, a| all | a.flags()))
}

// @spec NC-GYM-CARD-PROOF-258, NC-GYM-CARD-PROOF-259, NC-GYM-CARD-PROOF-260
#[test]
fn golden_and_short_reach_the_coverage_floor_of_a_well_formed_stream() {
    for name in ["golden", "short"] {
        let s = stream("floor", name);
        let export = Image::from_bytes(&run(&s, false).export).unwrap();
        let (responses, states, _) = approvals(&export, &s.manifest);
        for code in [wire::response::APPROVED, wire::response::DECLINED_FUNDS, wire::response::UNLOGGED] {
            assert!(responses.contains(&code), "{name}: {}", wire::response::name(code));
        }
        for state in [wire::state::OPEN, wire::state::CLEARED, wire::state::DECLINED] {
            assert!(states.contains(&state), "{name}: {}", wire::state::name(state));
        }
        assert!(cut_statements(&export, &s.manifest) >= 1, "{name} has no statement");
    }
}

// @spec NC-GYM-CARD-PROOF-261, NC-GYM-CARD-PROOF-262, NC-GYM-CARD-PROOF-263, NC-GYM-CARD-PROOF-264
#[test]
fn hostile_and_hostile_short_reach_the_coverage_floor_of_a_mutated_stream() {
    for name in ["hostile", "hostile-short"] {
        let s = stream("hostile-floor", name);
        let result = run(&s, false);
        let reasons: BTreeSet<u16> = result.dlq.chunks_exact(128).map(|r| record::from_bytes(r.try_into().unwrap()).dlq_reason).collect();
        for reason in 1..=11 {
            assert!(reasons.contains(&reason), "{name} has no dead letter of reason {reason}: {reasons:?}");
        }
        let export = Image::from_bytes(&result.export).unwrap();
        let (responses, _, flags) = approvals(&export, &s.manifest);
        use wire::response::{APPROVED, DECLINED_FUNDS, DECLINED_NOT_OPEN, DECLINED_NO_ROUTE, UNLOGGED};
        for code in [APPROVED, DECLINED_FUNDS, DECLINED_NOT_OPEN, DECLINED_NO_ROUTE, UNLOGGED] {
            assert!(responses.contains(&code), "{name}: {}", wire::response::name(code));
        }
        assert_ne!(flags & wire::flags::NO_APPROVAL, 0, "{name}");
        assert_ne!(flags & wire::flags::OVER_CLEARED, 0, "{name}");
        assert!(WorldSlot(export.slot(0)).recon_breaks() > 0, "{name}");
    }
}

// ---- Goldens ------------------------------------------------------------------------------------

const GOLDEN_FILES: [&str; 5] = ["ingress.sha256", "egress.sha256", "dlq.sha256", "export.sha256", "digest"];

/// The five files as text.
fn golden_text(dir: &Path) -> Vec<String> {
    GOLDEN_FILES.iter().map(|f| std::fs::read_to_string(dir.join(f)).unwrap_or_else(|e| panic!("{}: {e}", dir.join(f).display()))).collect()
}

// @spec NC-GYM-CARD-PROOF-265
#[test]
fn a_golden_is_five_files_of_one_lowercase_hexadecimal_value_and_a_line_feed() {
    let dir = scratch("golden-format").join("made");
    let golden = Golden { ingress: [0xAB; 32], egress: [0x01; 32], dlq: [0xF0; 32], export: [0; 32], digest: [0xFF; 32] };
    golden.write_golden_files(&dir).unwrap();
    assert_eq!(entries(&dir), GOLDEN_FILES.iter().map(|f| f.to_string()).collect());
    let expected: Vec<String> = ["ab", "01", "f0", "00", "ff"].iter().map(|b| b.repeat(32) + "\n").collect();
    assert_eq!(golden_text(&dir), expected);
    assert_eq!(Golden::read_from(&dir).unwrap(), golden);
    for wrong in ["AB".repeat(32) + "\n", "ab".repeat(32), "ab".repeat(31) + "\n", "ab".repeat(32) + "\n\n", "zz".repeat(32) + "\n"] {
        std::fs::write(dir.join("digest"), &wrong).unwrap();
        assert_eq!(Golden::read_from(&dir).unwrap_err().exit, 65, "{wrong:?}");
    }
    std::fs::remove_file(dir.join("digest")).unwrap();
    assert_eq!(Golden::read_from(&dir).unwrap_err().exit, 66);
}

// @spec NC-GYM-CARD-PROOF-265
#[test]
fn the_goldens_are_kept_in_the_fixtures_directory_of_the_package() {
    for name in ["golden", "hostile"] {
        assert_eq!(Golden::dir(name), committed(name));
    }
}

// @spec NC-GYM-CARD-PROOF-265, NC-GYM-CARD-PROOF-637
#[test]
fn the_goldens_of_golden_and_hostile_are_committed() {
    for (name, texts) in [("golden", &["stdout.txt", "statements.txt", "check.txt", "compare.txt", "texts-from.txt"][..]), ("hostile", &[])] {
        assert_eq!(entries(&committed(name)), GOLDEN_FILES.iter().chain(texts).map(|f| f.to_string()).collect(), "{name}");
        Golden::read(name).unwrap();
    }
    assert_ne!(Golden::read("golden").unwrap(), Golden::read("hostile").unwrap());
}

// @spec NC-GYM-CARD-PROOF-266
#[test]
fn a_changed_ingress_is_reported_alone_and_the_outputs_are_not_looked_at() {
    let golden = outputs(1);
    let failures = golden_failures(&golden, &[9; 32], || panic!("the outputs were asked for")).unwrap();
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].contains("ingress"), "{failures:?}");
    for output in ["egress", "dlq", "export", "digest"] {
        assert!(!failures[0].contains(output), "{failures:?}");
    }
    assert_eq!(golden_failures(&golden, &golden.ingress, || Ok(golden)).unwrap(), Vec::<String>::new());
    let failures = golden_failures(&golden, &golden.ingress, || Ok(Golden { dlq: [9; 32], ..golden })).unwrap();
    assert!(failures.len() == 1 && failures[0].contains("dlq"), "{failures:?}");
}

// The golden test.
// @spec NC-GYM-CARD-PROOF-168, NC-GYM-CARD-PROOF-266
#[test]
fn golden_and_hostile_give_the_committed_goldens() {
    for name in ["golden", "hostile"] {
        let s = stream("goldens", name);
        let failures = golden_failures(&Golden::read(name).unwrap(), &s.ingress_sha256, || {
            let r = run(&s, false);
            Ok(Golden::of(s.ingress_sha256, &r.egress, &r.dlq, &r.export))
        })
        .unwrap();
        assert_eq!(failures, Vec::<String>::new(), "{name}");
    }
}

fn candidate(name: &'static str, found: Golden) -> Candidate {
    Candidate { name, cells: vec![("p=3".to_owned(), found), ("p=2,1".to_owned(), found), ("p=1,1,1".to_owned(), found)], disagreement: None }
}

/// A fixtures directory that holds older goldens, which no candidate below equals.
fn old_goldens(test: &str) -> PathBuf {
    let dir = scratch(test);
    for name in ["golden", "hostile"] {
        std::fs::create_dir_all(dir.join(name)).unwrap();
        for file in GOLDEN_FILES {
            std::fs::write(dir.join(name).join(file), "77".repeat(32) + "\n").unwrap();
        }
    }
    dir
}

// @spec NC-GYM-CARD-PROOF-267, NC-GYM-CARD-PROOF-481
#[test]
fn goldens_are_written_when_all_cells_and_the_oracle_agree_however_the_old_ones_differ() {
    let dir = old_goldens("write");
    let end = write_agreed(&dir, &[candidate("golden", outputs(1)), candidate("hostile", outputs(20))], &mut Vec::new()).unwrap();
    assert_eq!((end.failed, end.unavailable), (vec![], vec![]));
    assert_eq!(Golden::read_from(&dir.join("golden")).unwrap(), outputs(1));
    assert_eq!(Golden::read_from(&dir.join("hostile")).unwrap(), outputs(20));
}

// @spec NC-GYM-CARD-PROOF-267, NC-GYM-CARD-PROOF-480
#[test]
fn one_cell_or_the_oracle_in_disagreement_over_one_stream_leaves_every_golden_as_it_was() {
    let mut oracle = candidate("hostile", outputs(20));
    oracle.disagreement = Some("epoch 4, slot 17".to_owned());
    let mut empty = candidate("hostile", outputs(20));
    empty.cells.clear();
    let mut cases = vec![("oracle", oracle, "epoch 4, slot 17"), ("none", empty, "hostile")];
    let changes: [(&str, fn(&mut Golden)); 5] = [
        ("ingress", |g| g.ingress[0] ^= 1),
        ("egress", |g| g.egress[0] ^= 1),
        ("dlq", |g| g.dlq[0] ^= 1),
        ("export", |g| g.export[0] ^= 1),
        ("digest", |g| g.digest[0] ^= 1),
    ];
    for (output, change) in changes {
        let mut other_cell = candidate("hostile", outputs(20));
        change(&mut other_cell.cells[2].1);
        cases.push((output, other_cell, "p=1,1,1"));
    }
    for (case, second, said) in cases {
        let dir = old_goldens(&format!("refuse-{case}"));
        let before = [golden_text(&dir.join("golden")), golden_text(&dir.join("hostile"))];
        let end = write_agreed(&dir, &[candidate("golden", outputs(1)), second], &mut Vec::new()).unwrap();
        assert!(end.failed.iter().any(|f| f.contains("hostile") && f.contains(said)), "a failed check means exit 1; {case}: {:?}", end.failed);
        assert_eq!([golden_text(&dir.join("golden")), golden_text(&dir.join("hostile"))], before, "{case}");
        assert_eq!(entries(&dir), BTreeSet::from(["golden".to_owned(), "hostile".to_owned()]), "{case}");
    }
}

// @spec NC-GYM-CARD-PROOF-480, NC-GYM-CARD-PROOF-814
#[test]
fn goldens_that_cannot_all_be_written_leave_every_old_one_and_the_command_exits_1() {
    for in_the_way in ["golden/ingress.sha256", "hostile/dlq.sha256", "hostile/digest"] {
        let dir = old_goldens("write-fails");
        // Nothing can be written under the name of a directory.
        std::fs::remove_file(dir.join(in_the_way)).unwrap();
        std::fs::create_dir(dir.join(in_the_way)).unwrap();
        let listed = || ["golden", "hostile"].map(|n| entries(&dir.join(n)));
        let before = listed();
        let end = write_agreed(&dir, &[candidate("golden", outputs(1)), candidate("hostile", outputs(20))], &mut Vec::new()).unwrap();
        assert!(end.failed.len() == 1 && end.failed[0].contains(in_the_way), "a failed check means exit 1: {:?}", end.failed);
        assert_eq!(listed(), before, "{in_the_way}");
        for file in ["golden", "hostile"].iter().flat_map(|n| GOLDEN_FILES.map(|f| format!("{n}/{f}"))).filter(|f| f != in_the_way) {
            assert_eq!(std::fs::read_to_string(dir.join(&file)).unwrap(), "77".repeat(32) + "\n", "{file}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-480, NC-GYM-CARD-PROOF-815
#[test]
fn a_cell_or_an_oracle_that_ends_with_an_error_leaves_every_golden_and_the_command_exits_1() {
    let dir = old_goldens("write-error");
    let before = [golden_text(&dir.join("golden")), golden_text(&dir.join("hostile"))];
    let found = vec![("golden", Ok(candidate("golden", outputs(1)))), ("hostile", Err(ProofError::new(70, "the oracle gave up")))];
    let end = matrix::write_if_all_ended(&dir, found, &mut Vec::new()).unwrap();
    assert!(end.failed.len() == 1 && end.failed[0].contains("hostile") && end.failed[0].contains("the oracle gave up"), "{:?}", end.failed);
    assert_eq!([golden_text(&dir.join("golden")), golden_text(&dir.join("hostile"))], before);
    let end = matrix::write_if_all_ended(&dir, vec![("golden", Ok(candidate("golden", outputs(1))))], &mut Vec::new()).unwrap();
    assert_eq!((end.failed, Golden::read_from(&dir.join("golden")).unwrap()), (vec![], outputs(1)));
}

/// The real model, with one bit of one slot changed from the given push on.
struct Liar {
    model: nc_gym_card_oracle::Model,
    pushed: usize,
    lies_from: usize,
}

impl PaymentModel for Liar {
    fn push(&mut self, record: &[u8; 128]) -> nc_gym_card_oracle::Outcome {
        self.pushed += 1;
        self.model.push(record)
    }
    fn slot_count(&self) -> u64 {
        self.model.slot_count()
    }
    fn slots(&self) -> Vec<u8> {
        let mut slots = self.model.slots();
        if self.pushed >= self.lies_from {
            slots[64] ^= 1;
        }
        slots
    }
}

// @spec NC-GYM-CARD-PROOF-267
#[test]
fn a_new_golden_has_every_cell_of_its_scale_and_the_verdict_of_the_oracle_at_every_barrier() {
    let s = stream("candidate", "short");
    let checkpoints: Vec<usize> = s.records.iter().enumerate().filter(|(_, r)| record::classify(r, 1) == RecordClass::Checkpoint).map(|(i, _)| i).collect();
    // An honest model; one that lies at the last barrier only; one that lies from the first on.
    for (lies_from, agrees) in [(usize::MAX, true), (checkpoints[checkpoints.len() - 1] + 1, false), (0, false)] {
        let mut model = Liar { model: predict::model(&s.manifest).unwrap(), pushed: 0, lies_from };
        let found = matrix::candidate("golden", &s, Scale::Fast, &mut model).unwrap();
        assert_eq!(found.cells.len(), cells(Scale::Fast, 1).len());
        assert_eq!(found.disagreement.is_none(), agrees, "{:?}", found.disagreement);
    }
}

// No list of commands can show this for all of them; the suite that knows the goldens is the likeliest offender.
// @spec NC-GYM-CARD-PROOF-268
#[test]
fn the_matrix_without_write_golden_leaves_the_committed_goldens_alone() {
    let read = || ["golden", "hostile"].map(|n| golden_text(&committed(n)));
    let before = read();
    let context = context("goldens-untouched", Scale::Fast);
    let out = std::process::Command::new(&context.binary).args(["attack", "matrix", "--scale", "fast"]).current_dir(&context.scratch).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(read(), before);
}

/// The committed goldens in a directory of the test, without one file of `hostile`.
fn goldens_without(test: &str, missing: &str) -> PathBuf {
    let dir = scratch(test);
    for name in ["golden", "hostile"] {
        std::fs::create_dir_all(dir.join(name)).unwrap();
        for file in GOLDEN_FILES.iter().filter(|f| (name, **f) != ("hostile", missing)) {
            std::fs::copy(committed(name).join(file), dir.join(name).join(file)).unwrap();
        }
    }
    dir
}

// @spec NC-GYM-CARD-PROOF-860
#[test]
fn a_missing_golden_fails_every_case_of_its_stream_and_no_other() {
    let report = matrix::matrix_against(&goldens_without("no-digest", "digest"), &context("no-digest-suite", Scale::Fast)).unwrap();
    let per_stream = (cells(Scale::Fast, 1).len() + process_partitions(1).len()) as u64;
    assert_eq!((report.cases_passed, report.cases_failed), (3 * per_stream + OF_LIMITS, per_stream), "{}", report.render());
    assert!(!report.passed());
    let named = report.failures.iter().filter(|f| f.starts_with("hostile:") && f.contains("hostile/digest")).count();
    assert_eq!(named as u64, per_stream, "{}", report.render());
}

/// The cells and the processes of `limits` at `fast`, whose chain has an operator more.
const OF_LIMITS: u64 = 25 + 3;

// @spec NC-GYM-CARD-PROOF-860
#[test]
fn whichever_file_of_a_golden_is_missing_a_case_of_its_stream_fails_and_names_it() {
    for file in GOLDEN_FILES {
        let context = one_case("one-missing-suite", "hostile:3/b-/r-/v0");
        let report = matrix::matrix_against(&goldens_without("one-missing", file), &context).unwrap();
        assert_eq!((report.cases_passed, report.cases_failed, report.passed()), (0, 1, false), "{file}: {}", report.render());
        assert!(report.failures[0].contains(&format!("hostile/{file}")), "{}", report.render());
    }
}

// The goldens are written by one function, which only `write_agreed` in the matrix calls.
// @spec NC-GYM-CARD-PROOF-268
#[test]
fn no_source_file_but_the_matrix_uses_the_function_that_writes_goldens() {
    let sources = nc_gym_card::proof::scan::read_sources(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let naming = |name: &str| -> Vec<&str> { sources.iter().filter(|f| f.path.starts_with("src/") && f.text.contains(name)).map(|f| f.path.as_str()).collect() };
    assert_eq!(naming("write_golden_files"), ["src/proof/fixtures.rs", "src/proof/matrix.rs"]);
    assert_eq!(naming("write_agreed"), ["src/proof/matrix.rs"]);
}

// ---- Determinism --------------------------------------------------------------------------------

fn files_of(ingress: &[u8], manifest: &[u8]) -> StreamFiles {
    StreamFiles { ingress: ingress.to_vec(), manifest: manifest.to_vec() }
}

// @spec NC-GYM-CARD-PROOF-237
#[test]
fn two_generations_that_differ_in_one_byte_of_either_file_are_told_apart() {
    let first = files_of(b"stream", b"manifest");
    assert_eq!(same_stream(&first, &first.clone()), Ok(()));
    assert!(same_stream(&first, &files_of(b"strEam", b"manifest")).unwrap_err().contains(files::INGRESS));
    assert!(same_stream(&first, &files_of(b"stream", b"manifesT")).unwrap_err().contains(files::MANIFEST));
    assert!(same_stream(&first, &files_of(b"stream", b"manifest+")).is_err());
}

// @spec NC-GYM-CARD-PROOF-238
#[test]
fn two_seeds_whose_streams_are_equal_fail_even_if_their_manifests_differ() {
    let first = files_of(b"stream", b"seed = 1");
    assert_eq!(different_ingress(&first, &files_of(b"strEam", b"seed = 2")), Ok(()));
    assert!(different_ingress(&first, &files_of(b"stream", b"seed = 2")).is_err());
}

fn epoch(life: u64, epoch_id: u64) -> EpochLine {
    EpochLine { mark: Mark::Closed, life, epoch_id, ingress: epoch_id * 100, egress: epoch_id * 40, dlq: epoch_id, state_root: [epoch_id as u8; 32], header: [epoch_id as u8; 128] }
}

fn process(life: u64) -> ProcessRun {
    ProcessRun { digest: [5; 32], epochs: Epochs { lives: vec![LifeLine { life, epoch_id: 0, ingress: 0 }], applied: Vec::new(), epochs: vec![epoch(life, 1), epoch(life, 2)] } }
}

// @spec NC-GYM-CARD-PROOF-239
#[test]
fn two_processes_agree_when_only_the_life_number_differs_and_disagree_over_anything_else() {
    assert_eq!(same_run(&process(0), &process(0)), Ok(()));
    assert_eq!(same_run(&process(0), &process(3)), Ok(()));
    let changes: [(&str, fn(&mut ProcessRun)); 10] = [
        ("digest", |r| r.digest[31] ^= 1),
        ("a missing line", |r| drop(r.epochs.epochs.pop())),
        ("a further line", |r| r.epochs.epochs.push(epoch(0, 3))),
        ("the order", |r| r.epochs.epochs.swap(0, 1)),
        ("ingress", |r| r.epochs.epochs[1].ingress += 1),
        ("egress", |r| r.epochs.epochs[1].egress += 1),
        ("dlq", |r| r.epochs.epochs[1].dlq += 1),
        ("state root", |r| r.epochs.epochs[1].state_root[0] ^= 1),
        ("header", |r| r.epochs.epochs[1].header[127] ^= 1),
        ("mark", |r| r.epochs.epochs[1].mark = Mark::Restored),
    ];
    for (what, change) in changes {
        let mut other = process(0);
        change(&mut other);
        assert!(same_run(&process(0), &other).is_err(), "{what}");
        assert!(same_run(&other, &process(0)).is_err(), "{what}, the other way round");
    }
}

// @spec NC-GYM-CARD-PROOF-239
#[test]
fn two_processes_that_committed_nothing_prove_nothing() {
    let mut empty = process(0);
    empty.epochs.epochs.clear();
    assert!(same_run(&empty, &empty.clone()).is_err());
}

// @spec NC-GYM-CARD-PROOF-478
#[test]
fn two_kill_lists_agree_byte_for_byte_and_empty_ones_do_not_count() {
    assert_eq!(same_kill_list(b"life 0\nlife 1\n", b"life 0\nlife 1\n"), Ok(()));
    assert!(same_kill_list(b"life 0\nlife 1\n", b"life 0\nlife 2\n").is_err());
    assert!(same_kill_list(b"life 0\n", b"life 0\nlife 1\n").is_err());
    assert!(same_kill_list(b"", b"").is_err());
}

// @spec NC-GYM-CARD-PROOF-239, NC-GYM-CARD-PROOF-240, NC-GYM-CARD-PROOF-241, NC-GYM-CARD-PROOF-617, NC-GYM-CARD-PROOF-1092, NC-GYM-CARD-PROOF-1229, NC-GYM-CARD-PROOF-1269
#[test]
fn each_scale_of_determinism_adds_a_stream_to_the_one_before() {
    assert_eq!(determinism::streams(Scale::Fast), ["short", "hostile-short", "payments"]);
    assert_eq!(determinism::streams(Scale::Release), ["short", "hostile-short", "payments", "golden", "fees", "expiry", "limits"]);
    assert_eq!(determinism::streams(Scale::Long), ["short", "hostile-short", "payments", "golden", "fees", "expiry", "limits", "slice"]);
}

// @spec NC-GYM-CARD-PROOF-240, NC-GYM-CARD-PROOF-241
#[test]
fn every_stream_a_suite_names_is_a_fixture() {
    for scale in SCALES {
        for name in determinism::streams(scale).into_iter().chain(matrix::streams(scale)) {
            assert!(NAMES.contains(&name), "{name}");
            if payments::OF_VERSION_TWO.contains(&name) {
                payments::over_payments(name);
            } else if fees::OF_VERSION_THREE.contains(&name) {
                assert_eq!(fixture(name).expect(name).params.rules.version(), 3, "{name}");
            } else if expiry::OF_VERSION_FOUR.contains(&name) {
                assert_eq!(fixture(name).expect(name).params.rules.version(), 4, "{name}");
            } else if limits::OF_VERSION_FIVE.contains(&name) {
                assert_eq!(fixture(name).expect(name).params.rules.version(), 5, "{name}");
            } else {
                named(name);
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-237, NC-GYM-CARD-PROOF-238
#[test]
fn the_generator_repeats_itself_for_one_seed_and_not_for_two() {
    let generated = |test: &str, params: &WorldParams| {
        let dir = scratch(test);
        nc_gym_card::world::generate(params, &dir).unwrap();
        files_of(&std::fs::read(dir.join(files::INGRESS)).unwrap(), &std::fs::read(dir.join(files::MANIFEST)).unwrap())
    };
    let params = fixture("short").unwrap().params;
    let first = generated("seed-first", &params);
    assert_eq!(same_stream(&first, &generated("seed-again", &params)), Ok(()));
    let other = WorldParams { seed: params.seed ^ 1, ..params };
    assert_eq!(different_ingress(&first, &generated("seed-other", &other)), Ok(()));
}

/// The two run directories `<prefix>-<name>-1` and `-2` that a case of `determinism` left hold the stream of the fixture `name`,
/// made here once more. Two runs of any other stream would agree as well.
fn assert_both_ran(suite: &SuiteContext, prefix: &str, name: &str) {
    let own = scratch(&format!("own-{}-{prefix}-{name}", suite.scale.name()));
    make(&fixture(name).unwrap(), &own).unwrap();
    for n in 1..=2 {
        let ran = suite.scratch.join(format!("{prefix}-{name}-{n}"));
        for file in [files::INGRESS, files::MANIFEST] {
            assert!(std::fs::read(ran.join(file)).unwrap() == std::fs::read(own.join(file)).unwrap(), "{}: {file} is not that of {name}", ran.display());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-237, NC-GYM-CARD-PROOF-238, NC-GYM-CARD-PROOF-239, NC-GYM-CARD-PROOF-478, NC-GYM-CARD-RULES-INV-025, NC-GYM-CARD-PROOF-861
// @spec NC-GYM-CARD-PROOF-617
#[test]
fn determinism_passes_at_the_fast_scale() {
    let context = context("determinism", Scale::Fast);
    let report = determinism::determinism(&context).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_clean(&report, "stream-repeats", 1);
    assert_clean(&report, "seeds-differ", 1);
    assert_clean(&report, "runs-agree", 4);
    assert_clean(&report, "kill-lists-agree", 1);
    for name in determinism::streams(Scale::Fast) {
        assert_both_ran(&context, "runs", name);
    }
    for prefix in ["staged-runs", "kills"] {
        assert_both_ran(&context, prefix, "hostile-short");
    }
}

/// `card-year` with another digest in every process whose pipeline has three stages.
fn unsteady_in_three_stages(dir: &Path) -> PathBuf {
    card_year_and_then(dir, r#"case "$*" in *'--partition 1,1,1'*) printf 'digest %064x\n' $$ ;; *) printf '%s\n' "$out" ;; esac"#)
}

/// A program that runs `card-year` with its own arguments, `run --dir DIR` and more, and when that has passed a line of shell
/// with what it printed in `$out`.
fn card_year_and_then(dir: &Path, line: &str) -> PathBuf {
    let script = format!("#!/bin/sh\nout=$('{}' \"$@\") || exit\n{line}\n", env!("CARGO_BIN_EXE_card-year"));
    // Written by a process of its own, so that no other test's child holds it open for writing when it is started.
    let path = dir.join("unsteady");
    let written = std::process::Command::new("sh").args(["-c", "printf %s \"$1\" > \"$0\" && chmod +x \"$0\""]).arg(&path).arg(script).status().unwrap();
    assert!(written.success());
    path
}

// @spec NC-GYM-CARD-PROOF-861
#[test]
fn a_run_of_three_stages_that_differs_from_process_to_process_fails_its_own_case_and_no_other() {
    let mut context = context("determinism-stages", Scale::Fast);
    context.binary = unsteady_in_three_stages(&context.scratch);
    let report = determinism::determinism(&context).unwrap();
    assert_eq!((report.cases_passed, report.cases_failed), (6, 1), "{}", report.render());
    let [failure] = &failures_of(&report, "runs-agree:hostile-short:1,1,1")[..] else { panic!("{}", report.render()) };
    assert!(failure.contains("the digests differ"), "{failure}");
}

// ---- One case -----------------------------------------------------------------------------------

/// `context` with `--case id`.
fn one_case(name: &str, id: &str) -> SuiteContext {
    SuiteContext { case: Some(id.to_owned()), ..context(name, Scale::Fast) }
}

/// One case ran, passed and is judged without floors.
fn assert_one_case(report: &SuiteReport, assertion: &str) {
    assert!(report.passed(), "{}", report.render());
    assert!(report.single_case);
    assert_eq!((report.cases_passed, report.cases_failed), (1, 0), "{}", report.render());
    assert_clean(report, assertion, 1);
}

// @spec NC-GYM-CARD-PROOF-524
#[test]
fn the_matrix_runs_the_one_case_named_and_refuses_an_id_that_names_none() {
    for (id, assertion) in [("dense:2,1/b1/r1/v1", "cells-equal"), ("dense:process/2,1", "processes-equal")] {
        let report = matrix::matrix(&one_case("one-cell", id)).unwrap();
        assert_one_case(&report, assertion);
        let made: BTreeSet<&str> = report.assertions.keys().map(String::as_str).collect();
        assert_eq!(made, BTreeSet::from([assertion, "epochs-equal", "topology-witnessed"]), "{id}");
    }
    // The second names a cell of the larger scales only.
    for id in ["dense", "dense:3/b7/r1024/v0", "short:2,1/b1/r1/v1", ""] {
        assert_eq!(matrix::matrix(&one_case("no-cell", id)).unwrap_err().exit, 64, "{id:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-524
#[test]
fn determinism_runs_the_one_case_named_and_refuses_an_id_that_names_none() {
    for (id, assertion) in [("seeds-differ", "seeds-differ"), ("runs-agree:short", "runs-agree"), ("runs-agree:hostile-short:1,1,1", "runs-agree")] {
        let report = determinism::determinism(&one_case("one-determinism", id)).unwrap();
        assert_one_case(&report, assertion);
        assert_eq!(report.assertions.len(), 1, "{id}");
    }
    for id in ["runs-agree", "runs-agree:golden", "runs-agree:short:1,1,1", "seeds", ""] {
        assert_eq!(determinism::determinism(&one_case("no-determinism", id)).unwrap_err().exit, 64, "{id:?}");
    }
}

// ---- A case that ends with an error -------------------------------------------------------------

/// The failures that name this case.
fn failures_of<'a>(report: &'a SuiteReport, id: &str) -> Vec<&'a String> {
    report.failures.iter().filter(|f| f.starts_with(&format!("{id}: "))).collect()
}

// A file where the case wants a directory of its own stops that case and no other.
// @spec NC-GYM-CARD-PROOF-415, NC-GYM-CARD-PROOF-416, NC-GYM-CARD-PROOF-741
#[test]
fn a_case_of_determinism_that_ends_with_an_error_fails_and_the_others_run() {
    let context = context("determinism-error", Scale::Fast);
    std::fs::write(context.scratch.join("repeat-1"), b"in the way").unwrap();
    let report = determinism::determinism(&context).unwrap();
    assert_eq!((report.cases_passed, report.cases_failed), (6, 1), "{}", report.render());
    assert!(!report.passed());
    let [failure] = &failures_of(&report, "stream-repeats")[..] else { panic!("{}", report.render()) };
    assert_eq!(report.failures.len(), 1);
    for part in ["exit 74", "repeat-1", "card-year attack determinism --scale fast --case stream-repeats"] {
        assert!(failure.contains(part), "{failure}");
    }
}

// The preparation of a stream belongs to its cases: when it ends with an error, each of them fails with it, and the
// cases of the other streams are still tried.
// @spec NC-GYM-CARD-PROOF-415, NC-GYM-CARD-PROOF-416, NC-GYM-CARD-PROOF-741
#[test]
fn a_stream_of_the_matrix_that_ends_with_an_error_fails_its_cases_and_the_others_are_tried() {
    // Neither the first stream of the scale nor the last.
    let context = context("matrix-error", Scale::Fast);
    std::fs::write(context.scratch.join("matrix-hostile"), b"in the way").unwrap();
    let report = matrix::matrix(&context).unwrap();
    let per_stream = cells(Scale::Fast, 1).len() + process_partitions(1).len();
    assert_eq!(report.cases_passed + report.cases_failed, 4 * per_stream as u64 + OF_LIMITS, "{}", report.render());
    assert!(!report.passed());
    let names = cells(Scale::Fast, 1).iter().map(Cell::name).chain(["3", "2,1", "1,1,1"].map(|p| format!("process/{p}"))).collect::<Vec<_>>();
    for name in &names {
        let id = format!("hostile:{name}");
        let [failure] = &failures_of(&report, &id)[..] else { panic!("{id}: {}", report.render()) };
        for part in ["exit 74", "matrix-hostile", &format!("card-year attack matrix --scale fast --case {id}")] {
            assert!(failure.contains(part), "{failure}");
        }
        assert!(failures_of(&report, &format!("dense:{name}")).is_empty());
    }
}

// ---- The texts of versions 1 and 2 -----------------------------------------------------------------

/// The four commands over a fresh run of `fixture` print its committed texts, that of `check` followed by `judged`.
fn prints_the_committed_texts(fixture: &str, judged: &str) {
    let dir = scratch(&format!("{fixture}-texts")).join("run");
    let dir = dir.to_str().unwrap();
    let commands: [(&str, &[&str]); 4] = [
        ("stdout.txt", &["run", "--fixture", fixture, "--dir", dir]),
        ("statements.txt", &["report", "statements", dir]),
        ("check.txt", &["check", dir]),
        ("compare.txt", &["compare", "--epochs", "all", dir]),
    ];
    for (file, args) in commands {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_card-year")).args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        let mut wanted = std::fs::read(committed(fixture).join(file)).unwrap();
        assert!(!wanted.is_empty(), "{file} is empty");
        if file == "check.txt" {
            wanted.extend(judged.as_bytes());
        }
        // As text where a difference shows; the bytes decide.
        assert_eq!(String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&wanted), "{fixture}: {file}");
        assert_eq!(output.stdout, wanted, "{fixture}: {file}");
    }
    let revision = std::fs::read_to_string(committed(fixture).join("texts-from.txt")).unwrap();
    assert!(revision.strip_suffix('\n').is_some_and(|r| r.len() == 40 && r.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))), "{revision:?}");
}

/// The golden test of the four texts that a program which knows rules version 1 alone printed.
// @spec NC-GYM-CARD-PROOF-637, NC-GYM-CARD-PROOF-638
#[test]
fn a_run_of_golden_and_the_reports_over_it_print_the_committed_texts() {
    // The one line that the program of the committed text does not print.
    let judged = "judged     the state at epoch 32, the last that epochs.tsv records; the contents of egress.bin and dlq.bin are for compare to judge\n";
    prints_the_committed_texts("golden", judged);
}

/// The golden test of the four texts that a program which knows the rules versions 1 and 2 alone printed.
// @spec NC-GYM-CARD-PROOF-1097, NC-GYM-CARD-PROOF-638
#[test]
fn a_run_of_payments_and_the_reports_over_it_print_the_committed_texts() {
    prints_the_committed_texts("payments", "");
}
