// lane: proof-barriers
//! The parts over rules version 2 and in every partition, over the model of the savepoint pair.

use super::super::parts::{attack, floor, run_parts, topology_of, whole, Part, ALL_LANDED, LOADED, PARTITION, PARTITIONS, RESTORED};
use super::*;

/// The groups that have a floor.
const GROUPS: [&str; 6] = ["rules version 1", "rules version 2", "partition 3", "partition 2,1", "partition 1,2", "partition 1,1,1"];
const PAID_STREAMS: [&str; 5] = ["P2", "P21", "calendar", "payments", "hostile-payments"];

fn parts(fault: Fault, scale: Scale) -> Vec<Run> {
    run_parts(&Model::new(fault), scale).unwrap()
}


/// The part's index: version 1, version 2, and then the partitions.
fn index(part: Part) -> usize {
    match part {
        Part::Base => 0,
        Part::Payments => 1,
        Part::Partition(p) => 2 + PARTITIONS.iter().position(|q| *q == p).unwrap(),
    }
}

fn sizes(part: Part) -> Vec<u64> {
    match part {
        Part::Partition(p) => p.to_vec(),
        _ => vec![3],
    }
}

/// The epochs attacked in a run, by stream, each with the epochs its lives started from. Positions.
fn attacked(run: &Run) -> BTreeMap<&'static str, BTreeMap<u64, BTreeSet<u64>>> {
    let mut found: BTreeMap<&'static str, BTreeMap<u64, BTreeSet<u64>>> = BTreeMap::new();
    for (stream, a, ..) in chains(run) {
        found.entry(stream).or_default().entry(a.epoch).or_default().insert(a.from);
    }
    found
}

fn both(epochs: &[u64]) -> BTreeMap<u64, BTreeSet<u64>> {
    epochs.iter().map(|&g| (g, if g > 2 { BTreeSet::from([g - 2, g - 1]) } else { BTreeSet::from([g - 1]) })).collect()
}

/// Takes the cases that `gone` names out of plan and results, so that only the demands can miss them.
fn without(runs: &[Run], part: usize, gone: impl Fn(&CaseResult) -> bool) -> Vec<Run> {
    let mut runs = runs.to_vec();
    let run = &mut runs[part];
    let lost: Vec<Case> = run.results.iter().filter(|r| gone(r)).map(|r| r.case.clone()).collect();
    assert!(!lost.is_empty(), "nothing to take out of part {part}");
    run.results.retain(|r| !gone(r));
    for case in lost {
        let find = |key: Case| run.planned.iter().position(|c| *c == key);
        let at = find(case.clone()).or_else(|| find(case.with_restore(None))).unwrap();
        run.planned.remove(at);
    }
    runs
}

/// The failures of a report that has not passed.
fn failures(runs: &[Run]) -> Vec<String> {
    let report = whole(runs);
    assert!(!report.passed(), "the suite passed");
    report.failures
}

fn names(failures: &[String], what: &[&str]) -> bool {
    failures.iter().any(|f| what.iter().all(|w| f.contains(w)))
}

// ---------------------------------------------------------------- what is planned

// @spec NC-GYM-CARD-PROOF-890, NC-GYM-CARD-PROOF-157
#[test]
fn at_scale_fast_one_epoch_of_each_version_2_stream_is_attacked_from_both_epochs_before_it() {
    let runs = parts(Fault::None, Scale::Fast);
    assert_eq!(runs.iter().map(|r| r.part).collect::<Vec<_>>(), [
        Part::Base,
        Part::Payments,
        Part::Partition(&[2, 1]),
        Part::Partition(&[1, 2]),
        Part::Partition(&[1, 1, 1]),
    ]);
    let want = [("P2", both(&[4])), ("P21", both(&[3])), ("calendar", both(&[4])), ("payments", both(&[5])), ("hostile-payments", both(&[5]))];
    assert_eq!(attacked(&runs[1]), BTreeMap::from(want));
    let report = whole(&runs);
    assert!(report.passed(), "{}", report.render());
}

