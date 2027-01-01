// lane: proof-kill
//! Kill runs of the card year itself, through the `card-year` binary and `start` (`proof-design.md` §5).
//! The checks alone, and kill runs of a toy pipeline, are in `src/proof/{probe,life,parent,suite,kills}/tests.rs`.

use nanocrick::savepoint::{image, validate_bytes, CommitHeader};
use nanocrick::StateTable;
use nc_gym_card::proof::scale::FLOORS;
use nc_gym_card::proof::{kills, Scale, Suite, SuiteContext};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const EXE: &str = env!("CARGO_BIN_EXE_card-year");

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-kill-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn card_year(dir: &Path, args: &[&str]) -> Output {
    Command::new(EXE).args(args).current_dir(dir).output().unwrap()
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// A directory with the stream of a fixture in `d/`.
fn stream(name: &str, fixture: &str) -> PathBuf {
    let at = scratch(name);
    let o = card_year(&at, &["generate", "--fixture", fixture, "--dir", "d"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    at
}

fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

// @spec NC-GYM-CARD-PROOF-102, NC-GYM-CARD-PROOF-105, NC-GYM-CARD-PROOF-108, NC-GYM-CARD-PROOF-110, NC-GYM-CARD-PROOF-111, NC-GYM-CARD-PROOF-112, NC-GYM-CARD-PROOF-113, NC-GYM-CARD-PROOF-448, NC-GYM-CARD-PROOF-450, NC-GYM-CARD-PROOF-451, NC-GYM-CARD-PROOF-094
#[test]
fn a_seeded_kill_run_without_a_count_kills_25_times_and_ends_with_the_digest_of_a_plain_run() {
    for fixture in ["short", "hostile-short"] {
        let at = stream(&format!("seeded-{fixture}"), fixture);
        let before = listing(&at.join("d"));
        let o = card_year(&at, &["run", "--dir", "d", "--kill-seed", "7"]);
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        let out = stdout(&o);
        let kills: Vec<&str> = out.lines().filter(|l| l.starts_with("--kill-at ")).collect();
        assert_eq!(kills.len(), 26, "25 kills and the finishing life:\n{out}");
        assert!(kills[..25].iter().all(|l| !l.starts_with("--kill-at finish")) && kills[25].starts_with("--kill-at finish"));
        assert!(out.lines().take(26).eq(kills.iter().copied()), "the kill list comes first");
        let after: Vec<String> = listing(&at.join("d")).into_iter().filter(|f| !before.contains(f)).collect();
        assert!(after.iter().all(|f| f == "command.lock" || f == "kill-7-25"), "{after:?}");
        let mut want: Vec<String> = (0..25).map(|j| format!("life-{j}.tsv")).chain(["digest.txt".into(), "kills.txt".into()]).collect();
        want.sort();
        assert_eq!(listing(&at.join("d/kill-7-25")), want);
        assert_eq!(std::fs::read_to_string(at.join("d/kill-7-25/digest.txt")).unwrap(), out);
        let plain = card_year(&at, &["run", "--dir", "d"]);
        assert_eq!(plain.status.code(), Some(0), "{}", text(&plain));
        assert_eq!(stdout(&plain).lines().last(), out.lines().last(), "{fixture}");
    }
}

// @spec NC-GYM-CARD-PROOF-125, NC-GYM-CARD-PROOF-129, NC-GYM-CARD-PROOF-114, NC-GYM-CARD-PROOF-107, NC-GYM-CARD-PROOF-449, NC-GYM-CARD-PROOF-452, NC-GYM-CARD-PROOF-106
#[test]
fn a_plan_that_cannot_land_exits_1_and_keeps_two_run_directories_over_one_ingress() {
    let at = stream("not-landed", "short");
    // Epoch 9999 is in no stream of eight days.
    let never = "commit:9999:0:-@3/b64/r4/v0+0,0,0x0000000000000000";
    let next = "source:1:0:-@3/b64/r4/v0+0,0,0x0000000000000000";
    for _ in 0..2 {
        let o = card_year(&at, &["run", "--dir", "d", "--kill-at", never, "--kill-at", next]);
        assert_eq!(o.status.code(), Some(1), "{}", text(&o));
        let made: Vec<String> = listing(&at.join("d")).into_iter().filter(|f| f.starts_with("kill-at-")).collect();
        assert_eq!(made.len(), 1, "the second run took the place of the first: {made:?}");
        let dir = at.join("d").join(&made[0]);
        assert!(!dir.join("life-7.tsv").exists(), "the directory was made again");
        assert!(!dir.join("life-1.tsv").exists(), "no life after the kill that did not land");
        let ino = |p: PathBuf| std::fs::metadata(p).unwrap().ino();
        for run in ["reference", "killed"] {
            assert_eq!(ino(dir.join(run).join("ingress.bin")), ino(at.join("d/ingress.bin")));
            assert_ne!(ino(dir.join(run).join("ingress.manifest")), ino(at.join("d/ingress.manifest")));
        }
        std::fs::write(dir.join("life-7.tsv"), "").unwrap();
    }
}

// @spec NC-GYM-CARD-PROOF-103, NC-GYM-CARD-PROOF-447
#[test]
fn no_kills_or_a_topology_flag_with_a_kill_flag_is_a_usage_error() {
    let at = scratch("usage");
    let plan = "source:1:0:-@3/b64/r4/v0+0,0,0x0000000000000000";
    for args in [
        &["--kill-seed", "1", "--kills", "0"][..],
        &["--kill-seed", "1", "--partition", "3"],
        &["--kill-seed", "1", "--batch", "7"],
        &["--kill-seed", "1", "--ring", "2"],
        &["--kill-seed", "1", "--verify-ownership"],
        &["--kill-at", plan, "--batch", "7"],
    ] {
        let o = card_year(&at, &[&["run", "--dir", "d"], args].concat());
        assert_eq!(o.status.code(), Some(64), "{args:?}: {}", text(&o));
        assert!(!at.join("d").exists());
    }
}

// @spec NC-GYM-CARD-PROOF-543, NC-GYM-CARD-PROOF-544
#[test]
fn a_life_that_stops_at_an_epoch_leaves_a_directory_that_a_plain_run_finishes() {
    // No expected value fits a run that ends early, least of all over a mutated stream; exit 0 shows that none was given.
    for fixture in ["short", "hostile-short"] {
        let at = stream(&format!("stop-{fixture}"), fixture);
        let whole = card_year(&stream(&format!("stop-whole-{fixture}"), fixture), &["run", "--dir", "d"]);
        let o = card_year(&at, &["life", "d", "--plan", "finish@3/b64/r4/v0+0,0,0x0000000000000000", "--stop-at-epoch", "2"]);
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        let lines = std::fs::read_to_string(at.join("d/epochs.tsv")).unwrap();
        // The id of a barrier that a mutation made the host reject is not committed; the run stops at the next one.
        let ids: Vec<u64> = lines.lines().filter_map(|l| l.strip_prefix("epoch\tclosed\t0\t")?.split('\t').next()?.parse().ok()).collect();
        assert!(ids.len() < 8 && ids.last().is_some_and(|&id| id >= 2), "{lines}");
        assert!(ids[..ids.len() - 1].iter().all(|&id| id < 2), "{lines}");
        let rest = card_year(&at, &["run", "--dir", "d"]);
        assert_eq!(rest.status.code(), Some(0), "{}", text(&rest));
        assert_eq!(stdout(&rest).lines().last(), stdout(&whole).lines().last());
    }
}

// @spec NC-GYM-CARD-PROOF-145, NC-GYM-CARD-PROOF-146, NC-GYM-CARD-PROOF-147, NC-GYM-CARD-PROOF-148, NC-GYM-CARD-PROOF-149, NC-GYM-CARD-PROOF-150, NC-GYM-CARD-PROOF-459, NC-GYM-CARD-PROOF-460, NC-GYM-CARD-PROOF-620, NC-GYM-CARD-RULES-INV-028
#[test]
fn the_suite_kills_passes_at_scale_fast_with_every_class_commit_kind_and_survivor_0_reached() {
    let context = SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch("suite"), case: None };
    let report = kills::kills(&context).unwrap();
    println!("{}", report.render());
    assert!(report.passed(), "{}", report.render());
    // Three schedules over each of two streams of rules version 1, one over `hostile-payments`, and the fixed plans; over P2, F0, L26 and Y1 two runs of explicit plans each.
    assert_eq!(report.cases_passed, 2 * (3 + 1) + (1 + 1) + 2 + 2 + 2 + 2);
    let landed: u64 = report.faults.values().map(|f| f.landed).sum();
    assert_eq!(landed, 2 * (3 * 25 + 2) + (25 + 2) + (2 + 1) + 3 * (2 + 4));
    // The floors are half of what the suite evaluates, and follow it when cases are added.
    for floor in FLOORS.iter().filter(|f| f.suite == Suite::Kills) {
        let (half, set) = (report.assertions[floor.assertion].evaluated / 2, floor.floors[0]);
        assert!(set.abs_diff(half) <= 2, "{}: floor {set}, half of the evaluated {half}", floor.assertion);
    }
}

// @spec NC-GYM-CARD-PROOF-725
#[test]
fn a_run_killed_right_after_the_commit_of_an_uncredited_payment_resumes_from_that_image_and_equals_the_oracle() {
    let context = SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch("uncredited"), case: Some("P2-uncredited".into()) };
    let report = kills::kills(&context).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!((report.faults["commit"].landed, report.lives_fresh, report.lives_resumed), (1, 1, 1));
    let compared = &report.assertions["killed run equals the oracle"];
    assert_eq!((compared.evaluated, compared.failed), (1, 0));
    let landed = &report.assertions["the aimed kill landed before the next record"];
    assert_eq!((landed.evaluated, landed.failed), (1, 0));
}

// @spec NC-GYM-CARD-PROOF-1086, NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1088, NC-GYM-CARD-PROOF-1095, NC-GYM-CARD-PROOF-1099
#[test]
fn a_run_killed_on_both_sides_of_two_late_fees_charges_each_once_and_equals_the_oracle() {
    let context = SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch("f0-aimed"), case: Some("F0-aimed".into()) };
    let report = kills::kills(&context).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!((report.faults["commit"].landed, report.faults["tick"].landed), (2, 2));
    assert_eq!((report.lives_fresh, report.lives_resumed), (1, 4));
    let counts = |name: &str| (report.assertions[name].evaluated, report.assertions[name].failed);
    assert_eq!(counts("killed run equals the oracle"), (1, 0));
    assert_eq!(counts("the killed run ends with the last fee and the balance of F0"), (1, 0));
    assert_eq!(counts("the aimed kill landed before the next record"), (2, 0));
    assert!(report.notes.iter().any(|n| n == "rules version 3: tick drawn 0, landed 2"), "{:?}", report.notes);
    assert!(report.notes.iter().all(|n| !n.starts_with("rules version 2: ")), "{:?}", report.notes);
}

