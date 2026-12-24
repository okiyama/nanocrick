// lane: proof-core
//! `epochs.tsv`: its lines, its reader and its appender (`proof-design.md` §2.1). The probe appends; `run`,
//! the kill-run parent, `check` and `compare` read.

use super::ProofError;
use nanocrick::SavepointHeader;
use std::fs::File;
use std::path::Path;

/// The first line, without its LF (PROOF-022).
pub const FORMAT_LINE: &str = "format 1";

/// Why an `epoch` line was written (§2.1; PROOF-025, PROOF-026).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// The commit closed.
    Closed,
    /// A restore ended at an epoch that had no line.
    Restored,
}

/// A `life` line: the resume point (§2.1; PROOF-024).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LifeLine {
    /// The life's number.
    pub life: u64,
    /// Epoch id of the resume point, 0 on a fresh start.
    pub epoch_id: u64,
    /// Ingress record offset of the resume point.
    pub ingress: u64,
}

/// An `epoch` line (§2.1; PROOF-025).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpochLine {
    /// Why it was written.
    pub mark: Mark,
    /// The life that wrote it.
    pub life: u64,
    /// The epoch id.
    pub epoch_id: u64,
    /// Ingress records consumed.
    pub ingress: u64,
    /// Egress records.
    pub egress: u64,
    /// Dead letters.
    pub dlq: u64,
    /// The Merkle root.
    pub state_root: [u8; 32],
    /// The first 128 bytes of the savepoint header.
    pub header: [u8; 128],
}

impl EpochLine {
    /// The line for a committed or restored header.
    pub fn from_header(mark: Mark, life: u64, header: &SavepointHeader) -> EpochLine {
        let _ = (mark, life, header);
        todo!()
    }
    /// Whether two lines agree in every field but the mark and the life (§2.2; PROOF-070).
    pub fn same_epoch_state(&self, other: &EpochLine) -> bool {
        let _ = other;
        todo!()
    }
}

/// The complete lines of an `epochs.tsv`, in file order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Epochs {
    /// The `life` lines.
    pub lives: Vec<LifeLine>,
    /// The `epoch` lines, repetitions included.
    pub epochs: Vec<EpochLine>,
}

impl Epochs {
    /// Reads the file; an absent file reads as no lines, and a last line without an LF is ignored. 65 for
    /// another first line or a malformed line (§2.1; PROOF-023, PROOF-027).
    pub fn read(dir: &Path) -> Result<Epochs, ProofError> {
        let _ = dir;
        todo!()
    }
    /// The first `epoch` line of an epoch id.
    pub fn epoch(&self, epoch_id: u64) -> Option<&EpochLine> {
        let _ = epoch_id;
        todo!()
    }
}

/// The appender. Every failure is exit 74 and ends the run (§2.1; PROOF-029).
#[derive(Debug)]
pub struct EpochsWriter {
    file: File,
}

impl EpochsWriter {
    /// Opens or creates the file, cuts a partial last line and writes the first line when it is empty (PROOF-022, PROOF-027).
    pub fn open(dir: &Path) -> Result<EpochsWriter, ProofError> {
        let _ = dir;
        todo!()
    }
    /// Appends a `life` line.
    pub fn life(&mut self, line: &LifeLine) -> Result<(), ProofError> {
        let _ = (line, &mut self.file);
        todo!()
    }
    /// Appends an `epoch` line.
    pub fn epoch(&mut self, line: &EpochLine) -> Result<(), ProofError> {
        let _ = line;
        todo!()
    }
}
