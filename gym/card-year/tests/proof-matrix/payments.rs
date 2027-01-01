// lane: proof-matrix
//! The fixtures of rules version 2 with their coverage floor, and what the suites `matrix` and `determinism` run
//! over them (`proof-design.md` §3, §7, §11.1). The committed texts are tested in `proof-matrix.rs`.

use super::*;
use nanocrick::{SavepointHeader, WireRecord};
use nc_abi::{bytemuck::Zeroable, status};
use nc_gym_card::proof::fixtures::{hostile_payments_kinds, payments_over};
use nc_gym_card::wire::{dom, parse_date, statement_flags, LedgerSlot, PaymentPayload, RunConstants, RunParams, SlotId, DAY_NS};
use nc_gym_card::world::{Behaviour, PayerClass, PaymentParams};
use std::sync::OnceLock;

// ---- The table ----------------------------------------------------------------------------------

/// A stand-in for the set `payments` of `world-design.md` §2.4, so that these tests need no other module. Only what
/// tells it from every other set matters here.
fn payments_set() -> WorldParams {
    let payments = PaymentParams {
        payer_classes: vec![PayerClass { behaviour: Behaviour::Full, weight: 1 }, PayerClass { behaviour: Behaviour::Short, weight: 3 }],
        payment_lead_weights: vec![3, 2, 1],
        payment_late_max_days: 7,
        payment_stop_max: 2,
        payment_over_max: 50_000,
        payment_split_permille: 300,
        payment_edge_permille: 400,
    };
    WorldParams { rules: Rules::V2(payments), accounts: 32, end_date: 21_249, approvals_per_account: 192, ..slice() }
}

pub(super) fn over_payments(name: &str) -> Fixture {
    let f = payments_over(&payments_set(), name).unwrap_or_else(|| panic!("no fixture {name}"));
    assert_eq!(f.name, name);
    f
}

/// Seed and kinds of the one request, the kinds in table order.
fn request_at_two(f: &Fixture) -> (u64, Vec<(String, u32)>) {
    let request = f.mutations.as_ref().unwrap_or_else(|| panic!("{} is not mutated", f.name));
    let mut kinds = request.kinds.clone();
    kinds.sort_by_key(|(k, _)| mutation_kinds(2).iter().position(|m| m == k));
    (request.seed, kinds)
}

/// The kinds of version 2 that version 1 does not have.
fn kinds_of_two_alone() -> Vec<&'static str> {
    let kinds: Vec<&str> = mutation_kinds(2).iter().copied().filter(|k| !mutation_kinds(1).contains(k)).collect();
    assert!(kinds.contains(&"payment_flood"));
    kinds
}

// @spec NC-GYM-CARD-PROOF-624
#[test]
fn payments_is_the_set_it_is_built_over_with_nothing_changed() {
    let f = over_payments("payments");
    assert_eq!((f.params, f.mutations), (payments_set(), None));
}

// @spec NC-GYM-CARD-PROOF-625
#[test]
fn hostile_payments_applies_every_kind_of_version_two_once_in_one_request_under_seed_one() {
    let f = over_payments("hostile-payments");
    let every = mutation_kinds(2).iter().map(|k| (k.to_string(), 1)).collect();
    assert_eq!((&f.params, request_at_two(&f)), (&payments_set(), (1, every)));
}

// @spec NC-GYM-CARD-PROOF-626
#[test]
fn every_kind_that_only_version_two_has_gets_a_fixture_with_three_applications_over_payments() {
    let kinds = kinds_of_two_alone();
    let names: Vec<String> = kinds.iter().map(|k| format!("hostile-payments-{k}")).collect();
    assert_eq!(hostile_payments_kinds(), names);
    for (name, kind) in names.iter().zip(kinds) {
        let f = over_payments(name);
        assert_eq!((&f.params, request_at_two(&f)), (&payments_set(), (1, vec![(kind.to_owned(), 3)])), "{name}");
    }
}

