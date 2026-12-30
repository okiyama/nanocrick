// lane: proof-compare
//! What the oracle predicts for a stream (`proof-design.md` §1.1, §2.2, §9.2), and the seam behind which the
//! oracle stands, so that a test can put a fake model in its place.

use super::ProofError;
use crate::run::{run_constants, run_tag};
use crate::wire::RunParams;
use crate::world::Manifest;
use nanocrick::abi::status;
use nc_gym_card_oracle::{Outcome, Params};
use std::io::{ErrorKind, Read};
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
// @spec NC-GYM-CARD-PROOF-216, NC-GYM-CARD-PROOF-1068
pub fn model(manifest: &Manifest) -> Result<nc_gym_card_oracle::Model, ProofError> {
    let constants = run_constants(manifest)?;
    debug_assert_eq!(constants.run_tag(), run_tag(manifest));
    nc_gym_card_oracle::Model::new(&oracle_params(constants.params()))
        .map_err(|e| ProofError::new(1, format!("the oracle refuses parameters the manifest's reader accepts: {e}")))
}

/// The parameters in the oracle's own type (§9.1).
pub(super) fn oracle_params(params: &RunParams) -> Params {
    Params {
        accounts: params.accounts,
        start_day: params.start_day,
        days: params.days,
        approvals: params.approvals,
        issuers: params.issuers,
        rules_version: params.rules_version,
        run_tag: params.run_tag,
        late_fee_first: params.late_fee_first,
        late_fee_repeat: params.late_fee_repeat,
        hold_days: params.hold_days,
    }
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

impl Prediction {
    /// Pushes the next complete record and enters its outcome.
    pub(super) fn push(&mut self, model: &mut dyn PaymentModel, ended: &mut bool, record: &[u8; 128]) -> Outcome {
        let position = self.records;
        self.records += 1;
        let outcome = model.push(record);
        if outcome.egress {
            self.egress.push(position);
        }
        match (outcome.dead_letter, record[STATUS]) {
            (Some(dead), _) => self.dead_letters.push((position, dead)),
            // After an accepted END_OF_STREAM the model answers with nothing set, whatever the record is.
            (None, status::TICK) if !*ended => self.ticks.push(position),
            (None, status::END_OF_STREAM) => *ended = true,
            _ => {}
        }
        if outcome.checkpoint {
            let epoch_id = u64::from_le_bytes(record[..8].try_into().expect("8 bytes"));
            self.barriers.push(Barrier { position, epoch_id });
        }
        outcome
    }
}

/// Offset of `status_flag` in a record.
pub(super) const STATUS: usize = 22;

/// An error of reading `what`: 66 when it does not exist, 74 otherwise.
pub(super) fn read_error(what: &str, e: &std::io::Error) -> ProofError {
    let exit = if e.kind() == ErrorKind::NotFound { 66 } else { 74 };
    ProofError::new(exit, format!("{what}: {e}"))
}

/// Pushes the complete records of an ingress file through a model (§1.1, §2.2; PROOF-052, PROOF-053, PROOF-469).
pub fn predict(model: &mut dyn PaymentModel, ingress: &Path) -> Result<Prediction, ProofError> {
    let error = |e: std::io::Error| read_error(&ingress.display().to_string(), &e);
    let mut file = std::io::BufReader::with_capacity(1 << 16, std::fs::File::open(ingress).map_err(error)?);
    let mut prediction = Prediction::default();
    let mut ended = false;
    let mut record = [0; 128];
    loop {
        match file.read_exact(&mut record) {
            Ok(()) => drop(prediction.push(model, &mut ended, &record)),
            // The end, or the 1 to 127 bytes that are no record.
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Ok(prediction),
            Err(e) => return Err(error(e)),
        }
    }
}

#[cfg(test)]
mod tests;
