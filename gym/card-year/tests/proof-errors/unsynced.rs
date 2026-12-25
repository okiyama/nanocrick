// lane: proof-errors
//! B-072: the three cases, and the programs that must turn them red.

use super::{failed, made};
use nanocrick::savepoint::{validate_bytes, OpenMode, Storage};
use nanocrick::NcError;
use nc_dst::scenario::HANG_LIMIT;
use nc_gym_card::proof::errors::files::{Files, Kind, DIR, EGRESS};
use nc_gym_card::proof::errors::judge::LOSES;
use nc_gym_card::proof::errors::unsynced::{run_unsynced, Programs, Way};
use nc_gym_card::proof::errors::{launch, Engine, Order, Ran, Subject};
use nc_gym_card::proof::sim::runner::{Ending, SweepStream};
use nc_gym_card::proof::sim::tally::{report, CaseResult};
use nc_gym_card::proof::{Scale, Suite};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

fn run(way: Way, programs: Programs<'_>) -> CaseResult {
    run_unsynced(&made().stream, &made().reference, way, programs, HANG_LIMIT)
}

const ENGINE: Programs<'static> = Programs { first: &Engine, second: &Engine, restart: &Engine };

/// The line a case prints.
fn line(result: &CaseResult) -> &str {
    assert_eq!(result.notes.len(), 1, "{:?}", result.notes);
    &result.notes[0]
}

/// The case is red, and by its line the engine is repaired.
fn is_repaired(result: &CaseResult) -> bool {
    failed(result) == [LOSES] && line(result) == format!("{}: does not show B-072 of BREAKS.md", result.id)
}

/// The case is red, and its line claims neither the known break nor its repair.
fn fails_otherwise(result: &CaseResult) -> bool {
    failed(result) == [LOSES] && !line(result).contains("show")
}

/// Notes each order it passes on to the engine, and the newest epoch the engine found.
#[derive(Default)]
struct Noting(Mutex<Vec<(Vec<usize>, Option<u64>)>>);

impl Subject for Noting {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        let found = newest(files).map(|(_, bytes)| validate_bytes(&bytes).unwrap().epoch_id);
        self.0.lock().unwrap().push((order.partition.to_vec(), found));
        Engine.run(files, stream, order)
    }
}

// @spec NC-GYM-CARD-PROOF-954, NC-GYM-CARD-PROOF-1111, NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1119
#[test]
fn every_way_loses_both_images_and_each_case_says_that_it_shows_b_072() {
    let ids = ["hostile-short:unsynced-image:failed-sync", "hostile-short:unsynced-image:kill", "hostile-short:unsynced-image:failed-directory-sync"];
    for ((way, id), epoch) in Way::ALL.into_iter().zip(ids).zip([3, 3, 2]) {
        let (first, second, restart) = (Noting::default(), Noting::default(), Noting::default());
        let result = run(way, Programs { first: &first, second: &second, restart: &restart });
        assert!(result.passed(), "{:?}", result.failures());
        assert_eq!(result.id, id);
        assert_eq!(line(&result), format!("{id}: shows B-072 of BREAKS.md"));
        let all = |noted: Noting, partition: &[usize]| {
            let noted = noted.0.into_inner().unwrap();
            assert!(noted.iter().all(|(p, _)| p == partition), "{noted:?}");
            noted
        };
        all(first, &[3]);
        let id_of_epoch = made().reference.baseline.timeline.epochs[epoch - 1].epoch_id;
        let found = all(second, &[2, 1]);
        assert!(found.len() > 1 && found.iter().all(|(_, found)| *found == Some(id_of_epoch)), "{found:?}");
        // One restart for each call of three commits and what comes before them, not for the losing cuts alone.
        let restarts = all(restart, &[1, 1, 1]);
        assert!(restarts.len() > 40, "{}", restarts.len());
        assert_eq!(restarts.iter().filter(|(_, found)| found.is_none()).count(), if way == Way::FailedDirectorySync { 4 } else { 2 });
    }
}