// A kind belongs to the fixtures of one version: those of version 1 stand on `golden`, the others on `payments`.
// @spec NC-GYM-CARD-PROOF-252, NC-GYM-CARD-PROOF-626
#[test]
fn a_kind_under_the_prefix_of_the_other_version_names_no_fixture() {
    let crossed = mutation_kinds(1).iter().map(|k| format!("hostile-payments-{k}")).chain(kinds_of_two_alone().into_iter().map(|k| format!("hostile-{k}")));
    for name in crossed.chain(["", "payment", "Payments", "payments-", "hostile-payments-", "hostile-payments-nothing"].map(str::to_owned)) {
        assert_eq!(fixture(&name), None, "{name:?}");
        assert_eq!(payments_over(&payments_set(), &name), None, "{name:?}");
    }
    for name in ["golden", "hostile", "short", "slice"] {
        assert_eq!(payments_over(&payments_set(), name), None, "{name} is no fixture of version 2");
    }
}

// @spec NC-GYM-CARD-PROOF-624, NC-GYM-CARD-PROOF-625
#[test]
fn both_streams_of_version_two_are_in_the_list_of_names() {
    for name in ["payments", "hostile-payments"] {
        assert!(NAMES.contains(&name), "{name}");
    }
}

// @spec NC-GYM-CARD-PROOF-624, NC-GYM-CARD-PROOF-625, NC-GYM-CARD-PROOF-626
#[test]
fn the_fixtures_of_version_two_are_built_over_the_set_payments_of_the_world_leaf() {
    let set = WorldParams::payments();
    assert_eq!((set.rules.version(), set.validate()), (2, Ok(())));
    assert_eq!(fixture("payments").unwrap().params, set);
    for name in ["payments", "hostile-payments"].map(str::to_owned).into_iter().chain(hostile_payments_kinds()) {
        assert_eq!(fixture(&name).unwrap_or_else(|| panic!("no fixture {name}")), payments_over(&set, &name).unwrap());
    }
}

// ---- The suites ---------------------------------------------------------------------------------

pub(super) const OF_VERSION_TWO: [&str; 2] = ["payments", "hostile-payments"];

