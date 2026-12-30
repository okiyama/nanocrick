// lane: ops
//! `card.edge` (`engine-design.md` §3.1).

use crate::wire::{
    AccountOpenPayload, LegPayload, PaymentPayload, RecordKind, RunConstants, SlotKind, LAYOUT_ID, MAX_AMOUNT, MAX_CYCLE_DAY, MAX_PAYMENT_NUMBER, PROFILE_ID,
    REQUEST_LIMITS,
};
use nanocrick::{Algebra, OpCtx, OpInfo, Operator, SlotRef, Verdict, WireRecord, PASS, REJECT};
use nc_abi::{NC_ABI_VERSION, NC_RECFLAG_CRC_PRESENT};

/// The operator's name (OPS-001).
pub const NAME: &str = "card.edge";
/// Slot bytes the operator owns (§3; OPS-003).
pub const OWNED_SLOT_BYTES: u64 = 0;
/// Scratch bytes the operator owns (§3; OPS-003).
pub const OWNED_SCRATCH_BYTES: u32 = 0;

/// Rejects every leg that fails an application check of `rules-design.md` §3.4 for the run's rules version and passes the rest. Reads no slot and writes nothing (§3.1; OPS-006 to OPS-009, OPS-038, OPS-046, OPS-049, OPS-075, OPS-077; `NC-GYM-CARD-RULES-WIRE-068` to `WIRE-087`, `WIRE-129` to `WIRE-134`, `NC-GYM-CARD-RULES-LIMIT-004` to `LIMIT-010`).
#[derive(Clone, Debug)]
pub struct CardEdge {
    constants: RunConstants,
}

impl CardEdge {
    /// The operator for a run. It holds the constants and nothing else (§3, §3.4; OPS-034).
    pub fn new(constants: RunConstants) -> CardEdge {
        CardEdge { constants }
    }

    /// Whether the record passes every application check of `rules-design.md` §3.4. The checks share one
    /// dead-letter reason, so their order here cannot be observed.
    // @spec NC-GYM-CARD-RULES-WIRE-068, NC-GYM-CARD-RULES-WIRE-069, NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-RULES-WIRE-071, NC-GYM-CARD-RULES-WIRE-072, NC-GYM-CARD-RULES-WIRE-073, NC-GYM-CARD-RULES-WIRE-074, NC-GYM-CARD-RULES-WIRE-075, NC-GYM-CARD-RULES-WIRE-076, NC-GYM-CARD-RULES-WIRE-077, NC-GYM-CARD-RULES-WIRE-078, NC-GYM-CARD-RULES-WIRE-079, NC-GYM-CARD-RULES-WIRE-080, NC-GYM-CARD-RULES-WIRE-081, NC-GYM-CARD-RULES-WIRE-082, NC-GYM-CARD-RULES-WIRE-083, NC-GYM-CARD-RULES-WIRE-084, NC-GYM-CARD-RULES-WIRE-085, NC-GYM-CARD-RULES-WIRE-129, NC-GYM-CARD-RULES-LIMIT-004, NC-GYM-CARD-RULES-LIMIT-005, NC-GYM-CARD-RULES-LIMIT-006, NC-GYM-CARD-RULES-LIMIT-007, NC-GYM-CARD-RULES-LIMIT-008, NC-GYM-CARD-RULES-LIMIT-009, NC-GYM-CARD-RULES-LIMIT-010
    fn accepts(&self, rec: &WireRecord) -> bool {
        let c = &self.constants;
        if rec.record_flags & NC_RECFLAG_CRC_PRESENT == 0
            || !(c.open_ns()..c.end_ns()).contains(&rec.timestamp_ns)
            || !(1..=MAX_AMOUNT).contains(&rec.primary_value)
            || rec.secondary_value != 0
        {
            return false;
        }
        let Some(kind) = RecordKind::from_code(rec.category_code, c.rules_version()) else {
            return false;
        };
        if kind == RecordKind::AccountOpen {
            let opening = AccountOpenPayload(&rec.payload);
            return c.account_of_auth(rec.domain_id).is_some()
                && (1..=MAX_CYCLE_DAY).contains(&opening.cycle_day())
                && opening.reserved_is_zero();
        }
        if kind == RecordKind::Payment {
            return self.accepts_payment(rec);
        }
        if kind == RecordKind::LimitSet {
            // Every limit is also an amount, so the test above refuses none.
            return c.account_of_auth(rec.domain_id).is_some() && REQUEST_LIMITS.contains(&rec.primary_value) && rec.payload == [0; 64];
        }
        let leg = LegPayload(&rec.payload);
        // Only accounts `0 ..= A - 1` have a block; the arithmetic alone would give `account_slot` 0 or `A + 1` one too.
        let Some(account) = c.account_of_auth(leg.account_slot()) else {
            return false;
        };
        let addressed = if kind.addressed_to() == SlotKind::Auth { leg.account_slot() } else { leg.approval_slot() };
        rec.domain_id == addressed && c.request_in_block(account, leg.approval_slot()).is_some() && leg.reserved_is_zero()
    }

    /// The checks that only a `PAYMENT` has. Its address takes two conditions, which together make
    /// `account_slot` the AUTH slot of the paid account; a third test on `account_slot` would hide a missing first.
    // @spec NC-GYM-CARD-ENGINE-OPS-046, NC-GYM-CARD-ENGINE-OPS-049, NC-GYM-CARD-RULES-WIRE-130, NC-GYM-CARD-RULES-WIRE-131, NC-GYM-CARD-RULES-WIRE-132, NC-GYM-CARD-RULES-WIRE-133, NC-GYM-CARD-RULES-WIRE-134
    fn accepts_payment(&self, rec: &WireRecord) -> bool {
        let payment = PaymentPayload(&rec.payload);
        let domain = u64::from(rec.domain_id);
        if !self.constants.slots(SlotKind::Ledger).contains(&domain) {
            return false;
        }
        // In 64 bits, where the sum is exact for any two `u32`.
        if u64::from(payment.account_slot()).wrapping_add(u64::from(self.constants.accounts())) != domain {
            return false;
        }
        payment.payment_number() <= MAX_PAYMENT_NUMBER && payment.reserved_is_zero()
    }
}

/// `apply` only: `apply_batch` is not overridden (§3.4; OPS-029).
impl Operator for CardEdge {
    // @spec NC-GYM-CARD-ENGINE-OPS-002, NC-GYM-CARD-ENGINE-OPS-003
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
    // @spec NC-GYM-CARD-ENGINE-OPS-006, NC-GYM-CARD-ENGINE-OPS-007, NC-GYM-CARD-ENGINE-OPS-008, NC-GYM-CARD-ENGINE-OPS-009, NC-GYM-CARD-ENGINE-OPS-027, NC-GYM-CARD-ENGINE-OPS-028, NC-GYM-CARD-ENGINE-OPS-029, NC-GYM-CARD-ENGINE-OPS-031, NC-GYM-CARD-ENGINE-OPS-033, NC-GYM-CARD-ENGINE-OPS-034, NC-GYM-CARD-ENGINE-OPS-037, NC-GYM-CARD-ENGINE-OPS-038, NC-GYM-CARD-ENGINE-OPS-044, NC-GYM-CARD-ENGINE-OPS-075, NC-GYM-CARD-ENGINE-OPS-077, NC-GYM-CARD-RULES-WIRE-086, NC-GYM-CARD-RULES-WIRE-087
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        if self.accepts(rec) {
            PASS
        } else {
            REJECT
        }
    }
}
