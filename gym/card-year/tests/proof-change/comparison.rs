// lane: proof-change
//! The runs of a comparison, what a stream has, and the suite itself.
use super::*;
use nc_gym_card::proof::change::facts::Facts;
use nc_gym_card::proof::change::judge::{judge, outcome, Comparison, Outcome};
use nc_gym_card::proof::change::runs::{facts_of, outputs_of_the_oracle, plan, whole, Executable, KillPlace, Maker, PlannedLife, PlannedRun, Run, RunId, Stream};
use nc_gym_card::proof::change::{change, compared, report_of, streams_of};
use nc_gym_card::proof::compare::payments::{limits::RUN_TAG, outputs_of};
use nc_gym_card::proof::fixtures::{fixture, make};
use nc_gym_card::proof::plan::{Cut, Kill, KillClass, KillIndex};
use nc_gym_card::proof::{predict, rundir, Scale, Suite, SuiteContext};
use std::collections::BTreeSet;
use std::time::Duration;

/// A stream in a directory below `scratch`, as the suite makes it.
pub fn made(scratch: &Path, name: &str, edge: &EdgeStream) -> Stream {
    let dir = scratch.join(format!("{name}-stream"));
    edge.write(&dir, "change").unwrap();
    Stream::read(name, &dir).unwrap()
}

pub fn maker(scratch: &Path) -> Maker {
    Maker { executable: Executable::of(Path::new(EXE)).unwrap(), scratch: scratch.to_owned(), quiet: Duration::from_secs(300) }
}

/// The facts by the tables of the oracle, so that no process is started.
fn facts(stream: &Stream) -> Facts {
    let tables = outputs_of(&mut predict::model(&stream.manifest).unwrap(), &stream.records).tables;
    Facts::of(&stream.constants, &stream.records, &stream.notes, &mut |epoch| Ok(tables[&epoch].clone())).unwrap()
}

/// The versions and stops of a run, and its kills as a plan writes them.
fn told_lives(run: &PlannedRun) -> Vec<(u32, Option<u64>)> {
    run.lives.iter().map(|life| (life.version, life.stop)).collect()
}

fn by_id(runs: &[PlannedRun], id: RunId) -> &PlannedRun {
    runs.iter().find(|run| run.id == id).unwrap_or_else(|| panic!("no run {id}"))
}

fn processes(runs: &[PlannedRun]) -> usize {
    runs.iter().map(|run| run.lives.len()).sum()
}

/// Requires the table of `proof-design.md` §9.7 of a plan: the epochs of T1, `E` of the last change, the epoch of the last
/// kill, the changes of T3 and the epoch at which N4 changes.
fn is_the_table(runs: &[PlannedRun], changes: &[u64], after: u64, back_and_forth: &[u64], n4: u64) {
    let e = *changes.last().unwrap();
    let ids: Vec<RunId> = [RunId::T0]
        .into_iter()
        .chain(changes.iter().map(|&e| RunId::T1(e)))
        .chain([KillPlace::Reading, KillPlace::Commit, KillPlace::Restore, KillPlace::After].map(RunId::T2))
        .chain([RunId::T3])
        .chain((1..=5).map(RunId::N))
        .collect();
    assert_eq!(runs.iter().map(|run| run.id).collect::<Vec<_>>(), ids);
    let lives = |id| told_lives(by_id(runs, id));
    assert_eq!(lives(RunId::T0), [(5, None)]);
    for &e in changes {
        assert_eq!(lives(RunId::T1(e)), [(4, Some(e)), (5, None)]);
    }
    for (place, required, killed) in [
        (KillPlace::Reading, [(4, Some(e)), (4, Some(e)), (5, None)], 0),
        (KillPlace::Commit, [(4, Some(e)), (4, Some(e)), (5, None)], 0),
        (KillPlace::Restore, [(4, Some(e)), (5, None), (5, None)], 1),
        (KillPlace::After, [(4, Some(e)), (5, None), (5, None)], 1),
    ] {
        assert_eq!(lives(RunId::T2(place)), required);
        let run = by_id(runs, RunId::T2(place));
        assert_eq!(run.lives.iter().enumerate().filter(|(_, life)| life.kill.is_some()).map(|(n, _)| n).collect::<Vec<_>>(), [killed]);
        let kill = run.lives[killed].kill.unwrap();
        let class = match place {
            KillPlace::Reading => (KillClass::Source, e),
            KillPlace::Commit => (KillClass::Commit, e),
            KillPlace::Restore => (KillClass::Restore, 0),
            KillPlace::After => (KillClass::Commit, after),
        };
        assert_eq!(((kill.class, kill.epoch_id), kill.index == KillIndex::After), (class, place == KillPlace::After));
    }
    let versions = [4, 5].into_iter().cycle();
    assert_eq!(lives(RunId::T3), back_and_forth.iter().zip(versions).map(|(e, version)| (version, Some(*e))).chain([(5, None)]).collect::<Vec<_>>());
    assert_eq!(lives(RunId::N(1)), [(4, None)]);
    assert_eq!(lives(RunId::N(2)), lives(RunId::T2(KillPlace::After)));
    let kill_of = |id| by_id(runs, id).lives[1].kill;
    assert_eq!(kill_of(RunId::N(2)), kill_of(RunId::T2(KillPlace::After)));
    assert_eq!(lives(RunId::N(3)), [(4, Some(e)), (5, None)]);
    assert_eq!(lives(RunId::N(4)), [(4, Some(n4)), (5, None)]);
    assert_eq!(lives(RunId::N(5)), [(5, Some(after)), (4, None)]);
    // Nothing but N2 and N3 has its images written over.
    for run in runs {
        let edited: Vec<bool> = run.lives.iter().map(|life| life.edit.is_some()).collect();
        let required: &[bool] = match run.id {
            RunId::N(2) => &[false, true, true],
            RunId::N(3) => &[false, true],
            _ => &vec![false; run.lives.len()],
        };
        assert_eq!(edited, required, "{}", run.id);
    }
}

