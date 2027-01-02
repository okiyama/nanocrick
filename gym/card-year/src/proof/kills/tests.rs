// lane: proof-kill
//! What the suite `kills` runs and what it demands of the sum of its runs, on hand-made runs.

use super::super::life::{Evidence, Phase};
use super::super::parent::{assertion, equals_oracle, kill_run_with, LifeRecord};
use super::super::plan::{Cut, KillClass, KillIndex, PlanTopology, Tail};
use super::super::probe::toy::{self, parse_kill};
use super::super::schedule::CommitKind;
use super::super::suite::{FaultCount, Suite};
use super::super::CommandEnd;
use super::*;
use crate::world::WorldParams;
use std::collections::BTreeSet;

fn seeded(scale: Scale) -> Vec<(&'static str, u64, u32)> {
    cases(scale)
        .iter()
        .filter_map(|c| match c.schedule {
            Schedule::Seeded { seed, kills } => Some((c.stream, seed, kills)),
            _ => None,
        })
        .collect()
}

// @spec NC-GYM-CARD-PROOF-150, NC-GYM-CARD-PROOF-151, NC-GYM-CARD-PROOF-461, NC-GYM-CARD-PROOF-152
#[test]
fn each_scale_runs_its_number_of_seeded_schedules_over_each_of_its_streams() {
    let all = ["short", "hostile-short", "golden", "hostile"];
    for (scale, streams, seeds) in [(Scale::Fast, &all[..2], 3), (Scale::Release, &all[..], 20), (Scale::Long, &all[..], 100)] {
        // The schedules of rules version 2 have a test of their own.
        let runs: Vec<_> = seeded(scale).into_iter().filter(|r| is_of_version_1(r.0)).collect();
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

/// The floors of every scale are half of what the suite evaluates there, rounded down. At `fast` and `release` the counts are
/// those that `card-year attack kills` prints at that scale. At `long` they are computed, as the comment on the table says, from
/// these parts, in this order: the streams of rules version 1, the cases of version 2 that `release` has too, the schedule over
/// `year`, the two cases over each of F0, L26 and Y1, those over `expiry` and those over `limits`. Each kill leaves an image or
/// none, so the second row and the third together are the kills that the cases of the scale plan.
// @spec NC-GYM-CARD-PROOF-143
#[test]
fn the_floors_of_every_scale_are_half_of_what_the_suite_evaluates_there() {
    let images = [9_919, 245, 100, 4, 4, 4, 73, 75];
    let evaluated: [(&str, u64, u64, [u64; 8]); 6] = [
        (assertion::SURVIVOR_INGRESS, 173, 2_305, images),
        (assertion::SURVIVOR_HEADER, 173, 2_305, images),
        (assertion::NO_IMAGE, 29, 132, [391, 12, 0, 2, 2, 2, 4, 2]),
        (assertion::RESUMED_AT, 169, 2_005, [8_415, 222, 86, 6, 6, 6, 69, 70]),
        (assertion::FIRST_EPOCH, 78, 1_163, [4_104, 182, 71, 4, 5, 5, 58, 65]),
        (assertion::RESUMED_ABOVE_0, 11, 100, [401, 11, 1, 1, 1, 1, 3, 3]),
    ];
    let evaluated = evaluated.map(|(name, fast, release, long)| (name, [fast, release, long.iter().sum()]));
    let rows: Vec<_> = super::super::scale::FLOORS.iter().filter(|f| f.suite == Suite::Kills).map(|f| (f.assertion, f.floors)).collect();
    assert_eq!(rows, evaluated.map(|(name, counts)| (name, counts.map(|n| n / 2))));

    let planned = [Scale::Fast, Scale::Release, Scale::Long].map(|scale| {
        let kills = cases(scale).into_iter().map(|c| match c.schedule {
            Schedule::Seeded { kills, .. } => u64::from(kills),
            Schedule::Survivor0 => 2,
            Schedule::Uncredited => 1,
            Schedule::Fees | Schedule::Expiries | Schedule::Limits => 4,
        });
        kills.sum::<u64>()
    });
    let (with_an_image, without) = (evaluated[1].1, evaluated[2].1);
    assert_eq!([0, 1, 2].map(|scale| with_an_image[scale] + without[scale]), planned);
}

/// The streams of rules version 2.
const VERSION_2: [&str; 4] = ["payments", "hostile-payments", "year", "P2"];
/// The stream of rules version 3.
const VERSION_3: &str = "F0";
/// The streams of rules version 4.
const VERSION_4: [&str; 2] = ["expiry", "L26"];
/// The streams of rules version 5.
const VERSION_5: [&str; 2] = ["limits", "Y1"];

fn is_of_version_1(stream: &str) -> bool {
    !VERSION_2.contains(&stream) && stream != VERSION_3 && !VERSION_4.contains(&stream) && !VERSION_5.contains(&stream)
}

/// Number of schedules and kills of each, over one stream.
fn schedules(scale: Scale, stream: &str) -> Vec<u32> {
    seeded(scale).into_iter().filter(|r| r.0 == stream).map(|r| r.2).collect()
}

// @spec NC-GYM-CARD-PROOF-620, NC-GYM-CARD-PROOF-621, NC-GYM-CARD-PROOF-622
#[test]
fn each_scale_adds_its_schedules_over_the_streams_of_rules_version_2() {
    let table = |scale| VERSION_2.map(|stream| schedules(scale, stream));
    assert_eq!(table(Scale::Fast), [vec![], vec![25], vec![], vec![]]);
    assert_eq!(table(Scale::Release), [vec![25; 5], vec![25; 5], vec![], vec![]]);
    assert_eq!(table(Scale::Long), [vec![25; 5], vec![25; 5], vec![100], vec![]]);
}

// @spec NC-GYM-CARD-PROOF-1227
#[test]
fn from_the_scale_release_on_expiry_runs_under_three_seeds_with_25_kills_each() {
    let of = |scale| VERSION_4.map(|stream| schedules(scale, stream));
    assert_eq!(of(Scale::Fast), [vec![], vec![]]);
    assert_eq!(of(Scale::Release), [vec![25; 3], vec![]]);
    assert_eq!(of(Scale::Long), of(Scale::Release));
    assert_eq!(stream_of("expiry"), fixture("expiry"));
}

// @spec NC-GYM-CARD-PROOF-1267
#[test]
fn from_the_scale_release_on_limits_runs_under_three_seeds_with_25_kills_each() {
    let of = |scale| VERSION_5.map(|stream| schedules(scale, stream));
    assert_eq!(of(Scale::Fast), [vec![], vec![]]);
    assert_eq!(of(Scale::Release), [vec![25; 3], vec![]]);
    assert_eq!(of(Scale::Long), of(Scale::Release));
    assert_eq!(stream_of("limits"), fixture("limits"));
}

/// The first law of rules version 2: what version 1 runs is what it ran before.
// @spec NC-GYM-CARD-PROOF-150, NC-GYM-CARD-PROOF-151, NC-GYM-CARD-PROOF-152, NC-GYM-CARD-PROOF-461
#[test]
fn the_cases_over_streams_of_rules_version_1_keep_their_seeds_their_kills_and_their_order() {
    let table = |streams: &[(&str, u64)], seeds: u64| -> Vec<String> {
        let ids = |&(stream, first): &(&str, u64)| -> Vec<String> {
            std::iter::once(format!("{stream}-survivor-0")).chain((first..first + seeds).map(|seed| format!("{stream}-seed-{seed}"))).collect()
        };
        streams.iter().flat_map(ids).collect()
    };
    let four = [("short", 15), ("hostile-short", 116), ("golden", 216), ("hostile", 316)];
    let slice = ["slice-survivor-0".to_owned(), "slice-seed-416".to_owned()];
    let old = |scale| -> Vec<String> { cases(scale).iter().filter(|c| is_of_version_1(c.stream)).map(KillCase::id).collect() };
    assert_eq!(old(Scale::Fast), table(&four[..2], 3));
    assert_eq!(old(Scale::Release), table(&four, 20));
    assert_eq!(old(Scale::Long), [table(&four, 100), slice.to_vec()].concat());
}

// @spec NC-GYM-CARD-PROOF-622
#[test]
fn the_stream_year_is_the_world_parameter_set_of_that_name_at_rules_version_2_and_every_other_is_its_fixture() {
    let year = stream_of("year").unwrap();
    assert_eq!((&year.params, &year.mutations), (&WorldParams::year(), &None));
    assert_eq!(year.params.rules.version(), 2);
    for name in ["short", "hostile-short", "golden", "hostile", "slice"] {
        assert_eq!(stream_of(name), fixture(name), "{name}");
    }
    assert_eq!(stream_of("no-such-stream"), None);
}

// @spec NC-GYM-CARD-PROOF-622, NC-GYM-CARD-PROOF-625
#[test]
fn every_stream_of_every_scale_can_be_made() {
    // The streams of a payment case and of a worked example are written by hand and are no fixtures.
    for case in cases(Scale::Long).into_iter().filter(|c| !["P2", VERSION_3, "L26", "Y1"].contains(&c.stream)) {
        assert!(stream_of(case.stream).is_some(), "{}", case.stream);
    }
    assert_eq!(stream_of("hostile-payments"), fixture("hostile-payments"));
}

// @spec NC-GYM-CARD-PROOF-623, NC-GYM-CARD-PROOF-665, NC-GYM-CARD-PROOF-700
#[test]
fn the_schedule_over_year_keeps_its_killed_run_and_alone_gives_each_life_3600_seconds_and_no_reference_of_it_is_compared() {
    let hour = Some(std::time::Duration::from_secs(3_600));
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        for case in cases(scale) {
            let year = case.stream == "year";
            // The aimed cases are compared through their killed runs as well (PROOF-725, PROOF-1087, PROOF-1235, PROOF-1293).
            let keep_killed = year || ["P2-uncredited", "F0-aimed", "L26-aimed", "Y1-aimed"].contains(&&*case.id());
            let want = Demands { oracle: case.schedule == Schedule::Survivor0, life_limit: if year { hour } else { None }, keep_killed };
            assert_eq!(demands(&case), want, "{}", case.id());
        }
    }
    // Whatever the scale gives, `year` is among the cases of `long`.
    let all = cases(Scale::Long);
    let year: Vec<_> = all.iter().filter(|c| c.stream == "year").map(demands).collect();
    assert_eq!(year, [Demands { oracle: false, life_limit: hour, keep_killed: true }]);
}

// @spec NC-GYM-CARD-PROOF-664
#[test]
fn a_case_over_year_runs_when_every_other_has_ended_and_beside_none_and_the_others_run_side_by_side() {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    let case = |stream, seed| KillCase { stream, schedule: Schedule::Seeded { seed, kills: 1 } };
    // `year` first, in the middle and last, so that no order of the list decides.
    let mut all = vec![case("year", 0)];
    all.extend((1..=20).map(|seed| case("short", seed)));
    all.push(case("year", 21));
    all.extend((22..=40).map(|seed| case("hostile-payments", seed)));
    all.push(case("year", 41));
    let (running, most, ended) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    let ran = std::sync::Mutex::new(Vec::new());
    let mut report = SuiteReport::new(Suite::Kills, Scale::Long);
    // The loop of the suite itself, with this in the place of the kill run.
    let runs = run_all(&mut report, all.clone(), |c| {
        let beside = running.fetch_add(1, SeqCst);
        if c.stream == "year" {
            assert_eq!(beside, 0, "{} began beside another case", c.id());
            assert!(ended.load(SeqCst) >= 39, "{} began before the others had ended", c.id());
        } else {
            most.fetch_max(beside + 1, SeqCst);
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        if c.stream == "year" {
            assert_eq!(running.load(SeqCst), 1, "a case began beside {}", c.id());
        }
        running.fetch_sub(1, SeqCst);
        ended.fetch_add(1, SeqCst);
        ran.lock().unwrap().push(*c);
        if c.stream == "short" { Err(ProofError::new(74, "no run")) } else { Ok(run(complete())) }
    });
    assert_eq!((runs.len(), report.cases_passed + report.cases_failed), (all.len() - 20, all.len() as u64), "each is counted");
    let ran = ran.into_inner().unwrap();
    assert_eq!(ran.iter().collect::<BTreeSet<_>>(), all.iter().collect(), "every case ran");
    assert_eq!(ran.len(), all.len(), "and ran once");
    if std::thread::available_parallelism().is_ok_and(|n| n.get() > 1) {
        assert!(most.load(SeqCst) > 1, "the others were run one by one");
    }
}

/// A kept `killed/` with a file in it.
fn kept(name: &str) -> std::path::PathBuf {
    let dir = toy::scratch(name).join("killed");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("egress.bin"), "outputs").unwrap();
    dir
}

// @spec NC-GYM-CARD-PROOF-623
#[test]
fn the_kept_run_is_compared_while_its_outputs_are_there_and_removed_only_when_it_passed() {
    let check = |failure: Option<&str>| Checked { assertion: assertion::KILLED_ORACLE, failure: failure.map(str::to_owned) };
    let finished_run = || KillRun { summary: "digest x\n".into(), ..sound() };
    let counts = |run: &KillRun| run.assertions.iter().find(|a| a.0 == assertion::KILLED_ORACLE).map(|a| (a.1, a.2));
    let dir = kept("compared-equal");
    let mut run = finished_run();
    let look = |found: &Path| {
        assert_eq!(std::fs::read(found.join("egress.bin")).unwrap(), b"outputs", "compared after the removal");
        Ok(check(None))
    };
    compare_and_remove(&mut run, &dir, look).unwrap();
    assert_eq!((counts(&run), run.end.failed.len(), dir.exists()), (Some((1, 0)), 0, false));

    let dir = kept("compared-different");
    let mut run = finished_run();
    compare_and_remove(&mut run, &dir, |_| Ok(check(Some("epoch 366, slot 9")))).unwrap();
    assert_eq!((counts(&run), dir.exists()), (Some((1, 1)), true), "the evidence stays");
    assert!(run.end.failed.iter().any(|f| f.contains("oracle") && f.contains("epoch 366, slot 9")), "{:?}", run.end.failed);

    // A run that finished and failed another check is compared as well, and kept.
    let dir = kept("compared-failed");
    let mut run = finished_run();
    run.end.failed.push("the digest".into());
    compare_and_remove(&mut run, &dir, |_| Ok(check(None))).unwrap();
    assert_eq!((counts(&run), dir.exists()), (Some((1, 0)), true));

    // One that did not finish has nothing to compare.
    let dir = kept("compared-unfinished");
    let mut run = sound();
    run.end.failed.push("life 3, kill landed".into());
    compare_and_remove(&mut run, &dir, |_| panic!("compared")).unwrap();
    assert_eq!((counts(&run), dir.exists()), (None, true));

    // An error of the comparison is no pass, and leaves the directory.
    let dir = kept("compared-error");
    assert!(compare_and_remove(&mut finished_run(), &dir, |_| Err(ProofError::new(74, "unreadable"))).is_err());
    assert!(dir.exists());
}

// @spec NC-GYM-CARD-PROOF-623, NC-GYM-CARD-PROOF-142, NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1088, NC-GYM-CARD-PROOF-1224, NC-GYM-CARD-PROOF-1235, NC-GYM-CARD-PROOF-1293
#[test]
fn a_finished_schedule_over_year_that_was_not_compared_does_not_pass_as_a_single_case_or_in_the_suite() {
    let passes = |id: &str, single_case: bool, assertions: Vec<(&'static str, u64, u64)>| {
        let mut run = sound();
        run.assertions.extend(assertions);
        let mut report = SuiteReport { single_case, ..SuiteReport::new(Suite::Kills, Scale::Long) };
        tally(&mut report, id, &run);
        report.passed_with(&[])
    };
    let year = cases(Scale::Long).into_iter().find(|c| c.stream == "year").expect("a schedule over year").id();
    assert_eq!(year, "year-seed-716", "the id the command for the year names");
    for single in [true, false] {
        assert!(!passes(&year, single, vec![]));
        assert!(passes(&year, single, vec![(assertion::KILLED_ORACLE, 1, 0)]));
        assert!(!passes(&year, single, vec![(assertion::KILLED_ORACLE, 1, 1)]));
        assert!(passes("short-seed-15", single, vec![]), "no seeded schedule over another stream owes that comparison");
        let (compared, aimed) = ((assertion::KILLED_ORACLE, 1, 0), (assertion::AT_REST, 1, 0));
        assert!(passes("P2-uncredited", single, vec![compared, aimed]));
        for missing in [vec![], vec![compared], vec![aimed], vec![compared, (assertion::AT_REST, 1, 1)]] {
            assert!(!passes("P2-uncredited", single, missing));
        }
        let (aimed, fees) = ((assertion::AT_REST, 2, 0), (assertion::FEES, 1, 0));
        assert!(passes("F0-aimed", single, vec![compared, aimed, fees]));
        for missing in [vec![], vec![aimed, fees], vec![compared, fees], vec![compared, aimed], vec![compared, (assertion::AT_REST, 1, 0), fees], vec![compared, aimed, (assertion::FEES, 1, 1)]] {
            assert!(!passes("F0-aimed", single, missing));
        }
        let ends = (ENDS_OF_L26, 1, 0);
        assert!(passes("L26-aimed", single, vec![compared, aimed, ends]));
        for missing in [vec![], vec![aimed, ends], vec![compared, ends], vec![compared, aimed], vec![compared, (assertion::AT_REST, 1, 0), ends], vec![compared, aimed, (ENDS_OF_L26, 1, 1)], vec![compared, aimed, fees]] {
            assert!(!passes("L26-aimed", single, missing));
        }
        let limit = (ENDS_OF_Y1, 1, 0);
        assert!(passes("Y1-aimed", single, vec![compared, aimed, limit]));
        for missing in [vec![], vec![aimed, limit], vec![compared, limit], vec![compared, aimed], vec![compared, (assertion::AT_REST, 1, 0), limit], vec![compared, aimed, (ENDS_OF_Y1, 1, 1)], vec![compared, aimed, ends]] {
            assert!(!passes("Y1-aimed", single, missing));
        }
    }
}

/// Changes the slots of the newest image of a directory and seals the image again.
fn change_the_last_barrier(dir: &Path, change: impl FnOnce(&mut [u8])) {
    let (path, newest) = super::super::image::newest(dir).unwrap().unwrap();
    let mut slots = newest.slots.clone();
    change(&mut slots);
    let table = nanocrick::StateTable::new(newest.header.slot_count);
    table.load(&slots);
    let h = &newest.header;
    let commit = nanocrick::savepoint::CommitHeader {
        epoch_id: h.epoch_id,
        ingress_record_offset: h.ingress_record_offset,
        egress_record_offset: h.egress_record_offset,
        dlq_record_offset: h.dlq_record_offset,
        barrier_timestamp_ns: h.barrier_timestamp_ns,
        slab_write_offset: h.slab_write_offset,
    };
    std::fs::write(path, nanocrick::savepoint::image(&table, h.profile_id, &commit)).unwrap();
}

/// Changes each sink that holds records at its first and last byte, by one record more and by one less, and then a slot
/// of the last barrier. The comparison must name each place, which only the oracle knows to be wrong.
fn every_change_is_found(dir: &Path, sinks: &[(&str, &str)]) {
    let equal = || equals_oracle(assertion::KILLED_ORACLE, dir).unwrap();
    assert_eq!(equal(), Checked { assertion: assertion::KILLED_ORACLE, failure: None });
    for &(sink, named) in sinks {
        let whole = std::fs::read(dir.join(sink)).unwrap();
        let records = whole.len() / 128;
        assert!(records > 1, "{sink} has records to change");
        let mut first = whole.clone();
        first[0] ^= 1;
        let mut last = whole.clone();
        *last.last_mut().unwrap() ^= 1;
        let longer = [&whole[..], &whole[whole.len() - 128..]].concat();
        let shorter = whole[..whole.len() - 128].to_vec();
        for (what, bytes, at) in [("first byte", first, 0), ("last byte", last, records - 1), ("one more", longer, records), ("one less", shorter, records - 1)] {
            std::fs::write(dir.join(sink), bytes).unwrap();
            let failure = equal().failure.unwrap_or_else(|| panic!("{sink}, {what}: not found"));
            let place = format!("{named}, record {at}");
            let rest = failure.strip_prefix(&place).unwrap_or_else(|| panic!("{sink}, {what}: expected {place}, found {failure}"));
            assert!(!rest.starts_with(|c: char| c.is_ascii_digit()), "{sink}, {what}: {failure}");
        }
        std::fs::write(dir.join(sink), whole).unwrap();
    }
    assert_eq!(equal().failure, None);
    change_the_last_barrier(dir, |slots| slots[64] ^= 1);
    let failure = equal().failure.expect("the last barrier is compared");
    assert!(failure.contains("slot 1,"), "{failure}");
}

/// The comparison that the schedule over `year` ends with, over the small streams of the same rules version.
// @spec NC-GYM-CARD-PROOF-623
#[test]
fn a_run_of_rules_version_2_equals_the_oracle_until_a_sink_or_its_last_barrier_is_changed() {
    for (stream, sinks) in [("payments", &[("egress.bin", "egress")][..]), ("hostile-payments", &[("egress.bin", "egress"), ("dlq.bin", "dead letters")])] {
        let dir = toy::scratch(&format!("oracle-{stream}")).join("run");
        make(&fixture(stream).unwrap(), &dir).unwrap();
        super::super::run_cmd::run_directory(&dir, &Default::default(), Default::default()).unwrap();
        every_change_is_found(&dir, sinks);
    }
}

/// Not a test: with `NC_LIFE_OF_A_TEST` set, this test binary is one `card-year life`.
#[test]
fn the_process_of_a_life_of_the_card_year() {
    let Ok(args) = std::env::var("NC_LIFE_OF_A_TEST") else { return };
    let args: Vec<String> = args.split_whitespace().skip(1).map(str::to_owned).collect();
    std::process::exit(super::super::life::life(&super::super::life::LifeArgs::parse(&args).unwrap()));
}

/// The end of the schedule over `year`, rehearsed over `payments`: a directory that many lives wrote.
// @spec NC-GYM-CARD-PROOF-623
#[test]
fn a_killed_run_of_many_lives_is_kept_and_equals_the_oracle_and_is_removed_after_the_comparison() {
    use std::os::unix::fs::PermissionsExt;
    let at = toy::scratch("rehearsal");
    make(&fixture("payments").unwrap(), &at.join("stream")).unwrap();
    let binary = at.join("card-year");
    let test = "proof::kills::tests::the_process_of_a_life_of_the_card_year";
    let own = std::env::current_exe().unwrap();
    std::fs::write(&binary, format!("#!/bin/sh\nNC_LIFE_OF_A_TEST=\"$*\" exec '{}' --exact {test} --nocapture\n", own.display())).unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
    let year = cases(Scale::Long).into_iter().find(|c| c.stream == "year").expect("a schedule over year");
    let run = |name: &str| {
        let spec = KillRunSpec {
            stream: at.join("stream"),
            dir: at.join(name),
            binary: binary.clone(),
            kill: KillChoice::Seeded { seed: 716, kills: 8 },
            check_invariants: false,
            scale: Some(Scale::Long),
        };
        (kill_run_with(&spec, demands(&year)).unwrap(), spec.dir.join("killed"))
    };
    let (mut passed, killed) = run("kept");
    assert_eq!(passed.end, CommandEnd::default(), "{:?}", passed.end);
    assert!(passed.lives.len() == 9 && passed.lives.iter().filter(|l| l.resumed_at > 0).count() > 1, "{}", passed.kill_list());
    compare_and_remove(&mut passed, &killed, |dir| equals_oracle(assertion::KILLED_ORACLE, dir)).unwrap();
    assert_eq!(passed.end, CommandEnd::default(), "{:?}", passed.end);
    assert_eq!(passed.assertions.iter().find(|a| a.0 == assertion::KILLED_ORACLE), Some(&(assertion::KILLED_ORACLE, 1, 0)));
    assert!(!killed.exists());

    let (_, killed) = run("changed");
    every_change_is_found(&killed, &[("egress.bin", "egress")]);
}

// @spec NC-GYM-CARD-PROOF-725
#[test]
fn at_every_scale_a_kill_is_aimed_right_after_the_commit_of_an_image_that_holds_an_uncredited_payment() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let aimed: Vec<_> = cases(scale).into_iter().filter(|c| c.schedule == Schedule::Uncredited).map(|c| (c.stream, c.id())).collect();
        assert_eq!(aimed, [("P2", "P2-uncredited".to_owned())]);
    }
    let plans = uncredited_plans();
    let kill = plans[0].kill.unwrap();
    assert_eq!((kill.class, kill.epoch_id, kill.index, kill.cut), (KillClass::Commit, 25, KillIndex::After, Cut::Whole));
    assert!(plans[1..].iter().all(|p| p.kill.is_none()), "nothing else is killed");
    assert_eq!((plans[0].topology.batch, plans[0].topology.ring), (1, 1), "nothing is pulled ahead of the barrier");
    // At that barrier the payment has arrived, and the next settlement step credits it.
    let case = super::super::compare::payments::payment_cases().into_iter().find(|c| c.id == "P2").unwrap();
    let stated = |epoch, field| case.stated.iter().find(|s| (s.epoch_id, s.field) == (epoch, field)).map(|s| s.value);
    assert_eq!((stated(25, "payments_window"), stated(25, "cycle_payments"), stated(26, "cycle_payments")), (Some(2_500), Some(0), Some(2_500)));
}

