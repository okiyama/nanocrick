// lane: proof-errors
//! Programs with a defect: each must fail the suite under the name of the assertion it breaks.

use super::{failed, made};
use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::{NcError, RunReport, Sink, StopReason, WireRecord};
use nc_dst::scenario::HANG_LIMIT;
use nc_gym_card::proof::errors::cases::{error_cases, ErrorCase};
use nc_gym_card::proof::errors::files::{After, CallMade, Fault, Files, Injection, Kind, DLQ, EGRESS};
use nc_gym_card::proof::errors::judge::{judge_calls, judge_counted, judge_panic, judge_report, predicted_position, COUNTED, DURABLE, NO_CALL_AFTER, NO_PANIC, ORACLE, REPORTS, RESUMES};
use nc_gym_card::proof::errors::{launch, run_case, run_oracle_case, Engine, ErrorOutcome, Order, Programs, Ran, Subject};
use nc_gym_card::proof::image::{export_bytes, Image};
use nc_gym_card::proof::memory::run_in_memory;
use nc_gym_card::proof::sim::judge::{FINISHES, INVARIANTS, NO_HANG, OUTPUTS};
use nc_gym_card::proof::sim::runner::{Ending, SweepStream};
use nc_gym_card::proof::sim::tally::CaseResult;
use nc_gym_card::proof::Scale;
use nc_gym_card::run::Topology;
use std::io;
use std::path::Path;
use std::time::Duration;

/// What a program does when a call returns an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On {
    /// What the engine expects: it is told.
    Tells,
    /// Goes on as if nothing had happened.
    Swallows,
    /// Tries once more.
    Retries,
    Panics,
    /// Does not come back.
    Hangs,
}

impl On {
    fn answer<E>(self, mut call: impl FnMut() -> Result<(), E>) -> Result<(), E> {
        let Err(error) = call() else { return Ok(()) };
        match self {
            On::Tells => Err(error),
            On::Swallows => Ok(()),
            On::Retries => call(),
            On::Panics => panic!("a defective program panics on an error"),
            On::Hangs => loop {
                std::thread::park();
            },
        }
    }
}

/// The engine behind seams that mistreat errors.
#[derive(Clone, Copy, Debug)]
struct Careless {
    push: On,
    sync: On,
    write_at: On,
}

const CAREFUL: Careless = Careless { push: On::Tells, sync: On::Tells, write_at: On::Tells };

struct CarelessSink<S> {
    inner: S,
    how: Careless,
    records: u64,
}

impl<S: Sink> Sink for CarelessSink<S> {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.records += recs.len() as u64;
        let inner = &mut self.inner;
        self.how.push.answer(|| inner.push(recs))
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        let inner = &mut self.inner;
        self.how.sync.answer(|| inner.sync().map(drop))?;
        Ok(self.records)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.records = record_count;
        self.inner.truncate(record_count)
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.inner.len_records()
    }
}

struct CarelessStorage<S> {
    inner: S,
    how: Careless,
}

impl<S: Storage> Storage for CarelessStorage<S> {
    type File = S::File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> io::Result<S::File> {
        self.inner.open(path, mode)
    }
    fn exists(&mut self, path: &Path) -> io::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut S::File) -> io::Result<u64> {
        self.inner.len(f)
    }
    fn set_len(&mut self, f: &mut S::File, len: u64) -> io::Result<()> {
        self.inner.set_len(f, len)
    }
    fn write_at(&mut self, f: &mut S::File, offset: u64, buf: &[u8]) -> io::Result<()> {
        let inner = &mut self.inner;
        self.how.write_at.answer(|| inner.write_at(f, offset, buf))
    }
    fn read_at(&mut self, f: &mut S::File, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        self.inner.read_at(f, offset, buf)
    }
    fn sync_data(&mut self, f: &mut S::File) -> io::Result<()> {
        self.inner.sync_data(f)
    }
    fn start_writeback(&mut self, f: &mut S::File) -> io::Result<()> {
        self.inner.start_writeback(f)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.inner.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        self.inner.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.inner.remove(path)
    }
}

