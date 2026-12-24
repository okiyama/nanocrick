// lane: proof-check
//! The invariant checker (`proof-design.md` §8; `rules-design.md` §7). It judges bytes and calls no function
//! of the oracle, of `ops` or of `settle` (PROOF-179).

use super::{ProofError, Scale, SuiteContext, SuiteReport};
use crate::wire::RunConstants;
use nanocrick::SavepointHeader;
use std::collections::BTreeMap;
use std::io::Read;

/// What the checker evaluates (§8, first table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Invariant {
    /// `V1` to `V18` of `rules-design.md` §7, by number.
    V(u8),
    /// `window_next >= window_base`, `INV-029` of the rules leaf, which has no V number (PROOF-545).
    WindowOrder,
    /// `recon_breaks = 0` in a well-formed stream (PROOF-186).
    ReconBreaks,
    /// `ticks_ignored = 0` in a well-formed stream (PROOF-186).
    TicksIgnored,
    /// No approval flag in a well-formed stream (PROOF-186).
    ApprovalFlags,
}

impl Invariant {
    /// The name every output uses: `V1` to `V18`, `INV-029`, `recon_breaks`, `ticks_ignored`, `approval_flags`.
    pub fn name(self) -> String {
        todo!()
    }
}

/// One violation (§8; PROOF-187).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// The invariant.
    pub invariant: Invariant,
    /// The epoch id of the image.
    pub epoch_id: u64,
    /// The slot.
    pub slot: u32,
    /// The field, by the rules' name.
    pub field: &'static str,
    /// The value the invariant requires.
    pub expected: String,
    /// The value in the image.
    pub found: String,
}

/// What the checker needs of the run parameters: `A`, `START_DAY`, `DAYS` and `N` (`NC-GYM-CARD-RULES-INV-021`),
/// with `C`, which follows from them. The private adapter between [`RunConstants`] and the evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shape {
    /// `A`.
    pub accounts: u32,
    /// `START_DAY`.
    pub start_day: u32,
    /// `DAYS`.
    pub days: u32,
    /// `C`.
    pub statements: u32,
    /// `N`.
    pub approvals: u32,
}

/// [`CheckInput`] with the shape in place of the constants.
#[derive(Clone, Copy)]
pub(crate) struct Table<'a> {
    pub shape: Shape,
    pub well_formed: bool,
    pub header: &'a SavepointHeader,
    pub slots: &'a [u8],
    pub clean: Option<bool>,
    pub egress: Option<&'a [u8]>,
    pub previous: Option<&'a [u8]>,
}

/// One image and what is known about it. A `None` makes the invariants that need it be skipped.
#[derive(Clone, Copy)]
pub struct CheckInput<'a> {
    /// The run constants, from the manifest.
    pub constants: &'a RunConstants,
    /// Whether the manifest's kind is `well-formed`.
    pub well_formed: bool,
    /// The image's header.
    pub header: &'a SavepointHeader,
    /// Its slot region.
    pub slots: &'a [u8],
    /// Whether the barrier is clean, from [`clean_barriers`]; for V14 to V16.
    pub clean: Option<bool>,
    /// The egress file, at least up to the header's offset; for V17.
    pub egress: Option<&'a [u8]>,
    /// The slot region of the latest image of an earlier epoch; for V18.
    pub previous: Option<&'a [u8]>,
}

/// The result for one image (§8; PROOF-174 to PROOF-188).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckReport {
    /// Violations, by invariant and then by slot.
    pub violations: Vec<Violation>,
    /// The invariants evaluated.
    pub evaluated: Vec<Invariant>,
    /// The invariants skipped, each with the reason; never counted as passed (PROOF-188).
    pub skipped: Vec<(Invariant, &'static str)>,
}

/// Evaluates the invariants over one image. Reads no file; accepts any slot bytes.
pub fn check_image(input: &CheckInput<'_>) -> CheckReport {
    let _ = input;
    todo!()
}

/// The evaluation behind [`check_image`].
pub(crate) fn check_table(table: &Table<'_>) -> CheckReport {
    let _ = table;
    todo!()
}

/// For each accepted CHECKPOINT record of an ingress, by its position: whether the barrier is clean, decided by
/// structure alone (§8, *Clean barriers*; PROOF-177, PROOF-178). An image's CHECKPOINT is at
/// `ingress_record_offset − 1`.
pub fn clean_barriers(ingress: &mut dyn Read, constants: &RunConstants) -> Result<BTreeMap<u64, bool>, ProofError> {
    let _ = (ingress, constants);
    todo!()
}

/// The evaluation behind [`clean_barriers`], with `START_NS` and `END_NS`.
pub(crate) fn clean_barriers_between(ingress: &mut dyn Read, start_ns: u64, end_ns: u64) -> Result<BTreeMap<u64, bool>, ProofError> {
    let _ = (ingress, start_ns, end_ns);
    todo!()
}

/// One stream of the suite `invariants`, by fixture name, run once uninterrupted or as a kill run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Case {
    pub fixture: String,
    pub killed: bool,
}

/// The cases of a scale, those of the smaller scales first (§3; PROOF-197 to PROOF-200).
pub(crate) fn cases(scale: Scale) -> Vec<Case> {
    let _ = scale;
    todo!()
}

/// `attack invariants` (PROOF-197 to PROOF-200).
pub fn invariants(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}

#[cfg(test)]
pub(crate) mod tests;
