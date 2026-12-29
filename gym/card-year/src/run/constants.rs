// lane: run-assemble
//! From a parsed manifest to the run tag and the run constants (`engine-design.md` §5.1, §5.2).

use super::error::{refusal, MANIFEST};
use crate::wire::{RunConstants, RunParams};
use crate::world::params::Rules;
use crate::world::Manifest;
use nanocrick::NcError;

/// `RUN_TAG` of a stream identity: its first 8 bytes as a little-endian `u64`, 0 replaced by 1 (§5.2; RUN-005, RUN-006).
// @spec NC-GYM-CARD-ENGINE-RUN-005, NC-GYM-CARD-ENGINE-RUN-006
pub fn tag_of_identity(identity: &[u8; 32]) -> u64 {
    let [a, b, c, d, e, f, g, h, ..] = *identity;
    match u64::from_le_bytes([a, b, c, d, e, f, g, h]) {
        0 => 1,
        tag => tag,
    }
}

/// `RUN_TAG` of a manifest: [`tag_of_identity`] of `Manifest::identity`, the hash of the lines before its last one
/// (§5.2; RUN-005).
pub fn run_tag(manifest: &Manifest) -> u64 {
    tag_of_identity(&manifest.identity())
}

/// The run constants of a manifest, the one source of `A`, `START_DAY`, `DAYS`, `N`, `I`, `R`, `LATE_FEE_FIRST`,
/// `LATE_FEE_REPEAT`, `C`, `slot_count` and `RUN_TAG` (§5.1; RUN-002, RUN-003, RUN-098). They come from the
/// parameters; the manifest's lines `statements_per_account` and `slot_count` are not read. Fails with
/// `CARD-E-MANIFEST` for parameters the rules refuse. The world leaf's reader accepts one manifest of that kind: one of
/// version 4, whose term of a hold it does not know. [`super::check_inputs`] refuses it for every caller.
// @spec NC-GYM-CARD-ENGINE-RUN-002, NC-GYM-CARD-ENGINE-RUN-003, NC-GYM-CARD-ENGINE-RUN-098, NC-GYM-CARD-ENGINE-RUN-143, NC-GYM-CARD-ENGINE-RUN-146, NC-GYM-CARD-ENGINE-RUN-149, NC-GYM-CARD-ENGINE-RUN-200
pub fn run_constants(manifest: &Manifest) -> Result<RunConstants, NcError> {
    let world = &manifest.params;
    let (late_fee_first, late_fee_repeat) = match &world.rules {
        Rules::V3(_, fees) => (fees.late_fee_first, fees.late_fee_repeat),
        _ => (0, 0),
    };
    let params = RunParams {
        accounts: world.accounts,
        start_day: world.start_date,
        days: world.days(),
        approvals: world.approvals_per_account,
        issuers: world.issuers,
        rules_version: manifest.rules_version(),
        late_fee_first,
        late_fee_repeat,
        // No manifest states a term here, so `RunConstants::new` refuses one of version 4.
        hold_days: 0,
        run_tag: run_tag(manifest),
    };
    RunConstants::new(&params).map_err(|e| refusal(MANIFEST, e.message))
}

#[cfg(test)]
#[path = "constants_tests.rs"]
mod tests;
