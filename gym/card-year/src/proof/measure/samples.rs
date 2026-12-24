// lane: proof-measure
//! From the instants of a run to durations, and from those to the numbers one run contributes (`proof-design.md` §12.3).

use super::seams::Pull;
use crate::proof::plan::Plan;
use crate::proof::probe::Timing;
use crate::proof::ProofError;
use nanocrick::WireRecord;
use std::collections::BTreeMap;

/// The numbers of one run, by the keys of [`super::section::TABLES`].
pub type Values = BTreeMap<&'static str, u64>;

/// Kernel clock ticks per second in `/proc/<pid>/stat`, a constant of the Linux user interface.
pub const TICKS_PER_SECOND: u64 = 100;

/// P2(a): for each `AUTH_DECIDE` leg, from the return of the pull that delivered it to the call of the next pull.
/// An error when a pull delivered more than one record, or none followed a leg (PROOF-390).
pub fn decision_latencies(pulls: &[Pull], ingress: &[WireRecord]) -> Result<Vec<u64>, ProofError> {
    let _ = (pulls, ingress);
    todo!()
}

/// P2(b): for each egress record, from the return of the pull that delivered its leg to the return of the push that
/// wrote it. An error unless every egress record finds its leg, its pull and its push (PROOF-391).
pub fn answer_latencies(timings: &[Timing], ingress: &[WireRecord], egress: &[WireRecord]) -> Result<Vec<u64>, ProofError> {
    let _ = (timings, ingress, egress);
    todo!()
}

/// P3: from the opening `sync` of each commit to its close. An error for one that did not close (PROOF-393).
pub fn commit_pauses(timings: &[Timing]) -> Result<Vec<u64>, ProofError> {
    let _ = timings;
    todo!()
}

/// P3: the durations of the settlement calls (PROOF-394).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettlementPauses {
    /// Of calls that cut at least one statement.
    pub cutting: Vec<u64>,
    /// Of all others.
    pub other: Vec<u64>,
}

/// Splits the settlement calls of a run from record 0. A call cuts statements when a day it closes is the cycle day
/// of an account the stream opens (`rules-design.md` §6.4).
pub fn settlement_pauses(timings: &[Timing], ingress: &[WireRecord], start_day: u32) -> SettlementPauses {
    let _ = (timings, ingress, start_day);
    todo!()
}

/// P4's kill: a pull that starts at the last record of the middle epoch's interval, in the default topology. The
/// middle of `E` epochs is the `(E + 1) / 2`-th (PROOF-395).
pub fn recovery_kill(ingress: &[WireRecord]) -> Result<Plan, ProofError> {
    let _ = ingress;
    todo!()
}

/// P4: what the recovering process reports, two instants of `CLOCK_MONOTONIC_RAW`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recovery {
    /// The call of the first pull after the restore.
    pub first_pull_ns: u64,
    /// The call of the pull that starts at the record of the kill.
    pub kill_pull_ns: u64,
}

impl Recovery {
    /// Finds both. An error when no pull starts at `kill_at`, or the run began at record 0 (PROOF-395).
    pub fn of(pulls: &[Pull], kill_at: u64) -> Result<Recovery, ProofError> {
        let _ = (pulls, kill_at);
        todo!()
    }
    /// The report file of the recovering process.
    pub fn to_text(&self) -> String {
        todo!()
    }
    /// Reads it.
    pub fn parse(text: &str) -> Option<Recovery> {
        let _ = text;
        todo!()
    }
}

/// P1 and P5 of one run (PROOF-389, PROOF-396).
pub fn whole_values(authorizations: u64, records: u64, wall_ns: u64, user_ticks: u64, system_ticks: u64) -> Result<Values, ProofError> {
    let _ = (authorizations, records, wall_ns, user_ticks, system_ticks);
    todo!()
}

/// P2(a) of one run (PROOF-390, PROOF-392).
pub fn decision_values(latencies: &[u64], clock_cost_ps: u64) -> Result<Values, ProofError> {
    let _ = (latencies, clock_cost_ps);
    todo!()
}

/// P2(b) of one run, at batch size 1 or at the default (PROOF-391).
pub fn answer_values(latencies: &[u64], batch_of_one: bool) -> Result<Values, ProofError> {
    let _ = (latencies, batch_of_one);
    todo!()
}

/// P3 of one run (PROOF-393, PROOF-394).
pub fn pause_values(commits: &[u64], settlement: &SettlementPauses) -> Result<Values, ProofError> {
    let _ = (commits, settlement);
    todo!()
}

/// P4 of one run, from the instant before the process was started (PROOF-395).
pub fn recovery_values(started_ns: u64, recovery: &Recovery) -> Result<Values, ProofError> {
    let _ = (started_ns, recovery);
    todo!()
}

/// Whether a finished process ran the whole stream: its `epochs.tsv` holds one `life` line, at epoch 0 and record 0,
/// and `epochs` closed epochs. A run over a finished directory prints the same digest and does no work (PROOF-389).
pub fn did_all_the_work(epochs_tsv: &str, epochs: u64) -> Result<(), ProofError> {
    let _ = (epochs_tsv, epochs);
    todo!()
}

/// An error unless the pulls show the batch size the numbers are filed under (PROOF-391).
pub fn check_batches(timings: &[Timing], batch_of_one: bool) -> Result<(), ProofError> {
    let _ = (timings, batch_of_one);
    todo!()
}

/// User and system ticks between two readings of `children_ticks` (PROOF-396).
pub fn cpu_between(before: (u64, u64), after: (u64, u64)) -> Result<(u64, u64), ProofError> {
    let _ = (before, after);
    todo!()
}
