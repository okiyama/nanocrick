// lane: proof-errors
//! B-072: the two cases, and the programs that must turn them red.

use super::{failed, made};
use nanocrick::savepoint::{validate_bytes, OpenMode, Storage};
use nc_dst::scenario::HANG_LIMIT;
use nc_gym_card::proof::errors::files::{Files, DIR, EGRESS};
use nc_gym_card::proof::errors::judge::LOSES;
use nc_gym_card::proof::errors::unsynced::{run_unsynced, shows, Programs, Way};
use nc_gym_card::proof::errors::{Engine, Order, Ran, Subject};
use nc_gym_card::proof::sim::runner::SweepStream;
use nc_gym_card::proof::sim::tally::CaseResult;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

fn run(way: Way, programs: Programs<'_>) -> CaseResult {
    run_unsynced(&made().stream, &made().reference, way, programs, HANG_LIMIT)
}

const ENGINE: Programs<'static> = Programs { first: &Engine, second: &Engine, restart: &Engine };

/// Notes each order it passes on to the engine.
#[derive(Default)]
struct Noting(Mutex<Vec<Vec<usize>>>);

impl Subject for Noting {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        self.0.lock().unwrap().push(order.partition.to_vec());
        Engine.run(files, stream, order)
    }
}

// @spec NC-GYM-CARD-PROOF-954, NC-GYM-CARD-PROOF-1111, NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1119
#[test]
fn both_ways_lose_both_images_and_each_case_says_that_it_shows_b_072() {
    for (way, id) in Way::ALL.into_iter().zip(["hostile-short:unsynced-image:failed-sync", "hostile-short:unsynced-image:kill"]) {
        let (first, second, restart) = (Noting::default(), Noting::default(), Noting::default());
        let result = run(way, Programs { first: &first, second: &second, restart: &restart });
        assert!(result.passed(), "{:?}", result.failures());
        assert_eq!(result.id, id);
        assert_eq!(shows(&result), format!("{id}: shows B-072 of BREAKS.md"));
        let all = |noted: Noting, partition: &[usize]| {
            let noted = noted.0.into_inner().unwrap();
            assert!(noted.iter().all(|p| p == partition), "{noted:?}");
            noted.len()
        };
        all(first, &[3]);
        assert!(all(second, &[2, 1]) > 1);
        // One restart for each call of two commits and what comes before them, not for the two cuts alone.
        assert!(all(restart, &[1, 1, 1]) > 30);
    }
}

/// The newest valid image.
fn newest(files: &Files) -> Option<(PathBuf, Vec<u8>)> {
    let image = |path: &str| {
        let bytes = files.read(Path::new(path))?;
        Some((validate_bytes(&bytes).ok()?.epoch_id, PathBuf::from(path), bytes))
    };
    ["/sim/sp.a", "/sim/sp.b"].into_iter().filter_map(image).max_by_key(|(id, _, _)| *id).map(|(_, path, bytes)| (path, bytes))
}

/// What an engine does with the image it restores before its first commit.
enum Repair {
    /// Writes it anew through a temporary file.
    WritesAnew,
    /// Syncs it.
    Syncs,
}

impl Subject for Repair {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        // A cut can fall into the repair itself, so its errors end it.
        let repair = || -> std::io::Result<()> {
            let Some((path, bytes)) = newest(files) else { return Ok(()) };
            let mut storage = files.storage();
            match self {
                Repair::Syncs => {
                    let mut f = storage.open(&path, OpenMode::ReadWrite)?;
                    storage.sync_data(&mut f)
                }
                Repair::WritesAnew => {
                    let tmp = Path::new("/sim/anew");
                    let mut f = storage.open(tmp, OpenMode::CreateTruncate)?;
                    storage.write_at(&mut f, 0, &bytes)?;
                    storage.sync_data(&mut f)?;
                    storage.rename(tmp, &path)?;
                    storage.sync_dir(Path::new(DIR))
                }
            }
        };
        let _ = repair();
        Engine.run(files, stream, order)
    }
}

// @spec NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1119, NC-GYM-CARD-PROOF-1110
#[test]
fn an_engine_that_makes_the_restored_image_durable_turns_both_cases_red() {
    for way in Way::ALL {
        let result = run(way, Programs { second: &Repair::WritesAnew, ..ENGINE });
        assert_eq!(failed(&result), [LOSES], "{:?}", result.failures());
        assert!(shows(&result).ends_with(": does not show B-072 of BREAKS.md"), "{}", shows(&result));
    }
}

// @spec NC-GYM-CARD-PROOF-940, NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1110
#[test]
fn an_engine_that_only_syncs_the_restored_image_repairs_the_kill_and_not_the_failed_sync() {
    let result = run(Way::Kill, Programs { second: &Repair::Syncs, ..ENGINE });
    assert_eq!(failed(&result), [LOSES], "{:?}", result.failures());
    let result = run(Way::FailedSync, Programs { second: &Repair::Syncs, ..ENGINE });
    assert!(result.passed(), "{:?}", result.failures());
}

/// Restarts over files without an image, where there is none to be found: the engine then starts at record 0.
struct Forgives;

impl Subject for Forgives {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        if newest(files).is_none() {
            for path in ["/sim/sp.a", "/sim/sp.b"] {
                let _ = files.storage().remove(Path::new(path));
            }
        }
        Engine.run(files, stream, order)
    }
}

/// Changes a byte of egress after the restart that finished.
struct Spoils;

impl Subject for Spoils {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        let ran = Engine.run(files, stream, order);
        let mut storage = files.storage();
        if let Ok(mut f) = storage.open(Path::new(EGRESS), OpenMode::ReadWrite) {
            storage.write_at(&mut f, 130, &[0xA5]).unwrap();
        }
        ran
    }
}

// @spec NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1110
#[test]
fn a_restart_that_succeeds_without_an_image_and_one_with_wrong_outputs_after_another_cut_turn_the_cases_red() {
    for way in Way::ALL {
        for restart in [&Forgives as &dyn Subject, &Spoils] {
            let result = run(way, Programs { restart, ..ENGINE });
            assert_eq!(failed(&result), [LOSES], "{:?}", result.failures());
        }
    }
}

/// Resumes from the older image.
struct TakesOlder;

impl Subject for TakesOlder {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        if let Some((path, _)) = newest(files) {
            let _ = files.storage().remove(&path);
        }
        Engine.run(files, stream, order)
    }
}

// @spec NC-GYM-CARD-PROOF-1118
#[test]
fn a_second_run_that_does_not_resume_from_the_unsynced_image_turns_the_cases_red() {
    for way in Way::ALL {
        let result = run(way, Programs { second: &TakesOlder, ..ENGINE });
        assert_eq!(failed(&result), [LOSES], "{:?}", result.failures());
    }
}
