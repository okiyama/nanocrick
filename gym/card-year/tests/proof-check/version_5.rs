// lane: proof-check
//! `check` and `run --check-invariants` on runs of rules version 5, and on a run that changed from version 4 to version 5.
use super::version_4::{check_and_run, earlier_images, kill_run, outputs, restored_epoch, stream_of, well_formed};
use super::*;
use crate::streams_of_4::{two_months, y1, Case};

fn failed(o: &Output) -> Vec<String> {
    String::from_utf8_lossy(&o.stderr).lines().filter_map(|l| l.strip_prefix("failed: ")).map(str::to_owned).collect()
}

// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-175, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-190, NC-GYM-CARD-PROOF-194, NC-GYM-CARD-PROOF-545, NC-GYM-CARD-PROOF-586
// @spec NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-591, NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-1056, NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-PROOF-1198
// @spec NC-GYM-CARD-PROOF-1200, NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1271, NC-GYM-CARD-PROOF-1272, NC-GYM-CARD-PROOF-1278
#[test]
fn check_and_run_judge_a_run_of_version_5() {
    check_and_run(5);
}
// @spec NC-GYM-CARD-PROOF-196, NC-GYM-CARD-PROOF-190
#[test]
fn a_kill_run_of_version_5_checks_every_epoch() {
    kill_run(5);
}
// @spec NC-GYM-CARD-PROOF-183, NC-GYM-CARD-PROOF-185, NC-GYM-CARD-PROOF-1198, NC-GYM-CARD-PROOF-1201, NC-GYM-CARD-PROOF-189
#[test]
fn check_compares_a_run_of_version_5_with_the_latest_earlier_image_and_with_the_named_one() {
    earlier_images(5);
}
// @spec NC-GYM-CARD-PROOF-191, NC-GYM-CARD-PROOF-192, NC-GYM-CARD-PROOF-193, NC-GYM-CARD-PROOF-1198
#[test]
fn a_run_of_version_5_checks_the_epoch_it_restored() {
    restored_epoch(5);
}
// @spec NC-GYM-CARD-PROOF-184, NC-GYM-CARD-PROOF-1013, NC-GYM-CARD-PROOF-189
#[test]
fn check_judges_the_outputs_that_an_image_of_version_5_counts() {
    outputs(5);
}
// @spec NC-GYM-CARD-PROOF-186, NC-GYM-CARD-PROOF-1201
#[test]
fn a_well_formed_stream_of_version_5_allows_no_flag_no_break_and_no_ignored_tick() {
    well_formed(5);
}

// ---- a run that changed its rules ----------------------------------------------------------------

/// Y1 run to epoch `change` at version 4 and from there to its end at version 5. A first part keeps no images, so
/// those of its last two epochs are copied from the savepoint files.
fn changed_run(name: &str, change: u64) -> PathBuf {
    let d = scratch(name).join("run");
    y1().write(&d);
    ends(&card(&["run", "--dir", s(&d), "--apply-rules", "4", "--stop-at-epoch", &change.to_string()]), 0);
    std::fs::create_dir(d.join("images")).unwrap();
    for pair in ["sp.a", "sp.b"].map(|f| d.join(f)) {
        std::fs::copy(&pair, kept(&d, read(&pair).0.epoch_id)).unwrap();
    }
    let later: Vec<String> = (change + 1..=61).map(|epoch| epoch.to_string()).collect();
    ends(&card(&["run", "--dir", s(&d), "--keep-images", &later.join(",")]), 0);
    d
}
/// Sets one byte of AUTH slot 1 in the kept image of an epoch, and in the savepoint file that holds it if one does.
fn set(d: &Path, epoch: u64, byte: usize, value: u8) {
    let (h, mut slots) = read(&kept(d, epoch));
    slots[64 + byte] = value;
    write(&kept(d, epoch), &h, PROFILE, &slots);
    for pair in ["sp.a", "sp.b"].map(|f| d.join(f)) {
        if read(&pair).0.epoch_id == epoch {
            write(&pair, &h, PROFILE, &slots);
        }
    }
}
fn checked(d: &Path, epoch: u64) -> Output {
    card(&["check", s(d), "--epoch", &epoch.to_string()])
}
fn names_limits(o: &Output) -> bool {
    stdout(o).contains("VL")
}

