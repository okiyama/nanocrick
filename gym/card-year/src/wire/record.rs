// lane: wire
//! Building, reading and sealing records (`rules-design.md` §3.1, §3.2, §3.6). A record is the engine's
//! [`WireRecord`]: envelope fields are read and patched as its struct fields, payload fields through
//! [`LegPayload`](crate::wire::LegPayload) and [`AccountOpenPayload`](crate::wire::AccountOpenPayload)
//! over `&record.payload` or `&mut record.payload`. After a patch, [`reseal`] makes the CRC valid again.

use crate::wire::plan::SlotKind;
use nanocrick::WireRecord;

/// The kinds of data record; the discriminant is the `category_code` (§3.2, HR-19; WIRE-035 to WIRE-038).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u16)]
pub enum RecordKind {
    /// Opens an account.
    AccountOpen = 1,
    /// The account's part of an authorization request.
    AuthDecide = 2,
    /// The approval's part of the same request.
    AuthRecord = 3,
    /// The one final presentment.
    Clearing = 4,
}

impl RecordKind {
    /// The kinds in code order.
    pub const ALL: [RecordKind; 4] = [RecordKind::AccountOpen, RecordKind::AuthDecide, RecordKind::AuthRecord, RecordKind::Clearing];

    /// The kind of a `category_code`, `None` for a code the rules do not define (WIRE-070).
    #[inline]
    pub fn from_code(category_code: u16) -> Option<RecordKind> {
        let _ = category_code;
        todo!()
    }
    /// The `category_code`.
    #[inline]
    pub const fn code(self) -> u16 {
        self as u16
    }
    /// The slot kind a record of this kind is addressed to (§3.2; WIRE-071, WIRE-072).
    #[inline]
    pub const fn addressed_to(self) -> SlotKind {
        match self {
            RecordKind::AccountOpen | RecordKind::AuthDecide => SlotKind::Auth,
            RecordKind::AuthRecord | RecordKind::Clearing => SlotKind::Approval,
        }
    }
    /// The kind as the rules write it, for example `AUTH_DECIDE`.
    pub const fn name(self) -> &'static str {
        match self {
            RecordKind::AccountOpen => "ACCOUNT_OPEN",
            RecordKind::AuthDecide => "AUTH_DECIDE",
            RecordKind::AuthRecord => "AUTH_RECORD",
            RecordKind::Clearing => "CLEARING",
        }
    }
}

/// What a record looks like, judged as `world-design.md` §7.1 does: by `status_flag` for the three control
/// records, otherwise by `category_code`. It consults no CRC and is not an acceptance check
/// (`NC-GYM-CARD-WORLD-191`, `NC-GYM-CARD-WORLD-223`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordClass {
    /// `status_flag = 0xFC`.
    Tick,
    /// `status_flag = 0xFF`.
    Checkpoint,
    /// `status_flag = 0xFE`.
    EndOfStream,
    /// Any other status, with a `category_code` the rules define.
    Data(RecordKind),
    /// Any other status and any other `category_code`.
    Other,
}

/// The class of a record.
#[inline]
pub fn classify(record: &WireRecord) -> RecordClass {
    let _ = record;
    todo!()
}

/// The fields the three payment legs share (§3.2; WIRE-040): what a builder needs and a reader gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leg {
    /// The message number.
    pub sequence_id: u64,
    /// The event time.
    pub timestamp_ns: u64,
    /// `primary_value`, cents.
    pub amount: i64,
    /// `auth(a)`.
    pub account_slot: u32,
    /// `approval(a, n)`.
    pub approval_slot: u32,
    /// Merchant number.
    pub merchant: u32,
    /// Merchant category code.
    pub mcc: u16,
    /// Issuer the message is routed to.
    pub issuer: u16,
}

impl Leg {
    /// Reads the fields from a record of any kind and any content; it checks nothing.
    #[inline]
    pub fn read(record: &WireRecord) -> Leg {
        let _ = record;
        todo!()
    }
    /// The sealed `AUTH_DECIDE` record, addressed to `account_slot` (§3.2, §3.6; WIRE-036, WIRE-098, WIRE-099).
    pub fn auth_decide(&self) -> WireRecord {
        todo!()
    }
    /// The sealed `AUTH_RECORD` record, addressed to `approval_slot` (§3.2; WIRE-037).
    pub fn auth_record(&self) -> WireRecord {
        todo!()
    }
    /// The sealed `CLEARING` record, addressed to `approval_slot` (§3.2; WIRE-038).
    pub fn clearing(&self) -> WireRecord {
        todo!()
    }
}

/// The sealed `ACCOUNT_OPEN` record for the AUTH slot `account_slot` (§3.2; WIRE-035, WIRE-039).
pub fn account_open(sequence_id: u64, timestamp_ns: u64, account_slot: u32, credit_limit: i64, cycle_day: u8) -> WireRecord {
    let _ = (sequence_id, timestamp_ns, account_slot, credit_limit, cycle_day);
    todo!()
}

/// The sealed TICK record number `tick` (§3.1).
pub fn tick(tick: u64, timestamp_ns: u64) -> WireRecord {
    let _ = (tick, timestamp_ns);
    todo!()
}

/// The sealed CHECKPOINT record of epoch `epoch` (§3.1).
pub fn checkpoint(epoch: u64, timestamp_ns: u64) -> WireRecord {
    let _ = (epoch, timestamp_ns);
    todo!()
}

/// The sealed END_OF_STREAM record, `sequence_id` 0 (§3.1).
pub fn end_of_stream(timestamp_ns: u64) -> WireRecord {
    let _ = timestamp_ns;
    todo!()
}

/// Sets `record_flags` to `CRC_PRESENT` alone and the CRC to match (§3.1; WIRE-034).
pub fn seal(record: &mut WireRecord) {
    let _ = record;
    todo!()
}

/// Makes `record_crc32` match and leaves every other byte, `record_flags` included, as it is (WIRE-034;
/// `NC-GYM-CARD-WORLD-143`).
pub fn reseal(record: &mut WireRecord) {
    let _ = record;
    todo!()
}

/// Whether `CRC_PRESENT` is set and the CRC matches (`world-design.md` §7, W2). Unlike the host's check it
/// does not pass a record without the flag.
pub fn is_sealed(record: &WireRecord) -> bool {
    let _ = record;
    todo!()
}

/// The 128 bytes of a record as they stand in a file (§3.1; WIRE-033).
#[inline]
pub fn to_bytes(record: &WireRecord) -> &[u8; 128] {
    let _ = record;
    todo!()
}

/// The record in 128 file bytes; every bit pattern is one (§3.1; WIRE-033).
#[inline]
pub fn from_bytes(bytes: &[u8; 128]) -> WireRecord {
    let _ = bytes;
    todo!()
}

/// One line of text for reports: kind, ids, amount and time of any record, damaged ones included
/// (`proof-design.md` §9.2).
pub fn describe(record: &WireRecord) -> String {
    let _ = record;
    todo!()
}
