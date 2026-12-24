// lane: proof-kill
//! What the suite `kills` runs and what it demands of the sum of its runs, on hand-made runs.

use super::super::life::{Evidence, Phase};
use super::super::parent::{assertion, LifeRecord};
use super::super::plan::{Cut, KillClass, KillIndex, PlanTopology, Tail};
use super::super::probe::toy::parse_kill;
use super::super::schedule::CommitKind;
use super::super::suite::{FaultCount, Suite};
use super::super::CommandEnd;
use super::*;
use std::collections::BTreeSet;

fn seeded(scale: Scale) -> Vec<(&'static str, u64, u32)> {
    cases(scale)
        .iter()
        .filter_map(|c| match c.schedule {
            Schedule::Seeded { seed, kills } => Some((c.stream, seed, kills)),
            Schedule::Survivor0 => None,
        })
        .collect()
}

// @spec NC-GYM-CARD-PROOF-150, NC-GYM-CARD-PROOF-151, NC-GYM-CARD-PROOF-461, NC-GYM-CARD-PROOF-152
#[test]
fn each_scale_runs_its_number_of_seeded_schedules_over_each_of_its_streams() {
    let all = ["short", "hostile-short", "golden", "hostile"];
    for (scale, streams, seeds) in [(Scale::Fast, &all[..2], 3), (Scale::Release, &all[..], 20), (Scale::Long, &all[..], 100)] {
        let runs = seeded(scale);
        for stream in streams {
            let of: Vec<_> = runs.iter().filter(|r| r.0 == *stream).collect();
            assert!(of.iter().all(|r| r.2 == 25), "25 kills each");
            assert_eq!(of.iter().map(|r| r.1).collect::<BTreeSet<_>>().len(), seeds, "{scale:?} {stream}: distinct seeds");
            assert_eq!(of.len(), seeds);
        }
        let slice: Vec<_> = runs.iter().filter(|r| r.0 == "slice").map(|r| r.2).collect();
        assert_eq!(slice, if scale == Scale::Long { vec![300] } else { vec![] });
        assert_eq!(runs.len(), streams.len() * seeds + slice.len(), "and no other stream");
    }
}

// @spec NC-GYM-CARD-PROOF-701
#[test]
fn no_two_schedules_of_a_scale_share_a_seed_so_that_no_stream_repeats_the_draws_of_another() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let runs = seeded(scale);
        let mut by_seed = std::collections::BTreeMap::new();
        for (stream, seed, _) in &runs {
            if let Some(other) = by_seed.insert(seed, stream) {
                panic!("{scale:?}: seed {seed} is used over {other} and over {stream}");
            }
        }
        assert_eq!(by_seed.len(), runs.len());
    }
}

// @spec NC-GYM-CARD-PROOF-459
#[test]
fn every_stream_of_every_scale_gets_one_run_of_explicit_plans_that_leaves_survivor_0_twice() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let all = cases(scale);
        for stream in all.iter().map(|c| c.stream).collect::<BTreeSet<_>>() {
            assert_eq!(all.iter().filter(|c| c.stream == stream && c.schedule == Schedule::Survivor0).count(), 1, "{scale:?} {stream}");
        }
    }
    let plans = survivor_0_plans(&Barrier { position: 40, epoch_id: 7 }).unwrap();
    let first = plans[0].kill.unwrap();
    assert_eq!((first.class, first.epoch_id, first.cut), (KillClass::Source, 7, Cut::Whole));
    assert_eq!(first.index, KillIndex::At(20), "half the position of the CHECKPOINT");
    let second = plans[1].kill.unwrap();
    // Calls 0 and 1 of a commit are the syncs of the sinks.
    assert_eq!((second.class, second.epoch_id, second.index), (KillClass::Commit, 7, KillIndex::At(2)));
    assert!(plans[2..].iter().all(|p| p.kill.is_none()), "nothing else is killed");
    let nearest = survivor_0_plans(&Barrier { position: 1, epoch_id: 1 }).unwrap();
    assert_eq!(nearest[0].kill.unwrap().index, KillIndex::At(0));
    assert_eq!(survivor_0_plans(&Barrier { position: 0, epoch_id: 1 }), None);
}

// @spec NC-GYM-CARD-PROOF-457
#[test]
fn a_larger_scale_runs_every_case_of_the_smaller_ones_under_the_same_id() {
    let ids = |s| cases(s).iter().map(KillCase::id).collect::<BTreeSet<_>>();
    let (fast, release, long) = (ids(Scale::Fast), ids(Scale::Release), ids(Scale::Long));
    assert!(fast.is_subset(&release) && release.is_subset(&long));
    assert_eq!((fast.len(), release.len(), long.len()), (2 * 4, 4 * 21, 4 * 101 + 2), "the ids are distinct");
}

