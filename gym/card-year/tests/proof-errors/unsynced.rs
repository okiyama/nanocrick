// lane: proof-errors
//! B-072: the three cases, and the programs that must turn them red.

use super::{failed, made};
use nanocrick::savepoint::{validate_bytes, OpenMode, Storage};
use nanocrick::NcError;
use nc_dst::scenario::HANG_LIMIT;
use nc_gym_card::proof::errors::files::{FaultyFile, FaultyStorage, Files, Kind, DIR, EGRESS};
use nc_gym_card::proof::errors::judge::{LOSES, SURVIVES};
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

/// The assertion of a case (`proof-design.md` §6.6).
fn assertion(way: Way) -> &'static str {
    match way {
        Way::FailedSync | Way::Kill => SURVIVES,
        Way::FailedDirectorySync => LOSES,
    }
}

/// The cases that require survival.
const SURVIVING: [Way; 2] = [Way::FailedSync, Way::Kill];

const SURVIVES_LINE: &str = "survives: the engine closes this way into B-072 of BREAKS.md";
const LIMIT_LINE: &str = "shows the accepted limit of B-072 of BREAKS.md";
const NO_LIMIT_LINE: &str = "does not show the accepted limit of B-072 of BREAKS.md";

/// The line of a case that passed.
fn passing_line(way: Way) -> &'static str {
    match way {
        Way::FailedSync | Way::Kill => SURVIVES_LINE,
        Way::FailedDirectorySync => LIMIT_LINE,
    }
}

fn passes(way: Way, result: &CaseResult) -> bool {
    result.passed() && line(result) == format!("{}: {}", result.id, passing_line(way))
}

/// The case is red under its own assertion, and its line says what was found and claims none of the known outcomes.
fn fails_otherwise(way: Way, result: &CaseResult) -> bool {
    let line = line(result);
    failed(result) == [assertion(way)] && line.starts_with(&format!("{}: failed: ", result.id)) && ![SURVIVES_LINE, LIMIT_LINE].iter().any(|text| line.contains(text))
}

