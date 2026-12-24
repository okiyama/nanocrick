// lane: proof-check
//! `card-year check` (`proof-design.md` §2, §8).

use super::args::CheckArgs;
use super::check::Shape;
use super::{CommandEnd, ProofError};
use nanocrick::SavepointHeader;
use std::collections::BTreeMap;
use std::io::Write;

/// The header and the slot region of an image.
pub(crate) type Bytes<'a> = (&'a SavepointHeader, &'a [u8]);

/// Everything the command judges, once its files are read and accepted as the manifest's.
pub(crate) struct Subject<'a> {
    /// From the manifest.
    pub shape: Shape,
    /// Whether the manifest's kind is `well-formed`.
    pub well_formed: bool,
    /// The checked image.
    pub image: Bytes<'a>,
    /// The barriers of the ingress, each clean or not; `None` outside a run directory.
    pub barriers: Option<&'a BTreeMap<u64, bool>>,
    /// The egress file; `None` outside a run directory.
    pub egress: Option<&'a [u8]>,
    /// The image given by `--previous`.
    pub previous: Option<Bytes<'a>>,
    /// The other images of the run directory, in any order and of any epoch: `images/` and the other savepoint file.
    pub others: Vec<Bytes<'a>>,
}

/// The command after its reading: evaluates, prints to `out`, and lists each violation as a failed check.
pub(crate) fn judge(subject: &Subject<'_>, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (subject, out);
    todo!()
}

/// Checks a run directory, or an image outside one (PROOF-182 to PROOF-189, PROOF-465, PROOF-466).
pub fn check(args: &CheckArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, out);
    todo!()
}

#[cfg(test)]
mod tests;
