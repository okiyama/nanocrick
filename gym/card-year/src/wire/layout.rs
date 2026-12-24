// lane: wire
//! The field tables of the five slot kinds (`rules-design.md` §4) and of the two data-record payloads
//! (§3.2), and the typed views generated from them. **An offset is written down here and nowhere else.**
//!
//! Each `view!` table below makes, for a layout `X`:
//! - the struct `X<S>`, a view over any 64 bytes `S` that implements [`SlotRead`] (and [`SlotWrite`] for writing);
//! - for each line `name / set_name: ty @ offset`, a reader `fn name(&self) -> ty` and, on a writable
//!   view, a writer `fn set_name(&mut self, value: ty)`;
//! - the table of its fields and its reserved ranges, which [`fields`] and [`reserved`] return by slot kind.
//!
//! `S` is `&[u8; 64]` or `&mut [u8; 64]` (image bytes, a payload, `StateSlot::bytes`) or the engine's
//! `SlotRef` (operators, and settlement through `StateTable::slot`). A field access is one
//! little-endian load or store at a constant offset. It allocates nothing and accepts every bit
//! pattern. The one panic is the engine's own: in debug builds a `SlotRef` refuses bytes outside the
//! operator's mask, so an operator calls only accessors of fields it owns.

use crate::wire::plan::SlotKind;
use core::ops::Range;
use nanocrick::SlotRef;

/// Reads little-endian integers from 64 bytes. An `offset` whose field ends past byte 63 panics; the
/// views pass constants from the tables only.
pub trait SlotRead {
    /// The byte at `offset`.
    fn load_u8(&self, offset: usize) -> u8;
    /// The `u16` at `offset`.
    fn load_u16(&self, offset: usize) -> u16;
    /// The `u32` at `offset`.
    fn load_u32(&self, offset: usize) -> u32;
    /// The `u64` at `offset`; an `i64` field is this value cast.
    fn load_u64(&self, offset: usize) -> u64;
}

/// Writes little-endian integers into 64 bytes, under the bounds of [`SlotRead`].
pub trait SlotWrite: SlotRead {
    /// Writes the byte at `offset`.
    fn store_u8(&mut self, offset: usize, value: u8);
    /// Writes the `u16` at `offset`.
    fn store_u16(&mut self, offset: usize, value: u16);
    /// Writes the `u32` at `offset`.
    fn store_u32(&mut self, offset: usize, value: u32);
    /// Writes the `u64` at `offset`.
    fn store_u64(&mut self, offset: usize, value: u64);
}

