// lane: world-gen
//! The reference model in the generator's loop, and the oracle behind it (`world-design.md` §4.5, §11).

use super::{WorldError, WorldParams};

/// What the generator asks of a model (§4.5). It is handed in fresh, before the first record (WORLD-051).
pub trait ReferenceModel {
    /// Takes the next record of the stream, control records included.
    fn push(&mut self, record: &[u8; 128]) -> ModelAnswer;
    /// The statement the account cut last, as of the last push; `None` without one. Asked at rules versions 2, 3 and 4 only.
    fn last_statement(&self, account: u32) -> Option<StatementAsked>;
}

/// What a statement asks of the cardholder (§4.5, §4.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatementAsked {
    /// The last day of the cycle, an epoch day.
    pub closing_day: u32,
    /// The day by which payment is due, an epoch day.
    pub due_day: u32,
    /// The balance, cents; negative when the account is in credit.
    pub new_balance: i64,
    /// The minimum payment, cents.
    pub minimum_due: u32,
}

/// A model's answer for one record (§4.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelAnswer {
    /// The record goes to egress.
    pub egress: bool,
    /// The record is dead-lettered.
    pub dead_lettered: bool,
}

/// The independent oracle as a reference model, built with `RUN_TAG` 1 (§4.5; WORLD-052).
pub struct OracleModel {
    model: nc_gym_card_oracle::Model,
}

impl OracleModel {
    /// A model of the state before the first record. 70 when the oracle refuses parameters that
    /// `WorldParams::validate` accepts (WORLD-207).
    // @spec NC-GYM-CARD-WORLD-052, NC-GYM-CARD-WORLD-207, NC-GYM-CARD-WORLD-349, NC-GYM-CARD-WORLD-387
    pub fn new(params: &WorldParams) -> Result<OracleModel, WorldError> {
        let (late_fee_first, late_fee_repeat) = params.rules.late_fees().map_or((0, 0), |fees| (fees.late_fee_first, fees.late_fee_repeat));
        let run = nc_gym_card_oracle::Params {
            accounts: params.accounts,
            start_day: params.start_date,
            days: params.days(),
            approvals: params.approvals_per_account,
            issuers: params.issuers,
            rules_version: params.rules.version(),
            run_tag: 1,
            late_fee_first,
            late_fee_repeat,
            hold_days: params.rules.holds().map_or(0, |holds| holds.hold_days),
        };
        let model = nc_gym_card_oracle::Model::new(&run)
            .map_err(|e| WorldError::new(70, format!("the oracle refuses parameters the generator accepts: {e}")))?;
        Ok(OracleModel { model })
    }
}

impl ReferenceModel for OracleModel {
    fn push(&mut self, record: &[u8; 128]) -> ModelAnswer {
        let outcome = self.model.push(record);
        ModelAnswer { egress: outcome.egress, dead_lettered: outcome.dead_letter.is_some() }
    }
    fn last_statement(&self, account: u32) -> Option<StatementAsked> {
        let last = self.model.last_statement(account)?;
        Some(StatementAsked { closing_day: last.closing_day, due_day: last.due_day, new_balance: last.new_balance, minimum_due: last.minimum_due })
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
