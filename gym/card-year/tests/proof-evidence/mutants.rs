// lane: proof-evidence
//! `attack mutants`: the committed list, the runner over a small workspace with a scripted Cargo, and Cargo
//! as a process.

use super::tiers::{rust_files, tests_of};
use super::{executable, read, scratch, workspace, write, Small, ONE_PASSED, SMALL_LIST, SMALL_SOURCE};
use nc_gym_card::proof::check::{check_image, stream_notes, CheckInput, Invariant};
use nc_gym_card::proof::fixtures::Stream;
use nc_gym_card::proof::compare::payments::payment_cases;
use nc_gym_card::proof::digest::sha256;
use nc_gym_card::proof::memory::{run_in_memory, MemoryRun};
use nc_gym_card::proof::mutants::*;
use nc_gym_card::proof::ProofError;
use nc_gym_card::run::{files, run_constants, Topology};
use nc_gym_card::wire::record::{account_open, checkpoint, end_of_stream, payment, tick, to_bytes};
use nc_gym_card::wire::{response, statement_flags, ApprovalSlot, LedgerSlot, Leg, RunConstants, SlotKind, StatementSlot, DAY_NS};
use nc_gym_card::world::{
    manifest_for_edited, Derivation, Manifest, RecordCountChoice, RecordCounts, Rules, WorldCounts, WorldParams, GENERATOR_VERSION,
};
use std::collections::BTreeSet;
use std::ffi::OsString;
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