/// A life killed by `kill`, drawn as class `drawn`, with this evidence phase.
fn life(kill: &str, drawn: impl Into<Option<KillClass>>, phase: Phase, commit_kind: Option<CommitKind>, survivor: u64, committed_dlq: u64) -> (LifeRecord, u64) {
    let record = LifeRecord {
        plan: Plan {
            kill: Some(parse_kill(kill)),
            topology: PlanTopology { partition: vec![3], batch: 1, ring: 1, verify: false },
            tail: Tail::default(),
        },
        drawn: drawn.into(),
        commit_kind,
        evidence: Some(Evidence { phase, epoch_id: 1, ordinal: 1, call: "x".into(), file: "-".into(), write: None, calls: None }),
        survivor,
        resumed_at: if survivor > 1 { 25 } else { 0 },
    };
    (record, committed_dlq)
}

/// The finishing life of a seeded run, which draws a class and kills nothing.
fn finishing() -> (LifeRecord, u64) {
    let (mut record, dlq) = life("Tick:3:57:-", KillClass::Tick, Phase::Tick, None, 2, 1);
    (record.plan.kill, record.evidence) = (None, None);
    (record, dlq)
}

/// Lives that between them reach everything the suite demands, each demand by one life alone. The second
/// `source` kill (6), the explicit plan (10) and the finishing life (11) add nothing.
fn complete() -> Vec<(LifeRecord, u64)> {
    use KillClass::*;
    vec![
        life("Commit:1:2:-", Commit, Phase::Commit, Some(CommitKind::Creation), 1, 0),
        life("Commit:3:2:-", Commit, Phase::Commit, Some(CommitKind::Rewrite), 2, 1),
        life("Commit:14:2:-", Commit, Phase::Commit, Some(CommitKind::Cached), 3, 1),
        life("Commit:14:after:-", Commit, Phase::After, Some(CommitKind::Cached), 3, 1),
        life("Restore:3:after:-", Restore, Phase::After, None, 3, 1),
        life("Source:1:2:-", Source, Phase::Source, None, 0, 0),
        life("Source:3:52:-", Tick, Phase::Source, None, 2, 1),
        life("Egress:3:40:1", Egress, Phase::Egress, None, 2, 1),
        life("Dlq:3:2:1", Dlq, Phase::Dlq, None, 2, 1),
        life("Tick:3:57:-", Tick, Phase::Tick, None, 2, 1),
        life("Source:3:52:-", None, Phase::Source, None, 2, 1),
        finishing(),
    ]
}

fn run(lives: Vec<(LifeRecord, u64)>) -> KillRun {
    let (lives, committed_dlq): (Vec<_>, Vec<_>) = lives.into_iter().unzip();
    let planned = lives.iter().filter(|l: &&LifeRecord| l.plan.kill.is_some()).count() as u32;
    KillRun { lives, committed_dlq, planned, summary: String::new(), assertions: vec![], unjudged: None, checked: vec![], end: CommandEnd::default() }
}

fn judged(runs: &[KillRun]) -> SuiteReport {
    let mut report = SuiteReport::new(Suite::Kills, Scale::Fast);
    judge(&mut report, runs);
    report
}

// @spec NC-GYM-CARD-PROOF-146, NC-GYM-CARD-PROOF-147, NC-GYM-CARD-PROOF-148, NC-GYM-CARD-PROOF-149, NC-GYM-CARD-PROOF-460
#[test]
fn the_suite_fails_when_a_class_a_commit_kind_an_after_a_dlq_kill_or_survivor_0_was_never_reached() {
    // Spread over two runs, all demands are met: they hold for the sum.
    let mut first = complete();
    let second = first.split_off(5);
    let good = judged(&[run(first), run(second)]);
    assert_eq!(good.failures, Vec::<String>::new());
    assert!(good.assertions.values().all(|c| c.evaluated >= c.floor && c.floor >= 1 && c.failed == 0));
    // Without the only life of its sort the suite fails.
    for missing in 0..complete().len() {
        let mut lives = complete();
        let gone = lives.remove(missing).0;
        let report = judged(&[run(lives)]);
        assert_eq!(report.failures.is_empty(), [6, 10, 11].contains(&missing), "without {:?} {:?}: {:?}", gone.plan.kill, gone.commit_kind, report.failures);
    }
    // A kill past the end of a commit is not inside one: `after` alone does not reach the kind.
    let mut lives = complete();
    lives[2].0.commit_kind = Some(CommitKind::Rewrite);
    assert!(!judged(&[run(lives)]).failures.is_empty());
    // A DLQ kill while the committed offset is 0 does not do, and a kill without evidence did not land.
    let mut lives = complete();
    lives[8].1 = 0;
    assert!(!judged(&[run(lives)]).failures.is_empty());
    let mut lives = complete();
    lives[9].0.evidence = None;
    assert!(!judged(&[run(lives)]).failures.is_empty());
}

