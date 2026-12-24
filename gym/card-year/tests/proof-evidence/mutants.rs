// lane: proof-evidence
//! `attack mutants`: the committed list, the runner over a small workspace with a scripted Cargo, and Cargo
//! as a process.

use super::tiers::{rust_files, tests_of};
use super::{executable, read, scratch, workspace, write, Small, ONE_PASSED, SMALL_LIST, SMALL_SOURCE};
use nc_gym_card::proof::check::{check_image, clean_barriers, CheckInput, Invariant};
use nc_gym_card::proof::fixtures::Stream;
use nc_gym_card::proof::memory::run_in_memory;
use nc_gym_card::proof::mutants::*;
use nc_gym_card::proof::ProofError;
use nc_gym_card::run::{files, run_constants, Topology};
use nc_gym_card::wire::{response,  ApprovalSlot, SlotKind};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn list() -> Vec<Mutant> {
    parse(&read(&workspace().join(LIST))).unwrap()
}

fn covering(word: &str) -> Vec<Mutant> {
    list().into_iter().filter(|m| m.covers == word).collect()
}

fn small() -> Vec<Mutant> {
    parse(SMALL_LIST).unwrap()
}

// ---- The list -----------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-376
#[test]
fn the_list_is_read_entry_by_entry_and_a_malformed_one_is_refused() {
    let two = small();
    assert_eq!(two.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["M-ONE", "M-TWO"]);
    assert_eq!((two[0].file.as_str(), two[0].find.as_str(), two[0].replace.as_str()), ("src/a.rs", "let one = 1;", "let one = 2;"));
    assert_eq!(two[0].test, NamedTest { package: "nc-gym-card".into(), target: "lib".into(), name: "guards_one".into() });
    assert_eq!((two[0].covers.clone(), two[0].silent.clone()), ("card.edge".to_owned(), None));
    // Lines keep their indentation, a fragment may hold several, a replacement none.
    let lines = SMALL_LIST.replace("|let one = 1;", "|  a\n||b").replace("|let one = 2;\n", "");
    let first = &parse(&format!("# A remark.\n\n{lines}")).unwrap()[0];
    assert_eq!((first.find.as_str(), first.replace.as_str()), ("  a\n|b", ""));
    let silent = SMALL_LIST.replacen("find\n", "silent nc-gym-card proof-evidence quiet\nfind\n", 1);
    assert_eq!(parse(&silent).unwrap()[0].silent.as_ref().unwrap().name, "quiet");
    for (from, to) in [
        ("mutant M-TWO", "mutant M-ONE"),
        ("covers card.edge\n", ""),
        ("file src/a.rs\n", ""),
        ("test nc-gym-card lib guards_one", "test guards_one"),
        ("find\n|let one = 1;\n", ""),
        ("find\n|let one = 1;\n", "find\n"),
        ("replace\n|let one = 2;\n", ""),
        ("|let one = 2;", "|let one = 1;"),
        ("covers card.edge", "cover card.edge"),
        // One thing to an entry, or the list could cover everything with one mutant.
        ("covers card.edge", "covers card.edge card.issuer"),
        ("file src/a.rs", "file ../a.rs"),
        ("file src/a.rs", "file /a.rs"),
    ] {
        assert_ne!(SMALL_LIST.replacen(from, to, 1), SMALL_LIST);
        assert_eq!(parse(&SMALL_LIST.replacen(from, to, 1)).unwrap_err().exit, 65, "{from:?} -> {to:?}");
    }
}

/// What has no entry yet, because the code or the test it needs is in a lane that is not merged. A test holds the
/// list to exactly this, so whoever adds an entry takes its word out here.
const WAITING: [&str; 19] = [
    "run-stream-differs",
    "run-stream-lost",
    "run-images-lost",
    "run-expected-last-epoch",
    "run-expected-egress",
    "run-expected-dead-letters",
    "run-committed-epochs",
    "run-barrier-count",
    "run-record-balance",
    "run-export-cursors",
    "run-epoch-lines-agree",
    "run-no-valid-image",
    "harness-probe-never-kills",
    "harness-parent-skips-resume-check",
    "harness-restart-deletes-savepoint",
    "harness-sweep-plans-no-fault",
    "settlement-with-a-memory",
    "swapped-decline-codes",
    "digest",
];

// @spec NC-GYM-CARD-PROOF-378, NC-GYM-CARD-PROOF-379
#[test]
fn the_list_covers_everything_but_what_waits_for_another_lane() {
    assert_eq!(uncovered(&list()), WAITING.map(str::to_owned));
}

// @spec NC-GYM-CARD-PROOF-378, NC-GYM-CARD-PROOF-379
#[test]
#[ignore = "needs lanes proof-core, proof-kill, proof-sim, and then the entries of WAITING"]
fn the_list_covers_each_operator_each_settlement_section_each_check_of_run_and_the_harness() {
    assert_eq!(uncovered(&list()), Vec::<String>::new());
}