/// How many calls the line of a red case names as cuts that lose both images.
fn losing_cuts(result: &CaseResult) -> usize {
    let calls = line(result).split("both images are lost after the calls {").nth(1).and_then(|rest| rest.split('}').next());
    calls.map_or(0, |calls| calls.split(',').count())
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

// @spec NC-GYM-CARD-PROOF-954, NC-GYM-CARD-PROOF-1111, NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1154, NC-GYM-CARD-PROOF-1119
#[test]
fn two_ways_lose_nothing_at_any_cut_and_a_failed_directory_sync_loses_both_images_at_two() {
    let ids = ["hostile-short:unsynced-image:failed-sync", "hostile-short:unsynced-image:kill", "hostile-short:unsynced-image:failed-directory-sync"];
    for ((way, id), epoch) in Way::ALL.into_iter().zip(ids).zip([3, 3, 2]) {
        let (first, second, restart) = (Noting::default(), Noting::default(), Noting::default());
        let result = run(way, Programs { first: &first, second: &second, restart: &restart });
        assert!(passes(way, &result), "{:?}, {:?}", result.failures(), result.notes);
        assert_eq!(result.id, id);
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
        assert_eq!(restarts.iter().filter(|(_, found)| found.is_none()).count(), if way == Way::FailedDirectorySync { 2 } else { 0 });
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
    /// Syncs it and the directory.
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
                    storage.sync_data(&mut f)?;
                    storage.sync_dir(Path::new(DIR))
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

// The first two cases do not ask how nothing is lost. The third is red over an engine that covers more than its decision says.
// @spec NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1154, NC-GYM-CARD-PROOF-1119, NC-GYM-CARD-PROOF-1110
#[test]
fn an_engine_that_makes_the_restored_image_durable_turns_the_accepted_limit_red_and_the_report_says_so() {
    let programs = Programs { second: &Repair::WritesAnew, ..ENGINE };
    for way in SURVIVING {
        let result = run(way, programs);
        assert!(passes(way, &result), "{:?}, {:?}", result.failures(), result.notes);
    }
    let result = run(Way::FailedDirectorySync, programs);
    let line_of_the_case = format!("{}: {NO_LIMIT_LINE}", result.id);
    assert_eq!((failed(&result), line(&result)), (vec![LOSES], line_of_the_case.as_str()));
    let text = report(Suite::Errors, Scale::Fast, std::slice::from_ref(&result), Vec::new()).render();
    assert!(text.contains(&line_of_the_case) && text.contains("FAILED"), "{text}");
}

// @spec NC-GYM-CARD-PROOF-940, NC-GYM-CARD-PROOF-1154
#[test]
fn syncing_the_restored_image_and_the_directory_does_not_close_the_way_of_the_failed_directory_sync() {
    let result = run(Way::FailedDirectorySync, Programs { second: &Repair::Syncs, ..ENGINE });
    assert!(passes(Way::FailedDirectorySync, &result), "{:?}, {:?}", result.failures(), result.notes);
}

/// Overwrites the older image in place at its first commit: slots and trailer, a sync, the header, a sync.
struct OverwritesInPlace;

/// Turns the replacement of an image into a commit in place. A creation, whose target does not exist, stays one.
struct InPlace {
    files: Files,
    inner: FaultyStorage,
    /// The temporary file whose writes go to the image.
    redirected: Option<PathBuf>,
}

/// An open file, and the header held back until the rest of the image is synced.
struct InPlaceFile {
    inner: FaultyFile,
    in_place: bool,
    header: Option<Vec<u8>>,
}

impl Storage for InPlace {
    type File = InPlaceFile;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<InPlaceFile> {
        let image = path.with_extension("");
        let in_place = mode == OpenMode::CreateTruncate && path.extension().is_some_and(|e| e == "tmp") && self.files.read(&image).is_some();
        if in_place {
            self.redirected = Some(path.to_owned());
        }
        let inner = self.inner.open(if in_place { &image } else { path }, mode)?;
        Ok(InPlaceFile { inner, in_place, header: None })
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut InPlaceFile) -> std::io::Result<u64> {
        self.inner.len(&mut f.inner)
    }
    fn set_len(&mut self, f: &mut InPlaceFile, len: u64) -> std::io::Result<()> {
        self.inner.set_len(&mut f.inner, len)
    }
    fn write_at(&mut self, f: &mut InPlaceFile, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        if f.in_place && offset == 0 {
            f.header = Some(buf.to_vec());
            return Ok(());
        }
        self.inner.write_at(&mut f.inner, offset, buf)
    }
    fn read_at(&mut self, f: &mut InPlaceFile, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.inner.read_at(&mut f.inner, offset, buf)
    }
    fn sync_data(&mut self, f: &mut InPlaceFile) -> std::io::Result<()> {
        self.inner.sync_data(&mut f.inner)?;
        let Some(header) = f.header.take() else { return Ok(()) };
        self.inner.write_at(&mut f.inner, 0, &header)?;
        self.inner.sync_data(&mut f.inner)
    }
    fn start_writeback(&mut self, f: &mut InPlaceFile) -> std::io::Result<()> {
        self.inner.start_writeback(&mut f.inner)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        if self.redirected.take_if(|redirected| redirected == from).is_some() {
            return Ok(());
        }
        self.inner.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.inner.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.inner.remove(path)
    }
}

impl Subject for OverwritesInPlace {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        let storage = InPlace { files: files.clone(), inner: files.storage(), redirected: None };
        launch(stream, order, storage, files.egress(), files.dlq())
    }
}

// The older image is then the only durable one, and it is lost from the first sync of its slots to the closing one.
// @spec NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1154, NC-GYM-CARD-PROOF-1119, NC-GYM-CARD-PROOF-1110
#[test]
fn a_second_run_that_overwrites_the_older_image_in_place_turns_every_case_red() {
    for (way, cuts) in Way::ALL.into_iter().zip([2, 2, 4]) {
        let result = run(way, Programs { second: &OverwritesInPlace, ..ENGINE });
        assert!(fails_otherwise(way, &result), "{:?}, {:?}", result.failures(), result.notes);
        assert_eq!(losing_cuts(&result), cuts, "{}", line(&result));
    }
}

/// Leaves out one sync of an image and reports it done.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Skips {
    /// The closing one of its first commit in place.
    Closing,
    /// That of its first temporary file, before the rename.
    BeforeRename,
}

struct Skipping<S> {
    inner: S,
    skips: Skips,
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
        let this_one = match self.skips {
            Skips::Closing => self.header_written,
            Skips::BeforeRename => !f.1,
        };
        if this_one && !self.skipped {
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

impl Subject for Skips {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        launch(stream, order, Skipping { inner: files.storage(), skips: *self, header_written: false, skipped: false }, files.egress(), files.dlq())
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

/// Refuses at the first restart and at no other.
#[derive(Default)]
struct RefusesOnce(AtomicBool);

impl Subject for RefusesOnce {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        let first = !self.0.swap(true, Ordering::SeqCst);
        if first {
            return Refuses { code: "NC-E-SAVEPOINT-INVALID", always: true }.run(files, stream, order);
        }
        Engine.run(files, stream, order)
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

// @spec NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1119, NC-GYM-CARD-PROOF-1110
#[test]
fn a_second_run_that_leaves_out_a_sync_of_an_image_turns_the_cases_of_survival_red() {
    for way in SURVIVING {
        for skips in [Skips::BeforeRename, Skips::Closing] {
            let result = run(way, Programs { second: &skips, ..ENGINE });
            assert!(fails_otherwise(way, &result), "{:?}, {:?}", result.failures(), result.notes);
            // A commit in place whose closing sync is missing is a loss to the next one alone, between its two syncs.
            let cuts = losing_cuts(&result);
            assert!(if skips == Skips::Closing { cuts == 2 } else { cuts > 2 }, "{}", line(&result));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1154, NC-GYM-CARD-PROOF-1119, NC-GYM-CARD-PROOF-1110
#[test]
fn a_restart_that_refuses_after_one_cut_or_after_every_one_turns_every_case_red() {
    for way in Way::ALL {
        let once = RefusesOnce::default();
        for restart in [&once as &dyn Subject, &Refuses { code: "NC-E-SAVEPOINT-INVALID", always: true }] {
            let result = run(way, Programs { restart, ..ENGINE });
            assert!(fails_otherwise(way, &result), "{:?}, {:?}", result.failures(), result.notes);
        }
    }
}

// Less than the accepted loss, or another one.
// @spec NC-GYM-CARD-PROOF-1154, NC-GYM-CARD-PROOF-1119, NC-GYM-CARD-PROOF-1110
#[test]
fn a_restart_that_succeeds_after_a_losing_cut_or_refuses_there_with_another_code_turns_the_accepted_limit_red() {
    let once = ForgivesOnce::default();
    for (what, restart) in [("one cut", &once as &dyn Subject), ("both cuts", &Forgives), ("another code", &Refuses { code: "NC-E-IO", always: false })] {
        let result = run(Way::FailedDirectorySync, Programs { restart, ..ENGINE });
        assert!(fails_otherwise(Way::FailedDirectorySync, &result), "{what}: {:?}, {:?}", result.failures(), result.notes);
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

// @spec NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1154, NC-GYM-CARD-PROOF-1110
#[test]
fn a_restart_with_wrong_outputs_turns_every_case_red() {
    for way in Way::ALL {
        let result = run(way, Programs { restart: &Spoils, ..ENGINE });
        assert!(fails_otherwise(way, &result), "{:?}, {:?}", result.failures(), result.notes);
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

// @spec NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1154, NC-GYM-CARD-PROOF-1110
#[test]
fn a_second_run_that_does_not_resume_from_the_unsynced_image_turns_the_cases_red() {
    for way in Way::ALL {
        let result = run(way, Programs { second: &TakesOlder, ..ENGINE });
        assert!(fails_otherwise(way, &result), "{:?}, {:?}", result.failures(), result.notes);
    }
}
