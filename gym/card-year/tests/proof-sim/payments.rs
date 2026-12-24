// lane: proof-sim
//! Streams of rules version 2 in both sweeps (`proof-design.md` §6.5 to §6.7).

use super::{broken, check, context, failures, good, landed, short, short_reference};
use nanocrick::savepoint::{chunk_count, file_size, header_crc32, merkle_leaves, merkle_root, validate_bytes};
use nanocrick::{SavepointHeader, WireRecord};
use nc_abi::{bytemuck, status};
use nc_dst::scenario::{image_paths, HANG_LIMIT};
use nc_dst::SimWorld;
use nc_gym_card::proof::check::{check_image, CheckInput, CheckReport, Invariant};
use nc_gym_card::proof::fixtures::Stream;
use nc_gym_card::proof::image::Image;
use nc_gym_card::proof::pool::run_cases;
use nc_gym_card::proof::power::model::{Keep, LostWrites};
use nc_gym_card::proof::power::{self, commit_of_call, in_partitions, planned_cuts, planned_in_partitions, uncut, PowerCase, PowerOutcome, Uncut, Variant};
use nc_gym_card::proof::sim::cases::{self, fault_cases, fault_streams, required_faults, Case, CaseKind, FlipRow, Reference, NO_TRACE};
use nc_gym_card::proof::sim::judge::{check_final, judge_evaluated, Observed, FINISHES, INVARIANTS, NO_HANG, OUTPUTS};
use nc_gym_card::proof::sim::payments::{commit_kinds, commit_of_op, images, kind_gaps, payment_streams, row_gaps, CommitKind, InCommits, SHORT_PAYMENTS};
use nc_gym_card::proof::sim::runner::{SweepStream, PARTITIONS};
use nc_gym_card::proof::sim::tally::{plan_gaps, CaseResult};
use nc_gym_card::proof::sim::versions::{floor_gaps, floors, required, skipped_notes, stream_gaps, version_notes, version_trace_gaps, StreamRun};
use nc_gym_card::proof::sim::{load_short_payments, run_case, run_case_damaged};
use nc_gym_card::proof::{Scale, Suite};
use nc_gym_card::world::Kind;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

const SCALES: [Scale; 3] = [Scale::Fast, Scale::Release, Scale::Long];
const SUITES: [Suite; 2] = [Suite::Sim, Suite::Power];
/// The epoch ids of the nine barriers; the uncredited payments are in the image of the fifth.
const EPOCHS: [u64; 9] = [1, 2, 11, 24, 25, 26, 33, 56, 61];
const UNCREDITED: u64 = 5;
/// Slots by the slot plan for 64 accounts, two cycles and 16 approvals.
const LEDGER: u32 = 65;
const STATEMENT: u32 = 129;

pub fn on_pool<C: Send, R: Send>(cases: Vec<C>, run: &(dyn Fn(C) -> R + Sync)) -> Vec<R> {
    run_cases(cases, run)
}

/// `short-payments` and its reference runs, made once.
pub fn payments() -> &'static (SweepStream, Reference) {
    static MADE: OnceLock<(SweepStream, Reference)> = OnceLock::new();
    MADE.get_or_init(|| {
        let stream = load_short_payments(&context("payments", Scale::Fast)).unwrap();
        let reference = cases::reference(&stream, HANG_LIMIT).unwrap();
        (stream, reference)
    })
}

pub fn payments_uncut() -> &'static Uncut {
    static UNCUT: OnceLock<Uncut> = OnceLock::new();
    UNCUT.get_or_init(|| uncut(&payments().0, Variant::Sweep, HANG_LIMIT).unwrap())
}

fn barrier_images() -> &'static Vec<Image> {
    static IMAGES: OnceLock<Vec<Image>> = OnceLock::new();
    IMAGES.get_or_init(|| images(&payments().0, &payments().1.baseline, HANG_LIMIT).unwrap())
}

fn field(slot: &[u8; 64], at: usize, bytes: usize) -> u64 {
    slot[at..at + bytes].iter().rev().fold(0, |value, byte| value << 8 | u64::from(*byte))
}

/// Changes the slots of a savepoint file and makes every hash of it fit.
fn resealed(file: &[u8], change: impl Fn(u32, &mut [u8])) -> Vec<u8> {
    let mut file = file.to_vec();
    let mut header: SavepointHeader = bytemuck::pod_read_unaligned(&file[..128]);
    let slots = 4096..4096 + header.slot_count as usize * 64;
    file[slots.clone()].chunks_exact_mut(64).enumerate().for_each(|(n, slot)| change(n as u32, slot));
    let slots = file[slots].to_vec();
    let leaves = file_size(header.slot_count) as usize - (chunk_count(header.slot_count) as usize * 32).div_ceil(4096) * 4096;
    for (n, leaf) in merkle_leaves(&slots).iter().enumerate() {
        file[leaves + n * 32..][..32].copy_from_slice(leaf);
    }
    header.state_root = merkle_root(&slots);
    header.header_crc32 = header_crc32(&header);
    file[..128].copy_from_slice(bytemuck::bytes_of(&header));
    validate_bytes(&file).expect("a resealed image is valid");
    file
}