/// The streams of version 2 among `streams`, sorted.
fn of_version_two(streams: &[&'static str]) -> Vec<&'static str> {
    let mut found: Vec<&str> = streams.iter().copied().filter(|s| OF_VERSION_TWO.contains(s)).collect();
    found.sort_unstable();
    found
}

// @spec NC-GYM-CARD-PROOF-618, NC-GYM-CARD-PROOF-619
#[test]
fn the_matrix_runs_over_hostile_payments_at_every_scale_and_over_payments_from_release_on() {
    assert_eq!(of_version_two(&matrix::streams(Scale::Fast)), ["hostile-payments"]);
    for scale in [Scale::Release, Scale::Long] {
        assert_eq!(of_version_two(&matrix::streams(scale)), ["hostile-payments", "payments"], "{scale:?}");
    }
}

// The lists of version 1 beside the new streams, in their order.
// @spec NC-GYM-CARD-PROOF-170, NC-GYM-CARD-PROOF-171, NC-GYM-CARD-PROOF-172, NC-GYM-CARD-PROOF-239, NC-GYM-CARD-PROOF-240, NC-GYM-CARD-PROOF-241
#[test]
fn the_streams_of_version_one_stay_in_both_suites_as_they_were() {
    let of_later_versions = [&OF_VERSION_TWO[..], &super::fees::OF_VERSION_THREE, &super::expiry::OF_VERSION_FOUR, &super::limits::OF_VERSION_FIVE].concat();
    let of_version_one = |streams: Vec<&'static str>| streams.into_iter().filter(|s| !of_later_versions.contains(s)).collect::<Vec<_>>();
    assert_eq!(of_version_one(matrix::streams(Scale::Fast)), ["golden", "hostile", "dense"]);
    assert_eq!(of_version_one(matrix::streams(Scale::Release)), ["golden", "hostile", "dense", "dense-hostile"]);
    assert_eq!(of_version_one(matrix::streams(Scale::Long)), ["golden", "hostile", "dense", "dense-hostile", "slice"]);
    assert_eq!(of_version_one(determinism::streams(Scale::Fast)), ["short", "hostile-short"]);
    assert_eq!(of_version_one(determinism::streams(Scale::Release)), ["short", "hostile-short", "golden"]);
    assert_eq!(of_version_one(determinism::streams(Scale::Long)), ["short", "hostile-short", "golden", "slice"]);
}

// @spec NC-GYM-CARD-PROOF-617
#[test]
fn determinism_runs_payments_at_every_scale() {
    for scale in SCALES {
        assert_eq!(of_version_two(&determinism::streams(scale)), ["payments"], "{scale:?}");
    }
}

/// Runs one case of the matrix, which has to pass.
fn assert_case_of_the_matrix(scale: Scale, id: &str, assertion: &str) {
    let context = SuiteContext { case: Some(id.to_owned()), ..context(&format!("{assertion}-{}", scale.name()), scale) };
    assert_one_case(&matrix::matrix(&context).unwrap(), assertion);
}

// @spec NC-GYM-CARD-PROOF-618
#[test]
fn a_cell_and_a_process_over_hostile_payments_agree_with_a_separate_run() {
    assert_case_of_the_matrix(Scale::Fast, "hostile-payments:2,1/b1/r1/v1", "cells-equal");
    assert_case_of_the_matrix(Scale::Fast, "hostile-payments:process/1,1,1", "processes-equal");
}

// The cell belongs to the full matrix alone.
// @spec NC-GYM-CARD-PROOF-619
#[test]
fn a_cell_and_a_process_over_payments_agree_with_a_separate_run_from_release_on() {
    assert_case_of_the_matrix(Scale::Release, "payments:1,2/b7/r2/v1", "cells-equal");
    assert_case_of_the_matrix(Scale::Release, "payments:process/1,1,1", "processes-equal");
}

// @spec NC-GYM-CARD-PROOF-617
#[test]
fn two_processes_over_payments_agree() {
    assert_one_case(&determinism::determinism(&one_case("payments-runs", "runs-agree:payments")).unwrap(), "runs-agree");
}

// ---- Goldens and texts --------------------------------------------------------------------------

const TEXTS: [&str; 5] = ["stdout.txt", "statements.txt", "check.txt", "compare.txt", "texts-from.txt"];

// @spec NC-GYM-CARD-PROOF-639
#[test]
fn only_golden_and_hostile_have_goldens_and_of_the_later_versions_only_payments_has_texts() {
    assert_eq!(entries(&Golden::root()), BTreeSet::from(["golden", "hostile", "payments"].map(str::to_owned)));
    assert_eq!(entries(&Golden::root().join("payments")), TEXTS.iter().map(|f| f.to_string()).collect());
    for name in OF_VERSION_TWO {
        assert_eq!(expectation(name), Expectation::SeparateRun, "{name}");
    }
}

// @spec NC-GYM-CARD-PROOF-268, NC-GYM-CARD-PROOF-656
#[test]
fn writing_the_goldens_changes_the_five_files_and_no_text_beside_them() {
    let dir = old_goldens("texts-stay");
    for text in TEXTS {
        std::fs::write(dir.join("golden").join(text), format!("{text} as it was\n")).unwrap();
    }
    let end = write_agreed(&dir, &[candidate("golden", outputs(1)), candidate("hostile", outputs(20))], &mut Vec::new()).unwrap();
    assert_eq!(end.failed, Vec::<String>::new());
    assert_eq!(Golden::read_from(&dir.join("golden")).unwrap(), outputs(1));
    for text in TEXTS {
        assert_eq!(std::fs::read_to_string(dir.join("golden").join(text)).unwrap(), format!("{text} as it was\n"));
    }
    assert_eq!(entries(&dir.join("golden")), GOLDEN_FILES.iter().chain(&TEXTS).map(|f| f.to_string()).collect());
    assert_eq!(entries(&dir.join("hostile")), GOLDEN_FILES.iter().map(|f| f.to_string()).collect());
}

// A command that writes one of them has to name it.
// @spec NC-GYM-CARD-PROOF-656
#[test]
fn no_source_file_of_the_program_names_a_committed_text() {
    let sources = nc_gym_card::proof::scan::read_sources(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let program: Vec<_> = sources.iter().filter(|f| f.path.starts_with("src/")).collect();
    assert!(program.iter().any(|f| f.path == "src/proof/matrix.rs"));
    for text in TEXTS {
        let naming: Vec<&str> = program.iter().filter(|f| f.text.contains(text)).map(|f| f.path.as_str()).collect();
        assert_eq!(naming, Vec::<&str>::new(), "{text}");
    }
}

// ---- The coverage floor, read from a stream and the images of its run -----------------------------

/// What `payments` has to bring about. A statement counts in the first nine only with a minimum above 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Situation {
    DueTestFindsTheMinimum,
    DueTestFindsLess,
    DueTestFindsNothing,
    MinimumIsAPercentage,
    MinimumIsTheWholeBalance,
    CreditedByTheCloseOfTheDueDay,
    CreditedByTheStepAfterThat,
    CreditedByTheNextCut,
    CreditedByTheStepAfterThatCut,
    TwoPaymentsInOneWindow,
    CreditBalance,
    MarkOnAStatement,
    MarkOnTheLedger,
}
use Situation::*;

/// The instant 00:00 UTC of a day.
fn midnight(day: u32) -> u64 {
    u64::from(day) * DAY_NS
}

/// The cut statements of an account in an image, in cycle order.
fn statements<'a>(constants: &RunConstants, image: &'a Image, account: u32) -> Vec<StatementSlot<&'a [u8; 64]>> {
    let slots = (0..constants.statements()).map(|c| StatementSlot(image.slot(constants.statement(account, c))));
    slots.take_while(|z| z.status() == wire::STATEMENT_IS_CUT).collect()
}