/// The file each word is about; a sweep that plans no fault may be any of them.
fn place(word: &str) -> &'static [&'static str] {
    match word {
        "card.edge" => &["gym/card-year/src/ops/edge.rs"],
        "card.network" => &["gym/card-year/src/ops/network.rs"],
        "card.issuer" | "swapped-decline-codes" => &["gym/card-year/src/ops/issuer.rs"],
        "rules-6.1" | "rules-6.2" | "rules-6.3" | "rules-6.4" | "settlement-with-a-memory" => &["gym/card-year/src/settle/settlement.rs"],
        "digest" => &["gym/card-year/src/proof/digest.rs"],
        "harness-probe-never-kills" => &["gym/card-year/src/proof/probe.rs"],
        "harness-parent-skips-resume-check" | "harness-restart-deletes-savepoint" => &["gym/card-year/src/proof/parent.rs"],
        "harness-comparison-always-equal" => &["gym/card-year/src/proof/compare.rs"],
        "harness-sweep-plans-no-fault" => &["gym/card-year/src/proof/sim.rs", "gym/card-year/src/proof/power.rs", "gym/card-year/src/proof/barriers.rs"],
        word if word.starts_with("run-") => &["gym/card-year/src/proof/run_cmd.rs"],
        other => panic!("{other} has no place"),
    }
}

// @spec NC-GYM-CARD-PROOF-378, NC-GYM-CARD-PROOF-379
#[test]
fn every_entry_changes_the_file_that_holds_what_it_covers() {
    let list = list();
    assert!(!list.is_empty());
    for m in list {
        assert!(place(&m.covers).contains(&m.file.as_str()), "{} covers {} and changes {}", m.id, m.covers, m.file);
    }
}

// @spec NC-GYM-CARD-PROOF-378, NC-GYM-CARD-PROOF-379
#[test]
fn a_list_that_leaves_something_out_or_covers_something_unknown_is_noticed() {
    let one = |word: &str| Mutant { covers: word.to_owned(), ..small().remove(0) };
    let all: Vec<Mutant> = REQUIRED.iter().map(|w| one(w)).collect();
    assert_eq!(uncovered(&all), Vec::<String>::new());
    for (n, word) in REQUIRED.iter().enumerate() {
        let mut less = all.clone();
        less.remove(n);
        assert_eq!(uncovered(&less), [word.to_string()]);
    }
    assert_eq!(uncovered(&[all, vec![one("card.egde")]].concat()), ["card.egde"]);
}

/// The source texts of a target: `lib`, or a file of `tests/` with the directory of its name.
fn target_sources(target: &str) -> Vec<String> {
    let package = workspace().join("gym/card-year");
    let mut files = Vec::new();
    if target == "lib" {
        rust_files(&package.join("src"), &mut files);
    } else {
        files.push(package.join(format!("tests/{target}.rs")));
        if package.join("tests").join(target).is_dir() {
            rust_files(&package.join("tests").join(target), &mut files);
        }
    }
    files.iter().map(|f| read(f)).collect()
}