macro_rules! impl_read {
    ($t:ty) => {
        impl SlotRead for $t {
            #[inline(always)]
            fn load_u8(&self, offset: usize) -> u8 {
                let _ = offset;
                todo!()
            }
            #[inline(always)]
            fn load_u16(&self, offset: usize) -> u16 {
                let _ = offset;
                todo!()
            }
            #[inline(always)]
            fn load_u32(&self, offset: usize) -> u32 {
                let _ = offset;
                todo!()
            }
            #[inline(always)]
            fn load_u64(&self, offset: usize) -> u64 {
                let _ = offset;
                todo!()
            }
        }
    };
}
macro_rules! impl_write {
    ($t:ty) => {
        impl SlotWrite for $t {
            #[inline(always)]
            fn store_u8(&mut self, offset: usize, value: u8) {
                let _ = (offset, value);
                todo!()
            }
            #[inline(always)]
            fn store_u16(&mut self, offset: usize, value: u16) {
                let _ = (offset, value);
                todo!()
            }
            #[inline(always)]
            fn store_u32(&mut self, offset: usize, value: u32) {
                let _ = (offset, value);
                todo!()
            }
            #[inline(always)]
            fn store_u64(&mut self, offset: usize, value: u64) {
                let _ = (offset, value);
                todo!()
            }
        }
    };
}
impl_read!(&[u8; 64]);
impl_read!(&mut [u8; 64]);
impl_read!(SlotRef<'_>);
impl_write!(&mut [u8; 64]);
impl_write!(SlotRef<'_>);

/// One field of a layout, for code that names fields at run time (the comparison's report, the invariant
/// checker's violations, tests that damage one field).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    /// The rules' name of the field.
    pub name: &'static str,
    /// Its first byte.
    pub offset: usize,
    /// Its width in bytes: 1, 2, 4 or 8.
    pub width: usize,
    /// Whether it is an `i64`; every other field is unsigned.
    pub signed: bool,
}

impl Field {
    /// The bytes of the field.
    pub const fn range(&self) -> Range<usize> {
        self.offset..self.offset + self.width
    }
    /// The field's value in a slot or payload.
    pub fn read(&self, bytes: &[u8; 64]) -> i128 {
        let _ = bytes;
        todo!()
    }
    /// Writes `value`, cut to the field's width.
    pub fn write(&self, bytes: &mut [u8; 64], value: i128) {
        let _ = (bytes, value);
        todo!()
    }
}

/// What a byte of a slot belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ByteName {
    /// A field.
    Field(&'static Field),
    /// A reserved range of the slot kind, zero at all times (§4; `NC-GYM-CARD-RULES-INV-013`).
    Reserved(Range<usize>),
}

/// Whether fields and reserved ranges cover each of the 64 bytes exactly once and fields are in offset order.
const fn covers_64(fields: &[Field], reserved: &[Range<usize>]) -> bool {
    let mut seen = 0u64;
    let mut last = 0;
    let mut i = 0;
    while i < fields.len() {
        let mut b = fields[i].offset;
        if b < last {
            return false;
        }
        last = b;
        while b < fields[i].offset + fields[i].width {
            if b >= 64 || seen >> b & 1 == 1 {
                return false;
            }
            seen |= 1 << b;
            b += 1;
        }
        i += 1;
    }
    i = 0;
    while i < reserved.len() {
        let mut b = reserved[i].start;
        while b < reserved[i].end {
            if b >= 64 || seen >> b & 1 == 1 {
                return false;
            }
            seen |= 1 << b;
            b += 1;
        }
        i += 1;
    }
    seen == u64::MAX
}

macro_rules! view {
    (
        $(#[$meta:meta])*
        $view:ident, $fields:ident, $reserved:ident {
            $( $(#[$fmeta:meta])* $get:ident / $set:ident: $t:ident @ $offset:literal, )*
        }
        reserved { $( $lo:literal .. $hi:literal ),* $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug)]
        pub struct $view<S>(pub S);

        impl<S: SlotRead> $view<S> {
            $(
                $(#[$fmeta])*
                #[inline(always)]
                pub fn $get(&self) -> $t {
                    todo!()
                }
            )*
            /// Whether every reserved byte is zero. Reads bytes no operator owns, so not for a `SlotRef` in an operator.
            #[inline]
            pub fn reserved_is_zero(&self) -> bool {
                todo!()
            }
        }

        impl<S: SlotWrite> $view<S> {
            $(
                #[doc = concat!("Writes `", stringify!($get), "`.")]
                #[inline(always)]
                pub fn $set(&mut self, value: $t) {
                    let _ = value;
                    todo!()
                }
            )*
        }

        #[doc = concat!("The fields of [`", stringify!($view), "`] in offset order.")]
        pub const $fields: &[Field] = &[
            $( Field { name: stringify!($get), offset: $offset, width: core::mem::size_of::<$t>(), signed: <$t>::MIN != 0 }, )*
        ];
        #[doc = concat!("The reserved ranges of [`", stringify!($view), "`]: every byte that is no field.")]
        pub const $reserved: &[Range<usize>] = &[ $( $lo..$hi ),* ];
        const _: () = assert!(covers_64($fields, $reserved));
    };
}

view! {
    /// WORLD, slot 0 (§4.2; WIRE-102). All fields are settlement's.
    WorldSlot, WORLD_FIELDS, WORLD_RESERVED {
        /// `RUN_TAG`, from the first accepted TICK on.
        run_tag / set_run_tag: u64 @ 0,
        /// Timestamp of the last effective TICK; 0 before the first.
        last_settle_ns / set_last_settle_ns: u64 @ 8,
        /// Effective TICKs so far, modulo `2^32`.
        windows_settled / set_windows_settled: u32 @ 16,
        /// Days closed so far.
        days_closed / set_days_closed: u32 @ 20,
        /// Accepted TICKs that were not effective, modulo `2^32`.
        ticks_ignored / set_ticks_ignored: u32 @ 24,
        /// Account windows whose provisional holds did not match the approvals.
        recon_breaks / set_recon_breaks: u32 @ 28,
    }
    reserved { 32..64 }
}

view! {
    /// AUTH, an account's real-time side (§4.3; WIRE-103). Intake owns `0..32`.
    AuthSlot, AUTH_FIELDS, AUTH_RESERVED {
        /// 0 not open, 1 open ([`crate::wire::ACCOUNT_IS_OPEN`]).
        status / set_status: u8 @ 0,
        /// Day of the month on which the cycle closes, 1 to 28.
        cycle_day / set_cycle_day: u8 @ 1,
        /// Request number of decision log entry 0.
        window_base / set_window_base: u16 @ 2,
        /// One more than the highest request number offered.
        window_next / set_window_next: u16 @ 4,
        /// Credit limit minus posted balance minus confirmed holds, as the last settlement step left it.
        open_to_buy / set_open_to_buy: i64 @ 8,
        /// Sixteen 4-bit entries; see [`log_entry`] and [`with_log_entry`].
        decision_log / set_decision_log: u64 @ 16,
        /// Cents.
        credit_limit / set_credit_limit: u32 @ 24,
        /// Sum of the amounts approved in this window.
        holds_window / set_holds_window: u32 @ 28,
    }
    reserved { 6..8, 32..64 }
}

view! {
    /// LEDGER, an account's books (§4.4; WIRE-104). All fields are settlement's.
    LedgerSlot, LEDGER_FIELDS, LEDGER_RESERVED {
        /// What the account owes.
        posted_balance / set_posted_balance: i64 @ 0,
        /// Sum of the holds of the account's open approvals.
        confirmed_holds / set_confirmed_holds: i64 @ 8,
        /// Purchases posted since the last cycle close.
        cycle_purchases / set_cycle_purchases: i64 @ 16,
        /// Statements cut so far.
        cycles_closed / set_cycles_closed: u16 @ 24,
        /// Number of postings in `cycle_purchases`.
        cycle_purchase_count / set_cycle_purchase_count: u16 @ 26,
    }
    reserved { 28..64 }
}

view! {
    /// STATEMENT, one statement of one account (§4.5; WIRE-105). Written once, by settlement.
    StatementSlot, STATEMENT_FIELDS, STATEMENT_RESERVED {
        /// New balance of the cycle before; 0 for the first.
        previous_balance / set_previous_balance: i64 @ 0,
        /// Purchases posted in the cycle.
        purchases / set_purchases: i64 @ 8,
        /// Balance at the close.
        new_balance / set_new_balance: i64 @ 16,
        /// Epoch day, the last day of the cycle.
        closing_day / set_closing_day: u32 @ 24,
        /// Epoch day of the step that cut the statement.
        cut_day / set_cut_day: u32 @ 28,
        /// Epoch day on which payment is due.
        due_day / set_due_day: u32 @ 32,
        /// Postings in `purchases`.
        purchase_count / set_purchase_count: u16 @ 36,
        /// `c`.
        cycle_index / set_cycle_index: u16 @ 38,
        /// 1 once cut ([`crate::wire::STATEMENT_IS_CUT`]).
        status / set_status: u8 @ 40,
    }
    reserved { 41..64 }
}

view! {
    /// APPROVAL, one authorization request (§4.6; WIRE-106). Intake owns `0..32`, settlement `48..64`.
    ApprovalSlot, APPROVAL_FIELDS, APPROVAL_RESERVED {
        /// Bits of [`crate::wire::legs`].
        legs / set_legs: u8 @ 0,
        /// From `AUTH_RECORD`.
        mcc / set_mcc: u16 @ 2,
        /// From `AUTH_RECORD`, cents.
        request_amount / set_request_amount: u32 @ 4,
        /// Stored second of `AUTH_RECORD`.
        request_s / set_request_s: u32 @ 8,
        /// From `AUTH_RECORD`.
        merchant / set_merchant: u32 @ 12,
        /// From `CLEARING`, cents.
        clearing_amount / set_clearing_amount: u32 @ 16,
        /// Stored second of `CLEARING`.
        clearing_s / set_clearing_s: u32 @ 20,
        /// A value of [`crate::wire::state`].
        state / set_state: u8 @ 48,
        /// A value of [`crate::wire::response`]; 0 until the request's window closes.
        response / set_response: u8 @ 49,
        /// Bits of [`crate::wire::flags`].
        flags / set_flags: u8 @ 50,
        /// Cents held; not zero only while `OPEN`.
        hold / set_hold: u32 @ 52,
        /// Cents posted to the ledger; 0 means not posted.
        posted / set_posted: u32 @ 56,
        /// Stored second of the step that last changed `state` or `posted`.
        settled_s / set_settled_s: u32 @ 60,
    }
    reserved { 1..2, 24..48, 51..52 }
}

view! {
    /// The payload of `ACCOUNT_OPEN` (§3.2; WIRE-039, WIRE-076), over `WireRecord::payload`.
    AccountOpenPayload, ACCOUNT_OPEN_FIELDS, ACCOUNT_OPEN_RESERVED {
        /// The cycle day, 1 to 28.
        cycle_day / set_cycle_day: u8 @ 0,
    }
    reserved { 1..64 }
}

view! {
    /// The payload of `AUTH_DECIDE`, `AUTH_RECORD` and `CLEARING` (§3.2; WIRE-040, WIRE-082), over `WireRecord::payload`.
    LegPayload, LEG_FIELDS, LEG_RESERVED {
        /// `auth(a)` of the account.
        account_slot / set_account_slot: u32 @ 0,
        /// `approval(a, n)` of the request.
        approval_slot / set_approval_slot: u32 @ 4,
        /// Merchant number; carried, not interpreted.
        merchant / set_merchant: u32 @ 8,
        /// Merchant category code; carried, not interpreted.
        mcc / set_mcc: u16 @ 12,
        /// Issuer the message is routed to; read only on `AUTH_DECIDE`.
        issuer / set_issuer: u16 @ 14,
    }
    reserved { 16..64 }
}

/// The fields of a slot kind, in offset order.
pub const fn fields(kind: SlotKind) -> &'static [Field] {
    match kind {
        SlotKind::World => WORLD_FIELDS,
        SlotKind::Auth => AUTH_FIELDS,
        SlotKind::Ledger => LEDGER_FIELDS,
        SlotKind::Statement => STATEMENT_FIELDS,
        SlotKind::Approval => APPROVAL_FIELDS,
    }
}

/// The reserved ranges of a slot kind (§4; `NC-GYM-CARD-RULES-INV-013`).
pub const fn reserved(kind: SlotKind) -> &'static [Range<usize>] {
    match kind {
        SlotKind::World => WORLD_RESERVED,
        SlotKind::Auth => AUTH_RESERVED,
        SlotKind::Ledger => LEDGER_RESERVED,
        SlotKind::Statement => STATEMENT_RESERVED,
        SlotKind::Approval => APPROVAL_RESERVED,
    }
}

/// The field of a slot kind by the rules' name, `None` when the kind has no such field.
pub fn field(kind: SlotKind, name: &str) -> Option<&'static Field> {
    let _ = (kind, name);
    todo!()
}

/// What byte `offset` of a slot of this kind belongs to (`proof-design.md` §9.2), `None` from 64 on. With
/// `RunConstants::locate` it names a field from a slot id and a byte offset.
pub fn byte_name(kind: SlotKind, offset: usize) -> Option<ByteName> {
    let _ = (kind, offset);
    todo!()
}

/// Entry `i` of a decision log (§4.3; WIRE-107): 0 or a response code. An `i` of 16 or more reads 0.
#[inline]
pub fn log_entry(log: u64, i: u32) -> u8 {
    let _ = (log, i);
    todo!()
}

/// The decision log with entry `i` set to the low 4 bits of `code` (§4.3; WIRE-107). An `i` of 16 or more changes nothing.
#[inline]
pub fn with_log_entry(log: u64, i: u32, code: u8) -> u64 {
    let _ = (log, i, code);
    todo!()
}
