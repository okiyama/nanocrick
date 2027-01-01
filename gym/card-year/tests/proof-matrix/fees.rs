// lane: proof-compare
//! The fixtures of rules version 3 and their floor: `fees`, whose late fees are the world leaf's to prove, and
//! `hostile-fees`, whose payments come out of turn and too late (`proof-design.md` §3).

use super::*;
use nanocrick::WireRecord;
use nc_gym_card::proof::fixtures::fees_over;
use nc_gym_card::proof::image::export_bytes;
use nc_gym_card::wire::{statement_flags, PaymentPayload, RunConstants, RunParams, DAY_NS};
use nc_gym_card::world::LateFeeParams;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// A stand-in for the set `fees` of `world-design.md` §2.5, told from every other set by its amounts.
fn fees_set() -> WorldParams {
    let Rules::V3(payments, _) = Rules::of(3) else { unreachable!() };
    WorldParams { rules: Rules::V3(payments, LateFeeParams { late_fee_first: 17, late_fee_repeat: 23 }), accounts: 3, ..slice() }
}

pub(super) const OF_VERSION_THREE: [&str; 2] = ["fees", "hostile-fees"];

// @spec NC-GYM-CARD-PROOF-1084
#[test]
fn fees_is_the_set_it_is_built_over_with_nothing_changed() {
    let f = fees_over(&fees_set(), "fees").expect("the fixture");
    assert_eq!((f.name.as_str(), f.params, f.mutations), ("fees", fees_set(), None));
    assert_eq!(fixture("fees").expect("a name of the program"), fees_over(&WorldParams::fees(), "fees").unwrap());
    assert!(NAMES.contains(&"fees"));
}

// @spec NC-GYM-CARD-PROOF-1085
#[test]
fn hostile_fees_applies_every_kind_of_version_three_once_in_one_request_under_seed_three() {
    let f = fees_over(&fees_set(), "hostile-fees").expect("the fixture");
    let request = f.mutations.as_ref().expect("a mutated stream");
    let mut kinds = request.kinds.clone();
    kinds.sort();
    let mut every: Vec<(String, u32)> = mutation_kinds(3).iter().map(|k| (k.to_string(), 1)).collect();
    every.sort();
    assert_eq!(every.len(), 45);
    assert_eq!((&f.params, request.seed, kinds), (&fees_set(), 3, every));
    assert_eq!(fixture("hostile-fees").expect("a name of the program"), fees_over(&WorldParams::fees(), "hostile-fees").unwrap());
    assert!(NAMES.contains(&"hostile-fees"));
}

// @spec NC-GYM-CARD-PROOF-1084, NC-GYM-CARD-PROOF-1085
#[test]
fn no_other_name_is_a_fixture_over_the_set_fees() {
    for name in ["golden", "slice", "payments", "hostile-payments", "fee", "Fees", "fees-", "hostile-fees-", "hostile-fees-payment_flood", ""] {
        assert_eq!(fees_over(&fees_set(), name), None, "{name:?}");
    }
    assert_eq!(fixture("hostile-fees-payment_flood"), None);
}

// @spec NC-GYM-CARD-PROOF-639
#[test]
fn no_fixture_of_rules_version_three_has_goldens_or_texts() {
    for name in OF_VERSION_THREE {
        assert_eq!(fixture(name).expect(name).params.rules.version(), 3);
        assert!(!committed(name).exists(), "{name}");
        assert_eq!(expectation(name), Expectation::SeparateRun, "{name}");
    }
    // Whatever stands there is of version 1 or 2.
    for name in entries(&Golden::root()) {
        assert!(fixture(&name).unwrap_or_else(|| panic!("{name} is no fixture")).params.rules.version() < 3, "{name}");
    }
}

// ---- The floor ----------------------------------------------------------------------------------

