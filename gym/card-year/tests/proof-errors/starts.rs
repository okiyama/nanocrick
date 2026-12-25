// lane: proof-errors
//! What starts that failed, were killed or lost their power leave behind (`engine-design.md` §5.4, *The sinks*).

use super::made;
use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::NcError;
use nc_dst::scenario::HANG_LIMIT;
use nc_gym_card::proof::errors::files::{After, CallMade, Fault, Files, Injection, Kind, DIR, DLQ, EGRESS};
use nc_gym_card::proof::errors::{launch, Engine, Order, Ran, Subject};
use nc_gym_card::proof::rundir::{remove_results_with, DirOps};
use nc_gym_card::proof::sim::runner::{Ending, SweepStream};
use nc_gym_card::run::{create_sinks, Images};
use std::path::Path;

/// A way to create the sinks where no image file exists.
type Creates = fn(&Files) -> Result<(), NcError>;

fn anew(files: &Files) -> Result<(), NcError> {
    create_sinks(&mut files.storage(), Path::new(DIR), Images::Absent)
}

/// Creates what is missing, then syncs the directory so many times.
fn missing_only(files: &Files, syncs: usize) -> Result<(), NcError> {
    let mut storage = files.storage();
    let io = |e| NcError::io("sinks", e);
    for sink in [EGRESS, DLQ].map(Path::new) {
        if !storage.exists(sink).map_err(io)? {
            storage.open(sink, OpenMode::CreateTruncate).map_err(io)?;
        }
    }
    (0..syncs).try_for_each(|_| storage.sync_dir(Path::new(DIR))).map_err(io)
}

/// How a start that is not the last one ends.
#[derive(Clone, Copy, Debug)]
enum End {
    Fails(u64, Fault),
    Killed(u64),
    /// The sinks are there, both hold a record, and nothing was committed.
    BeforeTheFirstCommit,
}

/// Goes through every history of at most `depth` starts, each followed by the next one or by a power cut, and gives the
/// histories after which a start that reports success leaves a sink that a power cut takes. `seen` counts them all.
fn losing(files: &Files, creates: Creates, depth: usize, history: &mut Vec<(End, bool)>, seen: &mut u64, lost: &mut Vec<Vec<(End, bool)>>) {
    let last = files.next_process();
    creates(&last).unwrap();
    *seen += 1;
    let left = last.after_power_cut();
    if [EGRESS, DLQ].iter().any(|sink| left.read(Path::new(sink)).is_none_or(|bytes| !bytes.is_empty())) {
        lost.push(history.clone());
    }
    if depth == 0 {
        return;
    }
    let calls = last.calls().len() as u64;
    let strikes = (0..calls).flat_map(|call| [End::Fails(call, Fault::Io), End::Fails(call, Fault::Late), End::Killed(call)]);
    for end in strikes.chain([End::BeforeTheFirstCommit]) {
        let after = files.next_process();
        match end {
            End::Fails(call, fault) => after.inject(Some(Injection { call, fault, after: After::WorksAgain })),
            End::Killed(call) => after.kill_after(call),
            End::BeforeTheFirstCommit => {}
        }
        let ended = creates(&after);
        if matches!(end, End::BeforeTheFirstCommit) {
            ended.unwrap();
            [EGRESS, DLQ].iter().for_each(|sink| after.append_durable(Path::new(sink), &[7; 128]));
        } else {
            // A kill after the last call comes when `create_sinks` has returned.
            assert!(ended.is_err() || matches!(end, End::Killed(call) if call + 1 == calls), "{end:?}: {ended:?}");
        }
        for cut in [false, true] {
            let next = if cut { after.after_power_cut() } else { after.next_process() };
            history.push((end, cut));
            losing(&next, creates, depth - 1, history, seen, lost);
            history.pop();
        }
    }
}

fn histories(creates: Creates, depth: usize) -> (u64, Vec<Vec<(End, bool)>>) {
    let (mut seen, mut lost) = (0, Vec::new());
    losing(&Files::new(), creates, depth, &mut Vec::new(), &mut seen, &mut lost);
    (seen, lost)
}

