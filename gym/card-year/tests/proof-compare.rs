// lane: proof-compare
//! `card-year compare` as a command over finished runs of the fixtures, and `attack oracle`
//! (`proof-design.md` §9.2).

use nanocrick::savepoint::{chunk_count, file_size, header_crc32, image, merkle_leaves, merkle_root, validate_bytes, CommitHeader};
use nanocrick::{SavepointHeader, StateTable};
use nc_gym_card::proof::compare::payments::expiry::{expiry_cases, expiry_stream};
use nc_gym_card::proof::compare::payments::limit::{limit_cases, limit_stream};
use nc_gym_card::proof::compare::payments::worked::{fee_cases, line_failures, overtaken_cases, savepoint_failures, total_failures, value_failures};
use nc_gym_card::proof::compare::payments::{assertion, payment_cases, neighbouring_versions, CardYear, EdgeStream, Programs};
use nc_gym_card::proof::{compare, Scale, SuiteContext};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

const EXE: &str = env!("CARGO_BIN_EXE_card-year");
const PROFILE_ID: u16 = 0x8020;

/// Slots of `short`: `A = 24`, `C = 1`, `N = 64`.
const SHORT_SLOTS: u64 = 1 + 24 * (2 + 1 + 64);
const SHORT_LEDGER_0: u32 = 1 + 24;

struct Ended {
    code: i32,
    text: String,
}

fn card_year(args: &[&str]) -> Ended {
    let o = Command::new(EXE).args(args).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    Ended { code: o.status.code().expect("an exit code"), text }
}

fn compare_epochs(dir: &Path, epochs: &str) -> Ended {
    card_year(&["compare", dir.to_str().unwrap(), "--epochs", epochs])
}

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-compare-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// A test's own copy of a finished run of a fixture with every image kept. The run is made once.
fn finished(test: &str, fixture: &'static str) -> PathBuf {
    static MADE: Mutex<BTreeMap<&str, PathBuf>> = Mutex::new(BTreeMap::new());
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    let from = made.entry(fixture).or_insert_with(|| {
        let dir = scratch(&format!("run-{fixture}"));
        let e = card_year(&["run", "--fixture", fixture, "--dir", dir.to_str().unwrap(), "--keep-images", "all"]);
        assert_eq!(e.code, 0, "{}", e.text);
        dir
    });
    let dir = scratch(test);
    copy(from, &dir);
    dir
}

fn kept(dir: &Path, epoch: u64) -> PathBuf {
    dir.join(format!("images/epoch-{epoch}.img"))
}

fn header(file: &[u8]) -> SavepointHeader {
    nc_abi::bytemuck::pod_read_unaligned(&file[..128])
}

/// Changes an image file and makes every hash of it right again.
fn alter(path: &Path, change: impl FnOnce(&mut [u8])) {
    let mut file = std::fs::read(path).unwrap();
    change(&mut file);
    let slot_count = header(&file).slot_count;
    let slots = file[4096..4096 + slot_count as usize * 64].to_vec();
    let trailer = file_size(slot_count) as usize - (chunk_count(slot_count) as usize * 32).div_ceil(4096) * 4096;
    for (i, leaf) in merkle_leaves(&slots).iter().enumerate() {
        file[trailer + i * 32..][..32].copy_from_slice(leaf);
    }
    let mut h = header(&file);
    h.state_root = merkle_root(&slots);
    h.header_crc32 = header_crc32(&h);
    file[..128].copy_from_slice(nc_abi::bytemuck::bytes_of(&h));
    validate_bytes(&file).expect("a resealed image is valid");
    std::fs::write(path, file).unwrap();
}

fn alter_slot(path: &Path, slot: u32, byte: usize) {
    alter(path, |file| file[4096 + slot as usize * 64 + byte] ^= 1);
}

fn flip(path: &Path, at: usize) {
    let mut bytes = std::fs::read(path).unwrap();
    bytes[at] ^= 1;
    std::fs::write(path, bytes).unwrap();
}

/// Every file below a directory but the empty locks.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut all = BTreeMap::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            all.extend(files(&path));
        } else if !["command.lock", "lock"].contains(&path.file_name().unwrap().to_str().unwrap()) {
            let bytes = std::fs::read(&path).unwrap();
            all.insert(path, bytes);
        }
    }
    all
}

// @spec NC-GYM-CARD-PROOF-216, NC-GYM-CARD-PROOF-217, NC-GYM-CARD-PROOF-219, NC-GYM-CARD-PROOF-221, NC-GYM-CARD-RULES-WIRE-059, NC-GYM-CARD-RULES-WIRE-122
#[test]
fn a_finished_run_of_a_clean_and_of_a_hostile_stream_agrees_with_the_oracle_at_every_barrier() {
    for fixture in ["short", "hostile-short"] {
        let dir = finished(&format!("agrees-{fixture}"), fixture);
        let e = compare_epochs(&dir, "all");
        assert_eq!(e.code, 0, "{}", e.text);
        // Every barrier the run committed, each once: `epochs.tsv` of an uninterrupted run has one line for each.
        let lines = std::fs::read_to_string(dir.join("epochs.tsv")).unwrap();
        let ids: Vec<&str> = lines.lines().filter(|l| l.starts_with("epoch")).map(|l| l.split('\t').nth(3).unwrap()).collect();
        assert!(if fixture == "short" { ids.len() == 9 } else { !ids.is_empty() }, "{lines}");
        assert!(e.text.contains(&format!("epochs compared: {}   ({})", ids.len(), ids.join(", "))), "{}", e.text);
    }
}

// @spec NC-GYM-CARD-PROOF-220, NC-GYM-CARD-PROOF-472, NC-GYM-CARD-PROOF-473
#[test]
fn the_epochs_option_selects_what_is_compared_and_the_last_barrier_is_the_default() {
    let dir = finished("selection", "short");
    let e = card_year(&["compare", dir.to_str().unwrap()]);
    assert!(e.code == 0 && e.text.contains("epochs compared: 1   (9)"), "{}", e.text);
    let e = compare_epochs(&dir, "5,3");
    assert!(e.code == 0 && e.text.contains("epochs compared: 2   (3, 5)"), "{}", e.text);
    assert_eq!(compare_epochs(&dir, "3,10").code, 64);
}

// @spec NC-GYM-CARD-PROOF-230, NC-GYM-CARD-PROOF-224, NC-GYM-CARD-PROOF-226
#[test]
fn a_byte_changed_in_a_slot_of_a_kept_and_resealed_image_is_reported_at_that_slot() {
    let dir = finished("slot", "short");
    alter_slot(&kept(&dir, 4), SHORT_LEDGER_0 + 7, 8);
    alter_slot(&kept(&dir, 6), 0, 63);
    let e = compare_epochs(&dir, "all");
    assert_eq!(e.code, 1, "{}", e.text);
    let first = format!("slot {}, LEDGER, account 7", SHORT_LEDGER_0 + 7);
    assert!(e.text.lines().any(|l| l.starts_with("epoch 4 (record ") && l.ends_with(&first)), "{}", e.text);
    assert!(e.text.contains("field      confirmed_holds   bytes 8..16"), "{}", e.text);
    assert!(!e.text.contains("epoch 6"), "{}", e.text);
}

// @spec NC-GYM-CARD-PROOF-477, NC-GYM-CARD-PROOF-229
#[test]
fn a_byte_changed_in_a_record_of_a_finished_sink_is_reported_at_that_record() {
    for (file, words) in [("egress.bin", "egress, record 2, from ingress record "), ("dlq.bin", "dead letters, record 2, from ingress record ")] {
        let dir = finished(&format!("sink-{file}"), "hostile-short");
        flip(&dir.join(file), 2 * 128 + 24);
        let e = compare_epochs(&dir, "last");
        assert!(e.code == 1 && e.text.contains(words), "{file}: {} {}", e.code, e.text);
    }
}

// @spec NC-GYM-CARD-PROOF-475
#[test]
fn the_kept_image_is_taken_before_the_savepoint_pair() {
    let dir = finished("order", "short");
    alter_slot(&kept(&dir, 9), 1, 63);
    let e = compare_epochs(&dir, "9");
    assert!(e.code == 1 && e.text.contains("slot 1, AUTH, account 0"), "{}", e.text);
    // Without it the pair is: a change in the pair's image of the epoch shows, which one made again would not have.
    std::fs::remove_file(kept(&dir, 9)).unwrap();
    assert_eq!(compare_epochs(&dir, "9").code, 0);
    for name in ["sp.a", "sp.b"] {
        if header(&std::fs::read(dir.join(name)).unwrap()).epoch_id == 9 {
            alter_slot(&dir.join(name), 2, 63);
        }
    }
    let e = compare_epochs(&dir, "9");
    assert!(e.code == 1 && e.text.contains("slot 2, AUTH, account 1"), "{}", e.text);
}

// @spec NC-GYM-CARD-PROOF-476
#[test]
fn a_kept_file_that_is_damaged_or_of_another_epoch_fails_the_comparison_and_is_named() {
    let dir = finished("bad-image", "short");
    flip(&kept(&dir, 9), 5000);
    let e = compare_epochs(&dir, "9");
    assert!(e.code == 1 && e.text.contains("epoch-9.img"), "{}", e.text);
    std::fs::copy(kept(&dir, 8), kept(&dir, 9)).unwrap();
    let e = compare_epochs(&dir, "9");
    assert!(e.code == 1 && e.text.contains("epoch-9.img"), "{}", e.text);
}

// @spec NC-GYM-CARD-PROOF-222
#[test]
fn an_image_that_was_not_kept_is_made_in_a_scratch_directory_and_the_run_stays_as_it_was() {
    let dir = finished("remade", "short");
    std::fs::remove_dir_all(dir.join("images")).unwrap();
    let before = files(&dir);
    let e = compare_epochs(&dir, "all");
    assert!(e.code == 0 && e.text.contains("epochs compared: 9 "), "{}", e.text);
    assert!(files(&dir) == before, "compare changed the run directory");
}

