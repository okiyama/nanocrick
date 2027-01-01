// lane: proof-core
//! `epochs.tsv`: its lines, its reader and its appender (`proof-design.md` §2.1). The probe appends; `run`,
//! the kill-run parent, `check` and `compare` read.

use super::check::io_error;
use super::common::{code, decimal, hex, unhex};
use super::rundir::EPOCHS;
use super::ProofError;
use crate::run::error::{refusal, CHANGED};
use crate::run::{change, files, kind};
use crate::world::Manifest;
use nanocrick::abi::bytemuck;
use nanocrick::{NcError, SavepointHeader};
use std::fs::File;
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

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

impl Mark {
    const fn name(self) -> &'static str {
        match self {
            Mark::Closed => "closed",
            Mark::Restored => "restored",
        }
    }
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

/// An `applied` line: a life applied another rules version than the manifest's (§2.1; PROOF-1251).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppliedLine {
    /// The life's number, that of the `life` line before it.
    pub life: u64,
    /// The version whose rules it applied.
    pub version: u32,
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
        EpochLine {
            mark,
            life,
            epoch_id: header.epoch_id,
            ingress: header.ingress_record_offset,
            egress: header.egress_record_offset,
            dlq: header.dlq_record_offset,
            state_root: header.state_root,
            header: bytemuck::bytes_of(header).try_into().expect("a header is 128 bytes"),
        }
    }
    /// Whether two lines agree in every field but the mark and the life (§2.2; PROOF-070).
    pub fn same_epoch_state(&self, other: &EpochLine) -> bool {
        *self == EpochLine { mark: self.mark, life: self.life, ..other.clone() }
    }
    /// The line, with its LF.
    fn text(&self) -> String {
        let EpochLine { mark, life, epoch_id, ingress, egress, dlq, state_root, header } = self;
        format!("epoch\t{}\t{life}\t{epoch_id}\t{ingress}\t{egress}\t{dlq}\t{}\t{}\n", mark.name(), hex(state_root), hex(header))
    }
}

/// The complete lines of an `epochs.tsv`, in file order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Epochs {
    /// The `life` lines.
    pub lives: Vec<LifeLine>,
    /// The `applied` lines.
    pub applied: Vec<AppliedLine>,
    /// The `epoch` lines, repetitions included.
    pub epochs: Vec<EpochLine>,
}

