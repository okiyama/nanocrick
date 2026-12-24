// lane: proof-sim
//! The second power cut, during the recovery from a first one (`proof-design.md` §6.4).

use super::payments::{on_pool, payments, payments_uncut};
use super::power::{hostile, path, DLQ, EGRESS};
use super::{broken, failures};
use nanocrick::savepoint::validate_bytes;
use nc_dst::scenario::{image_paths, HANG_LIMIT};
use nc_dst::world::{Method, Mode};
use nc_gym_card::proof::power::model::{Call, Keep, LostWrites, Syncs};
use nc_gym_card::proof::power::twice::*;
use nc_gym_card::proof::power::{PowerCase, Uncut, Variant, SURVIVOR};
use nc_gym_card::proof::sim::judge::{FINISHES, OUTPUTS};
use nc_gym_card::proof::sim::payments::SHORT_PAYMENTS;
use nc_gym_card::proof::sim::runner::{SweepStream, PARTITIONS};
use nc_gym_card::proof::sim::tally::{plan_gaps, CaseResult};
use nc_gym_card::proof::Scale;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;
use std::sync::OnceLock;

const SCALES: [Scale; 3] = [Scale::Fast, Scale::Release, Scale::Long];

fn streams() -> [(&'static SweepStream, &'static Uncut); 2] {
    let (stream, uncut) = hostile();
    [(stream, uncut), (&payments().0, payments_uncut())]
}

/// The recoveries of a stream at scale `fast`, made once.
fn recoveries(n: usize) -> &'static [Recovery] {
    static MADE: [OnceLock<Vec<Recovery>>; 2] = [const { OnceLock::new() }; 2];
    MADE[n].get_or_init(|| {
        let (stream, uncut) = streams()[n];
        on_pool(first_cuts(&stream.name, uncut, Scale::Fast), &|first: PowerCase| recovery(stream, uncut, &first, HANG_LIMIT).unwrap())
    })
}

/// Every second cut of a stream at scale `fast`.
fn swept(n: usize, between: Between<'_>) -> Vec<TwiceOutcome> {
    let (stream, uncut) = streams()[n];
    let cases = recoveries(n).iter().flat_map(|r| second_cuts(r, Scale::Fast).into_iter().map(move |case| (r, case))).collect();
    on_pool(cases, &|(recovery, case): (&Recovery, TwiceCase)| run_twice(stream, uncut, recovery, &case, between, HANG_LIMIT))
}

/// The same with nothing between the runs, made once.
fn whole(n: usize) -> &'static [TwiceOutcome] {
    static MADE: [OnceLock<Vec<TwiceOutcome>>; 2] = [const { OnceLock::new() }; 2];
    MADE[n].get_or_init(|| swept(n, Between::NOTHING))
}

fn results(outcomes: &[TwiceOutcome]) -> Vec<CaseResult> {
    outcomes.iter().map(|o| o.result.clone()).collect()
}

fn one(gaps: &[String], what: &[&str]) {
    assert!(gaps.len() == 1 && what.iter().all(|w| gaps[0].contains(w)), "{what:?}: {gaps:?}");
}

/// The calls of each commit of a run from record 0, found here apart from the source: from the `sync` of egress to
/// the last storage call.
fn commits(calls: &[Call]) -> Vec<Range<u64>> {
    let sync = Call::SinkSync(EGRESS.into());
    let storage = |i: &usize| matches!(calls.get(*i), Some(Call::Storage(..)));
    (0..calls.len()).filter(|&i| calls[i] == sync && storage(&(i + 2))).map(|i| i as u64..(i + 2..calls.len()).find(|i| !storage(i)).unwrap_or(calls.len()) as u64).collect()
}