// @spec NC-GYM-CARD-PROOF-471, NC-GYM-CARD-PROOF-474
#[test]
fn an_epoch_without_an_epoch_line_ends_with_2_and_is_named() {
    let dir = finished("not-committed", "short");
    let path = dir.join("epochs.tsv");
    let lines = std::fs::read_to_string(&path).unwrap();
    let without: String = lines.lines().filter(|l| l.split('\t').nth(3) != Some("9") || !l.starts_with("epoch")).map(|l| format!("{l}\n")).collect();
    assert_ne!(lines, without);
    std::fs::write(&path, without).unwrap();
    let e = compare_epochs(&dir, "8,9");
    assert!(e.code == 2 && e.text.contains("epoch 9"), "{}: {}", e.code, e.text);
}

/// Bytes of the savepoint images, whole or in part, below a directory that may vanish meanwhile.
fn image_bytes(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    let size = |e: std::fs::DirEntry| {
        let name = e.file_name().into_string().unwrap();
        match e.metadata() {
            Ok(m) if m.is_dir() => image_bytes(&e.path()),
            Ok(m) if name.starts_with("sp.") || name.ends_with(".img") => m.len(),
            _ => 0,
        }
    };
    entries.flatten().map(size).sum()
}

// The size is read all the while from outside, between two hand-overs too.
// @spec NC-GYM-CARD-PROOF-730
#[test]
fn the_scratch_directory_never_holds_more_bytes_of_images_than_two_have() {
    let dir = finished("bound", "golden");
    let one = std::fs::metadata(dir.join("sp.a")).unwrap().len();
    std::fs::remove_dir_all(dir.join("images")).unwrap();
    let mut child = Command::new(EXE).args(["compare", dir.to_str().unwrap(), "--epochs", "all"]).stdout(std::process::Stdio::piped()).spawn().unwrap();
    let mut most = 0;
    while child.try_wait().unwrap().is_none() {
        most = most.max(image_bytes(&dir.join("compare.tmp")));
    }
    let o = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&o.stdout);
    assert!(o.status.success() && text.contains("epochs compared: 32 "), "{text}");
    assert!(most >= one && most <= 2 * one, "{most} bytes, an image has {one}");
}

// @spec NC-GYM-CARD-PROOF-731
#[test]
fn only_the_epochs_without_an_image_are_taken_from_the_second_run() {
    let dir = finished("some-missing", "short");
    for epoch in [2, 5] {
        std::fs::remove_file(kept(&dir, epoch)).unwrap();
    }
    let e = compare_epochs(&dir, "all");
    assert!(e.code == 0 && e.text.contains("epochs compared: 9 "), "{}", e.text);
    // The second run would have the right image of epoch 6.
    alter_slot(&kept(&dir, 6), 1, 63);
    let e = compare_epochs(&dir, "all");
    assert!(e.code == 1 && e.text.contains("slot 1, AUTH, account 0") && e.text.contains("epoch 6 (record "), "{}", e.text);
}

/// The file of the pair that holds an epoch.
fn pair_file(dir: &Path, epoch: u64) -> PathBuf {
    let holds = |p: &PathBuf| header(&std::fs::read(p).unwrap()).epoch_id == epoch;
    ["sp.a", "sp.b"].map(|n| dir.join(n)).into_iter().find(holds).unwrap()
}

// @spec NC-GYM-CARD-PROOF-732
#[test]
fn a_run_whose_final_state_is_lost_does_not_pass_although_every_image_can_be_made_again() {
    for (name, epochs, compared) in [("torn", "all", "9 "), ("gone", "last", "1   (9)"), ("newer-torn", "3", "1   (3)")] {
        let dir = finished(&format!("lost-{name}"), "short");
        std::fs::remove_dir_all(dir.join("images")).unwrap();
        match name {
            "torn" => ["sp.a", "sp.b"].iter().for_each(|n| flip(&dir.join(n), 5000)),
            "gone" => ["sp.a", "sp.b"].iter().for_each(|n| std::fs::remove_file(dir.join(n)).unwrap()),
            _ => flip(&pair_file(&dir, 9), 5000),
        }
        let o = Command::new(EXE).args(["compare", dir.to_str().unwrap(), "--epochs", epochs]).output().unwrap();
        let text = String::from_utf8_lossy(&o.stdout);
        assert_eq!(o.status.code(), Some(1), "{name}: {text}");
        assert!(text.contains(&format!("epochs compared: {compared}")), "{name}: {text}");
        assert!(text.lines().any(|l| l.contains("no valid image of epoch 9")), "{name}: {text}");
    }
}

// @spec NC-GYM-CARD-PROOF-732
#[test]
fn a_run_that_still_holds_its_final_state_somewhere_is_printed_as_a_sound_one() {
    let dir = finished("held", "short");
    let sound = compare_epochs(&dir, "all");
    let expected = "epochs compared: 9   (1, 2, 3, 4, 5, 6, 7, 8, 9)\negress and dead letters are equal over their whole length\n";
    assert_eq!((sound.code, sound.text.as_str()), (0, expected));
    // The older file of the pair is torn: the newer holds epoch 9.
    flip(&pair_file(&dir, 8), 5000);
    std::fs::remove_file(kept(&dir, 9)).unwrap();
    assert_eq!(compare_epochs(&dir, "all").text, expected);
    // Only the kept image holds it.
    std::fs::copy(pair_file(&dir, 9), kept(&dir, 9)).unwrap();
    flip(&pair_file(&dir, 9), 5000);
    let e = compare_epochs(&dir, "all");
    assert_eq!((e.code, e.text.as_str()), (0, expected));
}

// @spec NC-GYM-CARD-PROOF-735
#[test]
fn a_header_changed_in_a_resealed_image_or_in_epochs_tsv_is_reported_by_epoch_and_field() {
    let dir = finished("header", "short");
    alter(&kept(&dir, 4), |file| file[96..104].fill(0));
    let e = compare_epochs(&dir, "all");
    assert!(e.code == 1 && e.text.contains("epoch 4: barrier_timestamp_ns"), "{}", e.text);

    let dir = finished("header-line", "short");
    let path = dir.join("epochs.tsv");
    let zeroed = |l: &str| match l.rsplit_once('\t') {
        // The magic, which no other field of the line repeats.
        Some((rest, header)) if l.starts_with("epoch") => format!("{rest}\t{}{}\n", "0".repeat(16), &header[16..]),
        _ => format!("{l}\n"),
    };
    let whole = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, whole.lines().map(zeroed).collect::<String>()).unwrap();
    let e = compare_epochs(&dir, "all");
    assert!(e.code == 1 && e.text.contains("epoch 1: magic"), "{}: {}", e.code, e.text);
    // A line that disagrees with its own header is evidence of nothing.
    std::fs::write(&path, whole.replace("epoch\tclosed\t0\t9\t", "epoch\tclosed\t0\t1\t")).unwrap();
    let e = compare_epochs(&dir, "8");
    assert!(e.code == 65 && e.text.contains("CARD-E-EVIDENCE"), "{}: {}", e.code, e.text);
}

// @spec NC-GYM-CARD-PROOF-733, NC-GYM-CARD-PROOF-734
#[test]
fn the_scratch_directory_a_killed_comparison_left_is_removed_also_when_none_is_needed() {
    let dir = finished("leftover", "short");
    for images in [true, false] {
        if !images {
            std::fs::remove_dir_all(dir.join("images")).unwrap();
        }
        std::fs::create_dir_all(dir.join("compare.tmp/images")).unwrap();
        std::fs::write(dir.join("compare.tmp/images/epoch-1.img"), [7; 5000]).unwrap();
        std::fs::write(dir.join("compare.tmp/sp.a"), [7; 5000]).unwrap();
        let e = compare_epochs(&dir, "all");
        assert_eq!(e.code, 0, "{}", e.text);
        assert!(!dir.join("compare.tmp").exists());
    }
}

// ---- the inputs, refused through `run::check_inputs` ----

// @spec NC-GYM-CARD-PROOF-533
#[test]
fn an_ingress_that_is_not_the_manifests_is_refused_before_anything_else_is_read() {
    let dir = finished("ingress", "short");
    flip(&dir.join("ingress.bin"), 24);
    // A file that would be refused if it were read first.
    std::fs::write(dir.join("epochs.tsv"), "format 9\n").unwrap();
    let e = card_year(&["compare", dir.to_str().unwrap()]);
    assert_eq!(e.code, 65, "{}", e.text);
    assert!(e.text.lines().last().unwrap().contains("CARD-E-INGRESS-MISMATCH"), "{}", e.text);
}

// @spec NC-GYM-CARD-PROOF-534
#[test]
fn a_directory_that_does_not_exist_is_refused_with_66_and_not_created() {
    let dir = scratch("absent");
    let e = card_year(&["compare", dir.to_str().unwrap()]);
    assert_eq!(e.code, 66, "{}", e.text);
    assert!(e.text.contains("NC-E-INPUT-MISSING"), "{}", e.text);
    assert!(!dir.exists());
}

// ---- the images, refused through `proof::image` ----

// @spec NC-GYM-CARD-PROOF-536
#[test]
fn an_image_with_another_profile_or_slot_count_is_refused_as_foreign() {
    let dir = finished("foreign", "short");
    let path = kept(&dir, 9);
    let h = header(&std::fs::read(&path).unwrap());
    assert_eq!((h.slot_count, h.profile_id), (SHORT_SLOTS, PROFILE_ID));
    let commit = CommitHeader {
        epoch_id: 9,
        ingress_record_offset: h.ingress_record_offset,
        egress_record_offset: h.egress_record_offset,
        dlq_record_offset: h.dlq_record_offset,
        barrier_timestamp_ns: h.barrier_timestamp_ns,
        slab_write_offset: 0,
    };
    for (slots, profile) in [(SHORT_SLOTS + 1, PROFILE_ID), (SHORT_SLOTS, PROFILE_ID + 1)] {
        std::fs::write(&path, image(&StateTable::new(slots), profile, &commit)).unwrap();
        let e = compare_epochs(&dir, "9");
        assert_eq!(e.code, 65, "{}", e.text);
        assert!(e.text.contains("CARD-E-IMAGE-FOREIGN"), "{}", e.text);
    }
}

