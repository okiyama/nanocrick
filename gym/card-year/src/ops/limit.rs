// lane: ops
//! `card.limit` (`engine-design.md` §3.5), in the chain from rules version 5 on.

use crate::wire::{AuthSlot, LegPayload, RecordKind, RunConstants, LAYOUT_ID, PROFILE_ID};
use nanocrick::{Algebra, OpCtx, OpInfo, Operator, SlotRef, Verdict, WireRecord, PASS};
use nc_abi::NC_ABI_VERSION;

/// The operator's name (OPS-056).
pub const NAME: &str = "card.limit";
/// Slot bytes the operator owns (§3; OPS-057).
pub const OWNED_SLOT_BYTES: u64 = 0x0000_FF00_0000_0000;
/// Scratch bytes the operator owns (§3; OPS-057).
pub const OWNED_SCRATCH_BYTES: u32 = 1 << LIMIT_SCRATCH;
/// Index in `op_scratch` of the result of the limit test (§3.5; OPS-057).
pub const LIMIT_SCRATCH: usize = 2;
/// Result of the limit test: the request is within the limit, or the account has none (§3.5; OPS-061).
pub const WITHIN_LIMIT: u8 = 1;
/// Result of the limit test: the limit refuses the request (§3.5; OPS-061).
pub const REFUSED_BY_LIMIT: u8 = 2;

/// Sets the request limit of an account, makes the limit test on every `AUTH_DECIDE` leg and tells `card.issuer` the
/// result through its scratch byte (§3.5; OPS-056 to OPS-068, OPS-078; facet `LIMIT` of the rules leaf).
#[derive(Clone, Debug)]
pub struct CardLimit {
    constants: RunConstants,
}

impl CardLimit {
    /// The operator for a run. It holds the constants and nothing else (§3, §3.4; OPS-067).
    pub fn new(constants: RunConstants) -> CardLimit {
        CardLimit { constants }
    }

    /// The limit test on a leg (`mid-year-rule-design.md` §5.2) and its result. A leg that names no request number of 16
    /// bits, which `card.edge` rejects, uses nothing up, and a limited account does not have it within its limit.
    // @spec NC-GYM-CARD-ENGINE-OPS-060, NC-GYM-CARD-ENGINE-OPS-065, NC-GYM-CARD-ENGINE-OPS-066, NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-021, NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024, NC-GYM-CARD-RULES-LIMIT-025, NC-GYM-CARD-RULES-LIMIT-026, NC-GYM-CARD-RULES-LIMIT-027
    fn test(&self, rec: &WireRecord, account: u32, slot: SlotRef<'_>) -> u8 {
        let mut auth = AuthSlot(slot);
        if auth.request_limit() == 0 {
            return WITHIN_LIMIT;
        }
        // In 64 bits, where a slot before the account's first approval gives a number beyond every request.
        let n = u64::from(LegPayload(&rec.payload).approval_slot()).wrapping_sub(u64::from(self.constants.approval(account, 0)));
        if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {
            return REFUSED_BY_LIMIT;
        }
        // An accepted leg has `n < N <= 65,535`; of the numbers that fit the field only 65,535 itself wraps.
        auth.set_limit_next((n as u16).wrapping_add(1));
        if auth.cycle_requests() >= auth.request_limit() {
            return REFUSED_BY_LIMIT;
        }
        auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));
        WITHIN_LIMIT
    }
}

/// `LIMIT_SET` (`mid-year-rule-design.md` §4): the first one sets the limit, and a later one changes nothing.
// @spec NC-GYM-CARD-ENGINE-OPS-059, NC-GYM-CARD-RULES-LIMIT-016, NC-GYM-CARD-RULES-LIMIT-017, NC-GYM-CARD-RULES-LIMIT-018
fn set_limit(rec: &WireRecord, slot: SlotRef<'_>) {
    let mut auth = AuthSlot(slot);
    if auth.request_limit() == 0 {
        auth.set_request_limit(rec.primary_value as u16);
    }
}

/// `apply` only: `apply_batch` is not overridden (§3.4; OPS-029).
impl Operator for CardLimit {
    // @spec NC-GYM-CARD-ENGINE-OPS-057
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
    /// The slot is an AUTH slot or stays as it is: the mask holds for a slot of every kind, so the engine would not notice.
    // @spec NC-GYM-CARD-ENGINE-OPS-058, NC-GYM-CARD-ENGINE-OPS-061, NC-GYM-CARD-ENGINE-OPS-062, NC-GYM-CARD-ENGINE-OPS-063, NC-GYM-CARD-ENGINE-OPS-064, NC-GYM-CARD-ENGINE-OPS-067, NC-GYM-CARD-ENGINE-OPS-068, NC-GYM-CARD-ENGINE-OPS-078, NC-GYM-CARD-RULES-LIMIT-014, NC-GYM-CARD-RULES-LIMIT-015, NC-GYM-CARD-RULES-LIMIT-037
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let account = self.constants.account_of_auth(rec.domain_id);
        match (RecordKind::from_code(rec.category_code, self.constants.rules_version()), account) {
            (Some(RecordKind::AuthDecide), Some(account)) => rec.op_scratch[LIMIT_SCRATCH] = self.test(rec, account, slot),
            (Some(RecordKind::AuthDecide), None) => rec.op_scratch[LIMIT_SCRATCH] = REFUSED_BY_LIMIT,
            (Some(RecordKind::LimitSet), Some(_)) => set_limit(rec, slot),
            _ => {}
        }
        PASS
    }
}