impl Subject for Careless {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        let sink = |inner| CarelessSink { inner, how: *self, records: 0 };
        launch(stream, order, CarelessStorage { inner: files.storage(), how: *self }, sink(files.egress()), sink(files.dlq()))
    }
}

/// Calls something before or after the engine runs.
struct Around<B: Fn(&Files) + Sync, A: Fn(&Files) + Sync> {
    before: B,
    after: A,
}

impl<B: Fn(&Files) + Sync, A: Fn(&Files) + Sync> Subject for Around<B, A> {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        (self.before)(files);
        let ran = Engine.run(files, stream, order);
        (self.after)(files);
        ran
    }
}

/// Ends as told and runs nothing.
struct Ends(fn() -> Ending);

impl Subject for Ends {
    fn run(&self, _: &Files, _: &SweepStream, _: &Order) -> Ran {
        Ran { ending: self.0(), last_seek: None }
    }
}

/// The case of this kind, error and continuation in the run from record 0 whose earlier calls `fits` accepts.
fn case(kind: Kind, fault: Fault, after: After, fits: impl Fn(&[CallMade]) -> bool) -> ErrorCase {
    let reference = &made().reference;
    let calls = &reference.runs[0].calls[0];
    let cases = error_cases("hostile-short", reference, Scale::Release);
    let found = cases.into_iter().find(|c| (c.from, c.kind, c.fault, c.after) == (0, kind, fault, after) && fits(&calls[..c.call as usize]));
    found.unwrap_or_else(|| panic!("no case {kind:?} {fault:?} {after:?}"))
}

/// Whether both images exist and an egress record was pushed since the last sync: the middle of a run.
fn under_way(before: &[CallMade]) -> bool {
    before.iter().filter(|c| c.kind == Kind::Rename).count() == 2 && before.iter().rev().take_while(|c| c.kind != Kind::EgressSync).any(|c| c.kind == Kind::EgressPush)
}

fn both_images(before: &[CallMade]) -> bool {
    before.iter().filter(|c| c.kind == Kind::Rename).count() == 2
}

fn judged(case: &ErrorCase, first: &dyn Subject, next: &dyn Subject) -> ErrorOutcome {
    run_case(&made().stream, &made().reference, case, Programs { first, next }, HANG_LIMIT)
}

// @spec NC-GYM-CARD-PROOF-942, NC-GYM-CARD-PROOF-943, NC-GYM-CARD-PROOF-944, NC-GYM-CARD-PROOF-945, NC-GYM-CARD-PROOF-946, NC-GYM-CARD-PROOF-947
#[test]
fn the_engine_passes_the_cases_that_the_defective_programs_fail() {
    for case in [
        case(Kind::EgressSync, Fault::Io, After::WorksAgain, under_way),
        case(Kind::EgressPush, Fault::Short, After::KeepsFailing, under_way),
        case(Kind::DlqSync, Fault::Io, After::WorksAgain, dead_letters_pending),
        case(Kind::WriteAt, Fault::Full, After::WorksAgain, both_images),
        case(Kind::Rename, Fault::Late, After::WorksAgain, |_| true),
        // Before the first image: the next run starts at record 0.
        case(Kind::Rename, Fault::Io, After::WorksAgain, |before| before.iter().all(|c| c.kind != Kind::Rename)),
    ] {
        for (first, next) in [(&Engine as &dyn Subject, &Engine as &dyn Subject), (&CAREFUL, &CAREFUL)] {
            let outcome = judged(&case, first, next);
            assert!(outcome.result.passed(), "{:?}", outcome.result.failures());
            assert_eq!(outcome.result.faults.len(), 2);
        }
    }
}

fn dead_letters_pending(before: &[CallMade]) -> bool {
    both_images(before) && before.iter().rev().take_while(|c| c.kind != Kind::DlqSync).any(|c| c.kind == Kind::DlqPush)
}