/// Whether a PAYMENT passes the checks of `rules-design.md` §3.3 and §3.4, read from the record alone.
fn is_accepted(constants: &RunConstants, record: &WireRecord) -> bool {
    let bytes = record::to_bytes(record);
    let whole = |from: usize, width: usize| bytes[from..from + width].iter().rev().fold(0u64, |v, b| v << 8 | u64::from(*b));
    let RunParams { start_day, days, .. } = *constants.params();
    let (start, days) = (u64::from(start_day) * DAY_NS, u64::from(days) * DAY_NS);
    let (account_slot, amount) = (whole(64, 4), whole(24, 8).cast_signed());
    let accounts = u64::from(constants.accounts());
    // Host checks: CRC present and right, status, reserved bytes, layout.
    record::is_sealed(record)
        && whole(44, 1) == 1
        && whole(22, 1) == 0x01
        && bytes[45..64].iter().all(|b| *b == 0)
        && whole(23, 1) == 0xA0
        // Application checks.
        && whole(20, 2) == 5
        && (start - DAY_NS..start + days).contains(&whole(8, 8))
        && (1..=99_999_999).contains(&amount)
        && whole(32, 8) == 0
        && (1..=accounts).contains(&account_slot)
        && whole(16, 4) == account_slot + accounts
        && whole(68, 2) <= 65_534
        && bytes[70..].iter().all(|b| *b == 0)
}

/// How many accepted payments have a number that no accepted one of their account before them has, below the highest of
/// those: by one to five, and by more.
fn out_of_turn(constants: &RunConstants, records: &[WireRecord]) -> [usize; 2] {
    let mut before: BTreeMap<u32, BTreeSet<u16>> = BTreeMap::new();
    let mut found = [0; 2];
    for record in records.iter().take_while(|r| r.status_flag != 0xFE).filter(|r| is_accepted(constants, r)) {
        let number = PaymentPayload(&record.payload).payment_number();
        let numbers = before.entry(record.domain_id).or_default();
        let behind = numbers.last().map_or(0, |highest| highest.saturating_sub(number));
        if numbers.insert(number) && behind > 0 {
            found[usize::from(behind > 5)] += 1;
        }
    }
    found
}

// The reading of the floor, on payments made by hand.
// @spec NC-GYM-CARD-PROOF-1186
#[test]
fn the_floor_counts_a_number_not_seen_before_by_its_distance_to_the_highest_of_its_own_account() {
    let params = RunParams { accounts: 2, start_day: 21_184, days: 60, approvals: 4, issuers: 4, rules_version: 3, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 1 };
    let constants = RunConstants::new(&params).unwrap();
    let at = 21_190 * DAY_NS;
    let to = |account: u32, number: u16| record::payment(1, at, 3 + account, 1 + account, number, 100);
    let count = |records: &[WireRecord]| out_of_turn(&constants, records);
    assert_eq!(count(&[to(0, 0), to(0, 1), to(0, 2)]), [0, 0], "in order");
    assert_eq!(count(&[to(0, 6), to(0, 5), to(0, 1), to(0, 0)]), [2, 1], "T2 of the rules");
    assert_eq!(count(&[to(0, 6), to(0, 6), to(0, 5), to(0, 5)]), [1, 0], "a repeat is no payment out of turn");
    assert_eq!(count(&[to(0, 6), to(1, 5), to(1, 0)]), [1, 0], "the other account counts for itself");
    assert_eq!(count(&[to(0, 9), record::end_of_stream(at), to(0, 8)]), [0, 0], "behind the end");
    let rejected = |change: fn(&mut WireRecord)| {
        let mut record = to(0, 9);
        change(&mut record);
        record::reseal(&mut record);
        count(&[record, to(0, 8)])
    };
    assert_eq!(rejected(|_| {}), [1, 0]);
    assert_eq!(rejected(|r| r.primary_value = 0), [0, 0]);
    assert_eq!(rejected(|r| r.domain_id = 4), [0, 0]);
    assert_eq!(rejected(|r| r.timestamp_ns = 0), [0, 0]);
    let mut damaged = to(0, 9);
    damaged.primary_value += 1;
    assert_eq!(count(&[damaged, to(0, 8)]), [0, 0], "a wrong CRC");
}