/// Each kill is where the design puts it, by the kill list, and each next life starts at the survivor named there.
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

/// Each kill is where the design puts it, by the kill list, and each next life starts at the survivor named there.
// @spec NC-GYM-CARD-PROOF-1291, NC-GYM-CARD-PROOF-1292, NC-GYM-CARD-PROOF-1293
#[test]
fn a_run_killed_around_a_count_and_its_reset_refuses_and_approves_as_without_a_kill_and_equals_the_oracle() {
    let context = SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch("y1-aimed"), case: Some("Y1-aimed".into()) };
    let report = kills::kills(&context).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!((report.faults["commit"].landed, report.faults["tick"].landed), (2, 2));
    assert_eq!((report.lives_fresh, report.lives_resumed), (1, 4));
    let counts = |name: &str| (report.assertions[name].evaluated, report.assertions[name].failed);
    assert_eq!(counts("killed run equals the oracle"), (1, 0));
    assert_eq!(counts("the killed run ends with the limit, the count and the next number of Y1"), (1, 0));
    assert_eq!(counts("the aimed kill landed before the next record"), (2, 0));
    assert!(report.notes.iter().any(|n| n == "rules version 5: tick drawn 0, landed 2"), "{:?}", report.notes);
    assert!(report.notes.iter().all(|n| !n.starts_with("rules version ") || n.starts_with("rules version 5: ")), "{:?}", report.notes);

    // The TICKs of 8 February 2028 at 11:00 and of 11 February at 00:00, by their place in the stream.
    let stream = std::fs::read(context.scratch.join("kills/streams/Y1/ingress.bin")).unwrap();
    let tick = |day: u64, hour: u64| {
        let at = ((21_184 + 31 + day - 1) * 24 + hour) * 3_600 * 1_000_000_000;
        let ticks: Vec<usize> = (0..stream.len() / 128).filter(|i| stream[i * 128 + 22] == nc_abi::status::TICK && stream[i * 128 + 8..][..8] == at.to_le_bytes()).collect();
        assert_eq!(ticks.len(), 1, "{day} February, {hour}:00");
        ticks[0]
    };
    let list = std::fs::read_to_string(context.scratch.join("kills/Y1-aimed/kills.txt")).unwrap();
    let kills: Vec<(&str, &str)> = list.lines().map(|l| (l.split('@').next().unwrap(), l.rsplit(", ").next().unwrap())).collect();
    let (counted, closed) = (format!("--kill-at tick:40:{}:-", tick(8, 11)), format!("--kill-at tick:42:{}:-", tick(11, 0)));
    let want = [(&*counted, "survivor 39"), ("--kill-at commit:40:after:-", "survivor 40"), (&closed, "survivor 41"), ("--kill-at commit:42:after:-", "survivor 42")];
    assert_eq!(kills[..4], want);
    assert!(kills.len() == 5 && kills[4].0 == "--kill-at finish", "{list}");
}

