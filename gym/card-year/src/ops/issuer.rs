// lane: ops
//! `card.issuer` (`engine-design.md` §3.3).

use crate::wire::RunConstants;
use nanocrick::{OpCtx, OpInfo, Operator, SlotRef, Verdict, WireRecord};

/// The operator's name (OPS-001).
pub const NAME: &str = "card.issuer";
/// Slot bytes the operator owns (§3; OPS-005).
pub const OWNED_SLOT_BYTES: u64 = 0x0000_0000_FFFF_FFFF;
/// Scratch bytes the operator owns (§3; OPS-005).
pub const OWNED_SCRATCH_BYTES: u32 = 0;

/// Performs every slot write of intake and takes the credit decision (§3.3; OPS-016 to OPS-026, OPS-035, OPS-036; facet `AUTH` of the rules leaf).
#[derive(Clone, Debug)]
pub struct CardIssuer {
    constants: RunConstants,
}

impl CardIssuer {
    /// The operator for a run. It holds the constants and nothing else (§3, §3.4; OPS-034).
    pub fn new(constants: RunConstants) -> CardIssuer {
        CardIssuer { constants }
    }
}

/// `apply` only: `apply_batch` is not overridden (§3.4; OPS-029).
impl Operator for CardIssuer {
    fn info(&self) -> OpInfo {
        todo!()
    }
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let _ = (ctx, rec, slot, &self.constants);
        todo!()
    }
}
