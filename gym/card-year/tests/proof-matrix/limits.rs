// lane: proof-compare
//! The fixtures of rules version 5 and their floor: `limits`, whose content is the world leaf's to prove, and the mutated
//! ones, in which a limit meets what a well-formed stream leaves out (`proof-design.md` §3).

use super::*;
use nc_gym_card::proof::fixtures::hostile_limits_kinds;
use nc_gym_card::proof::image::export_bytes;
use nc_gym_card::proof::rundir;

pub(super) const OF_VERSION_FIVE: [&str; 2] = ["limits", "hostile-limits"];

/// The mutation kinds that only rules version 5 has, as the requirement lists them.
const KINDS: [&str; 7] =
    ["limit_repeated", "limit_changed", "limit_out_of_range", "limit_bad_timestamp", "limit_payload_nonzero", "limit_before_opening", "request_repeated_after_limit"];

/// A fixture of rules version 5 by its name.
fn five(name: &str) -> Fixture {
    let f = fixture(name).unwrap_or_else(|| panic!("{name} is no name of the program"));
    assert_eq!((f.name.as_str(), f.params.rules.version()), (name, 5));
    f
}

/// SHA-256 of `ingress.bin` of `hostile-limits`, as the world leaf holds it for the same request (`tests/world-mutate.rs`).
const HOSTILE_LIMITS: &str = "53f633ce74669f99114aea52ff7226706abd3aa2370488a4f6db6775bfbef6ad";
/// SHA-256 over the seven ingress hashes of `hostile-limits-<kind>`, in table order of the kinds.
const HOSTILE_LIMITS_KINDS: &str = "9b63964ac84009f88e92cd723c8de497e4000d43b784cccffb1d478f8b67b35f";

// @spec NC-GYM-CARD-PROOF-1259
#[test]
fn limits_is_the_set_of_the_world_leaf_with_nothing_changed() {
    let f = five("limits");
    assert!(NAMES.contains(&"limits"));
    assert_eq!((f.params, f.mutations), (WorldParams::limits(), None));
}

// @spec NC-GYM-CARD-PROOF-1260
#[test]
fn hostile_limits_applies_every_kind_of_version_five_once_in_one_request_under_seed_one() {
    let f = five("hostile-limits");
    assert!(NAMES.contains(&"hostile-limits"));
    let request = f.mutations.expect("a mutated stream");
    let kinds: BTreeSet<(String, u32)> = request.kinds.iter().cloned().collect();
    let every: BTreeSet<(String, u32)> = mutation_kinds(5).iter().map(|k| (k.to_string(), 1)).collect();
    assert_eq!((request.kinds.len(), every.len()), (53, 53));
    assert_eq!((f.params, request.seed, kinds), (WorldParams::limits(), 1, every));
    assert_eq!(hex(stream("of-five", "hostile-limits").ingress_sha256), HOSTILE_LIMITS);
}

// @spec NC-GYM-CARD-PROOF-1261
#[test]
fn each_kind_that_only_version_five_has_gets_a_fixture_with_three_applications_over_limits_under_seed_one() {
    let alone: Vec<&str> = mutation_kinds(5).iter().copied().filter(|k| !mutation_kinds(4).contains(k)).collect();
    assert_eq!(alone, KINDS);
    assert_eq!(hostile_limits_kinds(), KINDS.map(|kind| format!("hostile-limits-{kind}")));
    for kind in KINDS {
        let f = five(&format!("hostile-limits-{kind}"));
        let request = f.mutations.expect("a mutated stream");
        assert_eq!((f.params, request.seed, request.kinds), (WorldParams::limits(), 1, vec![(kind.to_owned(), 3)]), "{kind}");
    }
}