// @spec NC-GYM-CARD-PROOF-1300
#[test]
fn the_runs_over_y1_and_z_are_those_of_the_table_at_every_scale() {
    let d = scratch("plan");
    let (y1, z) = (made(&d, "Y1", &example("Y1")), made(&d, "Z", &example("Y16")));
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let runs = plan("Y1", &facts(&y1), scale);
        is_the_table(&runs, &(1..=38).collect::<Vec<_>>(), 40, &[10, 20, 30, 35, 38], 39);
        assert_eq!(processes(&runs), 105);
        let runs = plan("Z", &facts(&z), scale);
        is_the_table(&runs, &(1..=53).collect::<Vec<_>>(), 54, &[3, 6, 53], 54);
        assert_eq!(processes(&runs), 133);
    }
}

// @spec NC-GYM-CARD-PROOF-1301, NC-GYM-CARD-PROOF-1302
#[test]
fn the_runs_over_limits_change_at_three_barriers_and_at_long_at_every_offered_one() {
    assert_eq!(streams_of(Scale::Fast), ["Y1", "Z"]);
    for scale in [Scale::Release, Scale::Long] {
        assert_eq!(streams_of(scale), ["Y1", "Z", "limits"]);
    }
    let dir = scratch("plan-limits").join("limits-stream");
    make(&fixture("limits").unwrap(), &dir).unwrap();
    let limits = Stream::read("limits", &dir).unwrap();
    let facts = facts(&limits);
    assert_eq!(facts.offered, (1..=214).collect::<Vec<_>>());
    // The earliest epoch in July at which a hold is cleared later, a hold runs out later and a late fee stands in its cycle.
    let july: Vec<u64> = facts.offered.iter().copied().filter(|e| (183..=213).contains(e)).collect();
    assert!(july.iter().all(|e| facts.in_july(*e)) && !facts.in_july(182) && !facts.in_july(214), "1 July is the day of epoch 183");
    let in_july = *july.iter().find(|e| [16, 19, 51].iter().all(|case| facts.stands(*case, **e))).unwrap();
    let (after, n4) = (*facts.counted.first().unwrap(), facts.limit.unwrap().1);
    assert!(after > 214 && n4 == 215, "{after} {n4}");
    let runs = plan("limits", &facts, Scale::Release);
    is_the_table(&runs, &[1, in_july, 214], after, &[3, 6, 214], n4);
    assert_eq!(processes(&runs), 33);
    let runs = plan("limits", &facts, Scale::Long);
    is_the_table(&runs, &facts.offered, after, &[3, 6, 214], n4);
    assert_eq!(processes(&runs), 455);
}