// @spec NC-GYM-CARD-ENGINE-RUN-194
#[test]
fn after_any_three_starts_that_failed_were_killed_or_lost_power_created_sinks_survive_a_power_cut() {
    let (seen, lost) = histories(anew, 3);
    // 5 calls of a start into an empty directory, 3 ends for each and one more end, each with and without a power cut.
    assert!(seen > 32 * 32 * 32, "{seen}");
    assert!(lost.is_empty(), "{} of {seen}, first {:?}", lost.len(), lost.first());
}

// @spec NC-GYM-CARD-ENGINE-RUN-194
#[test]
fn sinks_that_are_only_created_when_missing_are_lost_after_one_failed_start_however_often_the_directory_is_synced() {
    for creates in [(|files| missing_only(files, 1)) as Creates, |files| missing_only(files, 3)] {
        let (_, lost) = histories(creates, 1);
        assert!(lost.iter().any(|history| matches!(history[..], [(End::Fails(_, Fault::Io), false)])), "{lost:?}");
    }
}

/// The run of a whole stream over `files`.
fn goes_on(files: &Files, partition: &'static [usize]) -> Ending {
    run_of(&Engine, files, partition)
}

fn run_of(program: &dyn Subject, files: &Files, partition: &'static [usize]) -> Ending {
    program.run(files, &made().stream, &Order { partition, stop_at: None, limit: HANG_LIMIT }).ending
}

/// A power cut after which the next run does not finish with the outputs of an undisturbed one.
struct Losing {
    call: u64,
    /// How the next run ended.
    ending: Ending,
    /// What the power cut left.
    left: Files,
}

fn finishes(files: &Files) -> Result<(), Ending> {
    let expected = &made().reference.baseline.outputs;
    let ending = goes_on(files, &[1, 1, 1]);
    let same = files.read(Path::new(EGRESS)).as_ref() == Some(&expected.egress) && files.read(Path::new(DLQ)).as_ref() == Some(&expected.dlq);
    if matches!(ending, Ending::Returned(_)) && same { Ok(()) } else { Err(ending) }
}

/// Cuts the power after every call of a run of `program` over `files`. Gives the calls of that run and the cuts that lose something.
fn cuts(program: &dyn Subject, files: &Files) -> (Vec<CallMade>, Vec<Losing>) {
    let whole = files.next_process();
    let ending = run_of(program, &whole, &[2, 1]);
    assert!(matches!(ending, Ending::Returned(_)), "{ending:?}");
    let calls = whole.calls();
    assert!(calls.len() > 100, "{}", calls.len());
    let mut losing = Vec::new();
    for call in 0..calls.len() as u64 {
        let cut = files.next_process();
        cut.kill_after(call);
        let _ = run_of(program, &cut, &[2, 1]);
        let left = cut.after_power_cut();
        if let Err(ending) = finishes(&left.next_process()) {
            losing.push(Losing { call, ending, left });
        }
    }
    (calls, losing)
}

/// Requires that a power cut after every call of a run over `files` leaves files that the next run finishes from.
fn survives_every_cut(files: &Files) {
    let (calls, losing) = cuts(&Engine, files);
    assert!(losing.is_empty(), "{} of {} cuts, first after call {}: {:?}", losing.len(), calls.len(), losing[0].call, losing[0].ending);
}

/// The files after a first start whose directory sync failed without effect.
fn after_a_failed_directory_sync() -> Files {
    let files = Files::new();
    let sync = made().reference.runs[0].calls[0].iter().position(|c| c.kind == Kind::SyncDir).unwrap() as u64;
    files.inject(Some(Injection { call: sync, fault: Fault::Io, after: After::WorksAgain }));
    assert!(matches!(goes_on(&files, &[3]), Ending::Failed(e) if e.code == "NC-E-IO"));
    assert!(files.read(Path::new(EGRESS)).is_some() && files.durable(Path::new(EGRESS)).is_none(), "the premise of these tests");
    files.next_process()
}

