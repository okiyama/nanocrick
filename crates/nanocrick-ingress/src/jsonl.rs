//! `JsonlSource` (`ingress-design.md` §3.2).
use crate::engine::{Engine, IngestStats, IngressConfig, Unit, Units};
use crate::error::{io_err, nc_err};
use crate::mapping::Mapping;
use crate::storage::{FsStorage, Storage};
use nc_abi::WireRecord;
use nc_core::pipeline::Source;
use nc_core::NcError;
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind};
use std::path::PathBuf;

/// Where a `JsonlSource` reads from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JsonlInput {
    /// A file, which a seek may re-read.
    File(PathBuf),
    /// Standard input, which supports position 0 only.
    Stdin,
}

struct JsonlUnits {
    input: JsonlInput,
    reader: Box<dyn BufRead + Send>,
    first: bool,
    done: bool,
}

fn open_reader(input: &JsonlInput) -> Result<Box<dyn BufRead + Send>, NcError> {
    Ok(match input {
        JsonlInput::Stdin => Box::new(BufReader::new(std::io::stdin())),
        JsonlInput::File(p) => {
            let f = File::open(p).map_err(|e| match e.kind() {
                ErrorKind::NotFound => nc_err("NC-E-INPUT-MISSING", format!("{}: {e}", p.display())),
                _ => io_err(p.display(), e),
            })?;
            if f.metadata().map_err(|e| io_err(p.display(), e))?.is_dir() {
                return Err(io_err(p.display(), std::io::Error::other("is a directory")));
            }
            Box::new(BufReader::with_capacity(1 << 20, f))
        }
    })
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

impl Units for JsonlUnits {
    // @spec NC-INGRESS-SRC-001, NC-INGRESS-SRC-002
    fn next_unit(&mut self) -> Result<Option<Unit>, NcError> {
        if self.done {
            return Ok(None);
        }
        let mut buf = Vec::new();
        let what = match &self.input {
            JsonlInput::File(p) => p.display().to_string(),
            JsonlInput::Stdin => "standard input".to_string(),
        };
        let n = self.reader.read_until(b'\n', &mut buf).map_err(|e| io_err(&what, e))?;
        if n == 0 {
            self.done = true;
            return Ok(None);
        }
        if buf.last() == Some(&b'\n') {
            buf.pop();
            if buf.last() == Some(&b'\r') {
                buf.pop();
            }
        }
        if std::mem::take(&mut self.first) && buf.starts_with(&[0xEF, 0xBB, 0xBF]) {
            buf.drain(..3);
        }
        if buf.iter().all(|&b| is_ws(b)) {
            return Ok(Some(Unit::Blank));
        }
        Ok(Some(Unit::Json { bytes: buf, raw_len: n as u64 }))
    }
    fn rewind(&mut self) -> Result<(), NcError> {
        if self.input == JsonlInput::Stdin {
            return Err(nc_err("NC-E-INPUT-MISMATCH", "standard input cannot be re-read"));
        }
        self.reader = open_reader(&self.input)?;
        self.first = true;
        self.done = false;
        Ok(())
    }
    fn rewindable(&self) -> bool {
        self.input != JsonlInput::Stdin
    }
}

/// A `Source` over JSON Lines: one record per accepted line, under a `Mapping`.
pub struct JsonlSource<S: Storage = FsStorage> {
    e: Engine<S>,
}

impl JsonlSource<FsStorage> {
    /// Opens `input` under `m` with sidecars on the file system (`FsStorage`).
    pub fn open(m: Mapping, input: JsonlInput, cfg: IngressConfig) -> Result<Self, NcError> {
        JsonlSource::open_with_storage(m, input, cfg, FsStorage)
    }
}

impl<S: Storage> JsonlSource<S> {
    /// Opens `input` under `m`, performing every sidecar operation through `storage`.
    /// `NC-E-USAGE` when the configuration's sidecars do not match the mapping,
    /// `NC-E-INPUT-MISSING` when the input file does not exist.
    pub fn open_with_storage(m: Mapping, input: JsonlInput, cfg: IngressConfig, storage: S) -> Result<Self, NcError> {
        let stdin = input == JsonlInput::Stdin;
        let units = JsonlUnits { reader: open_reader(&input)?, input, first: true, done: false };
        Ok(JsonlSource { e: Engine::new(m, cfg, Box::new(units), storage, stdin)? })
    }
    /// Counters since the source opened.
    pub fn stats(&self) -> IngestStats {
        self.e.stats()
    }
    /// The byte length of the slab covering every record returned so far (`0` without coat check).
    // @spec NC-INGRESS-BAR-007
    pub fn sidecar_offset(&self) -> u64 {
        self.e.sidecar_offset()
    }
    /// Checks `committed` and the sidecar files against the current position, then cuts every
    /// sidecar back to it; from then on every pull appends (`ingress-design.md` §7).
    pub fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.e.restore_sidecar(committed)
    }
    /// `fdatasync`s every sidecar written so far.
    pub fn sync_sidecars(&mut self) -> Result<(), NcError> {
        self.e.sync()
    }
}

impl<S: Storage + Send> Source for JsonlSource<S>
where
    S::File: Send,
{
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.e.pull(buf)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.e.seek(record_index)
    }
    // @spec NC-INGRESS-SRC-009
    fn len_records(&self) -> Option<u64> {
        None
    }
    // @spec NC-INGRESS-BAR-007
    fn sidecar_offset(&self) -> u64 {
        self.e.sidecar_offset()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.e.restore_sidecar(committed)
    }
}