/// The table "Line, Where `Z` has the case" of the example Y16.
// @spec NC-GYM-CARD-RULES-SWITCH-014, NC-GYM-CARD-RULES-SWITCH-015, NC-GYM-CARD-RULES-SWITCH-016, NC-GYM-CARD-RULES-SWITCH-019, NC-GYM-CARD-RULES-SWITCH-020
// @spec NC-GYM-CARD-RULES-SWITCH-021, NC-GYM-CARD-RULES-SWITCH-022, NC-GYM-CARD-RULES-SWITCH-023, NC-GYM-CARD-RULES-SWITCH-024, NC-GYM-CARD-RULES-SWITCH-051, NC-GYM-CARD-RULES-SWITCH-052
#[test]
fn z_has_each_case_at_the_epochs_that_the_example_names() {
    let d = scratch("cases-of-z");
    let facts = facts(&made(&d, "Z", &example("Y16")));
    assert_eq!(facts.offered, (1..=53).collect::<Vec<_>>());
    let at = |case: u32| facts.at[&case].iter().copied().filter(|e| *e <= 53).collect::<Vec<_>>();
    assert_eq!(at(15), [31]);
    assert_eq!(at(16), (32..=42).collect::<Vec<_>>());
    assert_eq!(at(19), (38..=42).collect::<Vec<_>>());
    assert_eq!(at(20), (43..=53).collect::<Vec<_>>());
    assert_eq!(at(51), [53]);
    assert_eq!(at(52), (51..=53).collect::<Vec<_>>());
    for case in [14, 21] {
        assert_eq!(facts.resumed[&case].keys().copied().collect::<Vec<_>>(), [54], "{case}");
    }
    assert_eq!(facts.whole, BTreeSet::from([22, 23, 24]));
    assert_eq!((facts.limit.unwrap().1, *facts.counted.first().unwrap()), (54, 54));
    assert!(!facts.has_july());
}

/// The SHA-256 of a kept table with the run tag of the page.
fn page_digest(dir: &Path, epoch: u64) -> String {
    let image = image::Image::read(&rundir::image_path(dir, epoch)).unwrap().unwrap().unwrap();
    let mut slots = image.slots;
    slots[..8].copy_from_slice(&RUN_TAG.to_le_bytes());
    hex(&slots)
}

/// The first epoch at which two runs differ.
fn first_difference(a: &Run, b: &Run) -> Option<u64> {
    a.outputs.tables.iter().find(|(epoch, table)| b.outputs.tables.get(epoch) != Some(table)).map(|(epoch, _)| *epoch)
}

/// The page's tables of Y1 and Z after changes that are killed, and the runs that have to differ, against the page alone.
// @spec NC-GYM-CARD-RULES-SWITCH-007, NC-GYM-CARD-RULES-SWITCH-030, NC-GYM-CARD-RULES-SWITCH-031, NC-GYM-CARD-RULES-SWITCH-032, NC-GYM-CARD-RULES-SWITCH-033, NC-GYM-CARD-RULES-SWITCH-034
#[test]
fn killed_changes_have_the_digests_of_the_page_and_the_runs_that_must_differ_those_of_y14() {
    let d = scratch("digests");
    let maker = maker(&d);
    for (name, id) in [("Y1", "Y1"), ("Z", "Y16")] {
        let stream = made(&d, name, &example(id));
        let digests = limit_digests(id);
        let runs = plan(name, &facts(&stream), Scale::Fast);
        for place in [KillPlace::Reading, KillPlace::Commit, KillPlace::Restore, KillPlace::After] {
            let run = maker.make(&stream, by_id(&runs, RunId::T2(place))).unwrap();
            assert!(run.lives.iter().any(|life| life.landed), "{name} {place:?}");
            let dir = maker.dir(&stream, &run.id.to_string());
            let found: Vec<(u64, String)> = digests.iter().map(|(epoch, _)| (*epoch, page_digest(&dir, *epoch))).collect();
            assert_eq!(found, digests, "{name} {place:?}");
            assert_eq!(run.outputs.records, if name == "Y1" { (6, 0) } else { (11, 0) });
        }
    }
    let stream = made(&d, "y14", &example("Y1"));
    let runs = plan("Y1", &facts(&stream), Scale::Fast);
    let t0 = maker.make(&stream, by_id(&runs, RunId::T0)).unwrap();
    let request_5 = stream.constants.approval(0, 5);
    for (n, epoch, code, sinks, digest) in [
        (1, 39, 1, (7, 1), "5963ecb4b2327fa4b4146dfe0c6e8d610f36f87f47c750f4be70b9aedb76cc0c"),
        (2, 41, 1, (7, 0), "c999b418bb2c0f6ad8875c5ae496722a3289fb485a44e60911967b708447bf8b"),
        (3, 39, 3, (3, 0), "3ea43dc51aff43d24c47c89a57b0837865e307a7537676044892264482412d92"),
        (4, 39, 1, (7, 1), "5963ecb4b2327fa4b4146dfe0c6e8d610f36f87f47c750f4be70b9aedb76cc0c"),
        (5, 41, 1, (7, 0), "a197c7bf504b94ad9d5e55cece69cc6ef095d9ee99dba25be6963430690021ff"),
    ] {
        let run = maker.make(&stream, by_id(&runs, RunId::N(n))).unwrap();
        assert_eq!((first_difference(&t0, &run), run.responses[&request_5], run.outputs.records), (Some(epoch), code, sinks), "N{n}");
        assert_eq!(page_digest(&maker.dir(&stream, &format!("N{n}")), 61), digest, "N{n}");
        assert!(run.lives.iter().all(|life| life.signal.is_some() || life.exit == Some(0)), "N{n}: {:?}", run.lives);
    }
}