// @spec NC-GYM-CARD-PROOF-1259, NC-GYM-CARD-PROOF-1260, NC-GYM-CARD-PROOF-1261
#[test]
fn no_other_name_is_a_fixture_over_the_set_limits() {
    for name in ["Limits", "limits-", "hostile-limits-", "hostile-limits-clearing_after_expiry", "hostile-expiry-limit_changed", "hostile-payments-limit_changed", "hostile-limit_changed"] {
        assert_eq!(fixture(name), None, "{name:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-639
#[test]
fn no_fixture_of_rules_version_five_has_goldens_or_texts() {
    for name in OF_VERSION_FIVE.map(str::to_owned).into_iter().chain(hostile_limits_kinds()) {
        five(&name);
        assert!(!committed(&name).exists(), "{name}");
        assert_eq!(expectation(&name), Expectation::SeparateRun, "{name}");
    }
}

// ---- The floor ----------------------------------------------------------------------------------

/// `NORMAL`, the status of a data record as the generator writes it.
const DATA: u8 = 1;
const ACCOUNT_OPEN: u16 = 1;
const DECIDE: u16 = 2;
const LIMIT_SET: u16 = 6;

/// The data records of a run of the fixture, and whether each one is among its dead letters: a dead letter is its record
/// with another operator index and reason, bytes 45 to 47, and they stand in the order of the stream.
fn with_their_fate(s: &Stream) -> Vec<(nanocrick::WireRecord, bool)> {
    let dlq = run(s, false).dlq;
    let bare = |bytes: &[u8]| [&bytes[..45], &bytes[48..]].concat();
    let mut letters = dlq.chunks_exact(128).map(bare).peekable();
    let fate = s.records.iter().map(|r| (*r, letters.next_if(|letter| *letter == bare(record::to_bytes(r))).is_some())).collect();
    assert_eq!(letters.next(), None, "a dead letter without its record");
    fate
}

// @spec NC-GYM-CARD-PROOF-1262
#[test]
fn hostile_limits_has_a_limit_that_is_refused_one_that_changes_nothing_and_one_before_the_opening() {
    let s = stream("floor-of-five", "hostile-limits");
    let records = with_their_fate(&s);
    let (mut refused, mut other_value, mut before_opening) = (vec![], vec![], vec![]);
    for (i, (r, dead)) in records.iter().enumerate().filter(|(_, (r, _))| r.status_flag == DATA && r.category_code == LIMIT_SET) {
        if *dead {
            refused.push(i);
            continue;
        }
        let of_the_account = |kind: u16| move |(q, dead): &&(nanocrick::WireRecord, bool)| !dead && q.status_flag == DATA && (q.category_code, q.domain_id) == (kind, r.domain_id);
        if records[..i].iter().filter(of_the_account(LIMIT_SET)).any(|(q, _)| q.primary_value != r.primary_value) {
            other_value.push(i);
        }
        if !records[..i].iter().any(|q| of_the_account(ACCOUNT_OPEN)(&q)) && records[i..].iter().any(|q| of_the_account(ACCOUNT_OPEN)(&q)) {
            before_opening.push(i);
        }
    }
    println!("hostile-limits: refused {refused:?}, another value {other_value:?}, before the opening {before_opening:?}");
    let why = "the count or the seed of hostile-limits changes, never the floor";
    assert!(!refused.is_empty() && !other_value.is_empty() && !before_opening.is_empty(), "{why}");
}

// @spec NC-GYM-CARD-PROOF-1263
#[test]
fn the_fixture_of_the_requests_repeated_after_a_limit_has_a_leg_from_before_the_limit_that_the_oracle_counts_after_it() {
    let s = stream("floor-of-five", "hostile-limits-request_repeated_after_limit");
    let mut model = predict::model(&s.manifest).unwrap();
    // Bytes 40 to 41 and 42 to 43 of an AUTH slot.
    let limit_and_count = |slots: &[u8], auth: u32| [40, 42].map(|at| u16::from_le_bytes(slots[auth as usize * 64 + at..][..2].try_into().unwrap()));
    let mut before: BTreeSet<(u32, u32)> = BTreeSet::new();
    let mut counted = vec![];
    for r in s.records.iter() {
        let leg = r.status_flag == DATA && r.category_code == DECIDE;
        let held = if leg { model.slots() } else { vec![] };
        let outcome = model.push(record::to_bytes(r));
        if !leg || outcome.dead_letter.is_some() {
            continue;
        }
        let approval = u32::from_le_bytes(r.payload[4..8].try_into().unwrap());
        let [limit, count] = limit_and_count(&held, r.domain_id);
        if limit == 0 {
            before.insert((r.domain_id, approval));
        } else if before.contains(&(r.domain_id, approval)) && limit_and_count(&model.slots(), r.domain_id)[1] == count + 1 {
            counted.push(r.domain_id - 1);
        }
    }
    println!("accounts with a leg from before their limit that counts after it: {counted:?}");
    assert!(!counted.is_empty(), "the count or the seed of the fixture changes, never the floor");
}

// ---- The pins -----------------------------------------------------------------------------------

/// A change to the generator, a mutation, the pipeline or the output forms at version 5 shows here, also where the oracle
/// changes with it. `limits` is held with the digests the README shows.
#[test]
fn a_run_of_hostile_limits_prints_the_digest_held_here() {
    let dir = scratch("held-hostile-limits").join("run");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_card-year")).args(["run", "--fixture", "hostile-limits", "--dir"]).arg(&dir).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let printed = stdout.lines().rev().find_map(|line| line.strip_prefix("digest")).map(str::trim);
    assert_eq!(printed, Some("8fe064c7aaa5876a132b8c2f4a3d3ce092109d10eafc6811483606cd5eb9c80f"));
}

// @spec NC-GYM-CARD-PROOF-1261
#[test]
fn the_ingress_of_the_seven_fixtures_of_one_kind_has_the_one_hash_held_here() {
    let hashes: Vec<u8> = hostile_limits_kinds().iter().flat_map(|name| stream("pin-of-five", name).ingress_sha256).collect();
    assert_eq!(hex(digest::sha256(&hashes)), HOSTILE_LIMITS_KINDS);
}

// ---- The suites `matrix` and `determinism` over `limits` ----------------------------------------

/// The digest of a run of `limits`, as the test of the sets of the world leaf holds it.
const LIMITS: &str = "a06ff7accc787fac5dc5588ce4ff7da3c2bd6a3d74e33bcce27133aecae73142";

/// A cell and a process of `matrix` over `limits`, at `fast` and at `release`, and the two processes of `determinism`. That
/// these ran `limits` and no other stream shows in their directories: the stream is that of the fixture, and each process
/// left the digest held above and 367 epochs of its own.
// @spec NC-GYM-CARD-PROOF-1257, NC-GYM-CARD-PROOF-1258, NC-GYM-CARD-PROOF-1268, NC-GYM-CARD-PROOF-1269
#[test]
fn a_cell_and_a_process_and_two_processes_over_limits_pass() {
    let at = |scale: Scale, id: &str| SuiteContext { case: Some(id.to_owned()), ..context(&format!("five-{}-{}", scale.name(), id.replace([':', '/', ','], "-")), scale) };
    let left = |dir: PathBuf| {
        let text = std::fs::read_to_string(dir.join(rundir::DIGEST)).unwrap();
        assert!(text.contains(LIMITS), "{text}");
        assert_eq!(Epochs::read(&dir).unwrap().epochs.len(), 367, "{}", dir.display());
    };
    for (scale, id) in [(Scale::Fast, "limits:4/b-/r-/v1"), (Scale::Release, "limits:1,2,1/b7/r2/v1")] {
        let report = matrix::matrix(&at(scale, id)).unwrap();
        assert!(report.passed() && report.cases_passed == 1, "{}", report.render());
    }
    for partition in ["4", "3,1", "1,1,1,1"] {
        let context = at(Scale::Fast, &format!("limits:process/{partition}"));
        let report = matrix::matrix(&context).unwrap();
        assert!(report.passed() && report.cases_passed == 1, "{}", report.render());
        left(context.scratch.join(format!("matrix-limits-process-{}", partition.replace(',', "-"))));
    }
    let context = at(Scale::Release, "runs-agree:limits");
    let report = determinism::determinism(&context).unwrap();
    assert!(report.passed() && report.cases_passed == 1, "{}", report.render());
    assert_both_ran(&context, "runs", "limits");
    (1..=2).for_each(|n| left(context.scratch.join(format!("runs-limits-{n}"))));
    // `determinism` has the stream from `release` on, and no partition of three operators is a case of `matrix` over it.
    assert!(determinism::determinism(&SuiteContext { scale: Scale::Fast, ..at(Scale::Release, "runs-agree:limits") }).is_err());
    assert!(matrix::matrix(&at(Scale::Release, "limits:process/3")).is_err());
}

/// Three processes that write one and the same wrong egress agree with each other. Each is held to the separate run, which it
/// does not equal.
// @spec NC-GYM-CARD-PROOF-1257, NC-GYM-CARD-PROOF-1258
#[test]
fn processes_over_limits_that_agree_with_each_other_and_not_with_the_separate_run_fail() {
    let s = stream("processes-agree", "limits");
    let mut wrong = run_in_memory(&s.manifest, s.records.clone(), &Topology::default(), false).unwrap().egress;
    assert_ne!(wrong[64], 255);
    wrong[64] = 255;
    for partition in ["4", "3,1", "1,1,1,1"] {
        let id = format!("limits:process/{partition}");
        let name = partition.replace(',', "-");
        let mut context = SuiteContext { case: Some(id.clone()), ..context(&format!("five-wrong-process-{name}"), Scale::Fast) };
        context.binary = card_year_and_then(&context.scratch, r#"printf '\377' | dd of="$3/egress.bin" bs=1 seek=64 conv=notrunc 2>/dev/null && printf '%s\n' "$out""#);
        let report = matrix::matrix(&context).unwrap();
        assert!(std::fs::read(context.scratch.join(format!("matrix-limits-process-{name}")).join(files::EGRESS)).unwrap() == wrong, "{id}");
        assert_eq!((report.cases_passed, report.cases_failed), (0, 1), "{}", report.render());
        let [failure] = report.failures.as_slice() else { panic!("{}", report.render()) };
        assert!(failure.starts_with(&format!("{id}: differs from the expected outputs in: egress; ")), "{failure}");
    }
}

/// The suite itself compares the one process with the other: two that print different digests fail the case, and so do two
/// of which the second left one epoch line fewer.
// @spec NC-GYM-CARD-PROOF-1269
#[test]
fn two_processes_over_limits_with_different_digests_or_different_epoch_lines_fail() {
    let digests = (r#"printf 'digest %064x\n' $$"#, "the digests differ");
    let lines = (r#"case "$3" in *-2) sed -i '$d' "$3/epochs.tsv" ;; esac && printf '%s\n' "$out""#, "367 and 366 epoch lines");
    for (name, (line, why)) in [("digests", digests), ("lines", lines)] {
        let mut context = SuiteContext { case: Some("runs-agree:limits".to_owned()), ..context(&format!("five-unequal-{name}"), Scale::Release) };
        context.binary = card_year_and_then(&context.scratch, line);
        let report = determinism::determinism(&context).unwrap();
        assert_eq!((report.cases_passed, report.cases_failed), (0, 1), "{}", report.render());
        let [failure] = report.failures.as_slice() else { panic!("{}", report.render()) };
        assert!(failure.starts_with(&format!("runs-agree:limits: {why}")), "{failure}");
    }
}

// @spec NC-GYM-CARD-PROOF-1297
#[test]
fn two_runs_of_limits_whose_exports_differ_in_the_count_of_one_account_do_not_agree() {
    let s = stream("count-of-an-account", "limits");
    let run = run_in_memory(&s.manifest, s.records.clone(), &Topology::default(), false).unwrap();
    let export = Image::from_bytes(&run.export).unwrap();
    let outputs = |export: &[u8]| Golden::of(s.ingress_sha256, &run.egress, &run.dlq, export).digest;
    let first = ProcessRun { digest: outputs(&run.export), epochs: run.epochs.clone() };
    assert_eq!(same_run(&first, &first.clone()), Ok(()));
    // One account that has used up a part of its limit, with one request more and with one fewer.
    let field = wire::field(SlotKind::Auth, "cycle_requests", 5).unwrap();
    let constants = run_constants(&s.manifest).unwrap();
    let slot = constants.slots(SlotKind::Auth).find(|id| field.read(export.slot(*id as u32)) > 0).expect("an account that is counted") as usize;
    let at = slot * 64 + field.range().start;
    for by in [-1i16, 1] {
        let mut slots = export.slots.clone();
        let count = u16::from_le_bytes(slots[at..at + 2].try_into().unwrap());
        slots[at..at + 2].copy_from_slice(&count.wrapping_add_signed(by).to_le_bytes());
        let bytes = export_bytes(&Image { slots, ..export.clone() });
        let failure = same_run(&first, &ProcessRun { digest: outputs(&bytes), epochs: run.epochs.clone() }).unwrap_err();
        assert!(failure.contains("the digests differ"), "{failure}");
        // The line of the last barrier shows it as well, whatever the digest says.
        let mut epochs = run.epochs.clone();
        epochs.epochs.last_mut().unwrap().state_root = Image::from_bytes(&bytes).unwrap().header.state_root;
        let failure = same_run(&first, &ProcessRun { epochs, ..first.clone() }).unwrap_err();
        assert!(failure.contains("epoch line 366 differs"), "{failure}");
    }
}
