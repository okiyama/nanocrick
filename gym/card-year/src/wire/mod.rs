// lane: coordinator
//! `wire`: every constant, id, record byte and slot byte of the card year, each written down once
//! (`docs/intent/gym/card-year/rules/rules-design.md` §2 to §4).
//!
//! | File | Holds |
//! |---|---|
//! | [`consts`] | layout, profile and rules version, bounds, codes and bits (§2 to §5, §11) |
//! | [`date`] | days, calendar dates, `dom` (§2.2) |
//! | [`plan`] | [`RunParams`], [`RunConstants`]: derived constants and the id plan (§2.1, §2.2, §2.4) |
//! | [`layout`] | the field tables of the five slot kinds and the three payloads, and their typed views (§3.2, §4) |
//! | [`record`] | building, reading, classifying and sealing records (§3.1, §3.2) |
//!
//! Short ids in this module: `WIRE-025` is `NC-GYM-CARD-RULES-WIRE-025`.

pub mod consts;
pub mod date;
pub mod layout;
pub mod plan;
pub mod record;

pub use consts::*;
pub use date::{civil, day_of, dom, epoch_day, format_date, months_touched, parse_date, Date};
pub use layout::{
    byte_name, field, fields, log_entry, reserved, with_log_entry, AccountOpenPayload, ApprovalSlot, AuthSlot, ByteName, Field, LedgerSlot, LegPayload,
    PaymentPayload, SlotRead, SlotWrite, StatementSlot, WorldSlot,
};
pub use plan::{slot_count_of, LateFees, ParamError, RunConstants, RunParams, SlotId, SlotKind};
pub use record::{Leg, RecordClass, RecordKind};
