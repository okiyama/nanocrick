// lane: world-gen
//! The reference model in the generator's loop, and the oracle behind it (`world-design.md` §4.5, §11).

use super::{WorldError, WorldParams};

/// What the generator asks of a model (§4.5). It is handed in fresh, before the first record (WORLD-051).
pub trait ReferenceModel {
    /// Takes the next record of the stream, control records included.
    fn push(&mut self, record: &[u8; 128]) -> ModelAnswer;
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
    pub fn new(params: &WorldParams) -> Result<OracleModel, WorldError> {
        let _ = params;
        todo!()
    }
}

impl ReferenceModel for OracleModel {
    fn push(&mut self, record: &[u8; 128]) -> ModelAnswer {
        let _ = (record, &mut self.model);
        todo!()
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
