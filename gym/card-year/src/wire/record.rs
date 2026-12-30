// lane: wire
//! Building, reading and sealing records (`rules-design.md` §3.1, §3.2, §3.6). A record is the engine's
//! [`WireRecord`]: envelope fields are read and patched as its struct fields, payload fields through
//! [`LegPayload`](crate::wire::LegPayload) and [`AccountOpenPayload`](crate::wire::AccountOpenPayload)
//! over `&record.payload` or `&mut record.payload`. After a patch, [`reseal`] makes the CRC valid again.

use crate::wire::consts::LAYOUT_ID;
use crate::wire::layout::{AccountOpenPayload, LegPayload, PaymentPayload};
use crate::wire::plan::SlotKind;
use nanocrick::WireRecord;
use nc_abi::bytemuck::{self, Zeroable};
use nc_abi::{record_crc32, status, NC_RECFLAG_CRC_PRESENT};

/// The kinds of data record; the discriminant is the `category_code` (§3.2, HR-19; WIRE-035 to WIRE-038, LIMIT-004).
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
    /// Money a cardholder pays; a kind of rules version 2 and higher.
    Payment = 5,
    /// Sets an account's request limit; a kind of rules version 5.
    LimitSet = 6,
}

impl RecordKind {
    /// The kinds of a rules version in code order: six for 5, the first five for 2, 3 and 4, the first four for any other number.
    pub const fn all(rules_version: u32) -> &'static [RecordKind] {
        const ALL: &[RecordKind] = &[
            RecordKind::AccountOpen,
            RecordKind::AuthDecide,
            RecordKind::AuthRecord,
            RecordKind::Clearing,
            RecordKind::Payment,
            RecordKind::LimitSet,
        ];
        let known = match rules_version {
            2..=4 => 5,
            5 => 6,
            _ => 4,
        };
        ALL.split_at(known).0
    }

    /// The kind of a `category_code`, `None` for a code that names no kind at this version (WIRE-070, WIRE-129, LIMIT-006).
    // @spec NC-GYM-CARD-RULES-WIRE-035, NC-GYM-CARD-RULES-WIRE-036, NC-GYM-CARD-RULES-WIRE-037, NC-GYM-CARD-RULES-WIRE-038, NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-LIMIT-004
    #[inline]
    pub fn from_code(category_code: u16, rules_version: u32) -> Option<RecordKind> {
        match category_code {
            1 => Some(RecordKind::AccountOpen),
            2 => Some(RecordKind::AuthDecide),
            3 => Some(RecordKind::AuthRecord),
            4 => Some(RecordKind::Clearing),
            5 if matches!(rules_version, 2..=5) => Some(RecordKind::Payment),
            6 if rules_version == 5 => Some(RecordKind::LimitSet),
            _ => None,
        }
    }
    /// The `category_code`.
    #[inline]
    pub const fn code(self) -> u16 {
        self as u16
    }
    /// The slot kind a record of this kind is addressed to (§3.2; WIRE-071, WIRE-072, LIMIT-007).
    #[inline]
    pub const fn addressed_to(self) -> SlotKind {
        match self {
            RecordKind::AccountOpen | RecordKind::AuthDecide | RecordKind::LimitSet => SlotKind::Auth,
            RecordKind::AuthRecord | RecordKind::Clearing => SlotKind::Approval,
            RecordKind::Payment => SlotKind::Ledger,
        }
    }
    /// The kind as the rules write it, for example `AUTH_DECIDE`.
    pub const fn name(self) -> &'static str {
        match self {
            RecordKind::AccountOpen => "ACCOUNT_OPEN",
            RecordKind::AuthDecide => "AUTH_DECIDE",
            RecordKind::AuthRecord => "AUTH_RECORD",
            RecordKind::Clearing => "CLEARING",
            RecordKind::Payment => "PAYMENT",
            RecordKind::LimitSet => "LIMIT_SET",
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
    /// Any other status, with a `category_code` that names a kind at the rules version asked for.
    Data(RecordKind),
    /// Any other status and any other `category_code`.
    Other,
}