// The name can still be synced, and the start does so before the first commit.
// @spec NC-GYM-CARD-PROOF-1111
#[test]
fn a_kill_between_the_rename_and_the_directory_sync_is_healed_by_the_start_of_the_next_run() {
    let (stream, reference) = (&made().stream, &made().reference);
    let rename = reference.runs[0].calls[0].iter().enumerate().filter(|(_, c)| c.kind == Kind::Rename).nth(1).unwrap().0 as u64;
    let order = Order { partition: &[3], stop_at: None, limit: HANG_LIMIT };
    let files = Files::new();
    files.kill_after(rename);
    Engine.run(&files, stream, &order);
    let whole = files.next_process();
    whole.inject(None);
    Engine.run(&whole, stream, &order);
    for cut in 0..whole.calls().len() as u64 {
        let second = files.next_process();
        second.kill_after(cut);
        Engine.run(&second, stream, &order);
        let left = second.after_power_cut();
        assert!(newest(&left).is_some(), "no valid image after call {cut}");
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
fn an_engine_that_makes_the_restored_image_durable_turns_every_case_red_and_the_report_says_so() {
    for way in Way::ALL {
        let result = run(way, Programs { second: &Repair::WritesAnew, ..ENGINE });
        assert!(is_repaired(&result), "{:?}, {:?}", result.failures(), result.notes);
        let text = report(Suite::Errors, Scale::Fast, std::slice::from_ref(&result), Vec::new()).render();
        assert!(text.contains(&format!("{}: does not show B-072 of BREAKS.md", result.id)) && text.contains("FAILED"), "{text}");
    }
}

// Each case is judged alone.
// @spec NC-GYM-CARD-PROOF-940, NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1110
#[test]
fn an_engine_that_only_syncs_the_restored_image_repairs_the_kill_and_neither_failed_sync() {
    let result = run(Way::Kill, Programs { second: &Repair::Syncs, ..ENGINE });
    assert!(is_repaired(&result), "{:?}, {:?}", result.failures(), result.notes);
    for way in [Way::FailedSync, Way::FailedDirectorySync] {
        let result = run(way, Programs { second: &Repair::Syncs, ..ENGINE });
        assert!(result.passed(), "{:?}", result.failures());
    }
}

/// Skips the closing sync of its first commit in place and reports it done.
struct SkipsClosingSync;

struct Skipping<S> {
    inner: S,
    header_written: bool,
    skipped: bool,
}

impl<S: Storage> Storage for Skipping<S> {
    type File = (S::File, bool);
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File> {
        Ok((self.inner.open(path, mode)?, mode == OpenMode::ReadWrite))
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64> {
        self.inner.len(&mut f.0)
    }
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()> {
        self.inner.set_len(&mut f.0, len)
    }
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        self.header_written |= offset == 0 && f.1;
        self.inner.write_at(&mut f.0, offset, buf)
    }
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.inner.read_at(&mut f.0, offset, buf)
    }
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        if self.header_written && !self.skipped {
            self.skipped = true;
            return Ok(());
        }
        self.inner.sync_data(&mut f.0)
    }
    fn start_writeback(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        self.inner.start_writeback(&mut f.0)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.inner.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.inner.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.inner.remove(path)
    }
}

impl Subject for SkipsClosingSync {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        launch(stream, order, Skipping { inner: files.storage(), header_written: false, skipped: false }, files.egress(), files.dlq())
    }
}

/// Answers instead of the engine with a refusal of this code: always, or where the engine refuses.
struct Refuses {
    code: &'static str,
    always: bool,
}

impl Subject for Refuses {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        let ran = Engine.run(files, stream, order);
        if self.always || matches!(ran.ending, Ending::Failed(_)) {
            return Ran { ending: Ending::Failed(NcError::new(self.code, "a refusal")), last_seek: None };
        }
        ran
    }
}

/// Forgives the first loss it meets and no other.
#[derive(Default)]
struct ForgivesOnce(AtomicBool);

impl Subject for ForgivesOnce {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        if newest(files).is_none() && !self.0.swap(true, Ordering::SeqCst) {
            return Forgives.run(files, stream, order);
        }
        Engine.run(files, stream, order)
    }
}

// More or less than the known break, or another one: neither text about B-072 may be printed.
// @spec NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1119, NC-GYM-CARD-PROOF-1110
#[test]
fn a_loss_at_a_third_cut_at_only_one_cut_at_every_cut_or_with_another_code_is_an_ordinary_failure() {
    for way in Way::ALL {
        let once = ForgivesOnce::default();
        for (what, programs) in [
            ("a third cut", Programs { second: &SkipsClosingSync, ..ENGINE }),
            ("one cut fewer", Programs { restart: &once, ..ENGINE }),
            ("every cut", Programs { restart: &Refuses { code: "NC-E-SAVEPOINT-INVALID", always: true }, ..ENGINE }),
            ("another code", Programs { restart: &Refuses { code: "NC-E-IO", always: false }, ..ENGINE }),
        ] {
            let result = run(way, programs);
            assert!(fails_otherwise(&result), "{what}: {:?}, {:?}", result.failures(), result.notes);
        }
    }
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
            assert!(fails_otherwise(&result), "{:?}, {:?}", result.failures(), result.notes);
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
        assert!(fails_otherwise(&result), "{:?}, {:?}", result.failures(), result.notes);
    }
}