// @spec NC-GYM-CARD-PROOF-725
#[test]
fn a_kill_is_right_after_the_commit_only_when_it_landed_on_the_next_pull_and_not_at_the_settlement_step() {
    let at = |phase, epoch_id, call: &str| {
        let (mut record, _) = life("Commit:25:after:-", None, phase, Some(CommitKind::Cached), 25, 1);
        let seen = record.evidence.as_mut().unwrap();
        (seen.epoch_id, seen.call) = (epoch_id, call.into());
        let mut killed = KillRun { assertions: vec![], ..run(vec![(record, 1), finishing()]) };
        killed_at_rest(&mut killed);
        let failed = !killed.end.failed.is_empty();
        assert_eq!(killed.assertions, [(assertion::AT_REST, 1, u64::from(failed))]);
        !failed
    };
    assert!(at(Phase::After, 25, "pull"));
    assert!(!at(Phase::After, 25, "on_tick"), "that step has credited the payment in memory");
    assert!(!at(Phase::After, 26, "pull"));
    assert!(!at(Phase::Commit, 25, "pull"));
    // Each kill right after a commit is judged, by the epoch of its own plan; one at a TICK is none.
    let mut lives = vec![];
    for (kill, phase, epoch, call) in [("Commit:24:after:-", Phase::After, 24, "pull"), ("Tick:25:603:-", Phase::Tick, 24, "on_tick"), ("Commit:25:after:-", Phase::After, 25, "on_tick")] {
        let (mut record, dlq) = life(kill, None, phase, None, epoch, 1);
        let seen = record.evidence.as_mut().unwrap();
        (seen.epoch_id, seen.call) = (epoch, call.into());
        lives.push((record, dlq));
    }
    let mut killed = KillRun { assertions: vec![], ..run(lives) };
    killed_at_rest(&mut killed);
    assert_eq!((killed.assertions, killed.end.failed.len()), (vec![(assertion::AT_REST, 2, 1)], 1));
    // A kill that never landed is a failure already, and is not judged.
    let mut none = KillRun { assertions: vec![], ..run(vec![finishing()]) };
    killed_at_rest(&mut none);
    assert_eq!((none.assertions.len(), none.end), (0, CommandEnd::default()));
}

