// lane: ops
//! `card.network` (`engine-design.md` §3.2).

use crate::wire::{LegPayload, RecordKind, RunConstants, LAYOUT_ID, PROFILE_ID};
use nanocrick::{Algebra, OpCtx, OpInfo, Operator, SlotRef, Verdict, WireRecord, PASS};
use nc_abi::NC_ABI_VERSION;

/// The operator's name (OPS-001).
pub const NAME: &str = "card.network";
/// Slot bytes the operator owns (§3; OPS-004).
pub const OWNED_SLOT_BYTES: u64 = 0x0000_00FF_0000_0000;
/// Scratch bytes the operator owns (§3; OPS-004).
pub const OWNED_SCRATCH_BYTES: u32 = 1 << ROUTE_SCRATCH;
/// Index in `op_scratch` of the route result (§3.2; OPS-004).
pub const ROUTE_SCRATCH: usize = 1;
/// Route result: the leg carries the account's issuer (§3.2; OPS-010).
pub const ROUTE_AGREES: u8 = 1;
/// Route result: it carries another (§3.2; OPS-011).
pub const ROUTE_DIFFERS: u8 = 2;

/// Compares the issuer on an `AUTH_DECIDE` leg with the account's and tells `card.issuer` through its scratch byte (§3.2; OPS-010 to OPS-015).
#[derive(Clone, Debug)]
pub struct CardNetwork {
    constants: RunConstants,
}

impl CardNetwork {
    /// The operator for a run. It holds the constants and nothing else (§3, §3.4; OPS-034).
    pub fn new(constants: RunConstants) -> CardNetwork {
        CardNetwork { constants }
    }
}

/// `apply` only: `apply_batch` is not overridden (§3.4; OPS-029).
impl Operator for CardNetwork {
    // @spec NC-GYM-CARD-ENGINE-OPS-002, NC-GYM-CARD-ENGINE-OPS-004
    fn info(&self) -> OpInfo {
        OpInfo {
            name: NAME,
            abi_version: NC_ABI_VERSION,
            layout_id: LAYOUT_ID,
            profile_id: PROFILE_ID,
            owned_slot_bytes: OWNED_SLOT_BYTES,
            owned_scratch_bytes: OWNED_SCRATCH_BYTES,
            algebra: Algebra::default(),
        }
    }
    // @spec NC-GYM-CARD-ENGINE-OPS-010, NC-GYM-CARD-ENGINE-OPS-011, NC-GYM-CARD-ENGINE-OPS-012, NC-GYM-CARD-ENGINE-OPS-013, NC-GYM-CARD-ENGINE-OPS-014, NC-GYM-CARD-ENGINE-OPS-015, NC-GYM-CARD-ENGINE-OPS-027, NC-GYM-CARD-ENGINE-OPS-028, NC-GYM-CARD-ENGINE-OPS-029, NC-GYM-CARD-ENGINE-OPS-031, NC-GYM-CARD-ENGINE-OPS-033, NC-GYM-CARD-ENGINE-OPS-034, NC-GYM-CARD-RULES-AUTH-025
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        if rec.category_code == RecordKind::AuthDecide.code() {
            let leg = LegPayload(&rec.payload);
            // A leg that names no account, which `card.edge` rejects, agrees with no issuer.
            let agrees = self.constants.account_of_auth(leg.account_slot()).is_some_and(|a| self.constants.issuer_of(a) == leg.issuer());
            rec.op_scratch[ROUTE_SCRATCH] = if agrees { ROUTE_AGREES } else { ROUTE_DIFFERS };
        }
        PASS
    }
}
