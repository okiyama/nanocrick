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
    assert!(matches!(first.index, KillIndex::At(p) if p > 0 && p < 40), "a pull before the CHECKPOINT: {first:?}");
    let second = plans[1].kill.unwrap();
    // Calls 0 and 1 of a commit are the syncs of the sinks.
    assert_eq!((second.class, second.epoch_id, second.index), (KillClass::Commit, 7, KillIndex::At(2)));
    assert!(plans[2..].iter().all(|p| p.kill.is_none()), "nothing else is killed");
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
fn life(kill: &str, drawn: KillClass, phase: Phase, commit_kind: Option<CommitKind>, survivor: u64, committed_dlq: u64) -> (LifeRecord, u64) {
    let record = LifeRecord {
        plan: Plan {
            kill: Some(parse_kill(kill)),
            topology: PlanTopology { partition: vec![3], batch: 1, ring: 1, verify: false },
            tail: Tail::default(),
        },
        drawn: Some(drawn),
        commit_kind,
        evidence: Some(Evidence { phase, epoch_id: 1, ordinal: 1, call: "x".into(), file: "-".into(), write: None, calls: None }),
        survivor,
        resumed_at: if survivor > 1 { 25 } else { 0 },
    };
    (record, committed_dlq)
}

/// Lives that between them reach everything the suite demands. Only the two plain `source` kills and the plain
/// kills of a class whose `after` is there too share a demand.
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
    ]
}

fn run(lives: Vec<(LifeRecord, u64)>) -> KillRun {
    let (lives, committed_dlq): (Vec<_>, Vec<_>) = lives.into_iter().unzip();
    let planned = lives.len() as u32;
    KillRun { lives, committed_dlq, planned, summary: String::new(), assertions: vec![], checked: vec![], end: CommandEnd::default() }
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
    // Without the only life of its sort the suite fails; only the second `source` kill (6) can be spared.
    for missing in 0..complete().len() {
        let mut lives = complete();
        let gone = lives.remove(missing).0;
        let report = judged(&[run(lives)]);
        assert_eq!(report.failures.is_empty(), missing == 6, "without {:?} {:?}: {:?}", gone.plan.kill, gone.commit_kind, report.failures);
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
    // One `tick` draw of each run became a `source` kill.
    for (class, drawn, landed) in [("commit", 8, 8), ("restore", 2, 2), ("source", 2, 4), ("egress", 2, 2), ("dlq", 2, 2), ("tick", 4, 2)] {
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