/// The class of a record at a rules version.
// @spec NC-GYM-CARD-WORLD-191, NC-GYM-CARD-WORLD-223
#[inline]
pub fn classify(record: &WireRecord, rules_version: u32) -> RecordClass {
    match record.status_flag {
        status::TICK => RecordClass::Tick,
        status::CHECKPOINT => RecordClass::Checkpoint,
        status::END_OF_STREAM => RecordClass::EndOfStream,
        _ => RecordKind::from_code(record.category_code, rules_version).map_or(RecordClass::Other, RecordClass::Data),
    }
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
    // @spec NC-GYM-CARD-RULES-WIRE-020, NC-GYM-CARD-RULES-WIRE-040
    #[inline]
    pub fn read(record: &WireRecord) -> Leg {
        let payload = LegPayload(&record.payload);
        Leg {
            sequence_id: record.sequence_id,
            timestamp_ns: record.timestamp_ns,
            amount: record.primary_value,
            account_slot: payload.account_slot(),
            approval_slot: payload.approval_slot(),
            merchant: payload.merchant(),
            mcc: payload.mcc(),
            issuer: payload.issuer(),
        }
    }
    /// The sealed `AUTH_DECIDE` record, addressed to `account_slot` (§3.2, §3.6; WIRE-036, WIRE-098, WIRE-099).
    // @spec NC-GYM-CARD-RULES-WIRE-036, NC-GYM-CARD-RULES-WIRE-040, NC-GYM-CARD-RULES-WIRE-098
    pub fn auth_decide(&self) -> WireRecord {
        self.build(RecordKind::AuthDecide, self.account_slot)
    }
    /// The sealed `AUTH_RECORD` record, addressed to `approval_slot` (§3.2; WIRE-037).
    // @spec NC-GYM-CARD-RULES-WIRE-037, NC-GYM-CARD-RULES-WIRE-040
    pub fn auth_record(&self) -> WireRecord {
        self.build(RecordKind::AuthRecord, self.approval_slot)
    }
    /// The sealed `CLEARING` record, addressed to `approval_slot` (§3.2; WIRE-038).
    // @spec NC-GYM-CARD-RULES-WIRE-038, NC-GYM-CARD-RULES-WIRE-040
    pub fn clearing(&self) -> WireRecord {
        self.build(RecordKind::Clearing, self.approval_slot)
    }
    /// The sealed record of a kind, addressed to `domain_id`.
    fn build(&self, kind: RecordKind, domain_id: u32) -> WireRecord {
        let mut r = data(kind, self.sequence_id, self.timestamp_ns, domain_id, self.amount);
        let mut payload = LegPayload(&mut r.payload);
        payload.set_account_slot(self.account_slot);
        payload.set_approval_slot(self.approval_slot);
        payload.set_merchant(self.merchant);
        payload.set_mcc(self.mcc);
        payload.set_issuer(self.issuer);
        seal(&mut r);
        r
    }
}

/// A data record without payload and seal: the column "Data record" of §3.1.
fn data(kind: RecordKind, sequence_id: u64, timestamp_ns: u64, domain_id: u32, primary_value: i64) -> WireRecord {
    WireRecord {
        sequence_id,
        timestamp_ns,
        domain_id,
        category_code: kind.code(),
        status_flag: status::NORMAL,
        layout_id: LAYOUT_ID,
        primary_value,
        ..WireRecord::zeroed()
    }
}

/// A sealed control record: the column "Control record" of §3.1.
fn control(status_flag: u8, sequence_id: u64, timestamp_ns: u64) -> WireRecord {
    let mut r = WireRecord { sequence_id, timestamp_ns, status_flag, ..WireRecord::zeroed() };
    seal(&mut r);
    r
}

/// The sealed `ACCOUNT_OPEN` record for the AUTH slot `account_slot` (§3.2; WIRE-035, WIRE-039).
// @spec NC-GYM-CARD-RULES-WIRE-035, NC-GYM-CARD-RULES-WIRE-039
pub fn account_open(sequence_id: u64, timestamp_ns: u64, account_slot: u32, credit_limit: i64, cycle_day: u8) -> WireRecord {
    let mut r = data(RecordKind::AccountOpen, sequence_id, timestamp_ns, account_slot, credit_limit);
    AccountOpenPayload(&mut r.payload).set_cycle_day(cycle_day);
    seal(&mut r);
    r
}

/// The sealed `PAYMENT` record, addressed to `ledger_slot` (§3.2; WIRE-127, WIRE-128). `account_slot` is `auth(a)`
/// of the account that is paid, `amount` in cents. Every value is encoded as given, a refused one too.
// @spec NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-128, NC-GYM-CARD-RULES-WIRE-135
pub fn payment(sequence_id: u64, timestamp_ns: u64, ledger_slot: u32, account_slot: u32, payment_number: u16, amount: i64) -> WireRecord {
    let mut r = data(RecordKind::Payment, sequence_id, timestamp_ns, ledger_slot, amount);
    let mut payload = PaymentPayload(&mut r.payload);
    payload.set_account_slot(account_slot);
    payload.set_payment_number(payment_number);
    seal(&mut r);
    r
}

/// The sealed `LIMIT_SET` record: `limit` requests per cycle for the account of the AUTH slot `account_slot`
/// (`mid-year-rule-design.md` §3; LIMIT-004, LIMIT-005). Every value is encoded as given, a refused one too.
// @spec NC-GYM-CARD-RULES-LIMIT-004, NC-GYM-CARD-RULES-LIMIT-005, NC-GYM-CARD-RULES-LIMIT-011
pub fn limit_set(sequence_id: u64, timestamp_ns: u64, account_slot: u32, limit: i64) -> WireRecord {
    let mut r = data(RecordKind::LimitSet, sequence_id, timestamp_ns, account_slot, limit);
    seal(&mut r);
    r
}