// @spec NC-GYM-CARD-PROOF-1086
#[test]
fn at_every_scale_four_kills_are_aimed_around_the_first_two_charges_of_f0() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let over: Vec<_> = cases(scale).into_iter().filter(|c| c.stream == "F0").map(|c| (c.schedule, c.id())).collect();
        assert_eq!(over, [(Schedule::Survivor0, "F0-survivor-0".to_owned()), (Schedule::Fees, "F0-aimed".to_owned())], "{scale:?}");
        assert_eq!(cases(scale).iter().filter(|c| c.schedule == Schedule::Fees).count(), 1, "and over no other stream");
    }
    let stream = toy::scratch("plans-of-f0").join("F0");
    make_stream("F0", &stream).unwrap();
    let plans = fee_plans(&barrier_list(&stream).unwrap()).unwrap();
    let records = &super::super::compare::payments::worked::fee_cases().into_iter().find(|c| c.id == "F0").unwrap().stream.records;
    // The TICKs of 25 January and 25 February 2028 at 00:00, by the days from 1970 on.
    let tick_of = |day: u64| records.iter().position(|r| r.status_flag == nc_abi::status::TICK && r.timestamp_ns == day * 86_400 * 1_000_000_000).unwrap() as u64;
    let kills: Vec<_> = plans.iter().map(|p| p.kill.expect("four lives are killed")).map(|k| (k.class, k.epoch_id, k.index, k.cut)).collect();
    use KillClass::{Commit, Tick};
    let want = [
        (Commit, 24, KillIndex::After, Cut::Whole),
        (Tick, 25, KillIndex::At(tick_of(21_208)), Cut::Whole),
        (Commit, 25, KillIndex::After, Cut::Whole),
        (Tick, 56, KillIndex::At(tick_of(21_239)), Cut::Whole),
    ];
    assert_eq!(kills, want);
    for plan in plans.iter().filter(|p| p.kill.unwrap().class == Commit) {
        assert_eq!((plan.topology.batch, plan.topology.ring), (1, 1), "nothing is pulled ahead of the barrier");
    }
    // A list without the barrier of 25 February has no such plans.
    assert_eq!(fee_plans(&barrier_list(&stream).unwrap()[..55]), None);
}

