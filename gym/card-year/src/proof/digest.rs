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

/// One sink file as the text shows it (§4; PROOF-041).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SinkSummary {
    /// Complete records.
    pub records: u64,
    /// SHA-256 of the file.
    pub sha256: [u8; 32],
}

impl SinkSummary {
    /// Counts and hashes the bytes of a sink file.
    pub fn of(bytes: &[u8]) -> SinkSummary {
        let _ = bytes;
        todo!()
    }
}

/// Dead letters by reason, ascending: every reason the rules define, 1 to 11, a count of 0 included, and any
/// other reason the file holds (§4; PROOF-041). It looks at no CRC (PROOF-044).
pub fn dead_letter_reasons(dlq: &[u8]) -> Vec<(u16, u64)> {
    let _ = dlq;
    todo!()
}

/// Every value of the text of §4. [`summary`] reads them from a directory; [`Summary::render`] writes the lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// The stream identity.
    pub identity: [u8; 32],
    /// Complete records of the ingress.
    pub records: u64,
    /// Length of the barrier list.
    pub barriers: u64,
    /// Records with the status of a TICK.
    pub ticks: u64,
    /// The `start` line.
    pub resume: ResumePoint,
    /// The lines `responses` to `world`.
    pub counts: StateCounts,
    /// The `egress` line.
    pub egress: SinkSummary,
    /// The `dlq` line.
    pub dlq: SinkSummary,
    /// The reasons on it.
    pub reasons: Vec<(u16, u64)>,
    /// Epoch id of the export.
    pub export_epoch: u64,
    /// Its length in bytes.
    pub export_bytes: u64,
    /// Its SHA-256.
    pub export_sha256: [u8; 32],
    /// Epochs checked, with `--check-invariants`.
    pub checked: Option<u64>,
    /// Images kept and images selected, with `--keep-images`.
    pub kept: Option<(u64, u64)>,
    /// The digest.
    pub digest: [u8; 32],
}

impl Summary {
    /// The text of §4, each line with its LF, `digest` last (PROOF-037 to PROOF-042, PROOF-427, PROOF-428).
    pub fn render(&self) -> String {
        todo!()
    }
}