/// The account a record pays, `None` for a record that is no PAYMENT to a ledger.
fn paid(constants: &RunConstants, record: &WireRecord) -> Option<u32> {
    if record.status_flag != status::NORMAL || record.category_code != RecordKind::Payment.code() {
        return None;
    }
    match constants.locate(record.domain_id) {
        Some(SlotId::Ledger { account }) => Some(account),
        _ => None,
    }
}

/// The situations in a well-formed stream and its run: every TICK is a step and every PAYMENT is credited by the first
/// TICK after it.
fn situations(constants: &RunConstants, records: &[WireRecord], barriers: &[Image], export: &Image) -> BTreeSet<Situation> {
    let mut found = BTreeSet::new();
    for image in barriers {
        let last_step = WorldSlot(image.slot(0)).last_settle_ns();
        for account in 0..constants.accounts() {
            let ledger = LedgerSlot(image.slot(constants.ledger(account)));
            if ledger.posted_balance() < 0 {
                found.insert(CreditBalance);
            }
            // The due test of a statement was made by the last step before this barrier, so the credits are those it found.
            let last = statements(constants, image, account).pop();
            if let Some(z) = last.filter(|z| z.minimum_due() > 0 && midnight(z.due_day() + 1) == last_step) {
                let minimum = i64::from(z.minimum_due());
                match ledger.cycle_payments() {
                    0 => drop(found.insert(DueTestFindsNothing)),
                    k if k == minimum => drop(found.insert(DueTestFindsTheMinimum)),
                    k if 0 < k && k < minimum => drop(found.insert(DueTestFindsLess)),
                    _ => {}
                }
            }
        }
    }

    let of_account: Vec<_> = (0..constants.accounts()).map(|a| statements(constants, export, a)).collect();
    for z in of_account.iter().flatten() {
        if z.minimum_due() > 2_500 {
            found.insert(MinimumIsAPercentage);
        }
        if (1..2_500).contains(&z.minimum_due()) && i64::from(z.minimum_due()) == z.new_balance() {
            found.insert(MinimumIsTheWholeBalance);
        }
        if z.flags() & statement_flags::PAST_DUE != 0 {
            found.insert(MarkOnAStatement);
        }
    }
    for account in 0..constants.accounts() {
        if LedgerSlot(export.slot(constants.ledger(account))).past_due() == wire::ACCOUNT_IS_PAST_DUE {
            found.insert(MarkOnTheLedger);
        }
    }

    let (mut window, mut step_before) = (Vec::new(), None);
    for record in records {
        window.extend(paid(constants, record));
        if record::classify(record, 1) != RecordClass::Tick {
            continue;
        }
        let step = record.timestamp_ns;
        for (i, &account) in window.iter().enumerate() {
            if window[..i].contains(&account) {
                found.insert(TwoPaymentsInOneWindow);
            }
            let cut = &of_account[account as usize];
            let asking = || cut.iter().filter(|z| z.minimum_due() > 0);
            let closes_a_due_day = |s: u64| asking().any(|z| midnight(z.due_day() + 1) == s);
            let cuts_the_next = |s: u64| cut.windows(2).any(|z| z[0].minimum_due() > 0 && midnight(z[1].cut_day()) == s);
            for (there, situation) in [
                (closes_a_due_day(step), CreditedByTheCloseOfTheDueDay),
                (step_before.is_some_and(closes_a_due_day), CreditedByTheStepAfterThat),
                (cuts_the_next(step), CreditedByTheNextCut),
                (step_before.is_some_and(cuts_the_next), CreditedByTheStepAfterThatCut),
            ] {
                if there {
                    found.insert(situation);
                }
            }
        }
        window.clear();
        step_before = Some(step);
    }
    found
}