// @spec NC-GYM-CARD-PROOF-378, NC-GYM-CARD-PROOF-379
#[test]
fn the_list_covers_each_operator_each_settlement_section_each_check_of_run_and_the_harness() {
    assert_eq!(uncovered(&list()), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-378
#[test]
fn the_operators_and_the_sections_5_6_and_6_1_to_6_6_of_the_rules_are_required_and_each_has_an_entry() {
    required_with_an_entry(&["card.edge", "card.network", "card.issuer", "rules-5.6", "rules-6.1", "rules-6.2", "rules-6.3", "rules-6.4", "rules-6.5", "rules-6.6"]);
}

// @spec NC-GYM-CARD-PROOF-1312
#[test]
fn the_operator_of_version_5_and_the_version_a_life_applies_are_required_and_each_has_an_entry() {
    required_with_an_entry(&["card.limit", "applied-version"]);
}

fn required_with_an_entry(words: &[&str]) {
    for word in words {
        assert!(REQUIRED.contains(word), "{word} is not required");
        assert!(!covering(word).is_empty(), "{word} has no entry");
    }
}

/// The checks of `run` by its steps in `proof-design.md` §2.2: the memory and the threads before it generates (1), the
/// directory it is given (2), what the run committed (3, 4), and the files and the export before it prints (5).
// @spec NC-GYM-CARD-PROOF-378
#[test]
fn each_check_of_run_is_required_by_a_word_of_its_own_and_has_an_entry() {
    let words = [
        "run-memory-and-threads",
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
        "run-files-changed",
        "run-export-is-the-last-commit",
    ];
    let required: Vec<&str> = REQUIRED.iter().copied().filter(|word| word.starts_with("run-")).collect();
    assert_eq!(required.iter().collect::<BTreeSet<_>>(), words.iter().collect());
    for word in words {
        assert!(!covering(word).is_empty(), "{word} has no entry");
    }
}

/// The file each word is about; a sweep that plans no fault may be any of them.
fn place(word: &str) -> &'static [&'static str] {
    match word {
        "card.edge" => &["gym/card-year/src/ops/edge.rs"],
        "card.network" | "rules-5.6" => &["gym/card-year/src/ops/network.rs"],
        "card.issuer" | "swapped-decline-codes" => &["gym/card-year/src/ops/issuer.rs"],
        "rules-6.1" | "rules-6.2" | "rules-6.3" | "rules-6.4" | "rules-6.5" | "rules-6.6" | "settlement-with-a-memory" => &["gym/card-year/src/settle/settlement.rs"],
        "card.limit" => &[LIMIT],
        "applied-version" => &[ASSEMBLE],
        "digest" => &["gym/card-year/src/proof/digest.rs"],
        "harness-probe-never-kills" => &["gym/card-year/src/proof/probe.rs"],
        "harness-parent-skips-resume-check" | "harness-restart-deletes-savepoint" => &["gym/card-year/src/proof/parent.rs"],
        "harness-comparison-always-equal" => &["gym/card-year/src/proof/compare.rs"],
        "harness-sweep-plans-no-fault" => &["gym/card-year/src/proof/sim.rs", "gym/card-year/src/proof/power.rs", "gym/card-year/src/proof/barriers.rs"],
        "storage-syncs-ignored" => &["gym/card-year/src/proof/power/model.rs"],
        "report-late-fee" => &[REPORT],
        "run-files-changed" | "run-export-is-the-last-commit" => &["gym/card-year/src/proof/run_cmd/vouch.rs"],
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
            if rows().any(|row| !stands_alone(row.case) && killer(row.case) == *test) {
                // Judged by `every_case_the_list_names_is_a_test_that_runs`.
                continue;
            }
            let found: Vec<bool> = target_sources(&test.target).iter().flat_map(|s| tests_of(s)).filter(|(n, _, _)| n == name).map(|(_, ignored, _)| ignored).collect();
            assert_eq!(found, [false], "{}: {} {} is no single test that runs", m.id, test.target, test.name);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-380
#[test]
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
fn the_invariants_hold_over_a_stream_with_both_decline_codes() {
    let stream = Stream::load("hostile-short", &scratch("both-codes")).unwrap();
    let constants = run_constants(&stream.manifest).unwrap();
    let run = run_in_memory(&stream.manifest, stream.records.clone(), &Topology::default(), true).unwrap();
    let ingress = std::fs::read(stream.dir.join(files::INGRESS)).unwrap();
    let notes = stream_notes(&mut ingress.as_slice(), &constants).unwrap();
    let (mut evaluated, mut previous) = (BTreeSet::new(), None);
    for (_, image) in &run.images {
        let report = check_image(&CheckInput {
            constants: &constants,
            well_formed: false,
            header: &image.header,
            slots: &image.slots,
            clean: notes.barriers.get(&(image.header.ingress_record_offset - 1)).map(|b| b.clean),
            egress: Some(&run.egress),
            previous,
            notes: Some(&notes),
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

// ---- The mutants of the design's tables ------------------------------------------------------------------------

const EDGE: &str = "gym/card-year/src/ops/edge.rs";
const NETWORK: &str = "gym/card-year/src/ops/network.rs";
const LIMIT: &str = "gym/card-year/src/ops/limit.rs";
const ISSUER: &str = "gym/card-year/src/ops/issuer.rs";
const ASSEMBLE: &str = "gym/card-year/src/run/assemble.rs";
const SETTLEMENT: &str = "gym/card-year/src/settle/settlement.rs";
const REPORT: &str = "gym/card-year/src/proof/report_cmd.rs";
/// The kill schedule over F0, a case of `attack kills`.
const F0_AIMED: &str = "F0-aimed";
/// The kill schedule over L26, a case of `attack kills`.
const L26_AIMED: &str = "L26-aimed";
/// The kill schedule over Y1, a case of `attack kills`.
const Y1_AIMED: &str = "Y1-aimed";
/// Two tests that the design names by what they do; they are no case of a suite.
const SINGLE_STEPS: &str = "the test of single steps in §9.6";
const ASSEMBLED_CHAIN: &str = "the test on the assembled chain in §9.7";

/// A row of a table of mutants in `proof-design.md` §11.2.
struct Row {
    /// The id of the entry.
    id: &'static str,
    /// The operator or the section of the rules in which the defect is planted.
    covers: &'static str,
    file: &'static str,
    /// The case that has to catch it, as `attack oracle --case` names it.
    case: &'static str,
    /// Texts the fragment holds.
    find: &'static [&'static str],
    /// A text the replacement holds, and one it does not: together the defect of this row and not another one that
    /// the same case would catch.
    with: &'static str,
    without: &'static str,
}

/// The table of the payment mutants in its order.
#[rustfmt::skip]
const PAYMENT_MUTANTS: [Row; 24] = [
    Row { id: "M-PAY-AT-VERSION-1", covers: "card.edge", file: EDGE, case: "P1-at-version-1",
        find: &["RecordKind::from_code", "rules_version()"],
        with: "RecordKind::from_code(rec.category_code, 2)", without: "rules_version()" },
    Row { id: "M-PAY-NEXT-KEPT", covers: "rules-5.6", file: NETWORK, case: "P10",
        find: &["ledger.set_payment_next(number.wrapping_add(1));"],
        with: "", without: "set_payment_next" },
    Row { id: "M-PAY-ANY-NUMBER", covers: "rules-5.6", file: NETWORK, case: "P11",
        find: &["number >= ledger.payment_next()"],
        with: "", without: "payment_next()" },
    Row { id: "M-PAY-WINDOW-KEPT", covers: "rules-6.5", file: SETTLEMENT, case: "P10",
        find: &["ledger.set_payments_window(0, self.k.rules_version());"],
        with: "", without: "set_payments_window" },
    Row { id: "M-PAY-WINDOW-32-BITS", covers: "rules-5.6", file: NETWORK, case: "P14",
        find: &["ledger.set_payments_window("],
        with: "(ledger.payments_window(rules_version) as u32).wrapping_add(rec.primary_value as u32)", without: "as u64" },
    Row { id: "M-PAY-CREDIT-AFTER-CLOSE", covers: "rules-6.1", file: SETTLEMENT, case: "P6",
        find: &["self.credit_payments(account);", "self.close_day(day);"],
        with: "self.credit_payments(account);\n            }\n            self.derive_open_to_buy(account);", without: "self.credit_payments(account);\n            }\n        }\n        for day" },
    Row { id: "M-PAY-BALANCE-KEPT", covers: "rules-6.5", file: SETTLEMENT, case: "P9",
        find: &["ledger.set_posted_balance(", ".wrapping_sub(paid)"],
        with: "", without: "set_posted_balance" },
    Row { id: "M-PAY-DUE-BEFORE-CREDIT", covers: "rules-6.1", file: SETTLEMENT, case: "P1",
        find: &["self.credit_payments(account);", "self.test_due_day(day);"],
        with: "self.test_due_day(day);\n            }\n            for account in 0..self.k.accounts() {\n                self.credit_payments(account);", without: "self.close_day" },
    Row { id: "M-PAY-EQUAL-IS-MISSED", covers: "rules-6.5", file: SETTLEMENT, case: "P1",
        find: &["ledger.cycle_payments() < i64::from(statement.minimum_due())"],
        with: "ledger.cycle_payments() <= i64::from(statement.minimum_due())", without: "cycle_payments() < " },
    Row { id: "M-PAY-MINIMUM-CENT-HIGH", covers: "rules-6.5", file: SETTLEMENT, case: "P1",
        find: &[".min(MAX_AMOUNT) as u32"],
        with: ".min(MAX_AMOUNT) as u32 + 1", without: "- 1" },
    Row { id: "M-PAY-MINIMUM-CENT-LOW", covers: "rules-6.5", file: SETTLEMENT, case: "P3",
        find: &[".min(MAX_AMOUNT) as u32"],
        with: ".min(MAX_AMOUNT) as u32 - 1", without: "+ 1" },
    Row { id: "M-PAY-NEVER-MARKED", covers: "rules-6.5", file: SETTLEMENT, case: "P0",
        find: &["ledger.set_past_due(ACCOUNT_IS_PAST_DUE);"],
        with: "", without: "ACCOUNT_IS_PAST_DUE" },
    Row { id: "M-PAY-LATE-CLEARS-MARK", covers: "rules-6.5", file: SETTLEMENT, case: "P2",
        find: &["ledger.set_payments_window(0, self.k.rules_version());"],
        with: "ledger.set_payments_window(0, self.k.rules_version());\n        ledger.set_past_due(0);", without: "ACCOUNT_IS_PAST_DUE" },
    Row { id: "M-PAY-MARK-NOT-MOVED", covers: "rules-6.4", file: SETTLEMENT, case: "P0",
        find: &["statement.set_flags(", "ledger.set_past_due(0);"],
        with: "ledger.set_cycle_payments(0);", without: "past_due" },
    Row { id: "M-PAY-CYCLE-KEPT", covers: "rules-6.4", file: SETTLEMENT, case: "P6",
        find: &["ledger.set_cycle_payments(0);"],
        with: "", without: "set_cycle_payments" },
    Row { id: "M-PAY-CREDIT-BALANCE-CUT", covers: "rules-6.5", file: SETTLEMENT, case: "P9",
        find: &["ledger.set_posted_balance(", ".wrapping_sub(paid)"],
        with: ".wrapping_sub(paid).max(0)", without: ".min(" },
    Row { id: "M-PAY-NEGATIVE-MINIMUM", covers: "rules-6.5", file: SETTLEMENT, case: "P9",
        find: &["if balance <= 0 {"],
        with: "if balance == 0 {", without: "<=" },
    Row { id: "M-PAY-DUE-DAY-LATE", covers: "rules-6.5", file: SETTLEMENT, case: "P0",
        find: &["statement.due_day() == day"],
        with: "statement.due_day() + 1 == day", without: "due_day() == day" },
    Row { id: "M-PAY-NO-PERCENTAGE", covers: "rules-6.5", file: SETTLEMENT, case: "P15",
        find: &["(balance / MINIMUM_PAYMENT_DIVISOR + i64::from(late_fee)).max(MINIMUM_PAYMENT_FLOOR)"],
        with: "MINIMUM_PAYMENT_FLOOR", without: "MINIMUM_PAYMENT_DIVISOR" },
    Row { id: "M-PAY-MINIMUM-NOT-CAPPED", covers: "rules-6.5", file: SETTLEMENT, case: "P17",
        find: &[".min(balance)"],
        with: "", without: "min(balance)" },
    Row { id: "M-PAY-ANY-SLOT-KIND", covers: "card.edge", file: EDGE, case: "P1-statement-slot",
        find: &["slots(SlotKind::Ledger).contains(&domain)"],
        with: "", without: "SlotKind::Ledger" },
    Row { id: "M-PAY-ANY-ACCOUNT-SLOT", covers: "card.edge", file: EDGE, case: "P1-account-slot-2",
        find: &["payment.account_slot()", "!= domain"],
        with: "", without: "account_slot()" },
    Row { id: "M-PAY-ANY-NUMBER-65535", covers: "card.edge", file: EDGE, case: "P1-number-65535",
        find: &["payment.payment_number() <= MAX_PAYMENT_NUMBER", "payment.reserved_is_zero()"],
        with: "payment.reserved_is_zero()", without: "payment_number()" },
    Row { id: "M-PAY-ANY-PAYLOAD", covers: "card.edge", file: EDGE, case: "P1-byte-70",
        find: &["payment.payment_number() <= MAX_PAYMENT_NUMBER", "payment.reserved_is_zero()"],
        with: "payment.payment_number() <= MAX_PAYMENT_NUMBER", without: "reserved_is_zero()" },
];

/// The table of the mutants of the late fee, in its order.
#[rustfmt::skip]
const FEE_MUTANTS: [Row; 21] = [
    Row { id: "M-FEE-FIVE-CYCLES", covers: "rules-6.6", file: SETTLEMENT, case: "F2",
        find: &["current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current"],
        with: "saturating_sub(u32::from(LATE_FEE_CYCLES) - 1)..current", without: "+ 1" },
    Row { id: "M-FEE-SEVEN-CYCLES", covers: "rules-6.6", file: SETTLEMENT, case: "F3",
        find: &["current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current"],
        with: "saturating_sub(u32::from(LATE_FEE_CYCLES) + 1)..current", without: "- 1" },
    Row { id: "M-FEE-ACCOUNT-BEFORE", covers: "rules-6.6", file: SETTLEMENT, case: "F16",
        find: &["current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current", "self.statement(account, cycle).late_fee()"],
        with: "self.statement(account - 1, ", without: "saturating_sub" },
    Row { id: "M-FEE-NO-CAP", covers: "rules-6.6", file: SETTLEMENT, case: "F4",
        find: &["u32::from(amount).min(self.statement(account, current - 1).minimum_due()) as u16"],
        with: "let fee = amount;", without: "minimum_due" },
    Row { id: "M-FEE-CAP-IS-UNPAID-PART", covers: "rules-6.6", file: SETTLEMENT, case: "F6",
        find: &["u32::from(amount).min(self.statement(account, current - 1).minimum_due()) as u16"],
        with: "minimum_due() - ledger.cycle_payments() as u32", without: "let fee = amount;" },
    Row { id: "M-FEE-AMOUNTS-EXCHANGED", covers: "rules-6.6", file: SETTLEMENT, case: "F0",
        find: &["amounts.amount(before.any("],
        with: "amounts.amount(!before.any(", without: "PAST_DUE" },
    Row { id: "M-FEE-FROM-THE-MARKS", covers: "rules-6.6", file: SETTLEMENT, case: "F14",
        find: &["self.statement(account, cycle).late_fee() != 0"],
        with: "self.statement(account, cycle).flags() & statement_flags::PAST_DUE != 0", without: "late_fee()" },
    Row { id: "M-FEE-ONLY-FIRST-COUNTS", covers: "rules-6.6", file: SETTLEMENT, case: "F2",
        find: &["self.statement(account, cycle).late_fee() != 0"],
        with: "self.statement(account, cycle).late_fee() == amounts.first", without: "amounts.repeat" },
    Row { id: "M-FEE-CAPPED-NOT-COUNTED", covers: "rules-6.6", file: SETTLEMENT, case: "F15",
        find: &["self.statement(account, cycle).late_fee() != 0"],
        with: "[amounts.first, amounts.repeat].contains(&self.statement(account, cycle).late_fee())", without: "== amounts.first" },
    Row { id: "M-FEE-AFTER-CLOSE", covers: "rules-6.1", file: SETTLEMENT, case: "F12",
        find: &["self.test_due_day(day);", "self.close_day(day);"],
        with: "postponed.push((account, fee));", without: "closing" },
    Row { id: "M-FEE-IS-A-PURCHASE", covers: "rules-6.6", file: SETTLEMENT, case: "F0",
        find: &["ledger.set_cycle_late_fee(fee);"],
        with: "ledger.set_cycle_purchases(ledger.cycle_purchases().wrapping_add(i64::from(fee)));", without: "set_cycle_purchase_count" },
    Row { id: "M-FEE-CLEARED-AFTER-THE-STEP", covers: "rules-6.4", file: SETTLEMENT, case: "F17",
        find: &["self.test_due_day(day);", "self.close_day(day);"],
        with: "self.ledger(account).set_cycle_late_fee(0);", without: "postponed" },
    Row { id: "M-FEE-DUE-TESTS-FIRST", covers: "rules-6.1", file: SETTLEMENT, case: "F18",
        find: &["self.test_due_day(day);", "self.close_day(day);"],
        with: "self.test_due_day(day);\n            }\n        }\n        for day in closed.start..closed.end {\n            self.close_day(day);", without: "set_cycle_late_fee" },
    Row { id: "M-FEE-NOT-IN-MINIMUM", covers: "rules-6.5", file: SETTLEMENT, case: "F0",
        find: &["(balance / MINIMUM_PAYMENT_DIVISOR + i64::from(late_fee))"],
        with: "(balance / MINIMUM_PAYMENT_DIVISOR)", without: "i64::from(late_fee)" },
    Row { id: "M-FEE-AT-VERSION-2", covers: "rules-6.6", file: SETTLEMENT, case: "P0",
        find: &["if let Some(amounts) = self.k.late_fees() {"],
        with: "unwrap_or(LateFees { first: 3_000, repeat: 4_100 })", without: "if let" },
    Row { id: "M-FEE-MEMORY", covers: "rules-6.6", file: SETTLEMENT, case: F0_AIMED,
        find: &["let mut before = ", "self.statement(account, cycle).late_fee() != 0", "ledger.set_cycle_late_fee(fee);"],
        with: "static CHARGED: ", without: "late_fee() != 0" },
    Row { id: "M-FEE-YEAR-OF-DUE-DAY", covers: "report-late-fee", file: REPORT, case: "F19",
        find: &["of_year.entry(civil(s.closing_day()).year)"],
        with: "of_year.entry(civil(s.due_day()).year)", without: "closing_day" },
    Row { id: "M-FEE-ALL-YEARS", covers: "report-late-fee", file: REPORT, case: "F11",
        find: &["of_year.entry(civil(s.closing_day()).year)"],
        with: "of_year.entry(0)", without: "civil" },
    Row { id: "M-FEE-ALL-ACCOUNTS", covers: "report-late-fee", file: REPORT, case: "F16",
        find: &["*this_year += u64::from(s.late_fee());"],
        with: "constants.accounts()", without: "statement(account," },
    Row { id: "M-FEE-CAP-16-BITS", covers: "rules-6.6", file: SETTLEMENT, case: "wide-minimum",
        find: &["u32::from(amount).min(self.statement(account, current - 1).minimum_due()) as u16"],
        with: "minimum_due() as u16", without: "as i16" },
    Row { id: "M-FEE-SIGNED", covers: "rules-6.6", file: SETTLEMENT, case: "wide-amount",
        find: &["u32::from(amount).min(self.statement(account, current - 1).minimum_due()) as u16", "i64::from(fee)"],
        with: "i64::from(amount as i16)", without: "u32::from(amount)" },
];

/// The table of the mutants of payments out of turn, in its order.
#[rustfmt::skip]
const OWED_MUTANTS: [Row; 14] = [
    Row { id: "M-OWED-IS-MONEY", covers: "rules-6.5", file: SETTLEMENT, case: "T7",
        find: &["ledger.payments_window(self.k.rules_version()) as i64"],
        with: "ledger.payments_window(2) as i64", without: "rules_version" },
    Row { id: "M-OWED-CLEARED-BY-STEP", covers: "rules-6.5", file: SETTLEMENT, case: "T7",
        find: &["ledger.set_payments_window(0, self.k.rules_version());"],
        with: "ledger.set_payments_window(0, 2);", without: "rules_version" },
    Row { id: "M-OWED-REACH-OF-FOUR", covers: "rules-5.6", file: NETWORK, case: "T2",
        find: &["below > OWED_NUMBERS + 1"],
        with: "below > OWED_NUMBERS {", without: "+" },
    Row { id: "M-OWED-SIXTH-TAKEN", covers: "rules-5.6", file: NETWORK, case: "T2",
        find: &["below < 2 || below > OWED_NUMBERS + 1", "return false;"],
        with: "return below == OWED_NUMBERS + 2;", without: "return false;" },
    Row { id: "M-OWED-BIT-KEPT", covers: "rules-5.6", file: NETWORK, case: "T10",
        find: &["ledger.set_payments_owed(owed & !bit);"],
        with: "true", without: "set_payments_owed" },
    Row { id: "M-OWED-LOWERS-NEXT", covers: "rules-5.6", file: NETWORK, case: "T1",
        find: &["ledger.set_payments_owed(owed & !bit);"],
        with: "ledger.set_payment_next(number);", without: "wrapping_add" },
    Row { id: "M-OWED-DO-NOT-MOVE", covers: "rules-5.6", file: NETWORK, case: "T4",
        find: &["u32::from(owed) << (n + 1) | ((1 << n) - 1)"],
        with: "u32::from(owed) | ((1 << n) - 1)", without: "<< (n + 1)" },
    Row { id: "M-OWED-FORGOTTEN", covers: "rules-5.6", file: NETWORK, case: "T5",
        find: &["u32::from(owed) << (n + 1) | ((1 << n) - 1)"],
        with: "((1 << n) - 1)", without: "u32::from(owed)" },
    Row { id: "M-OWED-NOT-MARKED", covers: "rules-5.6", file: NETWORK, case: "T1",
        find: &["u32::from(owed) << (n + 1) | ((1 << n) - 1)"],
        with: "u32::from(owed) << (n + 1)", without: "((1 << n) - 1)" },
    Row { id: "M-OWED-HIGHEST-MARKED", covers: "rules-5.6", file: NETWORK, case: "T5",
        find: &["u32::from(owed) << (n + 1) | ((1 << n) - 1)"],
        with: "u32::from(owed) << (n + 1) | ((1 << (n + 1)) - 1)", without: "((1 << n) - 1)" },
    Row { id: "M-OWED-MEMORY", covers: "card.network", file: NETWORK, case: "T8",
        find: &["ledger.set_payments_owed(owed_after(", "!take_owed(&mut ledger, number)"],
        with: "static OWED: ", without: "rules_version < 3" },
    Row { id: "M-OWED-AT-VERSION-2", covers: "rules-5.6", file: NETWORK, case: "P11",
        find: &["rules_version < 3 || !take_owed(&mut ledger, number)"],
        with: "rules_version >= 3 && !take_owed(&mut ledger, number)", without: "||" },
    Row { id: "M-OWED-REPORT-FIRST", covers: "report-late-fee", file: REPORT, case: "F0",
        find: &["amounts.first.max(amounts.repeat)"],
        with: "amounts.first", without: "amounts.repeat" },
    Row { id: "M-OWED-REPORT-REPEAT", covers: "report-late-fee", file: REPORT, case: "F22",
        find: &["amounts.first.max(amounts.repeat)"],
        with: "amounts.repeat", without: "amounts.first" },
];

/// The table of the mutants of the expiry, in its order.
#[rustfmt::skip]
const HOLD_MUTANTS: [Row; 24] = [
    Row { id: "M-HOLD-NEVER-ENDS", covers: "rules-6.1", file: SETTLEMENT, case: "L1",
        find: &["self.end_holds(account, hold_days);"],
        with: "let _ = hold_days;", without: "end_holds" },
    Row { id: "M-HOLD-AT-VERSION-3", covers: "rules-6.1", file: SETTLEMENT, case: "L21",
        find: &["(closed.is_empty(), self.k.hold_days())"],
        with: "(self.k.rules_version() == 3).then_some(7)", without: ">= 4" },
    Row { id: "M-HOLD-END-EXCLUSIVE", covers: "rules-6.1", file: SETTLEMENT, case: "L2",
        find: &[">= term"],
        with: "> term", without: ">=" },
    Row { id: "M-HOLD-FROM-REQUEST", covers: "rules-6.1", file: SETTLEMENT, case: "L23",
        find: &["i64::from(second) - i64::from(approval.settled_s())"],
        with: "i64::from(second) - i64::from(approval.request_s())", without: "settled_s" },
    Row { id: "M-HOLD-AT-ANY-STEP", covers: "rules-6.1", file: SETTLEMENT, case: "L25",
        find: &["if let (false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days()) {"],
        with: "if let Some(hold_days) = self.k.hold_days() {", without: "closed" },
    Row { id: "M-HOLD-TERM-OF-7", covers: "rules-6.1", file: SETTLEMENT, case: "L20",
        find: &["i64::from(hold_days) * i64::from(DAY_S)"],
        with: "7 * i64::from(DAY_S)", without: "i64::from(hold_days)" },
    Row { id: "M-HOLD-BEFORE-POSTING", covers: "rules-6.1", file: SETTLEMENT, case: "L4",
        find: &["self.settle_approvals(account, ", "self.end_holds(account, hold_days);"],
        with: "approval.state() == state::OPEN && i64::from(second) - i64::from(approval.settled_s()) >= term", without: "self.end_holds" },
    Row { id: "M-HOLD-END-OF-CLOSED-DAY", covers: "rules-6.1", file: SETTLEMENT, case: "L31",
        find: &["i64::from(second) - i64::from(approval.settled_s())"],
        with: "i64::from(second / DAY_S * DAY_S) - i64::from(approval.settled_s())", without: "i64::from(second) -" },
    Row { id: "M-HOLD-ONE-PER-STEP", covers: "rules-6.1", file: SETTLEMENT, case: "L31",
        find: &["approval.set_state(state::EXPIRED);", "approval.set_settled_s(second);"],
        with: "approval.set_settled_s(second);\n                break;", without: "over" },
    Row { id: "M-HOLD-FIRST-WITHIN-TERM", covers: "rules-6.1", file: SETTLEMENT, case: "L32",
        find: &["if over && !is_due(&approval) {"],
        with: "if approval.state() == state::OPEN && !over {\n                break;", without: "set_settled_s" },
    Row { id: "M-HOLD-MIDNIGHT-WRITTEN", covers: "rules-6.1", file: SETTLEMENT, case: "L10",
        find: &["approval.set_state(state::EXPIRED);", "approval.set_settled_s(second);"],
        with: "approval.set_settled_s(second / DAY_S * DAY_S);", without: "set_settled_s(second)" },
    Row { id: "M-HOLD-LATE-KEEPS-SECOND", covers: "rules-6.3", file: SETTLEMENT, case: "L5",
        find: &["if confirmed || posted {", "approval.set_settled_s(second);"],
        with: "if approval.state() != state::EXPIRED {", without: "set_settled_s(0)" },
    Row { id: "M-HOLD-LATE-NOT-COUNTED", covers: "rules-6.3", file: SETTLEMENT, case: "L5",
        find: &["ledger.set_cycle_purchase_count(ledger.cycle_purchase_count().wrapping_add(1));"],
        with: "if approval.state() != state::EXPIRED {", without: "set_cycle_purchases" },
    Row { id: "M-HOLD-ONLY-NAMED", covers: "rules-6.1", file: SETTLEMENT, case: "L1",
        find: &["self.settle_approvals(account, (window.start..window.end).chain(beside), &mut settled);", "self.end_holds(account, hold_days);"],
        with: "for n in named {", without: "self.end_holds" },
    Row { id: "M-HOLD-SECOND-KEPT", covers: "rules-6.1", file: SETTLEMENT, case: "L1",
        find: &["approval.set_state(state::EXPIRED);", "approval.set_settled_s(second);"],
        with: "approval.set_state(state::EXPIRED);", without: "set_settled_s" },
    Row { id: "M-HOLD-NOT-RELEASED", covers: "rules-6.1", file: SETTLEMENT, case: "L1",
        find: &["ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(released));"],
        with: "", without: "set_confirmed_holds" },
    Row { id: "M-HOLD-AFTER-OPEN-TO-BUY", covers: "rules-6.1", file: SETTLEMENT, case: "L11",
        find: &["self.end_holds(account, hold_days);", "self.derive_open_to_buy(account);"],
        with: "self.derive_open_to_buy(account);\n            if let (false, Some(hold_days))", without: "self.credit_payments(account);\n            }\n            if let (false" },
    Row { id: "M-HOLD-LATE-NOT-POSTED", covers: "rules-6.3", file: SETTLEMENT, case: "L5",
        find: &["state::EXPIRED if rules_version >= 4 => {"],
        with: "return false;", without: "set_posted" },
    Row { id: "M-HOLD-LATE-CAPPED", covers: "rules-6.3", file: SETTLEMENT, case: "L27",
        find: &["let posted = post(&mut approval, &mut ledger, self.k.rules_version());"],
        with: "self.auth(account).open_to_buy().clamp(0, ", without: "set_flags" },
    Row { id: "M-HOLD-LATE-CLEARS", covers: "rules-6.3", file: SETTLEMENT, case: "L5",
        find: &["approval.set_flags(flags::AFTER_END | over);"],
        with: "approval.set_state(state::CLEARED);", without: "set_hold" },
    Row { id: "M-HOLD-LATE-UNMARKED", covers: "rules-6.3", file: SETTLEMENT, case: "L5",
        find: &["approval.set_flags(flags::AFTER_END | over);"],
        with: "approval.set_flags(over);", without: "AFTER_END" },
    Row { id: "M-HOLD-LATE-OVER-UNMARKED", covers: "rules-6.3", file: SETTLEMENT, case: "L7",
        find: &["flags::OVER_CLEARED", "approval.set_flags(flags::AFTER_END | over);"],
        with: "approval.set_flags(flags::AFTER_END);", without: "OVER_CLEARED" },
    Row { id: "M-HOLD-LATE-RELEASES-AGAIN", covers: "rules-6.3", file: SETTLEMENT, case: "L12",
        find: &["approval.set_flags(flags::AFTER_END | over);"],
        with: "ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.request_amount())));", without: "set_state" },
    Row { id: "M-HOLD-MEMORY", covers: "rules-6.1", file: SETTLEMENT, case: L26_AIMED,
        find: &["self.end_holds(account, hold_days);"],
        with: "static ENDS: ", without: "self.end_holds" },
];

/// The table of the mutants of the request limit, in its order.
#[rustfmt::skip]
const LIMIT_MUTANTS: [Row; 39] = [
    Row { id: "M-LIMIT-BELOW-WINDOW", covers: "card.limit", file: LIMIT, case: "K14",
        find: &["if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {"],
        with: "window_base()) {\n            return WITHIN_LIMIT;", without: ">=" },
    Row { id: "M-LIMIT-BEYOND-LOG", covers: "card.limit", file: LIMIT, case: "K11",
        find: &["if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {"],
        with: "window_base()) + 16 {\n            return WITHIN_LIMIT;", without: "n < u64::from(AuthSlot" },
    Row { id: "M-LIMIT-TAKEN-ENTRY", covers: "card.limit", file: LIMIT, case: "K10",
        find: &["let mut auth = AuthSlot(slot);", "return WITHIN_LIMIT;"],
        with: "auth.request_limit() == 0 || taken {", without: "with_owned" },
    Row { id: "M-LIMIT-NOT-OPEN", covers: "card.limit", file: LIMIT, case: "K6",
        find: &["if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {"],
        with: ".status() != 1 {\n            return WITHIN_LIMIT;", without: "window_base" },
    Row { id: "M-LIMIT-WRONG-ISSUER", covers: "card.limit", file: LIMIT, case: "K3",
        find: &["if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {"],
        with: "rec.op_scratch[1] != 1 {\n            return WITHIN_LIMIT;", without: "with_owned" },
    Row { id: "M-LIMIT-AMOUNT", covers: "card.limit", file: LIMIT, case: "K3",
        find: &["if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {"],
        with: ".open_to_buy() {\n            return WITHIN_LIMIT;", without: "op_scratch" },
    Row { id: "M-LIMIT-NEXT-STAYS", covers: "card.limit", file: LIMIT, case: "K1",
        find: &["auth.set_limit_next((n as u16).wrapping_add(1));", "return REFUSED_BY_LIMIT;"],
        with: "return REFUSED_BY_LIMIT;\n        }\n        auth.set_limit_next(", without: "auth.set_limit_next((n as u16).wrapping_add(1));\n        if" },
    Row { id: "M-LIMIT-NEXT-IS-NUMBER", covers: "card.limit", file: LIMIT, case: "K1",
        find: &["auth.set_limit_next((n as u16).wrapping_add(1));"],
        with: "auth.set_limit_next(n as u16);", without: "wrapping_add" },
    Row { id: "M-LIMIT-OVERTAKEN-COUNTED", covers: "card.limit", file: LIMIT, case: "K8",
        find: &["if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {", "auth.set_limit_next((n as u16).wrapping_add(1));"],
        with: "auth.limit_next().max(", without: "n < " },
    Row { id: "M-LIMIT-OVERTAKEN-FREE", covers: "card.limit", file: LIMIT, case: "K8",
        find: &["if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {"],
        with: "if n < u64::from(auth.limit_next()) {\n            return WITHIN_LIMIT;", without: "set_" },
    Row { id: "M-LIMIT-OVERTAKEN-USES-ONE", covers: "card.limit", file: LIMIT, case: "K7",
        find: &["if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {"],
        with: "auth.set_cycle_requests(auth.cycle_requests() + 1);", without: "WITHIN_LIMIT" },
    Row { id: "M-LIMIT-LEFT-OUT-COUNTED", covers: "card.limit", file: LIMIT, case: "K9",
        find: &["auth.set_limit_next((n as u16).wrapping_add(1));", "auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));"],
        with: "wrapping_add(1 + passed_over)", without: "max(" },
    Row { id: "M-LIMIT-ONE-MORE", covers: "card.limit", file: LIMIT, case: "K1",
        find: &["auth.cycle_requests() >= auth.request_limit()"],
        with: "auth.cycle_requests() > auth.request_limit()", without: ">=" },
    Row { id: "M-LIMIT-CLOSE-CLEARS-NEXT", covers: "rules-6.4", file: SETTLEMENT, case: "K21",
        find: &["self.auth(account).set_cycle_requests(0);"],
        with: "self.auth(account).set_limit_next(0);", without: "set_request_limit" },
    Row { id: "M-LIMIT-CLOSE-CLEARS-LIMIT", covers: "rules-6.4", file: SETTLEMENT, case: "K21",
        find: &["self.auth(account).set_cycle_requests(0);"],
        with: "self.auth(account).set_request_limit(0);", without: "set_limit_next" },
    Row { id: "M-LIMIT-NEVER-RESET", covers: "rules-6.4", file: SETTLEMENT, case: "K21",
        find: &["if self.k.rules_version() >= 5 {"],
        with: "", without: "set_cycle_requests" },
    Row { id: "M-LIMIT-FIRST-OF-MONTH", covers: "rules-6.4", file: SETTLEMENT, case: "K22",
        find: &["let auth = self.auth(account);", "self.cut_statement(account, day, due_day(day_of(self.now), day_of_month));"],
        with: "dom(day + 1) == 1 {\n                auth.set_cycle_requests(0);", without: "set_limit_next" },
    Row { id: "M-LIMIT-EVERY-DAY", covers: "rules-6.4", file: SETTLEMENT, case: "K18",
        find: &["self.derive_open_to_buy(account);"],
        with: "!closed.is_empty() && self.k.rules_version() >= 5 {\n                self.auth(account).set_cycle_requests(0);", without: "dom(" },
    Row { id: "M-LIMIT-EVERY-ACCOUNT", covers: "rules-6.4", file: SETTLEMENT, case: "K25",
        find: &["self.auth(account).set_cycle_requests(0);"],
        with: "self.auth(other).set_cycle_requests(0);", without: "self.auth(account)" },
    Row { id: "M-LIMIT-SET-AGAIN", covers: "card.limit", file: LIMIT, case: "K19",
        find: &["if auth.request_limit() == 0 {"],
        with: "auth.set_request_limit(rec.primary_value as u16);", without: "if " },
    Row { id: "M-LIMIT-SET-AGAIN-CLEARS-COUNT", covers: "card.limit", file: LIMIT, case: "K19",
        find: &["if auth.request_limit() == 0 {"],
        with: "} else {\n        auth.set_cycle_requests(0);", without: "set_limit_next" },
    Row { id: "M-LIMIT-SET-NEEDS-OPEN", covers: "card.limit", file: LIMIT, case: "K6",
        find: &["if auth.request_limit() == 0 {"],
        with: ".status() == 1 {\n        auth.set_request_limit(", without: "else" },
    Row { id: "M-LIMIT-SET-AGAIN-REJECTED", covers: "card.limit", file: LIMIT, case: "K19",
        find: &["(Some(RecordKind::LimitSet), Some(_)) => set_limit(rec, slot),"],
        with: "AuthSlot(slot).request_limit() != 0 => return nanocrick::REJECT", without: "== 0" },
    Row { id: "M-LIMIT-COUNTS-THE-WINDOW", covers: "card.limit", file: LIMIT, case: "K5",
        find: &["match (RecordKind::from_code(rec.category_code, self.constants.rules_version()), account) {"],
        with: "AuthSlot(slot).set_cycle_requests(before.min(", without: "set_limit_next" },
    Row { id: "M-LIMIT-NEXT-FROM-WINDOW", covers: "card.limit", file: LIMIT, case: "K14",
        find: &["if auth.request_limit() == 0 {"],
        with: "auth.set_limit_next(AuthSlot(slot.with_owned(u64::MAX)).window_next());", without: "set_cycle_requests" },
    Row { id: "M-LIMIT-BEFORE-ROUTE", covers: "card.issuer", file: ISSUER, case: "K4",
        find: &["if rec.op_scratch[ROUTE_SCRATCH] != ROUTE_AGREES {", "return response::DECLINED_LIMIT;"],
        with: "return response::DECLINED_LIMIT;\n    }\n    if rec.op_scratch[ROUTE_SCRATCH]", without: "DECLINED_FUNDS" },
    Row { id: "M-LIMIT-BEFORE-OPEN", covers: "card.issuer", file: ISSUER, case: "K6",
        find: &["if auth.status() != ACCOUNT_IS_OPEN {", "return response::DECLINED_LIMIT;"],
        with: "return response::DECLINED_LIMIT;\n    }\n    if auth.status()", without: "ROUTE_SCRATCH" },
    Row { id: "M-LIMIT-AFTER-FUNDS", covers: "card.issuer", file: ISSUER, case: "K4",
        find: &["if rules_version >= 5 && rec.op_scratch[LIMIT_SCRATCH] != WITHIN_LIMIT {", "return response::DECLINED_FUNDS;"],
        with: "return response::DECLINED_FUNDS;\n    }\n    if rules_version >= 5", without: "DECLINED_NOT_OPEN" },
    Row { id: "M-LIMIT-REFUSED-NOT-LOGGED", covers: "card.issuer", file: ISSUER, case: "K1",
        find: &["auth.set_decision_log(with_log_entry(log, entry, code));"],
        with: "if code == response::DECLINED_LIMIT {\n            return DROP;", without: "set_window_next" },
    Row { id: "M-LIMIT-REFUSED-KEEPS-WINDOW", covers: "card.issuer", file: ISSUER, case: "K1",
        find: &["auth.set_window_next(auth.window_next().max(n.wrapping_add(1) as u16));"],
        with: "rec.op_scratch[LIMIT_SCRATCH] == WITHIN_LIMIT {\n            auth.set_window_next(", without: "set_decision_log" },
    Row { id: "M-LIMIT-REFUSED-AS-FUNDS", covers: "card.issuer", file: ISSUER, case: "K1",
        find: &["return response::DECLINED_LIMIT;"],
        with: "return response::DECLINED_FUNDS;", without: "DECLINED_LIMIT" },
    Row { id: "M-LIMIT-SIXTEEN-BITS", covers: "card.edge", file: EDGE, case: "K28",
        find: &["REQUEST_LIMITS.contains(&rec.primary_value)"],
        with: "65_536).contains(&rec.primary_value)", without: "0..=" },
    Row { id: "M-LIMIT-ZERO", covers: "card.edge", file: EDGE, case: "K28",
        find: &["|| !(1..=MAX_AMOUNT).contains(&rec.primary_value)", "return c.account_of_auth(rec.domain_id).is_some() && REQUEST_LIMITS.contains(&rec.primary_value)"],
        with: "(0..=*REQUEST_LIMITS.end()).contains(&rec.primary_value)", without: "65_536" },
    Row { id: "M-LIMIT-PAYLOAD", covers: "card.edge", file: EDGE, case: "K28",
        find: &["REQUEST_LIMITS.contains(&rec.primary_value) && rec.payload == [0; 64]"],
        with: "REQUEST_LIMITS.contains(&rec.primary_value)", without: "payload" },
    Row { id: "M-LIMIT-KIND-AT-VERSION-4", covers: "card.edge", file: EDGE, case: "K29",
        find: &["RecordKind::from_code(rec.category_code, c.rules_version())"],
        with: "if c.rules_version() == 4 { 5 }", without: ">=" },
    Row { id: "M-LIMIT-MEMORY", covers: "card.limit", file: LIMIT, case: Y1_AIMED,
        find: &["if auth.cycle_requests() >= auth.request_limit() {", "auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));"],
        with: "static COUNTS: ", without: "auth.cycle_requests() >= " },
    Row { id: "M-LIMIT-LEDGER-TOO", covers: "card.limit", file: LIMIT, case: SINGLE_STEPS,
        find: &["auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));"],
        with: "slot.as_ptr().add(self.constants.accounts() as usize)", without: "apply_batch" },
    Row { id: "M-LIMIT-ISSUER-AT-VERSION-4", covers: "card.issuer", file: ISSUER, case: "K29",
        find: &["if rules_version >= 5 && rec.op_scratch[LIMIT_SCRATCH] != WITHIN_LIMIT {"],
        with: "rules_version >= 4 && rec.op_scratch[LIMIT_SCRATCH]", without: ">= 5" },
    Row { id: "M-LIMIT-CHAIN-OF-THE-MANIFEST", covers: "applied-version", file: ASSEMBLE, case: ASSEMBLED_CHAIN,
        find: &["chain(&constants), options, base"],
        with: "chain(&super::run_constants(manifest)?)", without: "applied" },
];

/// The rows of the tables.
fn rows() -> impl Iterator<Item = &'static Row> {
    PAYMENT_MUTANTS.iter().chain(&FEE_MUTANTS).chain(&OWED_MUTANTS).chain(&HOLD_MUTANTS).chain(&LIMIT_MUTANTS)
}

/// Whether a test of the usual form stands for the case, and no line of the cases of `oracle`.
fn stands_alone(case: &str) -> bool {
    [F0_AIMED, L26_AIMED, Y1_AIMED, SINGLE_STEPS, ASSEMBLED_CHAIN].contains(&case)
}

/// The test of a case of `proof-design.md` §9.3 to §9.6, which runs it through the program a user runs.
fn killer(case: &str) -> NamedTest {
    if case == F0_AIMED {
        let name = "a_run_killed_on_both_sides_of_two_late_fees_charges_each_once_and_equals_the_oracle".to_owned();
        return NamedTest { package: "nc-gym-card".into(), target: "proof-kill".into(), name };
    }
    if case == L26_AIMED {
        let name = "a_run_killed_on_both_sides_of_two_expiries_ends_each_hold_once_and_equals_the_oracle".to_owned();
        return NamedTest { package: "nc-gym-card".into(), target: "proof-kill".into(), name };
    }
    let alone = |target: &str, name: &str| NamedTest { package: "nc-gym-card".into(), target: target.into(), name: name.into() };
    match case {
        Y1_AIMED => return alone("proof-kill", "a_run_killed_around_a_count_and_its_reset_refuses_and_approves_as_without_a_kill_and_equals_the_oracle"),
        SINGLE_STEPS => return alone("lib", "proof::compare::payments::tests::limit::card_limit_alone_changes_the_bytes_40_to_45_of_the_auth_slot_it_is_given_and_no_other"),
        ASSEMBLED_CHAIN => return alone("change", "the_assembled_chain_has_three_operators_for_version_4_and_four_for_version_5"),
        _ => {}
    }
    let name = match case {
        "P1-at-version-1" => "p1_at_rules_version_1_has_its_payment_rejected".to_owned(),
        _ => match case.strip_prefix("P1-") {
            Some(change) => format!("p1_with_a_rejected_payment_{}", change.replace('-', "_")),
            None => {
                let family = match &case[..1] {
                    "T" => "overtaken",
                    "P" => "payment",
                    "L" => "expiry",
                    "K" | "Y" => "limit",
                    _ => "fee",
                };
                format!("{family}_case_{}_holds_of_the_program_a_user_runs", case.to_lowercase().replace('-', "_"))
            }
        },
    };
    NamedTest { package: "nc-gym-card".into(), target: "proof-compare".into(), name }
}

/// The rows without an entry that makes their change in their file against their case, and any entry whose id begins
/// like theirs and that is none of them.
fn unlisted(table: &'static [Row], begin: &str) -> Vec<String> {
    let list = list();
    let missing = table.iter().filter_map(|row| {
        let Some(m) = list.iter().find(|m| m.id == row.id) else {
            return Some(format!("{}: missing", row.id));
        };
        let named = m.covers == row.covers && m.file == row.file && m.test == killer(row.case);
        let planted = m.replace.contains(row.with) && !m.replace.contains(row.without);
        (!named || !planted || !row.find.iter().all(|text| m.find.contains(text))).then(|| format!("{}: {m:?}", row.id))
    });
    let further = list.iter().filter(|m| m.id.starts_with(begin) && table.iter().all(|row| row.id != m.id)).map(|m| format!("{}: not in the table", m.id));
    missing.chain(further).collect()
}

// @spec NC-GYM-CARD-PROOF-640
#[test]
fn the_list_holds_each_payment_mutant_of_the_design_with_the_case_named_there_as_its_test() {
    assert_eq!(unlisted(&PAYMENT_MUTANTS, "M-PAY-"), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-1094
#[test]
fn the_list_holds_each_mutant_of_the_late_fee_of_the_design_with_the_case_named_there_as_its_test() {
    assert_eq!(unlisted(&FEE_MUTANTS, "M-FEE-"), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-1189
#[test]
fn the_list_holds_each_mutant_of_payments_out_of_turn_of_the_design_with_the_case_named_there_as_its_test() {
    assert_eq!(unlisted(&OWED_MUTANTS, "M-OWED-"), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-1231
#[test]
fn the_list_holds_each_mutant_of_the_expiry_of_the_design_with_the_case_named_there_as_its_test() {
    assert_eq!(unlisted(&HOLD_MUTANTS, "M-HOLD-"), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-1312
#[test]
fn the_list_holds_each_mutant_of_the_request_limit_of_the_design_with_the_case_named_there_as_its_test() {
    assert_eq!(unlisted(&LIMIT_MUTANTS, "M-LIMIT-"), Vec::<String>::new());
}

/// The second column of the table behind this sentence of the design, in its order.
fn caught_by(sentence: &str) -> Vec<String> {
    let design = read(&workspace().join("docs/intent/gym/card-year/proof/proof-design.md"));
    let table = design.split_once(sentence).expect("the table").1;
    let rows = table.lines().skip_while(|l| !l.starts_with("|---|")).skip(1).take_while(|l| l.starts_with('|'));
    rows.map(|l| l.split('|').nth(2).expect("a second column").trim().to_owned()).collect()
}

/// The case that a cell of the second column names, before any remark on it.
fn case_of(cell: &str) -> &str {
    cell.split([' ', '.']).next().unwrap().trim_matches('`')
}

/// The cases of the design's table, read from it, in its order.
// @spec NC-GYM-CARD-PROOF-1231
#[test]
fn the_rows_of_the_expiry_mutants_name_the_cases_of_the_table_of_the_design() {
    let named = caught_by("\nThe expiry has these mutants, made in settlement");
    assert_eq!(named.iter().map(|cell| case_of(cell)).collect::<Vec<_>>(), HOLD_MUTANTS.iter().map(|row| row.case).collect::<Vec<_>>());
}

/// Two of its rows name a test and no case.
// @spec NC-GYM-CARD-PROOF-1312
#[test]
fn the_rows_of_the_mutants_of_the_request_limit_name_the_cases_of_the_table_of_the_design() {
    let named = caught_by("\nThe request limit has these mutants, made in");
    let named: Vec<&str> = named.iter().map(|cell| if cell.starts_with("the test ") { cell.as_str() } else { case_of(cell) }).collect();
    assert_eq!(named, LIMIT_MUTANTS.iter().map(|row| row.case).collect::<Vec<_>>());
}

/// What the defect changes shows after a restart alone, so the same case without one has to pass on it.
// @spec NC-GYM-CARD-PROOF-1095, NC-GYM-CARD-PROOF-1096, NC-GYM-CARD-PROOF-1190, NC-GYM-CARD-PROOF-1232, NC-GYM-CARD-PROOF-1313
#[test]
fn each_mutant_that_decides_from_its_own_memory_is_listed_with_its_case_without_a_restart() {
    let list = list();
    let silent = |id: &str| list.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("{id}: missing")).silent.clone();
    assert_eq!(silent("M-FEE-MEMORY"), Some(killer("F0")));
    let without_a_stop = NamedTest { name: "the_overtaken_case_t8_without_a_stop_holds_of_the_program_a_user_runs".into(), ..killer("T8") };
    assert_eq!(silent("M-OWED-MEMORY"), Some(without_a_stop));
    let without_a_stop = NamedTest { name: "the_expiry_case_l26_without_a_stop_holds_of_the_program_a_user_runs".into(), ..killer("L26") };
    assert_eq!(silent("M-HOLD-MEMORY"), Some(without_a_stop));
    let without_a_stop = NamedTest { name: "the_limit_case_y1_without_a_stop_holds_of_the_program_a_user_runs".into(), ..killer("Y1") };
    assert_eq!(silent("M-LIMIT-MEMORY"), Some(without_a_stop));
}

/// Two entries that plant the same defect would be one mutant counted twice.
// @spec NC-GYM-CARD-PROOF-640
#[test]
fn no_two_entries_of_the_list_make_the_same_change() {
    let list = list();
    let changes: BTreeSet<_> = list.iter().map(|m| (&m.file, &m.find, &m.replace)).collect();
    assert_eq!(changes.len(), list.len());
}

/// The cases that a source lists as `<test>: "<case>";`, one to a line, with whether an attribute before it ignores it.
fn edge_cases(source: &str) -> Vec<(String, String, bool)> {
    let (mut found, mut ignored) = (Vec::new(), false);
    for line in source.lines().map(str::trim).filter(|l| !l.starts_with("//")) {
        if line.starts_with("#[") {
            ignored |= line.starts_with("#[ignore");
            continue;
        }
        if let Some((test, case)) = line.strip_suffix("\";").and_then(|l| l.split_once(": \"")) {
            found.push((test.to_owned(), case.to_owned(), ignored));
        }
        ignored = false;
    }
    found
}

// @spec NC-GYM-CARD-PROOF-640
#[test]
fn a_case_that_is_ignored_or_commented_out_is_told_from_one_that_runs() {
    let source = "edge_cases! {\n    one: \"P1\";\n    #[ignore = \"x\"]\n    two: \"P2\";\n    // three: \"P3\";\n    four: \"P4\";\n}\n";
    let row = |test: &str, case: &str, ignored| (test.to_owned(), case.to_owned(), ignored);
    assert_eq!(edge_cases(source), [row("one", "P1", false), row("two", "P2", true), row("four", "P4", false)]);
}

// @spec NC-GYM-CARD-PROOF-640, NC-GYM-CARD-PROOF-1094, NC-GYM-CARD-PROOF-1189, NC-GYM-CARD-PROOF-1231, NC-GYM-CARD-PROOF-1312
#[test]
fn every_case_the_list_names_is_a_test_that_runs() {
    let found: Vec<_> = target_sources("proof-compare").iter().flat_map(|s| edge_cases(s)).collect();
    // A kill schedule and a test that is no case have the usual form, which the test of the fragments looks for.
    for Row { id, case, .. } in rows().filter(|row| !stands_alone(row.case)) {
        let test = killer(case).name;
        let of_it: Vec<_> = found.iter().filter(|(name, _, _)| *name == test).collect();
        assert_eq!(of_it, [&(test.clone(), case.to_string(), false)], "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-641
#[test]
fn the_payment_credited_after_the_cut_is_listed_with_the_silence_of_the_checker() {
    let list = list();
    let entry = list.iter().find(|m| m.id == "M-PAY-CREDIT-AFTER-CLOSE").expect("the entry");
    let silent = entry.silent.as_ref().expect("the test of the checker's silence");
    assert_eq!((silent.package.as_str(), silent.target.as_str()), ("nc-gym-card", "proof-evidence"));
    assert_eq!(silent.name, "mutants::the_invariants_hold_over_the_payment_case_p6");
}

/// The payment case P6 of `proof-design.md` §9.3: the worked example of `rules-design.md` §10.2 with one payment of
/// 2,500 cents in the window that ends with the TICK of 2 February 00:00, day 32 of the run.
fn p6(name: &str) -> (RunConstants, Vec<u8>, MemoryRun) {
    const HOUR: u64 = DAY_NS / 24;
    const CUT: u64 = 32 * 24;
    let start = 21_184 * DAY_NS;
    // Message numbers and the merchant are read by no rule; they are those of `proof::compare::payments`.
    let leg = |sequence_id, amount, approval_slot, minutes: u64| Leg {
        sequence_id,
        timestamp_ns: start + minutes * HOUR / 60,
        amount,
        account_slot: 1,
        approval_slot,
        merchant: 77,
        mcc: 5_411,
        issuer: 1,
    };
    let mut records = vec![account_open(1, start - HOUR, 1, 50_000, 1)];
    for hour in 0..=60 * 24 {
        let at = start + hour * HOUR;
        match hour {
            10 => {
                let (first, second) = (leg(2, 30_000, 9, 570), leg(3, 25_000, 10, 580));
                records.extend([first.auth_decide(), first.auth_record(), second.auth_decide(), second.auth_record()]);
            }
            16 => records.push(leg(4, 30_000, 9, 915).clearing()),
            CUT => records.push(payment(9, at - HOUR / 2, 3, 1, 0, 2_500)),
            _ => {}
        }
        records.push(tick(hour + 1, at));
        if hour % 24 == 0 {
            records.push(checkpoint(hour / 24 + 1, at));
        }
    }
    records.push(end_of_stream(start + 60 * DAY_NS));
    let ingress: Vec<u8> = records.iter().flat_map(to_bytes).copied().collect();
    let dir = scratch(name);
    std::fs::write(dir.join(files::INGRESS), &ingress).unwrap();
    let params = WorldParams {
        rules: Rules::of(2),
        accounts: 2,
        start_date: 21_184,
        end_date: 21_184 + 59,
        settlement_period_s: 3_600,
        approvals_per_account: 4,
        issuers: 4,
        ..WorldParams::slice()
    };
    let base = Manifest {
        generator_version: GENERATOR_VERSION,
        statements_per_account: params.statements_per_account(),
        slot_count: params.slot_count(),
        params,
        records: RecordCounts::default(),
        world: WorldCounts::default(),
        ingress_bytes: 0,
        ingress_sha256: sha256(&[]),
        derivation: Derivation::None,
    };
    let manifest = manifest_for_edited(&base, &dir, "p6", RecordCountChoice::File).unwrap();
    let run = run_in_memory(&manifest, records.into(), &Topology::default(), true).unwrap();
    (run_constants(&manifest).unwrap(), ingress, run)
}

// Run by the suite on the mutant that credits a payment after the cycle close of its step (the line `silent` of its
// entry), where it has to pass as it does here. So it asks where the payment went only for what holds on both.
// @spec NC-GYM-CARD-PROOF-641
#[test]
fn the_invariants_hold_over_the_payment_case_p6() {
    let (constants, ingress, run) = p6("p6-silent");
    let notes = stream_notes(&mut ingress.as_slice(), &constants).unwrap();
    assert_eq!((run.images.len(), notes.payments.len()), (61, 1));
    let mut previous = None;
    for (epoch, image) in &run.images {
        let report = check_image(&CheckInput {
            constants: &constants,
            well_formed: false,
            header: &image.header,
            slots: &image.slots,
            clean: notes.barriers.get(&(image.header.ingress_record_offset - 1)).map(|b| b.clean),
            egress: Some(&run.egress),
            previous,
            notes: Some(&notes),
        });
        assert_eq!(report.violations, [], "epoch {epoch}");
        if *epoch >= 33 {
            // From the cut on the tables of the mutant differ, so each barrier has to be judged by all of them.
            for n in 1..=23 {
                assert!(report.evaluated.contains(&Invariant::V(n)), "V{n} was not evaluated at epoch {epoch}");
            }
        }
        if *epoch == 33 {
            let credited = StatementSlot(image.slot(6)).payments() + LedgerSlot(image.slot(3)).cycle_payments();
            assert_eq!(credited, 2_500);
        }
        previous = Some(&image.slots[..]);
    }
}

// The stream above is P6 indeed: the pipeline as it is leaves what the table of the design states.
// @spec NC-GYM-CARD-PROOF-641
#[test]
fn the_payment_case_p6_of_the_silent_test_has_the_values_the_design_states() {
    let (_, ingress, run) = p6("p6-values");
    let case = payment_cases().into_iter().find(|case| case.id == "P6").expect("the case");
    assert!(case.stream.records.iter().flat_map(to_bytes).eq(&ingress), "another stream than that of `attack oracle --case P6`");
    let image = &run.images.iter().find(|(epoch, _)| *epoch == 33).expect("the barrier of 2 February").1;
    let (statement, ledger) = (StatementSlot(image.slot(6)), LedgerSlot(image.slot(3)));
    assert_eq!((statement.payments(), statement.new_balance(), statement.flags()), (2_500, 27_500, statement_flags::PAST_DUE));
    assert_eq!(ledger.cycle_payments(), 0);
    assert_eq!((run.egress.len(), run.dlq.len()), (128, 0));
}

/// The part of `attack mutants` that rules version 2 touched, over the same baseline: for a night with little time.
// @spec NC-GYM-CARD-PROOF-640, NC-GYM-CARD-PROOF-641
#[test]
#[ignore = "run by hand: a part of `attack mutants`, which is in no fast tier"]
fn the_payment_mutants_and_the_two_with_a_repaired_fragment_are_killed() {
    let part = |m: &Mutant| PAYMENT_MUTANTS.iter().any(|row| row.id == m.id) || ["M-SETTLE-MEMORY", "M-RUN-STREAM-DIFFERS"].contains(&m.id.as_str());
    let list: Vec<Mutant> = list().into_iter().filter(part).collect();
    assert_eq!(list.len(), PAYMENT_MUTANTS.len() + 2);
    let copy = scratch("mutants-part").join("copy");
    copy_workspace(&workspace(), &copy).unwrap();
    let run = run_mutants(&list, &copy, &mut ProcessCargo::from_env()).unwrap();
    println!("{}", run.render(&[]));
    assert_eq!(run.exit_code(), 0, "{}", run.render(&[]));
}

/// The part of `attack mutants` that rules version 3 and the checks of `run` added, over the same baseline. With
/// `NC_CARD_MUTANTS` set, only those whose ids it holds, separated by commas.
// @spec NC-GYM-CARD-PROOF-1094, NC-GYM-CARD-PROOF-1095, NC-GYM-CARD-PROOF-1096, NC-GYM-CARD-PROOF-1189, NC-GYM-CARD-PROOF-1190
#[test]
#[ignore = "run by hand: a part of `attack mutants`, which is in no fast tier"]
fn the_mutants_of_rules_version_3_and_of_the_added_checks_of_run_are_killed() {
    let added = ["run-memory-and-threads", "run-files-changed", "run-export-is-the-last-commit"];
    let part = |m: &Mutant| m.id.starts_with("M-FEE-") || m.id.starts_with("M-OWED-") || added.contains(&m.covers.as_str());
    let mut list: Vec<Mutant> = list().into_iter().filter(part).collect();
    assert_eq!(list.len(), FEE_MUTANTS.len() + OWED_MUTANTS.len() + added.len());
    if let Ok(ids) = std::env::var("NC_CARD_MUTANTS") {
        list.retain(|m| ids.split(',').any(|id| id == m.id));
        assert_eq!(list.len(), ids.split(',').count(), "{ids}");
    }
    let copy = scratch("mutants-of-version-3").join("copy");
    copy_workspace(&workspace(), &copy).unwrap();
    let run = run_mutants(&list, &copy, &mut ProcessCargo::from_env()).unwrap();
    println!("{}", run.render(&[]));
    assert_eq!(run.exit_code(), 0, "{}", run.render(&[]));
}

/// The part of `attack mutants` that rules version 4 added, over the same baseline. `NC_CARD_MUTANTS` as above.
// @spec NC-GYM-CARD-PROOF-1231, NC-GYM-CARD-PROOF-1232
#[test]
#[ignore = "run by hand: a part of `attack mutants`, which is in no fast tier"]
fn the_mutants_of_rules_version_4_are_killed() {
    let mut list: Vec<Mutant> = list().into_iter().filter(|m| m.id.starts_with("M-HOLD-")).collect();
    assert_eq!(list.len(), HOLD_MUTANTS.len());
    if let Ok(ids) = std::env::var("NC_CARD_MUTANTS") {
        list.retain(|m| ids.split(',').any(|id| id == m.id));
        assert_eq!(list.len(), ids.split(',').count(), "{ids}");
    }
    let copy = scratch("mutants-of-version-4").join("copy");
    copy_workspace(&workspace(), &copy).unwrap();
    let run = run_mutants(&list, &copy, &mut ProcessCargo::from_env()).unwrap();
    println!("{}", run.render(&[]));
    assert_eq!(run.exit_code(), 0, "{}", run.render(&[]));
}

/// The part of `attack mutants` that rules version 5 added, over the same baseline. `NC_CARD_MUTANTS` as above.
// @spec NC-GYM-CARD-PROOF-1312, NC-GYM-CARD-PROOF-1313
#[test]
#[ignore = "run by hand: a part of `attack mutants`, which is in no fast tier"]
fn the_mutants_of_rules_version_5_are_killed() {
    let mut list: Vec<Mutant> = list().into_iter().filter(|m| m.id.starts_with("M-LIMIT-")).collect();
    assert_eq!(list.len(), LIMIT_MUTANTS.len());
    if let Ok(ids) = std::env::var("NC_CARD_MUTANTS") {
        list.retain(|m| ids.split(',').any(|id| id == m.id));
        assert_eq!(list.len(), ids.split(',').count(), "{ids}");
    }
    let copy = scratch("mutants-of-version-5").join("copy");
    copy_workspace(&workspace(), &copy).unwrap();
    let run = run_mutants(&list, &copy, &mut ProcessCargo::from_env()).unwrap();
    println!("{}", run.render(&[]));
    assert_eq!(run.exit_code(), 0, "{}", run.render(&[]));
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

// @spec NC-GYM-CARD-PROOF-382, NC-GYM-CARD-PROOF-641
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

/// A scripted Cargo that meets something when it is to compile the copy with this mutant applied, or with `none`.
struct Upset {
    cargo: Scripted,
    on: &'static str,
    by: fn(&Path) -> Result<(), ProofError>,
}

impl Cargo for Upset {
    fn available(&mut self) -> bool {
        true
    }
    fn compile(&mut self, copy: &Path) -> Result<Result<(), String>, ProofError> {
        if applied(&source(copy)) == self.on {
            (self.by)(copy)?;
        }
        self.cargo.compile(copy)
    }
    fn named(&mut self, copy: &Path, test: &NamedTest) -> Result<TestEnd, ProofError> {
        self.cargo.named(copy, test)
    }
    fn tier(&mut self, copy: &Path) -> Result<TestEnd, ProofError> {
        self.cargo.tier(copy)
    }
}

// @spec NC-GYM-CARD-PROOF-741, NC-GYM-CARD-PROOF-821, NC-GYM-CARD-PROOF-836
#[test]
fn an_error_or_a_panic_on_one_mutant_makes_it_broken_and_the_next_one_is_tried() {
    let upsets: [fn(&Path) -> Result<(), ProofError>; 2] = [|_| Err(ProofError::new(74, "no space left")), |_| panic!("no space left")];
    for by in upsets {
        let copy = small_copy("mutants-error");
        let mut list = small();
        list[0].silent = Some(NamedTest { name: "quiet".into(), ..list[0].test.clone() });
        let run = run_mutants(&list, &copy, &mut Upset { cargo: guarded(), on: "ONE", by }).unwrap();
        assert!(matches!(&run.fates[0].1, Fate::Broken(why) if why.contains("no space left")), "{run:?}");
        assert_eq!((&run.fates[1].1, run.exit_code()), (&Fate::Killed { hang: false }, 1));
        assert!(run.silent[0].1.is_err(), "nothing was shown of the silence: {run:?}");
        assert_eq!(source(&copy), SMALL_SOURCE);
        assert!(!copy.join(MARKER).exists());
    }
}

// The next mutant would be judged together with the one that stayed in the source.
// @spec NC-GYM-CARD-PROOF-841
#[test]
fn no_mutant_is_tried_on_a_copy_that_could_not_be_put_back() {
    let copy = small_copy("mutants-stuck");
    let by: fn(&Path) -> Result<(), ProofError> = |copy| {
        // A directory in the place of the source: it can be neither read nor written.
        std::fs::remove_file(copy.join("src/a.rs")).unwrap();
        std::fs::create_dir(copy.join("src/a.rs")).unwrap();
        Err(ProofError::new(74, "the first reason"))
    };
    let mut cargo = Upset { cargo: guarded(), on: "ONE", by };
    let run = run_mutants(&small(), &copy, &mut cargo).unwrap();
    assert!(matches!(&run.fates[0].1, Fate::Broken(why) if why.contains("the first reason")), "{run:?}");
    assert!(matches!(&run.fates[1].1, Fate::Broken(why) if why.contains("M-ONE")), "{run:?}");
    assert_eq!((run.fates.len(), run.exit_code()), (2, 1));
    assert!(!cargo.cargo.calls.iter().any(|c| c.ends_with("on TWO")), "{:?}", cargo.cargo.calls);
}

/// A Cargo that never builds again while it finds its last program in the copy's target directory, as the real one
/// does when every file time says that the build is current. Its tests judge that program and not the source.
struct Keeper {
    /// Where in the target directory the program lies.
    place: &'static str,
}

impl Keeper {
    fn program(&self, copy: &Path) -> PathBuf {
        copy.join("target").join(self.place)
    }
}

impl Cargo for Keeper {
    fn available(&mut self) -> bool {
        true
    }
    fn compile(&mut self, copy: &Path) -> Result<Result<(), String>, ProofError> {
        let program = self.program(copy);
        if !program.exists() {
            write(&program, &source(copy));
        }
        Ok(Ok(()))
    }
    fn named(&mut self, copy: &Path, test: &NamedTest) -> Result<TestEnd, ProofError> {
        Ok((guarded().named)(&read(&self.program(copy)), &test.name))
    }
    fn tier(&mut self, copy: &Path) -> Result<TestEnd, ProofError> {
        Ok((guarded().tier)(&read(&self.program(copy))))
    }
}

// Whichever Cargo is installed: the first place is that of Cargo up to 1.99, the second that of 1.100 and 1.101.
// @spec NC-GYM-CARD-PROOF-1150
#[test]
fn no_build_of_the_copy_outlives_the_mutant_it_was_made_with_wherever_cargo_keeps_it() {
    for place in ["debug/.fingerprint/nc-gym-card-0a/program", "debug/build/nc-gym-card/0a/fingerprint/program", "a/place/of/a/later/release", "program"] {
        let copy = small_copy("mutants-kept-build");
        let mut cargo = Keeper { place };
        let run = run_mutants(&small(), &copy, &mut cargo).unwrap();
        let killed = Fate::Killed { hang: false };
        assert_eq!(fates(&run), [("M-ONE", &killed), ("M-TWO", &killed)], "{place}");
        assert!(!cargo.program(&copy).exists(), "{place}: the last mutant's program is still there");
    }
}

// A removal without effect must not pass for one that worked. A file in the place of the target directory is none
// that can be removed as a directory.
// @spec NC-GYM-CARD-PROOF-1152, NC-GYM-CARD-PROOF-841
#[test]
fn a_target_directory_that_cannot_be_removed_breaks_the_mutant_applied_or_those_that_remain() {
    let by: fn(&Path) -> Result<(), ProofError> = |copy| {
        std::fs::write(copy.join("target"), "").unwrap();
        Ok(())
    };
    for on in ["none", "ONE"] {
        let copy = small_copy("mutants-stuck-build");
        let mut cargo = Upset { cargo: guarded(), on, by };
        let run = run_mutants(&small(), &copy, &mut cargo).unwrap();
        match on {
            // Left there by the baseline: it is in the way when the first mutant has been applied.
            "none" => assert!(matches!(&run.fates[0].1, Fate::Broken(why) if why.contains("stuck-build/target")), "{run:?}"),
            // Left there by the first mutant, which was judged before the removal failed.
            _ => assert_eq!(run.fates[0].1, Fate::Killed { hang: false }),
        }
        assert!(matches!(&run.fates[1].1, Fate::Broken(why) if why.contains("M-ONE") && why.contains("stuck-build/target")), "{on}: {run:?}");
        assert_eq!((run.fates.len(), run.exit_code()), (2, 1), "{on}");
        assert!(!cargo.cargo.calls.iter().any(|c| c.ends_with("on TWO")), "{on}: {:?}", cargo.cargo.calls);
        assert_eq!(source(&copy), SMALL_SOURCE, "{on}");
    }
}

// ---- Cargo as a process -------------------------------------------------------------------------

/// A `cargo` that is the given shell script.
fn cargo(name: &str, script: &str) -> (ProcessCargo, PathBuf) {
    let dir = scratch(name);
    executable(&dir.join("cargo"), script);
    let program = dir.join("cargo").into_os_string();
    (ProcessCargo { program, leading: vec![], named_limit: Duration::from_secs(30), tier_limit: Duration::from_secs(30), reasons: vec![] }, dir)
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

// @spec NC-GYM-CARD-PROOF-370, NC-GYM-CARD-PROOF-374, NC-GYM-CARD-PROOF-1151
#[test]
fn cargo_is_called_in_the_copy_with_the_named_test_alone_or_with_the_whole_fast_tier() {
    let (mut cargo, dir) = cargo("cargo-arguments", &format!("pwd >> log; echo \"$*\" >> log; echo \"$CARGO_TARGET_DIR\" >> targets; echo \"$CARGO_BUILD_BUILD_DIR\" >> targets\n{ONE_PASSED}"));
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
    // With a target directory shared with the workspace, a mutant could stay behind in the user's own build. With
    // intermediate output in another place, the removal of the copy's target directory would not reach it.
    let own = copy.canonicalize().unwrap().join("target").display().to_string();
    assert_eq!(read(&copy.join("targets")).lines().collect::<Vec<_>>(), [own.as_str(); 8]);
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
    assert!(!ProcessCargo { program: missing, leading: vec![], named_limit: Duration::ZERO, tier_limit: Duration::ZERO, reasons: vec![] }.available());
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

// Cargo builds what is newer than its last build. Each call here leaves its builds dated an hour ahead, as if the
// clock had stepped back after it, so a suite that trusts the times judges every mutant by an old program.
// @spec NC-GYM-CARD-PROOF-370, NC-GYM-CARD-PROOF-371, NC-GYM-CARD-PROOF-372, NC-GYM-CARD-PROOF-374, NC-GYM-CARD-PROOF-375, NC-GYM-CARD-PROOF-376, NC-GYM-CARD-PROOF-515, NC-GYM-CARD-PROOF-1150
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
    let ahead = "\"${CARGO:-cargo}\" \"$@\"; end=$?; if [ -d target ]; then find target -type f -exec touch -d '+1 hour' {} +; fi; exit $end";
    let leading = ["-c", ahead, "sh"].map(OsString::from).to_vec();
    let mut cargo = ProcessCargo { program: "sh".into(), leading, named_limit: Duration::from_secs(300), tier_limit: Duration::from_secs(300), reasons: vec![] };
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

// The real Cargo heeds the two variables: what a configuration file names stays unused.
// @spec NC-GYM-CARD-PROOF-1151
#[test]
fn the_real_cargo_builds_into_the_copy_whatever_its_configuration_says() {
    let copy = tiny("real-configured");
    write(&copy.join(".cargo/config.toml"), "[build]\ntarget-dir = \"elsewhere/target\"\nbuild-dir = \"elsewhere/build\"\n");
    ProcessCargo::from_env().compile(&copy).unwrap().unwrap();
    assert!(copy.join("target").is_dir() && !copy.join("elsewhere").exists());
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
fn attack_mutants_exits_0_1_or_2_and_leaves_the_workspace_as_it_was() {
    let text = |out: &std::process::Output| String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let guarded = Small::new("command-guarded", &both_guarded());
    let out = guarded.card_year(&["attack", "mutants"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(read(&guarded.root.join("src/a.rs")), SMALL_SOURCE);
    // The copy is gone, whatever became of the mutants.
    let copy = |small: &Small| small.root.join("target/tmp/attack-mutants/copy/Cargo.toml").exists();
    assert!(!copy(&guarded));

    let blind = Small::new("command-blind", ONE_PASSED);
    let out = blind.card_year(&["attack", "mutants"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(!copy(&blind));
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

fn text(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

/// What the scripted `cargo` does when its call contains `call` and the copy holds `source`: the test `failed` fails.
fn fails(call: &str, source: &str, failed: &str) -> String {
    format!("case \"$*\" in *{call}*) grep -q '{source}' src/a.rs && {{ echo 'test {failed} ... FAILED'; echo 'test result: FAILED. 0 passed; 1 failed;'; exit 101; }};; esac\n")
}

fn has_copy(small: &Small) -> bool {
    small.root.join("target/tmp/attack-mutants/copy").exists()
}

// The verdict of the command itself: a mutant counts as passed only when its own test killed it and, where the
// entry names one, the test of the checker's silence passed.
// @spec NC-GYM-CARD-PROOF-376, NC-GYM-CARD-PROOF-382, NC-GYM-CARD-PROOF-515, NC-GYM-CARD-PROOF-641, NC-GYM-CARD-PROOF-835, NC-GYM-CARD-PROOF-837
#[test]
fn attack_mutants_fails_on_a_broken_a_killed_elsewhere_and_a_not_silent_mutant() {
    let two = fails("guards_two", "two = 3", "guards_two");
    let one = fails("guards_one", "one = 2", "guards_one");
    let quiet = SMALL_LIST.replacen("find\n", "silent nc-gym-card proof-evidence quiet\nfind\n", 1);
    let cases = [
        ("broken", SMALL_LIST.replacen("|let one = 1;", "|let one = 9;", 1), format!("{one}{two}{ONE_PASSED}"), "M-ONE broken"),
        ("elsewhere", SMALL_LIST.to_owned(), format!("{}{two}{ONE_PASSED}", fails("no-fail-fast", "one = 2", "another")), "M-ONE killed elsewhere, by another"),
        ("not-silent", quiet.clone(), format!("{}{one}{two}{ONE_PASSED}", fails("quiet", "one = 2", "quiet")), "M-ONE silence over the blind spot not shown"),
    ];
    for (what, list, script, said) in cases {
        let small = Small::new(&format!("command-{what}"), &script);
        write(&small.root.join(LIST), &list);
        let out = small.card_year(&["attack", "mutants"]);
        let text = text(&out);
        assert!(text.contains(said) && text.contains("cases: 1 passed, 1 failed"), "{what}: {text}");
        assert_eq!(out.status.code(), Some(1), "{what}: {text}");
        assert!(!has_copy(&small), "{what}");
        // No floor applies to a single case, and the verdict on it is the same.
        for (id, code) in [("M-ONE", 1), ("M-TWO", 0)] {
            let out = small.card_year(&["attack", "mutants", "--case", id]);
            assert_eq!(out.status.code(), Some(code), "{what}, {id}: {}", self::text(&out));
        }
    }
    let silent = Small::new("command-silent", &format!("{one}{two}{ONE_PASSED}"));
    write(&silent.root.join(LIST), &quiet);
    let out = silent.card_year(&["attack", "mutants"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
}

// @spec NC-GYM-CARD-PROOF-836, NC-GYM-CARD-PROOF-837
#[test]
fn attack_mutants_reports_every_mutant_and_removes_the_copy_when_cargo_can_no_longer_be_started() {
    // The script removes itself: when it compiles the first mutant, or when it compiles the unmutated copy.
    for (what, when, code) in [("mutant", "one = 2", 1), ("baseline", "one = 1", 74)] {
        let small = Small::new(&format!("command-gone-{what}"), &format!("case \"$*\" in *no-run*) grep -q '{when}' src/a.rs && rm \"$0\";; esac\n{ONE_PASSED}"));
        let cargo = small.bin.join("cargo");
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_card-year")).args(["attack", "mutants"]).current_dir(&small.root).env("CARGO", cargo).output().unwrap();
        assert_eq!(out.status.code(), Some(code), "{what}: {}", text(&out));
        assert!(!has_copy(&small), "{what}");
        if what == "mutant" {
            assert!(["M-ONE broken: ended with an error", "M-TWO broken: ended with an error"].iter().all(|said| text(&out).contains(said)), "{}", text(&out));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-839
#[test]
fn attack_mutants_outside_a_git_repository_says_so_before_it_copies_or_builds_anything() {
    let small = Small::new("command-no-repository", &both_guarded());
    std::fs::remove_dir_all(small.root.join(".git")).unwrap();
    let path = format!("{}:{}", small.bin.display(), std::env::var("PATH").unwrap());
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_card-year"))
        .args(["attack", "mutants"])
        .current_dir(&small.root)
        .env("PATH", path)
        .env_remove("CARGO")
        // Or Git would find the repository this test was built from.
        .env("GIT_CEILING_DIRECTORIES", small.root.parent().unwrap())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert!(text(&out).contains("Git repository"), "{}", text(&out));
    assert!(!small.log().contains("test") && !has_copy(&small), "{}", small.log());
}

// @spec NC-GYM-CARD-PROOF-840
#[test]
fn a_failed_baseline_is_reported_with_the_first_panic_line_of_each_failed_test() {
    let output = "running 3 tests
test a::first ... FAILED
test a::second ... FAILED
test a::third ... FAILED

failures:

---- a::first stdout ----
some output

thread 'a::first' (12) panicked at src/a.rs:3:5:
assertion failed: one
  left: 1
note: run with RUST_BACKTRACE=1

thread 'a::first' (12) panicked at src/b.rs:9:9:
a later one

---- a::second stdout ----
Error: \"no repository\"

failures:
    a::first
    a::second
    a::third

test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
";
    let small = Small::new("command-panics", "cat \"$(dirname \"$0\")/output\"; case \"$*\" in *no-run*) exit 0;; esac; exit 101\n");
    write(&small.bin.join("output"), output);
    let out = small.card_year(&["attack", "mutants"]);
    let text = text(&out);
    assert_eq!(out.status.code(), Some(1), "{text}");
    for said in ["a::first (panicked at src/a.rs:3:5: assertion failed: one)", "a::second (Error: \"no repository\")", "a::third"] {
        assert!(text.contains(said), "{said}: {text}");
    }
    assert!(!text.contains("a later one") && !text.contains("some output"), "{text}");
}
