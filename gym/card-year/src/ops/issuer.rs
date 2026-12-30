// lane: ops
//! `card.issuer` (`engine-design.md` §3.3).

use super::limit::{LIMIT_SCRATCH, WITHIN_LIMIT};
use super::network::{ROUTE_AGREES, ROUTE_SCRATCH};
use crate::wire::{
    legs, log_entry, response, with_log_entry, AccountOpenPayload, ApprovalSlot, AuthSlot, LegPayload, RecordKind, RunConstants, ACCOUNT_IS_OPEN,
    LAYOUT_ID, LOG_ENTRIES, PROFILE_ID,
};
use nanocrick::{Algebra, OpCtx, OpInfo, Operator, SlotRef, Verdict, WireRecord, DROP, EMIT};
use nc_abi::NC_ABI_VERSION;

/// The operator's name (OPS-001).
pub const NAME: &str = "card.issuer";
/// Slot bytes the operator owns (§3; OPS-005).
pub const OWNED_SLOT_BYTES: u64 = 0x0000_0000_FFFF_FFFF;
/// Scratch bytes the operator owns (§3; OPS-005).
pub const OWNED_SCRATCH_BYTES: u32 = 0;

/// Performs every slot write of intake on AUTH and APPROVAL and takes the credit decision (§3.3; OPS-016 to OPS-026, OPS-035, OPS-036, OPS-042, OPS-043, OPS-069, OPS-070, OPS-072, OPS-073, OPS-076; facets `AUTH` and `LIMIT` of the rules leaf).
#[derive(Clone, Debug)]
pub struct CardIssuer {
    constants: RunConstants,
}

impl CardIssuer {
    /// The operator for a run. It holds the constants and nothing else (§3, §3.4; OPS-034).
    pub fn new(constants: RunConstants) -> CardIssuer {
        CardIssuer { constants }
    }

    /// `ACCOUNT_OPEN` (`rules-design.md` §5.1).
    // @spec NC-GYM-CARD-ENGINE-OPS-016, NC-GYM-CARD-RULES-AUTH-001, NC-GYM-CARD-RULES-AUTH-002, NC-GYM-CARD-RULES-AUTH-003, NC-GYM-CARD-RULES-AUTH-004, NC-GYM-CARD-RULES-AUTH-005, NC-GYM-CARD-RULES-AUTH-006, NC-GYM-CARD-RULES-AUTH-007
    fn open(&self, rec: &WireRecord, slot: SlotRef<'_>) -> Verdict {
        let mut auth = AuthSlot(slot);
        if auth.status() == 0 {
            auth.set_status(ACCOUNT_IS_OPEN);
            auth.set_cycle_day(AccountOpenPayload(&rec.payload).cycle_day());
            auth.set_credit_limit(rec.primary_value as u32);
            // Added, not set: clearings posted before the opening have already lowered it.
            auth.set_open_to_buy(auth.open_to_buy().wrapping_add(rec.primary_value));
        }
        DROP
    }