// @spec NC-GYM-CARD-PROOF-145
#[test]
fn the_kills_drawn_and_the_kills_landed_as_each_class_are_printed_side_by_side() {
    let text = judged(&[run(complete()), run(complete())]).render();
    let numbers = |class: &str| -> Vec<u64> {
        let line = text.lines().find(|l| l.trim_start().starts_with(class) && l.contains("drawn")).unwrap_or_else(|| panic!("no line for {class}:\n{text}"));
        line.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect()
    };
    // One `tick` draw of each run became a `source` kill, one `source` kill was not drawn, and the finishing life's
    // class counts nowhere.
    for (class, drawn, landed) in [("commit", 8, 8), ("restore", 2, 2), ("source", 2, 6), ("egress", 2, 2), ("dlq", 2, 2), ("tick", 4, 2)] {
        assert_eq!(numbers(class), [drawn, landed], "{class}");
    }
}

// @spec NC-GYM-CARD-PROOF-138, NC-GYM-CARD-PROOF-139, NC-GYM-CARD-PROOF-144
#[test]
fn a_run_adds_its_planned_and_landed_kills_its_checks_and_its_lives_to_the_report() {
    let mut lives = complete();
    lives.truncate(3);
    lives[2].0.evidence = None;
    let mut bad = run(lives);
    bad.assertions = vec![(assertion::LANDED, 3, 1), (assertion::RESUMED_AT, 2, 0)];
    bad.end.failed.push("life 2 exited 0".into());
    let mut report = SuiteReport::new(Suite::Kills, Scale::Fast);
    tally(&mut report, "short-seed-1", &bad);
    assert_eq!(report.faults["commit"], FaultCount { planned: 3, landed: 2 });
    let counts = |name: &str| (report.assertions[name].evaluated, report.assertions[name].failed);
    assert_eq!((counts(assertion::LANDED), counts(assertion::RESUMED_AT)), ((3, 1), (2, 0)));
    assert_eq!((report.cases_passed, report.cases_failed), (0, 1));
    assert_eq!((report.lives_resumed, report.lives_fresh), (2, 1));
    let failure = report.failures.iter().find(|f| f.contains("life 2 exited 0")).unwrap();
    assert!(failure.contains("card-year attack kills") && failure.contains("--case short-seed-1"), "{failure}");
    assert!(!report.passed());
}

/// A run of `complete` in which every check was made.
fn sound() -> KillRun {
    let mut r = run(complete());
    let kills = u64::from(r.planned);
    use assertion::*;
    r.assertions = vec![(LANDED, kills, 0), (SURVIVOR, kills, 0), (FINISHED, 1, 0), (DIGEST, 1, 0), (EPOCHS, 1, 0)];
    r
}

// @spec NC-GYM-CARD-PROOF-142, NC-GYM-CARD-PROOF-458, NC-GYM-CARD-PROOF-524
#[test]
fn a_run_in_which_a_check_was_never_made_does_not_pass_in_the_suite_or_as_a_single_case() {
    let passes = |run: &KillRun, single_case: bool| {
        let mut report = SuiteReport { single_case, ..SuiteReport::new(Suite::Kills, Scale::Fast) };
        tally(&mut report, "short-seed-1", run);
        report.passed_with(&[])
    };
    for single in [false, true] {
        assert!(passes(&sound(), single));
        assert!(!passes(&KillRun { assertions: vec![], ..sound() }, single));
        for missing in 0..5 {
            let mut run = sound();
            let gone = run.assertions.remove(missing).0;
            assert!(!passes(&run, single), "without {gone:?}");
        }
        let mut run = sound();
        run.assertions[0].1 -= 1;
        assert!(!passes(&run, single), "one kill was not judged");
    }
    // The floors: one for each planned kill, or one for each run.
    let mut report = SuiteReport::new(Suite::Kills, Scale::Fast);
    tally(&mut report, "a", &sound());
    tally(&mut report, "b", &sound());
    let floor = |name: &str| report.assertions[name].floor;
    use assertion::*;
    assert_eq!([LANDED, SURVIVOR, FINISHED, DIGEST, EPOCHS].map(floor), [22, 22, 2, 2, 2]);
    assert_eq!((report.cases_passed, report.cases_failed), (2, 0));
    let planned: u64 = report.faults.values().map(|f| f.planned).sum();
    assert_eq!(planned, 22, "the finishing lives are no faults");
}

// @spec NC-GYM-CARD-PROOF-456, NC-GYM-CARD-PROOF-552
#[test]
fn a_kill_that_was_never_started_did_not_land_and_one_that_could_not_be_judged_is_in_neither_count() {
    let mut stopped = sound();
    stopped.lives.truncate(2);
    stopped.lives[1].evidence = None;
    stopped.end.failed.push("life 1".into());
    let counts = |run: &KillRun| {
        let mut report = SuiteReport::new(Suite::Kills, Scale::Fast);
        tally(&mut report, "x", run);
        report.faults.values().fold((0, 0), |(p, l), f| (p + f.planned, l + f.landed))
    };
    assert_eq!(counts(&stopped), (11, 1));
    assert_eq!(counts(&KillRun { unjudged: Some(1), ..stopped }), (10, 1));
}