// The program that swallows a failed sync and reports success.
// @spec NC-GYM-CARD-PROOF-942, NC-GYM-CARD-PROOF-1110
#[test]
fn a_program_that_swallows_a_failed_sync_and_reports_success_fails_by_name() {
    for (kind, fits) in [(Kind::EgressSync, under_way as fn(&[CallMade]) -> bool), (Kind::DlqSync, dead_letters_pending)] {
        let outcome = judged(&case(kind, Fault::Io, After::WorksAgain, fits), &Careless { sync: On::Swallows, ..CAREFUL }, &Engine);
        assert!(failed(&outcome.result).contains(&REPORTS), "{kind:?}: {:?}", outcome.result.failures());
    }
}

// @spec NC-GYM-CARD-PROOF-942, NC-GYM-CARD-PROOF-1110
#[test]
fn a_program_that_ignores_a_failed_push_and_stops_at_a_later_error_fails_by_name() {
    let outcome = judged(&case(Kind::EgressPush, Fault::Io, After::KeepsFailing, under_way), &Careless { push: On::Swallows, ..CAREFUL }, &Engine);
    assert!(failed(&outcome.result).contains(&REPORTS), "{:?}", outcome.result.failures());
}

// @spec NC-GYM-CARD-PROOF-942, NC-GYM-CARD-PROOF-943, NC-GYM-CARD-PROOF-1110
#[test]
fn success_another_code_another_text_a_panic_and_a_hang_are_each_no_report_of_the_error() {
    let report = |ending: Ending, injected: Option<&str>| {
        let mut result = CaseResult::new("c", &[]);
        judge_report(&ending, injected, &mut result);
        failed(&result) == [REPORTS]
    };
    let failure = |code, text: &str| Ending::Failed(NcError::new(code, text));
    assert!(!report(failure("NC-E-IO", "/sim/sp.a: injected at call 7"), Some("injected at call 7")));
    assert!(report(failure("NC-E-IO", "/sim/sp.a: injected at call 71"), Some("injected at call 7")));
    assert!(report(failure("NC-E-SAVEPOINT-INVALID", "injected at call 7"), Some("injected at call 7")));
    let mut another_exit = NcError::new("NC-E-IO", "/sim/sp.a: injected at call 7");
    another_exit.exit_code = 70;
    assert!(report(Ending::Failed(another_exit), Some("injected at call 7")));
    assert!(report(failure("NC-E-IO", "/sim/sp.a: injected at call 7"), None));
    assert!(report(Ending::Returned(RunReport { records_in: 9, records_out: 1, records_dlq: 0, records_dropped: 0, records_control: 1, epochs_committed: 1, last_epoch: 9, stop: StopReason::EndOfStream }), Some("injected at call 7")));
    assert!(report(Ending::Panicked("injected at call 7".into()), Some("injected at call 7")));
    assert!(report(Ending::Hung, Some("injected at call 7")));

    let panicked = |ending: Ending| {
        let mut result = CaseResult::new("c", &[]);
        judge_panic(&ending, &mut result);
        failed(&result) == [NO_PANIC]
    };
    assert!(panicked(Ending::Panicked("any".into())));
    assert!(panicked(failure("NC-E-INVARIANT", "stage thread panicked")));
    assert!(panicked(failure("NC-E-OPERATOR-TRAP", "panic")));
    assert!(!panicked(failure("NC-E-IO", "/sim/sp.a: injected at call 7")));
}

// @spec NC-GYM-CARD-PROOF-942, NC-GYM-CARD-PROOF-947, NC-GYM-CARD-PROOF-1110
#[test]
fn a_program_that_does_not_end_after_the_error_and_one_that_hangs_as_the_next_run_fail_by_name() {
    let case = case(Kind::EgressSync, Fault::Io, After::WorksAgain, under_way);
    let limit = Duration::from_secs(3);
    let outcome = run_case(&made().stream, &made().reference, &case, Programs { first: &Careless { sync: On::Hangs, ..CAREFUL }, next: &Engine }, limit);
    assert!(failed(&outcome.result).contains(&NO_HANG), "{:?}", outcome.result.failures());
    let outcome = judged(&case, &Engine, &Ends(|| Ending::Hung));
    assert!(failed(&outcome.result).contains(&NO_HANG), "{:?}", outcome.result.failures());
}

