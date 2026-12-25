// lane: proof-errors
//! The streams, the runs without errors, the list of cases and the two splits.

use super::{load, made, SCALES};
use nanocrick::Sink;
use nc_dst::scenario::HANG_LIMIT;
use nc_gym_card::proof::errors::cases::{error_cases, planned_splits, reference, run_gaps, split_gaps, splits_of, stream_fixture, stream_gaps, streams, AttackedRun, ErrorCase, Reference};
use nc_gym_card::proof::errors::files::{After, CallMade, Fault, Files, Kind, DLQ, EGRESS};
use nc_gym_card::proof::errors::{suite_failures, Engine};
use nc_gym_card::proof::fixtures::fixture;
use nc_gym_card::proof::sim::runner::PARTITIONS;
use nc_gym_card::proof::sim::tally::{CaseResult, Plan};
use nc_gym_card::proof::Scale;
use nc_gym_card::world::{mutation_kinds, PaymentParams, Rules, WorldParams};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

// @spec NC-GYM-CARD-PROOF-935, NC-GYM-CARD-PROOF-936
#[test]
fn the_two_hostile_streams_run_at_every_scale_and_the_two_unmutated_ones_at_the_larger() {
    let as_set = |scale| streams(scale).into_iter().collect::<BTreeSet<_>>();
    assert_eq!(as_set(Scale::Fast), BTreeSet::from(["hostile-short", "hostile-short-v2"]));
    for scale in [Scale::Release, Scale::Long] {
        assert_eq!(as_set(scale), BTreeSet::from(["hostile-short", "hostile-short-v2", "short", "short-v2"]));
    }
}

// @spec NC-GYM-CARD-PROOF-935, NC-GYM-CARD-PROOF-936
#[test]
fn the_streams_of_version_2_have_the_parameters_of_short_with_the_settings_of_the_design() {
    let mut payment_lead_weights = vec![1; 21];
    payment_lead_weights.push(1_000_000);
    let expected = WorldParams {
        rules: Rules::V2(PaymentParams { payment_split_permille: 500, payment_lead_weights, ..PaymentParams::default() }),
        cycle_day_min: 2,
        cycle_day_max: 4,
        ..fixture("short").unwrap().params
    };
    let (plain, hostile) = (stream_fixture("short-v2").unwrap(), stream_fixture("hostile-short-v2").unwrap());
    assert_eq!(plain.params, expected);
    assert_eq!(hostile.params, expected);
    assert!(plain.mutations.is_none());
    let request = hostile.mutations.unwrap();
    assert_eq!(request.seed, 1);
    assert_eq!(request.kinds, mutation_kinds(2).iter().map(|k| (k.to_string(), 1)).collect::<Vec<_>>());
    for name in ["short", "hostile-short"] {
        assert_eq!(stream_fixture(name).unwrap().params, fixture(name).unwrap().params);
    }
    assert!(stream_fixture("golden").is_none());
}

