use crate::model::GOLDEN;
use nc_abi::{bytemuck, TubulinDimerState};
use nc_core::savepoint::{CommitHeader, Expect, Store};
use nc_core::state::StateTable;
use std::path::{Path, PathBuf};

/// Number of baseline MD frames (design §8).
pub const FRAME_COUNT: u32 = 3100;
/// `frame_index` of the ordered 1JFF geometry.
pub const FRAME_ORDERED: u32 = 0xFFFF_FFFF;
/// Profile id of `TubulinDimerSlot` (`NC_PROFILE_TUBULIN_DIMER`).
pub const PROFILE_TUBULIN_DIMER: u16 = 4;
/// Dimer stride of the realization streams (`r·1300 + d`, design §5a).
const STREAM_STRIDE: u64 = 1300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotError {
    FrameIndex,
    SitePresent,
    DimerFlags,
    Reserved,
}

/// Validates one profile-4 slot (design §8); callers reject the slot before building geometry.
// @spec NC-GYM-QUGB-014
pub fn validate_slot(s: &TubulinDimerState) -> Result<(), SlotError> {
    if s.frame_index >= FRAME_COUNT && s.frame_index != FRAME_ORDERED {
        return Err(SlotError::FrameIndex);
    }
    if s.site_present.iter().any(|&b| b > 1) {
        return Err(SlotError::SitePresent);
    }
    if s.dimer_flags & !1 != 0 {
        return Err(SlotError::DimerFlags);
    }
    if s._reserved.iter().any(|&b| b != 0) {
        return Err(SlotError::Reserved);
    }
    Ok(())
}

fn stream(master: u64, r: u64, d: u64, k: u64) -> u64 {
    nc_datagen::splitmix64_once(master.wrapping_add(GOLDEN.wrapping_mul((3u64.wrapping_mul(r.wrapping_mul(STREAM_STRIDE).wrapping_add(d))).wrapping_add(k))))
}

/// `(frame_index, disorder_seed)` for realization `r`, dimer `d` (design §5a).
// @spec NC-GYM-QUGB-015
pub fn derive(master: u64, r: u64, d: u64) -> (u32, u64) {
    ((stream(master, r, d, 1) % FRAME_COUNT as u64) as u32, stream(master, r, d, 2))
}

/// Which of the `13·s` dimers carry the added tryptophan, for fraction `f`: the
/// `K = ⌊f·13·s + 1/2⌋` dimers with the smallest stream-3 keys, ties to smaller `d`.
// @spec NC-GYM-QUGB-018
pub fn modified(master: u64, r: u64, spirals: usize, f: f64) -> Vec<bool> {
    let n = 13 * spirals;
    let k = ((f * n as f64) + 0.5).floor() as usize;
    let mut keys: Vec<(u64, usize)> = (0..n).map(|d| (stream(master, r, d as u64, 3), d)).collect();
    keys.sort_unstable();
    let mut out = vec![false; n];
    for &(_, d) in keys.iter().take(k) {
        out[d] = true;
    }
    out
}

/// Master seed for a target key from `reference/seeds.toml` (`"KEY" = "0x…"` lines).
// @spec NC-GYM-QUGB-015
pub fn master_seed(seeds_toml: &Path, key: &str) -> Result<u64, String> {
    let text = std::fs::read_to_string(seeds_toml).map_err(|e| format!("{}: {e}", seeds_toml.display()))?;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = toml_pair(line) else {
            return Err(format!("{}: bad line {line:?}", seeds_toml.display()));
        };
        if k != key {
            continue;
        }
        let hex = v.strip_prefix("0x").ok_or_else(|| format!("{}: {key} is not a 0x hex string", seeds_toml.display()))?;
        return u64::from_str_radix(hex, 16).map_err(|e| format!("{}: {key}: {e}", seeds_toml.display()));
    }
    Err(format!("{}: no seed for {key}", seeds_toml.display()))
}

/// Splits a `key = value` line whose key may be a quoted string containing `=`; quotes
/// are stripped from both sides.
pub(crate) fn toml_pair(line: &str) -> Option<(&str, &str)> {
    let (k, rest) = if let Some(q) = line.strip_prefix('"') {
        let end = q.find('"')?;
        (&q[..end], q[end + 1..].trim_start().strip_prefix('=')?)
    } else {
        let (k, v) = line.split_once('=')?;
        (k.trim(), v)
    };
    Some((k, rest.trim().trim_matches('"')))
}