/// The newest valid file without payment bytes in any LEDGER slot: all of them, or `payments_window` alone.
fn without_payments(files: [Option<Vec<u8>>; 2], window_alone: bool) -> Option<(usize, Vec<u8>)> {
    let valid = files.into_iter().enumerate().filter_map(|(n, bytes)| Some((validate_bytes(bytes.as_ref()?).ok()?.epoch_id, n, bytes?)));
    let (_, n, bytes) = valid.max_by_key(|(epoch, ..)| *epoch)?;
    let lose = |slot: u32, bytes: &mut [u8]| {
        if (LEDGER..STATEMENT).contains(&slot) {
            bytes[32..38].fill(0);
            if !window_alone {
                bytes[38..40].fill(0);
                bytes[48..56].fill(0);
            }
        }
    };
    Some((n, resealed(&bytes, lose)))
}

fn run_of(stream: &str, rules_version: u32, results: Vec<CaseResult>) -> StreamRun {
    StreamRun { stream: stream.to_owned(), rules_version, results }
}

fn one(gaps: &[String], what: &[&str]) {
    assert!(gaps.len() == 1 && what.iter().all(|w| gaps[0].contains(w)), "{what:?}: {gaps:?}");
}

// ---- The stream -------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-870
#[test]
fn short_payments_has_the_parameters_the_openings_the_refusals_and_the_barriers_of_the_design() {
    let (stream, reference) = payments();
    assert_eq!((stream.name.as_str(), stream.manifest.kind(), stream.constants.slot_count()), (SHORT_PAYMENTS, Kind::Edited, 1281));
    let params = &stream.manifest.params;
    assert_eq!((params.accounts, params.approvals_per_account, params.issuers, params.settlement_period_s), (64, 16, 4, 43_200));
    assert_eq!((params.start_date, params.end_date), (21_184, 21_243));
    let epochs = &reference.baseline.timeline.epochs;
    assert_eq!(epochs.iter().map(|e| e.epoch_id).collect::<Vec<_>>(), EPOCHS);
    assert_eq!(epochs.iter().map(|e| e.dlq).collect::<Vec<_>>(), [0, 1, 2, 2, 3, 3, 3, 3, 3]);
    // Four accounts are open: they alone have a credit limit.
    let auth_limits: Vec<u32> = (1..LEDGER).filter(|&slot| barrier_images()[0].slot(slot) != &[0; 64]).map(|slot| slot - 1).collect();
    assert_eq!(auth_limits, [0, 24, 40, 63]);
    // Between the TICK and the CHECKPOINT of the fifth barrier stand the two payments and nothing else.
    let at = epochs[UNCREDITED as usize - 1].ingress as usize - 1;
    let kinds = |range: std::ops::Range<usize>| stream.records[range].iter().map(|r: &WireRecord| r.status_flag).collect::<Vec<_>>();
    assert_eq!(kinds(at..at + 1), [status::CHECKPOINT]);
    assert_eq!(kinds(at - 3..at)[0], status::TICK);
    assert!(kinds(at - 2..at).iter().all(|k| *k != status::TICK));
}

// @spec NC-GYM-CARD-PROOF-870
#[test]
fn the_images_of_short_payments_hold_the_statements_payments_and_marks_of_the_design() {
    let images = barrier_images();
    // balance, payments_window, payments_next, payments_cycle and past_due of a LEDGER slot.
    let ledger = |position: usize, account: u32| {
        let slot = images[position - 1].slot(LEDGER + account);
        [field(slot, 0, 8), field(slot, 32, 6), field(slot, 38, 2), field(slot, 48, 8), field(slot, 56, 1)]
    };
    assert_eq!([4, 5, 6, 7, 8].map(|p| ledger(p, 0)), [[30_000, 0, 0, 0, 0], [30_000, 2_500, 1, 0, 1], [27_500, 0, 1, 2_500, 1], [27_500, 0, 1, 0, 0], [27_500, 0, 1, 0, 1]]);
    assert_eq!([4, 5, 6, 7, 8].map(|p| ledger(p, 63)), [[3_000, 0, 0, 0, 0], [4_000, 1_000, 1, 0, 1], [4_000, 0, 1, 1_000, 1], [5_000, 0, 1, 0, 0], [6_000, 0, 1, 0, 1]]);
    assert_eq!([4, 5, 6, 7, 8].map(|p| ledger(p, 24)[1..].to_vec()), [vec![0; 4], vec![0, 0, 0, 1], vec![0, 0, 0, 1], vec![0; 4], vec![0, 0, 0, 1]]);
    // Whether a statement is cut, its minimum payment and the payments on it.
    let statement = |position: usize, account: u32, cycle: u32| {
        let slot = images[position - 1].slot(STATEMENT + 2 * account + cycle);
        (slot[40], field(slot, 44, 4), field(slot, 48, 8))
    };
    for (account, minimum, paid) in [(0, 2_500, 2_500), (24, 1_000, 0), (40, 1_000, 0), (63, 1_000, 1_000)] {
        assert_eq!((statement(1, account, 0).0, statement(2, account, 0)), (0, (1, minimum, 0)), "account {account}");
        assert_eq!((statement(6, account, 1).0, statement(7, account, 1)), (0, (1, 2_500, paid)), "account {account}");
    }
}

