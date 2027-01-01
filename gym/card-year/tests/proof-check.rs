// lane: proof-check
//! `card-year check`, `run --check-invariants` and the suite `invariants` on real runs (`proof-design.md` §8).
//! The invariants themselves are tested on hand-built tables in `src/proof/check/tests.rs`; those of rules version 3 in
//! `late_fees` and `overtaken` on the worked examples of `rules-design.md` §10.3 and §10.4, at the later versions as well;
//! those of version 4 in `expiry`, at version 5 as well, and VL1 to VL5 in `limits`. `wrong_programs` has what no invariant sees.

use nanocrick::abi::SavepointHeader;
use nanocrick::savepoint::{image, validate_bytes, CommitHeader};
use nanocrick::StateTable;
use nc_gym_card::proof::check::invariants;
use nc_gym_card::proof::{Scale, SuiteContext};
use nc_gym_card::world::{generate, WorldParams};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "proof-check/expiry.rs"]
mod expiry;
#[path = "proof-check/late_fees.rs"]
mod late_fees;
#[path = "proof-check/limits.rs"]
mod limits;
#[path = "proof-check/overtaken.rs"]
mod overtaken;
#[path = "version-4/mod.rs"]
mod streams_of_4;
#[path = "proof-check/unnoticed.rs"]
mod unnoticed;
#[path = "version-3/mod.rs"]
mod version_3;
#[path = "proof-check/version_4.rs"]
mod version_4;
#[path = "proof-check/version_5.rs"]
mod version_5;
#[path = "proof-check/wrong_programs.rs"]
mod wrong_programs;