// ---- Which cuts ---------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-881, NC-GYM-CARD-PROOF-882
#[test]
fn first_cuts_fall_on_each_call_of_two_commits_then_of_four_then_of_the_whole_run() {
    for (stream, uncut) in streams() {
        let commits = commits(&uncut.calls);
        let middle = uncut.baseline.timeline.epochs.len().div_ceil(2);
        assert_eq!(commits.len(), uncut.baseline.timeline.epochs.len());
        let of = |positions: &[usize]| positions.iter().flat_map(|p| commits[p - 1].clone()).collect::<BTreeSet<u64>>();
        let expected = [of(&[2, middle]), of(&[1, 2, 3, middle]), (0..uncut.calls.len() as u64).collect()];
        for ((scale, calls), keeps) in SCALES.into_iter().zip(expected).zip([(0, 0, 1), (1, 1, 1), (1, 1, 3)]) {
            let firsts = first_cuts(&stream.name, uncut, scale);
            assert_eq!(firsts.iter().map(|c| c.cut).collect::<BTreeSet<_>>(), calls, "{} {scale:?}", stream.name);
            assert!(firsts.iter().all(|c| c.from == 0 && c.variant == Variant::Sweep));
            assert_eq!(firsts.iter().map(|c| &c.id).collect::<BTreeSet<_>>().len(), firsts.len());
            for call in calls {
                let kept = |wanted: fn(&Keep) -> bool| firsts.iter().filter(|c| c.cut == call && wanted(&c.keep)).count();
                assert_eq!((kept(|k| *k == Keep::Nothing), kept(|k| *k == Keep::Everything), kept(|k| matches!(k, Keep::Seeded(_)))), keeps);
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-880, NC-GYM-CARD-PROOF-882
#[test]
fn second_cuts_fall_on_each_call_of_the_recovery_with_the_subsets_of_the_scale() {
    for recovery in (0..2).flat_map(recoveries) {
        for (scale, keeps) in SCALES.into_iter().zip([(1, 0, 1), (1, 1, 1), (1, 1, 3)]) {
            let cases = second_cuts(recovery, scale);
            assert_eq!(cases.iter().map(|c| &c.id).collect::<BTreeSet<_>>().len(), cases.len());
            for cut in 0..recovery.calls.len() as u64 {
                let kept = |wanted: fn(&Keep) -> bool| cases.iter().filter(|c| c.cut == cut && wanted(&c.keep)).count();
                assert_eq!((kept(|k| *k == Keep::Nothing), kept(|k| *k == Keep::Everything), kept(|k| matches!(k, Keep::Seeded(_)))), keeps);
            }
            assert!(cases.iter().all(|c| c.cut < recovery.calls.len() as u64 && c.id.starts_with(&recovery.first.id)));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-880, NC-GYM-CARD-PROOF-883
#[test]
fn a_recovery_runs_from_the_look_at_both_images_to_the_end_of_its_first_commit() {
    for (n, (_, uncut)) in streams().into_iter().enumerate() {
        for recovery in recoveries(n) {
            let looks = ["sp.a", "sp.b"].map(|p| Call::Storage(Method::Open(Mode::Read), path(p)));
            assert!(recovery.calls.starts_with(&looks[..1]) && recovery.calls.contains(&looks[1]), "{}", recovery.first.id);
            assert!(recovery.commits, "commits are left after the middle epoch");
            assert_eq!(recovery_gap(recovery), None);
            // Its own first commit is the one after the epoch it resumed from, and one of those the first cut allows.
            let within = commits(&uncut.calls).iter().position(|c| c.contains(&recovery.first.cut)).unwrap() as u64;
            assert!((within..=within + 1).contains(&recovery.resumed), "{}: {}", recovery.first.id, recovery.resumed);
            let valid = image_paths().iter().filter_map(|p| recovery.left.read(p)).filter(|b| validate_bytes(b).is_err()).count();
            assert_eq!(recovery.damaged, valid > 0, "{}", recovery.first.id);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-880
#[test]
fn a_recovery_after_the_last_commit_makes_none_and_is_cut_up_to_its_last_call() {
    let (stream, uncut) = streams()[1];
    let last = first_cuts(SHORT_PAYMENTS, uncut, Scale::Long).into_iter().find(|c| c.cut == uncut.calls.len() as u64 - 1).unwrap();
    let recovery = recovery(stream, uncut, &last, HANG_LIMIT).unwrap();
    assert_eq!((recovery.commits, recovery.resumed, recovery_gap(&recovery)), (false, 9, None));
    assert!(recovery.calls.ends_with(&[Call::SinkSync(EGRESS.into()), Call::SinkSync(DLQ.into())]));
    assert_eq!(allowed(&recovery, 0), 9..=9);
    assert_eq!(allowed(&recovery, recovery.calls.len() as u64 - 1), 9..=9);
}

// @spec NC-GYM-CARD-PROOF-883
#[test]
fn the_third_run_may_resume_from_the_epoch_of_the_recovery_until_its_commit_begins_and_from_the_next_once_it_ends() {
    let storage = |m: Method, p: &str| Call::Storage(m, path(p));
    let calls = vec![
        // The restore and the cutting of the sinks: 0 to 2.
        storage(Method::Open(Mode::Read), "sp.a"),
        Call::SinkTruncate(EGRESS.into()),
        Call::SinkPush(EGRESS.into()),
        // The syncs before the commit: 3 and 4.
        Call::SinkSync(EGRESS.into()),
        Call::SinkSync(DLQ.into()),
        // The commit: 5 to 8.
        storage(Method::Exists, "sp.b"),
        storage(Method::WriteAt, "sp.b"),
        storage(Method::WriteAt, "sp.b"),
        storage(Method::SyncData, "sp.b"),
    ];
    let first = PowerCase { id: "made".into(), variant: Variant::Sweep, from: 0, cut: 0, keep: Keep::Nothing };
    let recovery = Recovery { first, left: LostWrites::new(Syncs::Honest), resumed: 4, calls, commits: true, damaged: false, longer_egress: false, longer_dlq: false };
    let found: Vec<_> = (0..9).map(|cut| allowed(&recovery, cut)).collect();
    assert_eq!(found, [4..=4, 4..=4, 4..=4, 4..=4, 4..=4, 4..=5, 4..=5, 4..=5, 5..=5]);
}

// ---- The sweep -----------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-880, NC-GYM-CARD-PROOF-883, NC-GYM-CARD-PROOF-884, NC-GYM-CARD-PROOF-885, NC-GYM-CARD-PROOF-886, NC-GYM-CARD-PROOF-1121, NC-GYM-CARD-PROOF-1122
#[test]
fn both_streams_survive_a_second_power_cut_at_every_call_of_every_recovery() {
    for (n, (stream, uncut)) in streams().into_iter().enumerate() {
        let results = results(whole(n));
        assert_eq!(failures(&results), Vec::<String>::new());
        assert!(results.iter().all(|r| r.faults == [(FAULT.to_owned(), true)]));
        assert_eq!(plan_gaps(&results, &planned(recoveries(n), Scale::Fast), group), Vec::<String>::new());
        let firsts: Vec<PowerCase> = recoveries(n).iter().map(|r| r.first.clone()).collect();
        assert_eq!(first_gaps(&stream.name, uncut, Scale::Fast, &firsts), Vec::<String>::new());
    }
    let both = [whole(0), whole(1)].concat();
    assert_eq!((found_gaps(&both), loss_gaps(&both)), (vec![], vec![]));
}

// @spec NC-GYM-CARD-PROOF-1124
#[test]
fn the_first_run_has_the_partition_of_its_call_and_each_later_one_another_than_the_run_before_it() {
    let mut pairs: BTreeMap<&[usize], BTreeSet<&[usize]>> = BTreeMap::new();
    for outcome in (0..2).flat_map(whole) {
        let call: usize = outcome.result.id.split(':').nth(2).unwrap().parse().unwrap();
        let [first, second, third] = outcome.result.partitions[..] else { panic!("{}: {:?}", outcome.result.id, outcome.result.partitions) };
        assert!(first == PARTITIONS[call % 4] && first != second && second != third, "{}", outcome.result.id);
        pairs.entry(second).or_default().insert(third);
    }
    assert_eq!(pairs.len(), 4, "the recovery ran in every partition");
    assert!(pairs.values().all(|thirds| thirds.len() >= 2), "{pairs:?}");
}

// @spec NC-GYM-CARD-PROOF-514, NC-GYM-CARD-PROOF-886, NC-GYM-CARD-PROOF-1121
#[test]
fn the_report_of_attack_power_counts_second_cuts_apart_and_prints_what_they_took_for_each_rules_version() {
    let report = super::power::fast_report();
    let count = report.faults.get(FAULT).copied().unwrap_or_default();
    assert!(count.landed > 0 && count.planned == count.landed, "{count:?}");
    for version in ["rules version 1", "rules version 2"] {
        for what in ["image", "tail", "egress", "DLQ"] {
            assert!(report.notes.iter().any(|n| n.contains(FAULT) && n.contains(version) && n.contains(what)), "{version}, {what}: {:?}", report.notes);
        }
    }
}

// ---- Shown able to fail ----------------------------------------------------------------------------------

/// The number of the last `sync` of the DLQ in a recovery: the one before its commit.
fn last_dlq_sync(recovery: &Recovery) -> u64 {
    recovery.calls.iter().filter(|c| **c == Call::SinkSync(DLQ.into())).count() as u64 - 1
}

// @spec NC-GYM-CARD-PROOF-1120
#[test]
fn an_engine_that_does_not_sync_the_dlq_before_the_first_commit_of_a_recovery_fails_by_name() {
    for (n, (stream, uncut)) in streams().into_iter().enumerate() {
        let cases = recoveries(n).iter().flat_map(|r| second_cuts(r, Scale::Fast).into_iter().map(move |case| (r, case))).collect();
        let outcomes = on_pool(cases, &|(recovery, case): (&Recovery, TwiceCase)| {
            let forget = |files: &LostWrites| files.forget_sync(Path::new(DLQ), last_dlq_sync(recovery));
            run_twice(stream, uncut, recovery, &case, Between { recovery: &forget, ..Between::NOTHING }, HANG_LIMIT)
        });
        let results = results(&outcomes);
        assert!(results.iter().any(|r| broken(r).iter().any(|b| [FINISHES, OUTPUTS].contains(b))), "{}", stream.name);
        assert!(failures(&results).iter().any(|f| f.starts_with(&format!("{}:twice:", stream.name))));
    }
}

// @spec NC-GYM-CARD-PROOF-883, NC-GYM-CARD-PROOF-1120
#[test]
fn a_third_run_that_finds_the_newest_image_gone_fails_by_its_survivor() {
    let gone = |files: &LostWrites| {
        let epoch = |p: &Path| files.read(p).and_then(|b| validate_bytes(&b).ok()).map(|h| h.epoch_id);
        if let Some(newest) = image_paths().iter().filter(|p| epoch(p).is_some()).max_by_key(|p| epoch(p)) {
            files.remove_durable(newest);
        }
    };
    let (stream, uncut) = streams()[1];
    // Cuts after which one epoch alone is allowed.
    for recovery in recoveries(1).iter().step_by(5) {
        for case in second_cuts(recovery, Scale::Fast).into_iter().filter(|c| c.cut == 0 || c.cut == recovery.calls.len() as u64 - 1) {
            let outcome = run_twice(stream, uncut, recovery, &case, Between { third: &gone, ..Between::NOTHING }, HANG_LIMIT);
            assert!(broken(&outcome.result).contains(&SURVIVOR), "{}: {:?}", case.id, outcome.result.failures());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-884, NC-GYM-CARD-PROOF-1120
#[test]
fn a_second_cut_in_a_recovery_that_made_another_call_than_the_noted_one_has_not_landed() {
    let (stream, uncut) = streams()[1];
    let recovery = &recoveries(1)[3];
    let case = second_cuts(recovery, Scale::Fast).pop().unwrap();
    let mut other = recovery.clone();
    let at = case.cut as usize - 1;
    other.calls[at] = Call::Storage(Method::Len, path("sp.a"));
    let outcome = run_twice(stream, uncut, &other, &case, Between::NOTHING, HANG_LIMIT);
    assert_eq!(outcome.result.faults, [(FAULT.to_owned(), false)]);
    assert!(outcome.result.failures().iter().any(|f| f.contains(FAULT) && f.contains("did not land")));
    // One that its recovery never reaches has not landed either.
    let outcome = run_twice(stream, uncut, recovery, &TwiceCase { cut: 1 << 40, ..case }, Between::NOTHING, HANG_LIMIT);
    assert_eq!(outcome.result.faults, [(FAULT.to_owned(), false)]);
}

// @spec NC-GYM-CARD-PROOF-885, NC-GYM-CARD-PROOF-1120
#[test]
fn a_missing_second_cut_or_one_run_twice_does_not_match_the_calls_of_the_recoveries() {
    let recoveries = recoveries(1);
    let plan = planned(recoveries, Scale::Fast);
    assert_eq!(plan.values().sum::<u64>(), recoveries.iter().map(|r| 2 * r.calls.len() as u64).sum::<u64>());
    let made: Vec<CaseResult> = recoveries.iter().flat_map(|r| second_cuts(r, Scale::Fast)).map(|c| CaseResult { id: c.id, ..CaseResult::default() }).collect();
    assert_eq!(plan_gaps(&made, &plan, group), Vec::<String>::new());
    for n in [0, made.len() / 2, made.len() - 1] {
        let mut lacking = made.clone();
        let first = group(&lacking.remove(n));
        assert!(recoveries.iter().any(|r| r.first.id == first), "{first}");
        one(&plan_gaps(&lacking, &plan, group), &[&first]);
        lacking.push(lacking[0].clone());
        one(&plan_gaps(&lacking, &plan, group), &[&first]);
    }
}

// @spec NC-GYM-CARD-PROOF-1122, NC-GYM-CARD-PROOF-1120
#[test]
fn first_cuts_without_those_of_one_commit_with_a_call_missing_or_with_one_too_many_are_a_gap() {
    let uncut = streams()[1].1;
    for scale in SCALES {
        let all = first_cuts(SHORT_PAYMENTS, uncut, scale);
        let gaps = |firsts: &[PowerCase]| first_gaps(SHORT_PAYMENTS, uncut, scale, firsts);
        assert_eq!(gaps(&all), Vec::<String>::new());
        let second = commits(&uncut.calls)[1].clone();
        let without: Vec<PowerCase> = all.iter().filter(|c| !second.contains(&c.cut)).cloned().collect();
        assert!(gaps(&without).iter().any(|gap| gap.contains(&second.start.to_string())), "{scale:?}");
        for n in [0, all.len() / 2, all.len() - 1] {
            let mut lacking = all.clone();
            let gone = lacking.remove(n);
            one(&gaps(&lacking), &[&gone.cut.to_string()]);
        }
        let mut more = all.clone();
        more.push(PowerCase { cut: uncut.calls.len() as u64, id: "made".into(), ..all[0].clone() });
        assert_eq!(gaps(&more).len(), 1);
    }
}

// @spec NC-GYM-CARD-PROOF-1123, NC-GYM-CARD-PROOF-1120
#[test]
fn a_recovery_whose_noted_calls_end_before_its_commit_closes_or_after_it_is_a_gap() {
    for recovery in recoveries(1) {
        let mut open = recovery.clone();
        open.calls.pop();
        assert!(recovery_gap(&open).is_some_and(|gap| gap.contains(&recovery.first.id)), "{}", recovery.first.id);
        let mut longer = recovery.clone();
        longer.calls.push(Call::SinkPush(EGRESS.into()));
        assert!(recovery_gap(&longer).is_some());
        let mut none = recovery.clone();
        none.calls.truncate(3);
        assert!(recovery_gap(&none).is_some());
    }
}

/// An outcome at a rules version that found and took everything.
fn full(rules_version: u32) -> TwiceOutcome {
    let result = CaseResult { id: "made".into(), faults: vec![(FAULT.to_owned(), true)], ..CaseResult::default() };
    TwiceOutcome { rules_version, result, damaged: true, longer_egress: true, longer_dlq: true, loss: SecondLoss { image: true, tail: true, egress: true, dlq: true } }
}

// @spec NC-GYM-CARD-PROOF-886, NC-GYM-CARD-PROOF-1121, NC-GYM-CARD-PROOF-1120
#[test]
fn second_cuts_of_one_rules_version_that_never_found_damage_or_a_tail_or_took_nothing_are_a_gap_there() {
    assert_eq!((found_gaps(&[full(1), full(2)]), loss_gaps(&[full(1), full(2)])), (vec![], vec![]));
    let found: [(&str, fn(&mut TwiceOutcome)); 3] = [("savepoint", |o| o.damaged = false), ("egress", |o| o.longer_egress = false), ("DLQ", |o| o.longer_dlq = false)];
    let taken: [(&str, fn(&mut TwiceOutcome)); 4] = [("image", |o| o.loss.image = false), ("tail", |o| o.loss.tail = false), ("egress", |o| o.loss.egress = false), ("DLQ", |o| o.loss.dlq = false)];
    for (n, version) in ["rules version 1", "rules version 2"].into_iter().enumerate() {
        for (what, take) in found {
            let mut both = [full(1), full(2)];
            take(&mut both[n]);
            one(&found_gaps(&both), &[what, version]);
        }
        for (what, take) in taken {
            let mut both = [full(1), full(2)];
            take(&mut both[n]);
            one(&loss_gaps(&both), &[what, version]);
        }
        // One that did not land has found nothing.
        let mut both = [full(1), full(2)];
        both[n].result.faults[0].1 = false;
        assert_eq!(found_gaps(&both).len(), 3);
    }
}

// @spec NC-GYM-CARD-PROOF-1121, NC-GYM-CARD-PROOF-1120
#[test]
fn a_model_in_which_every_effect_of_a_recovery_is_durable_at_once_is_noticed_by_all_four_losses() {
    let durable = |files: &LostWrites| files.all_durable();
    let outcomes = [0, 1].map(|n| swept(n, Between { recovery: &durable, ..Between::NOTHING })).concat();
    assert_eq!(loss_gaps(&outcomes).len(), 8, "{:?}", loss_gaps(&outcomes));
}

// @spec NC-GYM-CARD-PROOF-1120
#[test]
fn the_replacements_the_tests_make_in_the_model_do_what_they_say() {
    let files = LostWrites::new(Syncs::Honest);
    assert_eq!(nanocrick::Sink::sync(&mut files.sink(Path::new(DLQ))).unwrap(), 0);
    files.replace_durable(Path::new(DLQ), &[7; 128]);
    assert_eq!(files.after_cut(Keep::Nothing).read(Path::new(DLQ)), None, "its name was never synced");
    assert_eq!(files.after_cut(Keep::Everything).read(Path::new(DLQ)), Some(vec![7; 128]));
    files.remove_durable(Path::new(DLQ));
    assert_eq!(files.after_cut(Keep::Everything).read(Path::new(DLQ)), None);
}
