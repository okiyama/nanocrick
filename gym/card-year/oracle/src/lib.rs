// lane: oracle-intake
//! The card year's independent oracle (`docs/intent/gym/card-year/rules/`: `rules-design.md`, for
//! version 4 `approval-life-design.md` and for version 5 `mid-year-rule-design.md`): a second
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
    /// `R`, the rules version the run follows.
    pub rules_version: u32,
    /// `RUN_TAG`.
    pub run_tag: u64,
    /// `LATE_FEE_FIRST` (version 3): cents charged for a missed minimum payment when no late fee was
    /// charged in the six cycles before. Not read at versions 1 and 2.
    pub late_fee_first: u32,
    /// `LATE_FEE_REPEAT` (version 3): cents charged for a missed minimum payment when one was. Not read
    /// at versions 1 and 2.
    pub late_fee_repeat: u32,
    /// `HOLD_DAYS` (version 4): days a hold may last, counted from the step that confirmed the
    /// approval. Not read at versions 1 to 3.
    pub hold_days: u32,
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

/// The statement an account cut last (`proof-design.md` §9.1; PROOF-598).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastStatement {
    /// `cycle_index`.
    pub cycle: u32,
    /// Epoch day, the last day of the cycle.
    pub closing_day: u32,
    /// Epoch day on which payment is due.
    pub due_day: u32,
    /// Cents; negative for a credit balance.
    pub new_balance: i64,
    /// Cents; 0 at rules version 1.
    pub minimum_due: u32,
}

mod legs;
mod plan;
mod record;
#[cfg(test)]
mod state_tests;

use plan::Plan;
use record::Verdict;

/// The rules applied to one stream, record by record. How it stores its state is its own affair.
pub struct Model {
    params: Params,
    plan: Plan,
    /// `slot_count × 64` bytes, slot `s` at `64 × s`.
    table: Vec<u8>,
    /// `sequence_id` of the last accepted CHECKPOINT, 0 before the first.
    last_checkpoint: u64,
    /// An END_OF_STREAM has been accepted.
    ended: bool,
}

impl Model {
    /// The state before the first record. Refuses parameters that `rules-design.md` §2 does not accept,
    /// with a message that names the parameter (PROOF-206, PROOF-207). A table this machine cannot
    /// allocate is an error as well.
    // @spec NC-GYM-CARD-PROOF-206, NC-GYM-CARD-PROOF-207
    // @spec NC-GYM-CARD-RULES-WIRE-009, NC-GYM-CARD-RULES-WIRE-101
    pub fn new(params: &Params) -> Result<Model, String> {
        let plan = Plan::derive(params)?;
        // At most (2^32 - 1) × 64, far below 2^64.
        let table = zeroed(plan.slot_count * 64)?;
        Ok(Model {
            params: *params,
            plan,
            table,
            last_checkpoint: 0,
            ended: false,
        })
    }

    /// Takes the next record of the stream, control records included. After an accepted END_OF_STREAM it
    /// changes nothing and returns an outcome with nothing set (PROOF-208 to PROOF-212).
    // @spec NC-GYM-CARD-PROOF-208, NC-GYM-CARD-PROOF-209, NC-GYM-CARD-PROOF-210, NC-GYM-CARD-PROOF-211
    // @spec NC-GYM-CARD-PROOF-212, NC-GYM-CARD-PROOF-467, NC-GYM-CARD-PROOF-215
    // @spec NC-GYM-CARD-RULES-WIRE-012, NC-GYM-CARD-RULES-WIRE-056, NC-GYM-CARD-RULES-WIRE-057
    // @spec NC-GYM-CARD-RULES-WIRE-058, NC-GYM-CARD-RULES-WIRE-060, NC-GYM-CARD-RULES-WIRE-061
    // @spec NC-GYM-CARD-RULES-WIRE-062, NC-GYM-CARD-RULES-WIRE-063, NC-GYM-CARD-RULES-WIRE-064
    // @spec NC-GYM-CARD-RULES-WIRE-086, NC-GYM-CARD-RULES-WIRE-087, NC-GYM-CARD-RULES-WIRE-088
    // @spec NC-GYM-CARD-RULES-WIRE-091, NC-GYM-CARD-RULES-WIRE-095, NC-GYM-CARD-RULES-WIRE-096
    // @spec NC-GYM-CARD-RULES-WIRE-097, NC-GYM-CARD-RULES-WIRE-114
    pub fn push(&mut self, record: &[u8; 128]) -> Outcome {
        let nothing = Outcome::default();
        if self.ended {
            return nothing;
        }
        match self.judge(record) {
            Verdict::Rejected(letter) => Outcome {
                dead_letter: Some(letter),
                ..nothing
            },
            Verdict::Tick { timestamp_ns } => {
                settle::apply_tick(&mut self.table, &self.params, timestamp_ns);
                nothing
            }
            Verdict::Checkpoint { epoch } => {
                self.last_checkpoint = epoch;
                Outcome {
                    checkpoint: true,
                    ..nothing
                }
            }
            Verdict::EndOfStream => {
                self.ended = true;
                nothing
            }
            Verdict::Leg(leg) => Outcome {
                egress: legs::apply(&mut self.table, &self.plan, &leg),
                ..nothing
            },
        }
    }

    /// The verdict of the checks of `rules-design.md` §3.3 and §3.4 on `record`; changes nothing.
    fn judge(&self, record: &[u8; 128]) -> Verdict {
        record::judge(record, &self.plan, self.last_checkpoint)
    }

    /// `slot_count` (`rules-design.md` §2.4).
    // @spec NC-GYM-CARD-PROOF-468
    pub fn slot_count(&self) -> u64 {
        self.plan.slot_count
    }

    /// `slot_count × 64` bytes, as of the last push; may be costly (PROOF-213).
    // @spec NC-GYM-CARD-PROOF-213, NC-GYM-CARD-RULES-WIRE-123
    pub fn slots(&self) -> Vec<u8> {
        self.table.clone()
    }

    /// The statement `account` cut last, as of the last push; `None` for an account without one and for
    /// a number that is not below `A`. Changes nothing (PROOF-598 to PROOF-601).
    pub fn last_statement(&self, account: u32) -> Option<LastStatement> {
        settle::last_statement(&self.table, &self.params, account)
    }
}

/// `bytes` zero bytes, or an error when they cannot be allocated.
fn zeroed(bytes: u64) -> Result<Vec<u8>, String> {
    let refused = || format!("A and N ask for a table of {bytes} bytes, which cannot be allocated");
    let length = usize::try_from(bytes).map_err(|_| refused())?;
    let mut table = Vec::new();
    table.try_reserve_exact(length).map_err(|_| refused())?;
    table.resize(length, 0);
    Ok(table)
}

/// The CRC the rules define for a record (`rules-design.md` §3.1; PROOF-214).
// @spec NC-GYM-CARD-PROOF-214, NC-GYM-CARD-RULES-WIRE-034, NC-GYM-CARD-RULES-WIRE-094
// @spec NC-GYM-CARD-RULES-WIRE-099, NC-GYM-CARD-RULES-WIRE-100
pub fn record_crc(record: &[u8; 128]) -> u32 {
    let mut covered = *record;
    covered[40..44].fill(0);
    record::crc32(&covered)
}