const EXE: &str = env!("CARGO_BIN_EXE_card-year");
/// Epochs of the fixture `short` (`proof-design.md` §3).
const EPOCHS: u64 = 9;
const PROFILE: u16 = 0x8020;

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-check-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn card(args: &[&str]) -> Output {
    Command::new(EXE).args(args).output().unwrap()
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[track_caller]
fn ends(o: &Output, code: i32) {
    assert_eq!(o.status.code(), Some(code), "{}", text(o));
}

/// The last line of stderr holds the code name.
#[track_caller]
fn refuses(o: &Output, code: i32, name: &str) {
    ends(o, code);
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.lines().last().unwrap_or("").contains(name), "{err}");
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// A finished run of `short` with every image kept.
fn finished(name: &str) -> PathBuf {
    let d = scratch(name).join("run");
    ends(&card(&["run", "--fixture", "short", "--dir", s(&d), "--keep-images", "all"]), 0);
    d
}

fn read(path: &Path) -> (SavepointHeader, Vec<u8>) {
    let file = std::fs::read(path).unwrap();
    let h = validate_bytes(&file).unwrap();
    let end = 4096 + h.slot_count as usize * 64;
    (h, file[4096..end].to_vec())
}

/// Writes a valid image of these slots under the cursors of `h`: header CRC and Merkle tree are made anew.
fn write(path: &Path, h: &SavepointHeader, profile: u16, slots: &[u8]) {
    let table = StateTable::new(slots.len() as u64 / 64);
    table.load(slots);
    let commit = CommitHeader {
        epoch_id: h.epoch_id,
        ingress_record_offset: h.ingress_record_offset,
        egress_record_offset: h.egress_record_offset,
        dlq_record_offset: h.dlq_record_offset,
        barrier_timestamp_ns: h.barrier_timestamp_ns,
        slab_write_offset: h.slab_write_offset,
    };
    std::fs::write(path, image(&table, profile, &commit)).unwrap();
}

fn kept(d: &Path, epoch: u64) -> PathBuf {
    d.join(format!("images/epoch-{epoch}.img"))
}

/// The savepoint file that holds the newest epoch.
fn newest(d: &Path) -> PathBuf {
    ["sp.a", "sp.b"].map(|f| d.join(f)).into_iter().filter(|p| p.exists()).max_by_key(|p| read(p).0.epoch_id).unwrap()
}

/// `check IMAGE --manifest FILE`.
fn check_image(d: &Path, image: &Path, more: &[&str]) -> Output {
    let manifest = d.join("ingress.manifest");
    card(&[&["check", s(image), "--manifest", s(&manifest)], more].concat())
}

// @spec NC-GYM-CARD-PROOF-534
#[test]
fn a_run_directory_that_does_not_exist_is_refused_and_not_created() {
    let d = scratch("missing").join("run");
    refuses(&card(&["check", s(&d)]), 66, "NC-E-INPUT-MISSING");
    assert!(!d.exists());
}

// @spec NC-GYM-CARD-PROOF-533
#[test]
fn an_ingress_that_is_not_the_manifests_is_refused_before_images_sinks_and_evidence_are_read() {
    let d = finished("ingress");
    let path = d.join("ingress.bin");
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[200] ^= 1;
    std::fs::write(&path, bytes).unwrap();
    // Each of these would end the command in another way if it were read first.
    for file in ["sp.a", "sp.b", "epochs.tsv"] {
        std::fs::write(d.join(file), b"garbage\n").unwrap();
    }
    std::fs::remove_file(d.join("egress.bin")).unwrap();
    refuses(&card(&["check", s(&d)]), 65, "CARD-E-INGRESS-MISMATCH");
}

// @spec NC-GYM-CARD-PROOF-536
#[test]
fn an_image_of_another_size_or_profile_is_refused_as_the_checked_and_as_the_previous_one() {
    let d = finished("foreign");
    let good = kept(&d, EPOCHS);
    let (h, slots) = read(&kept(&d, 1));
    let bad = d.join("bad.img");
    for (profile, slots) in [(PROFILE, &slots[..slots.len() - 64]), (PROFILE + 1, &slots[..])] {
        write(&bad, &h, profile, slots);
        refuses(&check_image(&d, &bad, &[]), 65, "CARD-E-IMAGE-FOREIGN");
        refuses(&check_image(&d, &good, &["--previous", s(&bad)]), 65, "CARD-E-IMAGE-FOREIGN");
    }
    // The newest image of the directory itself.
    let newest = newest(&d);
    let (h, slots) = read(&newest);
    write(&newest, &h, PROFILE + 1, &slots);
    refuses(&card(&["check", s(&d)]), 65, "CARD-E-IMAGE-FOREIGN");
}

// @spec NC-GYM-CARD-PROOF-537, NC-GYM-CARD-PROOF-538
#[test]
fn an_image_with_a_foreign_run_tag_is_refused_and_one_without_a_tag_is_accepted_aloud() {
    let d = finished("tag");
    let (h, mut slots) = read(&kept(&d, EPOCHS));
    let image = d.join("tag.img");
    slots[0] ^= 1;
    write(&image, &h, PROFILE, &slots);
    refuses(&check_image(&d, &image, &[]), 65, "CARD-E-IMAGE-FOREIGN");
    slots[..8].fill(0);
    write(&image, &h, PROFILE, &slots);
    let o = check_image(&d, &image, &[]);
    ends(&o, 0);
    assert!(text(&o).contains("no run tag"), "{}", text(&o));
}

// @spec NC-GYM-CARD-PROOF-466, NC-GYM-CARD-PROOF-180, NC-GYM-CARD-PROOF-184, NC-GYM-CARD-PROOF-185
#[test]
fn a_finished_run_passes_with_every_barrier_clean_and_no_numbered_invariant_skipped() {
    let d = finished("pass");
    let o = card(&["check", s(&d)]);
    ends(&o, 0);
    let out = text(&o);
    assert!(out.lines().any(|l| l.contains("clean") && l.contains(&format!("{EPOCHS}"))), "{out}");
    assert!(!out.lines().any(|l| l.contains("skipped") && l.contains('V')), "{out}");
}

// @spec NC-GYM-CARD-PROOF-182, NC-GYM-CARD-PROOF-189, NC-GYM-CARD-PROOF-466
#[test]
fn an_image_file_passes_as_it_is_and_fails_with_one_changed_field() {
    let d = finished("image");
    let good = kept(&d, EPOCHS);
    ends(&check_image(&d, &good, &[]), 0);
    let (h, mut slots) = read(&good);
    slots[20] ^= 1; // WORLD.days_closed
    let bad = d.join("bad.img");
    write(&bad, &h, PROFILE, &slots);
    let o = check_image(&d, &bad, &[]);
    ends(&o, 1);
    assert!(text(&o).contains("V12") && text(&o).contains("days_closed"), "{}", text(&o));
}

// @spec NC-GYM-CARD-PROOF-465, NC-GYM-CARD-PROOF-183
#[test]
fn previous_must_be_of_an_earlier_epoch() {
    let d = finished("previous");
    let checked = kept(&d, 5);
    ends(&check_image(&d, &checked, &["--previous", s(&kept(&d, 4))]), 0);
    for epoch in [5, 6] {
        ends(&check_image(&d, &checked, &["--previous", s(&kept(&d, epoch))]), 64);
    }
}

// @spec NC-GYM-CARD-PROOF-203
#[test]
fn a_wrong_decline_code_is_silent_in_check_and_reported_by_compare() {
    let d = finished("decline");
    let newest = newest(&d);
    let (h, mut slots) = read(&newest);
    // An APPROVAL slot is DECLINED (state 3 at byte 48) for funds (response 2 at byte 49); AUTH, LEDGER and
    // STATEMENT slots have reserved zeros there.
    let slot = (0..slots.len() / 64).find(|i| slots[i * 64 + 48..i * 64 + 50] == [3, 2]).expect("short holds a decline for funds");
    slots[slot * 64 + 49] = 3;
    write(&newest, &h, PROFILE, &slots);
    write(&kept(&d, h.epoch_id), &h, PROFILE, &slots);
    // The changed image is not the one recorded, so it is asked for by its epoch.
    ends(&card(&["check", s(&d), "--epoch", "9"]), 0);
    let o = card(&["compare", s(&d)]);
    ends(&o, 1);
    assert!(text(&o).contains(&format!("{slot}")), "{}", text(&o));
}

fn checked_line(o: &Output) -> String {
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    out.lines().rfind(|l| l.starts_with("checked")).unwrap_or_else(|| panic!("{}", text(o))).to_owned()
}

// @spec NC-GYM-CARD-PROOF-190, NC-GYM-CARD-PROOF-194, NC-GYM-CARD-PROOF-195
#[test]
fn run_checks_every_epoch_it_commits_and_says_so_when_it_committed_none() {
    let d = scratch("run").join("run");
    let args = ["run", "--fixture", "short", "--dir", s(&d), "--check-invariants"];
    let first = card(&args);
    ends(&first, 0);
    let line = checked_line(&first);
    assert!(line.contains("9 of 9 epochs") && !line.contains("incomplete"), "{line}");
    let again = card(&args);
    ends(&again, 2);
    let line = checked_line(&again);
    assert!(line.contains("0 of 9 epochs") && line.contains("incomplete, exit 2"), "{line}");
}

/// A directory as a kill leaves it between installing epoch 3 and writing its line, with `recon_breaks` = 1 in
/// the image. Settlement only ever adds to that count, so epoch 3 and every later one violates.
// @spec NC-GYM-CARD-PROOF-191, NC-GYM-CARD-PROOF-192, NC-GYM-CARD-PROOF-193
#[test]
fn run_checks_a_restored_epoch_without_a_line_goes_on_after_a_violation_and_names_the_first() {
    let from = finished("restored");
    let d = from.with_file_name("resumed");
    std::fs::create_dir(&d).unwrap();
    for file in ["ingress.bin", "ingress.manifest"] {
        std::fs::copy(from.join(file), d.join(file)).unwrap();
    }
    let (h, mut slots) = read(&kept(&from, 3));
    slots[28] = 1;
    write(&d.join("sp.a"), &h, PROFILE, &slots);
    for (file, records) in [("egress.bin", h.egress_record_offset), ("dlq.bin", h.dlq_record_offset)] {
        let bytes = std::fs::read(from.join(file)).unwrap();
        std::fs::write(d.join(file), &bytes[..records as usize * 128]).unwrap();
    }
    let o = card(&["run", "--dir", s(&d), "--check-invariants"]);
    ends(&o, 1);
    let all = text(&o);
    let first = all.lines().find(|l| l.contains("recon_breaks") && !l.starts_with("world")).unwrap_or_else(|| panic!("{all}"));
    assert!(first.contains("epoch 3"), "{first}");
    // Epochs 3 to 9: the restored one was checked, and the run reached the end of the stream.
    assert!(checked_line(&o).contains("7 of 9 epochs"), "{}", text(&o));
    assert_eq!(read(&newest(&d)).0.epoch_id, EPOCHS);
}

/// A directory as a kill leaves it between installing epoch 3 and writing its line, whose savepoint pair holds no
/// earlier image, so that the first check takes the one in `images/`.
// @spec NC-GYM-CARD-PROOF-754
#[test]
fn run_with_check_invariants_refuses_an_earlier_image_of_another_run_and_judges_nothing_by_it() {
    let from = finished("foreign-earlier");
    let (h, slots) = read(&kept(&from, 3));
    let (h2, slots2) = read(&kept(&from, 2));
    let mut other_tag = slots2.clone();
    other_tag[0] ^= 1;
    let mut no_tag = slots2.clone();
    no_tag[..8].fill(0);
    let cases: [(&str, u16, &[u8], bool); 6] = [
        ("own", PROFILE, &slots2, true),
        ("untagged", PROFILE, &no_tag, true),
        ("one-slot", PROFILE, &slots2[..64], false),
        ("one-less", PROFILE, &slots2[..slots2.len() - 64], false),
        ("profile", PROFILE + 1, &slots2, false),
        ("tag", PROFILE, &other_tag, false),
    ];
    for (name, profile, earlier, accepted) in cases {
        let d = from.with_file_name(name);
        std::fs::create_dir_all(d.join("images")).unwrap();
        for file in ["ingress.bin", "ingress.manifest"] {
            std::fs::copy(from.join(file), d.join(file)).unwrap();
        }
        write(&d.join("sp.a"), &h, PROFILE, &slots);
        write(&kept(&d, 2), &h2, profile, earlier);
        for (file, records) in [("egress.bin", h.egress_record_offset), ("dlq.bin", h.dlq_record_offset)] {
            let bytes = std::fs::read(from.join(file)).unwrap();
            std::fs::write(d.join(file), &bytes[..records as usize * 128]).unwrap();
        }
        let o = card(&["run", "--dir", s(&d), "--check-invariants"]);
        let all = text(&o);
        if accepted {
            // Epochs 3 to 9 of 9 were checked, V18 at each of them.
            ends(&o, 2);
            assert!(checked_line(&o).contains("7 of 9 epochs") && !all.contains("V18"), "{name}: {all}");
        } else {
            assert!(!all.contains("panicked"), "{name}: {all}");
            refuses(&o, 65, "CARD-E-IMAGE-FOREIGN");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-196
#[test]
fn a_kill_run_counts_the_epochs_checked_by_all_its_lives_together() {
    let d = scratch("killed").join("run");
    let o = card(&["run", "--fixture", "short", "--dir", s(&d), "--check-invariants", "--kill-seed", "1", "--kills", "5"]);
    ends(&o, 0);
    assert!(checked_line(&o).contains("9 of 9 epochs"), "{}", text(&o));
}

/// Every invariant at every barrier of real runs: `golden` and `hostile` whole, `hostile-short` under kills.
// @spec NC-GYM-CARD-PROOF-197, NC-GYM-CARD-PROOF-200, NC-GYM-CARD-PROOF-1063, NC-GYM-CARD-PROOF-1266
#[test]
fn the_suite_invariants_holds_at_every_barrier_of_its_streams() {
    let context = SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch("suite"), case: None };
    let report = invariants(&context).unwrap();
    assert!(report.passed(), "{}", report.render());
    // Three of rules version 1, and a well-formed and a hostile stream of each later version.
    assert_eq!((report.cases_passed, report.cases_failed), (11, 0));
    assert!(report.lives_resumed > 0, "the kill run never resumed");
    // Per stream, so that neither may stand in for the other. `golden` has 32 barriers: day 0 and the end of
    // each day of January, all clean.
    let count = |stream: &str, name: &str| report.assertions.get(&format!("{stream}: {name}")).map_or(0, |a| a.evaluated);
    // An invariant of version 3 to 5 that is evaluated at one barrier fewer fails the suite: each floor is the number of its barriers.
    assert_eq!(report.assertions.keys().filter(|name| name.contains("limits: VL")).count(), 2 * 5);
    let of_later_versions = ["fees: ", "hostile-fees: ", "expiry: ", "hostile-expiry: ", "limits: ", "hostile-limits: "];
    for (name, a) in report.assertions.iter().filter(|(name, _)| of_later_versions.iter().any(|case| name.starts_with(case))) {
        assert!(a.floor > 0 && a.floor == a.evaluated, "{name}: {} of {}", a.evaluated, a.floor);
    }
    let everywhere: Vec<String> = (1..=13).chain([17]).map(|n| format!("V{n}")).chain(["INV-029".into()]).collect();
    let when_clean = ["V14", "V15", "V16"];
    let when_well_formed = ["recon_breaks", "ticks_ignored", "approval_flags"];
    for name in everywhere.iter().map(String::as_str).chain(when_clean).chain(when_well_formed) {
        assert_eq!(count("golden", name), 32, "{name}");
    }
    assert_eq!(count("golden", "V18"), 31);
    // `hostile` gains and loses a few CHECKPOINTs.
    let barriers = count("hostile", "V1");
    assert!(barriers >= 28, "{barriers}");
    for name in &everywhere {
        assert_eq!(count("hostile", name), barriers, "{name}");
    }
    for name in when_clean {
        assert!(count("hostile", name) > 0, "{name}");
    }
    assert_eq!(count("hostile", "V18"), barriers - 1);
    assert!(when_well_formed.iter().all(|name| count("hostile", name) == 0));
    // The lives of the kill run check their own images.
    assert!(count("hostile-short-killed", "epoch checked") >= 7);
}

// @spec NC-GYM-CARD-PROOF-184, NC-GYM-CARD-PROOF-189
#[test]
fn a_run_directory_whose_egress_lost_or_exchanged_a_record_breaks_v17() {
    let d = finished("egress");
    let path = d.join("egress.bin");
    let whole = std::fs::read(&path).unwrap();
    let mut twice = whole.clone();
    twice.copy_within(..128, 128);
    for bytes in [&whole[..whole.len() - 128], &twice[..]] {
        std::fs::write(&path, bytes).unwrap();
        let o = card(&["check", s(&d)]);
        ends(&o, 1);
        assert!(text(&o).contains("V17"), "{}", text(&o));
    }
}

// @spec NC-GYM-CARD-PROOF-185
#[test]
fn without_kept_images_v18_is_evaluated_against_the_other_savepoint_file() {
    let d = scratch("pair").join("run");
    ends(&card(&["run", "--fixture", "short", "--dir", s(&d)]), 0);
    let o = card(&["check", s(&d)]);
    ends(&o, 0);
    assert!(!text(&o).lines().any(|l| l.contains("skipped")), "{}", text(&o));
}

/// A finished run of `short` that kept no images.
fn bare(name: &str) -> PathBuf {
    let d = scratch(name).join("run");
    ends(&card(&["run", "--fixture", "short", "--dir", s(&d)]), 0);
    d
}

/// The savepoint file damaged in every way that leaves it present, each with its name.
fn damaged(file: &[u8]) -> Vec<(&'static str, Vec<u8>)> {
    let changed = |at: usize| {
        let mut f = file.to_vec();
        f[at] ^= 1;
        f
    };
    let mut longer = file.to_vec();
    longer.push(0);
    let h = validate_bytes(file).unwrap();
    let leaves = 4096 + (h.slot_count as usize * 64).next_multiple_of(4096);
    vec![
        ("empty", Vec::new()),
        ("cut", file[..file.len() - 1].to_vec()),
        ("cut in the header", file[..100].to_vec()),
        ("lengthened", longer),
        ("header CRC", changed(124)),
        ("root", changed(64)),
        ("leaf", changed(leaves)),
        ("slot byte", changed(4096 + 64)),
    ]
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// The lines of stdout that name this savepoint file as invalid.
fn names_invalid(o: &Output, file: &Path) -> usize {
    stdout(o).lines().filter(|l| l.starts_with("invalid") && l.contains(s(file)) && l.contains("not a valid savepoint image")).count()
}

// @spec NC-GYM-CARD-PROOF-720, NC-GYM-CARD-PROOF-721
#[test]
fn a_damaged_newest_savepoint_of_a_finished_run_is_named_and_the_older_one_is_no_pass() {
    let d = bare("damaged");
    let sound = card(&["check", s(&d)]);
    ends(&sound, 0);
    let all = (1..=18).map(|n| format!("V{n}")).collect::<Vec<_>>().join(", ");
    let expected = format!("epoch      9\nevaluated  {all}, INV-029, recon_breaks, ticks_ignored, approval_flags\nbarriers   9 clean, 0 not\nviolations 0\njudged     the state at epoch 9, the last that epochs.tsv records; the contents of egress.bin and dlq.bin are for compare to judge\n");
    assert_eq!(stdout(&sound), expected, "a sound run says nothing more");
    let newest = newest(&d);
    let file = std::fs::read(&newest).unwrap();
    for (what, bytes) in damaged(&file) {
        std::fs::write(&newest, bytes).unwrap();
        let o = card(&["check", s(&d)]);
        ends(&o, 1);
        assert_eq!(names_invalid(&o, &newest), 1, "{what}: {}", text(&o));
        // The older image is judged all the same.
        assert!(stdout(&o).contains("epoch      8\n") && stdout(&o).contains("violations 0\n"), "{what}: {}", text(&o));
        let err = String::from_utf8_lossy(&o.stderr).into_owned();
        assert!(err.lines().any(|l| l.contains("epochs.tsv") && l.contains("epoch 9") && l.contains("epoch 8")), "{what}: {err}");
    }
    // A file that is gone is not named, and the older epoch is still no pass.
    std::fs::remove_file(&newest).unwrap();
    let o = card(&["check", s(&d)]);
    ends(&o, 1);
    assert_eq!(names_invalid(&o, &newest), 0);
}

// @spec NC-GYM-CARD-PROOF-720, NC-GYM-CARD-PROOF-722
#[test]
fn a_savepoint_torn_by_a_commit_that_was_never_recorded_is_named_and_changes_no_exit_code() {
    let d = bare("torn");
    let newest = newest(&d);
    std::fs::write(&newest, &std::fs::read(&newest).unwrap()[..5000]).unwrap();
    let path = d.join("epochs.tsv");
    let lines = std::fs::read_to_string(&path).unwrap();
    let recorded: String = lines.split_inclusive('\n').filter(|l| !(l.starts_with("epoch\t") && l.split('\t').nth(3) == Some("9"))).collect();
    assert!(recorded.len() < lines.len());
    std::fs::write(&path, recorded).unwrap();
    let o = card(&["check", s(&d)]);
    ends(&o, 0);
    assert_eq!(names_invalid(&o, &newest), 1, "{}", text(&o));
    assert!(stdout(&o).contains("epoch      8\n"), "{}", text(&o));
    // A violation is still one.
    let older = d.join(if newest.ends_with("sp.a") { "sp.b" } else { "sp.a" });
    let (h, mut slots) = read(&older);
    slots[20] ^= 1; // WORLD.days_closed
    write(&older, &h, PROFILE, &slots);
    ends(&card(&["check", s(&d), "--epoch", "8"]), 1);
    // The older file damaged as well: both are named, and there is nothing to judge.
    std::fs::write(&older, b"").unwrap();
    let o = card(&["check", s(&d)]);
    refuses(&o, 65, "NC-E-SAVEPOINT-INVALID");
    assert_eq!((names_invalid(&o, &newest), names_invalid(&o, &older)), (1, 1), "{}", text(&o));
}

/// The older file damaged and the newest whole: the final state is judged.
// @spec NC-GYM-CARD-PROOF-720, NC-GYM-CARD-PROOF-722
#[test]
fn a_damaged_older_savepoint_is_named_and_the_newest_is_judged() {
    let d = bare("older");
    let newest = newest(&d);
    let older = d.join(if newest.ends_with("sp.a") { "sp.b" } else { "sp.a" });
    std::fs::write(&older, b"").unwrap();
    let o = card(&["check", s(&d)]);
    ends(&o, 0);
    assert_eq!(names_invalid(&o, &older), 1, "{}", text(&o));
    assert!(stdout(&o).contains("epoch      9\n"), "{}", text(&o));
}

// @spec NC-GYM-CARD-PROOF-723
#[test]
fn an_image_whose_cursor_or_epoch_names_no_barrier_fails_in_its_directory_and_not_alone() {
    let d = bare("cursor");
    let newest = newest(&d);
    let (good, slots) = read(&newest);
    let (mut off, mut epoch) = (good, good);
    off.ingress_record_offset += 1;
    epoch.epoch_id = u64::MAX;
    for h in [off, epoch] {
        write(&newest, &h, PROFILE, &slots);
        refuses(&card(&["check", s(&d)]), 65, "CARD-E-NOT-LAST");
        let o = card(&["check", s(&d), "--epoch", &h.epoch_id.to_string()]);
        ends(&o, 1);
        let err = String::from_utf8_lossy(&o.stderr).into_owned();
        let (offset, id) = (format!("offset {}", h.ingress_record_offset), format!("epoch {}", h.epoch_id));
        assert!(err.lines().any(|l| l.contains("barrier") && l.contains(&offset) && l.contains(&id)), "{err}");
        ends(&check_image(&d, &newest, &[]), 0);
    }
}

// @spec NC-GYM-CARD-PROOF-524
#[test]
fn the_suite_invariants_runs_the_one_case_named_and_refuses_an_id_that_names_none() {
    let run = |id: &str| invariants(&SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch("one-case"), case: Some(id.to_owned()) });
    for id in ["golden", "hostile-short-killed"] {
        let report = run(id).unwrap();
        assert!(report.passed() && report.single_case, "{}", report.render());
        assert_eq!((report.cases_passed, report.cases_failed), (1, 0));
        let prefix = format!("{id}: ");
        assert!(report.assertions.len() > 2 && report.assertions.keys().all(|name| name.starts_with(&prefix)), "{}", report.render());
    }
    // `dense` is a case of the larger scales only.
    for id in ["short", "dense", "hostile-short", ""] {
        assert_eq!(run(id).unwrap_err().exit, 64, "{id:?}");
    }
}

// A file where the case wants its run directory stops that case and no other.
// @spec NC-GYM-CARD-PROOF-415, NC-GYM-CARD-PROOF-416, NC-GYM-CARD-PROOF-741
#[test]
fn a_case_of_the_suite_invariants_that_ends_with_an_error_fails_and_the_others_run() {
    let context = SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch("case-error"), case: None };
    std::fs::write(context.scratch.join("golden"), b"in the way").unwrap();
    let report = invariants(&context).unwrap();
    assert_eq!((report.cases_passed, report.cases_failed), (10, 1), "{}", report.render());
    assert!(!report.passed());
    let [failure] = &report.failures[..] else { panic!("{}", report.render()) };
    assert!(failure.starts_with("golden: "), "{failure}");
    for part in ["exit 74", "NC-E-IO", "card-year attack invariants --scale fast --case golden"] {
        assert!(failure.contains(part), "{failure}");
    }
    assert!(report.assertions.contains_key("hostile: V1") && report.lives_resumed > 0, "the cases after it ran");
}

/// The newest image of a run of `golden` with byte 32 of the LEDGER slot of account 0 set to 1, resealed.
fn golden_with_a_payment_byte(name: &str) -> (PathBuf, u32) {
    let d = scratch(name).join("run");
    ends(&card(&["run", "--fixture", "golden", "--dir", s(&d)]), 0);
    let newest = newest(&d);
    let (h, mut slots) = read(&newest);
    // `golden` has 24 accounts: 1 + A.
    let ledger = 25;
    slots[ledger * 64 + 32] = 1;
    write(&newest, &h, PROFILE, &slots);
    (d, ledger as u32)
}

// @spec NC-GYM-CARD-PROOF-658, NC-GYM-CARD-PROOF-657, NC-GYM-CARD-PROOF-592
#[test]
fn check_names_a_payment_byte_of_a_version_1_run_as_a_reserved_one_and_reports_it_once() {
    let (d, ledger) = golden_with_a_payment_byte("reserved-check");
    let o = card(&["check", s(&d), "--epoch", "32"]);
    ends(&o, 1);
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    let failed: Vec<&str> = err.lines().filter(|l| l.starts_with("failed: ")).collect();
    assert_eq!(failed, [format!("failed: V13: epoch 32, slot {ledger}, field reserved: expected 0, found 0x01 at byte 32")]);
    assert!((19..=23).all(|n| !text(&o).contains(&format!("V{n}"))), "{}", text(&o));
}

// @spec NC-GYM-CARD-PROOF-659, NC-GYM-CARD-PROOF-657
#[test]
fn compare_names_a_payment_byte_of_a_version_1_run_as_a_reserved_one() {
    let (d, ledger) = golden_with_a_payment_byte("reserved-compare");
    let o = card(&["compare", s(&d)]);
    ends(&o, 1);
    let out = stdout(&o);
    let lines: Vec<&str> = out.lines().skip_while(|l| !l.starts_with("epoch 32 ")).collect();
    assert!(lines.len() > 3 && lines[0].contains(&format!("slot {ledger}, LEDGER, account 0")), "{out}");
    assert_eq!(lines[1..4], ["field      reserved   bytes 32..33", "engine     1", "oracle     0"], "{out}");
}

/// A finished run of the world `payments`, rules version 2, with every image kept.
fn payments_run(name: &str) -> PathBuf {
    let d = scratch(name).join("run");
    std::fs::create_dir(&d).unwrap();
    generate(&WorldParams::payments(), &d).unwrap();
    let o = card(&["run", "--dir", s(&d), "--keep-images", "all", "--check-invariants"]);
    ends(&o, 0);
    // Every invariant was evaluated at some epoch, and V22 at each of them.
    assert!(!names_in(&stdout(&o), "skipped").contains(&"V22".to_owned()), "{}", text(&o));
    d
}

/// The LEDGER slot of an account that has paid.
fn ledger_of_a_payer(d: &Path, slots: &[u8]) -> usize {
    let manifest = std::fs::read_to_string(d.join("ingress.manifest")).unwrap();
    let accounts: usize = manifest.lines().find_map(|l| l.strip_prefix("accounts = ")).unwrap().parse().unwrap();
    (1 + accounts..1 + 2 * accounts).find(|i| slots[i * 64 + 38..i * 64 + 40] != [0, 0]).expect("somebody paid")
}

/// A directory as a kill leaves it between installing epoch 60 and writing its line, with a `payment_next` in the
/// image that no payment of the ingress gives.
// @spec NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-191, NC-GYM-CARD-PROOF-193, NC-GYM-CARD-RULES-INV-033
#[test]
fn run_with_check_invariants_evaluates_v22_on_the_images_of_a_version_2_run() {
    let from = payments_run("payments-restored");
    let d = from.with_file_name("resumed");
    std::fs::create_dir(&d).unwrap();
    for file in ["ingress.bin", "ingress.manifest"] {
        std::fs::copy(from.join(file), d.join(file)).unwrap();
    }
    let (h, mut slots) = read(&kept(&from, 60));
    let ledger = ledger_of_a_payer(&from, &slots);
    slots[ledger * 64 + 39] ^= 0x40;
    write(&d.join("sp.a"), &h, PROFILE, &slots);
    for (file, records) in [("egress.bin", h.egress_record_offset), ("dlq.bin", h.dlq_record_offset)] {
        let bytes = std::fs::read(from.join(file)).unwrap();
        std::fs::write(d.join(file), &bytes[..records as usize * 128]).unwrap();
    }
    let o = card(&["run", "--dir", s(&d), "--check-invariants"]);
    ends(&o, 1);
    let all = text(&o);
    assert!(all.contains(&format!("V22: epoch 60, slot {ledger}, field payment_next: expected ")), "{all}");
    assert!(!names_in(&stdout(&o), "skipped").contains(&"V22".to_owned()), "{all}");
}

/// The words of the lines that begin with this one.
fn names_in(out: &str, line: &str) -> Vec<String> {
    let words = |l: &str| l.split([',', ':', ' ']).map(str::to_owned).collect::<Vec<_>>();
    out.lines().filter_map(|l| l.strip_prefix(line)).flat_map(words).collect()
}

// @spec NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-591, NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-188
#[test]
fn check_judges_a_version_2_run_by_v19_to_v23_and_an_image_alone_by_v19_and_v20() {
    let d = payments_run("payments");
    let o = card(&["check", s(&d)]);
    ends(&o, 0);
    let evaluated = names_in(&stdout(&o), "evaluated");
    assert!((1..=23).all(|n| evaluated.contains(&format!("V{n}"))), "{}", text(&o));
    let newest = newest(&d);
    let o = check_image(&d, &newest, &[]);
    ends(&o, 0);
    let (evaluated, skipped) = (names_in(&stdout(&o), "evaluated"), names_in(&stdout(&o), "skipped"));
    for n in 19..=23 {
        let name = format!("V{n}");
        assert_eq!((evaluated.contains(&name), skipped.contains(&name)), (n <= 20, n > 20), "{name}: {}", text(&o));
    }
    // A payment number that no payment of the ingress has.
    let (h, mut slots) = read(&newest);
    let ledger = ledger_of_a_payer(&d, &slots);
    slots[ledger * 64 + 39] ^= 0x40;
    write(&newest, &h, PROFILE, &slots);
    let o = card(&["check", s(&d), "--epoch", &h.epoch_id.to_string()]);
    ends(&o, 1);
    assert!(text(&o).contains("V22") && text(&o).contains("payment_next"), "{}", text(&o));
}

// @spec NC-GYM-CARD-PROOF-595, NC-GYM-CARD-PROOF-586, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-644
#[test]
fn the_suite_invariants_evaluates_v19_to_v23_over_the_payment_fixtures() {
    for id in ["payments", "hostile-payments"] {
        let context = SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch(&format!("suite-{id}")), case: Some(id.to_owned()) };
        let report = invariants(&context).unwrap();
        assert!(report.passed(), "{}", report.render());
        let count = |name: &str| report.assertions.get(&format!("{id}: {name}")).map_or(0, |a| a.evaluated);
        let barriers = count("V1");
        assert!(barriers > 30, "{barriers}");
        for name in ["V13", "V19", "V20", "V22"] {
            assert_eq!(count(name), barriers, "{id}: {name}");
        }
        assert_eq!((count("V18"), count("V23")), (barriers - 1, barriers - 1), "{id}");
        assert_eq!(count("V21"), count("V14"), "{id}");
        assert!(count("V21") > 0, "{id}");
    }
}

/// `epochs.tsv` without the lines of epoch 9.
fn forget_the_last_epoch(d: &Path) {
    let path = d.join("epochs.tsv");
    let lines = std::fs::read_to_string(&path).unwrap();
    let kept: String = lines.split_inclusive('\n').filter(|l| !(l.starts_with("epoch\t") && l.split('\t').nth(3) == Some("9"))).collect();
    assert!(kept.len() < lines.len());
    std::fs::write(&path, kept).unwrap();
}

/// A copy of a run directory without its kept images.
fn copy_of(from: &Path, name: &str) -> PathBuf {
    let d = from.with_file_name(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for file in ["ingress.bin", "ingress.manifest", "sp.a", "sp.b", "egress.bin", "dlq.bin", "epochs.tsv"] {
        std::fs::copy(from.join(file), d.join(file)).unwrap();
    }
    d
}

// @spec NC-GYM-CARD-PROOF-1000, NC-GYM-CARD-PROOF-1002, NC-GYM-CARD-PROOF-1011, NC-GYM-CARD-PROOF-1021, NC-GYM-CARD-PROOF-1022
#[test]
fn check_and_report_refuse_an_image_that_nothing_shows_to_be_the_last_recorded_state() {
    let from = bare("not-last");
    let other = from.with_file_name("other");
    ends(&card(&["run", "--fixture", "golden", "--dir", s(&other)]), 0);
    let edit = |d: &Path, f: &dyn Fn(String) -> String| {
        let path = d.join("epochs.tsv");
        std::fs::write(&path, f(std::fs::read_to_string(&path).unwrap())).unwrap();
    };
    let without_newest = |d: &Path| std::fs::remove_file(newest(d)).unwrap();
    type Damage<'a> = &'a dyn Fn(&Path);
    let rows: [(&str, Damage, &str, &[&str]); 9] = [
        ("no epochs.tsv", &|d| std::fs::remove_file(d.join("epochs.tsv")).unwrap(), "CARD-E-NOT-LAST", &["epoch 9", "records none", "card-year run"]),
        ("neither epochs.tsv nor the newest image", &|d| { without_newest(d); std::fs::remove_file(d.join("epochs.tsv")).unwrap() }, "CARD-E-NOT-LAST", &["epoch 8", "records none"]),
        ("an image later than every line", &forget_the_last_epoch, "CARD-E-NOT-LAST", &["epoch 9", "epoch 8", "card-year run"]),
        ("the lines of another run up to epoch 9", &|d| {
            let lines = std::fs::read_to_string(other.join("epochs.tsv")).unwrap();
            edit(d, &|_| lines.split_inclusive('\n').take(11).collect());
        }, "CARD-E-NOT-LAST", &["epoch 9", "header", "card-year run --fresh"]),
        // Its last epoch, 32, is later than the image's, and still nothing here is this run's record.
        ("the whole epochs.tsv of another run", &|d| std::fs::copy(other.join("epochs.tsv"), d.join("epochs.tsv")).map(|_| ()).unwrap(), "CARD-E-NOT-LAST", &["epoch 9", "epoch 32", "header", "card-year run --fresh"]),
        ("the last LF turned, the newest image damaged", &|d| {
            std::fs::write(newest(d), b"").unwrap();
            edit(d, &|t| t.strip_suffix('\n').unwrap().to_owned() + "\u{b}");
        }, "CARD-E-NOT-LAST", &["epoch 8", "unfinished", "card-year run", "sp.a", "sp.b", "is no valid image"]),
        ("a malformed line", &|d| edit(d, &|t| t.replace("\t9\t", "\tx\t")), "CARD-E-EVIDENCE", &["epochs.tsv"]),
        ("another epoch id in the last line, the newest image damaged", &|d| {
            std::fs::write(newest(d), b"").unwrap();
            edit(d, &|t| t.replace("epoch\tclosed\t0\t9\t", "epoch\tclosed\t0\t1\t"));
        }, "CARD-E-EVIDENCE", &["epochs.tsv"]),
        // Judged before the sinks: a directory with both faults gets this answer.
        ("neither epochs.tsv nor dlq.bin", &|d| ["epochs.tsv", "dlq.bin"].iter().for_each(|f| std::fs::remove_file(d.join(f)).unwrap()), "CARD-E-NOT-LAST", &[]),
    ];
    for (what, damage, code, parts) in rows {
        let d = copy_of(&from, "damaged");
        damage(&d);
        for command in [&["check"][..], &["report", "summary"], &["report", "statements"]] {
            let o = card(&[command, &[s(&d)]].concat());
            ends(&o, 65);
            let err = String::from_utf8_lossy(&o.stderr).into_owned();
            let last = err.lines().last().unwrap_or("");
            assert!(last.contains(code) && parts.iter().all(|p| last.contains(p)), "{what}, {command:?}: {err}");
            let way = if command[0] == "check" { "--epoch" } else { "--manifest" };
            assert!(!parts.contains(&"card-year run --fresh") || last.contains(way), "{what}, {command:?}: {err}");
            // The lines on damaged files may stand there, and no result.
            assert!(!stdout(&o).lines().any(|l| ["violations", "judged", "responses", "statement"].iter().any(|w| l.starts_with(w))), "{what}: {}", text(&o));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1012, NC-GYM-CARD-PROOF-1015, NC-GYM-CARD-PROOF-1004
#[test]
fn check_judges_the_epoch_asked_for_whatever_is_recorded_and_says_which_state_it_judged() {
    let d = finished("by-epoch");
    let outputs = "the contents of egress.bin and dlq.bin are for compare to judge";
    let last = |o: &Output| stdout(o).lines().last().unwrap_or("").to_owned();
    let asked = |epoch: u64| {
        let o = card(&["check", s(&d), "--epoch", &epoch.to_string()]);
        ends(&o, 0);
        assert!(stdout(&o).contains(&format!("epoch      {epoch}\n")), "{}", text(&o));
        assert_eq!(last(&o), format!("judged     the state at epoch {epoch}, as asked; {outputs}"));
    };
    [9, 8, 5].into_iter().for_each(asked);
    let newest = newest(&d);
    std::fs::write(&newest, b"").unwrap();
    asked(8);
    // The older state, as the last one that can be read.
    let o = card(&["check", s(&d)]);
    ends(&o, 1);
    assert_eq!(last(&o), format!("judged     the state at epoch 8, not the last that epochs.tsv records; {outputs}"));
    std::fs::write(d.join("epochs.tsv"), b"nonsense\n").unwrap();
    asked(8);
    refuses(&card(&["check", s(&d), "--epoch", "10"]), 66, "NC-E-INPUT-MISSING");
    let o = check_image(&d, &kept(&d, 5), &[]);
    ends(&o, 0);
    assert_eq!(last(&o), "judged     the state at epoch 5, one image alone; the outputs of its run are for compare to judge");
}

// @spec NC-GYM-CARD-PROOF-1013, NC-GYM-CARD-PROOF-1014
#[test]
fn check_requires_both_output_files_and_the_records_the_image_counts() {
    let d = scratch("outputs").join("run");
    ends(&card(&["run", "--fixture", "hostile-short", "--dir", s(&d)]), 0);
    let header = read(&newest(&d)).0;
    assert!(header.dlq_record_offset > 1 && header.egress_record_offset > 1);
    for (file, records) in [("egress.bin", header.egress_record_offset), ("dlq.bin", header.dlq_record_offset)] {
        let path = d.join(file);
        let whole = std::fs::read(&path).unwrap();
        assert_eq!(whole.len() as u64, records * 128);
        // One byte short is one record short.
        for (kept, found) in [(whole.len() - 1, records - 1), (whole.len() - 128, records - 1), (0, 0)] {
            std::fs::write(&path, &whole[..kept]).unwrap();
            let o = card(&["check", s(&d)]);
            ends(&o, 1);
            let err = String::from_utf8_lossy(&o.stderr).into_owned();
            let numbers = [file.to_owned(), format!("required {records} records"), format!("found {found}")];
            assert!(err.lines().any(|l| l.starts_with("failed: ") && numbers.iter().all(|n| l.contains(n.as_str()))), "{file}, {kept}: {err}");
        }
        // More than the image counts is what a killed run leaves.
        std::fs::write(&path, [&whole[..], &[7; 200]].concat()).unwrap();
        ends(&card(&["check", s(&d)]), 0);
        std::fs::remove_file(&path).unwrap();
        let refused = |code, name| {
            let o = card(&["check", s(&d)]);
            refuses(&o, code, name);
            assert!(text(&o).contains(file) && !stdout(&o).contains("violations"), "{}", text(&o));
        };
        refused(66, "NC-E-INPUT-MISSING");
        std::os::unix::fs::symlink("nowhere", &path).unwrap();
        refused(66, "NC-E-INPUT-MISSING");
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        refused(74, "NC-E-IO");
        std::fs::remove_dir(&path).unwrap();
        // A link to a file is followed, as `start` does.
        std::fs::write(d.with_file_name("elsewhere"), &whole).unwrap();
        std::os::unix::fs::symlink("../elsewhere", &path).unwrap();
        ends(&card(&["check", s(&d)]), 0);
        std::fs::remove_file(&path).unwrap();
        std::fs::write(&path, &whole).unwrap();
    }
    // Also where the image counts no dead letter.
    let d = bare("outputs-none");
    std::fs::remove_file(d.join("dlq.bin")).unwrap();
    refuses(&card(&["check", s(&d)]), 66, "NC-E-INPUT-MISSING");
}