/// Epoch 38 is the last before the first `LIMIT_SET`. An image is judged by the version of the life that committed it.
// @spec NC-GYM-CARD-PROOF-1277, NC-GYM-CARD-PROOF-1274, NC-GYM-CARD-PROOF-1275, NC-GYM-CARD-RULES-LIMIT-048, NC-GYM-CARD-RULES-LIMIT-049, NC-GYM-CARD-RULES-LIMIT-050
#[test]
fn check_judges_each_image_of_a_changed_run_by_the_version_that_committed_it() {
    let d = changed_run("changed", 38);
    for epoch in [37, 38, 39, 40, 61] {
        let o = checked(&d, epoch);
        ends(&o, 0);
        assert_eq!(names_limits(&o), epoch > 38, "epoch {epoch}: {}", text(&o));
    }
    // `cycle_requests` of an account without a limit: a reserved byte of the one version, VL1 of the other.
    set(&d, 38, 42, 1);
    let o = checked(&d, 38);
    ends(&o, 1);
    assert_eq!(failed(&o), ["V13: epoch 38, slot 1, field reserved: expected 0, found 0x01 at byte 42"]);
    assert!(!names_limits(&o), "{}", text(&o));
    set(&d, 38, 42, 0);
    set(&d, 39, 42, 3);
    let o = checked(&d, 39);
    ends(&o, 1);
    let got = failed(&o);
    assert!(!got.is_empty() && got.iter().all(|l| l.starts_with("VL") && l.contains("epoch 39, slot 1, field cycle_requests")), "{got:?}");
    // The image outside the directory has no life: the manifest's version.
    set(&d, 38, 42, 1);
    let o = check_image(&d, &kept(&d, 38), &[]);
    ends(&o, 1);
    let in_cycle = "epoch 38, slot 1, field cycle_requests: expected";
    assert_eq!(failed(&o), [format!("VL1: {in_cycle} 0, found 1"), format!("VL2: {in_cycle} at most 0, found 1")]);
}

/// Without `--epoch` too: the last state of a first part is one of version 4, though the manifest says 5.
// @spec NC-GYM-CARD-PROOF-1277, NC-GYM-CARD-RULES-LIMIT-050
#[test]
fn check_of_a_first_part_judges_its_last_state_by_the_version_it_applied() {
    let d = scratch("first-part").join("run");
    y1().write(&d);
    ends(&card(&["run", "--dir", s(&d), "--apply-rules", "4", "--stop-at-epoch", "38"]), 0);
    let o = card(&["check", s(&d)]);
    ends(&o, 0);
    assert!(stdout(&o).contains("epoch      38\n") && !names_limits(&o), "{}", text(&o));
}

/// `--epoch` judges an image whatever `epochs.tsv` holds. A file that does not tell who committed it leaves the manifest's
/// version, and the output says so.
// @spec NC-GYM-CARD-PROOF-685, NC-GYM-CARD-PROOF-1012
#[test]
fn check_of_an_epoch_falls_back_to_the_version_of_the_manifest_when_the_record_of_the_lives_cannot_be_read() {
    let d = changed_run("changed-without-record", 38);
    let path = d.join("epochs.tsv");
    let recorded = std::fs::read_to_string(&path).unwrap();
    let line = "version    5, that of the manifest: epochs.tsv does not say which version committed epoch 38\n";
    assert!(!stdout(&checked(&d, 38)).contains("version    "));
    for (what, held) in [
        ("another first line", Some("nonsense\n".to_owned())),
        ("a changed directory", Some(format!("{recorded}changed\n"))),
        // No life is recorded, so none can be named.
        ("the first line alone", Some("format 1\n".to_owned())),
        ("an empty file", Some(String::new())),
        // The life of version 5 restored the epoch, and the life that committed it is not recorded.
        ("a life that did not commit it", Some(recorded.replacen(&recorded[recorded.find("life\t0\t").unwrap()..recorded.find("life\t1\t").unwrap()], "", 1))),
        ("no file", None),
        ("a directory", None),
    ] {
        let _ = std::fs::remove_file(&path);
        match (what, held) {
            (_, Some(held)) => std::fs::write(&path, held).unwrap(),
            ("a directory", _) => std::fs::create_dir(&path).unwrap(),
            _ => {}
        }
        for (byte, exit) in [(0, 0), (1, 1)] {
            set(&d, 38, 42, byte);
            let o = checked(&d, 38);
            ends(&o, exit);
            assert!(stdout(&o).contains(line) && names_limits(&o), "{what}: {}", text(&o));
        }
    }
}

