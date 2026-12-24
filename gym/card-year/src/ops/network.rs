// lane: ops
//! `card.network` (`engine-design.md` §3.2).

use crate::wire::RunConstants;
use nanocrick::{OpCtx, OpInfo, Operator, SlotRef, Verdict, WireRecord};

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
    fn info(&self) -> OpInfo {
        todo!()
    }
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let _ = (ctx, rec, slot, &self.constants);
        todo!()
    }
}