/// Whether an accepted PAYMENT of the stream has a number not above the highest its account has taken before it.
/// `accepted` is asked for every record up to END_OF_STREAM, in order.
fn holds_an_overtaken_payment(constants: &RunConstants, records: &[WireRecord], mut accepted: impl FnMut(&WireRecord) -> bool) -> bool {
    let mut highest = vec![None; constants.accounts() as usize];
    let mut found = false;
    for record in records.iter().take_while(|r| record::classify(r, 1) != RecordClass::EndOfStream) {
        let accepted = accepted(record);
        let Some(account) = paid(constants, record).filter(|_| accepted) else { continue };
        let number = PaymentPayload(&record.payload).payment_number();
        let highest = &mut highest[account as usize];
        if highest.is_some_and(|h| number <= h) {
            found = true;
        } else {
            *highest = Some(number);
        }
    }
    found
}

// ---- The reading of the floor, on scenes made by hand -------------------------------------------

/// The statements of account 0, all that its images show, and its payments.
#[derive(Clone, Default)]
struct Scene {
    /// Day of the cut, due day, minimum, new balance and flags.
    statements: Vec<(u32, u32, u32, i64, u8)>,
    /// For each barrier: the day whose 00:00 was the last step, the statements cut by then, posted balance, credits and
    /// `past_due`.
    barriers: Vec<(u32, usize, i64, i64, u8)>,
    /// `past_due` in the export.
    past_due: u8,
    /// Account and the step that credits the payment, in half days since 1970.
    payments: Vec<(u32, u32)>,
}

/// The day of the first cut of a scene, its due day, and the day of the second cut.
const CUT: u32 = 21_190;
const DUE: u32 = 21_212;
const NEXT: u32 = 21_221;

fn small() -> RunConstants {
    RunConstants::new(&RunParams { accounts: 2, start_day: 21_184, days: 66, approvals: 1, issuers: 1, rules_version: 2, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 1 }).unwrap()
}

fn payment_to(ledger: u32, number: u16) -> WireRecord {
    let mut r = WireRecord { status_flag: status::NORMAL, category_code: RecordKind::Payment.code(), domain_id: ledger, ..WireRecord::zeroed() };
    PaymentPayload(&mut r.payload).set_payment_number(number);
    r
}

impl Scene {
    fn image(&self, last_step: u32, cut: usize, posted: i64, credits: i64, past_due: u8) -> Image {
        let constants = small();
        let mut slots = vec![[0u8; 64]; constants.slot_count() as usize];
        WorldSlot(&mut slots[0]).set_last_settle_ns(midnight(last_step));
        let mut ledger = LedgerSlot(&mut slots[constants.ledger(0) as usize]);
        ledger.set_posted_balance(posted);
        ledger.set_cycle_payments(credits);
        ledger.set_past_due(past_due);
        ledger.set_cycles_closed(cut as u16);
        for (c, &(cut_day, due_day, minimum, balance, flags)) in self.statements[..cut].iter().enumerate() {
            let mut z = StatementSlot(&mut slots[constants.statement(0, c as u32) as usize]);
            z.set_status(wire::STATEMENT_IS_CUT);
            z.set_closing_day(cut_day - 1);
            z.set_cut_day(cut_day);
            z.set_due_day(due_day);
            z.set_minimum_due(minimum);
            z.set_new_balance(balance);
            z.set_flags(flags);
        }
        Image { header: SavepointHeader::zeroed(), slots: slots.concat() }
    }