    /// `AUTH_DECIDE` (`rules-design.md` §5.2). Comparisons are on `u32`, wider than every field compared.
    // @spec NC-GYM-CARD-ENGINE-OPS-017, NC-GYM-CARD-ENGINE-OPS-022, NC-GYM-CARD-ENGINE-OPS-023, NC-GYM-CARD-ENGINE-OPS-037, NC-GYM-CARD-RULES-AUTH-008, NC-GYM-CARD-RULES-AUTH-009, NC-GYM-CARD-RULES-AUTH-010, NC-GYM-CARD-RULES-AUTH-011, NC-GYM-CARD-RULES-AUTH-012, NC-GYM-CARD-RULES-AUTH-013, NC-GYM-CARD-RULES-AUTH-014, NC-GYM-CARD-RULES-AUTH-015, NC-GYM-CARD-RULES-AUTH-016, NC-GYM-CARD-RULES-AUTH-017, NC-GYM-CARD-RULES-AUTH-018, NC-GYM-CARD-RULES-AUTH-019, NC-GYM-CARD-RULES-AUTH-020, NC-GYM-CARD-RULES-AUTH-021, NC-GYM-CARD-RULES-AUTH-022, NC-GYM-CARD-RULES-AUTH-023, NC-GYM-CARD-RULES-AUTH-024, NC-GYM-CARD-RULES-AUTH-030, NC-GYM-CARD-RULES-AUTH-031, NC-GYM-CARD-RULES-AUTH-032, NC-GYM-CARD-ENGINE-OPS-069, NC-GYM-CARD-RULES-LIMIT-032, NC-GYM-CARD-RULES-LIMIT-033, NC-GYM-CARD-RULES-LIMIT-034, NC-GYM-CARD-RULES-LIMIT-035, NC-GYM-CARD-RULES-LIMIT-036
    fn decide(&self, rec: &WireRecord, slot: SlotRef<'_>) -> Verdict {
        let leg = LegPayload(&rec.payload);
        let request = self.constants.account_of_auth(leg.account_slot()).and_then(|a| self.constants.request_in_block(a, leg.approval_slot()));
        // A leg that names no request, which `card.edge` rejects, changes nothing.
        let Some(n) = request else {
            return DROP;
        };
        let mut auth = AuthSlot(slot);
        let base = u32::from(auth.window_base());
        if n < base {
            return DROP;
        }
        let entry = n.wrapping_sub(base);
        let log = auth.decision_log();
        if entry < LOG_ENTRIES && log_entry(log, entry) != response::NONE {
            return DROP;
        }
        // `n < N <= 65,535`, so `n + 1` fits the field.
        auth.set_window_next(auth.window_next().max(n.wrapping_add(1) as u16));
        if entry >= LOG_ENTRIES {
            return DROP;
        }
        let code = credit_decision(rec, &auth, self.constants.rules_version());
        auth.set_decision_log(with_log_entry(log, entry, code));
        if code != response::APPROVED {
            return DROP;
        }
        auth.set_holds_window(auth.holds_window().wrapping_add(rec.primary_value as u32));
        EMIT
    }

    /// `AUTH_RECORD` (`rules-design.md` §5.4).
    // @spec NC-GYM-CARD-ENGINE-OPS-020, NC-GYM-CARD-RULES-AUTH-033, NC-GYM-CARD-RULES-AUTH-034, NC-GYM-CARD-RULES-AUTH-035, NC-GYM-CARD-RULES-AUTH-036, NC-GYM-CARD-RULES-AUTH-037, NC-GYM-CARD-RULES-AUTH-038, NC-GYM-CARD-RULES-AUTH-039, NC-GYM-CARD-RULES-AUTH-040, NC-GYM-CARD-RULES-AUTH-041
    fn record(&self, rec: &WireRecord, slot: SlotRef<'_>) -> Verdict {
        let mut approval = ApprovalSlot(slot);
        let received = approval.legs();
        if received & legs::AUTH_RECORD == 0 {
            let leg = LegPayload(&rec.payload);
            approval.set_legs(received | legs::AUTH_RECORD);
            approval.set_mcc(leg.mcc());
            approval.set_request_amount(rec.primary_value as u32);
            approval.set_request_s(self.constants.stored_second(rec.timestamp_ns));
            approval.set_merchant(leg.merchant());
        }
        DROP
    }

    /// `CLEARING` (`rules-design.md` §5.5). Never judged here; settlement decides what it means.
    // @spec NC-GYM-CARD-ENGINE-OPS-021, NC-GYM-CARD-RULES-AUTH-042, NC-GYM-CARD-RULES-AUTH-043, NC-GYM-CARD-RULES-AUTH-044, NC-GYM-CARD-RULES-AUTH-045, NC-GYM-CARD-RULES-AUTH-046, NC-GYM-CARD-RULES-AUTH-047
    fn clear(&self, rec: &WireRecord, slot: SlotRef<'_>) -> Verdict {
        let mut approval = ApprovalSlot(slot);
        let received = approval.legs();
        if received & legs::CLEARING == 0 {
            approval.set_legs(received | legs::CLEARING);
            approval.set_clearing_amount(rec.primary_value as u32);
            approval.set_clearing_s(self.constants.stored_second(rec.timestamp_ns));
        }
        DROP
    }
}

