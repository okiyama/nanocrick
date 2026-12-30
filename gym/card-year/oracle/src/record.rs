// lane: oracle-intake
//! Reading a record: its fields, its CRC and the verdict of the acceptance checks
//! (`rules-design.md` §3; `mid-year-rule-design.md` §3).

use crate::legs::{Kind, Leg};
use crate::plan::Plan;
use crate::{record_crc, DeadLetter};

const MAX_AMOUNT: i64 = 99_999_999;

/// The largest `payment_number`; its successor still fits `LEDGER.payment_next`.
const MAX_PAYMENT_NUMBER: u16 = 65_534;

/// What the host checks and the application checks say of one record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// A check failed.
    Rejected(DeadLetter),
    /// An accepted TICK, effective or not.
    Tick { timestamp_ns: u64 },
    /// An accepted CHECKPOINT.
    Checkpoint { epoch: u64 },
    /// An accepted END_OF_STREAM.
    EndOfStream,
    /// An accepted data record.
    Leg(Leg),
}

/// CRC-32/ISO-HDLC of `bytes` (`rules-design.md` §3.1).
pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in bytes {
        crc = CRC_TABLE[((crc ^ u32::from(byte)) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

/// The effect of eight reflected division steps on each value of the low byte.
const CRC_TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut value = 0;
    while value < 256 {
        let mut crc = value as u32;
        let mut step = 0;
        while step < 8 {
            crc = if crc & 1 == 1 {
                0xEDB8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
            step += 1;
        }
        table[value] = crc;
        value += 1;
    }
    table
};

/// The little-endian unsigned integer in `width` bytes at `offset`.
fn unsigned(record: &[u8; 128], offset: usize, width: usize) -> u64 {
    record[offset..offset + width]
        .iter()
        .rev()
        .fold(0, |value, &byte| value << 8 | u64::from(byte))
}

/// The fields of the envelope and of a leg's payload.
// @spec NC-GYM-CARD-RULES-WIRE-033, NC-GYM-CARD-RULES-WIRE-040
struct Fields<'a>(&'a [u8; 128]);

impl Fields<'_> {
    fn sequence_id(&self) -> u64 {
        unsigned(self.0, 0, 8)
    }
    fn timestamp_ns(&self) -> u64 {
        unsigned(self.0, 8, 8)
    }
    fn domain_id(&self) -> u32 {
        unsigned(self.0, 16, 4) as u32
    }
    fn category_code(&self) -> u16 {
        unsigned(self.0, 20, 2) as u16
    }
    fn status_flag(&self) -> u8 {
        self.0[22]
    }
    fn layout_id(&self) -> u8 {
        self.0[23]
    }
    fn primary_value(&self) -> i64 {
        unsigned(self.0, 24, 8) as i64
    }
    fn secondary_value(&self) -> u64 {
        unsigned(self.0, 32, 8)
    }
    fn record_crc32(&self) -> u32 {
        unsigned(self.0, 40, 4) as u32
    }
    // @spec NC-GYM-CARD-RULES-WIRE-118
    fn crc_present(&self) -> bool {
        self.0[44] & 0x01 != 0
    }
    /// `record_flags` bits 1 to 7, `dlq_op_index`, `dlq_reason` and `op_scratch` are zero.
    fn reserved_is_zero(&self) -> bool {
        self.0[44] & 0xFE == 0 && all_zero(&self.0[45..64])
    }
    fn payload(&self) -> &[u8] {
        &self.0[64..]
    }
    fn account_slot(&self) -> u32 {
        unsigned(self.0, 64, 4) as u32
    }
    fn approval_slot(&self) -> u32 {
        unsigned(self.0, 68, 4) as u32
    }
    // @spec NC-GYM-CARD-RULES-WIRE-128
    fn payment_number(&self) -> u16 {
        unsigned(self.0, 68, 2) as u16
    }
    fn merchant(&self) -> u32 {
        unsigned(self.0, 72, 4) as u32
    }
    fn mcc(&self) -> u16 {
        unsigned(self.0, 76, 2) as u16
    }
    fn issuer(&self) -> u16 {
        unsigned(self.0, 78, 2) as u16
    }
}

fn all_zero(bytes: &[u8]) -> bool {
    bytes.iter().all(|&byte| byte == 0)
}

/// Applies the host checks in their order, then the application checks.
// @spec NC-GYM-CARD-RULES-WIRE-041, NC-GYM-CARD-RULES-WIRE-042, NC-GYM-CARD-RULES-WIRE-043
// @spec NC-GYM-CARD-RULES-WIRE-044, NC-GYM-CARD-RULES-WIRE-045, NC-GYM-CARD-RULES-WIRE-046
// @spec NC-GYM-CARD-RULES-WIRE-047, NC-GYM-CARD-RULES-WIRE-048, NC-GYM-CARD-RULES-WIRE-049
// @spec NC-GYM-CARD-RULES-WIRE-050, NC-GYM-CARD-RULES-WIRE-051, NC-GYM-CARD-RULES-WIRE-052
// @spec NC-GYM-CARD-RULES-WIRE-053, NC-GYM-CARD-RULES-WIRE-054, NC-GYM-CARD-RULES-WIRE-055
// @spec NC-GYM-CARD-RULES-WIRE-089, NC-GYM-CARD-RULES-WIRE-090
pub(crate) fn judge(record: &[u8; 128], plan: &Plan, last_checkpoint: u64) -> Verdict {
    let host = |reason| {
        Verdict::Rejected(DeadLetter {
            reason,
            op_index: 0xFF,
        })
    };
    let fields = Fields(record);

    if fields.crc_present() && fields.record_crc32() != record_crc(record) {
        return host(4);
    }
    let status = fields.status_flag();
    match status {
        0x01 | 0xFC | 0xFE | 0xFF => {}
        0x02 => return host(3),
        0xEE => return host(1),
        _ => return host(2),
    }
    if !fields.reserved_is_zero() {
        return host(5);
    }

    if status != 0x01 {
        let unused_is_zero = fields.layout_id() == 0
            && fields.domain_id() == 0
            && fields.category_code() == 0
            && fields.primary_value() == 0
            && fields.secondary_value() == 0
            && all_zero(fields.payload());
        if !unused_is_zero {
            return host(10);
        }
        return match status {
            0xFC => Verdict::Tick {
                timestamp_ns: fields.timestamp_ns(),
            },
            0xFE => Verdict::EndOfStream,
            _ if fields.sequence_id() <= last_checkpoint => host(9),
            _ => Verdict::Checkpoint {
                epoch: fields.sequence_id(),
            },
        };
    }

    match fields.layout_id() {
        0xA0 => {}
        1..=5 => return host(7),
        _ => return host(6),
    }
    if u64::from(fields.domain_id()) >= plan.slot_count {
        return host(8);
    }
    match well_addressed(&fields, plan) {
        Some(leg) => Verdict::Leg(leg),
        None => Verdict::Rejected(DeadLetter {
            reason: 11,
            op_index: 0,
        }),
    }
}

/// The leg in a data record that passed the host checks, or nothing when an application check fails.
// @spec NC-GYM-CARD-RULES-WIRE-035, NC-GYM-CARD-RULES-WIRE-036, NC-GYM-CARD-RULES-WIRE-037
// @spec NC-GYM-CARD-RULES-WIRE-038, NC-GYM-CARD-RULES-WIRE-039, NC-GYM-CARD-RULES-WIRE-068
// @spec NC-GYM-CARD-RULES-WIRE-069, NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-RULES-WIRE-071
// @spec NC-GYM-CARD-RULES-WIRE-072, NC-GYM-CARD-RULES-WIRE-073, NC-GYM-CARD-RULES-WIRE-074
// @spec NC-GYM-CARD-RULES-WIRE-075, NC-GYM-CARD-RULES-WIRE-076, NC-GYM-CARD-RULES-WIRE-077
// @spec NC-GYM-CARD-RULES-WIRE-078, NC-GYM-CARD-RULES-WIRE-079, NC-GYM-CARD-RULES-WIRE-080
// @spec NC-GYM-CARD-RULES-WIRE-081, NC-GYM-CARD-RULES-WIRE-082, NC-GYM-CARD-RULES-WIRE-083
// @spec NC-GYM-CARD-RULES-WIRE-084, NC-GYM-CARD-RULES-WIRE-085, NC-GYM-CARD-RULES-WIRE-020
// @spec NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-129, NC-GYM-CARD-RULES-WIRE-130
// @spec NC-GYM-CARD-RULES-WIRE-131, NC-GYM-CARD-RULES-WIRE-132, NC-GYM-CARD-RULES-WIRE-133
// @spec NC-GYM-CARD-RULES-WIRE-134
// @spec NC-GYM-CARD-RULES-LIMIT-005, NC-GYM-CARD-RULES-LIMIT-006, NC-GYM-CARD-RULES-LIMIT-007
// @spec NC-GYM-CARD-RULES-LIMIT-008, NC-GYM-CARD-RULES-LIMIT-009, NC-GYM-CARD-RULES-LIMIT-010
fn well_addressed(fields: &Fields, plan: &Plan) -> Option<Leg> {
    let timestamp_ns = fields.timestamp_ns();
    let amount = fields.primary_value();
    let common = fields.crc_present()
        && (plan.open_ns..plan.end_ns).contains(&timestamp_ns)
        && (1..=MAX_AMOUNT).contains(&amount)
        && fields.secondary_value() == 0;
    if !common {
        return None;
    }
    let slot = fields.domain_id();
    let amount = amount as u32; // at most MAX_AMOUNT
    let second = plan.stored_second(timestamp_ns);

    let category = fields.category_code();
    if category == 1 {
        plan.account_of_auth(slot)?;
        let cycle_day = fields.payload()[0];
        let good = (1..=28).contains(&cycle_day) && all_zero(&fields.payload()[1..]);
        return good.then_some(Leg {
            slot,
            amount,
            kind: Kind::Open { cycle_day },
        });
    }

    if category == 6 {
        // Below version 5 this is an unknown kind. The number of requests is at least 1 like every
        // amount, and at most what the field of the slot holds.
        plan.account_of_auth(slot).filter(|_| plan.request_limits)?;
        let requests = u16::try_from(amount).ok()?;
        return all_zero(fields.payload()).then_some(Leg {
            slot,
            amount,
            kind: Kind::LimitSet { requests },
        });
    }

    if category == 5 {
        // At version 1 this is an unknown kind.
        let paid = plan.account_of_ledger(slot).filter(|_| plan.payments)?;
        let number = fields.payment_number();
        let good = plan.account_of_auth(fields.account_slot()) == Some(paid)
            && number <= MAX_PAYMENT_NUMBER
            && all_zero(&fields.payload()[6..]);
        return good.then_some(Leg {
            slot,
            amount,
            kind: Kind::Payment { number },
        });
    }

    let account = plan.account_of_auth(fields.account_slot())?;
    let (owner, request) = plan.request_of_approval(fields.approval_slot())?;
    if owner != account || !all_zero(&fields.payload()[16..]) {
        return None;
    }
    let (addressed, kind) = match category {
        2 => (
            fields.account_slot(),
            Kind::Decide {
                account,
                request,
                issuer: fields.issuer(),
            },
        ),
        3 => {
            let (merchant, mcc) = (fields.merchant(), fields.mcc());
            (
                fields.approval_slot(),
                Kind::Record {
                    second,
                    merchant,
                    mcc,
                },
            )
        }
        4 => (fields.approval_slot(), Kind::Clearing { second }),
        _ => return None,
    };
    (slot == addressed).then_some(Leg { slot, amount, kind })
}