    fn situations(&self) -> BTreeSet<Situation> {
        let constants = small();
        let barriers: Vec<Image> = self.barriers.iter().map(|&(step, cut, posted, credits, mark)| self.image(step, cut, posted, credits, mark)).collect();
        let export = self.image(NEXT + 1, self.statements.len(), 0, 0, self.past_due);
        let mut records = Vec::new();
        for half in 2 * (CUT - 1)..2 * (NEXT + 3) {
            records.extend(self.payments.iter().filter(|(_, step)| *step == half).map(|(a, _)| payment_to(constants.ledger(*a), 0)));
            records.push(record::tick(u64::from(half), u64::from(half) * (DAY_NS / 2)));
        }
        situations(&constants, &records, &barriers, &export)
    }
}

/// One statement of the given minimum and balance, and a second that asks for nothing.
fn two_statements(minimum: u32, balance: i64) -> Scene {
    Scene { statements: vec![(CUT, DUE, minimum, balance, 0), (NEXT, NEXT + 22, 0, 0, 0)], ..Scene::default() }
}

// @spec NC-GYM-CARD-PROOF-629
#[test]
fn the_floor_reads_what_a_due_test_found_and_skips_statements_that_ask_for_nothing() {
    let found = |minimum, step, credits| Scene { barriers: vec![(step, 1, 0, credits, 0)], ..two_statements(minimum, 9_000) }.situations();
    let closed = DUE + 1;
    assert_eq!(found(2_500, closed, 2_500), BTreeSet::from([DueTestFindsTheMinimum]));
    assert_eq!(found(2_500, closed, 2_499), BTreeSet::from([DueTestFindsLess]));
    assert_eq!(found(2_500, closed, 1), BTreeSet::from([DueTestFindsLess]));
    assert_eq!(found(2_500, closed, 0), BTreeSet::from([DueTestFindsNothing]));
    assert_eq!(found(2_500, closed, 2_501), BTreeSet::new());
    assert_eq!(found(0, closed, 0), BTreeSet::new());
    for another_day in [DUE, closed + 1] {
        assert_eq!(found(2_500, another_day, 0), BTreeSet::new(), "no due test on {another_day}");
    }
    // With two statements cut only the second is tested.
    let second_due = NEXT + 22;
    let statements = vec![(CUT, DUE, 2_500, 9_000, 0), (NEXT, second_due, 2_500, 9_000, 0)];
    let found = |step| Scene { statements: statements.clone(), barriers: vec![(step, 2, 0, 0, 0)], ..Scene::default() }.situations();
    assert_eq!(found(second_due + 1), BTreeSet::from([DueTestFindsNothing]));
    assert_eq!(found(closed), BTreeSet::new());
}

// @spec NC-GYM-CARD-PROOF-663
#[test]
fn the_floor_tells_a_percentage_from_a_whole_balance_and_both_from_the_fixed_minimum() {
    let found = |minimum, balance| two_statements(minimum, balance).situations();
    assert_eq!(found(2_501, 250_100), BTreeSet::from([MinimumIsAPercentage]));
    assert_eq!(found(2_499, 2_499), BTreeSet::from([MinimumIsTheWholeBalance]));
    for (minimum, balance) in [(2_500, 2_500), (2_500, 250_000), (2_499, 2_600), (0, 0)] {
        assert_eq!(found(minimum, balance), BTreeSet::new(), "{minimum} of {balance}");
    }
}

// @spec NC-GYM-CARD-PROOF-630, NC-GYM-CARD-PROOF-631, NC-GYM-CARD-PROOF-632
#[test]
fn the_floor_places_a_payment_by_the_step_that_credits_it_and_only_beside_a_statement_that_asks() {
    let found = |minimum, payments: &[(u32, u32)]| Scene { payments: payments.to_vec(), ..two_statements(minimum, 9_000) }.situations();
    let (due_close, cut) = (2 * (DUE + 1), 2 * NEXT);
    for (step, situation) in [
        (due_close, CreditedByTheCloseOfTheDueDay),
        (due_close + 1, CreditedByTheStepAfterThat),
        (cut, CreditedByTheNextCut),
        (cut + 1, CreditedByTheStepAfterThatCut),
    ] {
        assert_eq!(found(2_500, &[(0, step)]), BTreeSet::from([situation]));
        assert_eq!(found(0, &[(0, step)]), BTreeSet::new(), "{situation:?}, but the statement asks for nothing");
        assert_eq!(found(2_500, &[(1, step)]), BTreeSet::new(), "{situation:?}, but by another account");
    }
    // Around them, and at the first cut, which no statement precedes.
    for step in [due_close - 1, due_close + 2, cut - 1, cut + 2, 2 * CUT, 2 * CUT + 1] {
        assert_eq!(found(2_500, &[(0, step)]), BTreeSet::new(), "{step}");
    }
    // The statement before the cut decides, not the one that is cut.
    let mut second_asks = two_statements(0, 9_000);
    second_asks.statements[1].2 = 2_500;
    for step in [cut, cut + 1] {
        assert_eq!(Scene { payments: vec![(0, step)], ..second_asks.clone() }.situations(), BTreeSet::new(), "{step}");
    }
    assert_eq!(found(2_500, &[(0, 2 * DUE), (0, 2 * DUE)]), BTreeSet::from([TwoPaymentsInOneWindow]));
    assert_eq!(found(2_500, &[(0, 2 * DUE), (1, 2 * DUE)]), BTreeSet::new());
    assert_eq!(found(2_500, &[(0, 2 * DUE), (0, 2 * DUE - 1)]), BTreeSet::new());
}