// @spec NC-GYM-CARD-PROOF-1113
#[test]
fn a_stream_without_a_payment_or_without_a_dead_letter_fails_the_suite() {
    for (name, payments, dead_letters, gaps) in [
        ("short-v2", 1, 0, 0),
        ("short-v2", 0, 0, 1),
        ("hostile-short-v2", 1, 1, 0),
        ("hostile-short-v2", 0, 1, 1),
        ("hostile-short-v2", 1, 0, 1),
        ("hostile-short", 0, 1, 0),
        ("hostile-short", 0, 0, 1),
        ("short", 0, 0, 0),
    ] {
        assert_eq!(stream_gaps(name, payments, dead_letters).len(), gaps, "{name}: {payments} payments, {dead_letters} dead letters");
    }
    let made = made();
    let mut without = made.reference.clone();
    without.baseline.outputs.dlq.clear();
    let failures = suite_failures(&[], &[("hostile-short".to_owned(), without)], &[0], &Plan::new());
    assert!(failures.iter().any(|f| f.contains("hostile-short") && f.contains("dead letter")), "{failures:?}");
    let of_version_2 = |payments| suite_failures(&[], &[("hostile-short-v2".to_owned(), made.reference.clone())], &[payments], &Plan::new());
    assert!(of_version_2(0).iter().any(|f| f.contains("hostile-short-v2") && f.contains("payment")), "{:?}", of_version_2(0));
    assert_eq!(of_version_2(1), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-1113
#[test]
fn the_version_2_streams_hold_payments_and_the_hostile_ones_dead_letters() {
    for name in ["short-v2", "hostile-short-v2", "hostile-short"] {
        let stream = load(name);
        let reference = reference(&stream, &Engine, HANG_LIMIT).unwrap();
        let gaps = stream_gaps(name, stream.notes.payments.len(), reference.baseline.outputs.dlq.len() / 128);
        assert!(gaps.is_empty(), "{gaps:?}");
        assert!(run_gaps(&reference).is_empty(), "{:?}", run_gaps(&reference));
    }
}

// @spec NC-GYM-CARD-PROOF-937, NC-GYM-CARD-PROOF-1116
#[test]
fn the_runs_begin_at_record_0_epoch_1_and_the_middle_epoch_and_make_calls_of_every_kind() {
    let reference = &made().reference;
    let epochs = reference.baseline.timeline.epochs.len() as u64;
    assert_eq!(reference.runs.iter().map(|r| r.from).collect::<Vec<_>>(), [0, 1, epochs.div_ceil(2)]);
    let mut seen = BTreeSet::new();
    for run in &reference.runs {
        let calls = &run.calls[0];
        // What `start` does before the pipeline: the images are looked at, then the directory of the sinks is synced.
        let of = |kind| calls.iter().position(|c| c.kind == kind);
        assert!(calls[0].kind.is_storage() && of(Kind::SyncDir) < of(Kind::EgressPush), "{:?}", &calls[..8]);
        assert_eq!(calls.iter().rev().take(2).map(|c| c.kind).collect::<Vec<_>>(), [Kind::DlqSync, Kind::EgressSync]);
        assert!(calls.iter().all(|c| !matches!(c.kind, Kind::EgressPush | Kind::DlqPush) || c.len > 0));
        seen.extend(calls.iter().map(|c| c.kind));
    }
    assert_eq!(seen, Kind::ALL.into_iter().collect());
}

/// The calls of a run with `counts` calls of the given kinds.
fn calls_of(counts: &[(Kind, usize)]) -> Vec<CallMade> {
    counts.iter().flat_map(|&(kind, n)| vec![CallMade { kind, path: "/sim/x".into(), offset: 0, len: 0 }; n]).collect()
}

/// A reference whose runs make these calls and nothing else.
fn made_up(runs: [&[(Kind, usize)]; 3]) -> Reference {
    let run = |(from, counts): (u64, &&[(Kind, usize)])| AttackedRun { from, left: Files::new(), calls: vec![calls_of(counts); 4] };
    Reference { baseline: made().reference.baseline.clone(), runs: [0, 1, 4].into_iter().zip(&runs).map(run).collect() }
}

// @spec NC-GYM-CARD-PROOF-937, NC-GYM-CARD-PROOF-938
#[test]
fn every_call_of_the_three_runs_fails_with_every_error_of_its_kind() {
    let reference = &made().reference;
    for scale in SCALES {
        let cases = error_cases("hostile-short", reference, scale);
        assert_eq!(cases.iter().map(|c| &c.id).collect::<BTreeSet<_>>().len(), cases.len(), "ids repeat");
        let covered: BTreeSet<(u64, u64, Kind, Fault)> = cases.iter().map(|c| (c.from, c.call, c.kind, c.fault)).collect();
        let mut expected = BTreeSet::new();
        for run in &reference.runs {
            for (n, call) in run.calls[0].iter().enumerate() {
                expected.extend(call.kind.faults().iter().map(|&fault| (run.from, n as u64, call.kind, fault)));
            }
        }
        assert_eq!(covered, expected, "{scale:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-941, NC-GYM-CARD-PROOF-1117
#[test]
fn call_n_of_its_kind_over_the_three_runs_fixes_the_partition_and_at_fast_how_the_storage_goes_on() {
    // Two kinds taken in turn within a run would show a numbering that is not by kind.
    let reference = made_up([&[(Kind::Rename, 2), (Kind::Exists, 3)], &[(Kind::Exists, 1), (Kind::Rename, 1)], &[(Kind::Rename, 7)]]);
    let positions = [(0, 0), (0, 1), (1, 1), (4, 0), (4, 1), (4, 2), (4, 3), (4, 4), (4, 5), (4, 6)];
    // Even: works again.
    let works = [true, false, true, false, false, true, false, true, true, false];
    for scale in SCALES {
        let cases = error_cases("s", &reference, scale);
        for (n, (from, call)) in positions.into_iter().enumerate() {
            let of: Vec<&ErrorCase> = cases.iter().filter(|c| (c.from, c.call, c.kind, c.fault) == (from, call, Kind::Rename, Fault::Late)).collect();
            let partitions: BTreeSet<_> = of.iter().map(|c| c.partition).collect();
            let afters: BTreeSet<_> = of.iter().map(|c| c.after).collect();
            let all = scale == Scale::Long;
            assert_eq!(partitions, if all { PARTITIONS.into_iter().collect() } else { BTreeSet::from([PARTITIONS[n % 4]]) }, "{scale:?}, call {n}");
            let both = BTreeSet::from([After::WorksAgain, After::KeepsFailing]);
            let one = BTreeSet::from([if works[n] { After::WorksAgain } else { After::KeepsFailing }]);
            assert_eq!(afters, if scale == Scale::Fast { one } else { both }, "{scale:?}, call {n}");
            assert_eq!(of.len(), partitions.len() * afters.len());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-937
#[test]
fn the_id_of_a_case_names_its_stream_run_call_kind_error_continuation_and_partition() {
    let cases = error_cases("s", &made_up([&[(Kind::Rename, 2)], &[], &[]]), Scale::Fast);
    let ids: Vec<&str> = cases.iter().map(|c| c.id.as_str()).collect();
    let expected = [
        "s:from-0:0:rename:full:works-again:3",
        "s:from-0:0:rename:io:works-again:3",
        "s:from-0:0:rename:late:works-again:3",
        "s:from-0:1:rename:full:keeps-failing:2,1",
        "s:from-0:1:rename:io:keeps-failing:2,1",
        "s:from-0:1:rename:late:keeps-failing:2,1",
    ];
    assert_eq!(ids, expected);
}

/// Results of these cases, all landed.
fn landed(cases: &[ErrorCase]) -> Vec<CaseResult> {
    let result = |case: &ErrorCase| {
        let mut result = CaseResult::new(case.id.as_str(), &[]);
        splits_of(case).into_iter().for_each(|split| result.fault(split, true));
        result
    };
    cases.iter().map(result).collect()
}

// @spec NC-GYM-CARD-PROOF-949
#[test]
fn both_splits_are_planned_from_the_calls_and_match_the_whole_list_of_cases_at_every_scale() {
    let reference = &made().reference;
    for scale in SCALES {
        let (cases, plan) = (error_cases("hostile-short", reference, scale), planned_splits(reference, scale));
        let mut counted: BTreeMap<String, u64> = BTreeMap::new();
        for case in &cases {
            splits_of(case).into_iter().for_each(|split| *counted.entry(split).or_default() += 1);
        }
        assert_eq!(counted, plan, "{scale:?}");
        assert_eq!(plan.len(), 4 * Kind::ALL.iter().map(|k| k.faults().len()).sum::<usize>());
        assert_eq!(split_gaps(&landed(&cases), &plan), Vec::<String>::new());
    }
    let case = error_cases("s", &made_up([&[(Kind::DlqPush, 2)], &[], &[]]), Scale::Fast).into_iter().find(|c| c.call == 1 && c.fault == Fault::Short).unwrap();
    assert_eq!(splits_of(&case), ["dlq-push short, several stages", "dlq-push short, keeps failing"]);
}

// @spec NC-GYM-CARD-PROOF-949, NC-GYM-CARD-PROOF-1110, NC-GYM-CARD-PROOF-1115
#[test]
fn a_list_one_case_short_an_error_that_did_not_land_and_a_count_of_none_each_fail_and_are_named() {
    let reference = &made().reference;
    let (cases, plan) = (error_cases("hostile-short", reference, Scale::Fast), planned_splits(reference, Scale::Fast));
    let whole = landed(&cases);
    for at in [0, cases.len() / 2, cases.len() - 1] {
        let names = splits_of(&cases[at]);
        let mut short = whole.clone();
        short.remove(at);
        let mut lost = whole.clone();
        lost[at].faults.iter_mut().for_each(|(_, landed)| *landed = false);
        for results in [short, lost] {
            let gaps = split_gaps(&results, &plan);
            assert_eq!(gaps.len(), 2, "{gaps:?}");
            assert!(names.iter().all(|name| gaps.iter().any(|gap| gap.contains(name))), "{names:?}: {gaps:?}");
            let failures = suite_failures(&results, &[("hostile-short".to_owned(), reference.clone())], &[0], &plan);
            assert!(names.iter().all(|name| failures.iter().any(|f| f.contains(name))), "{failures:?}");
        }
    }
    // A single rename fails in one stage only: the plan itself holds a count of 0.
    let one = made_up([&[(Kind::Rename, 1)], &[], &[]]);
    let gaps = split_gaps(&landed(&error_cases("s", &one, Scale::Fast)), &planned_splits(&one, Scale::Fast));
    assert!(gaps.iter().any(|g| g.contains("rename io, several stages")), "{gaps:?}");
}

/// The suite fails for these gaps of a reference as well.
fn in_the_suite(reference: Reference, gaps: &[String]) {
    let failures = suite_failures(&[], &[("hostile-short".to_owned(), reference)], &[0], &Plan::new());
    assert!(!gaps.is_empty() && gaps.iter().all(|gap| failures.iter().any(|f| f.contains(gap))), "{gaps:?}: {failures:?}");
}

// @spec NC-GYM-CARD-PROOF-1114, NC-GYM-CARD-PROOF-1110
#[test]
fn a_restarted_run_without_a_tail_in_one_of_the_sinks_fails_the_suite() {
    let reference = &made().reference;
    assert_eq!(run_gaps(reference), Vec::<String>::new());
    for run in [1, 2] {
        // The last record of the tail is a part of one.
        for sink in [EGRESS, DLQ] {
            assert_ne!(reference.runs[run].left.read(Path::new(sink)).unwrap().len() % 128, 0);
        }
        let epoch = &reference.baseline.timeline.epochs[reference.runs[run].from as usize - 1];
        for (sink, counted) in [(EGRESS, epoch.egress), (DLQ, epoch.dlq)] {
            let mut without = reference.clone();
            without.runs[run].left = reference.runs[run].left.next_process();
            let files = &without.runs[run].left;
            let mut cut = if sink == EGRESS { files.egress() } else { files.dlq() };
            cut.truncate(counted).unwrap();
            cut.sync().unwrap();
            let gaps = run_gaps(&without);
            assert!(gaps.len() == 1 && gaps[0].contains(sink), "{gaps:?}");
            in_the_suite(without, &gaps);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-950, NC-GYM-CARD-PROOF-1110
#[test]
fn calls_that_differ_between_partitions_lack_a_commit_or_lack_the_closing_syncs_fail_the_suite() {
    let reference = &made().reference;
    let spoil = |change: &dyn Fn(&mut Vec<Vec<CallMade>>)| {
        let mut other = reference.clone();
        change(&mut other.runs[2].calls);
        let gaps = run_gaps(&other);
        in_the_suite(other, &gaps);
        gaps
    };
    let in_each = |change: &dyn Fn(&mut Vec<CallMade>)| spoil(&|calls| calls.iter_mut().for_each(change));
    let gaps = spoil(&|calls| drop(calls[2].remove(0)));
    assert!(gaps.len() == 1 && gaps[0].contains("[1, 1, 1]"), "{gaps:?}");
    for lacks in [1, 2] {
        let gaps = in_each(&|calls| calls.truncate(calls.len() - lacks));
        assert!(gaps.iter().any(|g| g.contains("syncs")), "{gaps:?}");
    }
    // The storage calls of the last commit, whose header write names an image at its byte 0.
    let gaps = in_each(&|calls| {
        let header = calls.iter().rposition(|c| c.kind == Kind::WriteAt && c.offset == 0 && c.path.extension().is_none_or(|e| e != "tmp")).unwrap();
        let from = calls[..header].iter().rposition(|c| !c.kind.is_storage()).unwrap() + 1;
        let to = header + calls[header..].iter().position(|c| !c.kind.is_storage()).unwrap();
        calls.drain(from..to);
    });
    assert!(gaps.iter().any(|g| g.contains("commit")), "{gaps:?}");
}
