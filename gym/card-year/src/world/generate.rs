// lane: world-gen
//! `generate` (`world-design.md` §4, §5, §11).

use super::population::Account;
use super::purchases::Attempt;
use super::{Manifest, ReferenceModel, WorldCounts, WorldError, WorldParams};
use std::path::Path;

/// Raised whenever equal parameters produce different bytes (§3.4; WORLD-205).
pub const GENERATOR_VERSION: u32 = 1;

/// Writes the well-formed stream of `params` and its manifest into `dir`, or finds them there, and returns
/// the manifest (§1, §4, §5; WORLD-003 to WORLD-105, WORLD-198 to WORLD-213). The model is a new
/// [`OracleModel`](super::OracleModel) (WORLD-052).
pub fn generate(params: &WorldParams, dir: &Path) -> Result<Manifest, WorldError> {
    let _ = (params, dir);
    todo!()
}

/// As [`generate`], with the given model, which must not have seen a record (§4.5; WORLD-051 to WORLD-063).
pub fn generate_with(params: &WorldParams, dir: &Path, model: &mut dyn ReferenceModel) -> Result<Manifest, WorldError> {
    let _ = (params, dir, model);
    todo!()
}

/// [`generate`] with the maker of its model as an argument, called after the parameters are accepted and
/// before anything is written, so that a test can hand in a maker that refuses (§4.5; WORLD-207).
fn generate_through(
    params: &WorldParams,
    dir: &Path,
    make: &dyn Fn(&WorldParams) -> Result<Box<dyn ReferenceModel>, WorldError>,
) -> Result<Manifest, WorldError> {
    let _ = (params, dir, make);
    todo!()
}

/// One step of the stream before it is encoded: a control record, or a message with all its legs (§5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    /// A TICK.
    Tick { number: u64, at_ns: u64 },
    /// A CHECKPOINT.
    Checkpoint { epoch: u64, at_ns: u64 },
    /// An account's opening message.
    Open { message: u64, at_ns: u64, account: u32, holder: Account },
    /// An authorization request, request `number` of its account.
    Request { message: u64, number: u32, mcc: u16, attempt: Attempt },
    /// The clearing of that request.
    Clearing { message: u64, at_ns: u64, number: u32, mcc: u16, attempt: Attempt },
    /// The END_OF_STREAM.
    End { at_ns: u64 },
}

/// Tells the world in stream order (§4.4, §5). `tell` answers a request with whether the reference model
/// put its `AUTH_DECIDE` leg in egress; its answer to any other event is not looked at. The first error of
/// `tell` ends the call. `params` must be accepted ones.
pub(crate) fn play(params: &WorldParams, tell: &mut dyn FnMut(&Event) -> Result<bool, WorldError>) -> Result<WorldCounts, WorldError> {
    let _ = (params, tell);
    todo!()
}

#[cfg(test)]
#[path = "gen_tests.rs"]
mod tests;