// @spec NC-GYM-CARD-PROOF-943, NC-GYM-CARD-PROOF-1110
#[test]
fn a_program_that_panics_on_the_error_fails_by_name_as_the_first_run_and_as_the_next() {
    let case = case(Kind::EgressSync, Fault::Io, After::WorksAgain, under_way);
    let outcome = judged(&case, &Careless { sync: On::Panics, ..CAREFUL }, &Engine);
    assert!(failed(&outcome.result).contains(&NO_PANIC), "{:?}", outcome.result.failures());
    let outcome = judged(&case, &Engine, &Ends(|| Ending::Panicked("the next run".into())));
    assert!(failed(&outcome.result).contains(&NO_PANIC), "{:?}", outcome.result.failures());
}

// @spec NC-GYM-CARD-PROOF-944, NC-GYM-CARD-PROOF-1110
#[test]
fn a_program_that_goes_on_with_its_commit_after_a_failed_write_fails_by_name() {
    let outcome = judged(&case(Kind::WriteAt, Fault::Io, After::WorksAgain, both_images), &Careless { write_at: On::Swallows, ..CAREFUL }, &Engine);
    assert!(failed(&outcome.result).contains(&NO_CALL_AFTER), "{:?}", outcome.result.failures());
}

// @spec NC-GYM-CARD-PROOF-944
#[test]
fn only_a_call_of_the_storage_seam_after_the_failed_one_breaks_the_requirement() {
    let call = |kind| CallMade { kind, path: "/sim/x".into(), offset: 0, len: 0 };
    let calls = [Kind::Exists, Kind::EgressSync, Kind::DlqSync, Kind::Exists].map(call);
    for (fails, end, holds) in [(1, 2, true), (1, 3, true), (1, 4, false), (2, 4, false)] {
        let mut result = CaseResult::new("c", &[]);
        judge_calls(&calls[..end], fails, &mut result);
        assert_eq!(failed(&result).is_empty(), holds, "call {fails} of {end}");
        assert_eq!(result.checks[0].name, NO_CALL_AFTER);
    }
}

// The program that commits after a failed write of output, or after a sync that failed.
// @spec NC-GYM-CARD-PROOF-945, NC-GYM-CARD-PROOF-940, NC-GYM-CARD-PROOF-1110
#[test]
fn a_program_that_commits_records_that_were_not_written_or_not_synced_fails_by_name() {
    let push = case(Kind::EgressPush, Fault::Io, After::WorksAgain, under_way);
    let sync = case(Kind::DlqSync, Fault::Io, After::WorksAgain, dead_letters_pending);
    for (case, how) in [(&push, Careless { push: On::Swallows, ..CAREFUL }), (&sync, Careless { sync: On::Swallows, ..CAREFUL }), (&sync, Careless { sync: On::Retries, ..CAREFUL })] {
        let outcome = judged(case, &how, &Engine);
        assert!(failed(&outcome.result).contains(&COUNTED), "{}, {how:?}: {:?}", case.id, outcome.result.failures());
        assert!(outcome.images > 0);
    }
}