/// `run` says the same of the epoch it restored, whether it goes on to the end or to a barrier. The line is no part of
/// `digest.txt`, which two runs of one stream share.
// @spec NC-GYM-CARD-PROOF-687
#[test]
fn a_run_that_restores_an_epoch_without_its_record_says_by_which_version_it_judged_it() {
    let whole = &["--check-invariants"][..];
    let a_part = &["--check-invariants", "--apply-rules", "4", "--stop-at-epoch", "38"];
    for (n, at, recorded, more, said) in [(0, 38, false, whole, true), (1, 30, false, a_part, true), (2, 38, true, whole, false), (3, 38, false, &[], false)] {
        let line = format!("version    5, that of the manifest: epochs.tsv does not say which version committed epoch {at}\n");
        let d = scratch(&format!("restored-without-record-{n}")).join("run");
        y1().write(&d);
        ends(&card(&["run", "--dir", s(&d), "--apply-rules", "4", "--stop-at-epoch", &at.to_string()]), 0);
        let path = d.join("epochs.tsv");
        if recorded {
            // A kill before the line of the epoch: the life that committed it is known.
            let lines = std::fs::read_to_string(&path).unwrap();
            std::fs::write(&path, lines.split_inclusive('\n').filter(|l| !l.starts_with(&format!("epoch\tclosed\t0\t{at}\t"))).collect::<String>()).unwrap();
        } else {
            std::fs::remove_file(&path).unwrap();
        }
        let o = card(&[&["run", "--dir", s(&d)][..], more].concat());
        assert_eq!(failed(&o), [""; 0], "{}", text(&o));
        assert_eq!(stdout(&o).matches(&line).count(), usize::from(said), "{more:?}: {}", text(&o));
        assert!(!std::fs::read_to_string(d.join("digest.txt")).unwrap_or_default().contains("version  "));
    }
}

/// A kill between the commit of epoch 38 and its line leaves the line to the next life, here the third: the second was
/// killed right after its restore. Neither committed the epoch.
// @spec NC-GYM-CARD-PROOF-1277
#[test]
fn an_epoch_that_a_later_life_recorded_is_judged_by_the_version_of_the_life_before_it() {
    let d = changed_run("changed-recorded-later", 38);
    let path = d.join("epochs.tsv");
    let recorded = std::fs::read_to_string(&path).unwrap();
    let mut lines: Vec<String> = recorded.lines().map(str::to_owned).collect();
    let at = lines.iter().position(|l| l.starts_with("epoch\tclosed\t0\t38\t")).unwrap();
    let life = lines[at + 1].clone();
    assert!(life.starts_with("life\t1\t38\t") && lines.iter().any(|l| l == "applied\t0\t4"), "{recorded}");
    // The life of the change comes third, and writes the line.
    let restored = lines.remove(at).replacen("closed\t0", "restored\t2", 1);
    for line in &mut lines[at..] {
        *line = line.replacen("closed\t1\t", "closed\t2\t", 1);
    }
    lines.insert(at + 1, life.replacen("life\t1", "life\t2", 1));
    lines.insert(at + 2, restored);
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    for (epoch, limits) in [(38, false), (39, true)] {
        let o = checked(&d, epoch);
        ends(&o, 0);
        assert_eq!(names_limits(&o), limits, "epoch {epoch}: {}", text(&o));
    }
}

