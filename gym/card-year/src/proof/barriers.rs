// lane: proof-barriers
//! The suite `barriers`: exhaustive kills of commits (`proof-design.md` §5.6).
//!
//! A case is a chain of three lives over a copy of a prepared run directory: one killed at a call of a commit, one
//! killed at a call of its restore, one that finishes. The whole-call kills of an attack find out which calls the
//! commit makes and how long its writes are; only then are the torn writes planned. Everything the suite asks of the
//! pipeline goes through [`Target`], so that the plan, the counts and the verdict are tested without a process.

use super::epochs::{EpochLine, LifeLine};
use super::life::{Evidence, LifeArgs};
use super::plan::Plan;
use super::schedule::Timeline;
use super::{ProofError, Scale, SuiteContext, SuiteReport};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// Names of the checks. The same as `parent::assertion` of the lane proof-kill, and replaced by it once that is merged.
pub(crate) mod assertion {
    pub const LANDED: &str = "kill landed";
    pub const SURVIVOR: &str = "survivor as predicted";
    pub const SURVIVOR_INGRESS: &str = "survivor's ingress offset";
    pub const SURVIVOR_HEADER: &str = "survivor's header equals the reference";
    pub const NO_IMAGE: &str = "no image for survivor 0";
    pub const RESUMED_AT: &str = "resumed at the survivor's offset";
    pub const FIRST_EPOCH: &str = "first epoch after the survivor";
    pub const FINISHED: &str = "finishing life passed";
    pub const DIGEST: &str = "digest equals the reference";
    pub const EPOCHS: &str = "epochs equal the reference";
}

/// One evaluated check. A check whose condition did not hold is in no list of these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Check {
    /// A name of [`assertion`].
    pub assertion: &'static str,
    /// `None` when it held.
    pub failure: Option<String>,
}

/// What the suite has to know of a stream. Epochs are positions in the barrier list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Facts {
    /// From the uninterrupted run.
    pub timeline: Timeline,
    /// The first epoch whose image holds a statement.
    pub first_statement: Option<u64>,
}

/// What a life left behind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Seen {
    /// Its evidence file.
    pub evidence: Option<Evidence>,
    /// Its `life` line; `None` when it died in its restore.
    pub resumed: Option<LifeLine>,
    /// The first `epoch` line it marked `closed`.
    pub first_closed: Option<EpochLine>,
}

