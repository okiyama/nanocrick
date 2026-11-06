//! `ClaimTicketEgress` (`ingress-design.md` §6): egress records back to their original objects.
use crate::error::{io_err, nc_err};
use crate::json::top_level_keys;
use crate::storage::{FsStorage, OpenMode, Storage};
use crate::ticket::CoatTicket;
use nc_abi::{bytemuck, status, WireRecord, NC_RECFLAG_CRC_PRESENT};
use nc_core::NcError;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

/// The committed image `--savepoint` reads risk flags from.
struct Image {
    epoch: u64,
    slot_count: u64,
    /// The whole validated file.
    bytes: Vec<u8>,
}

/// What `ClaimTicketEgress` made of one egress record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Claim {
    /// The alert line, `\n` included.
    Alert(Vec<u8>),
    /// The unclaimed reason.
    Unclaimed(&'static str),
}

/// Counters of one `process` call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EmitStats {
    /// Egress records read.
    pub records_in: u64,
    /// Alert lines written.
    pub alerts_out: u64,
    /// Unclaimed records.
    pub unclaimed: u64,
}

/// Reads tickets' blobs from `slab.bin` and writes the alert or unclaimed line of each egress record.
pub struct ClaimTicketEgress<S: Storage = FsStorage> {
    storage: S,
    slab_path: PathBuf,
    slab: S::File,
    slab_len: u64,
    image: Option<Image>,
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

/// Selects the valid image of `base.a` / `base.b` with the greatest epoch, reading only
/// (state LLD §6 steps 3–5): `NC-E-INPUT-MISSING` when neither exists, `NC-E-SAVEPOINT-INVALID`
/// when none is valid, `NC-E-SAVEPOINT-CONFIG` when its profile is neither 1 nor 3.
fn select_image(base: &Path) -> Result<Image, NcError> {
    let mut exists = false;
    let mut best: Option<(nc_abi::SavepointHeader, Vec<u8>)> = None;
    for suffix in [".a", ".b"] {
        let mut p = base.as_os_str().to_owned();
        p.push(suffix);
        let p = PathBuf::from(p);
        let bytes = match std::fs::read(&p) {
            Ok(b) => b,
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(io_err(p.display(), e)),
        };
        exists = true;
        if let Ok(h) = nc_core::savepoint::validate_bytes(&bytes) {
            match &best {
                Some((b, _)) if b.epoch_id == h.epoch_id => {
                    return Err(nc_err("NC-E-INVARIANT", format!("{}: .a and .b both hold epoch {}", base.display(), h.epoch_id)));
                }
                Some((b, _)) if b.epoch_id > h.epoch_id => {}
                _ => best = Some((h, bytes)),
            }
        }
    }
    if !exists {
        return Err(nc_err("NC-E-INPUT-MISSING", format!("{}: neither .a nor .b exists", base.display())));
    }
    let Some((h, bytes)) = best else {
        return Err(nc_err("NC-E-SAVEPOINT-INVALID", format!("{}: no valid savepoint in .a or .b", base.display())));
    };
    if h.profile_id != nc_abi::profile::ACCOUNT && h.profile_id != nc_abi::profile::ACCOUNT_WINDOWED {
        return Err(nc_err("NC-E-SAVEPOINT-CONFIG", format!("{}: profile {} carries no risk flags", base.display(), h.profile_id)));
    }
    Ok(Image { epoch: h.epoch_id, slot_count: h.slot_count, bytes })
}

impl ClaimTicketEgress<FsStorage> {
    /// Opens `slab` (and, with `savepoint`, the latest valid image of its A/B pair) on the file system.
    pub fn open(slab: &Path, savepoint: Option<&Path>) -> Result<Self, NcError> {
        ClaimTicketEgress::open_with_storage(slab, savepoint, FsStorage)
    }
}

impl<S: Storage> ClaimTicketEgress<S> {
    /// Opens `slab` through `storage` (`NC-E-INPUT-MISSING` when absent) and, with `savepoint`,
    /// selects its image as `NC-INGRESS-EGRESS-007` requires.
    // @spec NC-INGRESS-EGRESS-009, NC-INGRESS-EGRESS-011
    pub fn open_with_storage(slab: &Path, savepoint: Option<&Path>, mut storage: S) -> Result<Self, NcError> {
        let mut file = storage.open(slab, OpenMode::Read).map_err(|e| match e.kind() {
            ErrorKind::NotFound => nc_err("NC-E-INPUT-MISSING", format!("{}: {e}", slab.display())),
            _ => io_err(slab.display(), e),
        })?;
        let slab_len = storage.len(&mut file).map_err(|e| io_err(slab.display(), e))?;
        let image = savepoint.map(select_image).transpose()?;
        Ok(ClaimTicketEgress { storage, slab_path: slab.to_path_buf(), slab: file, slab_len, image })
    }

    /// The `"nanocrick"` member's object (`NC-INGRESS-EGRESS-005`, `NC-INGRESS-EGRESS-007`).
    fn enrichment(&self, rec: &WireRecord) -> String {
        let mut s = format!(
            "{{\"sequence_id\":{},\"timestamp_ns\":{},\"domain_id\":{},\"category_code\":{},\"primary_value\":{},\"secondary_value\":{}",
            rec.sequence_id, rec.timestamp_ns, rec.domain_id, rec.category_code, rec.primary_value, rec.secondary_value
        );
        if let Some(img) = &self.image {
            let at = nc_abi::NC_SAVEPOINT_HEADER_PAGE + rec.domain_id as usize * 64 + 32;
            let f = &img.bytes[at..at + 3];
            s.push_str(&format!(",\"epoch\":{},\"risk_flags\":[{},{},{}]", img.epoch, f[0], f[1], f[2]));
        }
        s.push('}');
        s
    }

