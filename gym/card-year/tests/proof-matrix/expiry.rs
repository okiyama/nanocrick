// lane: proof-compare
//! The fixtures of rules version 4 and their floor: `expiry`, whose expired holds are the world leaf's to prove, and the
//! two mutated ones, in which a clearing comes after the end of its hold (`proof-design.md` §3).

use super::*;
use nc_gym_card::proof::image::export_bytes;
use nc_gym_card::proof::rundir;
use nc_gym_card::wire::{flags, state};

pub(super) const OF_VERSION_FOUR: [&str; 3] = ["expiry", "hostile-expiry", "hostile-expiry-clearing_after_expiry"];

/// A fixture of rules version 4 by its name.
fn four(name: &str) -> Fixture {
    let f = fixture(name).unwrap_or_else(|| panic!("{name} is no name of the program"));
    assert_eq!((f.name.as_str(), f.params.rules.version()), (name, 4));
    assert!(NAMES.contains(&name), "{name}");
    f
}

/// SHA-256 of `ingress.bin`, as the world leaf holds it for its set and for the same request (`tests/world-gen/expiry.rs`,
/// `tests/world-mutate.rs`).
const EXPIRY: &str = "c7bbd2d91f97245376b2799404496aa1afbaa3d3458c4454ce4ae0d5216c7697";
const HOSTILE_EXPIRY: &str = "b4f4161514d74eab569c204356ef72eb973f0961517b74c3896f25d0a1ca5200";

// @spec NC-GYM-CARD-PROOF-1216
#[test]
fn expiry_is_the_set_of_the_world_leaf_with_nothing_changed() {
    let f = four("expiry");
    assert_eq!((f.params, f.mutations), (WorldParams::expiry(), None));
    assert_eq!(hex(stream("of-four", "expiry").ingress_sha256), EXPIRY);
}

// @spec NC-GYM-CARD-PROOF-1217
#[test]
fn hostile_expiry_applies_every_kind_of_version_four_once_in_one_request_under_seed_one() {
    let f = four("hostile-expiry");
    let request = f.mutations.expect("a mutated stream");
    let kinds: BTreeSet<(String, u32)> = request.kinds.iter().cloned().collect();
    let every: BTreeSet<(String, u32)> = mutation_kinds(4).iter().map(|k| (k.to_string(), 1)).collect();
    assert_eq!((request.kinds.len(), every.len()), (46, 46));
    assert_eq!((f.params, request.seed, kinds), (WorldParams::expiry(), 1, every));
    assert_eq!(hex(stream("of-four", "hostile-expiry").ingress_sha256), HOSTILE_EXPIRY);
}

// @spec NC-GYM-CARD-PROOF-1218
#[test]
fn the_kind_that_only_version_four_has_gets_a_fixture_with_three_applications_over_expiry_under_seed_one() {
    let alone: Vec<&str> = mutation_kinds(4).iter().copied().filter(|k| !mutation_kinds(3).contains(k)).collect();
    assert_eq!(alone, ["clearing_after_expiry"]);
    let f = four("hostile-expiry-clearing_after_expiry");
    let request = f.mutations.expect("a mutated stream");
    assert_eq!((f.params, request.seed, request.kinds), (WorldParams::expiry(), 1, vec![("clearing_after_expiry".to_owned(), 3)]));
}