/// What is attacked, and every question asked about it: the card year, or a model of a savepoint pair in a test.
/// Epochs here are epoch ids, 0 for the state before the first commit, except where a line says position.
pub(crate) trait Target: Sync {
    /// Runs every job, on several threads, and returns the results in the order of the jobs (PROOF-413).
    fn run_all<J: Send, R: Send>(&self, jobs: Vec<J>, run: impl Fn(J) -> R + Sync) -> Vec<R>;
    /// Makes the stream and its uninterrupted run.
    fn facts(&self, stream: &'static str) -> Result<Facts, ProofError>;
    /// Makes the run directory that ends at the epoch `from`, by [`stopping_life`]; for 0 one without a savepoint.
    fn prepare(&self, stream: &'static str, from: u64) -> Result<(), ProofError>;
    /// A copy of a prepared directory, for one case.
    fn copy(&self, stream: &'static str, from: u64, case: &str) -> Result<PathBuf, ProofError>;
    /// Runs life `life` with a kill planned. The check is `LANDED`; `before` is the survivor before, a position.
    fn kill(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan, before: u64) -> Result<(Check, Seen), ProofError>;
    /// Runs life `life` to the end of the stream. The check is `FINISHED`.
    fn finish(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan) -> Result<(Check, Seen), ProofError>;
    /// Checks 2 and 3 of §5.5 on the images in `dir`; `survivor` is the predicted one, a position.
    fn check_disk(&self, stream: &'static str, dir: &Path, survivor: u64) -> Result<Vec<Check>, ProofError>;
    /// Checks 4 and 5 of §5.5 on the life after a kill; `survivor` is a position.
    fn check_next_life(&self, stream: &'static str, survivor: u64, seen: &Seen) -> Vec<Check>;
    /// Digest and epoch lines of a finished directory against the uninterrupted run (PROOF-164).
    fn compare(&self, stream: &'static str, dir: &Path) -> Result<Vec<Check>, ProofError>;
    /// Removes the directory of a case that passed.
    fn discard(&self, dir: &Path);
}

/// The streams of a scale (PROOF-160 to PROOF-162).
pub(crate) fn streams(scale: Scale) -> &'static [&'static str] {
    let _ = scale;
    todo!()
}

/// One epoch attacked from one starting epoch, both positions in the barrier list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Attack {
    /// The epoch whose commit is attacked.
    pub epoch: u64,
    /// The epoch the killed life starts from, 0 for none.
    pub from: u64,
}

/// The attacks on one stream at a scale (PROOF-157, PROOF-160 to PROOF-162).
pub(crate) fn attacks(scale: Scale, stream: &str, epochs: u64, first_statement: Option<u64>) -> Vec<Attack> {
    let _ = (scale, stream, epochs, first_statement);
    todo!()
}

/// The numbers of bytes at which a write named `call` of `length` bytes is torn, ascending and each once
/// (PROOF-154 to PROOF-156).
pub(crate) fn cuts(call: &str, length: u64, scale: Scale) -> Vec<u64> {
    let _ = (call, length, scale);
    todo!()
}

/// One case. Epochs are epoch ids.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Case {
    /// A life from the epoch `from` is killed at the first call after its restore. Its evidence tells how many calls
    /// the restore makes, so that no number is assumed.
    Restore {
        /// The fixture.
        stream: &'static str,
        /// The epoch restored.
        from: u64,
    },
    /// Three lives.
    Chain {
        /// The fixture.
        stream: &'static str,
        /// The epoch whose commit is attacked.
        epoch: u64,
        /// The epoch the first life starts from.
        from: u64,
        /// The call of the commit.
        call: u64,
        /// Bytes written of a torn write.
        cut: Option<u64>,
        /// The call of the second life's restore; `None` until [`rotation`] has settled it.
        restore: Option<u64>,
    },
}

impl Case {
    /// The id `--case` takes, for example `short-epoch3-from2-call9-cut57-restore4`, `…-call9-whole-restore4` and
    /// `short-from2-restore`. A restore call that is not settled is left out.
    pub(crate) fn id(&self) -> String {
        todo!()
    }
    /// Reads an id whose restore call is settled; `None` for any other text.
    pub(crate) fn parse(id: &str) -> Option<Case> {
        let _ = id;
        todo!()
    }
    /// How many kills the case plans.
    pub(crate) fn kills(&self) -> u64 {
        todo!()
    }
}

/// The restore call at which the second life of a chain is killed, below `calls`. A function of the case alone, so a
/// case is the same at every scale (PROOF-158, PROOF-159, PROOF-457).
pub(crate) fn rotation(epoch: u64, from: u64, call: u64, cut: Option<u64>, calls: u64) -> u64 {
    let _ = (epoch, from, call, cut, calls);
    todo!()
}

/// A kill that landed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Landed {
    /// What the probe observed.
    pub evidence: Evidence,
    /// The predicted survivor, a position; `None` when the evidence names a call that the commit cannot make.
    pub survivor: Option<u64>,
}

/// What a case came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CaseResult {
    /// The case, its restore call settled.
    pub case: Case,
    /// The kills that landed, in order.
    pub kills: Vec<Landed>,
    /// Every check that was evaluated, in order.
    pub checks: Vec<Check>,
    /// Ingress offsets at which its lives resumed, of those that got past their restore.
    pub resumed: Vec<u64>,
    /// An error that ended the case.
    pub error: Option<String>,
}

/// What a run of the suite came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    /// The cases planned, chains without their restore call unless it was planned with them.
    pub planned: Vec<Case>,
    /// The results.
    pub results: Vec<CaseResult>,
    /// The number of epochs of each stream.
    pub epochs: BTreeMap<&'static str, u64>,
    /// Calls of a restore that finds two images, from the evidence.
    pub restore_calls: Option<u64>,
    /// `--case`: one case was run, and nothing is asked of the others.
    pub single_case: bool,
}

/// Runs the suite, or the one case `case` (PROOF-153 to PROOF-164, PROOF-462, PROOF-464).
// FORK: §5.6 gives the lives of this suite neither a topology nor garbage tails; they get the default and none.
pub(crate) fn drive<T: Target>(target: &T, scale: Scale, case: Option<&str>) -> Result<Run, ProofError> {
    let _ = (target, scale, case);
    todo!()
}

/// Everything that makes the run a failure, each naming its case: a kill planned and not landed, a check that failed,
/// a check that was owed and not made, a commit call or a restore call never hit (PROOF-153, PROOF-159, PROOF-462, PROOF-463).
pub(crate) fn judge(run: &Run) -> Vec<String> {
    let _ = run;
    todo!()
}

/// The report of a run: counts per kind of fault, checks with the number owed as their floor, lives, and for each
/// failure the command that runs its case alone.
pub(crate) fn report(run: &Run, scale: Scale) -> SuiteReport {
    let _ = (run, scale);
    todo!()
}

/// The life that leaves a run directory at the epoch `epoch_id` (PROOF-464).
pub(crate) fn stopping_life(dir: &Path, epoch_id: u64) -> LifeArgs {
    let _ = (dir, epoch_id);
    todo!()
}

/// Copies a run directory: the ingress as a hard link, since no life writes it, and every other file as a copy.
pub(crate) fn copy_run(from: &Path, to: &Path) -> Result<(), ProofError> {
    let _ = (from, to);
    todo!()
}

/// `attack barriers` (PROOF-153 to PROOF-164, PROOF-462 to PROOF-464).
pub fn barriers(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}
