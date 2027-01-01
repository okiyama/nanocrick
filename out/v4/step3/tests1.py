import re
K='src/proof/kills/tests.rs'; s=open(K).read()
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a); s=s.replace(a,b)
r('''const VERSION_3: &str = "F0";

fn is_of_version_1(stream: &str) -> bool {
    !VERSION_2.contains(&stream) && stream != VERSION_3
}
''','''const VERSION_3: &str = "F0";
/// The streams of rules version 4.
const VERSION_4: [&str; 2] = ["expiry", "L26"];

fn is_of_version_1(stream: &str) -> bool {
    !VERSION_2.contains(&stream) && stream != VERSION_3 && !VERSION_4.contains(&stream)
}
''')
r('''/// The first law of rules version 2: what''','''// @spec NC-GYM-CARD-PROOF-1227
#[test]
fn from_the_scale_release_on_expiry_runs_under_three_seeds_with_25_kills_each() {
    let of = |scale| VERSION_4.map(|stream| schedules(scale, stream));
    assert_eq!(of(Scale::Fast), [vec![], vec![]]);
    assert_eq!(of(Scale::Release), [vec![25; 3], vec![]]);
    assert_eq!(of(Scale::Long), of(Scale::Release));
    assert_eq!(stream_of("expiry"), fixture("expiry"));
}

/// The first law of rules version 2: what''')
r('''.filter(|c| !["P2", VERSION_3].contains(&c.stream))''','''.filter(|c| !["P2", VERSION_3, "L26"].contains(&c.stream))''')
r('''            // The aimed cases are compared through their killed runs as well (PROOF-725, PROOF-1087).
            let keep_killed = year || [Schedule::Uncredited, Schedule::Fees].contains(&case.schedule);''','''            // The aimed cases are compared through their killed runs as well (PROOF-725, PROOF-1087, PROOF-1235).
            let keep_killed = year || ["P2-uncredited", "F0-aimed", "L26-aimed"].contains(&&*case.id());''')
r('''            assert!(!passes("F0-aimed", single, missing));
        }
''','''            assert!(!passes("F0-aimed", single, missing));
        }
        let ends = (ENDS_OF_L26, 1, 0);
        assert!(passes("L26-aimed", single, vec![compared, aimed, ends]));
        for missing in [vec![], vec![aimed, ends], vec![compared, ends], vec![compared, aimed], vec![compared, (assertion::AT_REST, 1, 0), ends], vec![compared, aimed, (ENDS_OF_L26, 1, 1)], vec![compared, aimed, fees]] {
            assert!(!passes("L26-aimed", single, missing));
        }
''')
r('''NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1088
#[test]
fn a_finished_schedule''','''NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1088, NC-GYM-CARD-PROOF-1224, NC-GYM-CARD-PROOF-1235
#[test]
fn a_finished_schedule''')
r('''// @spec NC-GYM-CARD-PROOF-724, NC-GYM-CARD-PROOF-1099
#[test]''','''/// The name of the check of what `L26-aimed` leaves.
const ENDS_OF_L26: &str = "the killed run ends with both holds of L26 expired and none held";

// @spec NC-GYM-CARD-PROOF-1223
#[test]
fn at_every_scale_l26_has_its_fixed_plans_and_one_aimed_run() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let all = cases(scale);
        let over: Vec<_> = all.iter().filter(|c| c.stream == "L26").map(KillCase::id).collect();
        assert_eq!(over, ["L26-survivor-0", "L26-aimed"], "{scale:?}");
        assert_eq!(all.iter().filter(|c| c.id().ends_with("-aimed")).count(), 2, "that and F0-aimed");
    }
}

/// A finished run of L26, kept as the kill run leaves its `killed/`. Every value of the last barrier is changed alone, to
/// what a wrong program would leave and to both sides of it, and the check of the values has to notice each by itself.
// @spec NC-GYM-CARD-PROOF-1224, NC-GYM-CARD-PROOF-1226, NC-GYM-CARD-PROOF-1235
#[test]
fn a_killed_run_of_l26_with_an_open_hold_or_held_credit_or_another_second_or_another_egress_fails() {
    let case = cases(Scale::Fast).into_iter().find(|c| c.id() == "L26-aimed").expect("the aimed run over L26");
    let judged = |dir: &Path| {
        let mut run = KillRun { summary: "digest x\\n".into(), ..sound() };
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
    let holds = wire::field(SlotKind::Ledger, "confirmed_holds", 4).unwrap().range();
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
                assert_ne!(&slots[*at..at + bytes.len()], &bytes[..], "{found}: nothing is changed");
                slots[*at..at + bytes.len()].copy_from_slice(bytes);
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
        assert_eq!(alone.len(), 13, "six classes and seven sums: {alone:?}");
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

// @spec NC-GYM-CARD-PROOF-724, NC-GYM-CARD-PROOF-1099
#[test]''')
r('''    // The summands behind those of version 1 are the cases over streams of rules version 2, and the last the two over F0.
    assert_eq!((fast.len(), release.len(), long.len()), (2 * 4 + 2 + 2 + 2, 4 * 21 + 2 * 6 + 2 + 2, 4 * 101 + 2 + 2 * 6 + 1 + 2 + 2), "the ids are distinct");''',
'''    // The summands behind those of version 1 are the cases over streams of rules version 2, then the two over F0, and last
    // those over L26 and over `expiry`.
    let of = |version_1, version_2, version_4| version_1 + version_2 + 2 + version_4;
    assert_eq!(fast.len(), of(2 * 4, 2 + 2, 2));
    assert_eq!((release.len(), long.len()), (of(4 * 21, 2 * 6 + 2, 2 + 4), of(4 * 101 + 2, 2 * 6 + 1 + 2, 2 + 4)), "the ids are distinct");''')
