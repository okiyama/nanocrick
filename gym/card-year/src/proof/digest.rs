// lane: proof-core
//! The digest and the run summary (`proof-design.md` §4).

use super::image::Image;
use super::ProofError;
use crate::run::ResumePoint;
use crate::wire::RunConstants;
use std::path::Path;

/// The first line of the hashed text, 29 bytes (PROOF-036).
pub const VERSION_LINE: &[u8; 29] = b"nanocrick card-year digest 1\n";

/// The digest of three byte strings (§4; PROOF-036).
pub fn digest(egress: &[u8], dlq: &[u8], export: &[u8]) -> [u8; 32] {
    let _ = (egress, dlq, export);
    todo!()
}

/// SHA-256 of bytes.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    let _ = bytes;
    todo!()
}

/// The counts read from an image, the lines `responses` to `world` (§4; PROOF-042, PROOF-043).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StateCounts {
    /// Approvals by response code, name and count, in code order.
    pub responses: Vec<(&'static str, u64)>,
    /// Approvals by state, in code order.
    pub states: Vec<(&'static str, u64)>,
    /// Approvals by flag, in bit order.
    pub flags: Vec<(&'static str, u64)>,
    /// Statements cut.
    pub statements: u64,
    /// Sum of posted balances, cents.
    pub posted: i64,
    /// Sum of confirmed holds, cents.
    pub held: i64,
    /// `WORLD.recon_breaks`.
    pub recon_breaks: u32,
    /// `WORLD.ticks_ignored`.
    pub ticks_ignored: u32,
}

impl StateCounts {
    /// Counts over an image.
    pub fn of(image: &Image, constants: &RunConstants) -> StateCounts {
        let _ = (image, constants);
        todo!()
    }
    /// The lines as §4 prints them, each with its LF; also the text of `report summary` (PROOF-012).
    pub fn render(&self) -> String {
        todo!()
    }
}

/// What the text needs that is not in the files of the directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryInput {
    /// Length of the barrier list, `E`.
    pub barriers: u64,
    /// The `start` line.
    pub resume: ResumePoint,
    /// Epochs checked, with `--check-invariants`.
    pub checked: Option<u64>,
    /// Images kept and images selected, with `--keep-images`.
    pub kept: Option<(u64, u64)>,
}

/// The text `run` prints for a finished directory, `digest` line last (§4; PROOF-037 to PROOF-043, PROOF-427, PROOF-428).
/// Reads the stream, both sinks and `export.bin` of `dir`.
pub fn summary(dir: &Path, input: &SummaryInput) -> Result<String, ProofError> {
    let _ = (dir, input);
    todo!()
}
