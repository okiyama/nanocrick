// lane: wire
//! The field tables of the five slot kinds (`rules-design.md` §4) and of the three data-record payloads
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

use crate::wire::consts::LOG_ENTRIES;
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
    /// The 48-bit integer in the six bytes from `offset`, below `2^48`. Touches no other byte.
    fn load_u48(&self, offset: usize) -> u64;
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
    /// Writes the low 48 bits of `value` into the six bytes from `offset`. Touches no other byte.
    fn store_u48(&mut self, offset: usize, value: u64);
    /// Writes the `u64` at `offset`.
    fn store_u64(&mut self, offset: usize, value: u64);
}

/// The accessors for a type that borrows 64 bytes. With a constant offset the bounds check folds away.
macro_rules! impl_read_bytes {
    ($t:ty) => {
        impl SlotRead for $t {
            #[inline(always)]
            fn load_u8(&self, offset: usize) -> u8 {
                self[offset]
            }
            #[inline(always)]
            fn load_u16(&self, offset: usize) -> u16 {
                u16::from_le_bytes(take(self, offset))
            }
            #[inline(always)]
            fn load_u32(&self, offset: usize) -> u32 {
                u32::from_le_bytes(take(self, offset))
            }
            #[inline(always)]
            fn load_u48(&self, offset: usize) -> u64 {
                let low: [u8; 6] = take(self, offset);
                let mut wide = [0u8; 8];
                wide[..6].copy_from_slice(&low);
                u64::from_le_bytes(wide)
            }
            #[inline(always)]
            fn load_u64(&self, offset: usize) -> u64 {
                u64::from_le_bytes(take(self, offset))
            }
        }
    };
}
impl_read_bytes!(&[u8; 64]);
impl_read_bytes!(&mut [u8; 64]);

#[inline(always)]
fn take<const W: usize>(bytes: &[u8; 64], offset: usize) -> [u8; W] {
    let mut out = [0u8; W];
    out.copy_from_slice(&bytes[offset..offset + W]);
    out
}