// Found here, in the fast tier, and not hours into the long one.
// @spec NC-GYM-CARD-PROOF-376
#[test]
fn every_fragment_of_the_list_occurs_once_in_its_file_and_every_named_test_exists_and_runs() {
    // In the scratch copy the fragment of the mutant applied is gone.
    let applied = std::fs::read_to_string(workspace().join(MARKER)).unwrap_or_default();
    for m in list().into_iter().filter(|m| m.id != applied.trim()) {
        assert_eq!(read(&workspace().join(&m.file)).matches(&m.find).count(), 1, "{}: {:?}", m.id, m.find);
        for test in [Some(&m.test), m.silent.as_ref()].into_iter().flatten() {
            assert_eq!(test.package, "nc-gym-card", "{}", m.id);
            let name = test.name.rsplit("::").next().unwrap();
            let found: Vec<bool> = target_sources(&test.target).iter().flat_map(|s| tests_of(s)).filter(|(n, _, _)| n == name).map(|(_, ignored, _)| ignored).collect();
            assert_eq!(found, [false], "{}: {} {} is no single test that runs", m.id, test.target, test.name);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-380
#[test]
#[ignore = "needs lane proof-kill, and then the entry"]
fn a_settlement_with_a_memory_is_listed_against_a_test_of_the_kill_schedule() {
    let entries = covering("settlement-with-a-memory");
    assert!(!entries.is_empty());
    for m in entries {
        assert!(m.replace.contains("windows_settled"), "{m:?}");
        assert_eq!(m.test.target, "proof-kill");
    }
}

// @spec NC-GYM-CARD-PROOF-381, NC-GYM-CARD-PROOF-382
#[test]
#[ignore = "needs lane proof-core, and then the entry"]
fn the_exchange_of_two_decline_codes_is_listed_against_the_oracle_with_the_silence_of_the_checker() {
    let entries = covering("swapped-decline-codes");
    assert!(!entries.is_empty());
    for m in entries {
        assert!(m.replace.contains("DECLINED_FUNDS") && m.replace.contains("DECLINED_NOT_OPEN"), "{m:?}");
        assert_eq!(m.test.target, "proof-compare");
        let silent = m.silent.expect("the test of the checker's silence");
        assert!(silent.name.ends_with("the_invariants_hold_over_a_stream_with_both_decline_codes"), "{silent:?}");
    }
}

// Run by the suite on the mutant that exchanges the codes (the line `silent` of its entry), where it has to
// pass as it does here.
// @spec NC-GYM-CARD-PROOF-382
#[test]
#[ignore = "needs lane proof-core"]
fn the_invariants_hold_over_a_stream_with_both_decline_codes() {
    let stream = Stream::load("hostile-short", &scratch("both-codes")).unwrap();
    let constants = run_constants(&stream.manifest).unwrap();
    let run = run_in_memory(&stream.manifest, stream.records.clone(), &Topology::default(), true).unwrap();
    let ingress = std::fs::read(stream.dir.join(files::INGRESS)).unwrap();
    let clean = clean_barriers(&mut ingress.as_slice(), &constants).unwrap();
    let (mut evaluated, mut previous) = (BTreeSet::new(), None);
    for (_, image) in &run.images {
        let report = check_image(&CheckInput {
            constants: &constants,
            well_formed: false,
            header: &image.header,
            slots: &image.slots,
            clean: clean.get(&(image.header.ingress_record_offset - 1)).copied(),
            egress: Some(&run.egress),
            previous,
        });
        assert_eq!(report.violations, []);
        evaluated.extend(report.evaluated);
        previous = Some(&image.slots[..]);
    }
    for n in 1..=18 {
        assert!(evaluated.contains(&Invariant::V(n)), "V{n} was never evaluated");
    }
    let last = &run.images.last().expect("an image").1;
    let codes: BTreeSet<u8> = constants.slots(SlotKind::Approval).map(|id| ApprovalSlot(last.slot(id as u32)).response()).collect();
    assert!(codes.contains(&response::DECLINED_FUNDS) && codes.contains(&response::DECLINED_NOT_OPEN), "{codes:?}");
}

// ---- The runner, over a scripted Cargo ----------------------------------------------------------

/// Answers from the text of `src/a.rs` in the copy, and notes each call with the mutants it saw applied.
struct Scripted {
    available: bool,
    compile: fn(&str) -> Result<(), String>,
    named: fn(&str, &str) -> TestEnd,
    tier: fn(&str) -> TestEnd,
    calls: Vec<String>,
}

fn source(copy: &Path) -> String {
    read(&copy.join("src/a.rs"))
}

/// Which of the two mutants the source holds.
fn applied(source: &str) -> &'static str {
    match (source.contains("one = 2"), source.contains("two = 3")) {
        (false, false) => "none",
        (true, false) => "ONE",
        (false, true) => "TWO",
        (true, true) => "both",
    }
}

/// The marker names the mutant applied, and is there only while one is.
fn marked(copy: &Path) {
    let marker = std::fs::read_to_string(copy.join(MARKER)).unwrap_or_default();
    let expected = match applied(&source(copy)) {
        "none" => "",
        mutant => &format!("M-{mutant}"),
    };
    assert_eq!(marker.trim(), expected);
}

impl Cargo for Scripted {
    fn available(&mut self) -> bool {
        self.available
    }
    fn compile(&mut self, copy: &Path) -> Result<Result<(), String>, ProofError> {
        Ok((self.compile)(&source(copy)))
    }
    fn named(&mut self, copy: &Path, test: &NamedTest) -> Result<TestEnd, ProofError> {
        marked(copy);
        let source = source(copy);
        self.calls.push(format!("{} on {}", test.name, applied(&source)));
        Ok((self.named)(&source, &test.name))
    }
    fn tier(&mut self, copy: &Path) -> Result<TestEnd, ProofError> {
        marked(copy);
        let source = source(copy);
        self.calls.push(format!("tier on {}", applied(&source)));
        Ok((self.tier)(&source))
    }
}

/// The named test of each mutant catches it and nothing else does.
fn guarded() -> Scripted {
    Scripted {
        available: true,
        compile: |_| Ok(()),
        named: |source, test| match (applied(source), test) {
            ("ONE", "guards_one") | ("TWO", "guards_two") => TestEnd::Failed(vec![test.to_owned()]),
            _ => TestEnd::Passed,
        },
        tier: |source| if applied(source) == "none" { TestEnd::Passed } else { TestEnd::Failed(vec!["guards".into()]) },
        calls: vec![],
    }
}

fn small_copy(name: &str) -> PathBuf {
    let copy = scratch(name);
    write(&copy.join("src/a.rs"), SMALL_SOURCE);
    copy
}

fn try_all(name: &str, list: &[Mutant], cargo: &mut Scripted) -> MutantRun {
    let copy = small_copy(name);
    let run = run_mutants(list, &copy, cargo).unwrap();
    assert_eq!(source(&copy), SMALL_SOURCE, "the copy is left unmutated");
    assert!(!copy.join(MARKER).exists());
    run
}

fn fates(run: &MutantRun) -> Vec<(&str, &Fate)> {
    run.fates.iter().map(|(id, fate)| (id.as_str(), fate)).collect()
}

// @spec NC-GYM-CARD-PROOF-372
#[test]
fn a_mutant_whose_named_test_fails_is_killed_and_the_tier_is_not_run_on_it() {
    let mut cargo = guarded();
    let run = try_all("mutants-killed", &small(), &mut cargo);
    let killed = Fate::Killed { hang: false };
    assert_eq!(fates(&run), [("M-ONE", &killed), ("M-TWO", &killed)]);
    assert_eq!((run.exit_code(), run.planned.len()), (0, 2));
    // One mutant at a time, after the unmutated copy has passed.
    assert_eq!(cargo.calls, ["tier on none", "guards_one on none", "guards_two on none", "guards_one on ONE", "guards_two on TWO"]);
    let text = run.render(&[]);
    assert!(["M-ONE", "M-TWO"].iter().all(|id| text.lines().any(|l| l.contains(id) && l.contains("killed") && !l.contains("hang"))), "{text}");
}

// @spec NC-GYM-CARD-PROOF-372, NC-GYM-CARD-PROOF-373
#[test]
fn a_mutant_whose_named_test_ran_into_its_limit_is_killed_by_a_hang() {
    let mut cargo = Scripted { named: |source, test| if applied(source) == "ONE" && test == "guards_one" { TestEnd::TimedOut } else { (guarded().named)(source, test) }, ..guarded() };
    let run = try_all("mutants-hang", &small(), &mut cargo);
    assert_eq!(fates(&run), [("M-ONE", &Fate::Killed { hang: true }), ("M-TWO", &Fate::Killed { hang: false })]);
    assert_eq!(run.exit_code(), 0);
    let text = run.render(&[]);
    assert!(text.lines().any(|l| l.contains("M-ONE") && l.contains("killed") && l.contains("hang")), "{text}");
}

// @spec NC-GYM-CARD-PROOF-371
#[test]
fn an_unmutated_copy_that_fails_ends_the_suite_before_any_mutant() {
    let ends: [fn(&str) -> TestEnd; 3] = [|_| TestEnd::Failed(vec!["broken_today".into()]), |_| TestEnd::TimedOut, |_| TestEnd::NothingRan];
    for tier in ends {
        let mut cargo = Scripted { tier, ..guarded() };
        let run = try_all("mutants-baseline", &small(), &mut cargo);
        assert!(run.baseline.is_err() && run.fates.is_empty(), "{run:?}");
        assert_eq!(run.exit_code(), 1);
        assert!(cargo.calls.iter().all(|c| c.ends_with("on none")), "{:?}", cargo.calls);
    }
    let run = try_all("mutants-baseline", &small(), &mut Scripted { compile: |_| Err("E0425".into()), ..guarded() });
    assert!(run.baseline.is_err() && run.fates.is_empty() && run.exit_code() == 1, "{run:?}");
}

// A limit no run can keep would call every mutant killed by a hang, and a test that fails anyway would call it
// killed: each named test first passes without its mutant, under the limit it will have with it.
// @spec NC-GYM-CARD-PROOF-371, NC-GYM-CARD-PROOF-373
#[test]
fn a_named_test_that_does_not_pass_on_the_unmutated_copy_ends_the_suite_before_any_mutant() {
    let ends: [fn(&str, &str) -> TestEnd; 2] = [|_, _| TestEnd::TimedOut, |_, test| if test == "guards_two" { TestEnd::Failed(vec![test.into()]) } else { TestEnd::Passed }];
    for named in ends {
        let mut cargo = Scripted { named, ..guarded() };
        let run = try_all("mutants-baseline-named", &small(), &mut cargo);
        assert!(run.baseline.is_err() && run.fates.is_empty() && run.exit_code() == 1, "{run:?}");
        assert!(cargo.calls.iter().all(|c| c.ends_with("on none")), "{:?}", cargo.calls);
    }
}

// Cargo's own end, or another test's, is no proof that the named test noticed the mutant.
// @spec NC-GYM-CARD-PROOF-372, NC-GYM-CARD-PROOF-376
#[test]
fn a_failure_that_is_not_the_named_tests_kills_no_mutant() {
    let ends: [fn(&str, &str) -> TestEnd; 2] = [
        |s, t| if applied(s) == "ONE" { TestEnd::NothingRan } else { (guarded().named)(s, t) },
        |s, t| if applied(s) == "ONE" { TestEnd::Failed(vec!["a::guards_one_too".into()]) } else { (guarded().named)(s, t) },
    ];
    for named in ends {
        let run = try_all("mutants-not-its-test", &small(), &mut Scripted { named, ..guarded() });
        assert!(matches!(run.fates[0].1, Fate::Broken(_)) && run.exit_code() == 1, "{run:?}");
    }
    // Its process died once it had begun: that is the named test's failure.
    let named: fn(&str, &str) -> TestEnd = |s, t| if applied(s) == "ONE" { TestEnd::Failed(vec![]) } else { (guarded().named)(s, t) };
    let run = try_all("mutants-not-its-test", &small(), &mut Scripted { named, ..guarded() });
    assert_eq!((&run.fates[0].1, run.exit_code()), (&Fate::Killed { hang: false }, 0));
}

// @spec NC-GYM-CARD-PROOF-374, NC-GYM-CARD-PROOF-375, NC-GYM-CARD-PROOF-516
#[test]
fn a_mutant_no_test_notices_survives_fails_the_suite_and_does_not_stop_it() {
    let mut cargo = Scripted {
        named: |source, test| if applied(source) == "ONE" { TestEnd::Passed } else { (guarded().named)(source, test) },
        tier: |_| TestEnd::Passed,
        ..guarded()
    };
    let run = try_all("mutants-survived", &small(), &mut cargo);
    assert_eq!(fates(&run), [("M-ONE", &Fate::Survived), ("M-TWO", &Fate::Killed { hang: false })]);
    assert_eq!(run.exit_code(), 1);
    assert!(cargo.calls.contains(&"tier on ONE".to_owned()), "{:?}", cargo.calls);
}

// @spec NC-GYM-CARD-PROOF-409
#[test]
fn a_survivor_that_breaks_md_does_not_list_is_said_to_be_missing_there() {
    let mut cargo = Scripted { named: |_, _| TestEnd::Passed, tier: |_| TestEnd::Passed, ..guarded() };
    let run = try_all("mutants-unlisted", &small(), &mut cargo);
    let said = |listed: &[String]| -> Vec<String> { run.render(listed).lines().filter(|l| l.contains("BREAKS.md")).map(str::to_owned).collect() };
    let all = said(&[]);
    assert!(all.iter().any(|l| l.contains("M-ONE")) && all.iter().any(|l| l.contains("M-TWO")), "{all:?}");
    let one = said(&["M-TWO".to_owned()]);
    assert!(one.iter().any(|l| l.contains("M-ONE")) && !one.iter().any(|l| l.contains("M-TWO")), "{one:?}");
    assert_eq!(said(&["M-ONE".to_owned(), "M-TWO".to_owned()]), Vec::<String>::new());
    // Listing a survivor does not make the suite pass.
    assert_eq!(run.exit_code(), 1);
}

// @spec NC-GYM-CARD-PROOF-515, NC-GYM-CARD-PROOF-516
#[test]
fn a_mutant_that_only_another_test_notices_is_killed_elsewhere_and_fails_the_suite() {
    let mut cargo = Scripted {
        named: |source, test| if applied(source) == "ONE" { TestEnd::Passed } else { (guarded().named)(source, test) },
        ..guarded()
    };
    let run = try_all("mutants-elsewhere", &small(), &mut cargo);
    assert_eq!(fates(&run), [("M-ONE", &Fate::KilledElsewhere(vec!["guards".into()])), ("M-TWO", &Fate::Killed { hang: false })]);
    assert_eq!(run.exit_code(), 1);
    assert!(run.render(&[]).lines().any(|l| l.contains("M-ONE") && l.contains("killed elsewhere")), "{}", run.render(&[]));
    // The limit of the tier counts as a failure of another test.
    cargo.tier = |source| if applied(source) == "none" { TestEnd::Passed } else { TestEnd::TimedOut };
    let run = try_all("mutants-elsewhere", &small(), &mut cargo);
    assert_eq!((fates(&run)[0].1, run.exit_code()), (&Fate::KilledElsewhere(vec![]), 1));
}

// @spec NC-GYM-CARD-PROOF-376, NC-GYM-CARD-PROOF-516
#[test]
fn a_mutant_that_cannot_be_applied_or_compiled_is_broken_and_fails_the_suite() {
    let cases: [(&str, fn(&mut Mutant)); 3] =
        [("missing", |m| m.find = "let one = 9;".into()), ("twice", |m| m.find = "let ".into()), ("no such file", |m| m.file = "src/b.rs".into())];
    for (what, spoil) in cases {
        let mut list = small();
        spoil(&mut list[0]);
        let mut cargo = guarded();
        let run = try_all("mutants-broken", &list, &mut cargo);
        assert!(matches!(run.fates[0].1, Fate::Broken(_)), "{what}: {run:?}");
        assert_eq!((&run.fates[1].1, run.exit_code()), (&Fate::Killed { hang: false }, 1), "{what}");
        assert_eq!(cargo.calls.iter().filter(|c| c.contains("guards_one")).count(), 1, "only before any mutant: {:?}", cargo.calls);
    }
    let mut cargo = Scripted { compile: |source| if applied(source) == "ONE" { Err("E0308".into()) } else { Ok(()) }, ..guarded() };
    let run = try_all("mutants-broken", &small(), &mut cargo);
    assert!(matches!(&run.fates[0].1, Fate::Broken(why) if why.contains("E0308")), "{run:?}");
    assert_eq!((&run.fates[1].1, run.exit_code()), (&Fate::Killed { hang: false }, 1));
}

// `cargo test` exits 0 when its filter matches nothing. That is no test that passed.
// @spec NC-GYM-CARD-PROOF-374, NC-GYM-CARD-PROOF-376
#[test]
fn a_mutant_whose_named_test_does_not_run_is_broken_and_not_a_survivor() {
    let mut cargo = Scripted { named: |_, _| TestEnd::NothingRan, tier: |_| TestEnd::Passed, ..guarded() };
    let run = try_all("mutants-no-test", &small(), &mut cargo);
    assert!(run.fates.iter().all(|(_, fate)| matches!(fate, Fate::Broken(why) if why.contains("guards_"))), "{run:?}");
    assert_eq!(run.exit_code(), 1);
}

// @spec NC-GYM-CARD-PROOF-377
#[test]
fn without_cargo_no_mutant_is_tried_and_the_exit_code_is_2() {
    let mut cargo = Scripted { available: false, ..guarded() };
    let run = try_all("mutants-no-cargo", &small(), &mut cargo);
    assert_eq!((run.exit_code(), run.fates.len(), cargo.calls.len()), (2, 0, 0));
}

// @spec NC-GYM-CARD-PROOF-382
#[test]
fn the_silence_of_the_checker_over_a_blind_spot_has_to_be_shown_by_a_test_that_ran() {
    let mut list = small();
    list[0].silent = Some(NamedTest { name: "quiet".into(), ..list[0].test.clone() });
    let run = try_all("mutants-silent", &list, &mut guarded());
    assert_eq!((run.silent.clone(), run.exit_code()), (vec![("M-ONE".to_owned(), Ok(()))], 0));
    let ends: [fn(&str, &str) -> TestEnd; 3] = [
        |s, t| if t == "quiet" && applied(s) == "ONE" { TestEnd::Failed(vec![t.into()]) } else { (guarded().named)(s, t) },
        |s, t| if t == "quiet" { TestEnd::NothingRan } else { (guarded().named)(s, t) },
        |s, t| if t == "quiet" && applied(s) == "ONE" { TestEnd::TimedOut } else { (guarded().named)(s, t) },
    ];
    for named in ends {
        let run = try_all("mutants-silent", &list, &mut Scripted { named, ..guarded() });
        assert!(run.silent.iter().any(|(id, end)| id == "M-ONE" && end.is_err()), "{run:?}");
        assert_eq!(run.exit_code(), 1);
    }
}

// The counts have to show a mutant that was left out: a mutant that did not run is no pass.
// @spec NC-GYM-CARD-PROOF-375
#[test]
fn a_run_that_left_a_mutant_out_or_had_none_does_not_pass() {
    let whole = MutantRun {
        cargo: true,
        baseline: Ok(()),
        planned: vec!["M-ONE".into(), "M-TWO".into()],
        fates: vec![("M-ONE".into(), Fate::Killed { hang: false }), ("M-TWO".into(), Fate::Killed { hang: true })],
        silent: vec![],
    };
    assert_eq!(whole.exit_code(), 0);
    let mut less = whole.clone();
    less.fates.pop();
    assert_eq!(less.exit_code(), 1);
    assert_eq!(MutantRun { planned: vec![], fates: vec![], ..whole }.exit_code(), 1);
}

// @spec NC-GYM-CARD-PROOF-370
#[test]
fn the_copy_holds_the_sources_without_the_build_and_the_mutants_touch_only_it() {
    let from = scratch("mutants-workspace");
    for (path, text) in [("src/a.rs", SMALL_SOURCE), ("Cargo.toml", "[workspace]\n"), ("target/debug/big", "x"), (".git/HEAD", "x"), ("deep/er/file.txt", "kept")] {
        write(&from.join(path), text);
    }
    let copy = scratch("mutants-copy");
    write(&copy.join("src/removed_since.rs"), "old");
    write(&copy.join("target/debug/program"), "of the last run's mutant");
    copy_workspace(&from, &copy).unwrap();
    assert_eq!((source(&copy).as_str(), read(&copy.join("deep/er/file.txt")).as_str()), (SMALL_SOURCE, "kept"));
    assert!(!copy.join("target/debug/big").exists() && !copy.join(".git").exists() && !copy.join("src/removed_since.rs").exists());
    assert!(!copy.join("target").exists());
    let run = run_mutants(&small(), &copy, &mut guarded()).unwrap();
    assert_eq!((run.exit_code(), source(&from).as_str()), (0, SMALL_SOURCE));
}

// Cargo builds again what is newer than its last build. A source put back with its old time would leave the
// mutant's program in place, and that would answer for the next mutant.
// @spec NC-GYM-CARD-PROOF-372
#[test]
fn a_source_put_back_after_a_mutant_is_newer_than_the_mutant_was() {
    struct Times(Vec<std::fs::Metadata>);
    impl Cargo for Times {
        fn available(&mut self) -> bool {
            true
        }
        fn compile(&mut self, _: &Path) -> Result<Result<(), String>, ProofError> {
            Ok(Ok(()))
        }
        fn named(&mut self, copy: &Path, test: &NamedTest) -> Result<TestEnd, ProofError> {
            std::thread::sleep(Duration::from_millis(30));
            self.0.push(std::fs::metadata(copy.join("src/a.rs")).unwrap());
            Ok(if applied(&source(copy)) == "none" { TestEnd::Passed } else { TestEnd::Failed(vec![test.name.clone()]) })
        }
        fn tier(&mut self, _: &Path) -> Result<TestEnd, ProofError> {
            Ok(TestEnd::Passed)
        }
    }
    let copy = small_copy("mutants-times");
    let mut cargo = Times(vec![]);
    assert_eq!(run_mutants(&small(), &copy, &mut cargo).unwrap().exit_code(), 0);
    cargo.0.push(std::fs::metadata(copy.join("src/a.rs")).unwrap());
    // Twice before any mutant, then one, the other, and the source put back.
    let times: Vec<_> = cargo.0.iter().map(|m| m.modified().unwrap()).collect();
    assert_eq!(times[0], times[1]);
    assert!(times[1..].windows(2).all(|t| t[0] < t[1]), "{times:?}");
}

// ---- Cargo as a process -------------------------------------------------------------------------

/// A `cargo` that is the given shell script.
fn cargo(name: &str, script: &str) -> (ProcessCargo, PathBuf) {
    let dir = scratch(name);
    executable(&dir.join("cargo"), script);
    let program = dir.join("cargo").into_os_string();
    (ProcessCargo { program, leading: vec![], named_limit: Duration::from_secs(30), tier_limit: Duration::from_secs(30) }, dir)
}

fn guards_one() -> NamedTest {
    NamedTest { package: "nc-gym-card".into(), target: "proof-kill".into(), name: "guards_one".into() }
}

// @spec NC-GYM-CARD-PROOF-372, NC-GYM-CARD-PROOF-373, NC-GYM-CARD-PROOF-374
#[test]
fn the_output_of_cargo_tells_passed_failed_nothing_ran_and_out_of_time_apart() {
    let end = |script: &str| {
        let (mut cargo, dir) = cargo("cargo-ends", script);
        (cargo.named(&dir, &guards_one()).unwrap(), cargo.tier(&dir).unwrap())
    };
    let nothing = "echo 'running 0 tests'; echo; echo 'test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 9 filtered out'\n";
    let failed = "echo 'running 2 tests'; echo 'test a::b ... ok'; echo 'test a::guards_one ... FAILED'; echo; echo 'failures:'; echo; echo 'failures:'; echo '    a::guards_one'; echo; echo 'test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out'; exit 101\n";
    assert_eq!(end(ONE_PASSED), (TestEnd::Passed, TestEnd::Passed));
    // One target of the tier may be empty; one that ran a test is enough.
    assert_eq!(end(&format!("{nothing}{ONE_PASSED}")), (TestEnd::Passed, TestEnd::Passed));
    assert_eq!(end(nothing), (TestEnd::NothingRan, TestEnd::NothingRan));
    let both = TestEnd::Failed(vec!["a::guards_one".into()]);
    assert_eq!(end(failed), (both.clone(), both));
    // Cargo stopped before it ran a test, for a lock, a full disk or the linker: nothing is known of the test.
    assert_eq!(end("echo 'error: could not compile' >&2; exit 101\n"), (TestEnd::NothingRan, TestEnd::Failed(vec![])));
    // The test had begun and its process died: an abort is a failure of the test.
    assert_eq!(end("echo 'running 1 test'; kill -9 $$\n"), (TestEnd::Failed(vec![]), TestEnd::Failed(vec![])));
    let (mut slow, dir) = cargo("cargo-slow", "sleep 60\n");
    slow.named_limit = Duration::from_secs(1);
    slow.tier_limit = Duration::from_secs(1);
    assert_eq!((slow.named(&dir, &guards_one()).unwrap(), slow.tier(&dir).unwrap()), (TestEnd::TimedOut, TestEnd::TimedOut));
}

// @spec NC-GYM-CARD-PROOF-370, NC-GYM-CARD-PROOF-374
#[test]
fn cargo_is_called_in_the_copy_with_the_named_test_alone_or_with_the_whole_fast_tier() {
    let (mut cargo, dir) = cargo("cargo-arguments", &format!("pwd >> log; echo \"$*\" >> log; echo \"$CARGO_TARGET_DIR\" >> targets\n{ONE_PASSED}"));
    let copy = dir.join("copy");
    std::fs::create_dir_all(&copy).unwrap();
    cargo.tier(&copy).unwrap();
    cargo.named(&copy, &guards_one()).unwrap();
    cargo.named(&copy, &NamedTest { target: "lib".into(), ..guards_one() }).unwrap();
    cargo.compile(&copy).unwrap().unwrap();
    let log = read(&copy.join("log"));
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines[1], "test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast");
    assert_eq!(lines[3], "test -p nc-gym-card --test proof-kill -- --exact guards_one");
    assert_eq!(lines[5], "test -p nc-gym-card --lib -- --exact guards_one");
    assert_eq!(lines[7], "test -p nc-gym-card -p nc-gym-card-oracle --no-run");
    assert!(lines.iter().step_by(2).all(|pwd| pwd.ends_with("cargo-arguments/copy")), "{log}");
    // With a target directory shared with the workspace, a mutant could stay behind in the user's own build.
    let own = copy.canonicalize().unwrap().join("target").display().to_string();
    assert_eq!(read(&copy.join("targets")).lines().collect::<Vec<_>>(), [own.as_str(); 4]);
}

// @spec NC-GYM-CARD-PROOF-376
#[test]
fn a_copy_that_does_not_compile_is_reported_with_the_first_error() {
    let (mut broken, dir) = cargo("cargo-error", "echo 'warning: dull' >&2; echo 'error[E0308]: mismatched types' >&2; echo 'error: aborting' >&2; exit 101\n");
    assert!(broken.compile(&dir).unwrap().unwrap_err().contains("E0308"));
}

// @spec NC-GYM-CARD-PROOF-377
#[test]
fn a_cargo_that_cannot_be_started_is_not_available() {
    assert!(cargo("cargo-there", "exit 0\n").0.available());
    let missing = scratch("cargo-missing").join("cargo").into_os_string();
    assert!(!ProcessCargo { program: missing, leading: vec![], named_limit: Duration::ZERO, tier_limit: Duration::ZERO }.available());
}

/// A workspace of the two packages without a dependency. `one`, `two` and `three` have a test each.
fn tiny(name: &str) -> PathBuf {
    let root = scratch(name);
    write(&root.join("Cargo.toml"), "[workspace]\nresolver = \"2\"\nmembers = [\"card\", \"oracle\"]\n");
    for (dir, package) in [("card", "nc-gym-card"), ("oracle", "nc-gym-card-oracle")] {
        write(&root.join(dir).join("Cargo.toml"), &format!("[package]\nname = \"{package}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n"));
    }
    write(&root.join("oracle/src/lib.rs"), "#[test]\nfn oracle_runs() {}\n");
    write(&root.join("card/src/lib.rs"), "pub fn one() -> u8 {\n    1\n}\npub fn two() -> u8 {\n    2\n}\npub fn three() -> u8 {\n    3\n}\n");
    write(
        &root.join("card/tests/guards.rs"),
        "use nc_gym_card::*;\n#[test]\nfn first() {\n    assert_eq!(one(), 1);\n}\n#[test]\nfn second() {\n    assert_eq!(two(), 2);\n}\n#[test]\nfn blind() {}\n",
    );
    root
}

// Three mutants, and with a program left over from the first the second would be judged by it: `second` would
// pass on it and the tier would fail.
// @spec NC-GYM-CARD-PROOF-370, NC-GYM-CARD-PROOF-371, NC-GYM-CARD-PROOF-372, NC-GYM-CARD-PROOF-374, NC-GYM-CARD-PROOF-375, NC-GYM-CARD-PROOF-376, NC-GYM-CARD-PROOF-515
#[test]
fn the_real_cargo_builds_each_mutant_and_none_answers_for_another() {
    let from = tiny("real-workspace");
    let copy = scratch("real").join("copy");
    copy_workspace(&from, &copy).unwrap();
    let entry = |id: &str, find: &str, replace: &str, test: &str| {
        format!("mutant {id}\ncovers digest\nfile card/src/lib.rs\ntest nc-gym-card guards {test}\nfind\n|    {find}\nreplace\n|    {replace}\n\n")
    };
    let list = [
        entry("M-KILLED", "1", "10", "first"),
        entry("M-SECOND", "2", "20", "second"),
        entry("M-ELSEWHERE", "1", "11", "blind"),
        entry("M-SURVIVES", "3", "30", "blind"),
        entry("M-NO-RUST", "3", "\"3\"", "blind"),
        entry("M-NO-TEST", "3", "31", "nobody"),
        entry("M-LAST", "2", "21", "second"),
    ];
    let mut cargo = ProcessCargo { program: std::env::var_os("CARGO").unwrap_or("cargo".into()), leading: vec![], named_limit: Duration::from_secs(300), tier_limit: Duration::from_secs(300) };
    let run = run_mutants(&parse(&list.concat()).unwrap(), &copy, &mut cargo).unwrap();
    assert_eq!(run.baseline, Ok(()));
    let killed = Fate::Killed { hang: false };
    let found = fates(&run);
    assert_eq!((found[0].1, found[1].1, found[6].1), (&killed, &killed, &killed), "{run:?}");
    assert_eq!((found[2].1, found[3].1), (&Fate::KilledElsewhere(vec!["first".into()]), &Fate::Survived), "{run:?}");
    assert!(matches!((found[4].1, found[5].1), (Fate::Broken(why), Fate::Broken(_)) if why.contains("E0308")), "{run:?}");
    assert_eq!(cargo.tier(&copy).unwrap(), TestEnd::Passed, "the copy is as it was, its programs included");
    assert!(!from.join("target").exists());
}

// @spec NC-GYM-CARD-PROOF-372, NC-GYM-CARD-PROOF-376
#[test]
#[ignore = "run by hand: builds the workspace once for each mutant"]
fn every_mutant_of_the_list_is_killed_by_the_test_it_names() {
    let copy = scratch("whole-list").join("copy");
    copy_workspace(&workspace(), &copy).unwrap();
    let mut cargo = ProcessCargo::from_env();
    let run = run_mutants(&list(), &copy, &mut cargo).unwrap();
    println!("{}", run.render(&[]));
    assert_eq!(run.exit_code(), 0);
    std::fs::remove_dir_all(copy).unwrap();
}

// ---- The command --------------------------------------------------------------------------------

/// Passes unless the copy holds the first or the second mutant and its own test is asked for.
fn both_guarded() -> String {
    format!(
        "case \"$*\" in\n*guards_one*) grep -q 'one = 2' src/a.rs && {{ echo 'test guards_one ... FAILED'; echo 'test result: FAILED. 0 passed; 1 failed;'; exit 101; }};;\n*guards_two*) grep -q 'two = 3' src/a.rs && {{ echo 'test guards_two ... FAILED'; echo 'test result: FAILED. 0 passed; 1 failed;'; exit 101; }};;\nesac\n{ONE_PASSED}"
    )
}

// @spec NC-GYM-CARD-PROOF-370, NC-GYM-CARD-PROOF-371, NC-GYM-CARD-PROOF-372, NC-GYM-CARD-PROOF-375, NC-GYM-CARD-PROOF-377, NC-GYM-CARD-PROOF-409
#[test]
#[ignore = "needs lanes proof-core, proof-kill"]
fn attack_mutants_exits_0_1_or_2_and_leaves_the_workspace_as_it_was() {
    let text = |out: &std::process::Output| String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let guarded = Small::new("command-guarded", &both_guarded());
    let out = guarded.card_year(&["attack", "mutants"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(read(&guarded.root.join("src/a.rs")), SMALL_SOURCE);
    // The copy is gone; that of a suite with a survivor stays, to look into.
    let copy = |small: &Small| small.root.join("target/tmp/attack-mutants/copy/Cargo.toml").exists();
    assert!(!copy(&guarded));

    let blind = Small::new("command-blind", ONE_PASSED);
    let out = blind.card_year(&["attack", "mutants"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(copy(&blind));
    let unlisted: Vec<String> = text(&out).lines().filter(|l| l.contains("BREAKS.md")).map(str::to_owned).collect();
    assert!(unlisted.iter().any(|l| l.contains("M-ONE")) && !unlisted.iter().any(|l| l.contains("M-TWO")), "{}", text(&out));

    let failing = Small::new("command-failing", "echo 'test x ... FAILED'; echo 'test result: FAILED. 0 passed; 1 failed;'; exit 101\n");
    let out = failing.card_year(&["attack", "mutants"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(!failing.log().contains("guards_"), "no mutant is tried: {}", failing.log());

    let none = Small::new("command-no-cargo", "exit 0\n");
    std::fs::remove_file(none.bin.join("cargo")).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_card-year")).args(["attack", "mutants"]).current_dir(&none.root).env("PATH", &none.bin).env_remove("CARGO").output().unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
}
