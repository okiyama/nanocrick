// lane: proof-schedule
//! From seed to plan, and from plan and evidence to the predicted survivor (`proof-design.md` §5.3). Pure:
//! nothing here starts a process or reads a file.

use super::epochs::EpochLine;
use super::life::Evidence;
use super::parent::LifeRecord;
use super::plan::{Kill, KillClass, Plan};
use super::ProofError;

/// What a schedule depends on besides `K` and `M`: functions of the stream alone (§5.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timeline {
    /// The reference's `epoch` lines, one for each entry of the barrier list, in its order.
    pub epochs: Vec<EpochLine>,
    /// Ingress positions of the TICKs that pass host validation, ascending.
    pub ticks: Vec<u64>,
    /// Records of the ingress, the END_OF_STREAM record included.
    pub records: u64,
}

/// The eleven draws of a life, in order (§5.3; PROOF-082, PROOF-083).
pub fn draws(seed: u64, life: u64) -> [u64; 11] {
    let _ = (seed, life);
    todo!()
}

/// The plan of life `life` of `kills`, after survivor `survivor`, a position in the barrier list; `life = kills`
/// gives the finishing life. Also the class drawn, for the kill list (§5.3; PROOF-084 to PROOF-101).
pub fn plan(seed: u64, kills: u32, life: u64, survivor: u64, timeline: &Timeline) -> (Plan, KillClass) {
    let _ = (seed, kills, life, survivor, timeline);
    todo!()
}

/// [`plan`] from given draws: `kills_left` counts the life being planned, and 0 gives the finishing life.
pub fn plan_from_draws(draws: &[u64; 11], kills_left: u64, survivor: u64, timeline: &Timeline) -> (Plan, KillClass) {
    let _ = (draws, kills_left, survivor, timeline);
    todo!()
}

/// The three ways an epoch is committed (§5.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommitKind {
    /// The target file did not exist.
    Creation,
    /// The first commit of a life, for `g > 2`.
    Rewrite,
    /// In place from the leaf cache.
    Cached,
}

/// How the commit of `target` is made in a life that started from `survivor`, both positions in the barrier list (§5.3).
pub fn commit_kind(survivor: u64, target: u64) -> CommitKind {
    let _ = (survivor, target);
    todo!()
}

/// The name an evidence file gives the `sync_data` after the header write of a commit in place, the call that closes the commit.
// FORK: the design gives both `sync_data` calls of a commit in place one name, and they have different survivors.
pub const CLOSING_SYNC: &str = "sync_header";

/// Bytes that a write named `call` of `length` bytes puts into the file under the drawn cut `d3`; `None` when the
/// write is whole (§5.3, *The cut*; PROOF-096, PROOF-097). The probe and the parent both resolve a cut here.
pub fn drawn_cut(d3: u64, call: &str, length: u64) -> Option<u64> {
    let _ = (d3, call, length);
    todo!()
}

/// The plan as the kill list prints it: a drawn cut in bytes, and `after` for an index past the last call (§5.4;
/// PROOF-122, PROOF-483).
pub fn resolved(plan: &Plan, evidence: Option<&Evidence>) -> Plan {
    let _ = (plan, evidence);
    todo!()
}

/// The kill list: one line for each life in order, each with its LF (§5.4; PROOF-118, PROOF-120, PROOF-121, PROOF-453).
pub fn kill_list(lives: &[LifeRecord]) -> String {
    let _ = lives;
    todo!()
}

/// Explicit plans, with a finishing life after them when the last is not `finish` (§5.4; PROOF-124).
pub fn with_finish(plans: Vec<Plan>) -> Vec<Plan> {
    let _ = plans;
    todo!()
}

/// The survivor of a kill that landed, a position in the barrier list: from the plan, the evidence and the
/// reference's headers, never from an image (§5.3; PROOF-438 to PROOF-444). An error when the evidence names no call of the tables.
pub fn predicted_survivor(kill: &Kill, evidence: &Evidence, before: u64, timeline: &Timeline) -> Result<u64, ProofError> {
    let _ = (kill, evidence, before, timeline);
    todo!()
}

/// The garbage for egress and for the DLQ (§5.3, *Garbage tail*).
pub fn tail_bytes(tail: &super::plan::Tail) -> (Vec<u8>, Vec<u8>) {
    let _ = tail;
    todo!()
}