/// The sealed TICK record number `tick` (§3.1).
pub fn tick(tick: u64, timestamp_ns: u64) -> WireRecord {
    control(status::TICK, tick, timestamp_ns)
}

/// The sealed CHECKPOINT record of epoch `epoch` (§3.1).
pub fn checkpoint(epoch: u64, timestamp_ns: u64) -> WireRecord {
    control(status::CHECKPOINT, epoch, timestamp_ns)
}

/// The sealed END_OF_STREAM record, `sequence_id` 0 (§3.1).
pub fn end_of_stream(timestamp_ns: u64) -> WireRecord {
    control(status::END_OF_STREAM, 0, timestamp_ns)
}

/// Sets `record_flags` to `CRC_PRESENT` alone and the CRC to match (§3.1; WIRE-034).
// @spec NC-GYM-CARD-RULES-WIRE-034, NC-GYM-CARD-RULES-WIRE-118
pub fn seal(record: &mut WireRecord) {
    record.record_flags = NC_RECFLAG_CRC_PRESENT;
    reseal(record);
}

/// Makes `record_crc32` match and leaves every other byte, `record_flags` included, as it is (WIRE-034;
/// `NC-GYM-CARD-WORLD-143`).
// @spec NC-GYM-CARD-RULES-WIRE-034, NC-GYM-CARD-RULES-WIRE-099
pub fn reseal(record: &mut WireRecord) {
    record.record_crc32 = record_crc32(record);
}

/// Whether `CRC_PRESENT` is set and the CRC matches (`world-design.md` §7, W2). Unlike the host's check it
/// does not pass a record without the flag.
// @spec NC-GYM-CARD-RULES-WIRE-034, NC-GYM-CARD-RULES-WIRE-118
pub fn is_sealed(record: &WireRecord) -> bool {
    record.record_flags & NC_RECFLAG_CRC_PRESENT != 0 && record.record_crc32 == record_crc32(record)
}

/// The 128 bytes of a record as they stand in a file (§3.1; WIRE-033).
// @spec NC-GYM-CARD-RULES-WIRE-033
#[inline]
pub fn to_bytes(record: &WireRecord) -> &[u8; 128] {
    bytemuck::cast_ref(record)
}

/// The record in 128 file bytes; every bit pattern is one (§3.1; WIRE-033).
// @spec NC-GYM-CARD-RULES-WIRE-033
#[inline]
pub fn from_bytes(bytes: &[u8; 128]) -> WireRecord {
    bytemuck::pod_read_unaligned(bytes)
}

/// One line of text for reports: kind, ids, amount and time of any record, damaged ones included
/// (`proof-design.md` §9.2). A code without a kind at the rules version is an `UNKNOWN` one.
pub fn describe(record: &WireRecord, rules_version: u32) -> String {
    let (seq, ts) = (record.sequence_id, record.timestamp_ns);
    let seal = if is_sealed(record) { "" } else { ", not sealed" };
    match classify(record, rules_version) {
        RecordClass::Tick => format!("TICK {seq} at {ts} ns{seal}"),
        RecordClass::Checkpoint => format!("CHECKPOINT {seq} at {ts} ns{seal}"),
        RecordClass::EndOfStream => format!("END_OF_STREAM {seq} at {ts} ns{seal}"),
        RecordClass::Data(kind @ RecordKind::AccountOpen) => format!(
            "{} {} cents, slot {}, cycle day {}, message {seq} at {ts} ns, status {:#04x}{seal}",
            kind.name(),
            record.primary_value,
            record.domain_id,
            AccountOpenPayload(&record.payload).cycle_day(),
            record.status_flag,
        ),
        RecordClass::Data(kind @ RecordKind::Payment) => {
            let payload = PaymentPayload(&record.payload);
            format!(
                "{} {} cents, slot {}, account slot {}, payment number {}, message {seq} at {ts} ns, status {:#04x}{seal}",
                kind.name(),
                record.primary_value,
                record.domain_id,
                payload.account_slot(),
                payload.payment_number(),
                record.status_flag,
            )
        }
        RecordClass::Data(kind @ RecordKind::LimitSet) => format!(
            "{} {} requests, slot {}, message {seq} at {ts} ns, status {:#04x}{seal}",
            kind.name(),
            record.primary_value,
            record.domain_id,
            record.status_flag,
        ),
        RecordClass::Data(kind) => {
            let leg = Leg::read(record);
            format!(
                "{} {} cents, slot {}, account slot {}, approval slot {}, merchant {}, category {}, issuer {}, message {seq} at {ts} ns, status {:#04x}{seal}",
                kind.name(),
                leg.amount,
                record.domain_id,
                leg.account_slot,
                leg.approval_slot,
                leg.merchant,
                leg.mcc,
                leg.issuer,
                record.status_flag,
            )
        }
        RecordClass::Other => format!(
            "UNKNOWN code {}, slot {}, message {seq} at {ts} ns, status {:#04x}{seal}",
            record.category_code, record.domain_id, record.status_flag,
        ),
    }
}
