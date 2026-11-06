//! The record stream an adapter yields (`ingress-design.md` §2.6, §3.1, §3.5, §3.6, §4.2, §5, §7):
//! one engine over a source of units, shared by `JsonlSource` and `ParquetSource`.
use crate::error::{io_err, nc_err};
use crate::eval::{evaluate, Domain, Eval, InternView, Reject};
use crate::json::{parse_unit, ParseFail, J};
use crate::mapping::Mapping;
use crate::storage::{OpenMode, Storage};
use crate::ticket::CoatTicket;
use nc_abi::{bytemuck::Zeroable, status, WireRecord, NC_RECFLAG_CRC_PRESENT};
use nc_core::NcError;
use std::collections::HashMap;
use std::path::PathBuf;

/// Sidecar paths and barrier options of an adapter (`ingress-design.md` §3.1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IngressConfig {
    /// `slab.bin`: required when the mapping coat-checks, refused otherwise.
    pub slab: Option<PathBuf>,
    /// `interner.bin`: required when the mapping interns, refused otherwise.
    pub interner: Option<PathBuf>,
    /// `rejects.jsonl`: rejected units are only counted when absent.
    pub rejects: Option<PathBuf>,
    /// A CHECKPOINT after every `N` data records.
    pub barrier_every: Option<u64>,
    /// A CHECKPOINT once the accepted units' bytes since the last one reach `B`.
    pub barrier_bytes: Option<u64>,
}

/// Counters of an adapter since it opened (or since its last rewind to the source start).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IngestStats {
    /// Non-blank source units read.
    pub units_in: u64,
    /// Data records yielded.
    pub records_out: u64,
    /// Rejected units.
    pub rejects: u64,
    /// CHECKPOINT and END_OF_STREAM records yielded.
    pub records_control: u64,
    /// The slab's length.
    pub slab_bytes: u64,
    /// Interner ids assigned.
    pub interned: u64,
}

/// One source unit.
pub(crate) enum Unit {
    /// An empty or whitespace-only JSONL line.
    Blank,
    /// A JSONL line without its terminator (and without a leading byte-order mark); `raw_len`
    /// counts the bytes as read, terminator and byte-order mark included.
    Json { bytes: Vec<u8>, raw_len: u64 },
    /// A Parquet row as canonical JSON, or the reason it has none.
    Row { value: Result<J, &'static str>, canonical: Vec<u8> },
}

/// A source of units in source-index order.
pub(crate) trait Units: Send {
    /// The next unit; `None` at the end of the source.
    fn next_unit(&mut self) -> Result<Option<Unit>, NcError>;
    /// Restarts at source index 0; `NC-E-INPUT-MISMATCH` when the source cannot be re-read.
    fn rewind(&mut self) -> Result<(), NcError>;
    /// True when `rewind` can succeed.
    fn rewindable(&self) -> bool;
    /// The number of decoded rows held in memory (Parquet: the current row group's).
    fn buffered_units(&self) -> usize {
        0
    }
}

/// Everything a position re-derives from the source (`ingress-design.md` §7).
#[derive(Default)]
struct Derived {
    /// The record index the next pull returns.
    pos: u64,
    /// The source index of the next unit.
    source_index: u64,
    /// Data records yielded (the next `sequence: auto` value).
    data: u64,
    /// CHECKPOINTs yielded.
    epoch: u64,
    since_records: u64,
    since_bytes: u64,
    last_ts: u64,
    /// `S`: the slab length.
    slab_len: u64,
    intern_table: HashMap<Vec<u8>, u32>,
    /// The interner file's bytes as derived (`I` is their length).
    intern_bytes: Vec<u8>,
    /// Bytes of every reject line so far.
    rejects_len: u64,
    /// `J`: bytes of the reject lines before the last data record.
    rejects_at_last_data: u64,
    pending_checkpoint: bool,
    eos: bool,
    stats: IngestStats,
}

/// An open sidecar and the length the adapter has written to it.
struct SideFile<F> {
    path: PathBuf,
    file: F,
    len: u64,
}

struct Sidecars<F> {
    slab: Option<SideFile<F>>,
    interner: Option<SideFile<F>>,
    rejects: Option<SideFile<F>>,
}

pub(crate) struct Engine<S: Storage> {
    m: Mapping,
    cfg: IngressConfig,
    units: Box<dyn Units>,
    storage: S,
    st: Derived,
    /// `Some` once `restore_sidecar` has succeeded: from then on every record appends.
    files: Option<Sidecars<S::File>>,
    restored: bool,
    stdin: bool,
}

fn mismatch(detail: impl Into<String>) -> NcError {
    nc_err("NC-E-INPUT-MISMATCH", detail)
}

fn invariant(detail: impl Into<String>) -> NcError {
    nc_err("NC-E-INVARIANT", detail)
}

/// `{"source_index":N,"reason":R,"target":T}` and `\n` (`NC-INGRESS-REJ-001`).
fn reject_line(source_index: u64, r: &Reject) -> Vec<u8> {
    let target = match &r.target {
        Some(t) => serde_json::to_string(t).expect("a string serializes"),
        None => "null".to_string(),
    };
    format!("{{\"source_index\":{source_index},\"reason\":\"{}\",\"target\":{target}}}\n", r.reason).into_bytes()
}

fn control(status_flag: u8, sequence_id: u64, timestamp_ns: u64) -> WireRecord {
    let mut r = WireRecord::zeroed();
    r.status_flag = status_flag;
    r.sequence_id = sequence_id;
    r.timestamp_ns = timestamp_ns;
    r
}

impl<S: Storage> Engine<S> {
    /// Checks the configuration against the mapping (`NC-E-USAGE`).
    pub fn new(m: Mapping, cfg: IngressConfig, units: Box<dyn Units>, storage: S, stdin: bool) -> Result<Engine<S>, NcError> {
        let usage = |d: &str| nc_err("NC-E-USAGE", d.to_string());
        match (m.coat_check(), cfg.slab.is_some()) {
            (true, false) => return Err(usage("the mapping coat-checks but no slab path is configured")),
            (false, true) => return Err(usage("a slab path is configured but the mapping does not coat-check")),
            _ => {}
        }
        match (m.interns(), cfg.interner.is_some()) {
            (true, false) => return Err(usage("the mapping interns but no interner path is configured")),
            (false, true) => return Err(usage("an interner path is configured but the mapping does not intern")),
            _ => {}
        }
        if cfg.barrier_every == Some(0) || cfg.barrier_bytes == Some(0) {
            return Err(usage("barrier_every and barrier_bytes must be at least 1"));
        }
        Ok(Engine { m, cfg, units, storage, st: Derived::default(), files: None, restored: false, stdin })
    }

