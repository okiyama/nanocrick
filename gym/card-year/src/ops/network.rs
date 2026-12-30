// lane: ops
//! `card.network` (`engine-design.md` §3.2).

use crate::wire::{LedgerSlot, LegPayload, PaymentPayload, RecordKind, RunConstants, LAYOUT_ID, PROFILE_ID};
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

/// How many numbers below the highest one taken can still be taken from version 3 on (`rules-design.md` §5.6).
const OWED_NUMBERS: u16 = 5;
/// `payments_owed` with every number owed.
const ALL_OWED: u8 = (1 << OWED_NUMBERS) - 1;

/// Compares the issuer on an `AUTH_DECIDE` leg with the account's and tells `card.issuer` through its scratch byte.
/// From rules version 2 on it also takes payments in (§3.2; OPS-010 to OPS-015, OPS-039 to OPS-041, OPS-045, OPS-047,
/// OPS-050 to OPS-054).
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

/// `PAYMENT` (`rules-design.md` §5.6), decided by the operator's own eight bytes. The sum is formed in 64
/// bits and stored modulo `2^48`, from version 3 on modulo `2^43`. A record that `card.edge` rejects is not told apart here: it gets the same
/// wrapping arithmetic, inside the same bytes.
// @spec NC-GYM-CARD-ENGINE-OPS-039, NC-GYM-CARD-ENGINE-OPS-041, NC-GYM-CARD-ENGINE-OPS-045, NC-GYM-CARD-ENGINE-OPS-047, NC-GYM-CARD-ENGINE-OPS-050, NC-GYM-CARD-ENGINE-OPS-051, NC-GYM-CARD-ENGINE-OPS-052, NC-GYM-CARD-ENGINE-OPS-053, NC-GYM-CARD-ENGINE-OPS-054, NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050, NC-GYM-CARD-RULES-AUTH-051, NC-GYM-CARD-RULES-AUTH-053, NC-GYM-CARD-RULES-AUTH-054, NC-GYM-CARD-RULES-AUTH-055, NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-057, NC-GYM-CARD-RULES-AUTH-073, NC-GYM-CARD-RULES-AUTH-074, NC-GYM-CARD-RULES-WIRE-149, NC-GYM-CARD-RULES-WIRE-126, NC-GYM-CARD-RULES-SETTLE-065
fn take_in(rec: &WireRecord, slot: SlotRef<'_>, rules_version: u32) {
    let number = PaymentPayload(&rec.payload).payment_number();
    let mut ledger = LedgerSlot(slot);
    if number >= ledger.payment_next() {
        if rules_version >= 3 {
            ledger.set_payments_owed(owed_after(ledger.payments_owed(), number - ledger.payment_next()));
        }
        ledger.set_payment_next(number.wrapping_add(1));
    } else if rules_version < 3 || !take_owed(&mut ledger, number) {
        return;
    }
    ledger.set_payments_window(ledger.payments_window(rules_version).wrapping_add(rec.primary_value as u64), rules_version);
}

/// `payments_owed` after a payment in turn that passes over this many numbers. The highest number until now moves to the
/// place above them and has come; the numbers passed over are owed. All five are once five or more are passed over.
fn owed_after(owed: u8, passed_over: u16) -> u8 {
    let n = if passed_over < OWED_NUMBERS { u32::from(passed_over) } else { u32::from(OWED_NUMBERS) };
    (u32::from(owed) << (n + 1) | ((1 << n) - 1)) as u8 & ALL_OWED
}

/// Takes a number below `payment_next` off the owed ones. Returns whether it was one: the highest number and one out of
/// reach have no place there.
fn take_owed(ledger: &mut LedgerSlot<SlotRef<'_>>, number: u16) -> bool {
    // 1 for the highest number taken, 2 for the one at place 0.
    let below = ledger.payment_next() - number;
    if below < 2 || below > OWED_NUMBERS + 1 {
        return false;
    }
    let (owed, bit) = (ledger.payments_owed(), 1 << (below - 2));
    if owed & bit == 0 {
        return false;
    }
    ledger.set_payments_owed(owed & !bit);
    true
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
    // @spec NC-GYM-CARD-ENGINE-OPS-010, NC-GYM-CARD-ENGINE-OPS-011, NC-GYM-CARD-ENGINE-OPS-012, NC-GYM-CARD-ENGINE-OPS-013, NC-GYM-CARD-ENGINE-OPS-014, NC-GYM-CARD-ENGINE-OPS-015, NC-GYM-CARD-ENGINE-OPS-027, NC-GYM-CARD-ENGINE-OPS-028, NC-GYM-CARD-ENGINE-OPS-029, NC-GYM-CARD-ENGINE-OPS-030, NC-GYM-CARD-ENGINE-OPS-031, NC-GYM-CARD-ENGINE-OPS-033, NC-GYM-CARD-ENGINE-OPS-034, NC-GYM-CARD-ENGINE-OPS-037, NC-GYM-CARD-ENGINE-OPS-040, NC-GYM-CARD-ENGINE-OPS-044, NC-GYM-CARD-ENGINE-OPS-071, NC-GYM-CARD-RULES-AUTH-025, NC-GYM-CARD-RULES-AUTH-048, NC-GYM-CARD-RULES-WIRE-114
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        if rec.category_code == RecordKind::AuthDecide.code() {
            let leg = LegPayload(&rec.payload);
            // A leg that names no account, which `card.edge` rejects, agrees with no issuer.
            let agrees = self.constants.account_of_auth(leg.account_slot()).is_some_and(|a| self.constants.issuer_of(a) == leg.issuer());
            rec.op_scratch[ROUTE_SCRATCH] = if agrees { ROUTE_AGREES } else { ROUTE_DIFFERS };
        } else if RecordKind::from_code(rec.category_code, self.constants.rules_version()) == Some(RecordKind::Payment) {
            take_in(rec, slot, self.constants.rules_version());
        }
        PASS
    }
}