// @spec NC-GYM-CARD-ENGINE-RUN-194
#[test]
fn a_run_after_a_start_whose_directory_sync_failed_survives_a_power_cut_after_every_call() {
    survives_every_cut(&after_a_failed_directory_sync());
}

/// The engine, but the sinks an earlier start created keep their names.
struct KeepsNames;

/// Reports the removal of a sink done and leaves it.
struct Keeping<S>(S);

impl<S: Storage> Storage for Keeping<S> {
    type File = S::File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File> {
        self.0.open(path, mode)
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.0.exists(path)
    }
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64> {
        self.0.len(f)
    }
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()> {
        self.0.set_len(f, len)
    }
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        self.0.write_at(f, offset, buf)
    }
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.0.read_at(f, offset, buf)
    }
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        self.0.sync_data(f)
    }
    fn start_writeback(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        self.0.start_writeback(f)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.0.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.0.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        if [EGRESS, DLQ].map(Path::new).contains(&path) { Ok(()) } else { self.0.remove(path) }
    }
}

impl Subject for KeepsNames {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        launch(stream, order, Keeping(files.storage()), files.egress(), files.dlq())
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-194
#[test]
fn a_run_that_keeps_the_names_of_the_failed_start_loses_its_sinks_to_a_power_cut_after_its_last_call() {
    let (calls, losing) = cuts(&KeepsNames, &after_a_failed_directory_sync());
    let last = losing.last().expect("a cut that loses the sinks");
    assert_eq!(last.call, calls.len() as u64 - 1);
    assert!([EGRESS, DLQ].iter().all(|sink| last.left.read(Path::new(sink)).is_none()));
}

/// The removals of `--fresh` on files in memory.
struct Removes(Files);

impl DirOps for Removes {
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        let mut storage = self.0.storage();
        if storage.exists(path)? { storage.remove(path) } else { Ok(()) }
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.0.storage().sync_dir(dir)
    }
}

/// The files of a finished run after `--fresh`, whose directory sync works or fails without effect.
fn fresh(sync_works: bool) -> Files {
    let files = Files::new();
    assert!(matches!(goes_on(&files, &[3]), Ending::Returned(_)));
    let probe = files.next_process();
    remove_results_with(Path::new(DIR), &mut Removes(probe.clone())).unwrap();
    let sync = probe.calls().iter().position(|c| c.kind == Kind::SyncDir).unwrap() as u64;
    let files = files.next_process();
    if !sync_works {
        files.inject(Some(Injection { call: sync, fault: Fault::Io, after: After::WorksAgain }));
    }
    assert_eq!(remove_results_with(Path::new(DIR), &mut Removes(files.clone())).is_ok(), sync_works);
    files.next_process()
}

// @spec NC-GYM-CARD-PROOF-430
#[test]
fn a_run_after_a_fresh_that_synced_the_directory_survives_a_power_cut_after_every_call() {
    survives_every_cut(&fresh(true));
}

// A known break (`proof-design.md` §13.2): the removal of the old images is lost. A repair turns this test red.
#[test]
fn a_fresh_whose_directory_sync_failed_lets_a_power_cut_before_the_second_commit_bring_back_an_old_image() {
    let (calls, losing) = cuts(&Engine, &fresh(false));
    // A commit that creates its image renames it and syncs the directory; the second one replaces the last old image.
    let second = calls.iter().enumerate().filter(|(_, c)| c.kind == Kind::Rename).nth(1).unwrap().0 as u64;
    assert!(!losing.is_empty());
    for Losing { call, ending, left } in &losing {
        assert!(*call <= second, "after call {call}, the second commit is call {second}");
        assert!(matches!(ending, Ending::Failed(e) if e.code == "NC-E-SINK-SHORT"), "after call {call}: {ending:?}");
        let again = left.next_process();
        remove_results_with(Path::new(DIR), &mut Removes(again.clone())).unwrap();
        assert!(finishes(&again.next_process()).is_ok(), "after call {call}, another --fresh");
    }
}