    pub fn stats(&self) -> IngestStats {
        IngestStats { slab_bytes: self.st.slab_len, ..self.st.stats }
    }

    pub fn buffered_units(&self) -> usize {
        self.units.buffered_units()
    }

    fn write_side(storage: &mut S, f: &mut Option<SideFile<S::File>>, bytes: &[u8]) -> Result<(), NcError> {
        if let Some(f) = f {
            storage.write_at(&mut f.file, f.len, bytes).map_err(|e| io_err(f.path.display(), e))?;
            f.len += bytes.len() as u64;
        }
        Ok(())
    }

    /// Makes every sidecar written so far durable.
    pub fn sync(&mut self) -> Result<(), NcError> {
        if let Some(files) = &mut self.files {
            for f in [&mut files.slab, &mut files.interner, &mut files.rejects].into_iter().flatten() {
                self.storage.sync_data(&mut f.file).map_err(|e| io_err(f.path.display(), e))?;
            }
        }
        Ok(())
    }

    fn reject(&mut self, source_index: u64, r: &Reject) -> Result<(), NcError> {
        self.st.stats.rejects += 1;
        if self.cfg.rejects.is_some() {
            let line = reject_line(source_index, r);
            self.st.rejects_len += line.len() as u64;
            if let Some(files) = &mut self.files {
                Self::write_side(&mut self.storage, &mut files.rejects, &line)?;
            }
        }
        Ok(())
    }