fn suffixed(base: &Path, suffix: &str) -> PathBuf {
    let mut s = base.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}

/// Writes the slots as a profile-4 savepoint at base path `base` with `epoch_id` (every
/// stream cursor and `barrier_timestamp_ns` 0). Any earlier `B.a`/`B.b` at that base is
/// removed first, so the write is a fresh creation and never a restore.
// @spec NC-GYM-QUGB-005, NC-GYM-QUGB-015
pub fn write_savepoint(base: &Path, slots: &[TubulinDimerState], epoch_id: u64) -> Result<(), String> {
    if slots.is_empty() {
        return Err("a savepoint needs at least one slot".into());
    }
    for (d, s) in slots.iter().enumerate() {
        validate_slot(s).map_err(|e| format!("dimer {d}: invalid slot ({e:?})"))?;
    }
    if let Some(dir) = base.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    for suffix in [".a", ".b"] {
        let p = suffixed(base, suffix);
        match std::fs::remove_file(&p) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{}: {e}", p.display())),
        }
    }
    let n = slots.len() as u64;
    let state = StateTable::new(n);
    let (mut store, restored) = Store::open(base, &Expect { slot_count: n, profile_id: PROFILE_TUBULIN_DIMER }, &state).map_err(|e| format!("{e:?}"))?;
    if restored.is_some() {
        return Err(format!("{}: unexpected existing savepoint", base.display()));
    }
    for (d, s) in slots.iter().enumerate() {
        let bytes: [u8; 64] = bytemuck::cast(*s);
        state.write_slot(d as u32, &bytes);
    }
    store
        .commit(&state, &CommitHeader { epoch_id, ingress_record_offset: 0, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: 0 })
        .map_err(|e| format!("{e:?}"))?;
    Ok(())
}

/// Reads slots back from a `savepoint export` file (validated, profile 4).
// @spec NC-GYM-QUGB-015
pub fn read_export(file: &Path) -> Result<Vec<TubulinDimerState>, String> {
    let h = nc_core::savepoint::verify(file).map_err(|e| format!("{e:?}"))?;
    if h.profile_id != PROFILE_TUBULIN_DIMER {
        return Err(format!("{}: profile {} is not {PROFILE_TUBULIN_DIMER}", file.display(), h.profile_id));
    }
    let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let slots = &bytes[4096..4096 + h.slot_count as usize * 64];
    Ok(slots.as_chunks::<64>().0.iter().map(|c| bytemuck::pod_read_unaligned::<TubulinDimerState>(c)).collect())
}

/// Writes `slots` at `base`, exports it to `base.export`, and requires the configuration
/// rebuilt from the export to equal the slots (design §8).
// @spec NC-GYM-QUGB-015
pub fn archive(base: &Path, slots: &[TubulinDimerState], epoch_id: u64) -> Result<PathBuf, String> {
    write_savepoint(base, slots, epoch_id)?;
    let export = suffixed(base, ".export");
    let h = nc_core::savepoint::export(base, &export).map_err(|e| format!("{e:?}"))?;
    if (h.profile_id, h.epoch_id, h.slot_count) != (PROFILE_TUBULIN_DIMER, epoch_id, slots.len() as u64) || (h.ingress_record_offset, h.egress_record_offset, h.dlq_record_offset, h.barrier_timestamp_ns) != (0, 0, 0, 0) {
        return Err(format!("{}: export header does not match the written configuration", export.display()));
    }
    if read_export(&export)? != slots {
        return Err(format!("{}: configuration rebuilt from the export differs from the slots written", export.display()));
    }
    Ok(export)
}

/// A zeroed slot with all eight sites present.
pub fn slot(frame_index: u32, disorder_seed: u64) -> TubulinDimerState {
    let mut s: TubulinDimerState = bytemuck::Zeroable::zeroed();
    s.frame_index = frame_index;
    s.disorder_seed = disorder_seed;
    s.site_present = [1; 8];
    s
}

/// `<out>/<spec-id>/<variant>/p<p>-M<M>/r<r>/sp`: base path of a bulk-tube supercell savepoint
/// (design §8).
// @spec NC-GYM-QUGB-028
pub fn bulk_base(out: &Path, spec: &str, variant: &str, spirals: usize, copies: usize, r: u64) -> PathBuf {
    out.join(spec).join(variant).join(format!("p{spirals}-M{copies}")).join(format!("r{r}")).join("sp")
}