    /// Claims one egress record: the checks of `NC-INGRESS-EGRESS-002` (and `-008`) in order,
    /// then the alert line of `NC-INGRESS-EGRESS-004`.
    // @spec NC-INGRESS-COAT-005, NC-INGRESS-EGRESS-002, NC-INGRESS-EGRESS-003, NC-INGRESS-EGRESS-004, NC-INGRESS-EGRESS-005, NC-INGRESS-EGRESS-007, NC-INGRESS-EGRESS-008
    pub fn claim(&mut self, rec: &WireRecord) -> Result<Claim, NcError> {
        use Claim::Unclaimed;
        if rec.status_flag != status::ALERT {
            return Ok(Unclaimed("not_alert"));
        }
        if rec.record_flags & NC_RECFLAG_CRC_PRESENT != 0 && nc_abi::record_crc32(rec) != rec.record_crc32 {
            return Ok(Unclaimed("record_crc_mismatch"));
        }
        let t = CoatTicket::read(rec);
        if t.slab_len == 0 {
            return Ok(Unclaimed("empty_ticket"));
        }
        if t.slab_offset.checked_add(t.slab_len as u64).is_none_or(|end| end > self.slab_len) {
            return Ok(Unclaimed("ticket_out_of_range"));
        }
        let mut blob = vec![0u8; t.slab_len as usize];
        self.storage.read_at(&mut self.slab, t.slab_offset, &mut blob).map_err(|e| io_err(self.slab_path.display(), e))?;
        if crc32fast::hash(&blob) != t.slab_crc32 {
            return Ok(Unclaimed("blob_crc_mismatch"));
        }
        let end = blob.iter().rposition(|&b| !is_ws(b)).map_or(0, |i| i + 1);
        if end == 0 || blob[end - 1] != b'}' {
            return Ok(Unclaimed("blob_not_object"));
        }
        if top_level_keys(&blob).is_some_and(|keys| keys.iter().any(|k| k == "nanocrick")) {
            return Ok(Unclaimed("reserved_key"));
        }
        if let Some(img) = &self.image {
            if rec.domain_id as u64 >= img.slot_count {
                return Ok(Unclaimed("domain_out_of_range"));
            }
        }
        let h = &blob[..end - 1];
        let inner_start = h.iter().position(|&b| !is_ws(b));
        let inner_end = h.iter().rposition(|&b| !is_ws(b));
        let empty = matches!((inner_start, inner_end), (Some(a), Some(b)) if a == b && h[a] == b'{');
        let enrichment = self.enrichment(rec);
        let mut line = Vec::with_capacity(h.len() + enrichment.len() + 16);
        if empty {
            line.extend_from_slice(b"{\"nanocrick\":");
        } else {
            line.extend_from_slice(h);
            line.extend_from_slice(b",\"nanocrick\":");
        }
        line.extend_from_slice(enrichment.as_bytes());
        line.extend_from_slice(b"}\n");
        Ok(Claim::Alert(line))
    }

    /// Processes `egress` front to back, one line per record to `alerts` or `unclaimed`
    /// (counted only when `None`). `NC-E-INPUT-TRUNCATED` before any output when its length is
    /// not a multiple of 128.
    // @spec NC-INGRESS-EGRESS-001, NC-INGRESS-EGRESS-006, NC-INGRESS-EGRESS-010
    pub fn process(&mut self, egress: &Path, alerts: &mut dyn Write, mut unclaimed: Option<&mut dyn Write>) -> Result<EmitStats, NcError> {
        let mut f = std::fs::File::open(egress).map_err(|e| match e.kind() {
            ErrorKind::NotFound => nc_err("NC-E-INPUT-MISSING", format!("{}: {e}", egress.display())),
            _ => io_err(egress.display(), e),
        })?;
        let len = f.metadata().map_err(|e| io_err(egress.display(), e))?.len();
        if len % 128 != 0 {
            return Err(nc_err("NC-E-INPUT-TRUNCATED", format!("{}: {len} bytes is not a multiple of 128", egress.display())));
        }
        let mut stats = EmitStats::default();
        let mut buf = std::io::BufReader::with_capacity(1 << 20, &mut f);
        let mut rec = <WireRecord as bytemuck::Zeroable>::zeroed();
        for i in 0..len / 128 {
            buf.read_exact(bytemuck::bytes_of_mut(&mut rec)).map_err(|e| io_err(egress.display(), e))?;
            stats.records_in += 1;
            match self.claim(&rec)? {
                Claim::Alert(line) => {
                    alerts.write_all(&line).map_err(|e| io_err("alerts output", e))?;
                    stats.alerts_out += 1;
                }
                Claim::Unclaimed(reason) => {
                    stats.unclaimed += 1;
                    if let Some(u) = unclaimed.as_mut() {
                        let line = format!("{{\"egress_index\":{i},\"reason\":\"{reason}\",\"sequence_id\":{},\"domain_id\":{}}}\n", rec.sequence_id, rec.domain_id);
                        u.write_all(line.as_bytes()).map_err(|e| io_err("unclaimed output", e))?;
                    }
                }
            }
        }
        Ok(stats)
    }
}
