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

/// `--epoch` judges an image whatever `epochs.tsv` holds. A file that does not tell who committed it leaves the manifest's
/// version, and the output says so.
// @spec NC-GYM-CARD-PROOF-685, NC-GYM-CARD-PROOF-1012
#[test]
fn check_of_an_epoch_falls_back_to_the_version_of_the_manifest_when_the_record_of_the_lives_cannot_be_read() {
    let d = changed_run("changed-without-record", 38);
    let path = d.join("epochs.tsv");
    let recorded = std::fs::read_to_string(&path).unwrap();
    let line = "version    5, that of the manifest: epochs.tsv does not say which version committed the epoch\n";
    assert!(!stdout(&checked(&d, 38)).contains("version    "));
    for (what, held) in [("another first line", "nonsense\n".to_owned()), ("a changed directory", format!("{recorded}changed\n")), ("a directory", String::new())] {
        std::fs::remove_file(&path).unwrap();
        match what {
            "a directory" => std::fs::create_dir(&path).unwrap(),
            _ => std::fs::write(&path, held).unwrap(),
        }
        for (byte, exit) in [(0, 0), (1, 1)] {
            set(&d, 38, 42, byte);
            let o = checked(&d, 38);
            ends(&o, exit);
            assert!(stdout(&o).contains(line) && names_limits(&o), "{what}: {}", text(&o));
        }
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
