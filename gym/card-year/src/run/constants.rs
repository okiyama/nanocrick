// lane: run-assemble
//! From a parsed manifest to the run tag and the run constants (`engine-design.md` §5.1, §5.2).

use super::change;
use super::error::{refusal, MANIFEST};
use super::Options;
use crate::wire::{RunConstants, RunParams};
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
/// `LATE_FEE_REPEAT`, `HOLD_DAYS`, `C`, `slot_count` and `RUN_TAG` (§5.1; RUN-002, RUN-003, RUN-098). They come from the
/// parameters; the manifest's lines `statements_per_account` and `slot_count` are not read. A fee amount or a term that
/// the manifest's version does not have is 0. Fails with `CARD-E-MANIFEST` for parameters the rules refuse. Of the
/// manifests that the world leaf's reader accepts, those are the ones of a rules version this program does not know;
/// [`super::check_inputs`] refuses them for every caller.
// @spec NC-GYM-CARD-ENGINE-RUN-002, NC-GYM-CARD-ENGINE-RUN-003, NC-GYM-CARD-ENGINE-RUN-098, NC-GYM-CARD-ENGINE-RUN-143, NC-GYM-CARD-ENGINE-RUN-146, NC-GYM-CARD-ENGINE-RUN-149, NC-GYM-CARD-ENGINE-RUN-200, NC-GYM-CARD-ENGINE-RUN-205
pub fn run_constants(manifest: &Manifest) -> Result<RunConstants, NcError> {
    let world = &manifest.params;
    let (late_fee_first, late_fee_repeat) = world.rules.late_fees().map_or((0, 0), |fees| (fees.late_fee_first, fees.late_fee_repeat));
    let params = RunParams {
        accounts: world.accounts,
        start_day: world.start_date,
        days: world.days(),
        approvals: world.approvals_per_account,
        issuers: world.issuers,
        rules_version: manifest.rules_version(),
        late_fee_first,
        late_fee_repeat,
        hold_days: world.rules.holds().map_or(0, |holds| holds.hold_days),
        run_tag: run_tag(manifest),
    };
    RunConstants::new(&params).map_err(|e| refusal(MANIFEST, e.message))
}

/// The constants a process works with: those of [`run_constants`], with `R` 4 where the options ask for it
/// and the manifest names 5. `RUN_TAG` stays the manifest's (§5.7). Any other version
/// that is not the manifest's own is refused with `CARD-E-VERSION`, after what [`run_constants`] refuses.
// @spec NC-GYM-CARD-ENGINE-RUN-211, NC-GYM-CARD-ENGINE-RUN-227, NC-GYM-CARD-ENGINE-RUN-213
pub fn applied_constants(manifest: &Manifest, options: &Options) -> Result<RunConstants, NcError> {
    let constants = run_constants(manifest)?;
    let rules_version = change::applied_version(constants.rules_version(), options)?;
    if rules_version == constants.rules_version() {
        return Ok(constants);
    }
    RunConstants::new(&RunParams { rules_version, ..*constants.params() }).map_err(|e| refusal(MANIFEST, e.message))
}

#[cfg(test)]
#[path = "constants_tests.rs"]
mod tests;
