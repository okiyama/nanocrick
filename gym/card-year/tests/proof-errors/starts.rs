// lane: proof-errors
//! What starts that failed, were killed or lost their power leave behind (`engine-design.md` §5.4, *The sinks*).

use super::made;
use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::NcError;
use nc_dst::scenario::HANG_LIMIT;
use nc_gym_card::proof::errors::files::{After, Fault, Files, Injection, Kind, DIR, DLQ, EGRESS};
use nc_gym_card::proof::errors::{Engine, Order, Subject};
use nc_gym_card::proof::rundir::{remove_results_with, DirOps};
use nc_gym_card::proof::sim::runner::Ending;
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
    Engine.run(files, &made().stream, &Order { partition, stop_at: None, limit: HANG_LIMIT }).ending
}

/// Requires that a power cut after every call of a run over `files` leaves files that the next run finishes from.
fn survives_every_cut(files: &Files) {
    let whole = files.next_process();
    let ending = goes_on(&whole, &[2, 1]);
    assert!(matches!(ending, Ending::Returned(_)), "{ending:?}");
    let expected = &made().reference.baseline.outputs;
    let calls = whole.calls().len() as u64;
    let mut wrong = Vec::new();
    for call in 0..calls {
        let cut = files.next_process();
        cut.kill_after(call);
        let _ = goes_on(&cut, &[2, 1]);
        let left = cut.after_power_cut();
        let ending = goes_on(&left, &[1, 1, 1]);
        let same = left.read(Path::new(EGRESS)).as_ref() == Some(&expected.egress) && left.read(Path::new(DLQ)).as_ref() == Some(&expected.dlq);
        if !matches!(ending, Ending::Returned(_)) || !same {
            wrong.push(format!("after call {call}: {ending:?}"));
        }
    }
    assert!(calls > 100 && wrong.is_empty(), "{} of {calls} cuts, first {:?}", wrong.len(), wrong.first());
}

// @spec NC-GYM-CARD-ENGINE-RUN-194
#[test]
fn a_run_after_a_start_whose_directory_sync_failed_survives_a_power_cut_after_every_call() {
    let files = Files::new();
    let sync = made().reference.runs[0].calls[0].iter().position(|c| c.kind == Kind::SyncDir).unwrap() as u64;
    files.inject(Some(Injection { call: sync, fault: Fault::Io, after: After::WorksAgain }));
    assert!(matches!(goes_on(&files, &[3]), Ending::Failed(e) if e.code == "NC-E-IO"));
    assert!(files.read(Path::new(EGRESS)).is_some() && files.durable(Path::new(EGRESS)).is_none(), "the premise of this test");
    survives_every_cut(&files.next_process());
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

// The claim is false (`proof-design.md` §13.2): the removal of the old images is lost.
#[test]
#[ignore = "a known break"]
fn known_break_a_run_after_a_fresh_whose_directory_sync_failed_survives_a_power_cut_after_every_call() {
    survives_every_cut(&fresh(false));
}