// @spec NC-GYM-CARD-PROOF-891, NC-GYM-CARD-PROOF-157
#[test]
fn above_scale_fast_the_epoch_of_every_situation_of_every_version_2_stream_is_attacked() {
    for scale in [Scale::Release, Scale::Long] {
        let runs = parts(Fault::None, scale);
        let want = [
            ("P2", both(&[4, 5])),
            ("P21", both(&[3, 4, 5])),
            ("calendar", both(&[4])),
            ("payments", both(&[3, 4, 5])),
            ("hostile-payments", both(&[3, 4, 5])),
        ];
        assert_eq!(attacked(&runs[1]), BTreeMap::from(want), "{scale:?}");
        let report = whole(&runs);
        assert!(report.passed(), "{scale:?}: {}", report.render());
    }
}

// @spec NC-GYM-CARD-PROOF-894, NC-GYM-CARD-PROOF-895, NC-GYM-CARD-PROOF-157
#[test]
fn each_other_partition_attacks_four_epochs_at_scale_fast_and_above_it_all_that_fast_attacks_in_one_stage() {
    for scale in SCALES {
        let want = if scale == Scale::Fast {
            BTreeMap::from([("short", both(&[1])), ("hostile-short", both(&[3])), ("P2", both(&[4])), ("P21", both(&[3]))])
        } else {
            BTreeMap::from([
                ("short", both(&[1, 2, 3, 6, 9])),
                ("hostile-short", both(&[3])),
                ("P2", both(&[4])),
                ("P21", both(&[3])),
                ("calendar", both(&[4])),
                ("payments", both(&[5])),
                ("hostile-payments", both(&[5])),
            ])
        };
        for run in &parts(Fault::None, scale)[2..] {
            assert_eq!(attacked(run), want, "{scale:?} {:?}", run.part);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-153, NC-GYM-CARD-PROOF-154, NC-GYM-CARD-PROOF-156, NC-GYM-CARD-PROOF-896
#[test]
fn every_call_is_killed_in_every_part_and_the_header_is_torn_as_the_version_and_the_partition_ask() {
    for scale in SCALES {
        for run in &parts(Fault::None, scale)[1..] {
            let series: BTreeSet<u64> = if run.part == Part::Payments { (0..=16).map(|n| 8 * n).collect() } else { BTreeSet::from([64]) };
            let chains = chains(run);
            for (stream, a) in chains.iter().map(|c| (c.0, c.1)).collect::<BTreeSet<_>>() {
                let mine = || chains.iter().filter(move |c| (c.0, c.1) == (stream, a));
                let whole: BTreeSet<u64> = mine().filter(|c| c.3.is_none()).map(|c| c.2).collect();
                assert_eq!(whole, (0..=calls_of(a).len() as u64).collect(), "{scale:?} {:?} {stream} {a:?}", run.part);
                let torn: BTreeSet<(u64, u64)> = mine().filter_map(|c| Some((c.2, c.3?))).collect();
                let mut want = BTreeSet::new();
                for (n, &(call, length)) in calls_of(a).iter().enumerate().filter(|(_, c)| c.1 > 0) {
                    let more = if call == "header" { series.clone() } else { BTreeSet::new() };
                    want.extend(more.into_iter().chain([1, length / 2, length - 1]).map(|cut| (n as u64, cut)));
                }
                assert_eq!(torn, want, "{scale:?} {:?} {stream} {a:?}", run.part);
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1105
#[test]
fn over_an_uncredited_payment_every_call_of_the_restore_from_its_image_is_killed_at_every_scale() {
    for scale in SCALES {
        let runs = parts(Fault::None, scale);
        for (stream, epoch) in [("P2", 4), ("P21", 3)] {
            let from_image = |r: &&CaseResult| r.case.stream() == stream && r.kills[0].survivor == Some(epoch) && r.case.from() == epoch - 1;
            let mut hit: BTreeMap<u64, u64> = BTreeMap::new();
            for r in runs[1].results.iter().filter(from_image).filter(|r| r.kills[0].evidence.phase == Phase::After) {
                assert_eq!(r.kills[1].evidence.phase, Phase::Restore);
                *hit.entry(r.kills[1].evidence.ordinal).or_default() += 1;
            }
            assert_eq!(hit, (0..17).map(|n| (n, 1)).collect(), "{scale:?} {stream}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-897
#[test]
fn all_three_lives_of_a_case_get_the_partition_its_id_ends_with_and_otherwise_run_in_one_stage() {
    let model = Model::new(Fault::None);
    let runs = run_parts(&model, Scale::Fast).unwrap();
    let mut lives: BTreeMap<String, Vec<Vec<u64>>> = BTreeMap::new();
    for event in model.events() {
        if let Event::Life(dir, _, plan) = event {
            assert_eq!(PlanTopology { partition: vec![3], ..plan.topology.clone() }, PlanTopology::default(), "batch, ring and ownership check");
            lives.entry(dir).or_default().push(plan.topology.partition);
        }
    }
    let mut cases = 0;
    for run in &runs {
        let suffix = if sizes(run.part) == [3] { String::new() } else { format!("-partition{}", sizes(run.part).iter().map(u64::to_string).collect::<Vec<_>>().join(",")) };
        for r in &run.results {
            let id = run.part.id(&r.case);
            assert_eq!(id, r.case.id() + &suffix);
            // A directory is named before the restore call of its case may be known.
            let dirs = [id, run.part.id(&r.case.with_restore(None))];
            let mine = dirs.iter().find_map(|d| lives.get(d)).unwrap_or_else(|| panic!("no life of {dirs:?}"));
            assert!(mine.iter().all(|p| *p == sizes(run.part)), "{dirs:?}: {mine:?}");
            assert_eq!(mine.len() as u64, r.case.kills() + 1);
            assert_eq!(r.partitions, vec![Some(sizes(run.part)); mine.len()]);
            cases += 1;
        }
    }
    assert_eq!(cases, lives.len());
}

// @spec NC-GYM-CARD-PROOF-894, NC-GYM-CARD-PROOF-895
#[test]
fn a_larger_scale_runs_every_case_of_every_part_of_the_smaller_ones_and_none_twice() {
    let ids = |scale| {
        let runs = parts(Fault::None, scale);
        let ids: Vec<String> = runs.iter().flat_map(|run| run.results.iter().map(|r| run.part.id(&r.case))).collect();
        let distinct: BTreeSet<String> = ids.iter().cloned().collect();
        assert_eq!(distinct.len(), ids.len(), "{scale:?}");
        distinct
    };
    let (fast, release, long) = (ids(Scale::Fast), ids(Scale::Release), ids(Scale::Long));
    assert!(fast.is_subset(&release) && release.is_subset(&long));
}

// ---------------------------------------------------------------- the table of defective subjects

// @spec NC-GYM-CARD-PROOF-781, NC-GYM-CARD-PROOF-1106
#[test]
fn an_attack_of_any_part_that_the_plan_lost_fails_the_suite_and_is_named() {
    for scale in [Scale::Fast, Scale::Release] {
        let sound = parts(Fault::None, scale);
        for run in &sound[1..] {
            for (stream, epochs) in attacked(run) {
                for (epoch, from) in epochs.into_iter().flat_map(|(g, starts)| starts.into_iter().map(move |f| (g, f))) {
                    let id = |g: u64| if g == 0 { 0 } else { ids(stream)[g as usize - 1] };
                    let is = |r: &CaseResult| matches!(r.case, Case::Chain { stream: s, epoch: e, from: f, .. } if (s, e, f) == (stream, id(epoch), id(from)));
                    let failed = failures(&without(&sound, index(run.part), is));
                    let name = format!("{stream}-epoch{}-from{}", id(epoch), id(from));
                    let mut what = vec![name.as_str(), "the scale asks for this attack"];
                    let partition = format!("partition{}", sizes(run.part).iter().map(u64::to_string).collect::<Vec<_>>().join(","));
                    if let Part::Partition(_) = run.part {
                        what.push(&partition);
                    }
                    assert!(names(&failed, &what), "{scale:?} {what:?}: {failed:?}");
                }
            }
        }
        // A whole part that is missing.
        for gone in 1..sound.len() {
            let mut runs = sound.clone();
            let part = runs.remove(gone).part;
            let what = if part == Part::Payments { "rules version 2".into() } else { format!("partition {}", sizes(part).iter().map(u64::to_string).collect::<Vec<_>>().join(",")) };
            assert!(names(&failures(&runs), &[&what]), "{scale:?} {what}");
        }
    }
    // What a larger scale attacks is too much for a smaller one.
    let runs: Vec<Run> = parts(Fault::None, Scale::Release).into_iter().map(|r| Run { scale: Scale::Fast, ..r }).collect();
    for run in &runs[1..] {
        assert!(judge(run).iter().any(|f| f.contains("does not ask for it")), "{:?}", run.part);
    }
}

// @spec NC-GYM-CARD-PROOF-892, NC-GYM-CARD-PROOF-1106
#[test]
fn a_stream_without_an_epoch_for_a_situation_that_the_scale_asks_for_fails_the_suite_by_both_names() {
    for scale in SCALES {
        for &(stream, situations) in super::super::situations::wanted(scale) {
            for &situation in situations {
                let failed = run_parts(&Model::new(Fault::Lacks(stream, situation)), scale).unwrap_err();
                assert_eq!(failed.exit, 1);
                assert!(failed.message.contains(&format!("`{stream}`")) && failed.message.contains(situation.name()), "{scale:?} {}", failed.message);
            }
        }
    }
    // One that only a larger scale asks for is not missed.
    assert!(run_parts(&Model::new(Fault::Lacks("payments", Situation::IntoCredit)), Scale::Fast).is_ok());
}

// @spec NC-GYM-CARD-PROOF-893, NC-GYM-CARD-PROOF-1106
#[test]
fn a_run_in_which_no_recovery_started_from_the_attacked_image_fails_the_suite_in_every_partition() {
    let sound = parts(Fault::None, Scale::Fast);
    for (stream, epoch, situation) in [("P2", 4, "uncredited payment"), ("payments", 5, "percentage minimum"), ("calendar", 4, "passed due test")] {
        for run in &sound[1..] {
            if !attacked(run).contains_key(stream) {
                continue;
            }
            // The results stay, and only the last life says that it resumed from the epoch before. What was predicted
            // does not count, and the difference fails each case.
            let mut runs = sound.clone();
            let mut changed = Vec::new();
            for r in runs[index(run.part)].results.iter_mut().filter(|r| r.case.stream() == stream) {
                if r.finished_from == Some(10 * epoch) {
                    r.finished_from = Some(10 * (epoch - 1));
                    changed.push(run.part.id(&r.case));
                }
            }
            assert!(!changed.is_empty());
            let failed = failures(&runs);
            let partition = run.part.id(&runs[index(run.part)].results[0].case);
            let partition = partition.split_once("-partition").map_or("", |(_, sizes)| sizes);
            assert!(names(&failed, &[LOADED, stream, situation, partition]), "{stream} {:?}: {failed:?}", run.part);
            assert!(changed.iter().all(|id| names(&failed, &[id, RESUMED_AT])), "{stream} {:?}: {failed:?}", run.part);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1105, NC-GYM-CARD-PROOF-1106
#[test]
fn a_restore_call_over_an_uncredited_payment_that_was_not_killed_fails_the_suite() {
    let sound = parts(Fault::None, Scale::Fast);
    for (stream, epoch) in [("P2", 4), ("P21", 3)] {
        for call in [0, 8, 16] {
            // Every kill at this call over the image, also those that a torn write left there.
            let is = |r: &CaseResult| r.case.stream() == stream && r.kills[0].survivor == Some(epoch) && r.kills[1].evidence.ordinal == call;
            let failed = failures(&without(&sound, 1, is));
            assert!(names(&failed, &[RESTORED, stream, &format!("restore call {call}")]), "{failed:?}");
        }
        let all = |r: &CaseResult| r.case.stream() == stream && r.kills[0].survivor == Some(epoch);
        let failed = failures(&without(&sound, 1, all));
        assert_eq!(failed.iter().filter(|f| f.contains(RESTORED) && f.contains(stream)).count(), 17, "{failed:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-830, NC-GYM-CARD-PROOF-896, NC-GYM-CARD-PROOF-1106
#[test]
fn a_header_that_was_not_torn_at_64_bytes_in_another_partition_fails_the_suite() {
    let sound = parts(Fault::None, Scale::Fast);
    for part in 2..5 {
        let is = |r: &CaseResult| matches!(r.case, Case::Chain { stream: "P21", cut: Some(64), .. });
        let failed = failures(&without(&sound, part, is));
        assert!(names(&failed, &["P21-epoch3", "after 64 bytes was never made"]), "{failed:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-1108, NC-GYM-CARD-PROOF-1106
#[test]
fn a_life_that_runs_in_one_stage_whatever_it_is_told_and_one_that_names_no_topology_fail_every_case() {
    let runs = parts(Fault::OneStage, Scale::Fast);
    let failed = failures(&runs);
    for run in &runs {
        for r in &run.results {
            let id = run.part.id(&r.case);
            let wrong = failed.iter().any(|f| f.starts_with(&format!("{id}: ")) && f.contains(PARTITION));
            assert_eq!(wrong, sizes(run.part) != [3], "{id}");
        }
    }
    let runs = parts(Fault::NamesNoTopology, Scale::Fast);
    let failed = failures(&runs);
    assert!(runs.iter().flat_map(|run| run.results.iter().map(|r| run.part.id(&r.case))).all(|id| names(&failed, &[&id, PARTITION])));
    // One life of three is enough.
    let mut runs = parts(Fault::None, Scale::Fast);
    runs[3].results[9].partitions[2] = Some(vec![3]);
    let id = runs[3].part.id(&runs[3].results[9].case);
    let failed = failures(&runs);
    assert!(names(&failed, &[&id, PARTITION]));
    let report = whole(&runs);
    assert_eq!((report.cases_failed, report.assertions[PARTITION].failed), (1, 1));
}

// ---------------------------------------------------------------- what is counted

/// The cases of a run whose kills all landed, the kills by kind.
fn kinds(runs: &[Run], of: impl Fn(&Run, &CaseResult) -> bool) -> (u64, [u64; 4]) {
    let (mut cases, mut kinds) = (0, [0; 4]);
    for (run, r) in runs.iter().flat_map(|run| run.results.iter().map(move |r| (run, r))).filter(|(run, r)| of(run, r)) {
        cases += 1;
        for kill in &r.kills {
            let at = match (&r.case, &kill.images, kill.evidence.call.as_str()) {
                (_, Some(_), _) => 3,
                (Case::Chain { cut: Some(_), .. }, None, "header") => 2,
                (Case::Chain { cut: Some(_), .. }, None, _) => 1,
                _ => 0,
            };
            kinds[at] += 1;
        }
        let _ = run;
    }
    (cases, kinds)
}

fn group(name: &str) -> impl Fn(&Run, &CaseResult) -> bool + '_ {
    move |run, r| match name.strip_prefix("partition ") {
        Some(p) => sizes(run.part) == p.split(',').map(|n| n.parse().unwrap()).collect::<Vec<u64>>(),
        None => PAID_STREAMS.contains(&r.case.stream()) == (name == "rules version 2"),
    }
}

// @spec NC-GYM-CARD-PROOF-898
#[test]
fn the_report_prints_planned_and_landed_kills_of_each_kind_for_each_version_and_for_each_partition() {
    let runs = parts(Fault::None, Scale::Fast);
    let line = |name: &str, planned: [u64; 4], landed: [u64; 4]| {
        let kinds = ["whole kills", "torn writes", "torn headers", "kills during a restore"];
        let counts: Vec<String> = (0..4).map(|n| format!("{} {} planned, {} landed", kinds[n], planned[n], landed[n])).collect();
        format!("{name}: {}", counts.join("; "))
    };
    let report = whole(&runs);
    for name in GROUPS {
        let (_, all) = kinds(&runs, group(name));
        assert!(all.iter().all(|&n| n > 0), "{name}");
        assert!(report.notes.contains(&line(name, all, all)), "{name}: {:#?}", report.notes);
    }
    // Worked out from the model's tables: four epochs, one of them a creation, with 12, 14 and 13 whole kills and
    // 2, 3 and 4 writes besides the header.
    let (cases, all) = kinds(&runs, group("partition 2,1"));
    let (whole_kills, torn, headers) = (12 + 3 * (14 + 13), 6 + 3 * (9 + 12), 4 * 7);
    assert_eq!((cases, all), (whole_kills + torn + headers, [whole_kills, torn, headers, whole_kills + torn + headers]));
    // One torn header whose kill did not land.
    let mut runs = runs;
    let lost = runs[2].results.iter_mut().find(|r| matches!(r.case, Case::Chain { stream: "P2", cut: Some(64), .. })).unwrap();
    lost.kills.clear();
    let report = whole(&runs);
    let landed = [all[0], all[1], all[2] - 1, all[3] - 1];
    assert!(report.notes.contains(&line("partition 2,1", all, landed)), "{:#?}", report.notes);
}

// @spec NC-GYM-CARD-PROOF-899, NC-GYM-CARD-PROOF-1106
#[test]
fn each_rules_version_and_each_partition_has_a_floor_and_a_run_below_it_fails_by_name() {
    for scale in SCALES {
        for name in GROUPS {
            assert!(floor(name, scale).unwrap() >= 1, "{name} {scale:?}");
        }
        assert_eq!((floor("rules version 3", scale), floor("partition 3,0", scale)), (None, None));
    }
    let sound = parts(Fault::None, Scale::Fast);
    let good = whole(&sound);
    for name in GROUPS {
        let count = good.assertions[&format!("{ALL_LANDED}, {name}")];
        assert_eq!((count.evaluated, count.floor), (kinds(&sound, group(name)).0, floor(name, Scale::Fast).unwrap()), "{name}");
        assert!(4 * count.floor >= count.evaluated, "{name}: a floor of {} for {} cases", count.floor, count.evaluated);
        // Plan and results lose the same cases of the group: one less than the floor stays, and then exactly the floor.
        for (stay, passes) in [(count.floor - 1, false), (count.floor, true)] {
            let mut runs = sound.clone();
            let mut left = stay;
            for run in &mut runs {
                let mut keep = Vec::new();
                for result in &run.results {
                    let belongs = group(name)(run, result);
                    keep.push(!belongs || left > 0);
                    left -= u64::from(belongs && left > 0);
                }
                let mut keep = keep.into_iter();
                run.results.retain(|_| keep.next().unwrap());
                run.planned = run.results.iter().map(|r| r.case.clone()).collect();
            }
            assert_eq!(kinds(&runs, group(name)).0, stay, "{name}");
            let below = whole(&runs).failures.iter().any(|f| f.contains(&format!("{ALL_LANDED}, {name}")));
            assert_eq!(below, !passes, "{name}: {stay} cases");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-899
#[test]
fn a_case_counts_for_the_partition_its_lives_were_seen_to_run_in_and_for_no_other() {
    let runs = parts(Fault::OneStage, Scale::Fast);
    let report = whole(&runs);
    let count = |name: &str| report.assertions[&format!("{ALL_LANDED}, {name}")].evaluated;
    let all: u64 = runs.iter().map(|r| r.results.len() as u64).sum();
    assert_eq!((count("partition 3"), count("partition 2,1"), count("partition 1,2"), count("partition 1,1,1")), (all, 0, 0, 0));
    // A case whose lives ran in two partitions counts for none.
    let mut runs = parts(Fault::None, Scale::Fast);
    let sound = whole(&runs).assertions[&format!("{ALL_LANDED}, partition 2,1")].evaluated;
    runs[2].results[0].partitions[1] = Some(vec![1, 2]);
    assert_eq!(whole(&runs).assertions[&format!("{ALL_LANDED}, partition 2,1")].evaluated, sound - 1);
}

// ---------------------------------------------------------------- one case

// @spec NC-GYM-CARD-PROOF-897
#[test]
fn one_case_of_any_part_is_run_alone_by_its_id_and_without_floors() {
    for (id, lives) in [
        ("P2-epoch4-from3-call99-whole-restore16", vec![3]),
        ("hostile-payments-epoch7-from4-call10-cut64-restore2", vec![3]),
        ("P21-epoch3-from1-call4-whole-restore9-partition2,1", vec![2, 1]),
        ("short-epoch1-from0-call5-whole-restore9-partition1,1,1", vec![1, 1, 1]),
        ("short-epoch1-from0-call5-whole-restore9", vec![3]),
    ] {
        let model = Model::new(Fault::None);
        let report = attack(&model, Scale::Fast, Some(id)).unwrap();
        assert!(report.passed() && report.single_case && report.cases_passed == 1, "{id}: {}", report.render());
        let told: Vec<Vec<u64>> = model.events().into_iter().filter_map(|e| if let Event::Life(_, _, plan) = e { Some(plan.topology.partition) } else { None }).collect();
        assert_eq!(told, vec![lives; 3], "{id}");
    }
    // The command that a failure prints names the partition.
    let id = "P2-epoch4-from3-call5-whole-restore3-partition1,2";
    let report = attack(&Model::new(Fault::Fails(DIGEST)), Scale::Fast, Some(id)).unwrap();
    assert!(!report.passed() && names(&report.failures, &[&format!("--case {id}"), DIGEST]), "{:?}", report.failures);
    for id in [
        "P2-epoch4-from3-call5-whole-restore3-partition3",
        "P2-epoch4-from3-call5-whole-restore3-partition2,2",
        "P2-epoch4-from3-call5-whole-restore3-partition",
        "P2-epoch9-from8-call5-whole-restore3",
        "P3-epoch4-from3-call5-whole-restore3",
    ] {
        assert_eq!(attack(&Model::new(Fault::None), Scale::Fast, Some(id)).unwrap_err().exit, 64, "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-821, NC-GYM-CARD-PROOF-898
#[test]
fn a_case_of_another_part_that_panics_is_a_failed_case_and_every_other_one_is_run() {
    // Behind the cases of version 1, each of which finishes once.
    let sound = parts(Fault::None, Scale::Fast);
    let runs = parts(Fault::Panics("finish", sound[0].results.len() + 5), Scale::Fast);
    assert_eq!(runs.iter().map(|r| r.results.len()).collect::<Vec<_>>(), sound.iter().map(|r| r.results.len()).collect::<Vec<_>>());
    let bad: Vec<String> = runs.iter().flat_map(|run| run.results.iter().filter(|r| r.error.is_some()).map(|r| run.part.id(&r.case))).collect();
    assert_eq!(bad.len(), 1);
    assert!(names(&failures(&runs), &[&bad[0], "planted panic of finish"]));
}

// @spec NC-GYM-CARD-PROOF-1108
#[test]
fn the_topology_of_a_life_is_read_from_its_standard_error_and_only_from_one_whole_line() {
    let named = |partition: &[u64]| Some(PlanTopology { partition: partition.to_vec(), batch: 512, ring: 64, verify: true });
    assert_eq!(topology_of("checked epoch 1\ntopology 2,1/b512/r64/v1\nNC-E-X: more\n"), named(&[2, 1]));
    assert_eq!(topology_of("topology 1,2/b512/r64/v1"), named(&[1, 2]));
    for text in [
        "",
        "checked epoch 1",
        "a topology 2,1/b512/r64/v1",
        "topology",
        "topology ",
        "topology 2,1",
        "topology 2,1/b512/r64",
        "topology -/b-/r-/v0",
        "topology 2,1/b512/r64/v1 ",
        "topology 2,1/b512/r64/v1\ntopology 3/b512/r64/v1",
    ] {
        assert_eq!(topology_of(text), None, "{text:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-1109, NC-GYM-CARD-PROOF-1106
#[test]
fn a_life_whose_run_was_given_another_topology_than_the_one_it_named_fails() {
    use crate::proof::life::run_as_named;
    let told = PlanTopology { partition: vec![2, 1], batch: 512, ring: 64, verify: true };
    let ran = |given: crate::run::Topology| run_as_named(&told, None, Some(1), |_| Ok((Default::default(), given))).unwrap();
    assert_eq!(ran(told.to_topology()).exit_code(), 0);
    let others = [
        PlanTopology::default().to_topology(),
        Default::default(),
        PlanTopology { partition: vec![1, 2], ..told.clone() }.to_topology(),
        PlanTopology { batch: 511, ..told.clone() }.to_topology(),
        PlanTopology { ring: 32, ..told.clone() }.to_topology(),
        PlanTopology { verify: false, ..told.clone() }.to_topology(),
    ];
    for given in others {
        let end = ran(given.clone());
        assert!(end.exit_code() != 0 && end.failed.iter().any(|f| f.contains("topology 2,1/b512/r64/v1")), "{given:?}: {:?}", end.failed);
    }
}