// @spec NC-GYM-CARD-PROOF-1216, NC-GYM-CARD-PROOF-1217, NC-GYM-CARD-PROOF-1218
#[test]
fn no_other_name_is_a_fixture_over_the_set_expiry() {
    for name in ["Expiry", "expiry-", "hostile-expiry-", "hostile-expiry-payment_flood", "hostile-fees-clearing_after_expiry", "hostile-clearing_after_expiry"] {
        assert_eq!(fixture(name), None, "{name:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-639
#[test]
fn no_fixture_of_rules_version_four_has_goldens_or_texts() {
    for name in OF_VERSION_FOUR {
        four(name);
        assert!(!committed(name).exists(), "{name}");
        assert_eq!(expectation(name), Expectation::SeparateRun, "{name}");
    }
}

// ---- The floor ----------------------------------------------------------------------------------

/// The approvals at the last barrier of a run of the fixture that are `EXPIRED`, have a `posted` other than 0 and carry
/// `AFTER_END`, by their number among the approvals.
fn cleared_after_the_end(name: &str) -> Vec<usize> {
    let s = stream("floor-of-four", name);
    let run = run(&s, false);
    let export = Image::from_bytes(&run.export).unwrap();
    let approvals = slots(&export, &s.manifest, SlotKind::Approval);
    let late = |slot: &[u8; 64]| {
        let a = ApprovalSlot(slot);
        a.state() == state::EXPIRED && a.posted() != 0 && a.flags() & flags::AFTER_END != 0
    };
    let expired = approvals.iter().filter(|slot| ApprovalSlot(*slot).state() == state::EXPIRED).count();
    let found: Vec<usize> = approvals.iter().enumerate().filter(|(_, slot)| late(slot)).map(|(at, _)| at).collect();
    println!("{name}: {expired} approvals expired, cleared after the end: {found:?}");
    assert!(expired > 0, "{name}");
    found
}

// @spec NC-GYM-CARD-PROOF-1219
#[test]
fn hostile_expiry_has_an_expired_approval_that_was_cleared_after_its_end_and_expiry_has_none() {
    assert!(!cleared_after_the_end("hostile-expiry").is_empty(), "the parameters of hostile-expiry change, never the floor");
    assert_eq!(cleared_after_the_end("expiry"), [], "expiry is well formed");
}

// @spec NC-GYM-CARD-PROOF-1220
#[test]
fn the_fixture_of_the_clearings_after_an_expiry_has_an_expired_approval_that_was_cleared_after_its_end() {
    assert!(!cleared_after_the_end("hostile-expiry-clearing_after_expiry").is_empty(), "the parameters of the fixture change, never the floor");
}

/// The digest hashes the dead letters too, which `expiry` has none of.
// @spec NC-GYM-CARD-PROOF-585
#[test]
fn a_run_of_hostile_expiry_prints_the_digest_of_its_three_files_the_dead_letters_among_them() {
    let dir = scratch("digest-of-four").join("run");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_card-year")).args(["run", "--fixture", "hostile-expiry", "--dir"]).arg(&dir).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let mut bytes = b"nanocrick card-year digest 1\n".to_vec();
    for file in ["egress.bin", "dlq.bin", "export.bin"] {
        let content = std::fs::read(dir.join(file)).unwrap();
        assert!(!content.is_empty(), "{file}");
        bytes.extend((content.len() as u64).to_le_bytes());
        bytes.extend(content);
    }
    let stdout = String::from_utf8(output.stdout).unwrap();
    let printed = stdout.lines().rev().find_map(|line| line.strip_prefix("digest")).map(str::trim);
    assert_eq!(printed, Some(hex(digest::sha256(&bytes)).as_str()));
}

/// A change to the generator, a mutation, the pipeline or the output forms at version 4 shows here, also where the oracle
/// changes with it. Of the three, `hostile-expiry` alone has dead letters.
// @spec NC-GYM-CARD-PROOF-678
#[test]
fn the_runs_of_the_three_fixtures_of_version_four_print_the_digests_held_here() {
    let held = [
        ("expiry", "1ee4b27c60f50b1c0811bed04e5e153e68eca1b9886ed23a32be16599219aa6f"),
        ("hostile-expiry", "a83e48a471598377e3c40d68a0b2abbcee05a77274aa7d0c09f254ce0dafd774"),
        ("hostile-expiry-clearing_after_expiry", "4f4c0a5d87d378e924f5cdc5b5b8d775b4f9375eb6184a0c595feb5657adc8a4"),
    ];
    let printed = held.map(|(name, _)| {
        let dir = scratch(&format!("held-{name}")).join("run");
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_card-year")).args(["run", "--fixture", name, "--dir"]).arg(&dir).output().unwrap();
        assert!(output.status.success(), "{name}: {}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8(output.stdout).unwrap();
        (name, stdout.lines().rev().find_map(|line| line.strip_prefix("digest")).expect("a digest").trim().to_owned())
    });
    assert_eq!(printed, held.map(|(name, digest)| (name, digest.to_owned())));
}

/// Beside the pins of the two larger fixtures.
// @spec NC-GYM-CARD-PROOF-679
#[test]
fn the_fixture_of_the_clearings_after_an_expiry_has_the_hash_held_here() {
    let ingress = stream("pin-of-four", "hostile-expiry-clearing_after_expiry").ingress_sha256;
    assert_eq!(hex(ingress), "3f637b08f4509ad0c87ef3c3b0ccfa635f6736a4b0c1e79c54cbfb57d6961f06");
}

// ---- The suites `matrix` and `determinism` over `expiry` ----------------------------------------

/// At the scale `release`: a cell and a process of `matrix` over `expiry`, and the two processes of `determinism`. That these
/// ran `expiry` and no other stream shows in their directories: the stream is that of the fixture, and each of the two
/// processes left the digest held above and 71 epochs of its own.
// @spec NC-GYM-CARD-PROOF-1228, NC-GYM-CARD-PROOF-1229
#[test]
fn a_cell_and_a_process_and_two_processes_over_expiry_pass_at_the_scale_release() {
    let release = |id: &str| SuiteContext { case: Some(id.to_owned()), ..context(&format!("four-{}", id.replace([':', '/', ','], "-")), Scale::Release) };
    for id in ["expiry:1,1,1/b7/r2/v1", "expiry:process/2,1"] {
        let report = matrix::matrix(&release(id)).unwrap();
        assert!(report.passed() && report.cases_passed == 1, "{}", report.render());
    }
    let context = release("runs-agree:expiry");
    let report = determinism::determinism(&context).unwrap();
    assert!(report.passed() && report.cases_passed == 1, "{}", report.render());
    assert_both_ran(&context, "runs", "expiry");
    for n in 1..=2 {
        let dir = context.scratch.join(format!("runs-expiry-{n}"));
        let text = std::fs::read_to_string(dir.join(rundir::DIGEST)).unwrap();
        assert!(text.contains("1ee4b27c60f50b1c0811bed04e5e153e68eca1b9886ed23a32be16599219aa6f"), "{text}");
        assert_eq!(Epochs::read(&dir).unwrap().epochs.len(), 71);
    }
    // Neither is part of the scale `fast`.
    assert!(matrix::matrix(&SuiteContext { scale: Scale::Fast, ..release("expiry:process/3") }).is_err());
    assert!(determinism::determinism(&SuiteContext { scale: Scale::Fast, ..release("runs-agree:expiry") }).is_err());
}

// @spec NC-GYM-CARD-PROOF-1230
#[test]
fn two_runs_of_expiry_whose_exports_differ_in_the_second_of_one_expiry_do_not_agree() {
    let s = stream("second-of-an-expiry", "expiry");
    let run = run(&s, false);
    let export = Image::from_bytes(&run.export).unwrap();
    let outputs = |export: &[u8]| Golden::of(s.ingress_sha256, &run.egress, &run.dlq, export).digest;
    let first = ProcessRun { digest: outputs(&run.export), epochs: run.epochs.clone() };
    assert_eq!(same_run(&first, &first.clone()), Ok(()));
    // One expired approval, a second earlier and a second later.
    let constants = run_constants(&s.manifest).unwrap();
    let slot = constants.slots(SlotKind::Approval).find(|id| ApprovalSlot(export.slot(*id as u32)).state() == state::EXPIRED).expect("an expired approval") as usize;
    let at = slot * 64 + wire::field(SlotKind::Approval, "settled_s", 4).unwrap().range().start;
    for by in [-1i32, 1] {
        let mut slots = export.slots.clone();
        let second = u32::from_le_bytes(slots[at..at + 4].try_into().unwrap());
        slots[at..at + 4].copy_from_slice(&second.wrapping_add_signed(by).to_le_bytes());
        let bytes = export_bytes(&Image { slots, ..export.clone() });
        let failure = same_run(&first, &ProcessRun { digest: outputs(&bytes), epochs: run.epochs.clone() }).unwrap_err();
        assert!(failure.contains("the digests differ"), "{failure}");
        // The line of the last barrier shows it as well, whatever the digest says.
        let mut epochs = run.epochs.clone();
        epochs.epochs.last_mut().unwrap().state_root = Image::from_bytes(&bytes).unwrap().header.state_root;
        let failure = same_run(&first, &ProcessRun { epochs, ..first.clone() }).unwrap_err();
        assert!(failure.contains("epoch line 70 differs"), "{failure}");
    }
}