// @spec NC-GYM-CARD-PROOF-945
#[test]
fn counted_records_are_looked_for_in_the_durable_bytes_of_both_sinks_and_the_images_are_counted() {
    let made = made();
    let files = made.reference.runs[2].left.next_process();
    let judged = |files: &Files| {
        let mut result = CaseResult::new("c", &[]);
        let images = judge_counted(files, &made.reference.baseline, &mut result);
        (images, failed(&result))
    };
    assert_eq!(judged(&files), (2, vec![]));
    assert_eq!(judged(&Files::new()), (0, vec![]));
    // An image whose header counts another number than the run without errors.
    for (egress, dlq) in [(1, 0), (0, 1)] {
        let mut baseline = made.reference.baseline.clone();
        let epoch = made.reference.runs[2].from as usize - 1;
        baseline.timeline.epochs[epoch].egress -= egress;
        baseline.timeline.epochs[epoch].dlq -= dlq;
        let mut result = CaseResult::new("c", &[]);
        judge_counted(&files, &baseline, &mut result);
        assert_eq!(failed(&result), [COUNTED]);
    }
    for path in [EGRESS, DLQ] {
        // Seen as before and no longer durable: cut to nothing, synced, written again.
        let other = files.next_process();
        let bytes = other.read(Path::new(path)).unwrap();
        let mut storage = other.storage();
        let mut f = storage.open(Path::new(path), OpenMode::ReadWrite).unwrap();
        storage.set_len(&mut f, 0).unwrap();
        storage.sync_data(&mut f).unwrap();
        storage.write_at(&mut f, 0, &bytes).unwrap();
        assert_eq!(judged(&other), (2, vec![COUNTED]), "{path}");
        storage.sync_data(&mut f).unwrap();
        assert_eq!(judged(&other), (2, vec![]), "{path}");
    }
}

// @spec NC-GYM-CARD-PROOF-946
#[test]
fn the_next_run_is_predicted_from_the_calls_an_epoch_counts_once_its_image_is_in_place() {
    let call = |kind, path: &str, offset| CallMade { kind, path: path.into(), offset, len: 0 };
    let calls = [
        call(Kind::EgressSync, EGRESS, 0),
        call(Kind::DlqSync, DLQ, 0),
        call(Kind::WriteAt, "/sim/sp.a.tmp", 0),
        call(Kind::SyncData, "/sim/sp.a.tmp", 0),
        call(Kind::Rename, "/sim/sp.a", 0),
        call(Kind::SyncDir, "/sim", 0),
        call(Kind::EgressSync, EGRESS, 0),
        call(Kind::DlqSync, DLQ, 0),
        call(Kind::WriteAt, "/sim/sp.b", 4096),
        call(Kind::SyncData, "/sim/sp.b", 0),
        call(Kind::WriteAt, "/sim/sp.b", 0),
        call(Kind::SyncData, "/sim/sp.b", 0),
        call(Kind::EgressPush, EGRESS, 0),
    ];
    for (failed, fault, commits) in [
        (0, Fault::Late, 0),
        (2, Fault::Late, 0),
        (4, Fault::Io, 0),
        (4, Fault::Full, 0),
        (4, Fault::Late, 1),
        (5, Fault::Io, 1),
        (6, Fault::Late, 1),
        (7, Fault::Io, 1),
        (8, Fault::Late, 1),
        (9, Fault::Late, 1),
        (10, Fault::Io, 1),
        (10, Fault::Full, 1),
        (10, Fault::Short, 2),
        (10, Fault::Late, 2),
        (11, Fault::Io, 2),
        (12, Fault::Short, 2),
    ] {
        for from in [0, 4] {
            // The calls after the failed one are those of a run without errors and must not count.
            assert_eq!(predicted_position(&calls, failed, fault, from), from + commits, "call {failed}, {fault:?}, from {from}");
        }
    }
}

/// Removes images: the newest one, or all.
fn remove_images(files: &Files, all: bool) {
    let header = |path: &str| {
        let bytes = files.read(Path::new(path))?;
        Some((nanocrick::savepoint::validate_bytes(&bytes).ok()?.epoch_id, path.to_owned()))
    };
    let mut images: Vec<(u64, String)> = ["/sim/sp.a", "/sim/sp.b"].into_iter().filter_map(header).collect();
    images.sort();
    let keep = if all { 0 } else { images.len() - 1 };
    for (_, path) in &images[keep..] {
        files.storage().remove(Path::new(path)).unwrap();
    }
}