// @spec NC-GYM-CARD-PROOF-870
#[test]
fn the_commit_with_the_uncredited_payments_changes_six_pages_far_apart_and_those_around_it_as_many_or_more() {
    let images = barrier_images();
    // A commit in place writes over the image of the epoch before the last.
    let changed = |position: usize| {
        let (old, new) = (&images[position - 3].slots, &images[position - 1].slots);
        old.chunks(4096).zip(new.chunks(4096)).enumerate().filter(|(_, (a, b))| a != b).map(|(page, _)| page).collect::<Vec<_>>()
    };
    assert_eq!(changed(5), [0, 1, 2, 10, 14, 19]);
    for position in 3..=9 {
        assert!([0, 1, 2, 10, 14, 19].iter().all(|page| changed(position).contains(page)), "position {position}: {:?}", changed(position));
    }
}

// @spec NC-GYM-CARD-PROOF-870, NC-GYM-CARD-PROOF-878
#[test]
fn both_slot_writes_of_the_commit_with_the_uncredited_payments_show_a_tear_at_half_their_length() {
    let (stream, reference) = payments();
    let baseline = &reference.baseline;
    let inside = |op| commit_of_op(&baseline.log, baseline.restore_ops, 0, op) == Some(UNCREDITED);
    let slot_writes: Vec<_> = baseline.log.iter().filter(|o| inside(o.index) && o.offset >= 4096 && o.length >= 4096 * 10).collect();
    assert_eq!(slot_writes.len(), 2);
    let halves: Vec<Case> = fault_cases(SHORT_PAYMENTS, reference, Scale::Fast)
        .into_iter()
        .filter(|c| matches!(c.kind, CaseKind::TornWrite { op, at } if slot_writes.iter().any(|w| w.index == op && w.length / 2 == at)))
        .collect();
    assert_eq!(halves.len(), 2);
    for case in halves {
        let result = run_case(stream, reference, &case, HANG_LIMIT);
        assert_eq!((result.failures(), &result.faults), (vec![], &vec![("torn write".to_owned(), true)]), "{}", case.id);
    }
}

// @spec NC-GYM-CARD-PROOF-889
#[test]
fn every_fixture_of_the_sweeps_ends_in_a_clean_barrier() {
    let clean = |stream: &SweepStream| stream.notes.barriers.last_key_value().map(|(_, b)| b.clean);
    assert_eq!(clean(&payments().0), Some(true));
    for name in ["short", "hostile-short", "hostile-payments", "payments", "dense-hostile"] {
        let made = Stream::load(name, &super::scratch(&format!("clean-{name}"))).unwrap();
        assert_eq!(clean(&SweepStream::new(name, made.manifest, made.records).unwrap()), Some(true), "{name}");
    }
}

// ---- The sweeps over it --------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-871
#[test]
fn short_payments_survives_every_crash_tear_and_flip_of_the_fast_scale() {
    let (stream, reference) = payments();
    let results = on_pool(fault_cases(SHORT_PAYMENTS, reference, Scale::Fast), &|case: Case| run_case(stream, reference, &case, HANG_LIMIT));
    assert_eq!(failures(&results), Vec::<String>::new());
    assert!(results.len() > 200);
}

// @spec NC-GYM-CARD-PROOF-871, NC-GYM-CARD-PROOF-872, NC-GYM-CARD-PROOF-873
#[test]
fn the_simulator_sweeps_short_payments_at_every_scale_then_hostile_payments_then_payments_too() {
    assert_eq!(SCALES.map(payment_streams), [vec![SHORT_PAYMENTS], vec![SHORT_PAYMENTS, "hostile-payments"], vec![SHORT_PAYMENTS, "hostile-payments", "payments"]]);
}

