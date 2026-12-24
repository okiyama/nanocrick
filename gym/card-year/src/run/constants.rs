// lane: run-assemble
//! From a parsed manifest to the run tag and the run constants (`engine-design.md` §5.1, §5.2).

use crate::wire::RunConstants;
use crate::world::Manifest;
use nanocrick::NcError;

/// `RUN_TAG` of a stream identity: its first 8 bytes as a little-endian `u64`, 0 replaced by 1 (§5.2; RUN-005, RUN-006).
pub fn tag_of_identity(identity: &[u8; 32]) -> u64 {
    let _ = identity;
    todo!()
}

/// `RUN_TAG` of a manifest: [`tag_of_identity`] of `Manifest::identity` (§5.2; RUN-005).
pub fn run_tag(manifest: &Manifest) -> u64 {
    let _ = manifest;
    todo!()
}

/// The run constants of a manifest, the one source of `A`, `START_DAY`, `DAYS`, `N`, `I`, `C`, `slot_count`
/// and `RUN_TAG` (§5.1; RUN-002, RUN-003, RUN-098). They come from the parameters; the manifest's lines
/// `statements_per_account` and `slot_count` are not read. Fails with `CARD-E-MANIFEST` for parameters the
/// rules refuse, which no manifest returned by the world leaf's reader holds.
pub fn run_constants(manifest: &Manifest) -> Result<RunConstants, NcError> {
    let _ = manifest;
    todo!()
}

#[cfg(test)]
#[path = "constants_tests.rs"]
mod tests;
