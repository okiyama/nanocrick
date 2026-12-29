// lane: proof-errors
//! B-072: a restart from an image that is not on the disk, and a power cut after it (`proof-design.md` §6.6).

use super::cases::{finished, writes_header, Reference};
use super::files::{After, CallMade, Fault, Files, Injection, Kind};
use super::judge::{LOSES, SURVIVES};
use super::{outputs, Order, Ran, Subject};
use crate::proof::sim::judge::{judge_ending, NO_HANG};
use crate::proof::sim::runner::{offset_of, Ending, SweepStream, PARTITIONS};
use crate::proof::sim::tally::{or_ended, CaseResult};
use nanocrick::savepoint::validate_bytes;
use nc_dst::scenario::{differing, image_paths};
use std::collections::BTreeSet;
use std::ops::Range;
use std::time::Duration;

/// How the first run leaves an image that is complete and not durable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// The closing sync of its first commit in place fails without effect.
    FailedSync,
    /// It is killed after the header write of that commit.
    Kill,
    /// The directory sync of its second creation fails without effect.
    FailedDirectorySync,
}

impl Way {
    /// Every one.
    pub const ALL: [Way; 3] = [Way::FailedSync, Way::Kill, Way::FailedDirectorySync];
    /// `<stream>:unsynced-image:<way>`.
    pub fn id(self, stream: &str) -> String {
        let way = match self {
            Way::FailedSync => "failed-sync",
            Way::Kill => "kill",
            Way::FailedDirectorySync => "failed-directory-sync",
        };
        format!("{stream}:unsynced-image:{way}")
    }
    /// The position in the barrier list of the epoch whose image is left.
    const fn position(self) -> u64 {
        match self {
            Way::FailedSync | Way::Kill => 3,
            Way::FailedDirectorySync => 2,
        }
    }
    /// The first commit of the second run, from 0, that overwrites the only durable image; every second one after it
    /// does so too. `None` where nothing may be lost.
    const fn first_losing_commit(self) -> Option<usize> {
        match self {
            Way::FailedSync | Way::Kill => None,
            Way::FailedDirectorySync => Some(2),
        }
    }
    /// The assertion of the case.
    const fn assertion(self) -> &'static str {
        match self {
            Way::FailedSync | Way::Kill => SURVIVES,
            Way::FailedDirectorySync => LOSES,
        }
    }
    /// Sets the files so that a first run that makes `calls` ends where this way has it. `None` when it makes no such call.
    fn strike(self, files: &Files, calls: &[CallMade]) -> Option<()> {
        let header = calls.iter().position(writes_header)?;
        let (call, sync) = match self {
            Way::Kill => {
                files.kill_after(header as u64);
                return Some(());
            }
            Way::FailedSync => (header + 1, Kind::SyncData),
            Way::FailedDirectorySync => (calls.iter().enumerate().filter(|(_, c)| c.kind == Kind::Rename).nth(1)?.0 + 1, Kind::SyncDir),
        };
        files.inject(Some(Injection { call: call as u64, fault: Fault::Io, after: After::WorksAgain }));
        (calls.get(call)?.kind == sync).then_some(())
    }
}

/// The fewest commits of the second run: the accepted loss comes with the third and is seen again with the fifth.
const COMMITS: usize = 5;

/// The three programs of a case.
#[derive(Clone, Copy)]
pub struct Programs<'a> {
    /// The run that leaves the image.
    pub first: &'a dyn Subject,
    /// The run over it, during which the power fails.
    pub second: &'a dyn Subject,
    /// The restart after the cut.
    pub restart: &'a dyn Subject,
}

/// Runs one way into the break and every cut after it. The one note of the result is the line that says what the case
/// found (PROOF-1119).
// @spec NC-GYM-CARD-PROOF-954, NC-GYM-CARD-PROOF-1111, NC-GYM-CARD-PROOF-1118, NC-GYM-CARD-PROOF-1119, NC-GYM-CARD-PROOF-1160, NC-GYM-CARD-PROOF-1161
pub fn run_unsynced(stream: &SweepStream, reference: &Reference, way: Way, programs: Programs<'_>, limit: Duration) -> CaseResult {
    let id = way.id(&stream.name);
    or_ended(
        || {
            let mut result = CaseResult::new(id.as_str(), &[NO_HANG, way.assertion()]);
            let verdict = attack(stream, reference, way, programs, limit, &mut result);
            let (holds, line) = match (&verdict, way.first_losing_commit()) {
                (Verdict::NothingLost, None) => (true, "survives: the engine closes this way into B-072 of BREAKS.md".to_owned()),
                (Verdict::NothingLost, Some(_)) => (false, "does not show the accepted limit of B-072 of BREAKS.md".to_owned()),
                (Verdict::AcceptedLimit, _) => (true, "shows the accepted limit of B-072 of BREAKS.md".to_owned()),
                (Verdict::Other(why), _) => (false, format!("failed: {why}")),
            };
            result.check(way.assertion(), holds, || line.clone());
            result.notes.push(format!("{id}: {line}"));
            result
        },
        |why| CaseResult { id: id.clone(), error: Some(why), ..CaseResult::default() },
    )
}