// @spec NC-GYM-CARD-PROOF-874
#[test]
fn short_payments_survives_a_power_cut_after_every_call_of_the_three_runs() {
    let (stream, uncut) = (&payments().0, payments_uncut());
    assert_eq!((uncut.restarts.iter().map(|r| r.from).collect::<Vec<_>>(), &uncut.gaps), (vec![1, UNCREDITED], &vec![]));
    let outcomes = power::sweep(stream, uncut, Variant::Sweep, Scale::Fast, on_pool);
    let results: Vec<CaseResult> = outcomes.into_iter().map(|o| o.result).collect();
    assert_eq!(failures(&results), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-871, NC-GYM-CARD-PROOF-874, NC-GYM-CARD-PROOF-875, NC-GYM-CARD-PROOF-878, NC-GYM-CARD-PROOF-888
#[test]
fn the_reports_of_both_suites_print_each_rules_version_the_commits_that_matter_and_the_invariants_left_out() {
    for (report, faults) in [(super::fast_report(), vec!["crash", "torn write"]), (super::power::fast_report(), vec!["power cut"])] {
        let line = |parts: &[&str]| report.notes.iter().any(|n| parts.iter().all(|p| n.contains(p)));
        for version in ["rules version 1", "rules version 2"] {
            assert!(faults.iter().all(|fault| line(&[version, fault, "planned", "landed"])), "{version}: {:?}", report.notes);
            assert!([NO_HANG, FINISHES, OUTPUTS, INVARIANTS].iter().all(|name| line(&[version, name, "evaluated"])), "{version}");
        }
        for kind in CommitKind::ALL {
            assert!(faults.iter().all(|fault| line(&[kind.name(), fault])), "{}", kind.name());
        }
        for invariant in ["recon_breaks", "ticks_ignored", "approval_flags"] {
            assert!(line(&[SHORT_PAYMENTS, invariant, "not well formed"]), "{invariant}");
        }
    }
}

// ---- The commits that matter ---------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-878
#[test]
fn the_images_tell_which_commits_hold_an_uncredited_payment_a_due_test_and_a_new_statement() {
    use CommitKind::{DueTest, StatementCut, Uncredited};
    let kinds = commit_kinds(&payments().0.constants, barrier_images());
    let none = BTreeSet::new;
    let expected = [none(), [StatementCut].into(), none(), none(), [Uncredited, DueTest].into(), none(), [StatementCut].into(), [DueTest].into(), none()];
    assert_eq!(kinds, expected);
}

// @spec NC-GYM-CARD-PROOF-878
#[test]
fn a_statement_without_a_minimum_payment_makes_neither_a_cut_nor_a_due_test_that_matters() {
    let mut images = barrier_images().clone();
    for image in &mut images {
        // Every minimum payment to 0.
        image.slots.chunks_exact_mut(64).enumerate().filter(|(n, _)| (129..257).contains(n)).for_each(|(_, slot)| slot[44..48].fill(0));
    }
    let kinds = commit_kinds(&payments().0.constants, &images);
    let matter: Vec<usize> = (0..9).filter(|&n| !kinds[n].is_empty()).collect();
    assert_eq!((matter, &kinds[4]), (vec![4], &BTreeSet::from([CommitKind::Uncredited])));
}

// @spec NC-GYM-CARD-PROOF-878
#[test]
fn an_operation_and_a_call_belong_to_the_commit_they_are_made_in() {
    let (_, reference) = payments();
    let baseline = &reference.baseline;
    let of = |op: u64| commit_of_op(&baseline.log, baseline.restore_ops, 0, op);
    assert_eq!(of(baseline.restore_ops - 1), None);
    let positions: Vec<Option<u64>> = (baseline.restore_ops..baseline.log.len() as u64).map(of).collect();
    assert!(positions.is_sorted() && positions[0] == Some(1) && positions.last() == Some(&Some(9)), "{positions:?}");
    assert_eq!(positions.iter().copied().collect::<BTreeSet<_>>().len(), 9);

    // In `power` a commit counts from its first storage call; the calls between two commits belong to none.
    for (from, calls) in [(0, &payments_uncut().calls), (UNCREDITED, &payments_uncut().restarts[1].calls)] {
        let of: Vec<Option<u64>> = (0..calls.len() as u64).map(|cut| commit_of_call(calls, from, cut)).collect();
        assert_eq!((of[0], *of.last().unwrap()), (None, None));
        assert_eq!(of.iter().flatten().copied().collect::<BTreeSet<_>>(), (from + 1..=9).collect());
        assert!(of.iter().flatten().is_sorted());
    }
}

// @spec NC-GYM-CARD-PROOF-878, NC-GYM-CARD-PROOF-1120
#[test]
fn a_suite_without_a_landed_crash_tear_or_power_cut_in_one_kind_of_commit_fails_and_names_both() {
    for faults in [vec!["crash", "torn write"], vec!["power cut"]] {
        let all: InCommits = CommitKind::ALL.into_iter().flat_map(|kind| faults.iter().map(move |fault| ((kind, *fault), 1))).collect();
        assert_eq!(kind_gaps(&faults, &all), Vec::<String>::new());
        for (kind, fault) in all.keys() {
            let mut lacking = all.clone();
            lacking.remove(&(*kind, *fault));
            one(&kind_gaps(&faults, &lacking), &[kind.name(), fault]);
            lacking.insert((*kind, *fault), 0);
            one(&kind_gaps(&faults, &lacking), &[kind.name(), fault]);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-879, NC-GYM-CARD-PROOF-1120
#[test]
fn a_suite_in_which_one_row_has_no_flip_after_an_uncredited_payment_fails_and_names_the_row() {
    let all = BTreeSet::from(FlipRow::ALL);
    assert_eq!(row_gaps(&all), Vec::<String>::new());
    for row in FlipRow::ALL {
        let mut lacking = all.clone();
        lacking.remove(&row);
        one(&row_gaps(&lacking), &[row.name()]);
    }
}

// ---- Rules versions apart ------------------------------------------------------------------------------

/// Results that land every required kind once over every required stream.
fn complete(suite: Suite, scale: Scale) -> Vec<StreamRun> {
    required(suite, scale).into_iter().map(|r| run_of(r.stream, r.rules_version, r.kinds.iter().map(|kind| landed(kind, true)).collect())).collect()
}

// @spec NC-GYM-CARD-PROOF-877
#[test]
fn the_streams_and_kinds_each_scale_requires_are_written_out() {
    for scale in SCALES {
        let sim = required(Suite::Sim, scale);
        let swept: BTreeSet<&str> = fault_streams(scale).into_iter().chain(payment_streams(scale)).chain(cases::stall_streams(scale).into_iter().map(|(name, _)| name)).collect();
        assert_eq!(sim.iter().map(|r| r.stream).collect::<BTreeSet<_>>(), swept, "{scale:?}");
        let of = |name: &str| sim.iter().find(|r| r.stream == name).unwrap();
        let faults = |r: &nc_gym_card::proof::sim::versions::Required| r.kinds.iter().cloned().collect::<BTreeSet<String>>();
        // 3 kinds of crash and tear, 24 flips, 4 flips in a run directory.
        let with_directory: BTreeSet<String> = required_faults().into_iter().filter(|k| !k.starts_with("stall")).chain(FlipRow::ALL.map(cases::directory_fault)).collect();
        assert_eq!(with_directory.len(), 31);
        assert_eq!((faults(of("short")), of("short").rules_version), (with_directory.clone(), 1));
        assert_eq!((faults(of(SHORT_PAYMENTS)), of(SHORT_PAYMENTS).rules_version), (with_directory, 2));
        assert_eq!((of("dense-hostile").kinds.clone(), of("dense-hostile").rules_version), (vec!["stall egress".to_owned(), "stall dlq".to_owned()], 1));
        let power = required(Suite::Power, scale);
        let expected: BTreeMap<&str, u32> = [("short", 1), ("hostile-short", 1), ("short-without-first-checkpoint", 1), (SHORT_PAYMENTS, 2)].into();
        assert_eq!(power.iter().map(|r| (r.stream, r.rules_version)).collect::<BTreeMap<_, _>>(), expected);
        let twice: BTreeSet<&str> = power.iter().filter(|r| r.kinds.iter().any(|k| k == power::twice::FAULT)).map(|r| r.stream).collect();
        assert_eq!(twice, power::twice::STREAMS.into());
    }
}

// @spec NC-GYM-CARD-PROOF-877, NC-GYM-CARD-PROOF-1120
#[test]
fn a_suite_that_lacks_a_stream_or_a_landed_fault_of_one_kind_over_one_stream_fails_and_names_them() {
    for (suite, scale) in SUITES.into_iter().flat_map(|suite| SCALES.map(|scale| (suite, scale))) {
        let all = complete(suite, scale);
        assert_eq!(stream_gaps(suite, scale, &all), Vec::<String>::new());
        for n in 0..all.len() {
            let mut lacking = all.clone();
            let gone = lacking.remove(n);
            assert!(stream_gaps(suite, scale, &lacking).iter().any(|gap| gap.contains(&gone.stream)), "{}", gone.stream);
            for k in 0..all[n].results.len() {
                let kind = &all[n].results[k].faults[0].0;
                let mut never_made = all.clone();
                never_made[n].results.remove(k);
                one(&stream_gaps(suite, scale, &never_made), &[&gone.stream, kind]);
                let mut lost = all.clone();
                lost[n].results.push(landed(kind, false));
                one(&stream_gaps(suite, scale, &lost), &[&gone.stream, kind]);
            }
        }
    }
    // A tear without a trace stands for no tear that shows.
    let mut hidden = complete(Suite::Sim, Scale::Fast);
    let of_payments = hidden.iter_mut().find(|r| r.stream == SHORT_PAYMENTS).unwrap();
    let tear = of_payments.results.iter_mut().find(|r| r.faults[0].0 == "torn write").unwrap();
    *tear = landed(&format!("torn write{NO_TRACE}"), true);
    one(&stream_gaps(Suite::Sim, Scale::Fast, &hidden), &[SHORT_PAYMENTS, "torn write"]);
}

/// A case that made these checks.
fn checked(names: &[&'static str]) -> CaseResult {
    let mut result = CaseResult::new("made", names);
    names.iter().for_each(|name| result.check(name, true, String::new));
    result
}

// @spec NC-GYM-CARD-PROOF-876, NC-GYM-CARD-PROOF-1120
#[test]
fn an_assertion_evaluated_once_less_than_its_floor_at_version_2_fails_whatever_version_1_evaluated() {
    for (suite, scale) in SUITES.into_iter().flat_map(|suite| SCALES.map(|scale| (suite, scale))) {
        let table = floors(suite, scale);
        let conditional: &[&str] = if suite == Suite::Sim { &nc_gym_card::proof::sim::CONDITIONAL } else { &[power::SURVIVOR, FINISHES, OUTPUTS, INVARIANTS] };
        assert_eq!(table.iter().map(|(name, _)| *name).collect::<BTreeSet<_>>(), conditional.iter().copied().chain([NO_HANG]).collect());
        assert!(table.iter().all(|(_, floor)| *floor >= 1), "{table:?}");
        let made = |less: Option<&str>| {
            let of = |(name, floor): &(&'static str, u64)| vec![checked(&[*name]); (*floor - u64::from(less == Some(*name))) as usize];
            table.iter().flat_map(of).collect::<Vec<_>>()
        };
        assert_eq!(floor_gaps(suite, scale, &[run_of(SHORT_PAYMENTS, 2, made(None))]), Vec::<String>::new());
        for (name, _) in table {
            let runs = [run_of("short", 1, made(None)), run_of(SHORT_PAYMENTS, 2, made(Some(name)))];
            one(&floor_gaps(suite, scale, &runs), &[name, "rules version 2"]);
        }
        assert_eq!(floor_gaps(suite, scale, &[run_of("short", 1, made(None))]).len(), table.len());
    }
}

// @spec NC-GYM-CARD-PROOF-848, NC-GYM-CARD-PROOF-1120
#[test]
fn the_tears_of_one_rules_version_cannot_stand_in_for_those_of_the_other() {
    let tears = |shown: usize, hidden: usize| {
        let of = |kind: &str| [vec![landed(kind, true); shown], vec![landed(&format!("{kind}{NO_TRACE}"), true); hidden]].concat();
        [of("torn write"), of("torn header")].concat()
    };
    let gaps = |one: Vec<CaseResult>, two: Vec<CaseResult>| version_trace_gaps(&[run_of("short", 1, one), run_of(SHORT_PAYMENTS, 2, two)]);
    assert_eq!(gaps(tears(1, 2), tears(1, 2)), Vec::<String>::new());
    let weak = gaps(tears(100, 0), tears(1, 8));
    assert!(weak.len() == 2 && weak.iter().all(|gap| gap.contains("rules version 2")), "{weak:?}");
    let weak = gaps(tears(1, 8), tears(100, 0));
    assert!(weak.len() == 2 && weak.iter().all(|gap| gap.contains("rules version 1")), "{weak:?}");
}

// @spec NC-GYM-CARD-PROOF-875
#[test]
fn the_counts_of_the_two_rules_versions_are_printed_apart() {
    let mut second = vec![landed("crash", true), landed("crash", false), checked(&[OUTPUTS])];
    second.push(checked(&[OUTPUTS]));
    let notes = version_notes(&[run_of("short", 1, vec![landed("crash", true)]), run_of("golden", 1, vec![landed("crash", true)]), run_of(SHORT_PAYMENTS, 2, second)]);
    let line = |version: &str, what: &str| notes.iter().find(|n| n.contains(version) && n.contains(what)).unwrap_or_else(|| panic!("{version}, {what}: {notes:?}"));
    assert!(line("rules version 1", "crash").contains("2 planned, 2 landed"));
    assert!(line("rules version 2", "crash").contains("2 planned, 1 landed"));
    assert!(line("rules version 2", OUTPUTS).contains("evaluated in 2 cases"));
}

// ---- Invariants that were not evaluated ----------------------------------------------------------------

/// The final image of the run without faults, checked with or without the earlier image and the ingress.
fn check_of_final(earlier: bool, ingress: bool) -> Observed {
    let (stream, reference) = payments();
    let image = Image::from_bytes(&reference.baseline.outputs.export).unwrap();
    let before = &barrier_images()[7].slots;
    let report = check_image(&CheckInput {
        constants: &stream.constants,
        well_formed: false,
        header: &image.header,
        slots: &image.slots,
        clean: Some(true),
        egress: Some(&reference.baseline.outputs.egress),
        previous: earlier.then_some(&before[..]),
        payments: ingress.then_some(&stream.notes.payments),
    });
    Observed { checked: Some(report), ..good() }
}

fn judged(observed: &Observed) -> CaseResult {
    let mut result = CaseResult::new("made", &[INVARIANTS]);
    judge_evaluated(&payments().0, observed, &mut result);
    result
}

// @spec NC-GYM-CARD-PROOF-889, NC-GYM-CARD-PROOF-1120
#[test]
fn a_judge_without_the_earlier_image_or_without_the_ingress_fails_the_case_and_names_what_it_left_out() {
    let whole = judged(&check_of_final(true, true));
    assert_eq!(whole.failures(), Vec::<String>::new());
    assert_eq!(whole.skipped.iter().map(|(i, _)| *i).collect::<Vec<_>>(), [Invariant::ReconBreaks, Invariant::TicksIgnored, Invariant::ApprovalFlags]);
    for (earlier, ingress, named) in [(false, true, vec!["V18", "V23"]), (true, false, vec!["V22"])] {
        let result = judged(&check_of_final(earlier, ingress));
        assert_eq!(broken(&result), [INVARIANTS]);
        let detail = &check(&result, INVARIANTS).unwrap().detail;
        assert!(named.iter().all(|name| detail.contains(name)), "{detail}");
    }
    // One that no list names, neither among the evaluated nor among the skipped.
    let mut silent = check_of_final(true, true);
    silent.checked.as_mut().unwrap().evaluated.retain(|i| *i != Invariant::V(20));
    assert!(check(&judged(&silent), INVARIANTS).unwrap().detail.contains("V20"));
}

// @spec NC-GYM-CARD-PROOF-889
#[test]
fn a_stream_of_rules_version_1_needs_the_invariants_of_that_version_and_a_well_formed_one_all_of_them() {
    let (stream, reference) = (short(), short_reference());
    let world = SimWorld::new();
    nc_gym_card::proof::sim::runner::run(&world, &nc_gym_card::proof::sim::runner::RunSetup::new(stream, PARTITIONS[0]));
    let checked = check_final(stream, image_paths().map(|p| world.file(&p)), &reference.baseline.outputs.egress).unwrap();
    let judged = |checked: CheckReport| {
        let mut result = CaseResult::new("made", &[INVARIANTS]);
        judge_evaluated(stream, &Observed { checked: Some(checked), ..good() }, &mut result);
        result
    };
    assert_eq!((judged(checked.clone()).failures(), judged(checked.clone()).skipped), (vec![], vec![]));
    let mut lacking = checked;
    lacking.evaluated.retain(|i| *i != Invariant::ReconBreaks);
    lacking.skipped.push((Invariant::ReconBreaks, "made"));
    assert!(check(&judged(lacking), INVARIANTS).unwrap().detail.contains("recon_breaks"));
}

// @spec NC-GYM-CARD-PROOF-889, NC-GYM-CARD-PROOF-1120
#[test]
fn a_case_of_either_suite_whose_checker_does_not_know_the_barriers_fails() {
    let (stream, reference) = payments();
    let mut notes = (*stream.notes).clone();
    notes.barriers.clear();
    let blind = SweepStream { notes: notes.into(), ..stream.clone() };
    let crash = fault_cases(SHORT_PAYMENTS, reference, Scale::Fast).into_iter().find(|c| matches!(c.kind, CaseKind::Crash { op: 40, .. })).unwrap();
    assert_eq!(broken(&run_case(&blind, reference, &crash, HANG_LIMIT)), [INVARIANTS]);
    let cut = payments_uncut().cases(SHORT_PAYMENTS, Variant::Sweep, Scale::Fast).into_iter().find(|c| c.cut == 40).unwrap();
    assert_eq!(broken(&power::run_case(&blind, payments_uncut(), &cut, HANG_LIMIT).result), [INVARIANTS]);
}

// @spec NC-GYM-CARD-PROOF-888
#[test]
fn each_invariant_left_out_is_printed_for_its_stream_with_the_reason_and_the_number_of_cases() {
    let with = |skipped: Vec<(Invariant, &'static str)>| CaseResult { skipped, ..checked(&[INVARIANTS]) };
    let recon = (Invariant::ReconBreaks, "the stream is not well formed");
    let notes = skipped_notes(&[
        run_of("short", 1, vec![with(vec![])]),
        run_of(SHORT_PAYMENTS, 2, vec![with(vec![recon]), with(vec![recon, (Invariant::V(18), "no image of an earlier epoch")]), with(vec![])]),
    ]);
    assert_eq!(notes.len(), 2, "{notes:?}");
    let line = |name: &str| notes.iter().find(|n| n.contains(name) && n.contains(SHORT_PAYMENTS)).unwrap();
    assert!(line("recon_breaks").contains("not well formed") && line("recon_breaks").contains("2 cases"), "{notes:?}");
    assert!(line("V18").contains("no image of an earlier epoch") && line("V18").contains("1 case"), "{notes:?}");
}

// ---- A restart that loses payments ---------------------------------------------------------------------

/// The cases whose restart failed because of its outputs.
fn differing(results: &[CaseResult]) -> usize {
    results.iter().filter(|r| broken(r).contains(&OUTPUTS)).count()
}

// @spec NC-GYM-CARD-PROOF-1120
#[test]
fn a_restart_that_loses_the_payment_bytes_or_the_uncredited_payment_alone_fails_attack_sim_by_name() {
    let (stream, reference) = payments();
    let lose = |world: &SimWorld, window_alone: bool| {
        let paths = image_paths();
        if let Some((n, bytes)) = without_payments(paths.each_ref().map(|p| world.file(p)), window_alone) {
            world.lock().files.put(&paths[n], bytes);
        }
    };
    let of_kind = |wanted: fn(&CaseKind) -> bool| fault_cases(SHORT_PAYMENTS, reference, Scale::Fast).into_iter().filter(|c| wanted(&c.kind)).collect::<Vec<_>>();
    for window_alone in [false, true] {
        for (cases, name) in [(of_kind(|k| matches!(k, CaseKind::Crash { .. })), "crash"), (of_kind(|k| matches!(k, CaseKind::Flip { row: FlipRow::Older, .. })), "flip")] {
            let results = on_pool(cases, &|case: Case| run_case_damaged(stream, reference, &case, HANG_LIMIT, &|world| lose(world, window_alone)));
            assert!(differing(&results) > 0, "{name}, window alone: {window_alone}");
            let named = failures(&results);
            assert!(named.iter().any(|f| f.starts_with(SHORT_PAYMENTS) && f.contains(name) && f.contains(OUTPUTS)), "{named:?}");
        }
    }
    // The same cases with nothing lost.
    let whole = on_pool(of_kind(|k| matches!(k, CaseKind::Crash { .. })), &|case: Case| run_case_damaged(stream, reference, &case, HANG_LIMIT, &|_| {}));
    assert_eq!(failures(&whole), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-1120
#[test]
fn a_restart_that_loses_the_payment_bytes_or_the_uncredited_payment_alone_fails_attack_power_by_name() {
    let (stream, uncut) = (&payments().0, payments_uncut());
    let lose = |files: &LostWrites, window_alone: bool| {
        let paths = image_paths();
        if let Some((n, bytes)) = without_payments(paths.each_ref().map(|p| files.read(p)), window_alone) {
            files.replace_durable(&paths[n], &bytes);
        }
    };
    let cases = || uncut.cases(SHORT_PAYMENTS, Variant::Sweep, Scale::Fast).into_iter().filter(|c| c.from == 0 && c.keep == Keep::Nothing).collect::<Vec<PowerCase>>();
    let run = |damage: &(dyn Fn(&LostWrites) + Sync)| -> Vec<CaseResult> {
        let outcomes: Vec<PowerOutcome> = on_pool(cases(), &|case: PowerCase| power::run_case_in(stream, uncut, &case, PARTITIONS[(case.cut % 4) as usize], damage, HANG_LIMIT));
        outcomes.into_iter().map(|o| o.result).collect()
    };
    for window_alone in [false, true] {
        let results = run(&|files| lose(files, window_alone));
        assert!(differing(&results) > 0, "window alone: {window_alone}");
        assert!(failures(&results).iter().any(|f| f.starts_with(SHORT_PAYMENTS) && f.contains(OUTPUTS)));
    }
    assert_eq!(failures(&run(&|_| {})), Vec::<String>::new());
}

// ---- Every partition at the scale long -----------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-845, NC-GYM-CARD-PROOF-887
#[test]
fn a_cut_has_the_partition_of_its_call_and_at_long_all_four_except_in_the_controls() {
    let whole = |variant, scale| super::power::short_uncut().cases("short", variant, scale);
    for (variant, scale) in [Variant::Sweep, Variant::NamesNotSynced, Variant::SyncsIgnored].into_iter().flat_map(|v| SCALES.map(|s| (v, s))) {
        let cases = whole(variant, scale);
        let mut of_cut: BTreeMap<(u64, u64, String), Vec<&[usize]>> = BTreeMap::new();
        let made = in_partitions(cases.clone(), scale);
        assert_eq!(made.iter().map(|(c, _)| &c.id).collect::<BTreeSet<_>>().len(), made.len(), "ids are unique");
        for (case, partition) in &made {
            of_cut.entry((case.from, case.cut, format!("{:?}", case.keep))).or_default().push(partition);
        }
        assert_eq!(of_cut.len(), cases.len());
        for ((_, cut, _), partitions) in &of_cut {
            assert!(partitions.contains(&PARTITIONS[(cut % 4) as usize]));
            let expected = if variant == Variant::Sweep && scale == Scale::Long { 4 } else { 1 };
            assert_eq!((partitions.len(), partitions.iter().collect::<BTreeSet<_>>().len()), (expected, expected), "{variant:?} {scale:?}");
        }
        // The case a smaller scale has too keeps its id.
        assert!(cases.iter().all(|c| made.iter().any(|(m, p)| m.id == c.id && *p == PARTITIONS[(c.cut % 4) as usize])));
    }
}

// @spec NC-GYM-CARD-PROOF-772, NC-GYM-CARD-PROOF-887, NC-GYM-CARD-PROOF-1120
#[test]
fn a_sweep_at_long_without_one_of_the_partitions_does_not_match_the_calls_and_names_the_run() {
    let uncut = super::power::short_uncut();
    let plan = planned_in_partitions("short", Variant::Sweep, uncut, Scale::Long);
    let cases = in_partitions(uncut.cases("short", Variant::Sweep, Scale::Long), Scale::Long);
    let results = |without: Option<&[usize]>| -> Vec<CaseResult> { cases.iter().filter(|(_, p)| Some(*p) != without).map(|(c, _)| CaseResult { id: c.id.clone(), ..CaseResult::default() }).collect() };
    let gaps = |results: &[CaseResult]| plan_gaps(results, &plan, |r| r.id.rsplitn(3, ':').last().unwrap().to_owned());
    assert_eq!(gaps(&results(None)), Vec::<String>::new());
    assert_eq!(plan.values().sum::<u64>(), 4 * planned_cuts("short", Variant::Sweep, uncut, Scale::Long).values().sum::<u64>());
    for partition in PARTITIONS {
        let found = gaps(&results(Some(partition)));
        assert!(!found.is_empty() && found.iter().all(|gap| gap.contains("short:cut")), "{partition:?}: {found:?}");
    }
    for scale in [Scale::Fast, Scale::Release] {
        assert_eq!(planned_in_partitions("short", Variant::Sweep, uncut, scale), planned_cuts("short", Variant::Sweep, uncut, scale));
    }
}

// @spec NC-GYM-CARD-PROOF-887
#[test]
fn a_case_runs_in_the_partition_it_is_given_and_restarts_in_another() {
    let uncut = super::power::short_uncut();
    let case = uncut.cases("short", Variant::Sweep, Scale::Fast).into_iter().find(|c| c.cut == 50).unwrap();
    for partition in PARTITIONS {
        let result = power::run_case_in(short(), uncut, &case, partition, &|_| {}, HANG_LIMIT).result;
        assert_eq!(result.failures(), Vec::<String>::new());
        assert!(result.partitions[0] == partition && result.partitions[1] != partition);
    }
}