// @spec NC-GYM-CARD-PROOF-537
#[test]
fn an_image_with_another_run_tag_is_refused_as_foreign() {
    let dir = finished("other-tag", "short");
    alter(&kept(&dir, 9), |file| file[4096..4104].copy_from_slice(&0x1234_5678u64.to_le_bytes()));
    let e = compare_epochs(&dir, "9");
    assert_eq!(e.code, 65, "{}", e.text);
    assert!(e.text.contains("CARD-E-IMAGE-FOREIGN"), "{}", e.text);
}

// @spec NC-GYM-CARD-PROOF-538
#[test]
fn an_image_without_a_run_tag_is_accepted_with_a_line_that_says_so_and_then_compared() {
    let dir = finished("no-tag", "short");
    alter(&kept(&dir, 9), |file| file[4096..4104].fill(0));
    let e = compare_epochs(&dir, "9");
    assert!(e.text.contains("no run tag"), "{}", e.text);
    // The run had handled TICKs, so the oracle expects the tag.
    assert!(e.code == 1 && e.text.contains("field      run_tag   bytes 0..8"), "{}: {}", e.code, e.text);
}

// @spec NC-GYM-CARD-PROOF-017
#[test]
fn compare_is_refused_while_another_command_works_on_the_directory() {
    let dir = finished("locked", "short");
    let lock = std::fs::File::create(dir.join("command.lock")).unwrap();
    lock.lock().unwrap();
    assert_eq!(card_year(&["compare", dir.to_str().unwrap()]).code, 75);
    // Unlocked, not only closed: a process that another test of this binary is starting holds a copy of the
    // handle until it runs its own program, and a lock lasts as long as any copy of its handle (BREAKS B-016).
    lock.unlock().unwrap();
    drop(lock);
    assert_eq!(card_year(&["compare", dir.to_str().unwrap()]).code, 0);
}

// ---- the suite ----

// @spec NC-GYM-CARD-PROOF-231
#[test]
fn the_oracle_agrees_with_the_engine_at_every_barrier_of_the_fast_tier() {
    let scratch = scratch("suite");
    std::fs::create_dir_all(&scratch).unwrap();
    let report = compare::oracle(&SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch, case: None }).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!((report.cases_passed, report.cases_failed), (50 + 2 + 28 + 3 + 17 + 33 + 2 + 2 + 42 + 2, 0));
    for name in ["short", "hostile-short", "golden", "hostile", "dense", "expiry", "hostile-expiry", "limits", "hostile-limits"] {
        assert!(report.notes.iter().any(|n| n.starts_with(&format!("{name}: "))), "{name}: {:?}", report.notes);
    }
    // Every barrier, not only the last: `short` has 9.
    assert!(report.notes.iter().any(|n| n.starts_with("short: 9 epochs compared")), "{:?}", report.notes);
}

// @spec NC-GYM-CARD-PROOF-524
#[test]
fn attack_oracle_runs_the_one_case_it_is_told_and_refuses_an_unknown_one() {
    let dir = scratch("one-case");
    std::fs::create_dir_all(&dir).unwrap();
    let attack = |case: &str| {
        let o = Command::new(EXE).current_dir(&dir).args(["attack", "oracle", "--scale", "fast", "--case", case]).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        Ended { code: o.status.code().expect("an exit code"), text }
    };
    let e = attack("short");
    assert_eq!(e.code, 0, "{}", e.text);
    assert!(e.text.contains("cases: 1 passed, 0 failed") && e.text.contains("short: 9 epochs compared"), "{}", e.text);
    assert!(!e.text.contains("hostile-short"), "{}", e.text);
    let e = attack("no-such-case");
    assert!(e.code == 64 && e.text.contains("no-such-case"), "{}: {}", e.code, e.text);
}

/// Runs one case of `attack oracle` at a scale; its report.
fn case_at(scale: Scale, id: &str) -> nc_gym_card::proof::SuiteReport {
    let scratch = scratch(&format!("{}-{id}", scale.name()));
    std::fs::create_dir_all(&scratch).unwrap();
    compare::oracle(&SuiteContext { scale, binary: EXE.into(), scratch, case: Some(id.into()) }).expect("a case of the suite")
}

// @spec NC-GYM-CARD-PROOF-927, NC-GYM-CARD-PROOF-932, NC-GYM-CARD-PROOF-933
#[test]
#[ignore = "takes long in a debug build; run with --release"]
fn scale_release_january_under_another_seed_agrees_with_the_oracle_at_its_32_savepoints() {
    let report = case_at(Scale::Release, "slice-seed-9001");
    assert!(report.passed(), "{}", report.render());
    assert!(report.notes.iter().any(|n| n == "slice-seed-9001: 32 epochs compared"), "{:?}", report.notes);
}

// The 32 images of the month take over 500 MB together. A program that keeps them, those of either run, does not fit.
// @spec NC-GYM-CARD-PROOF-930
#[test]
#[ignore = "takes long in a debug build; run with --release"]
fn scale_release_a_month_is_compared_at_every_savepoint_within_900_mb_of_address_space() {
    let dir = scratch("bounded");
    std::fs::create_dir_all(&dir).unwrap();
    let case = ["attack", "oracle", "--scale", "release", "--case", "slice-seed-9001"];
    let o = Command::new("prlimit").arg("--as=900000000").arg(EXE).args(case).current_dir(&dir).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert_eq!(o.status.code(), Some(0), "{text}");
    assert!(text.contains("slice-seed-9001: 32 epochs compared"), "{text}");
}

// @spec NC-GYM-CARD-PROOF-925, NC-GYM-CARD-PROOF-932, NC-GYM-CARD-PROOF-933
#[test]
#[ignore = "takes long; run with --release"]
fn scale_long_the_year_agrees_with_the_oracle_at_its_367_savepoints() {
    let report = case_at(Scale::Long, "year");
    assert!(report.passed(), "{}", report.render());
    assert!(report.notes.iter().any(|n| n == "year: 367 epochs compared"), "{:?}", report.notes);
}

// ---- payments at their edges, through the program a user runs ----

/// Runs one case of `attack oracle` over the binary and returns its report.
fn edge_case(id: &str) -> nc_gym_card::proof::SuiteReport {
    let scratch = scratch(&format!("edge-{id}"));
    std::fs::create_dir_all(&scratch).unwrap();
    compare::oracle(&SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch, case: Some(id.into()) }).expect("a case of the suite")
}

fn edge_case_passes(id: &str) {
    let report = edge_case(id);
    assert!(report.passed(), "{}", report.render());
    assert_eq!((report.cases_passed, report.cases_failed), (1, 0));
}