/// A fixture of version 3, its run with every image, and the export.
fn whole_run(name: &'static str) -> &'static (Stream, MemoryRun, Image) {
    static FEES: OnceLock<(Stream, MemoryRun, Image)> = OnceLock::new();
    static HOSTILE: OnceLock<(Stream, MemoryRun, Image)> = OnceLock::new();
    let made = if name == "fees" { &FEES } else { &HOSTILE };
    made.get_or_init(|| {
        let s = stream("floor-of-three", name);
        let r = run(&s, true);
        let export = Image::from_bytes(&r.export).unwrap();
        (s, r, export)
    })
}

// @spec NC-GYM-CARD-PROOF-1186
#[test]
fn hostile_fees_has_a_payment_that_is_taken_out_of_turn_and_fees_has_none() {
    let (s, ..) = whole_run("hostile-fees");
    let constants = run_constants(&s.manifest).unwrap();
    // The reading above accepts what the oracle accepts.
    let mut model = predict::model(&s.manifest).unwrap();
    let mut payments = 0;
    for (i, r) in s.records.iter().enumerate() {
        let taken = model.push(record::to_bytes(r)).dead_letter.is_none();
        if r.category_code == 5 && r.status_flag == 0x01 {
            assert_eq!(is_accepted(&constants, r), taken, "record {i}");
            payments += 1;
        }
    }
    let [near, far] = out_of_turn(&constants, &s.records);
    println!("{payments} payments, {near} out of turn by one to five, {far} by more");
    assert!(near > 0, "hostile-fees has no payment one to five below the highest; its parameters change, never the floor");
    let (s, ..) = whole_run("fees");
    assert_eq!(out_of_turn(&run_constants(&s.manifest).unwrap(), &s.records), [0, 0], "fees is well formed");
}

// @spec NC-GYM-CARD-PROOF-1186
#[test]
fn hostile_fees_has_a_payment_that_comes_more_than_five_numbers_late() {
    let (s, ..) = whole_run("hostile-fees");
    let [near, far] = out_of_turn(&run_constants(&s.manifest).unwrap(), &s.records);
    println!("{far} payments more than five numbers late");
    assert!(far > 0, "hostile-fees has {near} payments one to five below and {far} further below; its parameters change, never the floor");
}

/// The barriers of a run at which a LEDGER slot has an owed number, and the slots.
fn owed(name: &'static str) -> Vec<(u64, usize)> {
    let (s, r, _) = whole_run(name);
    assert_eq!(r.images.len(), r.epochs.epochs.len());
    assert!(r.images.len() > 300, "a year of barriers");
    let field = wire::field(SlotKind::Ledger, "payments_owed", 3).unwrap();
    let mut found = vec![];
    for (epoch, image) in &r.images {
        let ledgers = slots(image, &s.manifest, SlotKind::Ledger);
        found.extend(ledgers.iter().enumerate().filter(|(_, slot)| field.read(slot) != 0).map(|(account, _)| (*epoch, account)));
    }
    found
}

// @spec NC-GYM-CARD-PROOF-1187
#[test]
fn hostile_fees_has_an_owed_number_in_an_image() {
    let found = owed("hostile-fees");
    let accounts: BTreeSet<usize> = found.iter().map(|(_, account)| *account).collect();
    println!("owed numbers in {} slots of images, of {} accounts", found.len(), accounts.len());
    assert!(!found.is_empty(), "no image of hostile-fees has an owed number; its parameters change, never the floor");
}

// @spec NC-GYM-CARD-PROOF-1188
#[test]
fn fees_has_no_owed_number_in_any_image() {
    assert_eq!(owed("fees"), []);
}

// @spec NC-GYM-CARD-PROOF-1098
#[test]
fn the_exports_of_fees_and_hostile_fees_differ_in_a_late_fee() {
    let of = |name: &'static str| {
        let (s, _, export) = whole_run(name);
        let read = |kind, field| {
            let field = wire::field(kind, field, 3).unwrap();
            slots(export, &s.manifest, kind).iter().map(|slot| field.read(slot)).collect::<Vec<i128>>()
        };
        [read(SlotKind::Statement, "late_fee"), read(SlotKind::Ledger, "cycle_late_fee")].concat()
    };
    let (sound, hostile) = (of("fees"), of("hostile-fees"));
    assert_eq!(sound.len(), hostile.len());
    let differ = sound.iter().zip(&hostile).filter(|(a, b)| a != b).count();
    println!("{differ} late fees differ, {} of fees and {} of hostile-fees are not 0", sound.iter().filter(|f| **f != 0).count(), hostile.iter().filter(|f| **f != 0).count());
    assert!(differ > 0, "the mutations change no late fee; the parameters of hostile-fees change, never the floor");
    // The mark is what a fee goes with, so the read places are the right ones.
    let (s, _, export) = whole_run("fees");
    for slot in slots(export, &s.manifest, SlotKind::Statement) {
        let fee = wire::field(SlotKind::Statement, "late_fee", 3).unwrap().read(&slot);
        assert!(fee == 0 || StatementSlot(&slot).flags() & statement_flags::PAST_DUE != 0);
    }
}