impl SlotWrite for &mut [u8; 64] {
    #[inline(always)]
    fn store_u8(&mut self, offset: usize, value: u8) {
        self[offset] = value;
    }
    #[inline(always)]
    fn store_u16(&mut self, offset: usize, value: u16) {
        self[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    #[inline(always)]
    fn store_u32(&mut self, offset: usize, value: u32) {
        self[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    #[inline(always)]
    fn store_u48(&mut self, offset: usize, value: u64) {
        self[offset..offset + 6].copy_from_slice(&value.to_le_bytes()[..6]);
    }
    #[inline(always)]
    fn store_u64(&mut self, offset: usize, value: u64) {
        self[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }
}

impl SlotRead for SlotRef<'_> {
    #[inline(always)]
    fn load_u8(&self, offset: usize) -> u8 {
        self.get_u8(offset)
    }
    #[inline(always)]
    fn load_u16(&self, offset: usize) -> u16 {
        self.get_u16(offset)
    }
    #[inline(always)]
    fn load_u32(&self, offset: usize) -> u32 {
        self.get_u32(offset)
    }
    #[inline(always)]
    fn load_u48(&self, offset: usize) -> u64 {
        u64::from(self.get_u32(offset)) | u64::from(self.get_u16(offset + 4)) << 32
    }
    #[inline(always)]
    fn load_u64(&self, offset: usize) -> u64 {
        self.get_u64(offset)
    }
}

impl SlotWrite for SlotRef<'_> {
    #[inline(always)]
    fn store_u8(&mut self, offset: usize, value: u8) {
        self.set_u8(offset, value)
    }
    #[inline(always)]
    fn store_u16(&mut self, offset: usize, value: u16) {
        self.set_u16(offset, value)
    }
    #[inline(always)]
    fn store_u32(&mut self, offset: usize, value: u32) {
        self.set_u32(offset, value)
    }
    #[inline(always)]
    fn store_u48(&mut self, offset: usize, value: u64) {
        self.set_u32(offset, value as u32);
        self.set_u16(offset + 4, (value >> 32) as u16);
    }
    #[inline(always)]
    fn store_u64(&mut self, offset: usize, value: u64) {
        self.set_u64(offset, value)
    }
}

/// The types a field can have, each with its load and store.
trait FieldType: Copy {
    fn load<S: SlotRead>(slot: &S, offset: usize) -> Self;
    fn store<S: SlotWrite>(slot: &mut S, offset: usize, value: Self);
}

macro_rules! field_type {
    ($t:ty, $load:ident, $store:ident, $raw:ty) => {
        impl FieldType for $t {
            #[inline(always)]
            fn load<S: SlotRead>(slot: &S, offset: usize) -> $t {
                slot.$load(offset) as $t
            }
            #[inline(always)]
            fn store<S: SlotWrite>(slot: &mut S, offset: usize, value: $t) {
                slot.$store(offset, value as $raw)
            }
        }
    };
}
field_type!(u8, load_u8, store_u8, u8);
field_type!(u16, load_u16, store_u16, u16);
field_type!(u32, load_u32, store_u32, u32);
field_type!(u64, load_u64, store_u64, u64);
field_type!(i64, load_u64, store_u64, u64);

/// The accessors and the width of a field. The six bytes of a 48-bit integer mean different things at different rules
/// versions, so its accessors take the version and are written out below the view.
macro_rules! field_reader {
    ($(#[$meta:meta])* $get:ident: $t:ident @ $offset:literal) => {
        $(#[$meta])*
        #[inline(always)]
        pub fn $get(&self) -> $t {
            <$t as FieldType>::load(&self.0, $offset)
        }
    };
    ($(#[$meta:meta])* $get:ident: $t:ident u48 @ $offset:literal) => {};
}
macro_rules! field_writer {
    ($get:ident / $set:ident: $t:ident @ $offset:literal) => {
        #[doc = concat!("Writes `", stringify!($get), "`.")]
        #[inline(always)]
        pub fn $set(&mut self, value: $t) {
            <$t as FieldType>::store(&mut self.0, $offset, value)
        }
    };
    ($get:ident / $set:ident: $t:ident u48 @ $offset:literal) => {};
}
macro_rules! field_width {
    ($t:ident) => { core::mem::size_of::<$t>() };
    ($t:ident u48) => { 6 };
}

/// One field of a layout, for code that names fields at run time (the comparison's report, the invariant
/// checker's violations, tests that damage one field).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// The rules' name of the field.
    pub name: &'static str,
    /// Its first byte.
    pub offset: usize,
    /// Its width in bytes: 1, 2, 4, 6 or 8.
    pub width: usize,
    /// Whether it is an `i64`; every other field is unsigned.
    pub signed: bool,
    /// The bits it takes of the little-endian integer in its bytes.
    pub bits: Range<u32>,
}

impl Field {
    /// The bytes of the field.
    pub const fn range(&self) -> Range<usize> {
        self.offset..self.offset + self.width
    }
    /// The field's value in a slot or payload.
    pub fn read(&self, bytes: &[u8; 64]) -> i128 {
        let raw = bytes[self.range()].iter().rev().fold(0u64, |v, &b| v << 8 | u64::from(b));
        if self.signed {
            let unused = 64 - 8 * self.width as u32;
            i128::from((raw << unused) as i64 >> unused)
        } else {
            i128::from(raw)
        }
    }
    /// Writes `value`, cut to the field's width.
    pub fn write(&self, bytes: &mut [u8; 64], value: i128) {
        bytes[self.range()].copy_from_slice(&value.to_le_bytes()[..self.width]);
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
            $( $(#[$fmeta:meta])* $get:ident / $set:ident: $t:ident $(as $wide:ident)? @ $offset:literal, )*
        }
        reserved { $( $lo:literal .. $hi:literal ),* $(,)? }
        $( version_1 $fields_1:ident, $reserved_1:ident { first $count:literal fields, reserved $lo_1:literal .. $hi_1:literal } )?
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug)]
        pub struct $view<S>(pub S);

        impl<S: SlotRead> $view<S> {
            $( field_reader! { $(#[$fmeta])* $get: $t $($wide)? @ $offset } )*
        }

        impl<S: SlotWrite> $view<S> {
            $( field_writer! { $get / $set: $t $($wide)? @ $offset } )*
        }

        #[doc = concat!("The fields of [`", stringify!($view), "`] in offset order.")]
        pub const $fields: &[Field] = &[
            $( Field { name: stringify!($get), offset: $offset, width: field_width!($t $($wide)?), signed: <$t>::MIN != 0, bits: 0..8 * field_width!($t $($wide)?) as u32 }, )*
        ];
        #[doc = concat!("The reserved ranges of [`", stringify!($view), "`]: every byte that is no field.")]
        pub const $reserved: &[Range<usize>] = &[ $( $lo..$hi ),* ];
        const _: () = assert!(covers_64($fields, $reserved));
        $(
            #[doc = concat!("The fields of [`", stringify!($view), "`] at rules version 1: the first of [`", stringify!($fields), "`].")]
            pub const $fields_1: &[Field] = $fields.split_at($count).0;
            #[doc = concat!("The reserved ranges of [`", stringify!($view), "`] at rules version 1.")]
            pub const $reserved_1: &[Range<usize>] = &[$lo_1..$hi_1];
            const _: () = assert!(covers_64($fields_1, $reserved_1));
        )?
    };
}

// @spec NC-GYM-CARD-RULES-WIRE-102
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

// @spec NC-GYM-CARD-RULES-WIRE-103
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

// @spec NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-137, NC-GYM-CARD-RULES-WIRE-138
view! {
    /// LEDGER, an account's books (§4.4; WIRE-104). Settlement's, except that intake owns `32..40`.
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
        payments_window / set_payments_window: u64 as u48 @ 32,
        /// Version 2: one more than the highest payment number taken; 0 before the first. Intake's.
        payment_next / set_payment_next: u16 @ 38,
        /// Version 2: payments credited since the last cycle close.
        cycle_payments / set_cycle_payments: i64 @ 48,
        /// Version 2: 1 when the last statement failed its due test ([`crate::wire::ACCOUNT_IS_PAST_DUE`]).
        past_due / set_past_due: u8 @ 56,
    }
    reserved { 28..32, 40..48, 57..64 }
    version_1 LEDGER_FIELDS_1, LEDGER_RESERVED_1 { first 5 fields, reserved 28..64 }
}

// @spec NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-WIRE-137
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
        /// Version 2: bits of [`crate::wire::statement_flags`].
        flags / set_flags: u8 @ 41,
        /// Version 2: the least amount to be credited after the cut and by `due_day`, cents.
        minimum_due / set_minimum_due: u32 @ 44,
        /// Version 2: payments credited in the cycle.
        payments / set_payments: i64 @ 48,
    }
    reserved { 42..44, 56..64 }
    version_1 STATEMENT_FIELDS_1, STATEMENT_RESERVED_1 { first 9 fields, reserved 41..64 }
}

/// First of the six bytes that hold `payments_window` (§4.4; WIRE-138).
const PAYMENTS_AT: usize = 32;

impl<S: SlotRead> LedgerSlot<S> {
    /// Version 3: which of the five numbers below the highest payment number taken are owed.
    pub fn payments_owed(&self) -> u8 {
        todo!()
    }
    /// From version 2 on: sum of the payments taken in this window, below `2^48`. Bytes `32..38`.
    #[inline(always)]
    pub fn payments_window(&self, _rules_version: u32) -> u64 {
        self.0.load_u48(PAYMENTS_AT)
    }
    /// Version 3: the late fee charged since the last cycle close, cents.
    pub fn cycle_late_fee(&self) -> u16 {
        todo!()
    }
}
impl<S: SlotWrite> LedgerSlot<S> {
    /// Writes `payments_owed`.
    pub fn set_payments_owed(&mut self, _value: u8) {
        todo!()
    }
    /// Writes `payments_window`. Leaves `payment_next` in the two bytes above it alone.
    #[inline(always)]
    pub fn set_payments_window(&mut self, value: u64, _rules_version: u32) {
        self.0.store_u48(PAYMENTS_AT, value)
    }
    /// Writes `cycle_late_fee`.
    pub fn set_cycle_late_fee(&mut self, _value: u16) {
        todo!()
    }
}
impl<S: SlotRead> StatementSlot<S> {
    /// Version 3: the late fee charged in the cycle, cents.
    pub fn late_fee(&self) -> u16 {
        todo!()
    }
}
impl<S: SlotWrite> StatementSlot<S> {
    /// Writes `late_fee`.
    pub fn set_late_fee(&mut self, _value: u16) {
        todo!()
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-106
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

// @spec NC-GYM-CARD-RULES-WIRE-039
view! {
    /// The payload of `ACCOUNT_OPEN` (§3.2; WIRE-039, WIRE-076), over `WireRecord::payload`.
    AccountOpenPayload, ACCOUNT_OPEN_FIELDS, ACCOUNT_OPEN_RESERVED {
        /// The cycle day, 1 to 28.
        cycle_day / set_cycle_day: u8 @ 0,
    }
    reserved { 1..64 }
}

// @spec NC-GYM-CARD-RULES-WIRE-040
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

// @spec NC-GYM-CARD-RULES-WIRE-128
view! {
    /// The payload of `PAYMENT`, a kind of rules version 2 (§3.2; WIRE-128, WIRE-133), over `WireRecord::payload`.
    PaymentPayload, PAYMENT_FIELDS, PAYMENT_RESERVED {
        /// `auth(a)` of the account that is paid.
        account_slot / set_account_slot: u32 @ 0,
        /// Tells the account's payments apart, 0 to [`crate::wire::MAX_PAYMENT_NUMBER`].
        payment_number / set_payment_number: u16 @ 4,
    }
    reserved { 6..64 }
}

/// `reserved_is_zero` on the payload views, whose layouts are the same at every rules version. A slot view has none:
/// see [`reserved`].
macro_rules! payload_reserved_is_zero {
    ($($view:ident: $reserved:ident),* $(,)?) => {$(
        impl<S: SlotRead> $view<S> {
            /// Whether every reserved byte of the payload is zero.
            #[inline]
            pub fn reserved_is_zero(&self) -> bool {
                $reserved.iter().all(|r| r.clone().all(|b| self.0.load_u8(b) == 0))
            }
        }
    )*};
}
payload_reserved_is_zero!(AccountOpenPayload: ACCOUNT_OPEN_RESERVED, LegPayload: LEG_RESERVED, PaymentPayload: PAYMENT_RESERVED);

/// The fields of a slot kind at a rules version, in offset order. Any version but 2 has those of version 1.
pub const fn fields(kind: SlotKind, rules_version: u32) -> &'static [Field] {
    match kind {
        SlotKind::World => WORLD_FIELDS,
        SlotKind::Auth => AUTH_FIELDS,
        SlotKind::Ledger if rules_version == 2 => LEDGER_FIELDS,
        SlotKind::Ledger => LEDGER_FIELDS_1,
        SlotKind::Statement if rules_version == 2 => STATEMENT_FIELDS,
        SlotKind::Statement => STATEMENT_FIELDS_1,
        SlotKind::Approval => APPROVAL_FIELDS,
    }
}

/// The reserved ranges of a slot kind at a rules version. Any version but 2 has those of version 1 (§4; `NC-GYM-CARD-RULES-INV-013`).
/// This is what says which bytes of a slot are reserved; the slot views have no `reserved_is_zero()`.
pub const fn reserved(kind: SlotKind, rules_version: u32) -> &'static [Range<usize>] {
    match kind {
        SlotKind::World => WORLD_RESERVED,
        SlotKind::Auth => AUTH_RESERVED,
        SlotKind::Ledger if rules_version == 2 => LEDGER_RESERVED,
        SlotKind::Ledger => LEDGER_RESERVED_1,
        SlotKind::Statement if rules_version == 2 => STATEMENT_RESERVED,
        SlotKind::Statement => STATEMENT_RESERVED_1,
        SlotKind::Approval => APPROVAL_RESERVED,
    }
}

/// The field of a slot kind by the rules' name, `None` when the kind has no such field at this version.
pub fn field(kind: SlotKind, name: &str, rules_version: u32) -> Option<&'static Field> {
    fields(kind, rules_version).iter().find(|f| f.name == name)
}

/// What byte `offset` of a slot of this kind belongs to at a rules version (`proof-design.md` §9.2), `None` from 64 on. With
/// `RunConstants::locate` it names a field from a slot id and a byte offset.
pub fn byte_name(kind: SlotKind, offset: usize, rules_version: u32) -> Option<ByteName> {
    if let Some(f) = fields(kind, rules_version).iter().find(|f| f.range().contains(&offset)) {
        return Some(ByteName::Field(f));
    }
    reserved(kind, rules_version).iter().find(|r| r.contains(&offset)).map(|r| ByteName::Reserved(r.clone()))
}

/// Entry `i` of a decision log (§4.3; WIRE-107): 0 or a response code. An `i` of 16 or more reads 0.
// @spec NC-GYM-CARD-RULES-WIRE-107, NC-GYM-CARD-RULES-WIRE-109
#[inline]
pub fn log_entry(log: u64, i: u32) -> u8 {
    if i < LOG_ENTRIES {
        (log >> (4 * i)) as u8 & 0xF
    } else {
        0
    }
}

/// The decision log with entry `i` set to the low 4 bits of `code` (§4.3; WIRE-107). An `i` of 16 or more changes nothing.
// @spec NC-GYM-CARD-RULES-WIRE-107, NC-GYM-CARD-RULES-WIRE-109
#[inline]
pub fn with_log_entry(log: u64, i: u32, code: u8) -> u64 {
    if i < LOG_ENTRIES {
        log & !(0xF << (4 * i)) | u64::from(code & 0xF) << (4 * i)
    } else {
        log
    }
}
