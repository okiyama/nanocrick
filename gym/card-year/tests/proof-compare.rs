// lane: proof-compare
//! `card-year compare` as a command over finished runs of the fixtures, and `attack oracle`
//! (`proof-design.md` §9.2).

use nanocrick::savepoint::{chunk_count, file_size, header_crc32, image, merkle_leaves, merkle_root, validate_bytes, CommitHeader};
use nanocrick::{SavepointHeader, StateTable};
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

// @spec NC-GYM-CARD-PROOF-216, NC-GYM-CARD-PROOF-217, NC-GYM-CARD-PROOF-219, NC-GYM-CARD-PROOF-221
#[test]
#[ignore = "needs every lane of the pipeline, the world, the oracle and proof-core"]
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
#[ignore = "needs every lane of the pipeline, the world, the oracle and proof-core"]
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
#[ignore = "needs every lane of the pipeline, the world, the oracle and proof-core"]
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
#[ignore = "needs every lane of the pipeline, the world, the oracle and proof-core"]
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
#[ignore = "needs every lane of the pipeline, the world, the oracle and proof-core"]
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
#[ignore = "needs every lane of the pipeline, the world, the oracle and proof-core"]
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
#[ignore = "needs every lane of the pipeline, the world, the oracle and proof-core"]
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
#[ignore = "needs every lane of the pipeline, the world, the oracle and proof-core"]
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

// ---- the inputs, refused through `run::check_inputs` ----

// @spec NC-GYM-CARD-PROOF-533
#[test]
#[ignore = "needs lane run-start, and every lane that makes a run"]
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
#[ignore = "needs lanes run-start, proof-core"]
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
#[ignore = "needs lane proof-core, and every lane that makes a run"]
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
#[ignore = "needs lane proof-core, and every lane that makes a run"]
fn an_image_with_another_run_tag_is_refused_as_foreign() {
    let dir = finished("other-tag", "short");
    alter(&kept(&dir, 9), |file| file[4096..4104].copy_from_slice(&0x1234_5678u64.to_le_bytes()));
    let e = compare_epochs(&dir, "9");
    assert_eq!(e.code, 65, "{}", e.text);
    assert!(e.text.contains("CARD-E-IMAGE-FOREIGN"), "{}", e.text);
}

// @spec NC-GYM-CARD-PROOF-538
#[test]
#[ignore = "needs lane proof-core, and every lane that makes a run"]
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
#[ignore = "needs lane proof-core, and every lane that makes a run"]
fn compare_is_refused_while_another_command_works_on_the_directory() {
    let dir = finished("locked", "short");
    let lock = std::fs::File::create(dir.join("command.lock")).unwrap();
    lock.lock().unwrap();
    assert_eq!(card_year(&["compare", dir.to_str().unwrap()]).code, 75);
    drop(lock);
    assert_eq!(card_year(&["compare", dir.to_str().unwrap()]).code, 0);
}

// ---- the suite ----

// @spec NC-GYM-CARD-PROOF-231
#[test]
#[ignore = "needs every lane of the pipeline, the world and the oracle, proof-kill and proof-matrix"]
fn the_oracle_agrees_with_the_engine_at_every_barrier_of_the_fast_tier() {
    let scratch = scratch("suite");
    std::fs::create_dir_all(&scratch).unwrap();
    let report = compare::oracle(&SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch, case: None }).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!((report.cases_passed, report.cases_failed), (5, 0));
    // Every barrier, not only the last: `short` has 9.
    assert!(report.notes.iter().any(|n| n.starts_with("short: 9 epochs compared")), "{:?}", report.notes);
}
