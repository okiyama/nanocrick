// lane: proof-change
//! The report of a comparison (`SWITCH-042`, `SWITCH-049`, `SWITCH-050`).

use super::judge::{outcome, shows_a_year, Comparison, Compared, Finding, Outcome};
use super::runs::{Life, Outputs, Run, RunId};
use crate::proof::common::hex;

/// The sentences of `SWITCH-049`.
pub const LIMITS_OF_IT: [&str; 3] = [
    "the change was tried only at barriers before the first record of kind 6",
    "the version of a first part is attested by the program that applied it, in the record of its life, and no byte of the table at the change shows it",
    "forged evidence, and a program made to deceive, are outside what this comparison shows",
];

/// The lines of the report.
// @spec NC-GYM-CARD-PROOF-1307, NC-GYM-CARD-RULES-SWITCH-042, NC-GYM-CARD-RULES-SWITCH-049, NC-GYM-CARD-RULES-SWITCH-050
pub fn report(comparison: &Comparison, findings: &[Finding]) -> Vec<String> {
    vec![]
}