/// The digests the page gives for an example.
fn limit_digests(id: &str) -> Vec<(u64, String)> {
    let examples = nc_gym_card::proof::compare::payments::limits::EXAMPLES;
    let example = examples.iter().find(|example| example.id == id).unwrap();
    example.digests.iter().map(|(epoch, digest)| (*epoch, (*digest).to_owned())).collect()
}

fn context(name: &str) -> SuiteContext {
    SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch(name), case: None }
}

// @spec NC-GYM-CARD-PROOF-1298, NC-GYM-CARD-PROOF-1300, NC-GYM-CARD-PROOF-1305, NC-GYM-CARD-PROOF-1307, NC-GYM-CARD-PROOF-412
// @spec NC-GYM-CARD-RULES-SWITCH-042, NC-GYM-CARD-RULES-SWITCH-049, NC-GYM-CARD-RULES-SWITCH-050
#[test]
fn the_suite_passes_and_its_report_lets_a_second_party_repeat_it() {
    let context = context("suite");
    let report = change(&context).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!((report.cases_passed, report.cases_failed), (113, 0));
    let faults: Vec<(&str, u64, u64)> = report.faults.iter().map(|(kind, f)| (kind.as_str(), f.planned, f.landed)).collect();
    assert_eq!(faults, [("kill-after-a-commit", 4, 4), ("kill-in-the-commit", 2, 2), ("kill-in-the-restore", 2, 2), ("kill-while-reading", 2, 2)]);
    let text = report.render();
    let program = hex(&std::fs::read(EXE).unwrap());
    let has = |part: &str| assert!(text.contains(part), "{part}");
    for (name, days, last, edge) in [("Y1", 60, "2028-02-29", example("Y1")), ("Z", 91, "2028-03-31", example("Y16"))] {
        let bytes: Vec<u8> = edge.records.iter().flat_map(|r| *record::to_bytes(r)).collect();
        has(&format!("stream {name}: SHA-256 {}, {days} days, ", hex(&bytes)));
has(&format!("stream {name}: end_date = {last}"));
        let t0 = text.lines().filter(|l| l.contains(&format!("run {name}-T0 table "))).count();
        assert_eq!(t0, barriers(&edge.records).len());
        for run in ["T1-1", "T2-commit", "T3", "N5"] {
            has(&format!("run {name}-{run} life 0: executable {program}, arguments `"));
            has(&format!("run {name}-{run} last table "));
        }
        has(&format!("run {name}-T1-7 tables: {t0} as in T0, 0 listed"));
    }
    has("killed by signal 9 in the phase commit 38 at position");
    has("the change was tried only at barriers before the first record of kind 6");
    has("attested by the program");
    has("no byte of the table");
    has("forged evidence");
    has("the claim is not shown for a year");
    assert_eq!(text.lines().filter(|l| l.trim_start().starts_with("comparison: ")).map(str::trim).collect::<Vec<_>>(), ["comparison: passed"]);
    // What nobody will ask for is gone; the record of each life stays.
    let left = |end: &str| std::fs::read_dir(&context.scratch).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().ends_with(end)).count();
    assert_eq!((left(".record"), left("-T1-7"), left("-stream")), (238, 0, 2));
}

// @spec NC-GYM-CARD-PROOF-1306
#[test]
fn one_case_runs_alone_and_an_unknown_one_is_refused() {
    let cwd = scratch("command");
    let attack = |case: &str| Command::new(EXE).args(["attack", "change", "--scale", "fast", "--case", case]).current_dir(&cwd).output().unwrap();
    let end = attack("Y1-N1");
    assert_eq!(ended(&end), Some(0), "{}", told(&end));
    assert!(String::from_utf8_lossy(&end.stdout).contains("suite change, scale fast: passed\n  cases: 2 passed, 0 failed"), "{end:?}");
    for unknown in ["Y1-T1-39", "N1", "limits-N1"] {
        assert_eq!(ended(&attack(unknown)), Some(64), "{unknown}");
    }
}

