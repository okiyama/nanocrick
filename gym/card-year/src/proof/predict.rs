// lane: proof-compare
//! What the oracle predicts for a stream (`proof-design.md` §1.1, §2.2, §9.2), and the seam behind which the
//! oracle stands, so that a test can put a fake model in its place.

use super::ProofError;
use crate::world::Manifest;
use nc_gym_card_oracle::Outcome;
use std::path::Path;

/// The part of `nc_gym_card_oracle::Model` this leaf uses (§9.1).
pub trait PaymentModel {
    /// As `Model::push`.
    fn push(&mut self, record: &[u8; 128]) -> Outcome;
    /// As `Model::slot_count`.
    fn slot_count(&self) -> u64;
    /// As `Model::slots`.
    fn slots(&self) -> Vec<u8>;
    /// As `record_crc`: the CRC of the records of the expected sinks (PROOF-217). A fake has its own, which
    /// shows whose function the comparison uses.
    fn record_crc(&self, record: &[u8; 128]) -> u32 {
        nc_gym_card_oracle::record_crc(record)
    }
}

impl PaymentModel for nc_gym_card_oracle::Model {
    fn push(&mut self, record: &[u8; 128]) -> Outcome {
        nc_gym_card_oracle::Model::push(self, record)
    }
    fn slot_count(&self) -> u64 {
        nc_gym_card_oracle::Model::slot_count(self)
    }
    fn slots(&self) -> Vec<u8> {
        nc_gym_card_oracle::Model::slots(self)
    }
}

/// A model with the parameters of the manifest and the run tag of its identity (§9.2; PROOF-216).
pub fn model(manifest: &Manifest) -> Result<nc_gym_card_oracle::Model, ProofError> {
    let _ = manifest;
    todo!()
}

/// One entry of the barrier list (§1.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Barrier {
    /// Ingress position of the CHECKPOINT.
    pub position: u64,
    /// Its `sequence_id`.
    pub epoch_id: u64,
}

/// The oracle's outcomes for a whole stream, without its state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prediction {
    /// The barrier list.
    pub barriers: Vec<Barrier>,
    /// Ingress positions of the records written to egress.
    pub egress: Vec<u64>,
    /// Ingress positions of the dead letters, with reason and operator index.
    pub dead_letters: Vec<(u64, nc_gym_card_oracle::DeadLetter)>,
    /// Ingress positions of the TICKs that are not dead-lettered.
    pub ticks: Vec<u64>,
    /// Complete records of the ingress.
    pub records: u64,
}

/// Pushes the complete records of an ingress file through a model (§1.1, §2.2; PROOF-052, PROOF-053, PROOF-469).
pub fn predict(model: &mut dyn PaymentModel, ingress: &Path) -> Result<Prediction, ProofError> {
    let _ = (model, ingress);
    todo!()
}

#[cfg(test)]
mod tests;
