// lane: proof-kill
//! The suite `kills`: seeded kill schedules and the fixed plans (`proof-design.md` §3, §5.5).

use super::parent::KillRun;
use super::plan::Plan;
use super::predict::Barrier;
use super::{ProofError, Scale, SuiteContext, SuiteReport};

#[cfg(test)]
mod tests;

/// Which kills a case makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Schedule {
    /// A seeded schedule.
    Seeded {
        /// `K`.
        seed: u64,
        /// `M`.
        kills: u32,
    },
    /// The explicit plans of [`survivor_0_plans`].
    Survivor0,
}

/// One kill run of the suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct KillCase {
    /// The fixture.
    pub stream: &'static str,
    /// The kills.
    pub schedule: Schedule,
}

impl KillCase {
    /// The id `--case` takes.
    pub(crate) fn id(&self) -> String {
        todo!()
    }
}

/// Every case of a scale (PROOF-150 to PROOF-152, PROOF-457, PROOF-459, PROOF-461).
pub(crate) fn cases(scale: Scale) -> Vec<KillCase> {
    let _ = scale;
    todo!()
}

/// The explicit plans that leave survivor 0 twice: a pull before the first CHECKPOINT, then the first storage
/// call of the first commit (PROOF-459). `None` when nothing lies before the first CHECKPOINT.
pub(crate) fn survivor_0_plans(first: &Barrier) -> Option<Vec<Plan>> {
    let _ = first;
    todo!()
}

/// Adds the lives, faults and checks of one run to the report of the suite; `id` names the case.
pub(crate) fn tally(report: &mut SuiteReport, id: &str, run: &KillRun) {
    let _ = (report, id, run);
    todo!()
}

/// The checks over all runs of the suite: every class, commit kind, `after`, survivor 0 and a DLQ kill above
/// offset 0 were reached (PROOF-146 to PROOF-149, PROOF-460), and the lines that show them (PROOF-145).
pub(crate) fn judge(report: &mut SuiteReport, runs: &[KillRun]) {
    let _ = (report, runs);
    todo!()
}

/// `attack kills` (PROOF-145 to PROOF-152, PROOF-459 to PROOF-461).
pub fn kills(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}