/// A life without what may differ between two lives of a stream.
fn stripped(arguments: &[String]) -> Vec<String> {
    let mut left = vec![];
    let mut rest = arguments[1..].iter();
    while let Some(argument) = rest.next() {
        match argument.as_str() {
            "--plan" => left.push(rest.next().unwrap().split_once('@').unwrap().1.replace("3/b", "n/b").replace("4/b", "n/b")),
            "--apply-rules" | "--stop-at-epoch" | "--evidence" | "--life-record" => drop(rest.next()),
            other => left.push(other.to_owned()),
        }
    }
    left
}

// @spec NC-GYM-CARD-PROOF-1298, NC-GYM-CARD-PROOF-1299, NC-GYM-CARD-RULES-SWITCH-018
#[test]
fn every_life_is_a_process_of_the_program_with_the_same_arguments() {
    let d = scratch("arguments");
    let stream = made(&d, "Y1", &example("Y1"));
    let (maker, program) = (maker(&d), sha256(&std::fs::read(EXE).unwrap()));
    let runs = plan("Y1", &facts(&stream), Scale::Fast);
    let mut seen = vec![];
    for id in [RunId::T0, RunId::T1(9), RunId::T2(KillPlace::Restore), RunId::T3, RunId::N(1), RunId::N(5)] {
        let run = maker.make(&stream, by_id(&runs, id)).unwrap();
        assert!(run.fresh);
        for (life, planned) in run.lives.iter().zip(&by_id(&runs, id).lives) {
            assert!(life.started && life.executable == program, "{id}");
            let has = |flag: &str| life.arguments.iter().any(|a| a == flag);
            assert!(has("--unchecked-change") && has("--life-record"), "{id}: {:?}", life.arguments);
            assert_eq!((has("--apply-rules"), has("--stop-at-epoch")), (planned.version == 4, planned.stop.is_some()), "{id}");
            seen.push(stripped(&life.arguments));
        }
    }
    seen.dedup();
    assert_eq!(seen.len(), 1, "{seen:?}");
}

/// A kill that the life outlives is no kill where it was planned.
// @spec NC-GYM-CARD-PROOF-693
#[test]
fn a_planned_kill_that_does_not_land_where_it_was_planned_makes_the_comparison_failed() {
    let d = scratch("no-landing");
    let stream = made(&d, "Y1", &example("Y1"));
    let maker = maker(&d);
    let kill = |class, epoch_id, n| Some(Kill { class, epoch_id, index: KillIndex::At(n), cut: Cut::Whole });
    let t0 = maker.make(&stream, &PlannedRun { id: RunId::T0, lives: vec![whole(5, None)] }).unwrap();
    let facts = facts_of(&stream, &maker.dir(&stream, "T0")).unwrap();
    // Past the last call of the restore, and at a position behind the barrier at which the life stops.
    let late = PlannedRun { id: RunId::T2(KillPlace::Restore), lives: vec![whole(4, Some(38)), PlannedLife { kill: kill(KillClass::Restore, 0, 99), ..whole(5, None) }, whole(5, None)] };
    let never = PlannedRun { id: RunId::T2(KillPlace::Reading), lives: vec![PlannedLife { kill: kill(KillClass::Source, 38, 1_400), ..whole(4, Some(38)) }, whole(5, None)] };
    for planned in [late, never] {
        let run = maker.make(&stream, &planned).unwrap();
        assert!(run.outputs == t0.outputs && run.lives.iter().all(|life| !life.landed), "{}", run.id);
        let comparison = Comparison { streams: vec![compared(&stream, facts.clone(), Some(outputs_of_the_oracle(&stream).unwrap()), vec![t0.clone(), run])] };
        let findings = judge(&comparison);
        assert_eq!(outcome(&findings), Outcome::Failed);
        assert!(findings.iter().any(|f| f.failed && f.line == "PROOF-693"), "{findings:?}");
        let report = report_of(Scale::Fast, &comparison, &findings, false);
        assert!(!report.passed() && report.cases_failed == 1 && report.faults.values().any(|f| f.landed < f.planned), "{}", report.render());
        assert_eq!(report.suite, Suite::Change);
    }
}