/// A finished run of F0 in a new directory.
fn run_of_f0(name: &str) -> std::path::PathBuf {
    let dir = toy::scratch(name).join("killed");
    make_stream("F0", &dir).unwrap();
    super::super::run_cmd::run_directory(&dir, &Default::default(), Default::default()).unwrap();
    dir
}

// @spec NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1088, NC-GYM-CARD-PROOF-1089
#[test]
fn a_killed_run_of_f0_with_another_last_fee_or_another_balance_or_another_egress_fails() {
    let case = KillCase { stream: "F0", schedule: Schedule::Fees };
    let judged = |dir: &Path| {
        let mut run = KillRun { summary: "digest x\n".into(), ..sound() };
        judge_killed(&case, &mut run, dir);
        let count = |name: &str| run.assertions.iter().filter(|a| a.0 == name).map(|a| (a.1, a.2)).collect::<Vec<_>>();
        (count(assertion::FEES), count(assertion::KILLED_ORACLE), run.end.failed)
    };
    // LEDGER slot 3: `posted_balance` at byte 0 in 8 bytes, `cycle_late_fee` at byte 58 in 2.
    let ledger = |fee: u16, balance: i64| {
        move |slots: &mut [u8]| {
            assert_eq!((&slots[3 * 64 + 58..][..2], &slots[3 * 64..][..8]), (&4_100u16.to_le_bytes()[..], &611_200i64.to_le_bytes()[..]));
            slots[3 * 64 + 58..][..2].copy_from_slice(&fee.to_le_bytes());
            slots[3 * 64..][..8].copy_from_slice(&balance.to_le_bytes());
        }
    };
    let dir = run_of_f0("f0-sound");
    assert_eq!(judged(&dir), (vec![(1, 0)], vec![(1, 0)], vec![]));
    assert!(!dir.exists(), "what passed is removed, and was judged before that");

    // Too low and too high.
    for (name, fee, balance, found) in [
        ("f0-fee", 3_000, 611_200, "cycle_late_fee 3000"),
        ("f0-balance", 4_100, 610_100, "posted_balance 610100"),
        ("f0-fee-high", 4_101, 611_200, "cycle_late_fee 4101"),
        ("f0-balance-high", 4_100, 611_201, "posted_balance 611201"),
    ] {
        let dir = run_of_f0(name);
        change_the_last_barrier(&dir, ledger(fee, balance));
        let (fees, _, failed) = judged(&dir);
        assert_eq!((fees, dir.exists()), (vec![(1, 1)], true), "{name}");
        assert!(failed.iter().any(|f| f.starts_with(assertion::FEES) && f.contains(found)), "{name}: {failed:?}");
    }

    let dir = run_of_f0("f0-egress");
    let mut egress = std::fs::read(dir.join("egress.bin")).unwrap();
    egress[64] ^= 1;
    std::fs::write(dir.join("egress.bin"), egress).unwrap();
    let (fees, compared, failed) = judged(&dir);
    assert_eq!((fees, compared, dir.exists()), (vec![(1, 0)], vec![(1, 1)], true));
    assert!(failed.len() == 1 && failed[0].contains("egress"), "{failed:?}");

    // A run that did not finish has no last barrier to judge.
    let mut unfinished = sound();
    judge_killed(&case, &mut unfinished, &dir);
    assert!(unfinished.assertions.iter().all(|a| a.0 != assertion::FEES && a.0 != assertion::KILLED_ORACLE));
}

