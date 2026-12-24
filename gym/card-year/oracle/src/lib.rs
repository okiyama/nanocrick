// lane: oracle-intake
//! The card year's independent oracle (`docs/intent/gym/card-year/rules/rules-design.md`): a second
//! implementation of the payment rules, written from the rules leaf alone. It depends on no crate and
//! shares no code with the program it judges. Its interface is `proof-design.md` §9.1; its behaviour is
//! the rules leaf's.
//!
//! Short ids: `PROOF-204` is `NC-GYM-CARD-PROOF-204`.

mod settle;

/// The run parameters (`rules-design.md` §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    /// `A`.
    pub accounts: u32,
    /// `START_DAY`.
    pub start_day: u32,
    /// `DAYS`.
    pub days: u32,
    /// `N`, approvals per account.
    pub approvals: u32,
    /// `I`.
    pub issuers: u32,
    /// `RUN_TAG`.
    pub run_tag: u64,
}

/// Reason and operator index of a dead-lettered record (`rules-design.md` §3.3, §3.4; PROOF-209).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeadLetter {
    /// `dlq_reason`.
    pub reason: u16,
    /// `dlq_op_index`: `0xFF` for a host check, 0 for an application check.
    pub op_index: u8,
}

/// The fate of one record (`proof-design.md` §9.1; PROOF-208 to PROOF-211). `egress` and `dead_letter`
/// never both apply; an accepted TICK or END_OF_STREAM and a dropped leg have nothing set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The record is written to egress.
    pub egress: bool,
    /// The record is dead-lettered.
    pub dead_letter: Option<DeadLetter>,
    /// An accepted CHECKPOINT: a barrier.
    pub checkpoint: bool,
}

/// The rules applied to one stream, record by record. How it stores its state is its own affair.
pub struct Model {
    _private: (),
}

impl Model {
    /// The state before the first record. Refuses parameters that `rules-design.md` §2 does not accept,
    /// with a message that names the parameter (PROOF-206, PROOF-207).
    pub fn new(params: &Params) -> Result<Model, String> {
        let _ = params;
        todo!()
    }

    /// Takes the next record of the stream, control records included. After an accepted END_OF_STREAM it
    /// changes nothing and returns an outcome with nothing set (PROOF-208 to PROOF-212).
    pub fn push(&mut self, record: &[u8; 128]) -> Outcome {
        let _ = record;
        todo!()
    }

    /// `slot_count` (`rules-design.md` §2.4).
    pub fn slot_count(&self) -> u64 {
        todo!()
    }

    /// `slot_count × 64` bytes, as of the last push; may be costly (PROOF-213).
    pub fn slots(&self) -> Vec<u8> {
        todo!()
    }
}

/// The CRC the rules define for a record (`rules-design.md` §3.1; PROOF-214).
pub fn record_crc(record: &[u8; 128]) -> u32 {
    let _ = record;
    todo!()
}
