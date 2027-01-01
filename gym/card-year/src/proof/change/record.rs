// lane: proof-change
//! The life record (`proof-design.md` §9.7): what a life writes down about itself, as lines `name = value`.

use crate::proof::common::{decimal, hex, unhex};
use crate::proof::digest::sha256;
use crate::wire::RunConstants;
use nanocrick::{RunReport, StopReason};
use std::fmt::{self, Display};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Where in its work a life is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LifePhase {
    /// Between a restore or a commit and the next commit.
    Reading,
    /// In the commit of this epoch.
    Commit(u64),
    /// In the restore of this epoch, 0 when no image is valid.
    Restore(u64),
}

impl Display for LifePhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LifePhase::Reading => f.write_str("reading"),
            LifePhase::Commit(epoch) => write!(f, "commit {epoch}"),
            LifePhase::Restore(epoch) => write!(f, "restore {epoch}"),
        }
    }
}

/// Appends the lines of one life to its file, each at once, so that a kill loses none that was written.
// @spec NC-GYM-CARD-PROOF-1304
pub struct LifeWriter {
    path: PathBuf,
    /// The bytes of the slot region, for a life that begins with none.
    empty: usize,
    first: bool,
}

impl LifeWriter {
    /// A writer that creates its file with the first line.
    pub fn new(path: &Path) -> LifeWriter {
        LifeWriter { path: path.to_owned(), empty: 0, first: false }
    }
    /// The file.
    pub fn path(&self) -> &Path {
        &self.path
    }
    fn lines(&self, text: &str) -> std::io::Result<()> {
        OpenOptions::new().create(true).append(true).open(&self.path)?.write_all(text.as_bytes())
    }
    /// The version of the constants the pipeline was built with, and the newest valid epoch on disk.
    pub fn begins(&mut self, constants: &RunConstants, on_disk: u64) -> std::io::Result<()> {
        self.empty = constants.slot_count() as usize * 64;
        self.lines(&format!("rules = {}\nphase = {}\n", constants.rules_version(), LifePhase::Restore(on_disk)))
    }
    /// The restore ended at this epoch and position with these slots, `None` on a fresh start.
    pub fn restored(&mut self, epoch: u64, position: u64, slots: Option<&[u8]>) -> std::io::Result<()> {
        let table = slots.map_or_else(|| sha256(&vec![0; self.empty]), sha256);
        self.lines(&format!("restored = {epoch} {position}\ntable = {}\n", hex(&table)))?;
        self.phase(LifePhase::Reading)
    }
    /// A change of phase.
    pub fn phase(&mut self, phase: LifePhase) -> std::io::Result<()> {
        self.lines(&format!("phase = {phase}\n"))
    }
    /// A pull began at this position; the first one is written.
    pub fn first(&mut self, position: u64) -> std::io::Result<()> {
        if std::mem::replace(&mut self.first, true) {
            return Ok(());
        }
        self.lines(&format!("first = {position}\n"))
    }
    /// The position reached.
    pub fn reached(&mut self, position: u64) -> std::io::Result<()> {
        self.lines(&format!("reached = {position}\n"))
    }
    /// The run ended in order, at the barrier it was given or at `position`, the end of the stream.
    pub fn ended(&mut self, report: &RunReport, position: u64) -> std::io::Result<()> {
        let end = if let StopReason::StopAtEpoch(epoch) = report.stop { format!("stopped = {epoch}") } else { format!("ended = {position}") };
        self.lines(&format!("{end}\nrecords = {}\n", report.records_in))
    }
}

/// A SHA-256.
pub type Sha = [u8; 32];

/// What a life record says, read back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LifeText {
    /// `rules`.
    pub rules: u32,
    /// `restored`, `None` when the restore did not end: epoch and position.
    pub restored: Option<(u64, u64)>,
    /// `table`.
    pub table: Option<Sha>,
    /// `first`, `None` when it read no record.
    pub first: Option<u64>,
    /// The last `phase`.
    pub phase: Option<LifePhase>,
    /// The epoch of the last commit that closed.
    pub committed: Option<u64>,
    /// The last `reached`.
    pub reached: Option<u64>,
    /// Whether the record ends with `reached`, as it does only where a kill followed.
    pub cut: bool,
    /// `stopped`.
    pub stopped: Option<u64>,
    /// `ended`.
    pub ended: Option<u64>,
    /// `records`.
    pub records: Option<u64>,
}

impl LifeText {
    /// Reads the text; `None` for one that no life writes.
    pub fn parse(text: &str) -> Option<LifeText> {
        let mut read = LifeText::default();
        let mut phase_before = None;
        for (n, line) in text.strip_suffix('\n')?.split('\n').enumerate() {
            let (name, value) = line.split_once(" = ")?;
            read.cut = name == "reached";
            match name {
                "rules" if n == 0 => read.rules = decimal(value)?,
                _ if n == 0 => return None,
                "phase" => {
                    if let (Some(LifePhase::Commit(epoch)), "reading") = (phase_before, value) {
                        read.committed = Some(epoch);
                    }
                    phase_before = Some(phase(value)?);
                    read.phase = phase_before;
                }
                "restored" => {
                    let (epoch, position) = value.split_once(' ')?;
                    read.restored = Some((decimal(epoch)?, decimal(position)?));
                }
                "table" => read.table = Some(unhex(value)?.try_into().ok()?),
                "first" => read.first = Some(decimal(value)?),
                "reached" => read.reached = Some(decimal(value)?),
                "stopped" => read.stopped = Some(decimal(value)?),
                "ended" => read.ended = Some(decimal(value)?),
                "records" => read.records = Some(decimal(value)?),
                _ => return None,
            }
        }
        Some(read)
    }
    /// The position behind the last record the life is known to have read.
    pub fn read_up_to(&self) -> u64 {
        let counted = self.first.zip(self.records).map(|(first, records)| first.saturating_add(records));
        counted.or(self.reached).unwrap_or(0)
    }
}

fn phase(text: &str) -> Option<LifePhase> {
    match text.split_once(' ') {
        None => (text == "reading").then_some(LifePhase::Reading),
        Some(("commit", epoch)) => Some(LifePhase::Commit(decimal(epoch)?)),
        Some(("restore", epoch)) => Some(LifePhase::Restore(decimal(epoch)?)),
        Some(_) => None,
    }
}