/// The name of the check of what `L26-aimed` leaves.
const ENDS_OF_L26: &str = "the killed run ends with both holds of L26 expired and none held";

// @spec NC-GYM-CARD-PROOF-1223
#[test]
fn at_every_scale_l26_has_its_fixed_plans_and_one_aimed_run() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let all = cases(scale);
        let over: Vec<_> = all.iter().filter(|c| c.stream == "L26").map(KillCase::id).collect();
        assert_eq!(over, ["L26-survivor-0", "L26-aimed"], "{scale:?}");
        assert_eq!(all.iter().filter(|c| c.id().ends_with("-aimed")).count(), 3, "that, F0-aimed and Y1-aimed");
    }
}

/// A finished run of L26, kept as the kill run leaves its `killed/`. Every value of the last barrier is changed alone, to
/// what a wrong program would leave and to both sides of it, and the check of the values has to notice each by itself.
// @spec NC-GYM-CARD-PROOF-1224, NC-GYM-CARD-PROOF-1226, NC-GYM-CARD-PROOF-1235
#[test]
fn a_killed_run_of_l26_with_an_open_hold_or_held_credit_or_another_second_or_another_egress_fails() {
    let case = cases(Scale::Fast).into_iter().find(|c| c.id() == "L26-aimed").expect("the aimed run over L26");
    let judged = |dir: &Path| {
        let mut run = KillRun { summary: "digest x\n".into(), ..sound() };
        judge_killed(&case, &mut run, dir);
        let count = |name: &str| run.assertions.iter().filter(|a| a.0 == name).map(|a| (a.1, a.2)).collect::<Vec<_>>();
        (count(ENDS_OF_L26), count(assertion::KILLED_ORACLE), run.end.failed)
    };
    let run_of_l26 = |name: &str| {
        let dir = toy::scratch(name).join("killed");
        make_stream("L26", &dir).unwrap();
        super::super::run_cmd::run_directory(&dir, &Default::default(), Default::default()).unwrap();
        dir
    };
    let dir = run_of_l26("l26-sound");
    assert_eq!(judged(&dir), (vec![(1, 0)], vec![(1, 0)], vec![]));
    assert!(!dir.exists(), "what passed is removed, and was judged before that");

    let dir = run_of_l26("l26-changed");
    let (path, _) = super::super::image::newest(&dir).unwrap().unwrap();
    let whole = std::fs::read(&path).unwrap();
    // APPROVAL: `state` at byte 48, `hold` at 52 and `settled_s` at 60 in 4 bytes each. LEDGER: `confirmed_holds` in 8.
    let holds: std::ops::Range<usize> = wire::field(SlotKind::Ledger, "confirmed_holds", 4).unwrap().range();
    let state = |slot: usize, to: u8| (slot * 64 + 48, vec![to]);
    let settled = |slot: usize, to: u32| (slot * 64 + 60, to.to_le_bytes().to_vec());
    let held = |to: i64| (3 * 64 + holds.start, to.to_le_bytes().to_vec());
    let open = vec![state(7, 1), (7 * 64 + 52, 10_000u32.to_le_bytes().to_vec()), settled(7, 122_400)];
    for (writes, found) in [
        (open, "slot 7: state 1"),
        (vec![held(20_000)], "slot 3: confirmed_holds 20000"),
        (vec![held(1)], "slot 3: confirmed_holds 1"),
        (vec![held(-1)], "slot 3: confirmed_holds -1"),
        (vec![state(7, 3)], "slot 7: state 3"),
        (vec![state(7, 5)], "slot 7: state 5"),
        (vec![settled(7, 777_599)], "slot 7: settled_s 777599"),
        (vec![settled(7, 777_601)], "slot 7: settled_s 777601"),
        (vec![state(8, 3)], "slot 8: state 3"),
        (vec![state(8, 5)], "slot 8: state 5"),
        (vec![settled(8, 1_123_199)], "slot 8: settled_s 1123199"),
        (vec![settled(8, 1_123_201)], "slot 8: settled_s 1123201"),
    ] {
        change_the_last_barrier(&dir, |slots| {
            for (at, bytes) in &writes {
                assert_ne!(&slots[*at..*at + bytes.len()], &bytes[..], "{found}: nothing is changed");
                slots[*at..*at + bytes.len()].copy_from_slice(bytes);
            }
        });
        let (ends, _, failed) = judged(&dir);
        assert_eq!((ends, dir.exists()), (vec![(1, 1)], true), "{found}");
        assert!(failed.iter().any(|f| f.starts_with(ENDS_OF_L26) && f.contains(&format!("{found}, not "))), "{found}: {failed:?}");
        std::fs::write(&path, &whole).unwrap();
    }

    let mut egress = std::fs::read(dir.join("egress.bin")).unwrap();
    egress[64] ^= 1;
    std::fs::write(dir.join("egress.bin"), egress).unwrap();
    let (ends, compared, failed) = judged(&dir);
    assert_eq!((ends, compared, dir.exists()), (vec![(1, 0)], vec![(1, 1)], true));
    assert!(failed.len() == 1 && failed[0].contains("egress"), "{failed:?}");

    // A run that did not finish has no last barrier to judge.
    let mut unfinished = sound();
    judge_killed(&case, &mut unfinished, &dir);
    assert!(unfinished.assertions.iter().all(|a| a.0 != ENDS_OF_L26 && a.0 != assertion::KILLED_ORACLE));
}