// @spec NC-GYM-CARD-PROOF-630, NC-GYM-CARD-PROOF-636
#[test]
fn a_payment_is_seen_only_with_the_status_of_a_data_record_as_the_wire_module_writes_it() {
    let constants = small();
    let ledger = constants.ledger(1);
    let written = record::payment(7, midnight(CUT), ledger, constants.auth(1), 3, 100);
    assert_eq!((paid(&constants, &written), paid(&constants, &payment_to(ledger, 3))), (Some(1), Some(1)));
    assert_eq!(paid(&constants, &WireRecord { status_flag: 0, ..written }), None);
}

// @spec NC-GYM-CARD-PROOF-633, NC-GYM-CARD-PROOF-634
#[test]
fn the_floor_sees_a_credit_balance_at_any_barrier_and_both_places_of_the_mark_at_the_end() {
    let scene = two_statements(2_500, 9_000);
    let balance = |posted| Scene { barriers: vec![(CUT + 2, 1, posted, 0, 0), (CUT + 3, 1, 5, 0, 0)], ..scene.clone() }.situations();
    assert_eq!((balance(-1), balance(0)), (BTreeSet::from([CreditBalance]), BTreeSet::new()));
    assert_eq!(Scene { past_due: 1, ..scene.clone() }.situations(), BTreeSet::from([MarkOnTheLedger]));
    assert_eq!(Scene { barriers: vec![(DUE + 2, 1, 0, 0, 1)], ..scene.clone() }.situations(), BTreeSet::new(), "a mark that is gone at the end");
    let mut marked = scene;
    marked.statements[1].4 = statement_flags::PAST_DUE;
    assert_eq!(marked.situations(), BTreeSet::from([MarkOnAStatement]));
}

// @spec NC-GYM-CARD-PROOF-636
#[test]
fn a_payment_is_overtaken_by_a_number_its_own_account_has_taken_and_only_if_it_is_accepted() {
    let constants = small();
    // Account, payment number, accepted.
    let found = |payments: &[(u32, u16, bool)]| {
        let records: Vec<WireRecord> = payments.iter().map(|(a, n, _)| payment_to(constants.ledger(*a), *n)).collect();
        let mut verdicts = payments.iter().map(|p| p.2);
        holds_an_overtaken_payment(&constants, &records, |_| verdicts.next().unwrap())
    };
    assert!(found(&[(0, 0, true), (0, 0, true)]), "a repeated number");
    assert!(found(&[(0, 5, true), (0, 4, true)]));
    assert!(found(&[(0, 5, true), (0, 6, true), (0, 5, true)]));
    assert!(!found(&[(0, 0, true), (0, 1, true), (0, 9, true)]));
    assert!(!found(&[(0, 5, true), (0, 4, false)]), "the lower one is dead-lettered");
    assert!(!found(&[(0, 5, false), (0, 4, true)]), "the higher one was never taken");
    assert!(!found(&[(0, 5, true), (1, 4, true)]), "of another account");
}

// ---- The floor ----------------------------------------------------------------------------------

/// `payments`, its run with every image, and the export.
fn payments_run() -> &'static (Stream, MemoryRun, Image) {
    static RUN: OnceLock<(Stream, MemoryRun, Image)> = OnceLock::new();
    RUN.get_or_init(|| {
        let s = stream("floor", "payments");
        let r = run(&s, true);
        let export = Image::from_bytes(&r.export).unwrap();
        (s, r, export)
    })
}