/// A kill between the commit of epoch 38 and its line: the life that applies version 5 restores the image, judges it since it
/// has no line, and judges it as one of version 4.
// @spec NC-GYM-CARD-PROOF-1277, NC-GYM-CARD-PROOF-191, NC-GYM-CARD-PROOF-193, NC-GYM-CARD-PROOF-1275
#[test]
fn a_run_that_changes_the_rules_judges_the_epoch_it_restored_by_the_version_before() {
    for broken in [false, true] {
        let d = scratch(&format!("changed-restored-{broken}")).join("run");
        y1().write(&d);
        ends(&card(&["run", "--dir", s(&d), "--apply-rules", "4", "--stop-at-epoch", "38"]), 0);
        let path = d.join("epochs.tsv");
        let recorded = std::fs::read_to_string(&path).unwrap();
        let kept: String = recorded.split_inclusive('\n').filter(|l| !l.starts_with("epoch\tclosed\t0\t38\t")).collect();
        assert!(kept.len() < recorded.len());
        std::fs::write(&path, kept).unwrap();
        if broken {
            let newest = newest(&d);
            let (h, mut slots) = read(&newest);
            assert_eq!(h.epoch_id, 38);
            slots[64 + 42] = 1;
            write(&newest, &h, PROFILE, &slots);
        }
        let o = card(&["run", "--dir", s(&d), "--check-invariants"]);
        let got = failed(&o);
        if broken {
            ends(&o, 1);
            let restored: Vec<&String> = got.iter().filter(|l| l.contains(": epoch 38,")).collect();
            assert_eq!(restored, ["V13: epoch 38, slot 1, field reserved: expected 0, found 0x01 at byte 42"], "{}", text(&o));
        } else {
            assert_eq!(got, [""; 0], "{}", text(&o));
            assert!(checked_line(&o).contains("24 of 61 epochs"), "{}", text(&o));
        }
    }
}

/// The bytes of a limit in an AUTH slot, whose first one starts at byte 40: below version 5 `compare` gives none of their names.
// @spec NC-GYM-CARD-PROOF-1276
#[test]
fn compare_names_the_bytes_40_to_47_of_auth_as_reserved_below_version_5() {
    let named = ["request_limit", "request_limit", "cycle_requests", "cycle_requests", "limit_next", "limit_next", "reserved", "reserved"];
    for version in 1..=5 {
        let d = scratch(&format!("auth-bytes-at-{version}")).join("run");
        Case { payments: vec![], ..two_months() }.at_version(version).write(&d);
        ends(&card(&["run", "--dir", s(&d)]), 0);
        let newest = newest(&d);
        let (h, slots) = read(&newest);
        for (byte, name) in (40..48).zip(named) {
            let mut changed = slots.clone();
            changed[64 + byte] = 1;
            write(&newest, &h, PROFILE, &changed);
            let o = card(&["compare", s(&d)]);
            ends(&o, 1);
            let name = if version == 5 { name } else { "reserved" };
            let out = stdout(&o);
            assert!(out.contains(&format!("field      {name} ")), "version {version}, byte {byte}: {out}");
            let others = named.iter().filter(|n| **n != name && **n != "reserved");
            assert!(others.into_iter().all(|n| !text(&o).contains(n)), "version {version}, byte {byte}: {out}");
        }
    }
}