/// The response code for a leg (`rules-design.md` §5.3, from version 5 on `mid-year-rule-design.md` §5.3): the first test
/// that fails gives it. Below version 5 `card.limit` is not in the chain, and its scratch byte is not looked at.
// @spec NC-GYM-CARD-ENGINE-OPS-018, NC-GYM-CARD-ENGINE-OPS-019, NC-GYM-CARD-ENGINE-OPS-037, NC-GYM-CARD-RULES-AUTH-025, NC-GYM-CARD-RULES-AUTH-026, NC-GYM-CARD-RULES-AUTH-027, NC-GYM-CARD-RULES-AUTH-028, NC-GYM-CARD-RULES-AUTH-029, NC-GYM-CARD-ENGINE-OPS-070, NC-GYM-CARD-ENGINE-OPS-076, NC-GYM-CARD-RULES-LIMIT-028, NC-GYM-CARD-RULES-LIMIT-029, NC-GYM-CARD-RULES-LIMIT-030, NC-GYM-CARD-RULES-LIMIT-031
fn credit_decision(rec: &WireRecord, auth: &AuthSlot<SlotRef<'_>>, rules_version: u32) -> u8 {
    if rec.op_scratch[ROUTE_SCRATCH] != ROUTE_AGREES {
        return response::DECLINED_NO_ROUTE;
    }
    if auth.status() != ACCOUNT_IS_OPEN {
        return response::DECLINED_NOT_OPEN;
    }
    if rules_version >= 5 && rec.op_scratch[LIMIT_SCRATCH] != WITHIN_LIMIT {
        return response::DECLINED_LIMIT;
    }
    // In 128 bits, where the difference is exact for any slot.
    let left = i128::from(auth.open_to_buy()).wrapping_sub(i128::from(auth.holds_window()));
    if i128::from(rec.primary_value) > left {
        return response::DECLINED_FUNDS;
    }
    response::APPROVED
}

/// `apply` only: `apply_batch` is not overridden (§3.4; OPS-029).
impl Operator for CardIssuer {
    // @spec NC-GYM-CARD-ENGINE-OPS-002, NC-GYM-CARD-ENGINE-OPS-005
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
    // @spec NC-GYM-CARD-ENGINE-OPS-024, NC-GYM-CARD-ENGINE-OPS-025, NC-GYM-CARD-ENGINE-OPS-026, NC-GYM-CARD-ENGINE-OPS-027, NC-GYM-CARD-ENGINE-OPS-028, NC-GYM-CARD-ENGINE-OPS-029, NC-GYM-CARD-ENGINE-OPS-030, NC-GYM-CARD-ENGINE-OPS-031, NC-GYM-CARD-ENGINE-OPS-033, NC-GYM-CARD-ENGINE-OPS-034, NC-GYM-CARD-ENGINE-OPS-035, NC-GYM-CARD-ENGINE-OPS-036, NC-GYM-CARD-ENGINE-OPS-042, NC-GYM-CARD-ENGINE-OPS-043, NC-GYM-CARD-ENGINE-OPS-044, NC-GYM-CARD-ENGINE-OPS-072, NC-GYM-CARD-ENGINE-OPS-073, NC-GYM-CARD-RULES-LIMIT-019, NC-GYM-CARD-RULES-AUTH-048, NC-GYM-CARD-RULES-AUTH-052, NC-GYM-CARD-RULES-WIRE-114
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        match RecordKind::from_code(rec.category_code, self.constants.rules_version()) {
            Some(RecordKind::AccountOpen) => self.open(rec, slot),
            Some(RecordKind::AuthDecide) => self.decide(rec, slot),
            Some(RecordKind::AuthRecord) => self.record(rec, slot),
            Some(RecordKind::Clearing) => self.clear(rec, slot),
            // A payment has had its whole effect in `card.network`, a limit in `card.limit`.
            Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,
        }
    }
}