/// Each of these situations is in `payments`.
fn assert_in_payments(wanted: &[Situation]) {
    let (s, r, export) = payments_run();
    let barriers: Vec<Image> = r.images.iter().map(|(_, image)| image.clone()).collect();
    let found = situations(&run_constants(&s.manifest).unwrap(), &s.records, &barriers, export);
    let missing: Vec<_> = wanted.iter().filter(|w| !found.contains(w)).collect();
    assert!(missing.is_empty(), "payments misses {missing:?}; its parameters or its seed change, never the floor");
}

// @spec NC-GYM-CARD-PROOF-627
#[test]
fn payments_holds_a_record_of_every_kind_of_version_two() {
    let (s, ..) = payments_run();
    let controls = [RecordClass::Tick, RecordClass::Checkpoint, RecordClass::EndOfStream];
    for class in RecordKind::all(2).iter().map(|k| RecordClass::Data(*k)).chain(controls) {
        assert!(s.records.iter().any(|r| record::classify(r, 2) == class), "no {class:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-628
#[test]
fn payments_covers_the_leap_day_and_ends_after_a_third_cycle_close() {
    let (s, _, export) = payments_run();
    let constants = run_constants(&s.manifest).unwrap();
    let leap_day = parse_date("2028-02-29").unwrap();
    let days = s.manifest.params.start_date..=s.manifest.params.end_date;
    assert!(days.contains(&leap_day) && dom(leap_day) == 29);
    let most = (0..constants.accounts()).map(|a| LedgerSlot(export.slot(constants.ledger(a))).cycles_closed()).max().unwrap();
    assert!(most >= 3, "{most} cycle closes at most");
    assert!((0..constants.accounts()).any(|a| statements(&constants, export, a).len() >= 3));
}

// @spec NC-GYM-CARD-PROOF-629
#[test]
fn payments_has_due_tests_that_find_the_minimum_less_and_nothing() {
    assert_in_payments(&[DueTestFindsTheMinimum, DueTestFindsLess, DueTestFindsNothing]);
}

// @spec NC-GYM-CARD-PROOF-663
#[test]
fn payments_has_a_minimum_that_is_a_percentage_and_one_that_is_the_whole_balance() {
    assert_in_payments(&[MinimumIsAPercentage, MinimumIsTheWholeBalance]);
}

// @spec NC-GYM-CARD-PROOF-630, NC-GYM-CARD-PROOF-631
#[test]
fn payments_has_payments_on_both_sides_of_a_due_day_and_of_a_cut() {
    assert_in_payments(&[CreditedByTheCloseOfTheDueDay, CreditedByTheStepAfterThat, CreditedByTheNextCut, CreditedByTheStepAfterThatCut]);
}

// @spec NC-GYM-CARD-PROOF-632, NC-GYM-CARD-PROOF-633, NC-GYM-CARD-PROOF-634
#[test]
fn payments_has_two_payments_in_one_window_a_credit_balance_and_a_mark_in_both_places() {
    assert_in_payments(&[TwoPaymentsInOneWindow, CreditBalance, MarkOnAStatement, MarkOnTheLedger]);
}

// The oracle says which records are accepted; that the pipeline agrees with it is another suite's claim.
// @spec NC-GYM-CARD-PROOF-635, NC-GYM-CARD-PROOF-636
#[test]
fn hostile_payments_has_a_dead_lettered_payment_and_an_overtaken_one() {
    let s = stream("floor", "hostile-payments");
    let dlq = run(&s, false).dlq;
    let payment = RecordKind::Payment.code();
    let letters: Vec<WireRecord> = dlq.chunks_exact(128).map(|r| record::from_bytes(r.try_into().unwrap())).collect();
    assert!(letters.iter().any(|r| r.category_code == payment && r.dlq_reason == 11), "no PAYMENT with reason 11");
    let mut model = predict::model(&s.manifest).unwrap();
    let accepted = |r: &WireRecord| model.push(record::to_bytes(r)).dead_letter.is_none();
    assert!(holds_an_overtaken_payment(&run_constants(&s.manifest).unwrap(), &s.records, accepted));
}