/// A version no checker knows is refused with the manifest, before an image is read, and nothing says that it was judged.
// @spec NC-GYM-CARD-PROOF-545
#[test]
fn check_and_run_refuse_a_version_above_the_last_and_judge_nothing() {
    let (d, _) = stream_of(5, "above");
    let path = d.join("ingress.manifest");
    let manifest = std::fs::read_to_string(&path).unwrap();
    let body = manifest[..manifest.find("identity = ").unwrap()].replace("\nrules_version = 5\n", "\nrules_version = 6\n");
    let identity: String = nc_gym_card::proof::digest::sha256(body.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    std::fs::write(&path, format!("{body}identity = {identity}\n")).unwrap();
    for line in [vec!["check", s(&d)], vec!["run", "--dir", s(&d), "--check-invariants"]] {
        let o = card(&line);
        ends(&o, 65);
        assert!(text(&o).contains("rules_version is 6,"), "{}", text(&o));
        assert!(!["evaluated", "checked", "skipped"].iter().any(|w| stdout(&o).contains(w)), "{}", text(&o));
    }
}

// ---- a well-formed stream and the suite `invariants` ----

/// One request less counted in the last image of a run directory whose stream is well-formed: the records say otherwise, and
/// so does the image before it, when the account's cycle has not closed between the two.
// @spec NC-GYM-CARD-PROOF-1271, NC-GYM-CARD-PROOF-1272
#[test]
fn a_wrong_count_in_a_run_over_a_well_formed_stream_breaks_vl4_and_vl5() {
    let (d, last) = super::version_4::run_of(5, "wrong-count");
    let accounts = 4;
    let count = |slots: &[u8], slot: usize| u16::from_le_bytes(slots[slot * 64 + 42..][..2].try_into().unwrap());
    // Two barriers between which an account with a count stays in its cycle and makes no further request.
    let (epoch, slot, right) = (2..=last)
        .flat_map(|epoch| (1..=accounts).map(move |slot| (epoch, slot)))
        .find_map(|(epoch, slot)| {
            let [before, now] = [epoch - 1, epoch].map(|epoch| count(&read(&kept(&d, epoch)).1, slot));
            (before == now && now > 0).then_some((epoch, slot, now))
        })
        .expect("a count that stays");
    let (h, mut slots) = read(&kept(&d, epoch));
    slots[slot * 64 + 42..][..2].copy_from_slice(&(right - 1).to_le_bytes());
    for path in ["sp.a", "sp.b"].map(|f| d.join(f)).into_iter().filter(|p| read(p).0.epoch_id == epoch).chain([kept(&d, epoch)]) {
        write(&path, &h, PROFILE, &slots);
    }
    let o = checked(&d, epoch);
    ends(&o, 1);
    let line = |name: &str, expected: String| format!("{name}: epoch {epoch}, slot {slot}, field cycle_requests: expected {expected}, found {}", right - 1);
    assert_eq!(failed(&o), [line("VL4", format!("at least {right}")), line("VL5", right.to_string())]);
}

/// The suite's run of one case, with this program in the place of `card-year`.
fn suite_over(id: &str, scale: Scale, binary: PathBuf, name: &str) -> nc_gym_card::proof::SuiteReport {
    invariants(&SuiteContext { scale, binary, scratch: scratch(name), case: Some(id.to_owned()) }).unwrap()
}

// @spec NC-GYM-CARD-PROOF-1266, NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1271, NC-GYM-CARD-PROOF-1272
#[test]
fn the_suite_invariants_evaluates_every_invariant_at_every_barrier_of_the_fixtures_of_version_5() {
    for (id, scale, barriers) in [("limits", Scale::Fast, 367), ("hostile-limits", Scale::Fast, 365), ("hostile-limits-limit_repeated", Scale::Release, 367)] {
        let report = suite_over(id, scale, EXE.into(), &format!("suite-{id}"));
        assert!(report.passed(), "{}", report.render());
        let count = |name: &str| report.assertions.get(&format!("{id}: {name}")).map_or(0, |a| a.evaluated);
        let everywhere = (1..=13).chain([17, 19, 20, 22]).chain(24..=28).map(|n| format!("V{n}"));
        for name in everywhere.chain(["VL1", "VL2", "VL3", "VL5", "INV-029", "image judged"].map(str::to_owned)) {
            assert_eq!(count(&name), barriers, "{id}: {name}");
        }
        for name in ["V18", "V23", "V29", "V30", "VL4"] {
            assert_eq!(count(name), barriers - 1, "{id}: {name}");
        }
        assert!(["V14", "V15", "V16", "V21"].iter().all(|name| count(name) > 300), "{}", report.render());
    }
}

/// Between the run and the judgement of the suite one image of `limits` gets a count that is one too high.
// @spec NC-GYM-CARD-PROOF-1266
#[test]
fn a_wrong_count_in_one_image_of_limits_fails_the_suite_invariants() {
    use std::os::unix::fs::PermissionsExt;
    let (d, epochs) = super::late_fees::whole_run("limits", "suite-one-count");
    let epoch = epochs[epochs.len() / 2];
    let (h, mut slots) = read(&kept(&d, epoch));
    let count = u16::from_le_bytes(slots[64 + 42..][..2].try_into().unwrap());
    slots[64 + 42..][..2].copy_from_slice(&(count + 1).to_le_bytes());
    let changed = d.with_file_name("changed.img");
    write(&changed, &h, PROFILE, &slots);
    // The suite calls `run --fixture limits --dir DIR --keep-images all`.
    let script = d.with_file_name("card-year.sh");
    std::fs::write(&script, format!("#!/bin/bash\n'{EXE}' \"$@\" || exit\ncp '{}' \"$5/images/epoch-{epoch}.img\"\n", changed.display())).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let report = suite_over("limits", Scale::Fast, script, "suite-with-one-count");
    assert!(!report.passed() && report.cases_failed == 1, "{}", report.render());
    assert_eq!(report.assertions["limits: VL5"].failed, 1, "{}", report.render());
    let at = format!("VL5: epoch {epoch}, slot 1, field cycle_requests: expected {count}, found {}", count + 1);
    assert!(report.failures.iter().any(|f| f.contains(&at)), "{:?}", report.failures);
}
