// lane: proof-check
//! `check` and `run --check-invariants` on runs of rules version 4 that the generator and the pipeline made, in which holds
//! have ended by time.
use super::late_fees::whole_run;
use super::*;
use nc_gym_card::wire::{legs, state, ApprovalSlot};
use nc_gym_card::world::{LimitParams, Rules};

/// The numbered invariants a line of the output names.
fn numbered(o: &Output, line: &str) -> Vec<u8> {
    names_in(&stdout(o), line).iter().filter_map(|word| word.strip_prefix('V')?.parse().ok()).collect()
}
fn failed(o: &Output) -> Vec<String> {
    String::from_utf8_lossy(&o.stderr).lines().filter_map(|l| l.strip_prefix("failed: ")).map(str::to_owned).collect()
}

/// The set `expiry` with fewer accounts and days, at version 4 or 5. Its term is three days, and at version 5 every account
/// has a limit by the fifth day.
pub fn stream_of(version: u32, name: &str) -> (PathBuf, u64) {
    let d = scratch(&format!("{name}-at-{version}")).join("run");
    let mut world = WorldParams { accounts: 4, end_date: 21_198, ..WorldParams::expiry() };
    world.set_rules_version(version).unwrap();
    if let Rules::V5(.., limits) = &mut world.rules {
        *limits = LimitParams { request_limit_permille: 1_000, request_limit_min: 3, request_limit_max: 6, request_limit_first_day: 1, request_limit_spread_days: 4 };
    }
    let manifest = generate(&world, &d).unwrap();
    assert_eq!(manifest.rules_version(), version);
    (d, manifest.records.checkpoint)
}
/// The same, run to its end with every image kept.
pub fn run_of(version: u32, name: &str) -> (PathBuf, u64) {
    let (d, epochs) = stream_of(version, name);
    ends(&card(&["run", "--dir", s(&d), "--keep-images", "all"]), 0);
    (d, epochs)
}
fn approval(slots: &[u8], id: usize) -> ApprovalSlot<&[u8; 64]> {
    ApprovalSlot(slots[id * 64..][..64].try_into().unwrap())
}
/// The first slot from the first APPROVAL slot on for which this holds.
fn first(d: &Path, slots: &[u8], holds: impl Fn(usize) -> bool) -> usize {
    let manifest = nc_gym_card::world::Manifest::read(&d.join("ingress.manifest")).unwrap();
    let from = nc_gym_card::run::run_constants(&manifest).unwrap().approval(0, 0) as usize;
    (from..slots.len() / 64).find(|&id| holds(id)).expect("an approval of this kind")
}
/// Adds to a field of 4 bytes.
fn add(slots: &mut [u8], at: usize, more: u32) {
    let value = u32::from_le_bytes(slots[at..at + 4].try_into().unwrap()) + more;
    slots[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-175, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-190, NC-GYM-CARD-PROOF-194, NC-GYM-CARD-PROOF-545, NC-GYM-CARD-PROOF-586
// @spec NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-591, NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-1056, NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-PROOF-1198
// @spec NC-GYM-CARD-PROOF-1200, NC-GYM-CARD-PROOF-466
#[test]
fn check_and_run_judge_a_run_of_version_4() {
    check_and_run(4);
}
pub fn check_and_run(version: u32) {
    let (d, epochs) = stream_of(version, "version-4");
    let o = card(&["run", "--dir", s(&d), "--keep-images", "all", "--check-invariants"]);
    ends(&o, 0);
    assert_eq!(checked_line(&o), format!("checked    {epochs} of {epochs} epochs"));
    // Only what compares two images is missing, and only at the first barrier.
    let skipped = stdout(&o).lines().find(|l| l.starts_with("skipped")).map(str::to_owned);
    let limits = |names: &[&str]| names.iter().filter(|_| version == 5).map(|n| n.to_string()).collect::<Vec<_>>();
    let missing = [18, 23, 29, 30].map(|n| format!("V{n}")).into_iter().chain(limits(&["VL4"]));
    let missing = missing.map(|name| format!("{name} (evaluated at {})", epochs - 1)).collect::<Vec<_>>().join(", ");
    assert_eq!(skipped, Some(format!("skipped    {missing}")), "{}", text(&o));
    let (h, slots) = read(&newest(&d));
    first(&d, &slots, |id| approval(&slots, id).state() == state::EXPIRED);

    let o = card(&["check", s(&d)]);
    ends(&o, 0);
    let all = (1..=30).map(|n| format!("V{n}")).chain(limits(&["VL1", "VL2", "VL3", "VL4", "VL5"])).chain(["INV-029", "recon_breaks", "ticks_ignored", "approval_flags"].map(str::to_owned));
    let line = format!("evaluated  {}", all.collect::<Vec<_>>().join(", "));
    assert!(stdout(&o).lines().any(|l| l == line) && !stdout(&o).contains("skipped"), "{}", text(&o));
    let o = card(&["check", s(&d), "--epoch", "1"]);
    ends(&o, 0);
    assert_eq!(numbered(&o, "skipped"), [18, 23, 29, 30], "{}", text(&o));

    // The image alone, and with an earlier one.
    let (image, earlier) = (newest(&d), kept(&d, h.epoch_id - 2));
    for (more, skipped) in [(vec![], vec![14, 15, 16, 17, 18, 21, 22, 23, 29, 30]), (vec!["--previous", s(&earlier)], vec![14, 15, 16, 17, 21, 22])] {
        let o = check_image(&d, &image, &more);
        ends(&o, 0);
        assert_eq!(numbered(&o, "skipped"), skipped, "{}", text(&o));
        assert_eq!(numbered(&o, "evaluated"), (1..=30).filter(|n| !skipped.contains(n)).collect::<Vec<_>>(), "{}", text(&o));
    }
}

/// A run directory whose manifest states a version that no rule is written for. Each command that judges ends at the manifest, so that nothing is
/// judged by the rules of another version: no line `evaluated`, no line `checked`.
// @spec NC-GYM-CARD-PROOF-666
#[test]
fn at_version_6_check_and_run_refuse_the_manifest_and_judge_nothing() {
    let (d, _) = run_of(4, "version-6");
    let manifest = d.join("ingress.manifest");
    let four = std::fs::read_to_string(&manifest).unwrap();
    assert!(four.contains("\nrules_version = 4\n"));
    // The last line holds the SHA-256 of those before it.
    let (body, last) = four.trim_end().rsplit_once('\n').unwrap();
    let body = body.replace("\nrules_version = 4\n", "\nrules_version = 6\n") + "\n";
    let hash: String = nc_gym_card::proof::digest::sha256(body.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    std::fs::write(&manifest, format!("{body}{} = {hash}\n", last.split_once(" = ").unwrap().0)).unwrap();
    let newest = newest(&d);
    let commands = [card(&["check", s(&d)]), check_image(&d, &newest, &[]), card(&["run", "--dir", s(&d), "--check-invariants"]), card(&["compare", s(&d)])];
    for o in commands {
        refuses(&o, 65, "CARD-E-MANIFEST");
        assert!(text(&o).contains("rules_version is 6, this program follows 1 to 5") && stdout(&o).is_empty(), "{}", text(&o));
    }
}

// @spec NC-GYM-CARD-PROOF-196, NC-GYM-CARD-PROOF-190
#[test]
fn a_kill_run_of_version_4_checks_every_epoch() {
    kill_run(4);
}
pub fn kill_run(version: u32) {
    let (d, epochs) = stream_of(version, "version-4-killed");
    let o = card(&["run", "--dir", s(&d), "--check-invariants", "--kill-seed", "1", "--kills", "2"]);
    ends(&o, 0);
    assert_eq!(checked_line(&o), format!("checked    {epochs} of {epochs} epochs"));
}

/// The hold of 26 February in `two_months`, slot 12, is open at the last three barriers. Between two images it has its second
/// moved: V30, whichever of the earlier images shows it.
// @spec NC-GYM-CARD-PROOF-183, NC-GYM-CARD-PROOF-185, NC-GYM-CARD-PROOF-1198, NC-GYM-CARD-PROOF-1201, NC-GYM-CARD-PROOF-189
#[test]
fn check_compares_a_run_of_version_4_with_the_latest_earlier_image_and_with_the_named_one() {
    earlier_images(4);
}
pub fn earlier_images(version: u32) {
    let d = scratch(&format!("previous-at-{version}")).join("run");
    let last = crate::streams_of_4::two_months().at_version(version).write(&d).records.checkpoint;
    ends(&card(&["run", "--dir", s(&d), "--keep-images", "all"]), 0);
    let (_, now) = read(&kept(&d, last));
    let [latest, older] = [last - 1, last - 2].map(|epoch| kept(&d, epoch));
    let [(h1, slots1), (h2, slots2)] = [&latest, &older].map(|path| read(path));
    let id = 12;
    assert!([&now, &slots1, &slots2].iter().all(|slots| approval(slots, id).state() == state::OPEN));
    let second = approval(&now, id).settled_s();
    let [mut moved1, mut moved2] = [slots1.clone(), slots2.clone()];
    add(&mut moved1, id * 64 + 60, 1);
    add(&mut moved2, id * 64 + 60, 2);
    let line = |more: u32| format!("V30: epoch {last}, slot {id}, field settled_s: expected {}, found {second}", second + more);
    for (one, two, without, with) in [
        (&slots1, &slots2, vec![], vec![]),
        // The other savepoint file holds the latest earlier epoch as well.
        (&moved1, &slots2, vec![line(1)], vec![line(1)]),
        (&slots1, &moved2, vec![], vec![line(2)]),
        (&moved1, &moved2, vec![line(1)], vec![line(1), line(2)]),
    ] {
        write(&latest, &h1, PROFILE, one);
        let pair = ["sp.a", "sp.b"].map(|f| d.join(f)).into_iter().find(|p| read(p).0.epoch_id == last - 1).unwrap();
        write(&pair, &h1, PROFILE, one);
        write(&older, &h2, PROFILE, two);
        for (more, mut expected) in [(vec![], without), (vec!["--previous", s(&older)], with)] {
            let o = card(&[&["check", s(&d)], &more[..]].concat());
            ends(&o, i32::from(!expected.is_empty()));
            let mut got = failed(&o);
            (got.sort(), expected.sort());
            assert_eq!(got, expected);
        }
    }
}

/// A directory as a kill leaves it between installing an epoch and writing its line, whose image has the second of an open
/// approval moved. The run judges the restored image, goes on to the end and names the first violating epoch.
// @spec NC-GYM-CARD-PROOF-191, NC-GYM-CARD-PROOF-192, NC-GYM-CARD-PROOF-193, NC-GYM-CARD-PROOF-1198
#[test]
fn a_run_of_version_4_checks_the_epoch_it_restored() {
    restored_epoch(4);
}
pub fn restored_epoch(version: u32) {
    let (from, last) = run_of(version, "version-4-restored");
    let d = from.with_file_name("resumed");
    std::fs::create_dir_all(d.join("images")).unwrap();
    for file in ["ingress.bin", "ingress.manifest", "images/epoch-7.img"] {
        std::fs::copy(from.join(file), d.join(file)).unwrap();
    }
    let ((_, before), (h, mut slots)) = (read(&kept(&from, 7)), read(&kept(&from, 8)));
    let id = first(&from, &slots, |id| [&before[..], &slots].iter().all(|slots| approval(slots, id).state() == state::OPEN));
    let second = approval(&slots, id).settled_s();
    add(&mut slots, id * 64 + 60, 1);
    write(&d.join("sp.a"), &h, PROFILE, &slots);
    for (file, records) in [("egress.bin", h.egress_record_offset), ("dlq.bin", h.dlq_record_offset)] {
        let bytes = std::fs::read(from.join(file)).unwrap();
        std::fs::write(d.join(file), &bytes[..records as usize * 128]).unwrap();
    }
    let o = card(&["run", "--dir", s(&d), "--check-invariants"]);
    ends(&o, 1);
    assert_eq!(failed(&o)[0], format!("V30: epoch 8, slot {id}, field settled_s: expected {second}, found {}", second + 1), "{}", text(&o));
    assert!(checked_line(&o).contains(&format!("{} of {last} epochs", last - 7)), "{}", text(&o));
    assert_eq!(read(&newest(&d)).0.epoch_id, last);
}

/// The stream is hostile, so that there are dead letters to count.
// @spec NC-GYM-CARD-PROOF-184, NC-GYM-CARD-PROOF-1013, NC-GYM-CARD-PROOF-189
#[test]
fn check_judges_the_outputs_that_an_image_of_version_4_counts() {
    outputs(4);
}
pub fn outputs(version: u32) {
    let (from, _) = stream_of(version, "version-4-outputs");
    let d = from.with_file_name("hostile");
    ends(&card(&["mutate", "--from", s(&from), "--dir", s(&d), "--mutation", "corrupt_record:2", "--mutation-seed", "0000000000000001"]), 0);
    ends(&card(&["run", "--dir", s(&d)]), 0);
    ends(&card(&["check", s(&d)]), 0);
    let h = read(&newest(&d)).0;
    assert!(h.dlq_record_offset >= 2, "{}", h.dlq_record_offset);
    for (file, records) in [("egress.bin", h.egress_record_offset), ("dlq.bin", h.dlq_record_offset)] {
        let whole = std::fs::read(d.join(file)).unwrap();
        std::fs::write(d.join(file), &whole[..whole.len() - 128]).unwrap();
        let o = card(&["check", s(&d)]);
        ends(&o, 1);
        let got = failed(&o);
        assert!(got.contains(&format!("records of {file}: required {records} records, which the image counts, found {}", records - 1)), "{got:?}");
        // The records there are were judged: the one approval without its record is named.
        assert_eq!(got.iter().any(|l| l.starts_with("V17: ") && l.contains("field approval_slot: expected 1 egress records, found 0")), file == "egress.bin", "{got:?}");
        assert!(numbered(&o, "evaluated").contains(&17), "{}", text(&o));
        std::fs::write(d.join(file), &whole).unwrap();
    }
    let mut twice = std::fs::read(d.join("egress.bin")).unwrap();
    twice.copy_within(..128, 128);
    std::fs::write(d.join("egress.bin"), twice).unwrap();
    let o = card(&["check", s(&d)]);
    ends(&o, 1);
    let got = failed(&o);
    assert!(got.len() == 2 && got.iter().all(|l| l.starts_with("V17: ")), "{got:?}");
}

/// The three counts that are 0 in a well-formed stream, in an image of one.
// @spec NC-GYM-CARD-PROOF-186, NC-GYM-CARD-PROOF-1201
#[test]
fn a_well_formed_stream_of_version_4_allows_no_flag_no_break_and_no_ignored_tick() {
    well_formed(4);
}
pub fn well_formed(version: u32) {
    let (d, last) = run_of(version, "version-4-well-formed");
    let (h, slots) = read(&kept(&d, last));
    let cleared = first(&d, &slots, |id| approval(&slots, id).state() == state::CLEARED && approval(&slots, id).legs() & legs::CLEARING != 0);
    let expired = first(&d, &slots, |id| approval(&slots, id).state() == state::EXPIRED);
    let found = |at: usize, name: &str, slot: usize, field: &str, value: u8, more: &[String]| {
        let mut changed = slots.clone();
        changed[at] = value;
        let path = d.with_file_name("changed.img");
        write(&path, &h, PROFILE, &changed);
        let o = check_image(&d, &path, &[]);
        ends(&o, 1);
        let line = format!("{name}: epoch {last}, slot {slot}, field {field}: expected 0, found {value}");
        let mut got = failed(&o);
        let mut expected = [&[line], more].concat();
        (got.sort(), expected.sort());
        assert_eq!(got, expected);
    };
    found(24, "ticks_ignored", 0, "ticks_ignored", 1, &[]);
    found(28, "recon_breaks", 0, "recon_breaks", 1, &[]);
    let v11 = approval(&slots, cleared).posted();
    found(cleared * 64 + 50, "approval_flags", cleared, "flags", 2, &[format!("V11: epoch {last}, slot {cleared}, field posted: expected more than {v11}, found {v11}")]);
    found(expired * 64 + 50, "approval_flags", expired, "flags", 4, &[format!("V27: epoch {last}, slot {expired}, field flags: expected AFTER_END clear, found 4")]);
}

// ---- the suite `invariants` over the fixtures of version 4 ----

/// The suite's run of one case, with this program in the place of `card-year`.
fn suite_over(id: &str, scale: Scale, binary: PathBuf, name: &str) -> nc_gym_card::proof::SuiteReport {
    invariants(&SuiteContext { scale, binary, scratch: scratch(name), case: Some(id.to_owned()) }).unwrap()
}

// @spec NC-GYM-CARD-PROOF-1203, NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-PROOF-1198, NC-GYM-CARD-PROOF-676
#[test]
fn the_suite_invariants_evaluates_v1_to_v30_at_every_barrier_of_the_fixtures_of_version_4() {
    let fixtures = [("expiry", Scale::Fast, 71), ("hostile-expiry", Scale::Fast, 70), ("hostile-expiry-clearing_after_expiry", Scale::Release, 71)];
    for (id, scale, barriers) in fixtures {
        let report = suite_over(id, scale, EXE.into(), &format!("suite-{id}"));
        assert!(report.passed(), "{}", report.render());
        let count = |name: &str| report.assertions.get(&format!("{id}: {name}")).map_or(0, |a| a.evaluated);
        for name in (1..=13).chain([17, 19, 20, 22]).chain(24..=28).map(|n| format!("V{n}")).chain(["INV-029".into(), "image judged".into()]) {
            assert_eq!(count(&name), barriers, "{id}: {name}");
        }
        for name in ["V18", "V23", "V29", "V30"] {
            assert_eq!(count(name), barriers - 1, "{id}: {name}");
        }
        assert!(["V14", "V15", "V16", "V21"].iter().all(|name| count(name) > 50), "{}", report.render());
    }
}

/// Between the run and the judgement of the suite an expired approval of one image is marked as cleared after its end.
// @spec NC-GYM-CARD-PROOF-1203, NC-GYM-CARD-PROOF-1197
#[test]
fn a_wrong_mark_in_one_image_of_expiry_fails_the_suite_invariants() {
    use std::os::unix::fs::PermissionsExt;
    let (d, epochs) = whole_run("expiry", "suite-one-mark");
    let epoch = epochs[epochs.len() / 2];
    let (h, mut slots) = read(&kept(&d, epoch));
    let slot = first(&d, &slots, |id| approval(&slots, id).state() == state::EXPIRED);
    slots[slot * 64 + 50] = 4;
    let changed = d.with_file_name("changed.img");
    write(&changed, &h, PROFILE, &slots);
    // The suite calls `run --fixture expiry --dir DIR --keep-images all`.
    let script = d.with_file_name("card-year.sh");
    std::fs::write(&script, format!("#!/bin/bash\n'{EXE}' \"$@\" || exit\ncp '{}' \"$5/images/epoch-{epoch}.img\"\n", changed.display())).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let report = suite_over("expiry", Scale::Fast, script, "suite-with-one-mark");
    assert!(!report.passed() && report.cases_failed == 1, "{}", report.render());
    assert_eq!(report.assertions["expiry: V27"].failed, 1, "{}", report.render());
    let at = format!("V27: epoch {epoch}, slot {slot}, field flags: expected AFTER_END clear, found 4");
    assert!(report.failures.iter().any(|f| f.contains(&at)), "{:?}", report.failures);
}