/// Tests of their own names, so that a defect planted in the pipeline names the case that finds it.
macro_rules! edge_cases {
    ($($(#[$attribute:meta])* $name:ident: $id:literal;)*) => {
        $(
            #[test]
            $(#[$attribute])*
            fn $name() {
                edge_case_passes($id);
            }
        )*
    };
}

// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-608, NC-GYM-CARD-PROOF-611, NC-GYM-CARD-PROOF-662
edge_cases! {
    payment_case_p0_holds_of_the_program_a_user_runs: "P0";
    payment_case_p1_holds_of_the_program_a_user_runs: "P1";
    payment_case_p2_holds_of_the_program_a_user_runs: "P2";
    payment_case_p3_holds_of_the_program_a_user_runs: "P3";
    payment_case_p4_holds_of_the_program_a_user_runs: "P4";
    payment_case_p5_holds_of_the_program_a_user_runs: "P5";
    payment_case_p6_holds_of_the_program_a_user_runs: "P6";
    payment_case_p7_holds_of_the_program_a_user_runs: "P7";
    payment_case_p8_holds_of_the_program_a_user_runs: "P8";
    payment_case_p9_holds_of_the_program_a_user_runs: "P9";
    payment_case_p10_holds_of_the_program_a_user_runs: "P10";
    payment_case_p11_holds_of_the_program_a_user_runs: "P11";
    payment_case_p12_holds_of_the_program_a_user_runs: "P12";
    payment_case_p13_holds_of_the_program_a_user_runs: "P13";
    payment_case_p14_holds_of_the_program_a_user_runs: "P14";
    payment_case_p15_holds_of_the_program_a_user_runs: "P15";
    payment_case_p16_holds_of_the_program_a_user_runs: "P16";
    payment_case_p17_holds_of_the_program_a_user_runs: "P17";
    payment_case_p18_holds_of_the_program_a_user_runs: "P18";
    payment_case_p19_holds_of_the_program_a_user_runs: "P19";
    payment_case_p20_holds_of_the_program_a_user_runs: "P20";
    payment_case_p21_holds_of_the_program_a_user_runs: "P21";
}

// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-609, NC-GYM-CARD-PROOF-610
edge_cases! {
    p1_with_a_rejected_payment_number_65535: "P1-number-65535";
    p1_with_a_rejected_payment_account_slot_2: "P1-account-slot-2";
    p1_with_a_rejected_payment_domain_1: "P1-domain-1";
    p1_with_a_rejected_payment_statement_slot: "P1-statement-slot";
    p1_with_a_rejected_payment_auth_slot: "P1-auth-slot";
    p1_with_a_rejected_payment_byte_70: "P1-byte-70";
    p1_with_a_rejected_payment_byte_127: "P1-byte-127";
    p1_with_a_rejected_payment_amount_0: "P1-amount-0";
    p1_with_a_rejected_payment_amount_minus_1: "P1-amount-minus-1";
    p1_with_a_rejected_payment_amount_100000000: "P1-amount-100000000";
    p1_with_a_rejected_payment_secondary_1: "P1-secondary-1";
    p1_with_a_rejected_payment_before_the_opening_day: "P1-before-the-opening-day";
    p1_with_a_rejected_payment_at_the_end: "P1-at-the-end";
    p1_with_a_rejected_payment_without_crc: "P1-without-crc";
    p1_at_rules_version_1_has_its_payment_rejected: "P1-at-version-1";
}

// @spec NC-GYM-CARD-PROOF-612, NC-GYM-CARD-PROOF-613, NC-GYM-CARD-PROOF-614, NC-GYM-CARD-PROOF-616, NC-GYM-CARD-PROOF-649, NC-GYM-CARD-PROOF-650
edge_cases! {
    the_calendar_is_run_and_marked_right: "calendar";
    golden_runs_alike_under_both_rules_versions: "golden-versions";
    p0_runs_alike_under_both_rules_versions: "P0-versions";
    the_two_sides_of_the_tick_differ_in_the_mark_alone: "P1-and-P2";
}

// @spec NC-GYM-CARD-PROOF-1069, NC-GYM-CARD-PROOF-1070
edge_cases! {
    fee_case_f0_holds_of_the_program_a_user_runs: "F0";
    fee_case_f2_holds_of_the_program_a_user_runs: "F2";
    fee_case_f3_holds_of_the_program_a_user_runs: "F3";
    fee_case_f4_holds_of_the_program_a_user_runs: "F4";
    fee_case_f5_holds_of_the_program_a_user_runs: "F5";
    fee_case_f6_holds_of_the_program_a_user_runs: "F6";
    fee_case_f7_holds_of_the_program_a_user_runs: "F7";
    fee_case_f7_without_payment_holds_of_the_program_a_user_runs: "F7-without-payment";
    fee_case_f8_holds_of_the_program_a_user_runs: "F8";
    fee_case_f9_holds_of_the_program_a_user_runs: "F9";
    fee_case_f9_at_midnight_holds_of_the_program_a_user_runs: "F9-at-midnight";
    fee_case_f10_2027_holds_of_the_program_a_user_runs: "F10-2027";
    fee_case_f10_2028_holds_of_the_program_a_user_runs: "F10-2028";
    fee_case_f11_holds_of_the_program_a_user_runs: "F11";
    fee_case_f12_holds_of_the_program_a_user_runs: "F12";
    fee_case_f13_holds_of_the_program_a_user_runs: "F13";
    fee_case_f14_holds_of_the_program_a_user_runs: "F14";
    fee_case_f15_holds_of_the_program_a_user_runs: "F15";
    fee_case_f16_holds_of_the_program_a_user_runs: "F16";
    fee_case_f17_holds_of_the_program_a_user_runs: "F17";
    fee_case_f18_holds_of_the_program_a_user_runs: "F18";
    fee_case_f19_holds_of_the_program_a_user_runs: "F19";
    fee_case_f20_holds_of_the_program_a_user_runs: "F20";
    fee_case_f21_holds_of_the_program_a_user_runs: "F21";
    fee_case_f22_holds_of_the_program_a_user_runs: "F22";
    fee_case_f22_without_fees_holds_of_the_program_a_user_runs: "F22-without-fees";
    fee_case_wide_minimum_holds_of_the_program_a_user_runs: "wide-minimum";
    fee_case_wide_amount_holds_of_the_program_a_user_runs: "wide-amount";
}

// @spec NC-GYM-CARD-PROOF-1077, NC-GYM-CARD-PROOF-1078, NC-GYM-CARD-PROOF-1079, NC-GYM-CARD-PROOF-1081
edge_cases! {
    the_calendar_is_charged_right_at_rules_version_3: "calendar-fees";
    f8_runs_alike_under_the_rules_versions_2_and_3: "F8-versions-2-3";
    p0_runs_alike_under_the_rules_versions_2_and_3_without_fees: "P0-versions-2-3";
}

// @spec NC-GYM-CARD-PROOF-1180, NC-GYM-CARD-PROOF-1181, NC-GYM-CARD-PROOF-1184, NC-GYM-CARD-PROOF-1185
edge_cases! {
    overtaken_case_t1_holds_of_the_program_a_user_runs: "T1";
    overtaken_case_t2_holds_of_the_program_a_user_runs: "T2";
    overtaken_case_t3a_holds_of_the_program_a_user_runs: "T3a";
    overtaken_case_t3b_holds_of_the_program_a_user_runs: "T3b";
    overtaken_case_t4_holds_of_the_program_a_user_runs: "T4";
    overtaken_case_t5_holds_of_the_program_a_user_runs: "T5";
    overtaken_case_t6a_holds_of_the_program_a_user_runs: "T6a";
    overtaken_case_t6b_holds_of_the_program_a_user_runs: "T6b";
    overtaken_case_t7_holds_of_the_program_a_user_runs: "T7";
    overtaken_case_t8_holds_of_the_program_a_user_runs: "T8";
    overtaken_case_t9a_holds_of_the_program_a_user_runs: "T9a";
    overtaken_case_t9b_holds_of_the_program_a_user_runs: "T9b";
    overtaken_case_t10_holds_of_the_program_a_user_runs: "T10";
    overtaken_case_t11_holds_of_the_program_a_user_runs: "T11";
    overtaken_case_t12_holds_of_the_program_a_user_runs: "T12";
    overtaken_case_t13_holds_of_the_program_a_user_runs: "T13";
    overtaken_case_t14_holds_of_the_program_a_user_runs: "T14";
}

// @spec NC-GYM-CARD-PROOF-1204, NC-GYM-CARD-PROOF-1207, NC-GYM-CARD-PROOF-1208, NC-GYM-CARD-PROOF-1209, NC-GYM-CARD-PROOF-1210, NC-GYM-CARD-PROOF-1213, NC-GYM-CARD-PROOF-1236
edge_cases! {
    expiry_case_l1_holds_of_the_program_a_user_runs: "L1";
    expiry_case_l2_holds_of_the_program_a_user_runs: "L2";
    expiry_case_l3_holds_of_the_program_a_user_runs: "L3";
    expiry_case_l4_holds_of_the_program_a_user_runs: "L4";
    expiry_case_l5_holds_of_the_program_a_user_runs: "L5";
    expiry_case_l6_holds_of_the_program_a_user_runs: "L6";
    expiry_case_l7_holds_of_the_program_a_user_runs: "L7";
    expiry_case_l8_holds_of_the_program_a_user_runs: "L8";
    expiry_case_l9_holds_of_the_program_a_user_runs: "L9";
    expiry_case_l10_holds_of_the_program_a_user_runs: "L10";
    expiry_case_l11_holds_of_the_program_a_user_runs: "L11";
    expiry_case_l12_holds_of_the_program_a_user_runs: "L12";
    expiry_case_l13_holds_of_the_program_a_user_runs: "L13";
    expiry_case_l14_holds_of_the_program_a_user_runs: "L14";
    expiry_case_l15_holds_of_the_program_a_user_runs: "L15";
    expiry_case_l16_holds_of_the_program_a_user_runs: "L16";
    expiry_case_l17_holds_of_the_program_a_user_runs: "L17";
    expiry_case_l18_holds_of_the_program_a_user_runs: "L18";
    expiry_case_l19_holds_of_the_program_a_user_runs: "L19";
    expiry_case_l20_holds_of_the_program_a_user_runs: "L20";
    expiry_case_l21_holds_of_the_program_a_user_runs: "L21";
    expiry_case_l22_holds_of_the_program_a_user_runs: "L22";
    expiry_case_l23_holds_of_the_program_a_user_runs: "L23";
    expiry_case_l24_holds_of_the_program_a_user_runs: "L24";
    expiry_case_l25_holds_of_the_program_a_user_runs: "L25";
    expiry_case_l26_holds_of_the_program_a_user_runs: "L26";
    expiry_case_l27_holds_of_the_program_a_user_runs: "L27";
    expiry_case_l28_holds_of_the_program_a_user_runs: "L28";
    expiry_case_l29_holds_of_the_program_a_user_runs: "L29";
    expiry_case_l30_holds_of_the_program_a_user_runs: "L30";
    expiry_case_l31_holds_of_the_program_a_user_runs: "L31";
    expiry_case_l32_holds_of_the_program_a_user_runs: "L32";
    expiry_case_x1_holds_of_the_program_a_user_runs: "X1";
}

// @spec NC-GYM-CARD-PROOF-1214
edge_cases! {
    l1_runs_alike_under_the_rules_versions_3_and_4_with_a_term_that_outlasts_it: "L1-versions-3-4";
    f0_runs_alike_under_the_rules_versions_3_and_4_with_a_term_that_outlasts_it: "F0-versions-3-4";
}

// @spec NC-GYM-CARD-PROOF-1281, NC-GYM-CARD-PROOF-1282, NC-GYM-CARD-PROOF-1284, NC-GYM-CARD-PROOF-1285, NC-GYM-CARD-PROOF-1286
edge_cases! {
    limit_case_k1_holds_of_the_program_a_user_runs: "K1";
    limit_case_k2_holds_of_the_program_a_user_runs: "K2";
    limit_case_k3_holds_of_the_program_a_user_runs: "K3";
    limit_case_k4_holds_of_the_program_a_user_runs: "K4";
    limit_case_k5_holds_of_the_program_a_user_runs: "K5";
    limit_case_k6_holds_of_the_program_a_user_runs: "K6";
    limit_case_k7_holds_of_the_program_a_user_runs: "K7";
    limit_case_k8_holds_of_the_program_a_user_runs: "K8";
    limit_case_k9_holds_of_the_program_a_user_runs: "K9";
    limit_case_k10_holds_of_the_program_a_user_runs: "K10";
    limit_case_k11_holds_of_the_program_a_user_runs: "K11";
    limit_case_k12_holds_of_the_program_a_user_runs: "K12";
    limit_case_k13_holds_of_the_program_a_user_runs: "K13";
    limit_case_k14_holds_of_the_program_a_user_runs: "K14";
    limit_case_k15_holds_of_the_program_a_user_runs: "K15";
    limit_case_k16_holds_of_the_program_a_user_runs: "K16";
    limit_case_k17_holds_of_the_program_a_user_runs: "K17";
    limit_case_k18_holds_of_the_program_a_user_runs: "K18";
    limit_case_k19_holds_of_the_program_a_user_runs: "K19";
    limit_case_k20_holds_of_the_program_a_user_runs: "K20";
    limit_case_k21_holds_of_the_program_a_user_runs: "K21";
    limit_case_k22_holds_of_the_program_a_user_runs: "K22";
    limit_case_k23_holds_of_the_program_a_user_runs: "K23";
    limit_case_k24_holds_of_the_program_a_user_runs: "K24";
    limit_case_k25_holds_of_the_program_a_user_runs: "K25";
    limit_case_k26_holds_of_the_program_a_user_runs: "K26";
    limit_case_k27_holds_of_the_program_a_user_runs: "K27";
    limit_case_k28_holds_of_the_program_a_user_runs: "K28";
    limit_case_k29_holds_of_the_program_a_user_runs: "K29";
    limit_case_k30_holds_of_the_program_a_user_runs: "K30";
    limit_case_k31_holds_of_the_program_a_user_runs: "K31";
    limit_case_k32_holds_of_the_program_a_user_runs: "K32";
    limit_case_k33_holds_of_the_program_a_user_runs: "K33";
    limit_case_y1_holds_of_the_program_a_user_runs: "Y1";
    limit_case_y5_holds_of_the_program_a_user_runs: "Y5";
    limit_case_y6_holds_of_the_program_a_user_runs: "Y6";
    limit_case_y7_holds_of_the_program_a_user_runs: "Y7";
    limit_case_y8_holds_of_the_program_a_user_runs: "Y8";
    limit_case_y9_holds_of_the_program_a_user_runs: "Y9";
    limit_case_y12_holds_of_the_program_a_user_runs: "Y12";
    limit_case_y13_holds_of_the_program_a_user_runs: "Y13";
    limit_case_y16_holds_of_the_program_a_user_runs: "Y16";
}

// @spec NC-GYM-CARD-PROOF-1289
edge_cases! {
    expiry_runs_alike_under_the_rules_versions_4_and_5: "expiry-versions-4-5";
    l1_runs_alike_under_the_rules_versions_4_and_5: "L1-versions-4-5";
}

// @spec NC-GYM-CARD-PROOF-603
#[test]
fn the_oracle_agrees_with_the_engine_at_every_barrier_of_the_streams_with_payments() {
    for id in ["payments", "hostile-payments"] {
        edge_case_passes(id);
    }
}

// @spec NC-GYM-CARD-PROOF-1083
#[test]
fn the_oracle_agrees_with_the_engine_at_every_barrier_of_the_streams_with_late_fees() {
    // The CHECKPOINTs the oracle accepts, one behind each day of `fees` and the first of all.
    for id in ["fees", "hostile-fees"] {
        let stream = nc_gym_card::proof::fixtures::Stream::load(id, &scratch(&format!("barriers-of-{id}"))).unwrap();
        let mut model = nc_gym_card::proof::predict::model(&stream.manifest).unwrap();
        let barriers = stream.records.iter().filter(|r| model.push(nc_gym_card::wire::record::to_bytes(r)).checkpoint).count();
        assert!(if id == "fees" { barriers == 366 } else { barriers >= 360 }, "{id}: {barriers}");
        let report = edge_case(id);
        assert!(report.passed(), "{}", report.render());
        assert!(report.notes.iter().any(|n| n == &format!("{id}: {barriers} epochs compared")), "{:?}", report.notes);
    }
}

/// The number of barriers is that of the CHECKPOINTs the stream has and the oracle accepts: one a day of the 70 days and the
/// first of all, less the one that the mutations take away.
// @spec NC-GYM-CARD-PROOF-1221, NC-GYM-CARD-PROOF-1222
#[test]
fn the_oracle_agrees_with_the_engine_at_every_barrier_of_the_streams_with_expiries() {
    for (scale, id, barriers) in [(Scale::Fast, "expiry", 71), (Scale::Fast, "hostile-expiry", 70), (Scale::Release, "hostile-expiry-clearing_after_expiry", 71)] {
        let report = case_at(scale, id);
        assert!(report.passed(), "{}", report.render());
        assert!(report.notes.iter().any(|n| n == &format!("{id}: {barriers} epochs compared")), "{:?}", report.notes);
    }
}

/// The number of barriers is that of the CHECKPOINTs the oracle accepts: of `limits` one a day of the 366 and the first of
/// all. A mutation may take one away.
// @spec NC-GYM-CARD-PROOF-1264, NC-GYM-CARD-PROOF-1265
#[test]
fn the_oracle_agrees_with_the_engine_at_every_barrier_of_the_streams_with_limits() {
    // The other six of the release scale are run by the suite at that scale.
    for (scale, id) in [(Scale::Fast, "limits"), (Scale::Fast, "hostile-limits"), (Scale::Release, "hostile-limits-request_repeated_after_limit")] {
        let stream = nc_gym_card::proof::fixtures::Stream::load(id, &scratch(&format!("barriers-of-{id}"))).unwrap();
        let mut model = nc_gym_card::proof::predict::model(&stream.manifest).unwrap();
        let barriers = stream.records.iter().filter(|r| model.push(nc_gym_card::wire::record::to_bytes(r)).checkpoint).count();
        assert!(if id == "limits" { barriers == 367 } else { barriers >= 360 }, "{id}: {barriers}");
        let report = case_at(scale, id);
        assert!(report.passed(), "{}", report.render());
        assert!(report.notes.iter().any(|n| n == &format!("{id}: {barriers} epochs compared")), "{:?}", report.notes);
    }
}

// @spec NC-GYM-CARD-PROOF-604
#[test]
fn the_release_scale_runs_the_streams_of_the_mutation_kinds_of_version_2() {
    let scratch = scratch("edge-release");
    std::fs::create_dir_all(&scratch).unwrap();
    let case = Some("hostile-payments-payment_flood".into());
    let report = compare::oracle(&SuiteContext { scale: Scale::Release, binary: EXE.into(), scratch, case }).expect("a case of the suite");
    assert!(report.passed(), "{}", report.render());
}

/// A program that writes its arguments to a log, does `before` and is then the real one; `after` follows a `run`.
fn logging(dir: &Path, before: &str, after: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dir).unwrap();
    let (script, log) = (dir.join("card-year.sh"), dir.join("log.txt"));
    let text = format!("#!/bin/bash\n{before}\n'{EXE}' \"$@\"\ncode=$?\n{after}\necho \"$code $*\" >> '{}'\nexit $code\n", log.display());
    std::fs::write(&script, text).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    script
}

/// Exit code and arguments of each command the program was asked for.
fn logged(dir: &Path) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(dir.join("log.txt")).unwrap_or_default();
    text.lines().map(|l| l.split(' ').map(str::to_owned).collect()).collect()
}

fn payment_case(id: &str) -> EdgeStream {
    payment_cases().into_iter().find(|c| c.id == id).unwrap().stream
}

// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-611, NC-GYM-CARD-PROOF-662
#[test]
fn a_case_runs_the_commands_a_user_runs_and_the_life_that_stops_at_the_due_test() {
    let has = |line: &[String], word: &str| line.iter().any(|w| w == word);
    for version in [1, 2] {
        let (dir, p0) = (scratch(&format!("commands-{version}")), payment_case("P0").at_version(version));
        let program = CardYear { binary: logging(&dir, "", ""), scratch: dir.join("runs") };
        let ran = program.pipeline("P0", &p0).unwrap();
        assert_eq!((ran.outputs.tables.len(), ran.outputs.egress.len(), ran.violations.len()), (61, 128, 0));
        assert!(ran.comparison.passed());
        let log = logged(&dir);
        assert!(log.len() == 1 && log[0][..2] == ["0", "run"], "{log:?}");
        assert!(has(&log[0], "--check-invariants") && has(&log[0], "--keep-images"), "{log:?}");

        std::fs::remove_file(dir.join("log.txt")).unwrap();
        let stopped = program.stopped("P0", &p0, 25).unwrap();
        let log = logged(&dir);
        assert!(log.len() == 2 && log[0][..2] == ["0", "life"] && log[1][..2] == ["0", "run"], "{log:?}");
        assert!(log[0].windows(2).any(|two| two == ["--stop-at-epoch", "25"]) && !has(&log[0], "--raw"), "{log:?}");
        assert!(!has(&log[1], "--fresh"), "{log:?}");
        assert_eq!(stopped.tables.into_iter().collect::<Vec<_>>(), [ran.outputs.tables.into_iter().next_back().unwrap()]);
        assert_eq!((stopped.egress, stopped.dlq), (ran.outputs.egress, ran.outputs.dlq));
    }
    let none = CardYear { binary: "no-such-binary".into(), scratch: scratch("commands-none") };
    let p0 = payment_case("P0").at_version(1);
    assert!(none.pipeline("P0", &p0).is_err() && none.stopped("P0", &p0, 25).is_err());
}

// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-611
#[test]
fn a_command_that_fails_is_an_error_of_the_case_and_never_a_result() {
    let p0 = payment_case("P0").at_version(1);
    for code in [1, 2, 70] {
        let dir = scratch(&format!("commands-failing-{code}"));
        let program = CardYear { binary: logging(&dir, "", &format!("code={code}")), scratch: dir.join("runs") };
        assert!(program.pipeline("P0", &p0).is_err() && program.stopped("P0", &p0, 25).is_err(), "exit {code}");
    }
}

// @spec NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-616, NC-GYM-CARD-PROOF-650
#[test]
fn an_image_that_is_missing_or_cannot_be_read_is_an_error_of_the_case() {
    let p0 = payment_case("P0");
    let damages = [("all", "rm \"$3\"/images/*"), ("one", "rm \"$(ls \"$3\"/images/* | head -n 1)\""), ("cut", "truncate -s 5000 \"$(ls \"$3\"/images/* | head -n 1)\"")];
    for (name, damage) in damages {
        let dir = scratch(&format!("images-{name}"));
        let program = CardYear { binary: logging(&dir, "", damage), scratch: dir.join("runs") };
        let e = program.pipeline("P0", &p0).err().unwrap_or_else(|| panic!("{name}: the run passes for whole"));
        assert!(e.message.contains("epoch 1"), "{name}: {e}");
    }
}

// The run that starts over ends with the same sinks and slots, so only where it began tells them apart.
// @spec NC-GYM-CARD-PROOF-611
#[test]
fn a_second_run_that_starts_over_is_an_error_of_the_stopped_case() {
    let dir = scratch("second-run-fresh");
    let program = CardYear { binary: logging(&dir, "[ \"$1\" = run ] && set -- \"$@\" --fresh", ""), scratch: dir.join("runs") };
    let e = program.stopped("P2", &payment_case("P2"), 25).err().expect("the second run started over");
    assert!(e.message.contains("epoch 25"), "{e}");
    let log = logged(&dir);
    assert!(log.len() == 2 && log[1][..2] == ["0", "run"] && log[1].last().unwrap() == "--fresh", "{log:?}");
}

/// A program that resumes the stream with this label from a savepoint of epoch 25 in which bits of one byte of LEDGER
/// slot 3 were turned over.
fn resuming_a_wrong_table(dir: &Path, stream: &EdgeStream, label: &str, byte: usize, bits: u8) -> PathBuf {
    let prepared = dir.join("prepared");
    // The same label gives the same manifest and so the same run tag.
    stream.write(&prepared, label).unwrap();
    let life = ["life", prepared.to_str().unwrap(), "--plan", "finish@3/b64/r4/v0+0,0,0x0000000000000000", "--stop-at-epoch", "25"];
    let e = card_year(&life);
    assert_eq!(e.code, 0, "{}", e.text);
    alter(&pair_file(&prepared, 25), |file| file[4096 + 3 * 64 + byte] ^= bits);
    // `life` keeps no images and the case wants one of every epoch, so a whole run gives those up to 25.
    let whole = dir.join("whole");
    stream.write(&whole, label).unwrap();
    assert_eq!(card_year(&["run", "--dir", whole.to_str().unwrap(), "--keep-images", "all"]).code, 0);
    std::fs::create_dir(prepared.join("images")).unwrap();
    for epoch in 1..=25 {
        let image = format!("images/epoch-{epoch}.img");
        std::fs::rename(whole.join(&image), prepared.join(&image)).unwrap();
    }
    let copy = format!("[ \"$1\" = run ] && cp -r '{0}'/images '{0}'/sp.* '{0}'/*.bin '{0}'/epochs.tsv \"$3\"", prepared.display());
    logging(dir, &copy, "")
}

/// Runs a payment case from a savepoint of epoch 25 in which one field of the LEDGER slot was changed.
fn from_a_wrong_table(name: &str, version: u32, byte: usize) -> Vec<String> {
    let (dir, stream) = (scratch(name), payment_case("P0").at_version(version));
    let program = CardYear { binary: resuming_a_wrong_table(&dir, &stream, "p0", byte, 4), scratch: dir.join("runs") };
    let ran = program.pipeline("P0", &stream).unwrap();
    assert!(!ran.comparison.passed(), "the oracle's table is another");
    ran.violations
}

// @spec NC-GYM-CARD-PROOF-662
#[test]
fn what_the_invariant_checker_reports_of_a_wrong_table_reaches_the_case() {
    // LEDGER posted_balance, which the statement and the approvals contradict.
    let violations = from_a_wrong_table("wrong-table-1", 1, 0);
    assert!(violations.iter().any(|v| v.starts_with('V') && v.contains("epoch 26")), "{violations:?}");
}

// @spec NC-GYM-CARD-PROOF-662
#[test]
fn what_the_invariant_checker_reports_of_a_wrong_payment_field_reaches_the_case() {
    // LEDGER cycle_payments, for which no payment stands in the stream.
    let violations = from_a_wrong_table("wrong-table-2", 2, 48);
    assert!(violations.iter().any(|v| v.starts_with('V') && v.contains("epoch 26")), "{violations:?}");
}

// @spec NC-GYM-CARD-PROOF-608
#[test]
fn the_twin_of_p8_with_one_cent_less_is_marked_by_the_program_a_user_runs() {
    let mut twin = payment_case("P8");
    let paid = twin.records.iter_mut().find(|r| r.category_code == 5).unwrap();
    paid.primary_value = 2_499;
    nc_gym_card::wire::record::reseal(paid);
    let dir = scratch("p8-twin");
    let ran = CardYear { binary: EXE.into(), scratch: dir }.pipeline("P8-twin", &twin).unwrap();
    let past_due = |epoch: u64| ran.outputs.tables[&epoch][3 * 64 + 56];
    assert_eq!((past_due(25), past_due(26)), (0, 1));
    assert!(ran.comparison.passed(), "{:?}", ran.comparison);
}

// ---- rules version 3 ----

/// The stream of a worked example of rules version 3.
fn worked_case(id: &str) -> EdgeStream {
    fee_cases().into_iter().chain(overtaken_cases()).find(|c| c.id == id).unwrap_or_else(|| panic!("no case {id}")).stream
}

/// The payment that comes late after the restart is taken without one as well. The suite `mutants` runs this test on a
/// `card.network` that decides from its own memory, where it has to pass as it does here.
// @spec NC-GYM-CARD-PROOF-1190
#[test]
fn the_overtaken_case_t8_without_a_stop_holds_of_the_program_a_user_runs() {
    let case = overtaken_cases().into_iter().find(|c| c.id == "T8").unwrap();
    let ran = CardYear { binary: EXE.into(), scratch: scratch("t8-without-a-stop") }.pipeline("T8", &case.stream).unwrap();
    assert!(ran.comparison.passed() && ran.comparison.sinks_whole == Some(true), "{:?}", ran.comparison.difference);
    assert_eq!((ran.comparison.compared.len(), ran.checked, &ran.violations), (ran.outputs.tables.len(), ran.outputs.tables.len(), &vec![]));
    assert_eq!(value_failures(&case, "pipeline", &ran.outputs), Vec::<String>::new());
    assert_eq!(savepoint_failures("pipeline", &ran.outputs), Vec::<String>::new());
}

/// The case L26 of the suite is also stopped and resumed, between the approval and the expiry. The suite `mutants` runs this
/// test on a settlement that lists the ends of terms in its own memory, where it has to pass as it does here.
// @spec NC-GYM-CARD-PROOF-1232
#[test]
fn the_expiry_case_l26_without_a_stop_holds_of_the_program_a_user_runs() {
    let case = expiry_cases().into_iter().find(|c| c.id == "L26").unwrap();
    let ran = CardYear { binary: EXE.into(), scratch: scratch("l26-without-a-stop") }.pipeline("L26", &case.stream).unwrap();
    assert!(ran.comparison.passed() && ran.comparison.sinks_whole == Some(true), "{:?}", ran.comparison.difference);
    assert_eq!((ran.comparison.compared.len(), ran.checked, &ran.violations), (ran.outputs.tables.len(), ran.outputs.tables.len(), &vec![]));
    assert_eq!(value_failures(&case, "pipeline", &ran.outputs), Vec::<String>::new());
}

/// The case Y1 of the suite is also stopped and resumed, between the counts of its cycle. The suite `mutants` runs this test on
/// a `card.limit` that counts in its own memory, where it has to pass as it does here.
// @spec NC-GYM-CARD-PROOF-1313
#[test]
fn the_limit_case_y1_without_a_stop_holds_of_the_program_a_user_runs() {
    let case = limit_cases().into_iter().find(|c| c.worked.id == "Y1").unwrap().worked;
    let ran = CardYear { binary: EXE.into(), scratch: scratch("y1-without-a-stop") }.pipeline("Y1", &case.stream).unwrap();
    assert!(ran.comparison.passed() && ran.comparison.sinks_whole == Some(true), "{:?}", ran.comparison.difference);
    assert_eq!((ran.comparison.compared.len(), ran.checked, &ran.violations), (ran.outputs.tables.len(), ran.outputs.tables.len(), &vec![]));
    assert_eq!(value_failures(&case, "pipeline", &ran.outputs), Vec::<String>::new());
}

/// A finished run of a stream in a directory of its own, every image kept.
fn finished_run(name: &str, stream: &EdgeStream) -> PathBuf {
    let dir = scratch(name);
    stream.write(&dir, name).unwrap();
    let e = card_year(&["run", "--dir", dir.to_str().unwrap(), "--keep-images", "all"]);
    assert_eq!(e.code, 0, "{}", e.text);
    dir
}

// @spec NC-GYM-CARD-PROOF-1076
#[test]
fn a_late_fee_changed_in_the_ledger_of_a_kept_image_of_f0_is_reported_at_its_slot_and_field() {
    let dir = finished_run("f0-fee", &worked_case("F0"));
    // 2028-01-25 is epoch 25: LEDGER slot 3 with a fee of 3,000 and byte 58 the lowest of it.
    let e = compare_epochs(&dir, "25");
    assert_eq!(e.code, 0, "{}", e.text);
    alter_slot(&kept(&dir, 25), 3, 58);
    let e = compare_epochs(&dir, "25");
    assert_eq!(e.code, 1, "{}", e.text);
    for words in ["epoch 25 (record ", "slot 3, LEDGER, account 0", "field      cycle_late_fee   bytes 58..60", "engine     3001", "oracle     3000"] {
        assert!(e.text.contains(words), "{words}: {}", e.text);
    }
}

// @spec NC-GYM-CARD-PROOF-1177, NC-GYM-CARD-PROOF-1178
#[test]
fn an_owed_bit_turned_over_in_a_kept_image_is_reported_as_payments_owed_and_with_bit_0_as_payments_window() {
    owed_bits_of_t8("t8-bits", &worked_case("T8"));
}

// @spec NC-GYM-CARD-PROOF-1177
#[test]
fn an_owed_bit_turned_over_in_a_kept_image_of_version_4_is_reported_under_the_same_two_names() {
    owed_bits_of_t8("t8-bits-at-4", &worked_case("T8").with_hold_days(7));
}

// @spec NC-GYM-CARD-PROOF-1177
#[test]
fn an_owed_bit_turned_over_in_a_kept_image_of_version_5_is_reported_under_the_same_two_names() {
    owed_bits_of_t8("t8-bits-at-5", &worked_case("T8").with_hold_days(7).at_version(5));
}

fn owed_bits_of_t8(name: &str, t8: &EdgeStream) {
    let dir = finished_run(name, t8);
    // Epoch 11 has 1,000 in the window and number 0 owed. Bit 43 is bit 3 of byte 37.
    let turn = |byte: usize, bit: u8| alter(&kept(&dir, 11), |file| file[4096 + 3 * 64 + byte] ^= 1 << bit);
    turn(37, 3);
    let e = compare_epochs(&dir, "11");
    assert_eq!(e.code, 1, "{}", e.text);
    for words in ["slot 3, LEDGER, account 0", "field      payments_owed   bytes 32..38", "engine     0\n", "oracle     1\n"] {
        assert!(e.text.contains(words), "{words}: {}", e.text);
    }
    turn(32, 0);
    let e = compare_epochs(&dir, "11");
    assert_eq!(e.code, 1, "{}", e.text);
    for words in ["slot 3, LEDGER, account 0", "field      payments_window   bytes 32..38", "engine     1001\n", "oracle     1000\n"] {
        assert!(e.text.contains(words), "{words}: {}", e.text);
    }
}

// Amounts that no default has: a model given others charges account 0 other fees.
// @spec NC-GYM-CARD-PROOF-1068
#[test]
fn a_run_with_fee_amounts_of_its_own_agrees_with_the_model_compare_makes_from_the_manifest() {
    own_amounts_reach_the_model("own-amounts", &worked_case("F0").with_late_fees([2_000, 2_900]));
}

// @spec NC-GYM-CARD-PROOF-1068
#[test]
fn a_run_of_version_4_with_fee_amounts_of_its_own_agrees_with_the_model_compare_makes_from_the_manifest() {
    own_amounts_reach_the_model("own-amounts-at-4", &worked_case("F0").with_late_fees([2_000, 2_900]).with_hold_days(7));
}

// @spec NC-GYM-CARD-PROOF-1068
#[test]
fn a_run_of_version_5_with_fee_amounts_of_its_own_agrees_with_the_model_compare_makes_from_the_manifest() {
    own_amounts_reach_the_model("own-amounts-at-5", &worked_case("F0").with_late_fees([2_000, 2_900]).with_hold_days(7).at_version(5));
}

fn own_amounts_reach_the_model(name: &str, f0: &EdgeStream) {
    let dir = finished_run(name, f0);
    let e = compare_epochs(&dir, "all");
    assert!(e.code == 0 && e.text.contains("epochs compared: 92 "), "{}", e.text);
    let ledger = |epoch: u64| {
        let file = std::fs::read(kept(&dir, epoch)).unwrap();
        u16::from_le_bytes(file[4096 + 3 * 64 + 58..][..2].try_into().unwrap())
    };
    assert_eq!((ledger(25), ledger(56)), (2_000, 2_900));
}

// F0 without its clearing and with a term of nine days, which no default has. The hold is confirmed on 1 January at 10:00,
// so it ends with the first midnight after 10 January 10:00, that of epoch 11; seven days would end it at epoch 9.
// @spec NC-GYM-CARD-PROOF-1234
#[test]
fn a_run_with_a_term_of_its_own_agrees_with_the_model_compare_makes_from_the_manifest() {
    its_own_term_reaches_the_model("own-term", worked_case("F0").with_hold_days(9));
}

// @spec NC-GYM-CARD-PROOF-1234
#[test]
fn a_run_of_version_5_with_a_term_of_its_own_agrees_with_the_model_compare_makes_from_the_manifest() {
    its_own_term_reaches_the_model("own-term-at-5", worked_case("F0").with_hold_days(9).at_version(5));
}

fn its_own_term_reaches_the_model(name: &str, mut f0: EdgeStream) {
    let legs = f0.records.len();
    f0.records.retain(|r| r.category_code != 4);
    assert_eq!(f0.records.len(), legs - 1, "F0 has one purchase");
    let dir = finished_run(name, &f0);
    let e = compare_epochs(&dir, "all");
    assert!(e.code == 0 && e.text.contains("epochs compared: 92 "), "{}", e.text);
    // Two accounts and three statements each: the first approval is slot 11.
    let state = |epoch: u64| std::fs::read(kept(&dir, epoch)).unwrap()[4096 + 11 * 64 + 48];
    assert_eq!((state(10), state(11)), (1, 4), "OPEN, then EXPIRED");
}

// @spec NC-GYM-CARD-PROOF-1208
#[test]
fn a_case_of_version_4_has_its_images_checked_and_its_statements_printed_by_the_program_a_user_runs() {
    let dir = scratch("commands-of-version-4");
    let program = CardYear { binary: logging(&dir, "", ""), scratch: dir.join("runs") };
    let ran = program.pipeline("F0-at-4", &worked_case("F0").with_hold_days(7)).unwrap();
    assert!(ran.comparison.passed(), "{:?}", ran.comparison);
    assert_eq!((ran.checked, ran.outputs.tables.len(), ran.violations.len()), (92, 92, 0));
    assert!(ran.statements.starts_with("statement account 0 cycle 0 ") && ran.statements.contains(", late fee up to 4100"), "{:?}", ran.statements);
    let log = logged(&dir);
    assert!(log.len() == 2 && log[0].iter().any(|w| w == "--check-invariants") && log[1][..3] == ["0", "report", "statements"], "{log:?}");
}

// @spec NC-GYM-CARD-PROOF-1082
#[test]
fn the_program_a_user_runs_charges_p0_at_version_3_and_so_fails_the_comparison_of_the_versions() {
    let program = CardYear { binary: EXE.into(), scratch: scratch("charged") };
    let p0 = payment_case("P0");
    let charged = p0.with_late_fees([3_000, 4_100]);
    let ran = [("p0-2", &p0), ("p0-3", &charged)].map(|(name, stream)| program.pipeline(name, stream).unwrap());
    assert!(ran.iter().all(|ran| ran.comparison.passed()));
    let found = neighbouring_versions("pipeline", &charged, &ran[0].outputs, &ran[1].outputs).unwrap().expect("a difference");
    assert!(found.starts_with("pipeline") && found.contains("epoch 25"), "{found}");
    let [two, three] = [&p0, &charged].map(|stream| program.oracle(stream).unwrap());
    let found = neighbouring_versions("oracle", &charged, &two, &three).unwrap().expect("a difference");
    assert!(found.starts_with("oracle") && found.contains("epoch 25"), "{found}");
}

// @spec NC-GYM-CARD-PROOF-1215
#[test]
fn the_program_a_user_runs_ends_the_hold_of_l1_at_version_4_and_so_fails_the_comparison_of_the_versions() {
    let program = CardYear { binary: EXE.into(), scratch: scratch("ended") };
    let four = expiry_stream("L1").expect("a worked example");
    let three = four.at_version(3);
    let ran = [("l1-3", &three), ("l1-4", &four)].map(|(name, stream)| program.pipeline(name, stream).unwrap());
    assert!(ran.iter().all(|ran| ran.comparison.passed()));
    let found = neighbouring_versions("pipeline", &four, &ran[0].outputs, &ran[1].outputs).unwrap().expect("a difference");
    assert!(found.starts_with("pipeline: rules version 3 against 4: epoch 9, slot 1, AUTH, "), "{found}");
    let [three, of_4] = [&three, &four].map(|stream| program.oracle(stream).unwrap());
    let found = neighbouring_versions("oracle", &four, &three, &of_4).unwrap().expect("a difference");
    assert!(found.starts_with("oracle: rules version 3 against 4: epoch 9, slot 1, AUTH, "), "{found}");
}

// @spec NC-GYM-CARD-PROOF-1184
#[test]
fn a_resumed_case_stops_a_life_at_epoch_11_and_gives_every_barrier_from_there_on() {
    let has = |line: &[String], word: &str| line.iter().any(|w| w == word);
    let (dir, t7) = (scratch("resumed"), worked_case("T7"));
    let program = CardYear { binary: logging(&dir, "", ""), scratch: dir.join("runs") };
    let resumed = program.resumed("T7", &t7, 11).unwrap();
    let log = logged(&dir);
    assert!(log.len() == 2 && log[0][..2] == ["0", "life"] && log[1][..2] == ["0", "run"], "{log:?}");
    assert!(log[0].windows(2).any(|two| two == ["--stop-at-epoch", "11"]) && !has(&log[1], "--fresh"), "{log:?}");
    assert!(resumed.outputs.tables.keys().copied().eq(11..=61), "{:?}", resumed.outputs.tables.keys());
    assert_eq!(resumed.digest.len(), 64);
    let whole = program.pipeline("T7", &t7).unwrap();
    assert_eq!((resumed.digest, resumed.outputs.egress), (whole.digest, whole.outputs.egress));
    // A second life that starts over is no resumed run.
    let dir = scratch("resumed-fresh");
    let program = CardYear { binary: logging(&dir, "[ \"$1\" = run ] && set -- \"$@\" --fresh", ""), scratch: dir.join("runs") };
    let e = program.resumed("T7", &t7, 11).err().expect("the second run started over");
    assert!(e.message.contains("epoch 11"), "{e}");
}

/// The fee of 25 January, 3,000, is one cent higher in the savepoint from which the run of the case goes on.
// @spec NC-GYM-CARD-PROOF-1064, NC-GYM-CARD-PROOF-1073
#[test]
fn a_fee_one_cent_higher_in_an_image_of_f0_fails_the_check_of_the_invariants_in_attack_oracle() {
    let dir = scratch("f0-one-cent");
    let binary = resuming_a_wrong_table(&dir, &worked_case("F0"), "f0", 58, 1);
    let report = compare::oracle(&SuiteContext { scale: Scale::Fast, binary, scratch: dir.join("runs"), case: Some("F0".into()) }).unwrap();
    assert!(!report.passed() && report.cases_failed == 1, "{}", report.render());
    assert_eq!(report.assertions[assertion::FEE_INVARIANTS].failed, 1, "{}", report.render());
    let named = |f: &String| f.contains("V25: epoch 26, slot 3, field cycle_late_fee: expected 3000, found 3001");
    assert!(report.failures.iter().any(named), "{:?}", report.failures);
}

// @spec NC-GYM-CARD-PROOF-1073, NC-GYM-CARD-PROOF-1074, NC-GYM-CARD-PROOF-1179, NC-GYM-CARD-PROOF-1183
#[test]
fn a_case_of_version_3_has_its_images_checked_and_its_statements_printed_by_the_program_a_user_runs() {
    let has = |line: &[String], word: &str| line.iter().any(|w| w == word);
    for (id, barriers) in [("F0", 92), ("F17", 25), ("T8", 61)] {
        let dir = scratch(&format!("commands-of-{id}"));
        let program = CardYear { binary: logging(&dir, "", ""), scratch: dir.join("runs") };
        let ran = program.pipeline(id, &worked_case(id)).unwrap();
        assert_eq!((ran.checked, ran.outputs.tables.len(), ran.violations.len()), (barriers, barriers, 0), "{id}");
        assert!(ran.statements.starts_with("statement account 0 cycle 0 ") && ran.statements.contains(", late fee up to 4100"), "{}", ran.statements);
        let log = logged(&dir);
        assert!(log.len() == 2 && log[0][..2] == ["0", "run"] && log[1][..3] == ["0", "report", "statements"], "{log:?}");
        assert!(has(&log[0], "--check-invariants") && has(&log[0], "--keep-images"), "{log:?}");
    }
    // Every image is kept and the report is whole, but the run says that it judged one barrier fewer than there are.
    let dir = scratch("checked-one-fewer");
    let fewer = "[ \"$1\" = run ] && { '{EXE}' \"$@\" | sed 's/^\\(checked  *\\)92 of 92 epochs/\\191 of 92 epochs/'; exit \"${PIPESTATUS[0]}\"; }".replace("{EXE}", EXE);
    let program = CardYear { binary: logging(&dir, &fewer, ""), scratch: dir.join("runs") };
    let ran = program.pipeline("F0", &worked_case("F0")).unwrap();
    assert_eq!((ran.checked, ran.outputs.tables.len(), ran.violations.len()), (91, 92, 0));
    let report = compare::oracle(&SuiteContext { scale: Scale::Fast, binary: program.binary, scratch: dir.join("suite"), case: Some("F0".into()) }).unwrap();
    assert_eq!((report.cases_failed, report.assertions[assertion::FEE_INVARIANTS].failed), (1, 1), "{}", report.render());
    assert!(report.failures.iter().any(|f| f.contains("judged 91 of 92 barriers")), "{:?}", report.failures);
    // A report that fails is no report without lines.
    let dir = scratch("report-fails");
    let program = CardYear { binary: logging(&dir, "", "[ \"$1\" = report ] && code=1"), scratch: dir.join("runs") };
    assert!(program.pipeline("F0", &worked_case("F0")).is_err());
}

// ---- rules version 5 ----

// @spec NC-GYM-CARD-PROOF-1290
#[test]
fn the_program_a_user_runs_takes_the_limit_of_k1_at_version_5_and_so_fails_the_comparison_of_the_versions() {
    let program = CardYear { binary: EXE.into(), scratch: scratch("limited") };
    let five = limit_stream("K1").expect("a worked example");
    let four = five.at_version(4);
    let ran = [("k1-4", &four), ("k1-5", &five)].map(|(name, stream)| program.pipeline(name, stream).unwrap());
    assert!(ran.iter().all(|ran| ran.comparison.passed()));
    let found = neighbouring_versions("pipeline", &five, &ran[0].outputs, &ran[1].outputs).unwrap().expect("a difference");
    assert!(found.starts_with("pipeline: rules version 4 against 5: epoch 13, slot 1, AUTH, "), "{found}");
    let [four, of_5] = [&four, &five].map(|stream| program.oracle(stream).unwrap());
    let found = neighbouring_versions("oracle", &five, &four, &of_5).unwrap().expect("a difference");
    assert!(found.starts_with("oracle: rules version 4 against 5: epoch 13, slot 1, AUTH, "), "{found}");
}

/// Every one of the 61 barriers of K1 is judged.
// @spec NC-GYM-CARD-PROOF-1282, NC-GYM-CARD-PROOF-1283
#[test]
fn a_case_of_version_5_runs_the_commands_a_user_runs_and_asks_for_the_invariants_where_the_checker_follows_them() {
    let k1 = limit_stream("K1").unwrap();
    let dir = scratch("commands-of-version-5");
    let program = CardYear { binary: logging(&dir, "", ""), scratch: dir.join("runs") };
    let ran = program.pipeline("K1", &k1).unwrap();
    assert!(ran.comparison.passed(), "{:?}", ran.comparison);
    assert_eq!((ran.checked, ran.outputs.tables.len(), ran.violations.len()), (61, 61, 0));
    assert!(ran.statements.starts_with("statement account 0 cycle 0 "), "{:?}", ran.statements);
    let log = logged(&dir);
    assert!(log.len() == 2 && log[0][..2] == ["0", "run"] && log[1][..3] == ["0", "report", "statements"], "{log:?}");
    assert!(["--check-invariants", "--keep-images"].iter().all(|word| log[0].iter().any(|w| w == word)), "{log:?}");
}

/// What `card-year run` prints on the lines `payments`, `minimums` and `fees`.
fn counts_of(name: &str, stream: &EdgeStream) -> [String; 3] {
    let dir = scratch(name);
    stream.write(&dir, name).unwrap();
    let e = card_year(&["run", "--dir", dir.to_str().unwrap()]);
    assert_eq!(e.code, 0, "{}", e.text);
    ["payments ", "minimums ", "fees "].map(|label| {
        let lines: Vec<&str> = e.text.lines().filter_map(|line| line.strip_prefix(label)).collect();
        assert_eq!(lines.len(), 1, "{label}: {}", e.text);
        lines[0].trim().to_owned()
    })
}

/// By the tables of Y1: its second statement has 3,000 of payments, its two statements ask for 6,000 and 9,500, the first
/// was missed, and the fee of 3,000 stands on the second.
// @spec NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584, NC-GYM-CARD-PROOF-1055
#[test]
fn a_run_of_version_5_prints_the_payments_minimums_and_fees_of_y1() {
    let found = counts_of("counts-of-y1", &limit_stream("Y1").unwrap());
    assert_eq!(found, ["3000 credited, 0 waiting", "15500 due, 1 missed", "3000 charged, 0 not on a statement"]);
}

/// The first 38 days of Y1, by hand. The statement of 11 January asks for 6,000 and has no payment. Payment 1 of 1,000 is
/// credited to the cycle that is open, and number 0 stays owed, which is no amount that waits. The 5th of February finds
/// 1,000: one missed minimum, still on the ledger, with a fee of 3,000 that no statement has. Payment 2 of 500 comes
/// between the last TICK and the last CHECKPOINT and waits.
// @spec NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584, NC-GYM-CARD-PROOF-1055
#[test]
fn a_run_of_version_5_prints_what_is_still_on_the_ledger_at_its_end() {
    use nc_gym_card::wire::record::{account_open, checkpoint, end_of_stream, limit_set, payment, tick};
    use nc_gym_card::wire::{Leg, DAY_NS};
    let hour = DAY_NS / 24;
    let mut stream = EdgeStream { days: 38, records: vec![], ..limit_stream("Y1").unwrap() };
    let constants = stream.constants(1).unwrap();
    let (auth, ledger) = (constants.auth(0), constants.ledger(0));
    // 1 January is day 1, 1 February day 32.
    let at = |day: u64, hours: u64| (u64::from(stream.start_day) + day - 1) * DAY_NS + hours * hour;
    let bought = Leg { sequence_id: 0, timestamp_ns: at(5, 9) + hour / 2, amount: 600_000, account_slot: auth, approval_slot: constants.approval(0, 0), merchant: 77, mcc: 5_411, issuer: 1 };
    let cleared = Leg { timestamp_ns: at(5, 15) + hour / 2, ..bought };
    let mut data = vec![
        (at(1, 0) - hour, account_open(0, at(1, 0) - hour, auth, 1_000_000, 10)),
        (bought.timestamp_ns, bought.auth_decide()),
        (bought.timestamp_ns, bought.auth_record()),
        (cleared.timestamp_ns, cleared.clearing()),
        (at(34, 12), payment(0, at(34, 12), ledger, auth, 1, 1_000)),
        (at(38, 9), limit_set(0, at(38, 9), auth, 2)),
    ]
    .into_iter()
    .peekable();
    let mut records = vec![];
    for n in 0..=38 * 24 {
        let now = at(1, n);
        while let Some((_, record)) = data.next_if(|(place, _)| *place < now) {
            records.push(record);
        }
        records.push(tick(n + 1, now));
        if n == 38 * 24 {
            records.push(payment(0, now - hour / 2, ledger, auth, 2, 500));
        }
        if n % 24 == 0 {
            records.push(checkpoint(n / 24 + 1, now));
        }
    }
    records.push(end_of_stream(at(39, 0)));
    stream.records = records;
    assert_eq!(counts_of("counts-on-the-ledger", &stream), ["1000 credited, 500 waiting", "6000 due, 1 missed", "3000 charged, 3000 not on a statement"]);
}

/// At version 5, with a term that outlasts every run and no limit, the statements are those of version 3.
// @spec NC-GYM-CARD-PROOF-1052, NC-GYM-CARD-PROOF-1053
#[test]
fn the_statements_of_the_fee_cases_at_version_5_print_the_late_fees_and_the_totals_of_the_year_the_rules_state() {
    let (mut totals, mut lines) = (0, 0);
    for mut case in fee_cases().into_iter().filter(|case| !case.totals.is_empty() || !case.lines.is_empty()) {
        case.stream = case.stream.with_hold_days(3_660).at_version(5);
        let name = format!("{}-at-5", case.id.to_ascii_lowercase());
        let ran = CardYear { binary: EXE.into(), scratch: scratch(&name) }.pipeline(&name, &case.stream).unwrap();
        assert_eq!((total_failures(&case, &ran.statements), line_failures(&case, &ran.statements)), (vec![], vec![]), "{}", ran.statements);
        totals += case.totals.len();
        lines += case.lines.len();
    }
    assert!(totals >= 7 && lines >= 3, "{totals} totals and {lines} lines");
}