    fn accept(&mut self, ev: Eval, blob: &[u8], unit_bytes: u64) -> Result<WireRecord, NcError> {
        let st = &mut self.st;
        let domain_id = match ev.domain {
            Domain::Value(d) => d,
            Domain::New(input) => {
                let id = st.intern_table.len() as u32;
                let mut entry = Vec::with_capacity(20 + input.len());
                entry.extend_from_slice(&id.to_le_bytes());
                entry.extend_from_slice(&st.pos.to_le_bytes());
                entry.extend_from_slice(&(input.len() as u32).to_le_bytes());
                entry.extend_from_slice(&input);
                let crc = crc32fast::hash(&entry);
                entry.extend_from_slice(&crc.to_le_bytes());
                if let Some(files) = &mut self.files {
                    Self::write_side(&mut self.storage, &mut files.interner, &entry)?;
                }
                st.intern_bytes.extend_from_slice(&entry);
                st.intern_table.insert(input, id);
                st.stats.interned += 1;
                id
            }
        };
        let mut rec = WireRecord::zeroed();
        rec.sequence_id = ev.sequence_id.unwrap_or(st.data);
        rec.timestamp_ns = ev.timestamp_ns;
        rec.domain_id = domain_id;
        rec.category_code = ev.category_code;
        rec.status_flag = status::NORMAL;
        rec.layout_id = self.m.layout_id();
        rec.primary_value = ev.primary_value;
        rec.secondary_value = ev.secondary_value;
        rec.record_flags = NC_RECFLAG_CRC_PRESENT;
        rec.payload = ev.payload;
        if self.m.coat_check() {
            let ticket = CoatTicket { slab_offset: st.slab_len, slab_len: blob.len() as u32, slab_crc32: crc32fast::hash(blob) };
            ticket.write(&mut rec);
            if let Some(files) = &mut self.files {
                Self::write_side(&mut self.storage, &mut files.slab, blob)?;
            }
            st.slab_len += blob.len() as u64;
        }
        rec.record_crc32 = nc_abi::record_crc32(&rec);
        st.data += 1;
        st.stats.records_out += 1;
        st.last_ts = rec.timestamp_ns;
        st.rejects_at_last_data = st.rejects_len;
        st.since_records += 1;
        st.since_bytes = st.since_bytes.saturating_add(unit_bytes);
        let due = self.cfg.barrier_every.is_some_and(|n| st.since_records >= n) || self.cfg.barrier_bytes.is_some_and(|b| st.since_bytes >= b);
        if due {
            st.pending_checkpoint = true;
            st.since_records = 0;
            st.since_bytes = 0;
        }
        Ok(rec)
    }

    /// The record at the current position; `None` after END_OF_STREAM.
    fn next_record(&mut self) -> Result<Option<WireRecord>, NcError> {
        if self.st.pending_checkpoint {
            self.st.pending_checkpoint = false;
            self.st.epoch += 1;
            self.st.stats.records_control += 1;
            return Ok(Some(control(status::CHECKPOINT, self.st.epoch, self.st.last_ts)));
        }
        if self.st.eos {
            return Ok(None);
        }
        loop {
            let Some(unit) = self.units.next_unit()? else {
                self.st.eos = true;
                self.st.stats.records_control += 1;
                return Ok(Some(control(status::END_OF_STREAM, 0, self.st.last_ts)));
            };
            let source_index = self.st.source_index;
            self.st.source_index += 1;
            let (obj, blob, unit_bytes) = match unit {
                Unit::Blank => continue,
                Unit::Json { bytes, raw_len } => {
                    let obj = parse_unit(&bytes).map_err(|f| {
                        Reject::unit(match f {
                            ParseFail::InvalidJson => "invalid_json",
                            ParseFail::NotAnObject => "not_an_object",
                        })
                    });
                    (obj, bytes, raw_len)
                }
                Unit::Row { value, canonical } => {
                    let n = canonical.len() as u64;
                    (value.map_err(Reject::unit), canonical, n)
                }
            };
            self.st.stats.units_in += 1;
            let capacity = self.m.slot_count().unwrap_or(0);
            let view = InternView { table: &self.st.intern_table, assigned: self.st.intern_table.len() as u64, capacity };
            match obj.and_then(|o| evaluate(&self.m, &o, &view, blob.len() as u64)) {
                Ok(ev) => return self.accept(ev, &blob, unit_bytes).map(Some),
                Err(r) => self.reject(source_index, &r)?,
            }
        }
    }