/// What a case came to.
#[derive(Debug)]
enum Verdict {
    /// The second run resumed as it has to and nothing was lost at any cut.
    NothingLost,
    /// Exactly the loss that the engine's decision accepts.
    AcceptedLimit,
    /// Anything else.
    Other(String),
}

/// What the restart after a cut came to.
#[derive(Debug, PartialEq, Eq)]
enum AfterCut {
    /// No valid image, and `NC-E-SAVEPOINT-INVALID`.
    Lost,
    /// A valid image, and the outputs of a run without errors.
    Right,
    Other(String),
}

fn attack(stream: &SweepStream, reference: &Reference, way: Way, programs: Programs<'_>, limit: Duration, result: &mut CaseResult) -> Verdict {
    let mut run = |program: &dyn Subject, files: &Files, partition| -> Ran {
        let ran = program.run(files, stream, &Order { partition, stop_at: None, limit });
        judge_ending(&ran.ending, result);
        ran
    };
    let files = Files::new();
    if way.strike(&files, &reference.runs[0].calls[0]).is_none() {
        return Verdict::Other("the run without errors does not make the call that is to fail".to_owned());
    }
    let first = run(programs.first, &files, PARTITIONS[0]);
    if !matches!(first.ending, Ending::Failed(_)) {
        return Verdict::Other(format!("the first run was to end with an error, it ended with {:?}", first.ending));
    }

    let whole = files.next_process();
    let second = run(programs.second, &whole, PARTITIONS[1]);
    let required = offset_of(&reference.baseline.timeline, way.position());
    if required.is_none() || second.last_seek != required {
        return Verdict::Other(format!("the second run was to resume at record {required:?}, it did at {:?}", second.last_seek));
    }
    let calls = whole.calls();
    let commits = commits(&calls);
    if commits.len() < COMMITS || !finished(&second) {
        return Verdict::Other(format!("the second run was to reach the end of the stream over {COMMITS} commits or more, it made {} and ended with {:?}", commits.len(), second.ending));
    }

    let (mut lost, mut others) = (BTreeSet::new(), Vec::new());
    for cut in 0..calls.len() {
        let files = files.next_process();
        files.kill_after(cut as u64);
        run(programs.second, &files, PARTITIONS[1]);
        let left = files.after_power_cut();
        let has_image = image_paths().iter().filter_map(|path| left.read(path)).any(|bytes| validate_bytes(&bytes).is_ok());
        let restart = run(programs.restart, &left, PARTITIONS[2]);
        match judged(reference, &left, has_image, &restart) {
            AfterCut::Lost => drop(lost.insert(cut)),
            AfterCut::Right => {}
            AfterCut::Other(why) => others.push(format!("after call {cut}, {:?}: {why}", calls[cut].kind)),
        }
    }
    if let Some(first) = others.first() {
        return Verdict::Other(format!("{} cuts led neither to the loss of both images nor to the right outputs, first {first}", others.len()));
    }
    if lost.is_empty() {
        return Verdict::NothingLost;
    }
    let Some(losing) = way.first_losing_commit() else {
        return Verdict::Other(format!("both images are lost after the calls {lost:?}, required after none"));
    };
    let accepted: Option<Vec<[usize; 2]>> = commits[losing..].iter().step_by(2).map(|commit| losing_calls(&calls, commit)).collect();
    let Some(accepted) = accepted.map(|pairs| pairs.into_iter().flatten().collect::<BTreeSet<_>>()) else {
        return Verdict::Other("a commit of the second run that is to overwrite the only durable image is not in place".to_owned());
    };
    if lost == accepted {
        Verdict::AcceptedLimit
    } else {
        Verdict::Other(format!("both images are lost after the calls {lost:?}, required after exactly {accepted:?}"))
    }
}

/// The storage calls of each commit: those that follow the syncs of both sinks. The syncs at the end have none.
fn commits(calls: &[CallMade]) -> Vec<Range<usize>> {
    let syncs = calls.windows(2).enumerate().filter(|(_, pair)| pair[0].kind == Kind::EgressSync && pair[1].kind == Kind::DlqSync);
    let commit = |at: usize| at..at + calls[at..].iter().take_while(|c| c.kind.is_storage()).count();
    syncs.map(|(at, _)| commit(at + 2)).filter(|commit| !commit.is_empty()).collect()
}

/// The first `sync_data` and the header write of a commit in place.
fn losing_calls(calls: &[CallMade], commit: &Range<usize>) -> Option<[usize; 2]> {
    let find = |fits: &dyn Fn(&CallMade) -> bool| commit.clone().find(|&at| fits(&calls[at]));
    Some([find(&|c| c.kind == Kind::SyncData)?, find(&writes_header)?])
}

fn judged(reference: &Reference, left: &Files, has_image: bool, restart: &Ran) -> AfterCut {
    let differ = differing(&reference.baseline.outputs, &outputs(left));
    match &restart.ending {
        Ending::Failed(e) if !has_image && e.code == "NC-E-SAVEPOINT-INVALID" => AfterCut::Lost,
        _ if has_image && finished(restart) && differ.is_empty() => AfterCut::Right,
        ending => AfterCut::Other(format!("a valid image: {has_image}, the restart ended with {ending:?}, outputs that differ: {differ:?}")),
    }
}