// @spec NC-GYM-CARD-PROOF-1267
#[test]
fn the_fixed_plans_and_a_seeded_schedule_over_limits_pass_alone_with_all_their_kills_landed() {
    for (case, kills) in [("limits-survivor-0", 2), ("limits-seed-916", 25)] {
        let context = SuiteContext { scale: Scale::Release, binary: EXE.into(), scratch: scratch(case), case: Some(case.into()) };
        let report = kills::kills(&context).unwrap();
        assert!(report.passed(), "{}", report.render());
        assert_eq!(report.faults.values().map(|f| f.landed).sum::<u64>(), kills, "{case}");
        assert!(report.notes.iter().any(|n| n.starts_with("rules version 5: ")), "{:?}", report.notes);
    }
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
fn a_case_over_each_stream_of_rules_version_2_passes_alone_with_all_its_kills_landed() {
    for (stream, first_seed) in [("payments", 516), ("hostile-payments", 616)] {
        for (case, kills) in [(format!("{stream}-survivor-0"), 2), (format!("{stream}-seed-{first_seed}"), 25)] {
            let at = scratch(&format!("version-2-{case}"));
            let context = SuiteContext { scale: Scale::Release, binary: EXE.into(), scratch: at, case: Some(case.clone()) };
            let report = kills::kills(&context).unwrap();
            assert!(report.passed(), "{}", report.render());
            let landed: u64 = report.faults.values().map(|f| f.landed).sum();
            assert_eq!(landed, kills, "{case}");
        }
    }
}

/// The harness alone at rules version 2: no fixture and no suite.
// @spec NC-GYM-CARD-PROOF-094, NC-GYM-CARD-PROOF-108, NC-GYM-CARD-PROOF-110, NC-GYM-CARD-PROOF-111
#[test]
fn a_seeded_kill_run_over_the_set_payments_ends_with_the_digest_of_a_plain_run() {
    let at = scratch("set-payments");
    nc_gym_card::world::generate(&nc_gym_card::world::WorldParams::payments(), &at.join("d")).unwrap();
    let killed = card_year(&at, &["run", "--dir", "d", "--kill-seed", "7"]);
    assert_eq!(killed.status.code(), Some(0), "{}", text(&killed));
    let out = stdout(&killed);
    assert_eq!(out.lines().filter(|l| l.starts_with("--kill-at ")).count(), 26, "{out}");
    let plain = card_year(&at, &["run", "--dir", "d"]);
    assert_eq!(plain.status.code(), Some(0), "{}", text(&plain));
    assert_eq!(stdout(&plain).lines().last(), out.lines().last());
}

// ---------------------------------------------------------------- the invariants of a run

/// The line of a run's text with this label, without it.
fn line<'a>(out: &'a str, label: &str) -> Option<&'a str> {
    out.lines().find_map(|l| l.strip_prefix(label).filter(|rest| rest.starts_with(' '))).map(str::trim)
}