// Both programs end with the right output, so nothing but the epoch they resume from gives them away.
// @spec NC-GYM-CARD-PROOF-946, NC-GYM-CARD-PROOF-1110
#[test]
fn a_next_run_without_the_newest_image_or_from_record_0_fails_by_name_and_by_nothing_else() {
    let case = case(Kind::EgressPush, Fault::Io, After::WorksAgain, under_way);
    for all in [false, true] {
        let outcome = judged(&case, &Engine, &Around { before: |files: &Files| remove_images(files, all), after: |_: &Files| () });
        assert_eq!(failed(&outcome.result), [RESUMES], "{:?}", outcome.result.failures());
    }
}

// @spec NC-GYM-CARD-PROOF-947, NC-GYM-CARD-PROOF-1110
#[test]
fn a_next_run_that_ends_with_an_error_or_changes_a_byte_of_a_dead_letter_fails_by_name() {
    let case = case(Kind::EgressPush, Fault::Io, After::WorksAgain, under_way);
    let outcome = judged(&case, &Engine, &Ends(|| Ending::Failed(NcError::new("NC-E-IO", "the next run"))));
    assert!(failed(&outcome.result).contains(&FINISHES), "{:?}", outcome.result.failures());
    let flip = |files: &Files| {
        let mut storage = files.storage();
        let mut f = storage.open(Path::new(DLQ), OpenMode::ReadWrite).unwrap();
        let mut byte = [0];
        storage.read_at(&mut f, 200, &mut byte).unwrap();
        storage.write_at(&mut f, 200, &[byte[0] ^ 1]).unwrap();
    };
    let outcome = judged(&case, &Engine, &Around { before: |_: &Files| (), after: flip });
    assert_eq!(failed(&outcome.result), [OUTPUTS], "{:?}", outcome.result.failures());
}

// A program sees the right bytes; the disk does not have them.
// @spec NC-GYM-CARD-PROOF-947, NC-GYM-CARD-PROOF-1110
#[test]
fn a_next_run_that_leaves_a_sink_unsynced_fails_by_name_and_by_nothing_else() {
    let case = case(Kind::EgressPush, Fault::Io, After::WorksAgain, under_way);
    for path in [EGRESS, DLQ] {
        let rewrite = |files: &Files| {
            let bytes = files.read(Path::new(path)).unwrap();
            let mut storage = files.storage();
            let mut f = storage.open(Path::new(path), OpenMode::ReadWrite).unwrap();
            storage.set_len(&mut f, 0).unwrap();
            storage.sync_data(&mut f).unwrap();
            storage.write_at(&mut f, 0, &bytes).unwrap();
        };
        let outcome = judged(&case, &Engine, &Around { before: |_: &Files| (), after: rewrite });
        assert_eq!(failed(&outcome.result), [DURABLE], "{:?}", outcome.result.failures());
    }
}