impl Epochs {
    /// Reads the file; an absent file reads as no lines, and a last line without an LF is ignored. 65 for
    /// another first line or a malformed line, for the line `changed`, and unopened for what is no regular file
    /// (§2.1; PROOF-023, PROOF-027, PROOF-994, PROOF-1155).
    // @spec NC-GYM-CARD-PROOF-023, NC-GYM-CARD-PROOF-994, NC-GYM-CARD-PROOF-1155, NC-GYM-CARD-PROOF-1252
    pub fn read(dir: &Path) -> Result<Epochs, ProofError> {
        let path = dir.join(EPOCHS);
        // Looked at before it is opened: the open of a FIFO would wait for a writer.
        if !kind::readable(&path)? {
            return Ok(Epochs::default());
        }
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Epochs::default()),
            Err(e) => return Err(io_error(&path, &e)),
        };
        let refuse = |why: String| ProofError::refusal(code::EVIDENCE, format!("{}: {why}", path.display()));
        let complete = std::str::from_utf8(&bytes[..complete_length(&bytes)]).map_err(|_| refuse("it is not text".into()))?;
        let mut lines = complete.split_terminator('\n');
        if let Some(first) = lines.next().filter(|first| *first != FORMAT_LINE) {
            return Err(refuse(format!("its first line is {first:?}, not {FORMAT_LINE:?}")));
        }
        let mut read = Epochs::default();
        // The life whose line is the one before.
        let mut begun = None;
        for (number, line) in (2u64..).zip(lines) {
            let before = std::mem::take(&mut begun);
            match parse_line(line) {
                Some(Line::Life(life)) => {
                    begun = Some(life.life);
                    read.lives.push(life);
                }
                Some(Line::Applied(applied)) if before == Some(applied.life) && admits(dir, applied.version) => read.applied.push(applied),
                Some(Line::Applied(_)) => return Err(refuse(format!("line {number} names a rules version for no life directly before it, or one that no life of this stream applies unless it is the manifest's"))),
                Some(Line::Epoch(epoch)) => read.epochs.push(*epoch),
                Some(Line::Changed) => return Err(refusal(CHANGED, format!("{}: a run found its files changed while it was alive, so the results here are not to be trusted; `card-year run --fresh` starts over", path.display())).into()),
                None => return Err(refuse(format!("line {number} is neither a life nor an epoch that agrees with its header"))),
            }
        }
        Ok(read)
    }
    /// The first `epoch` line of an epoch id.
    pub fn epoch(&self, epoch_id: u64) -> Option<&EpochLine> {
        self.epochs.iter().find(|line| line.epoch_id == epoch_id)
    }
    /// The rules version of the life that committed this state (§8, *Which version judges an image*). A life that restored the epoch did not commit it; without a line of the state, which a kill
    /// between the commit and its line leaves, every life may have. `None` where no recorded life can have.
    fn version_that_committed(&self, header: &SavepointHeader, manifest_version: u32) -> Option<u32> {
        let line = self.epochs.iter().rfind(|line| line.header == *bytemuck::bytes_of(header));
        let life = match line {
            Some(EpochLine { mark: Mark::Closed, life, .. }) => Some(*life),
            _ => {
                let earlier = self.lives.iter().take_while(|life| line.is_none_or(|line| life.life != line.life));
                earlier.filter(|life| life.epoch_id != header.epoch_id).last().map(|life| life.life)
            }
        };
        life.map(|life| self.applied.iter().find(|applied| applied.life == life).map_or(manifest_version, |applied| applied.version))
    }
}

/// The rules version of the life that committed this state of a run directory, by its `epochs.tsv`. The file is read only where
/// two lives can have applied two versions, so that at every other version an image asked for by its epoch is judged whatever
/// was recorded. `None` where the file is absent or names no life that can have committed it.
// @spec NC-GYM-CARD-PROOF-1277, NC-GYM-CARD-RULES-LIMIT-050
pub(crate) fn version_that_committed(dir: &Path, header: &SavepointHeader, manifest: &Manifest) -> Result<Option<u32>, ProofError> {
    let version = manifest.rules_version();
    if version != change::AFTER {
        return Ok(Some(version));
    }
    Ok(Epochs::read(dir)?.version_that_committed(header, version))
}

/// The line for an epoch that is judged by the version of the manifest because its record tells no other.
// @spec NC-GYM-CARD-PROOF-685, NC-GYM-CARD-PROOF-687
pub(crate) fn unrecorded_line(version: u32, epoch_id: u64) -> String {
    format!("version    {version}, that of the manifest: {EPOCHS} does not say which version committed epoch {epoch_id}\n")
}

/// Whether a life over the stream of this directory can have applied this version without its being the manifest's: the
/// version before, to a stream of the version after it (`engine-design.md` §5.7). What is wrong with a manifest that cannot
/// be read is for the reader of the manifest to say.
fn admits(dir: &Path, version: u32) -> bool {
    version == change::BEFORE && Manifest::read(&dir.join(files::MANIFEST)).map_or(true, |m| m.rules_version() == change::AFTER)
}

/// The length of the complete lines: up to and including the last LF.
fn complete_length(bytes: &[u8]) -> usize {
    bytes.iter().rposition(|&b| b == b'\n').map_or(0, |last| last.wrapping_add(1))
}

enum Line {
    Life(LifeLine),
    Applied(AppliedLine),
    Epoch(Box<EpochLine>),
    /// A run found its files changed at its end.
    Changed,
}