    // @spec NC-INGRESS-BAR-001, NC-INGRESS-BAR-002, NC-INGRESS-BAR-003, NC-INGRESS-BAR-004, NC-INGRESS-BAR-005, NC-INGRESS-BAR-006, NC-INGRESS-MAP-010, NC-INGRESS-MAP-011, NC-INGRESS-MAP-012, NC-INGRESS-REC-001, NC-INGRESS-REC-002, NC-INGRESS-REJ-001, NC-INGRESS-REJ-002, NC-INGRESS-COAT-001, NC-INGRESS-COAT-002, NC-INGRESS-COAT-003, NC-INGRESS-HASH-005, NC-INGRESS-HASH-006, NC-INGRESS-HASH-007
    pub fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let mut n = 0;
        while n < buf.len() {
            let Some(r) = self.next_record()? else { break };
            buf[n] = r;
            n += 1;
            self.st.pos += 1;
            if r.status_flag == status::CHECKPOINT || r.status_flag == status::END_OF_STREAM {
                self.sync()?;
            }
            if r.status_flag == status::CHECKPOINT {
                break;
            }
        }
        Ok(n)
    }

    // @spec NC-INGRESS-RST-001, NC-INGRESS-RST-002, NC-INGRESS-RST-003, NC-INGRESS-RST-008, NC-INGRESS-RST-009
    pub fn seek(&mut self, k: u64) -> Result<(), NcError> {
        if self.stdin && k > 0 {
            return Err(mismatch(format!("standard input cannot be positioned at record {k}")));
        }
        if self.restored {
            return Err(invariant("seek after restore_sidecar"));
        }
        if k < self.st.pos {
            if !self.units.rewindable() {
                return Err(mismatch(format!("the source cannot be re-read to reach record {k}")));
            }
            self.units.rewind()?;
            self.st = Derived::default();
        }
        while self.st.pos < k {
            if self.next_record()?.is_none() {
                return Err(mismatch(format!("record {k} is past the source's {} records", self.st.pos)));
            }
            self.st.pos += 1;
        }
        Ok(())
    }

    pub fn sidecar_offset(&self) -> u64 {
        self.st.slab_len
    }

    // @spec NC-INGRESS-RST-004, NC-INGRESS-RST-005, NC-INGRESS-RST-006, NC-INGRESS-RST-007, NC-INGRESS-RST-010, NC-INGRESS-COAT-005
    pub fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        if self.restored {
            return Err(invariant("restore_sidecar called twice"));
        }
        self.restored = true;
        let k = self.st.pos;
        if committed != self.st.slab_len {
            return Err(mismatch(format!("committed slab offset {committed} differs from the {} slab bytes of records 0..{k}", self.st.slab_len)));
        }
        let wanted = [
            (self.cfg.slab.clone(), self.st.slab_len),
            (self.cfg.interner.clone(), self.st.intern_bytes.len() as u64),
            (self.cfg.rejects.clone(), self.st.rejects_at_last_data),
        ];
        let mut existing = [false; 3];
        for (i, (path, want)) in wanted.iter().enumerate() {
            let Some(path) = path else { continue };
            existing[i] = self.storage.exists(path).map_err(|e| io_err(path.display(), e))?;
            let len = if existing[i] {
                let mut f = self.storage.open(path, OpenMode::Read).map_err(|e| io_err(path.display(), e))?;
                self.storage.len(&mut f).map_err(|e| io_err(path.display(), e))?
            } else {
                0
            };
            if len < *want {
                return Err(mismatch(format!("{} holds {len} bytes, position {k} needs {want}", path.display())));
            }
        }
        if let (Some(path), true) = (&self.cfg.interner, !self.st.intern_bytes.is_empty()) {
            let mut f = self.storage.open(path, OpenMode::Read).map_err(|e| io_err(path.display(), e))?;
            let mut buf = vec![0u8; self.st.intern_bytes.len()];
            self.storage.read_at(&mut f, 0, &mut buf).map_err(|e| io_err(path.display(), e))?;
            if buf != self.st.intern_bytes {
                return Err(mismatch(format!("{} differs from the interner derived for records 0..{k}", path.display())));
            }
        }
        let mut opened: [Option<SideFile<S::File>>; 3] = [None, None, None];
        for (i, (path, want)) in wanted.into_iter().enumerate() {
            let Some(path) = path else { continue };
            let mode = if existing[i] { OpenMode::ReadWrite } else { OpenMode::CreateTruncate };
            let mut file = self.storage.open(&path, mode).map_err(|e| io_err(path.display(), e))?;
            self.storage.set_len(&mut file, want).map_err(|e| io_err(path.display(), e))?;
            opened[i] = Some(SideFile { path, file, len: want });
        }
        let [slab, interner, rejects] = opened;
        self.files = Some(Sidecars { slab, interner, rejects });
        Ok(())
    }
}