/// Barriers of the stream of a finished run directory, clean and not, as `card-year check` counts them.
fn clean_barriers(at: &Path) -> (u64, u64) {
    let o = card_year(at, &["check", "d"]);
    let out = stdout(&o);
    let n: Vec<u64> = line(&out, "barriers").unwrap_or_else(|| panic!("{}", text(&o))).split(' ').filter_map(|w| w.parse().ok()).collect();
    (n[0], n[1])
}

// @spec NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-558, NC-GYM-CARD-PROOF-702, NC-GYM-CARD-PROOF-194, NC-GYM-CARD-PROOF-196, NC-GYM-CARD-PROOF-554
#[test]
fn a_checked_run_names_every_invariant_it_evaluated_at_fewer_epochs_than_it_checked_and_a_kill_run_over_all_its_lives() {
    let at = stream("skipped", "hostile-short");
    let o = card_year(&at, &["run", "--dir", "d", "--check-invariants"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let out = stdout(&o);
    let (clean, unclean) = clean_barriers(&at);
    let epochs = clean + unclean;
    assert_eq!(line(&out, "checked"), Some(&*format!("{epochs} of {epochs} epochs")));
    // V14 to V16 need a clean barrier, V18 an earlier image, the last three a well-formed stream.
    let mut want = Vec::new();
    if unclean > 0 {
        want.extend(["V14", "V15", "V16"].map(|v| format!("{v} (evaluated at {clean})")));
    }
    want.push(format!("V18 (evaluated at {})", epochs - 1));
    want.extend(["approval_flags", "recon_breaks", "ticks_ignored"].map(|i| format!("{i} (evaluated at 0)")));
    let skipped = line(&out, "skipped");
    assert_eq!(skipped, Some(&*want.join(", ")));
    let labels: Vec<&str> = out.lines().filter_map(|l| l.split(' ').next()).collect();
    assert_eq!(labels[labels.len() - 3..], ["checked", "skipped", "digest"]);

    let killed = card_year(&at, &["run", "--dir", "d", "--check-invariants", "--kill-seed", "3", "--kills", "8"]);
    assert_eq!(killed.status.code(), Some(0), "{}", text(&killed));
    assert_eq!(line(&stdout(&killed), "checked"), line(&out, "checked"));
    assert_eq!(line(&stdout(&killed), "skipped"), skipped, "every life has the image before its first epoch");
    // Nothing was checked, so nothing was checked at fewer epochs than that.
    let again = card_year(&at, &["run", "--dir", "d", "--check-invariants"]);
    assert_eq!((again.status.code(), line(&stdout(&again), "skipped")), (Some(2), None), "{}", text(&again));
    let unasked = card_year(&at, &["run", "--dir", "d"]);
    assert_eq!(line(&stdout(&unasked), "skipped"), None);

    let at = stream("skipped-well-formed", "short");
    let o = card_year(&at, &["run", "--dir", "d", "--check-invariants"]);
    assert_eq!((line(&stdout(&o), "checked"), line(&stdout(&o), "skipped")), (Some("9 of 9 epochs"), Some("V18 (evaluated at 8)")));
}

/// The first slot of a statement of account 0 that `short` never cuts: WORLD, 48 approvals and four statements lie before.
const STATEMENT: usize = 53;

/// Marks that statement as cut in an image and seals the image again. No later image has it, which breaks V18.
fn plant_a_cut_statement(image_file: &Path) {
    let bytes = std::fs::read(image_file).unwrap();
    let h = validate_bytes(&bytes).unwrap();
    let mut slots = bytes[4096..4096 + h.slot_count as usize * 64].to_vec();
    slots[STATEMENT * 64 + 40] = 1;
    slots[STATEMENT * 64..STATEMENT * 64 + 8].copy_from_slice(&777u64.to_le_bytes());
    let table = StateTable::new(h.slot_count);
    table.load(&slots);
    let commit = CommitHeader {
        epoch_id: h.epoch_id,
        ingress_record_offset: h.ingress_record_offset,
        egress_record_offset: h.egress_record_offset,
        dlq_record_offset: h.dlq_record_offset,
        barrier_timestamp_ns: h.barrier_timestamp_ns,
        slab_write_offset: h.slab_write_offset,
    };
    std::fs::write(image_file, image(&table, h.profile_id, &commit)).unwrap();
}

/// The epoch of an image file.
fn epoch_of(image_file: &Path) -> Option<u64> {
    validate_bytes(&std::fs::read(image_file).ok()?).ok().map(|h| h.epoch_id)
}

fn transitions_found(o: &Output) -> Vec<String> {
    text(o).lines().filter(|l| l.contains("V18") && l.contains(&format!("slot {STATEMENT}"))).map(str::to_owned).collect()
}

// @spec NC-GYM-CARD-PROOF-185, NC-GYM-CARD-PROOF-190
#[test]
fn the_first_commit_of_a_life_is_judged_against_the_image_the_life_resumed_from() {
    for planted in [true, false] {
        let at = stream(&format!("resumed-{planted}"), "short");
        let o = card_year(&at, &["life", "d", "--plan", "finish@3/b64/r16/v0+0,0,0x0000000000000000", "--stop-at-epoch", "5"]);
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        let restored = ["sp.a", "sp.b"].map(|f| at.join("d").join(f)).into_iter().find(|p| epoch_of(p) == Some(5)).unwrap();
        if planted {
            plant_a_cut_statement(&restored);
        }
        let o = card_year(&at, &["run", "--dir", "d", "--check-invariants"]);
        // 2: four of nine epochs were checked, and nothing failed.
        assert_eq!(o.status.code(), Some(if planted { 1 } else { 2 }), "{}", text(&o));
        let found = transitions_found(&o);
        assert_eq!(found.is_empty(), !planted, "{}", text(&o));
        assert!(found.iter().all(|l| l.contains("epoch 6")), "{found:?}");
        assert_eq!(line(&stdout(&o), "skipped"), None, "V18 was evaluated at all four:\n{}", text(&o));
    }
}

// @spec NC-GYM-CARD-PROOF-185, NC-GYM-CARD-PROOF-191
#[test]
fn an_epoch_checked_at_a_restore_is_judged_against_the_latest_earlier_image_kept_when_the_other_savepoint_file_is_gone() {
    let from = stream("kept", "short");
    let o = card_year(&from, &["run", "--dir", "d", "--keep-images", "all"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let from = from.join("d");
    // As a kill leaves the directory between installing epoch 5 and writing its line, with one image file.
    for (name, images, planted) in [("latest", vec![2, 3], 3), ("not-the-latest", vec![2, 3], 2), ("none", vec![], 0)] {
        let at = scratch(&format!("kept-{name}"));
        let d = at.join("d");
        std::fs::create_dir_all(d.join("images")).unwrap();
        for file in ["ingress.bin", "ingress.manifest", "egress.bin", "dlq.bin"] {
            std::fs::copy(from.join(file), d.join(file)).unwrap();
        }
        let kept = |dir: &Path, epoch: u64| dir.join(format!("images/epoch-{epoch}.img"));
        std::fs::copy(kept(&from, 5), d.join("sp.a")).unwrap();
        for epoch in images {
            std::fs::copy(kept(&from, epoch), kept(&d, epoch)).unwrap();
        }
        if planted > 0 {
            plant_a_cut_statement(&kept(&d, planted));
        }
        let o = card_year(&at, &["run", "--dir", "d", "--check-invariants"]);
        let found = transitions_found(&o);
        assert_eq!(!found.is_empty(), planted == 3, "{name}: {}", text(&o));
        assert!(found.iter().all(|l| l.contains("epoch 5")), "{found:?}");
        let skipped = (planted == 0).then_some("V18 (evaluated at 4)");
        assert_eq!((line(&stdout(&o), "checked"), line(&stdout(&o), "skipped")), (Some("5 of 9 epochs incomplete, exit 2"), skipped), "{name}");
    }
}

// ---------------------------------------------------------------- the reference against the oracle

/// A `card-year` that runs the real one and then, when a life has finished, does `damage` in the life's directory.
/// It dies of the signal its child died of.
fn defective(at: &Path, damage: &str) -> PathBuf {
    let path = at.join("defective");
    let script = format!("#!/bin/sh\n'{EXE}' \"$@\"\ncode=$?\n[ $code -gt 128 ] && kill -$((code - 128)) $$\nif [ $code = 0 ]; then\ncd \"$2\"\n{damage}\nfi\nexit $code\n");
    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

// @spec NC-GYM-CARD-PROOF-700
#[test]
fn a_binary_that_corrupts_the_sinks_of_reference_and_killed_run_alike_fails_the_suite_kills() {
    let run = |name: &str, damage: &str| {
        let at = scratch(name);
        let binary = defective(&at, damage);
        kills::kills(&SuiteContext { scale: Scale::Fast, binary, scratch: at, case: Some("hostile-short-survivor-0".into()) }).unwrap()
    };
    let sound = run("alike-sound", ":");
    assert!(sound.passed(), "{}", sound.render());
    let compared = |r: &nc_gym_card::proof::SuiteReport| (r.assertions["reference equals the oracle"].evaluated, r.assertions["reference equals the oracle"].failed);
    assert_eq!(compared(&sound), (1, 0));
    for (sink, named) in [("egress.bin", "egress"), ("dlq.bin", "dead letter")] {
        // Every byte 1 becomes a 2, in each of the two directories.
        let report = run(&format!("alike-{sink}"), &format!("LC_ALL=C tr '\\001' '\\002' < {sink} > changed && mv changed {sink}"));
        assert_eq!(compared(&report), (1, 1), "{sink}: {}", report.render());
        assert!(!report.passed() && report.failures.iter().any(|f| f.contains("oracle") && f.contains(named)), "{}", report.render());
    }
}

/// A process whose command line holds all of `words`, with its id.
fn process_with(words: &[&str]) -> Option<u32> {
    std::fs::read_dir("/proc").unwrap().filter_map(|e| e.unwrap().file_name().to_str()?.parse::<u32>().ok()).find(|pid| {
        let line = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        let line: Vec<&[u8]> = line.split(|b| *b == 0).collect();
        words.iter().all(|word| line.contains(&word.as_bytes()))
    })
}

/// The letter of a process's state; `None` when it is gone.
fn state(pid: u32) -> Option<char> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(") ")?.1.chars().next()
}

fn signal(pid: u32, name: &str) {
    // A process may be gone by then.
    drop(Command::new("kill").args(["-s", name, &pid.to_string()]).output().unwrap());
}

/// Joins the process group `of`. When the parent of a stopped process dies, the kernel wakes the process and hangs it
/// up, unless its group has a member whose parent is still there; this child is one.
fn companion(of: u32) -> std::process::Child {
    use std::os::unix::process::CommandExt;
    Command::new("sleep").arg("600").process_group(of as i32).spawn().unwrap()
}

/// Starts a kill run in `at` over `d/` and stops a life of it in the subdirectory `whose`. Then the parent is killed.
fn orphan(at: &Path, whose: &str) -> (u32, std::process::Child) {
    let kill_dir = at.join("d/kill-7-25");
    let mut parent = Command::new(EXE).args(["run", "--dir", "d", "--kill-seed", "7"]).current_dir(at).stdout(std::process::Stdio::null()).spawn().unwrap();
    let dir = at.canonicalize().unwrap().join("d/kill-7-25").join(whose);
    let life = loop {
        assert!(parent.try_wait().unwrap().is_none(), "the kill run ended before a life was caught in {}", kill_dir.display());
        let Some(life) = process_with(&["life", dir.to_str().unwrap()]) else { continue };
        signal(life, "STOP");
        // It may have ended in between; a stopped one stays.
        for _ in 0..200 {
            if state(life) != Some('R') && state(life) != Some('S') && state(life) != Some('D') {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if state(life) == Some('T') {
            break life;
        }
    };
    let companion = companion(life);
    parent.kill().unwrap();
    parent.wait().unwrap();
    assert_eq!(state(life), Some('T'), "the life left over is there and stands still");
    (life, companion)
}

// @spec NC-GYM-CARD-PROOF-106, NC-GYM-CARD-PROOF-965, NC-GYM-CARD-PROOF-966, NC-GYM-CARD-PROOF-967, NC-GYM-CARD-PROOF-969
#[test]
fn a_kill_run_whose_parent_was_killed_waits_for_the_life_left_over_and_then_gives_the_right_digest() {
    let at = stream("orphan", "short");
    let digest = |o: &Output| stdout(o).lines().last().map(str::to_owned);
    let plain = card_year(&at, &["run", "--dir", "d"]);
    let again = |wait: &str| Command::new(EXE).args(["run", "--dir", "d", "--kill-seed", "7"]).current_dir(&at).env("CARD_YEAR_WAIT_S", wait).output().unwrap();
    for whose in ["reference", "killed"] {
        let (life, mut companion) = orphan(&at, whose);
        let dir = at.join("d/kill-7-25");
        let before = listing(&dir.join(whose));
        let refused = again("1");
        let after = dir.join(whose).exists().then(|| listing(&dir.join(whose)));
        signal(life, "CONT");
        assert_eq!(refused.status.code(), Some(75), "{}", text(&refused));
        assert!(text(&refused).contains("CARD-E-LOCKED") && text(&refused).contains(&format!("kill-7-25/{whose}")), "{}", text(&refused));
        assert_eq!(after, Some(before), "the refusal left the directory as it was");
        for _ in 0..1000 {
            if matches!(state(life), None | Some('Z')) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(matches!(state(life), None | Some('Z')), "the life went on without its parent");
        companion.kill().unwrap();
        companion.wait().unwrap();
        let repeated = again("60");
        assert_eq!(repeated.status.code(), Some(0), "{}", text(&repeated));
        assert_eq!(digest(&repeated), digest(&plain));
    }
}

// The life is paused, so that it cannot reach its end by itself.
// @spec NC-GYM-CARD-PROOF-967
#[test]
fn a_life_that_was_asked_to_watch_its_input_runs_while_it_is_open_and_dies_by_sigkill_once_it_is_closed() {
    use std::os::unix::process::ExitStatusExt;
    let at = stream("watched", "short");
    let plan = "finish@3/b64/r16/v0+0,0,0x0000000000000000";
    let mut command = Command::new(EXE);
    command.args(["life", "d", "--plan", plan, "--pause-at", "100"]).current_dir(&at).env("CARD_YEAR_PARENT", "stdin");
    let mut life = command.stdin(std::process::Stdio::piped()).spawn().unwrap();
    while !at.join("d/paused").exists() {
        assert_eq!(life.try_wait().unwrap(), None, "the life ended before its pause");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(life.try_wait().unwrap(), None, "it ended although its input is open");
    drop(life.stdin.take());
    let ended = (0..1_000).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_millis(10));
        life.try_wait().unwrap()
    });
    if ended.is_none() {
        life.kill().unwrap();
        life.wait().unwrap();
    }
    assert_eq!(ended.expect("the life went on without its parent").signal(), Some(9));
}

// @spec NC-GYM-CARD-PROOF-968
#[test]
fn a_life_that_nobody_asked_to_watch_its_input_runs_to_its_end_with_the_input_closed() {
    let at = stream("unwatched", "short");
    let o = Command::new(EXE).args(["life", "d", "--plan", "finish@3/b64/r16/v0+0,0,0x0000000000000000"]).current_dir(&at).stdin(std::process::Stdio::null()).output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
}
