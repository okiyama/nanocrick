// lane: proof-compare
//! Payments at their edges (`proof-design.md` §9.3): streams written by hand, each with the values that must hold.
//! The pipeline and the oracle are each held to these values by themselves, and to each other.

use super::{Comparison, PaymentModel};
use crate::proof::{ProofError, SuiteContext, SuiteReport};
use crate::wire::{RunConstants, SlotKind};
use crate::world::Manifest;
use nanocrick::WireRecord;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub mod calendar;
#[cfg(test)]
mod tests;

/// A stream written by an attack, with the run parameters it is made for.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeStream {
    /// `A`.
    pub accounts: u32,
    /// `START_DAY`.
    pub start_day: u32,
    /// `DAYS`.
    pub days: u32,
    /// `N`.
    pub approvals: u32,
    /// `I`.
    pub issuers: u32,
    /// `R`.
    pub rules_version: u32,
    /// Seconds from one TICK to the next.
    pub period_s: u32,
    /// The records, control records included.
    pub records: Vec<WireRecord>,
}

impl EdgeStream {
    /// The same records in a run of another rules version.
    pub fn at_version(&self, rules_version: u32) -> EdgeStream {
        EdgeStream { rules_version, ..self.clone() }
    }
    /// The run constants with this run tag.
    pub fn constants(&self, run_tag: u64) -> Result<RunConstants, ProofError> {
        todo!("the constants of the parameters with the run tag {run_tag}")
    }
    /// Writes the stream into `dir` and has the world leaf write its manifest, of kind `edited` with the counts of the file.
    pub fn write(&self, dir: &Path, label: &str) -> Result<Manifest, ProofError> {
        todo!("write {label} to {}", dir.display())
    }
}

/// A value `proof-design.md` §9.3 states: a field of a slot at a barrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stated {
    /// The epoch of the barrier. The one of 1 January is 1.
    pub epoch_id: u64,
    /// The slot.
    pub slot: u32,
    /// The field, as the slot layouts name it.
    pub field: &'static str,
    /// Its value.
    pub value: i64,
}

/// A payment case.
#[derive(Clone, Debug, PartialEq)]
pub struct PaymentCase {
    /// `P0` to `P21`.
    pub id: &'static str,
    /// The stream.
    pub stream: EdgeStream,
    /// What must hold.
    pub stated: Vec<Stated>,
    /// Egress records. No payment case has a dead letter.
    pub egress: u64,
}

/// The payment cases in the order of the table.
pub fn payment_cases() -> Vec<PaymentCase> {
    todo!("P0 to P21")
}

/// A case with one record that must be rejected.
#[derive(Clone, Debug, PartialEq)]
pub struct RejectedCase {
    /// Names the change, for example `P1-number-65535`.
    pub id: &'static str,
    /// The stream.
    pub stream: EdgeStream,
    /// The same stream without the rejected record.
    pub without: EdgeStream,
}

/// The rejected cases in the order of the list, and then P1 at rules version 1.
pub fn rejected_cases() -> Vec<RejectedCase> {
    todo!("one record added to P1")
}

/// What one program made of a stream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outputs {
    /// The slots at each barrier, by epoch.
    pub tables: BTreeMap<u64, Vec<u8>>,
    /// The egress file.
    pub egress: Vec<u8>,
    /// The DLQ file.
    pub dlq: Vec<u8>,
}

/// What a model makes of a stream.
pub fn outputs_of(model: &mut dyn PaymentModel, records: &[WireRecord]) -> Outputs {
    let _ = (model.slot_count(), records);
    todo!("push the records and take a table at each barrier")
}

/// Where the outputs of one program are not what the case states, one line each; `program` begins the line.
pub fn stated_failures(case: &PaymentCase, program: &str, outputs: &Outputs) -> Vec<String> {
    todo!("{program}: judge {} over {} barriers", case.id, outputs.tables.len())
}

/// Where the outputs of one program are not those of a stream with one rejected record: one dead letter with
/// reason 11 and operator index 0, and else the egress and the slots of the stream without it.
pub fn rejected_failures(program: &str, constants: &RunConstants, outputs: &Outputs, without: &Outputs) -> Vec<String> {
    todo!("{program}: judge {} slots, {} and {} dead letters", constants.slot_count(), outputs.dlq.len(), without.dlq.len())
}