// @spec NC-GYM-CARD-PROOF-1225
#[test]
fn the_kills_over_each_stream_of_rules_version_4_are_on_its_lines_and_on_those_of_no_other_version() {
    let notes = |runs: &[(&'static str, KillRun)]| {
        let mut report = SuiteReport::new(Suite::Kills, Scale::Release);
        note_versions(&mut report, runs);
        assert!(report.failures.is_empty() && report.assertions.is_empty(), "a reader is told; nothing is demanded");
        report.notes
    };
    let first = |n: usize| {
        let mut lives = complete();
        lives.truncate(n);
        run(lives)
    };
    for stream in VERSION_4 {
        let alone = notes(&[("short", run(complete())), (stream, first(3))]);
        assert_eq!(alone.len(), 6 + 13, "six classes and thirteen sums: {alone:?}");
        assert!(alone.iter().all(|n| n.starts_with("rules version 4: ")), "{alone:?}");
        for line in ["commit drawn 3, landed 3", "tick drawn 0, landed 0", "a kill landed inside a cached commit: 1", "a life was killed with survivor 0: 0"] {
            assert!(alone.contains(&format!("rules version 4: {line}")), "{line}: {alone:?}");
        }
    }
    let others = || vec![("P2", first(2)), ("F0", first(5))];
    let without = notes(&others());
    let with = notes(&[others(), vec![("expiry", first(3)), ("L26", first(1))]].concat());
    assert_eq!(with[..without.len()], without[..], "the lines of the versions before stay");
    assert!(with[without.len()..].contains(&"rules version 4: commit drawn 4, landed 4".to_owned()), "{with:?}");
}

/// The name of the check of what `Y1-aimed` leaves.
const ENDS_OF_Y1: &str = "the killed run ends with the limit, the count and the next number of Y1";

// @spec NC-GYM-CARD-PROOF-1291, NC-GYM-CARD-PROOF-459
#[test]
fn at_every_scale_y1_has_its_fixed_plans_and_one_aimed_run() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let over: Vec<_> = cases(scale).iter().filter(|c| c.stream == "Y1").map(KillCase::id).collect();
        assert_eq!(over, ["Y1-survivor-0", "Y1-aimed"], "{scale:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-1291
#[test]
fn the_aimed_kills_of_y1_run_the_first_three_operators_in_one_stage_and_the_last_in_another() {
    let plans = limit_plans(&stream_of_limits().unwrap().records).expect("the TICKs of Y1");
    let topologies: Vec<_> = plans.into_iter().map(|p| p.topology).collect();
    let one = PlanTopology { partition: vec![3, 1], batch: 1, ring: 1, ..PlanTopology::default() };
    assert_eq!(topologies, vec![one; 4]);
}

/// The fixed plans name one stage and a stage for each operator, of which version 5 has four.
// @spec NC-GYM-CARD-PROOF-459
#[test]
fn the_fixed_plans_split_the_operators_of_the_rules_version_of_their_stream() {
    let partitions = |version| survivor_0_plans(&Barrier { position: 40, epoch_id: 7 }, version).unwrap().into_iter().map(|p| p.topology.partition).collect::<Vec<_>>();
    for version in 1..=4 {
        assert_eq!(partitions(version), [vec![3], vec![1, 1, 1]], "version {version}");
    }
    assert_eq!(partitions(5), [vec![4], vec![1, 1, 1, 1]]);
}

/// A finished run of Y1 in a new directory, kept as the kill run leaves its `killed/`.
fn run_of_y1(name: &str) -> std::path::PathBuf {
    let dir = toy::scratch(name).join("killed");
    make_stream("Y1", &dir).unwrap();
    super::super::run_cmd::run_directory(&dir, &Default::default(), Default::default()).unwrap();
    dir
}

/// What the suite says of such a run: the check of the last values and the comparison with the oracle, each with how often it was
/// made and failed, and the failures.
fn judged_as_y1(dir: &Path) -> (Vec<(u64, u64)>, Vec<(u64, u64)>, Vec<String>) {
    let case = cases(Scale::Fast).into_iter().find(|c| c.id() == "Y1-aimed").expect("the aimed run over Y1");
    let mut run = KillRun { summary: "digest x\n".into(), ..sound() };
    judge_killed(&case, &mut run, dir);
    let count = |name: &str| run.assertions.iter().filter(|a| a.0 == name).map(|a| (a.1, a.2)).collect::<Vec<_>>();
    (count(ENDS_OF_Y1), count(assertion::KILLED_ORACLE), run.end.failed)
}

/// No record of Y1 is dead-lettered, so the one way in which its DLQ can be wrong is to hold a record.
// @spec NC-GYM-CARD-PROOF-1293
#[test]
fn a_killed_run_of_y1_with_a_dead_letter_fails() {
    let dir = run_of_y1("y1-dead-letter");
    assert_eq!(std::fs::read(dir.join("dlq.bin")).unwrap(), b"");
    let record = std::fs::read(dir.join("ingress.bin")).unwrap()[..128].to_vec();
    std::fs::write(dir.join("dlq.bin"), record).unwrap();
    let (ends, compared, failed) = judged_as_y1(&dir);
    assert_eq!((ends, compared, dir.exists()), (vec![(1, 0)], vec![(1, 1)], true));
    assert!(failed.len() == 1 && failed[0].starts_with(&format!("{}: dead letters, record 0", assertion::KILLED_ORACLE)), "{failed:?}");
}

/// A finished run of Y1, kept as the kill run leaves its `killed/`. Each of the three values of the last barrier is changed
/// alone, below and above, and the check of the values has to notice each, as the comparison with the oracle has to.
// @spec NC-GYM-CARD-PROOF-1293, NC-GYM-CARD-PROOF-1295
#[test]
fn a_killed_run_of_y1_with_another_limit_or_count_or_next_number_or_another_egress_fails() {
    let case = cases(Scale::Fast).into_iter().find(|c| c.id() == "Y1-aimed").expect("the aimed run over Y1");
    let dir = run_of_y1("y1-sound");
    assert_eq!(judged_as_y1(&dir), (vec![(1, 0)], vec![(1, 0)], vec![]));
    assert!(!dir.exists(), "what passed is removed, and was judged before that");

    let dir = run_of_y1("y1-changed");
    let (path, _) = super::super::image::newest(&dir).unwrap().unwrap();
    let whole = std::fs::read(&path).unwrap();
    // AUTH slot 1: `request_limit` at byte 40, `cycle_requests` at 42 and `limit_next` at 44, in 2 bytes each.
    for (name, at, right, wrong) in [("cycle_requests", 42, 1u16, [2u16, 0]), ("limit_next", 44, 7, [6, 8]), ("request_limit", 40, 2, [1, 3])] {
        for to in wrong {
            change_the_last_barrier(&dir, |slots| {
                assert_eq!(slots[64 + at..][..2], right.to_le_bytes(), "{name}");
                slots[64 + at..][..2].copy_from_slice(&to.to_le_bytes());
            });
            let (ends, compared, failed) = judged_as_y1(&dir);
            assert_eq!((ends, compared, dir.exists()), (vec![(1, 1)], vec![(1, 1)], true), "{name} {to}");
            let found = format!("slot 1: {name} {to}, not {right}");
            assert!(failed.iter().any(|f| f.starts_with(ENDS_OF_Y1) && f.contains(&found)), "{found}: {failed:?}");
            std::fs::write(&path, &whole).unwrap();
        }
    }

    let mut egress = std::fs::read(dir.join("egress.bin")).unwrap();
    egress[64] ^= 1;
    std::fs::write(dir.join("egress.bin"), egress).unwrap();
    let (ends, compared, failed) = judged_as_y1(&dir);
    assert_eq!((ends, compared, dir.exists()), (vec![(1, 0)], vec![(1, 1)], true));
    assert!(failed.len() == 1 && failed[0].contains("egress"), "{failed:?}");

    // A run that did not finish has no last barrier to judge.
    let mut unfinished = sound();
    judge_killed(&case, &mut unfinished, &dir);
    assert!(unfinished.assertions.iter().all(|a| a.0 != ENDS_OF_Y1 && a.0 != assertion::KILLED_ORACLE));
}

// @spec NC-GYM-CARD-PROOF-1292
#[test]
fn the_kills_over_each_stream_of_rules_version_5_are_on_its_lines_and_on_those_of_no_other_version() {
    let notes = |runs: &[(&'static str, KillRun)]| {
        let mut report = SuiteReport::new(Suite::Kills, Scale::Release);
        note_versions(&mut report, runs);
        assert!(report.failures.is_empty() && report.assertions.is_empty(), "a reader is told; nothing is demanded");
        report.notes
    };
    let first = |n: usize| {
        let mut lives = complete();
        lives.truncate(n);
        run(lives)
    };
    for stream in VERSION_5 {
        let alone = notes(&[("short", run(complete())), (stream, first(3))]);
        assert_eq!(alone.len(), 6 + 13, "six classes and thirteen sums: {alone:?}");
        assert!(alone.iter().all(|n| n.starts_with("rules version 5: ")), "{alone:?}");
        for line in ["commit drawn 3, landed 3", "tick drawn 0, landed 0", "a kill landed inside a cached commit: 1", "a life was killed with survivor 0: 0"] {
            assert!(alone.contains(&format!("rules version 5: {line}")), "{line}: {alone:?}");
        }
    }
    let others = || vec![("P2", first(2)), ("F0", first(5)), ("L26", first(4))];
    let without = notes(&others());
    let with = notes(&[others(), vec![("limits", first(3)), ("Y1", first(1))]].concat());
    assert_eq!(with[..without.len()], without[..], "the lines of the versions before stay");
    assert!(with[without.len()..].contains(&"rules version 5: commit drawn 4, landed 4".to_owned()), "{with:?}");
}

// @spec NC-GYM-CARD-PROOF-724, NC-GYM-CARD-PROOF-1099
#[test]
fn where_the_kills_over_streams_of_rules_version_2_and_of_version_3_landed_is_told_apart_from_the_sums_over_all() {
    let notes = |runs: &[(&'static str, KillRun)]| {
        let mut report = SuiteReport::new(Suite::Kills, Scale::Fast);
        note_versions(&mut report, runs);
        assert!(report.failures.is_empty() && report.assertions.is_empty(), "a reader is told; nothing is demanded");
        report.notes
    };
    let mut few = complete();
    few.truncate(2);
    let runs = [("short", run(complete())), ("P2", run(few)), ("hostile-payments", run(complete().split_off(8)))];
    let told = notes(&runs);
    assert!(told.iter().all(|n| n.starts_with("rules version 2: ")), "{told:?}");
    // Lives 0 and 1 of `complete`, and 8 to 11 of it; the last is the finishing one.
    let mut want: Vec<String> = [("commit", 2, 2), ("restore", 0, 0), ("source", 0, 1), ("egress", 0, 0), ("dlq", 1, 1), ("tick", 1, 1)]
        .map(|(class, drawn, landed)| format!("rules version 2: {class} drawn {drawn}, landed {landed}"))
        .to_vec();
    for (what, times) in [
        ("a kill landed inside a creation commit", 1),
        ("a kill landed inside a replacement commit", 1),
        ("a kill landed inside a cached commit", 0),
        ("a commit kill landed as after", 0),
        ("a restore kill landed as after", 0),
        ("a life was killed with survivor 0", 0),
        ("a dlq kill landed above a committed DLQ offset of 0", 1),
    ] {
        want.push(format!("rules version 2: {what}: {times}"));
    }
    for line in want {
        assert!(told.contains(&line), "{line}: {told:?}");
    }
    assert_eq!(notes(&[("short", run(complete())), ("hostile", run(complete()))]), Vec::<String>::new());

    // Rules version 3 has lines of its own, of the same counts, and adds nothing to those of version 2.
    let of = |prefix: &str, notes: &[String]| -> Vec<String> { notes.iter().filter_map(|n| n.strip_prefix(prefix)).map(str::to_owned).collect() };
    let mut few = complete();
    few.truncate(3);
    let of_3 = notes(&[("short", run(complete())), ("F0", run(few))]);
    assert_eq!(of("rules version 3: ", &of_3).len(), of_3.len(), "{of_3:?}");
    assert_eq!(of_3.len(), told.len());
    for line in ["commit drawn 3, landed 3", "tick drawn 0, landed 0", "a kill landed inside a cached commit: 1", "a life was killed with survivor 0: 0"] {
        assert!(of("rules version 3: ", &of_3).iter().any(|l| l == line), "{line}: {of_3:?}");
    }
    let mut few = complete();
    few.truncate(3);
    let [of_short, of_p2, of_hostile] = runs;
    let both = notes(&[of_short, of_p2, ("F0", run(few)), of_hostile]);
    assert_eq!(of("rules version 2: ", &both), of("rules version 2: ", &told));
    assert_eq!(of("rules version 3: ", &both), of("rules version 3: ", &of_3));
    assert_eq!(both.len(), told.len() + of_3.len());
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
            // `year` runs once, under its one schedule, and is compared through the killed run (PROOF-622, PROOF-623).
            let runs = usize::from(stream != "year");
            assert_eq!(all.iter().filter(|c| c.stream == stream && c.schedule == Schedule::Survivor0).count(), runs, "{scale:?} {stream}");
        }
    }
    let plans = survivor_0_plans(&Barrier { position: 40, epoch_id: 7 }, 1).unwrap();
    let first = plans[0].kill.unwrap();
    assert_eq!((first.class, first.epoch_id, first.cut), (KillClass::Source, 7, Cut::Whole));
    assert_eq!(first.index, KillIndex::At(20), "half the position of the CHECKPOINT");
    let second = plans[1].kill.unwrap();
    // Calls 0 and 1 of a commit are the syncs of the sinks.
    assert_eq!((second.class, second.epoch_id, second.index), (KillClass::Commit, 7, KillIndex::At(2)));
    assert!(plans[2..].iter().all(|p| p.kill.is_none()), "nothing else is killed");
    let nearest = survivor_0_plans(&Barrier { position: 1, epoch_id: 1 }, 1).unwrap();
    assert_eq!(nearest[0].kill.unwrap().index, KillIndex::At(0));
    assert_eq!(survivor_0_plans(&Barrier { position: 0, epoch_id: 1 }, 1), None);
}

// @spec NC-GYM-CARD-PROOF-457
#[test]
fn a_larger_scale_runs_every_case_of_the_smaller_ones_under_the_same_id() {
    let ids = |s| cases(s).iter().map(KillCase::id).collect::<BTreeSet<_>>();
    let (fast, release, long) = (ids(Scale::Fast), ids(Scale::Release), ids(Scale::Long));
    assert!(fast.is_subset(&release) && release.is_subset(&long));
    // The summands behind those of version 1 are the cases over streams of rules version 2, then the two over F0, those
    // over L26 and over `expiry`, and last those over Y1 and over `limits`.
    let of = |version_1: usize, version_2: usize, version_4: usize, version_5: usize| version_1 + version_2 + 2 + version_4 + version_5;
    assert_eq!(fast.len(), of(2 * 4, 2 + 2, 2, 2));
    assert_eq!((release.len(), long.len()), (of(4 * 21, 2 * 6 + 2, 2 + 4, 2 + 4), of(4 * 101 + 2, 2 * 6 + 1 + 2, 2 + 4, 2 + 4)), "the ids are distinct");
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
        life("Commit:3:2:-", Commit, Phase::Commit, Some(CommitKind::Replacement), 2, 1),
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
    lives[2].0.commit_kind = Some(CommitKind::Replacement);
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

// One of the two runs on the pool, the other alone after it.
// @spec NC-GYM-CARD-PROOF-821
#[test]
fn a_case_that_panics_is_a_failed_case_with_the_message_and_the_others_run() {
    let case = |stream, seed| KillCase { stream, schedule: Schedule::Seeded { seed, kills: 1 } };
    let all = vec![case("short", 1), case("short", 2), case("short", 3), case("year", 4), case("year", 5)];
    let mut report = SuiteReport::new(Suite::Kills, Scale::Long);
    let runs = run_all(&mut report, all, |c| {
        assert!(c.id() != "short-seed-2" && c.id() != "year-seed-4", "an offset out of range");
        Ok(sound())
    });
    assert_eq!(runs.iter().map(|(stream, _)| *stream).collect::<Vec<_>>(), ["short", "short", "year"]);
    for id in ["short-seed-2", "year-seed-4"] {
        let named = |f: &&String| f.starts_with(&format!("{id}: ")) && f.contains("panicked") && f.contains("an offset out of range");
        assert_eq!(report.failures.iter().filter(named).count(), 1, "{id}: {:?}", report.failures);
    }
    assert!(!report.passed());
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