/// One complete line after the first, without its LF; `None` when it is malformed, an `epoch` line that disagrees with its
/// own header included.
// @spec NC-GYM-CARD-PROOF-023, NC-GYM-CARD-PROOF-1022
fn parse_line(line: &str) -> Option<Line> {
    let fields: Vec<&str> = line.split('\t').collect();
    match fields[..] {
        ["changed"] => Some(Line::Changed),
        ["life", life, epoch_id, ingress] => Some(Line::Life(LifeLine { life: decimal(life)?, epoch_id: decimal(epoch_id)?, ingress: decimal(ingress)? })),
        ["applied", life, version] => Some(Line::Applied(AppliedLine { life: decimal(life)?, version: decimal(version)? })),
        ["epoch", mark, life, epoch_id, ingress, egress, dlq, state_root, header] => {
            let line = EpochLine {
                mark: [Mark::Closed, Mark::Restored].into_iter().find(|m| m.name() == mark)?,
                life: decimal(life)?,
                epoch_id: decimal(epoch_id)?,
                ingress: decimal(ingress)?,
                egress: decimal(egress)?,
                dlq: decimal(dlq)?,
                state_root: unhex(state_root)?.try_into().ok()?,
                header: unhex(header)?.try_into().ok()?,
            };
            // Every value but the mark and the life stands in the header as well.
            let of_header = EpochLine::from_header(line.mark, line.life, &bytemuck::pod_read_unaligned(&line.header));
            (line == of_header).then(|| Line::Epoch(Box::new(line)))
        }
        _ => None,
    }
}

/// The appender. Every failure is exit 74 and ends the run (§2.1; PROOF-029).
#[derive(Debug)]
pub struct EpochsWriter {
    file: File,
    path: PathBuf,
}

impl EpochsWriter {
    /// Opens or creates the file, cuts a partial last line and writes the first line when it is empty (PROOF-022, PROOF-027).
    // @spec NC-GYM-CARD-PROOF-022, NC-GYM-CARD-PROOF-027
    pub fn open(dir: &Path) -> Result<EpochsWriter, ProofError> {
        let path = dir.join(EPOCHS);
        let opened = || -> std::io::Result<(File, usize)> {
            let mut file = File::options().read(true).write(true).create(true).truncate(false).open(&path)?;
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)?;
            let complete = complete_length(&bytes);
            if complete < bytes.len() {
                file.set_len(complete as u64)?;
            }
            file.seek(SeekFrom::Start(complete as u64))?;
            Ok((file, complete))
        };
        let (file, complete) = opened().map_err(|e| NcError::io(path.display(), e))?;
        let mut writer = EpochsWriter { file, path };
        if complete == 0 {
            writer.append(&format!("{FORMAT_LINE}\n"))?;
        }
        Ok(writer)
    }
    fn append(&mut self, line: &str) -> Result<(), ProofError> {
        self.file.write_all(line.as_bytes()).map_err(|e| NcError::io(self.path.display(), e).into())
    }
    /// Appends a `life` line, and in the same write the line `applied` of a life that applies another rules version than
    /// the manifest's, so that a kill leaves the first without the second only where it tears the write.
    // @spec NC-GYM-CARD-PROOF-024, NC-GYM-CARD-PROOF-1251
    pub fn life(&mut self, line: &LifeLine, applied: Option<u32>) -> Result<(), ProofError> {
        let applied = applied.map_or_else(String::new, |version| format!("applied\t{}\t{version}\n", line.life));
        self.append(&format!("life\t{}\t{}\t{}\n{applied}", line.life, line.epoch_id, line.ingress))
    }
    /// Appends an `epoch` line.
    // @spec NC-GYM-CARD-PROOF-025, NC-GYM-CARD-PROOF-026
    pub fn epoch(&mut self, line: &EpochLine) -> Result<(), ProofError> {
        self.append(&line.text())
    }
    /// Appends the line that keeps every later command from trusting the directory (§2.2, step 5).
    // @spec NC-GYM-CARD-PROOF-993
    pub fn changed(&mut self) -> Result<(), ProofError> {
        self.append("changed\n")
    }
}
