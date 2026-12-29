// lane: world-params
//! Rules version 3 (`world-design.md` §2.5, §6.1): the late fee amounts, the set `fees`, the two further lines of the
//! manifest, and what the reader and the commands do with a manifest of version 3 that lacks a line.

use super::pay::{after, defaults, text_with_additions, without, ADDED};
use super::*;
use std::process::Output;

/// The lines of the defaults, as §6.1 prints them.
const FEE_LINES: &str = "\
late_fee_first = 3000
late_fee_repeat = 4100
";

/// The printed manifest with the lines of version 3, under any rules version.
fn text_with_fees(rules_version: &str) -> String {
    after(&text_with_additions(rules_version), "payment_edge_permille", FEE_LINES)
}

fn text_3() -> String {
    text_with_fees("3")
}

// --------------------------------------------------------------------------------- the manifest's reader

/// Asserts that the reader refuses this text, the hash of which is right, and for another reason than the hash.
#[track_caller]
fn refused_text(what: &str, text: &str) {
    let e = Manifest::parse(stated(text).as_bytes()).expect_err(what);
    assert_eq!((e.exit, e.code), (65, Some("CARD-E-MANIFEST")), "{what}: {e:?}");
    assert!(!e.message.contains(DAMAGED), "{what}: {e:?}");
}

// The reproduction of the break: a reader that takes 3 for an unknown version reads the lines of version 1.
// @spec NC-GYM-CARD-WORLD-279, NC-GYM-CARD-WORLD-339, NC-GYM-CARD-WORLD-360
#[test]
fn a_manifest_that_says_version_3_with_the_lines_of_version_1_or_2_alone_is_exit_65() {
    refused_text("the lines of version 1", &with(SLICE_MANIFEST, "rules_version", "3"));
    refused_text("the lines of version 2", &text_with_additions("3"));
    for (kind, further) in [("mutated", MUTATED_LINES), ("edited", EDITED_LINES)] {
        let text = with(&with(SLICE_MANIFEST, "rules_version", "3"), "kind", kind) + further;
        refused_text(kind, &text);
    }
}

// @spec NC-GYM-CARD-WORLD-279, NC-GYM-CARD-WORLD-339, NC-GYM-CARD-WORLD-360
#[test]
fn a_version_3_manifest_that_lacks_any_line_that_version_1_does_not_have_is_exit_65() {
    let full = text_3();
    let fees = ["late_fee_first", "late_fee_repeat"];
    let mut texts: Vec<_> = ADDED.iter().chain(&fees).map(|name| (format!("without {name}"), without(&full, name))).collect();
    texts.push(("without the payment lines".to_owned(), ADDED.iter().fold(full.clone(), |text, name| without(&text, name))));
    all_refused(&full, texts);
}

// ------------------------------------------------------------------------- the commands over such a manifest

fn card_year(dir: &Path, line: &str) -> Output {
    let arguments = line.split(' ').map(|a| a.replace("{}", dir.to_str().unwrap()));
    Command::new(env!("CARGO_BIN_EXE_card-year")).args(arguments).output().unwrap()
}

/// Every file below `dir` but the lock files, with its bytes, inode and time of change.
fn files_but_locks(dir: &Path) -> BTreeMap<PathBuf, (Vec<u8>, u64, i64, i64)> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let m = path.symlink_metadata().unwrap();
        if m.is_dir() {
            found.extend(files_but_locks(&path));
        } else if path.extension().is_none_or(|e| e != "lock") {
            found.insert(path.clone(), (std::fs::read(&path).unwrap(), m.ino(), m.mtime(), m.mtime_nsec()));
        }
    }
    found
}

// @spec NC-GYM-CARD-WORLD-368
#[test]
fn every_command_over_a_directory_whose_manifest_says_version_3_and_lacks_lines_exits_65_and_changes_no_file() {
    let root = scratch("says-3");
    for rules in [Rules::V1, Rules::V2(defaults())] {
        for has_run in [false, true] {
            let dir = root.join(format!("{}-{has_run}", rules.version()));
            generate(&WorldParams { rules: rules.clone(), ..small() }, &dir).unwrap();
            if has_run {
                let run = card_year(&dir, "run --dir {}");
                assert_eq!(run.status.code(), Some(0), "{run:?}");
            }
            let manifest = dir.join("ingress.manifest");
            let lines = unstated(std::fs::read(&manifest).unwrap());
            std::fs::write(&manifest, stated(&with(&lines, "rules_version", "3"))).unwrap();
            let before = files_but_locks(&dir);
            for line in ["run --dir {}", "compare {}", "report statements {}", "report decisions {}", "report summary {}", "check {}", "check-stream {}"] {
                let what = format!("{line} with the lines of version {}, a run before: {has_run}", rules.version());
                let ended = card_year(&dir, line);
                let last = String::from_utf8_lossy(&ended.stderr).lines().last().unwrap_or_default().to_owned();
                assert_eq!(ended.status.code(), Some(65), "{what}: {ended:?}");
                assert!(last.contains("CARD-E-MANIFEST"), "{what}: {last}");
                assert!(files_but_locks(&dir) == before, "{what} changed a file");
            }
        }
    }
}