/// The first difference between the outputs of two runs from the barrier `from` on, the sinks included. The
/// named fields may differ.
pub fn difference_but_for(constants: &RunConstants, a: &Outputs, b: &Outputs, from: u64, but: &[(SlotKind, &str)]) -> Option<String> {
    todo!("compare {} with {} barriers of {} slots from {from} on, but for {but:?}", a.tables.len(), b.tables.len(), constants.slot_count())
}

/// The first difference in outcome or slots between two models of rules versions 1 and 2 over the same records,
/// which hold no payment, but for the minimum and the marks.
pub fn version_difference(constants: &RunConstants, records: &[WireRecord], one: &mut dyn PaymentModel, two: &mut dyn PaymentModel) -> Option<String> {
    let _ = (records, one.slot_count(), two.slot_count());
    todo!("push {} records' slots", constants.slot_count())
}

/// What the pipeline made of a stream.
#[derive(Clone, Debug)]
pub struct Ran {
    /// The sinks, and the slots of every kept image.
    pub outputs: Outputs,
    /// The run against the oracle, at every barrier.
    pub comparison: Comparison,
    /// What the invariant checker reported at the barriers.
    pub violations: Vec<String>,
}

/// The two programs that are held to the cases; a seam, so that a test can damage what one of them returns.
///
/// The name of a run is the id of its case. A case of two runs adds to it the rules version, as in
/// `P0-versions-2`, or the payment case, as in `P1-and-P2-P2`.
pub trait Programs: Sync {
    /// `card-year run` over the stream, every image kept and the invariants checked at every barrier.
    fn pipeline(&self, name: &str, stream: &EdgeStream) -> Result<Ran, ProofError>;
    /// `card-year life --stop-at-epoch`, then `card-year run`: the sinks and the slots of the last barrier.
    fn stopped(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Outputs, ProofError>;
    /// The oracle, with the run tag 1.
    fn oracle(&self, stream: &EdgeStream) -> Result<Outputs, ProofError>;
}

/// The program a user runs, and the oracle.
pub struct CardYear {
    /// The `card-year` binary.
    pub binary: PathBuf,
    /// The directory below which each stream gets its own.
    pub scratch: PathBuf,
}

impl Programs for CardYear {
    fn pipeline(&self, name: &str, stream: &EdgeStream) -> Result<Ran, ProofError> {
        todo!("{name}: {} records through {} in {}", stream.records.len(), self.binary.display(), self.scratch.display())
    }
    fn stopped(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Outputs, ProofError> {
        todo!("{name}: {} records, stopped at {epoch_id}", stream.records.len())
    }
    fn oracle(&self, stream: &EdgeStream) -> Result<Outputs, ProofError> {
        todo!("{} records through the oracle", stream.records.len())
    }
}

/// The epoch of 2028-01-25T00:00Z, at which each payment case is stopped once.
pub const STOPPED_AT: u64 = 25;

/// The assertions about the cases.
pub mod assertion {
    /// PROOF-608, the pipeline.
    pub const PIPELINE: &str = "the pipeline gives the values stated for the payment case";
    /// PROOF-608, the oracle.
    pub const ORACLE: &str = "the oracle gives the values stated for the payment case";
    /// PROOF-611.
    pub const STOPPED: &str = "a run stopped at the epoch of the due test ends as the uninterrupted one";
    /// PROOF-662.
    pub const INVARIANTS: &str = "the invariant checker reports no violation at any barrier of a payment case";
    /// PROOF-609, PROOF-610.
    pub const REJECTED: &str = "a rejected payment ends in the dead letters and changes no slot";
    /// PROOF-613, PROOF-614.
    pub const MARKS: &str = "the accounts of the calendar are marked past due exactly for the due days they miss";
    /// PROOF-616, PROOF-649.
    pub const VERSIONS: &str = "a stream without payments runs alike under both rules versions";
    /// PROOF-650.
    pub const SIDES: &str = "the side of the TICK a payment stands on changes nothing but the mark";
}

/// The ids of all cases of this module, in the order they are reported.
pub fn case_ids() -> Vec<String> {
    todo!("the payment cases, the rejected ones, calendar, golden-versions, P0-versions and P1-and-P2")
}

/// Runs the cases, or the one `context` names, and reports them.
pub fn attack(context: &SuiteContext, programs: &dyn Programs) -> Result<SuiteReport, ProofError> {
    let _ = programs;
    todo!("run the cases at the scale {}", context.scale.name())
}