open(K,'w').write(s)

P='tests/proof-kill.rs'; s=open(P).read()
r('''over P2 and over F0 two runs of explicit plans each.
    assert_eq!(report.cases_passed, 2 * (3 + 1) + (1 + 1) + 2 + 2);''','''over P2, F0 and L26 two runs of explicit plans each.
    assert_eq!(report.cases_passed, 2 * (3 + 1) + (1 + 1) + 2 + 2 + 2);''')
r('''(2 + 1) + (2 + 4));''','''(2 + 1) + (2 + 4) + (2 + 4));''')
r('''// @spec NC-GYM-CARD-PROOF-621
#[test]
fn a_case_over_each_stream_of_rules_version_2''','''/// Each kill is where the design puts it, by the kill list, and each next life starts at the survivor named there.
// @spec NC-GYM-CARD-PROOF-1223, NC-GYM-CARD-PROOF-1224, NC-GYM-CARD-PROOF-1225, NC-GYM-CARD-PROOF-1235
#[test]
fn a_run_killed_on_both_sides_of_two_expiries_ends_each_hold_once_and_equals_the_oracle() {
    let context = SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch("l26-aimed"), case: Some("L26-aimed".into()) };
    let report = kills::kills(&context).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!((report.faults["commit"].landed, report.faults["tick"].landed), (2, 2));
    assert_eq!((report.lives_fresh, report.lives_resumed), (1, 4));
    let counts = |name: &str| (report.assertions[name].evaluated, report.assertions[name].failed);
    assert_eq!(counts("killed run equals the oracle"), (1, 0));
    assert_eq!(counts("the killed run ends with both holds of L26 expired and none held"), (1, 0));
    assert_eq!(counts("the aimed kill landed before the next record"), (2, 0));
    assert!(report.notes.iter().any(|n| n == "rules version 4: tick drawn 0, landed 2"), "{:?}", report.notes);
    assert!(report.notes.iter().all(|n| !n.starts_with("rules version ") || n.starts_with("rules version 4: ")), "{:?}", report.notes);

    // The TICKs of 9 and 13 January 2028 at 00:00, by their place in the stream.
    let stream = std::fs::read(context.scratch.join("kills/streams/L26/ingress.bin")).unwrap();
    let midnight = |day: u64| {
        let at = (21_184 + day - 1) * 86_400 * 1_000_000_000;
        let ticks: Vec<usize> = (0..stream.len() / 128).filter(|i| stream[i * 128 + 22] == nc_abi::status::TICK && stream[i * 128 + 8..][..8] == at.to_le_bytes()).collect();
        assert_eq!(ticks.len(), 1, "{day} January");
        ticks[0]
    };
    let list = std::fs::read_to_string(context.scratch.join("kills/L26-aimed/kills.txt")).unwrap();
    let kills: Vec<(&str, &str)> = list.lines().map(|l| (l.split('@').next().unwrap(), l.rsplit(", ").next().unwrap())).collect();
    let (ninth, thirteenth) = (format!("--kill-at tick:9:{}:-", midnight(9)), format!("--kill-at tick:13:{}:-", midnight(13)));
    let want = [("--kill-at commit:5:after:-", "survivor 5"), (&ninth, "survivor 8"), ("--kill-at commit:9:after:-", "survivor 9"), (&thirteenth, "survivor 12")];
    assert_eq!(kills[..4], want);
    assert!(kills.len() == 5 && kills[4].0 == "--kill-at finish", "{list}");
}

// @spec NC-GYM-CARD-PROOF-1227
#[test]
fn the_fixed_plans_and_a_seeded_schedule_over_expiry_pass_alone_with_all_their_kills_landed() {
    for (case, kills) in [("expiry-survivor-0", 2), ("expiry-seed-816", 25)] {
        let context = SuiteContext { scale: Scale::Release, binary: EXE.into(), scratch: scratch(case), case: Some(case.into()) };
        let report = kills::kills(&context).unwrap();
        assert!(report.passed(), "{}", report.render());
        assert_eq!(report.faults.values().map(|f| f.landed).sum::<u64>(), kills, "{case}");
        assert!(report.notes.iter().any(|n| n.starts_with("rules version 4: ")), "{:?}", report.notes);
    }
}

// @spec NC-GYM-CARD-PROOF-621
#[test]
fn a_case_over_each_stream_of_rules_version_2''')
open(P,'w').write(s)
