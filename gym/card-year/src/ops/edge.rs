// lane: ops
//! `card.edge` (`engine-design.md` §3.1).

use crate::wire::RunConstants;
use nanocrick::{OpCtx, OpInfo, Operator, SlotRef, Verdict, WireRecord};

/// The operator's name (OPS-001).
pub const NAME: &str = "card.edge";
/// Slot bytes the operator owns (§3; OPS-003).
pub const OWNED_SLOT_BYTES: u64 = 0;
/// Scratch bytes the operator owns (§3; OPS-003).
pub const OWNED_SCRATCH_BYTES: u32 = 0;

/// Rejects every leg that fails an application check of `rules-design.md` §3.4 and passes the rest. Reads no slot and writes nothing (§3.1; OPS-006 to OPS-009; `NC-GYM-CARD-RULES-WIRE-068` to `WIRE-087`).
#[derive(Clone, Debug)]
pub struct CardEdge {
    constants: RunConstants,
}

impl CardEdge {
    /// The operator for a run. It holds the constants and nothing else (§3, §3.4; OPS-034).
    pub fn new(constants: RunConstants) -> CardEdge {
        CardEdge { constants }
    }
}

/// `apply` only: `apply_batch` is not overridden (§3.4; OPS-029).
impl Operator for CardEdge {
    fn info(&self) -> OpInfo {
        todo!()
    }
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let _ = (ctx, rec, slot, &self.constants);
        todo!()
    }
}