// ---- The suites `matrix` and `determinism` over `fees` ------------------------------------------

/// At the scale `release`: a cell and a process of `matrix` over `fees`, and `determinism` over each stream it adds there.
// @spec NC-GYM-CARD-PROOF-240, NC-GYM-CARD-PROOF-1090, NC-GYM-CARD-PROOF-1092
#[test]
fn a_cell_and_a_process_over_fees_and_the_two_runs_of_each_added_stream_pass_at_the_scale_release() {
    let release = |id: &str| SuiteContext { case: Some(id.to_owned()), ..context(&format!("release-{}", id.replace([':', '/', ','], "-")), Scale::Release) };
    for id in ["fees:1,1,1/b7/r2/v1", "fees:process/2,1"] {
        let report = matrix::matrix(&release(id)).unwrap();
        assert!(report.passed() && report.cases_passed == 1, "{}", report.render());
    }
    let fast = determinism::streams(Scale::Fast);
    for name in determinism::streams(Scale::Release).into_iter().filter(|name| !fast.contains(name)) {
        let context = release(&format!("runs-agree:{name}"));
        let report = determinism::determinism(&context).unwrap();
        assert!(report.passed() && report.cases_passed == 1, "{}", report.render());
        assert_both_ran(&context, "runs", name);
    }
    // Neither is part of the scale `fast`.
    assert!(matrix::matrix(&SuiteContext { scale: Scale::Fast, ..release("fees:process/3") }).is_err());
    assert!(determinism::determinism(&SuiteContext { scale: Scale::Fast, ..release("runs-agree:fees") }).is_err());
}

// @spec NC-GYM-CARD-PROOF-1093
#[test]
fn two_runs_of_fees_whose_exports_differ_in_one_late_fee_do_not_agree() {
    let (s, run, export) = whole_run("fees");
    let outputs = |export: &[u8]| Golden::of(s.ingress_sha256, &run.egress, &run.dlq, export).digest;
    let first = ProcessRun { digest: outputs(&run.export), epochs: run.epochs.clone() };
    assert_eq!(same_run(&first, &first.clone()), Ok(()));
    // The last late fee that was charged, one cent higher.
    let constants = run_constants(&s.manifest).unwrap();
    let field = wire::field(SlotKind::Statement, "late_fee", 3).unwrap();
    let slot = constants.slots(SlotKind::Statement).filter(|id| field.read(export.slot(*id as u32)) != 0).last().expect("a late fee") as usize;
    let mut slots = export.slots.clone();
    let at = slot * 64 + field.range().start;
    let fee = u16::from_le_bytes([slots[at], slots[at + 1]]);
    slots[at..at + 2].copy_from_slice(&(fee + 1).to_le_bytes());
    let bytes = export_bytes(&Image { slots, ..export.clone() });
    let digest = outputs(&bytes);
    let failure = same_run(&first, &ProcessRun { digest, epochs: run.epochs.clone() }).unwrap_err();
    assert!(failure.contains("the digests differ"), "{failure}");
    // The line of the last barrier shows it as well, whatever the digest says.
    let mut epochs = run.epochs.clone();
    epochs.epochs.last_mut().unwrap().state_root = Image::from_bytes(&bytes).unwrap().header.state_root;
    let failure = same_run(&first, &ProcessRun { epochs, ..first.clone() }).unwrap_err();
    assert!(failure.contains("epoch line 365 differs"), "{failure}");
}