// The names of the sinks are lost to every later sync of the directory, so the next run has to give them anew.
// @spec NC-GYM-CARD-PROOF-947, NC-GYM-CARD-ENGINE-RUN-193
#[test]
fn after_a_failed_directory_sync_of_the_first_start_the_next_run_leaves_sinks_that_a_power_cut_does_not_take() {
    for fault in [Fault::Io, Fault::Full, Fault::Late] {
        for after in [After::WorksAgain, After::KeepsFailing] {
            let case = case(Kind::SyncDir, fault, after, |before| before.iter().all(|c| c.kind != Kind::EgressPush));
            let outcome = judged(&case, &Engine, &Engine);
            assert!(outcome.result.passed(), "{:?}", outcome.result.failures());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-937
#[test]
fn a_case_of_a_run_that_the_reference_does_not_have_fails() {
    let case = ErrorCase { from: 99, ..case(Kind::EgressPush, Fault::Io, After::WorksAgain, under_way) };
    let failures = judged(&case, &Engine, &Engine).result.failures();
    assert!(failures.iter().any(|f| f.contains("position 99")), "{failures:?}");
}

// The next run leaves an image that is valid and whose slot of the first account is nonsense.
// @spec NC-GYM-CARD-PROOF-947, NC-GYM-CARD-PROOF-1110
#[test]
fn a_final_image_that_violates_an_invariant_fails_by_name() {
    let slot = made().stream.constants.auth(0) as usize * 64;
    let forge = |files: &Files| {
        let image = |path: &str| Some((path.to_owned(), Image::from_bytes(&files.read(Path::new(path))?).ok()?));
        let (path, mut image) = ["/sim/sp.a", "/sim/sp.b"].into_iter().filter_map(image).max_by_key(|(_, image)| image.header.epoch_id).unwrap();
        image.slots[slot..slot + 64].iter_mut().for_each(|byte| *byte ^= 0x55);
        let mut storage = files.storage();
        let mut f = storage.open(Path::new(&path), OpenMode::ReadWrite).unwrap();
        storage.write_at(&mut f, 0, &export_bytes(&image)).unwrap();
        let bytes = files.read(Path::new(&path)).unwrap();
        assert!(nanocrick::savepoint::validate_bytes(&bytes).is_ok(), "the forged image has to be valid");
    };
    let case = case(Kind::EgressPush, Fault::Io, After::WorksAgain, under_way);
    let outcome = judged(&case, &Engine, &Around { before: |_: &Files| (), after: forge });
    assert!(failed(&outcome.result).contains(&INVARIANTS), "{:?}", outcome.result.failures());
}

// @spec NC-GYM-CARD-PROOF-948, NC-GYM-CARD-PROOF-1110
#[test]
fn the_run_without_errors_agrees_with_the_oracle_and_one_with_a_changed_egress_record_fails_by_name() {
    let made = made();
    let run = || run_in_memory(&made.stream.manifest, made.stream.records.clone(), &Topology::default(), true).unwrap();
    let result = run_oracle_case(&made.stream, &made.reference, run());
    assert!(result.passed() && result.checks.iter().any(|c| c.name == ORACLE), "{:?}", result.failures());
    assert_eq!(result.id, "hostile-short:oracle");
    let mut changed = run();
    changed.egress[128 * 3 + 40] ^= 1;
    // The reference has the same defect, so it is the oracle that tells.
    let mut reference = made.reference.clone();
    reference.baseline.outputs.egress.clone_from(&changed.egress);
    assert_eq!(failed(&run_oracle_case(&made.stream, &reference, changed)), [ORACLE]);
    // And one that agrees with the oracle and is not the run the cases are compared with.
    assert_eq!(failed(&run_oracle_case(&made.stream, &reference, run())), [ORACLE]);
}

/// Runs over other files, so the error is never met.
struct Elsewhere;

impl Subject for Elsewhere {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        Engine.run(&files.next_process(), stream, order)
    }
}

// @spec NC-GYM-CARD-PROOF-1115, NC-GYM-CARD-PROOF-1110
#[test]
fn an_error_that_the_run_never_got_has_not_landed_and_fails_the_case() {
    let case = case(Kind::EgressPush, Fault::Io, After::WorksAgain, under_way);
    let outcome = judged(&case, &Elsewhere, &Engine);
    assert!(!outcome.result.passed());
    assert!(outcome.result.faults.len() == 2 && outcome.result.faults.iter().all(|(_, landed)| !landed), "{:?}", outcome.result.faults);
}

// @spec NC-GYM-CARD-PROOF-1115
#[test]
fn an_error_has_been_returned_only_after_its_call() {
    let files = Files::new();
    files.inject(Some(Injection { call: 1, fault: Fault::Io, after: After::WorksAgain }));
    let mut egress = files.egress();
    egress.sync().unwrap();
    assert_eq!(files.returned(), None);
    let error = egress.sync().unwrap_err().to_string();
    assert!(error.contains(&files.returned().unwrap()));
}
