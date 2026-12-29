//! A/B Merkle savepoints (state-design §4–7).
#[cfg(feature = "fs")]
use crate::state::{page_count, DirtyBitmap};
use crate::state::{slot_region_len, StateTable};
#[cfg(feature = "fs")]
use crate::phases::{self, Phase};
#[cfg(feature = "fs")]
use crate::NcError;
use nc_abi::{bytemuck, crc32_iso_hdlc, SavepointHeader, NC_MERKLE_LEAF_PREFIX, NC_MERKLE_NODE_PREFIX, NC_SAVEPOINT_MAGIC};
use sha2::{Digest, Sha256};
#[cfg(feature = "fs")]
use std::fs::{File, OpenOptions};
#[cfg(feature = "fs")]
use std::io::{ErrorKind, Write};
#[cfg(feature = "fs")]
use std::os::unix::fs::FileExt;
#[cfg(feature = "fs")]
use std::path::{Component, Path, PathBuf};

const PAGE: u64 = 4096;
const CHUNK: u64 = 65536;
const LEAVES_PER_PAGE: u64 = PAGE / 32;

/// Crash-harness hook (conformance-design §6.2): when `NC_FAULT_POINT` names `point` and
/// `NC_FAULT_EPOCH` equals `epoch`, the process sends itself `SIGKILL`.
// @spec NC-DST-CONF-023
#[cfg(all(feature = "fs", feature = "fault-inject"))]
fn fault(point: &str, epoch: u64) {
    use std::sync::OnceLock;
    static SELECTED: OnceLock<Option<(String, u64)>> = OnceLock::new();
    let sel = SELECTED.get_or_init(|| {
        let p = std::env::var("NC_FAULT_POINT").ok()?;
        let e = std::env::var("NC_FAULT_EPOCH").ok()?.trim().parse().ok()?;
        Some((p, e))
    });
    if let Some((p, e)) = sel {
        if p == point && *e == epoch {
            let _ = std::process::Command::new("kill").args(["-9", &std::process::id().to_string()]).status();
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }
    }
}

/// Without the `fault-inject` feature the hook is empty and the env vars are ignored.
#[cfg(all(feature = "fs", not(feature = "fault-inject")))]
#[inline(always)]
fn fault(_point: &str, _epoch: u64) {}

fn align4096(n: u64) -> u64 {
    n.div_ceil(PAGE) * PAGE
}

/// Number of 64 KiB Merkle chunks of the slot region: `ceil(slot_count * 64 / 65536)`.
// @spec NC-CORE-STATE-010
pub fn chunk_count(slot_count: u64) -> u64 {
    (slot_count * 64).div_ceil(CHUNK)
}
/// Byte size of a savepoint file: header page, padded slot region and padded Merkle trailer.
// @spec NC-CORE-STATE-010
pub fn file_size(slot_count: u64) -> u64 {
    PAGE + align4096(slot_count * 64) + align4096(chunk_count(slot_count) * 32)
}
/// Offset of the Merkle trailer.
fn trailer_offset(slot_count: u64) -> u64 {
    PAGE + align4096(slot_count * 64)
}
/// SHA-256(0x00 || chunk).
// @spec NC-CORE-STATE-012
pub fn merkle_leaf(chunk: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update([NC_MERKLE_LEAF_PREFIX]);
    h.update(chunk);
    h.finalize().into()
}
/// Leaves of the unpadded slot region (`slot_count * 64` bytes).
// @spec NC-CORE-STATE-012
pub fn merkle_leaves(slots: &[u8]) -> Vec<[u8; 32]> {
    let all: Vec<u64> = (0..(slots.len() as u64).div_ceil(CHUNK)).collect();
    chunk_leaves(slots, &all, hashing_threads(all.len()))
}

/// Chunks of one block taken from the shared cursor of a hashing call.
const HASH_BLOCK: usize = 8;
/// A hashing call uses one thread per this many chunks at most.
const CHUNKS_PER_THREAD: usize = 16;
/// Most threads of one hashing call.
const MAX_HASH_THREADS: usize = 8;

/// Threads for hashing `chunks` chunks: `min(8, available cores, ceil(chunks / 16))`, and 1
/// without the `fs` feature (state-design §5, Hashing threads).
fn hashing_threads(chunks: usize) -> usize {
    #[cfg(feature = "fs")]
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    #[cfg(not(feature = "fs"))]
    let cores = 1;
    cores.min(MAX_HASH_THREADS).min(chunks.div_ceil(CHUNKS_PER_THREAD)).max(1)
}

/// `leaf[c]` for each chunk index `c` of `chunks`, in the order of `chunks`, hashed on `threads`
/// threads (the calling thread among them) that take blocks of 8 chunks from a shared cursor.
/// Every leaf depends on its chunk's bytes alone, so the result is the same for any `threads`.
fn chunk_leaves(slots: &[u8], chunks: &[u64], threads: usize) -> Vec<[u8; 32]> {
    let leaf = |c: u64| {
        let lo = (c * CHUNK) as usize;
        merkle_leaf(&slots[lo..(lo + CHUNK as usize).min(slots.len())])
    };
    let mut out = vec![[0u8; 32]; chunks.len()];
    let threads = threads.min(chunks.len().div_ceil(HASH_BLOCK));
    #[cfg(feature = "fs")]
    if threads > 1 {
        let blocks = std::sync::Mutex::new(out.chunks_mut(HASH_BLOCK).zip(chunks.chunks(HASH_BLOCK)));
        let work = || loop {
            let next = blocks.lock().unwrap_or_else(|e| e.into_inner()).next();
            let Some((o, cs)) = next else { break };
            for (o, &c) in o.iter_mut().zip(cs) {
                *o = leaf(c);
            }
        };
        std::thread::scope(|s| {
            // A thread the system refuses leaves its blocks to the others, the calling thread last.
            for _ in 1..threads {
                let _ = std::thread::Builder::new().spawn_scoped(s, work);
            }
            work();
        });
        return out;
    }
    let _ = threads;
    for (o, &c) in out.iter_mut().zip(chunks) {
        *o = leaf(c);
    }
    out
}
fn root_of(leaves: &[[u8; 32]]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update([NC_MERKLE_NODE_PREFIX]);
    for l in leaves {
        h.update(l);
    }
    h.finalize().into()
}
/// `SHA-256(0x01 || leaf[0] || ... || leaf[n-1])` over the unpadded slot region.
// @spec NC-CORE-STATE-013
pub fn merkle_root(slots: &[u8]) -> [u8; 32] {
    root_of(&merkle_leaves(slots))
}
/// CRC-32/ISO-HDLC over header bytes 0..123.
// @spec NC-CORE-STATE-014
pub fn header_crc32(h: &SavepointHeader) -> u32 {
    crc32_iso_hdlc(&bytemuck::bytes_of(h)[..124])
}

/// The first failing check of savepoint validation (state-design §6 step 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invalid {
    /// The file is shorter than the 4096-byte header page.
    TooShort,
    /// The magic bytes differ from `NC_SAVEPOINT_MAGIC`.
    Magic,
    /// The layout version is neither the runtime's nor one the migration registry can migrate from.
    LayoutVersion,
    /// `header_size` is not 128.
    HeaderSize,
    /// `slot_size` is not 64.
    SlotSize,
    /// `chunk_size` is not 65536.
    ChunkSize,
    /// `slot_count` is 0 or above 2^32.
    SlotCount,
    /// `chunk_count` differs from the count implied by `slot_count`.
    ChunkCount,
    /// Reserved header bytes 112..123 are not all zero.
    HeaderReserved,
    /// The header page bytes after the 128-byte header are not all zero.
    HeaderPadding,
    /// `header_crc32` does not match the CRC of header bytes 0..123.
    HeaderCrc,
    /// The file length differs from `file_size(slot_count)`.
    FileSize,
    /// The padding between the slot region and the Merkle trailer is not all zero.
    SlotTailPadding,
    /// The padding after the last Merkle leaf is not all zero.
    TrailerTailPadding,
    /// The stored Merkle leaf of this chunk index differs from the leaf computed over the slot bytes.
    Leaf(u64),
    /// `state_root` differs from the root computed over the leaves.
    Root,
}

/// One layout migration step: a pure function from a slot in layout `v` to the same slot in
/// layout `v + 1` (state-design §6, *Layout migration*). A plain `fn` captures nothing, so a
/// step reads only the slot it is given.
pub type SlotMigration = fn(&[u8; 64]) -> [u8; 64];

/// A layout migration registry: steps keyed by their source layout version.
#[derive(Clone, Default)]
pub struct Migrations {
    steps: Vec<(u16, SlotMigration)>,
}

impl Migrations {
    /// An empty registry: only the runtime's layout version is accepted.
    pub fn new() -> Migrations {
        Migrations::default()
    }
    /// Registers the step from layout `from` to `from + 1`, replacing any earlier one.
    pub fn step(mut self, from: u16, f: SlotMigration) -> Migrations {
        self.steps.retain(|(v, _)| *v != from);
        self.steps.push((from, f));
        self
    }
    fn get(&self, v: u16) -> Option<SlotMigration> {
        self.steps.iter().find(|(x, _)| *x == v).map(|(_, f)| *f)
    }
    /// True for the runtime's layout version, and for an older version from which the registry
    /// holds a step for every version up to the runtime's.
    fn accepts(&self, v: u16) -> bool {
        let l = nc_abi::NC_SAVEPOINT_LAYOUT_VERSION;
        v == l || (v < l && (v..l).all(|x| self.get(x).is_some()))
    }
    /// `slot` in layout `from`, passed through the steps `from, from + 1, …` up to the runtime's
    /// layout version.
    pub fn migrate_slot(&self, from: u16, slot: &[u8; 64]) -> [u8; 64] {
        let mut s = *slot;
        for v in from..nc_abi::NC_SAVEPOINT_LAYOUT_VERSION {
            s = self.get(v).expect("migration step registered")(&s);
        }
        s
    }
}

/// Validates a whole savepoint file image, reporting the first failing check.
// @spec NC-CORE-STATE-011, NC-CORE-STATE-031, NC-CORE-STATE-058
pub fn validate_bytes(file: &[u8]) -> Result<SavepointHeader, Invalid> {
    validate_with(file, &Migrations::new())
}

/// `validate_bytes`, accepting any layout version `migrations` can migrate from; the leaves and
/// root are always checked over the slot bytes as written.
fn validate_with(file: &[u8], migrations: &Migrations) -> Result<SavepointHeader, Invalid> {
    // 1. Header structure.
    if file.len() < PAGE as usize {
        return Err(Invalid::TooShort);
    }
    let h: SavepointHeader = bytemuck::pod_read_unaligned(&file[..128]);
    if h.magic != NC_SAVEPOINT_MAGIC {
        return Err(Invalid::Magic);
    }
    if !migrations.accepts(h.layout_version) {
        return Err(Invalid::LayoutVersion);
    }
    if h.header_size != 128 {
        return Err(Invalid::HeaderSize);
    }
    if h.slot_size != 64 {
        return Err(Invalid::SlotSize);
    }
    if h.chunk_size != CHUNK as u32 {
        return Err(Invalid::ChunkSize);
    }
    if h.slot_count == 0 || h.slot_count > 1u64 << 32 {
        return Err(Invalid::SlotCount);
    }
    if h.chunk_count as u64 != chunk_count(h.slot_count) {
        return Err(Invalid::ChunkCount);
    }
    // Bytes 104..111 hold `slab_write_offset`, which may hold any value (NC-CORE-STATE-058).
    if file[112..124].iter().any(|&b| b != 0) {
        return Err(Invalid::HeaderReserved);
    }
    if file[128..PAGE as usize].iter().any(|&b| b != 0) {
        return Err(Invalid::HeaderPadding);
    }
    // 2. Header CRC.
    if header_crc32(&h) != h.header_crc32 {
        return Err(Invalid::HeaderCrc);
    }
    // 3. File size and tail padding.
    if file.len() as u64 != file_size(h.slot_count) {
        return Err(Invalid::FileSize);
    }
    let slot_end = (PAGE + h.slot_count * 64) as usize;
    let trailer = trailer_offset(h.slot_count) as usize;
    if file[slot_end..trailer].iter().any(|&b| b != 0) {
        return Err(Invalid::SlotTailPadding);
    }
    let leaves_end = trailer + h.chunk_count as usize * 32;
    if file[leaves_end..].iter().any(|&b| b != 0) {
        return Err(Invalid::TrailerTailPadding);
    }
    // 4. Merkle leaves and root.
    let slots = &file[PAGE as usize..slot_end];
    let leaves = merkle_leaves(slots);
    for (i, leaf) in leaves.iter().enumerate() {
        let stored = &file[trailer + i * 32..trailer + i * 32 + 32];
        if leaf[..] != stored[..] {
            return Err(Invalid::Leaf(i as u64));
        }
    }
    if root_of(&leaves) != h.state_root {
        return Err(Invalid::Root);
    }
    Ok(h)
}

/// The 4096-byte header page of a savepoint file.
// @spec NC-CORE-STATE-053, NC-CORE-STATE-055
fn header_page(profile_id: u16, slot_count: u64, h: &CommitHeader, root: [u8; 32]) -> Vec<u8> {
    let mut sh: SavepointHeader = bytemuck::Zeroable::zeroed();
    sh.magic = NC_SAVEPOINT_MAGIC;
    sh.layout_version = nc_abi::NC_SAVEPOINT_LAYOUT_VERSION;
    sh.header_size = 128;
    sh.slot_size = 64;
    sh.profile_id = profile_id;
    sh.chunk_size = CHUNK as u32;
    sh.chunk_count = chunk_count(slot_count) as u32;
    sh.slot_count = slot_count;
    sh.epoch_id = h.epoch_id;
    sh.ingress_record_offset = h.ingress_record_offset;
    sh.egress_record_offset = h.egress_record_offset;
    sh.dlq_record_offset = h.dlq_record_offset;
    sh.state_root = root;
    sh.barrier_timestamp_ns = h.barrier_timestamp_ns;
    sh.slab_write_offset = h.slab_write_offset;
    sh.header_crc32 = header_crc32(&sh);
    let mut page = vec![0u8; PAGE as usize];
    page[..128].copy_from_slice(bytemuck::bytes_of(&sh));
    page
}

/// Trailer page `tp` built from `leaves`, zero-padded.
fn trailer_page(leaves: &[[u8; 32]], tp: u64) -> Vec<u8> {
    trailer_pages(leaves, tp, 1)
}

/// Trailer pages `tp .. tp + n` built from `leaves`, zero-padded.
fn trailer_pages(leaves: &[[u8; 32]], tp: u64, n: u64) -> Vec<u8> {
    let mut pages = vec![0u8; (n * PAGE) as usize];
    let lo = ((tp * LEAVES_PER_PAGE) as usize).min(leaves.len());
    let hi = (lo + (n * LEAVES_PER_PAGE) as usize).min(leaves.len());
    for (i, l) in leaves[lo..hi].iter().enumerate() {
        pages[i * 32..i * 32 + 32].copy_from_slice(l);
    }
    pages
}

/// Maximal runs `(first, count)` of consecutive values in ascending `items`.
#[cfg(feature = "fs")]
fn runs(items: impl IntoIterator<Item = u64>) -> Vec<(u64, u64)> {
    let mut v: Vec<(u64, u64)> = Vec::new();
    for x in items {
        match v.last_mut() {
            Some((first, n)) if *first + *n == x => *n += 1,
            _ => v.push((x, 1)),
        }
    }
    v
}

fn trailer_page_count(slot_count: u64) -> u64 {
    align4096(chunk_count(slot_count) * 32) / PAGE
}

/// The canonical savepoint image of `state` in memory: header page, slot region, Merkle trailer,
/// zero padding: the exact bytes a creation commit writes for the same table, profile and header.
// @spec NC-CORE-STATE-048
pub fn image(state: &StateTable, profile_id: u16, h: &CommitHeader) -> Vec<u8> {
    let slot_count = state.slot_count();
    let live = state.as_bytes();
    let leaves = merkle_leaves(&live[..(slot_count * 64) as usize]);
    let mut out = Vec::with_capacity(file_size(slot_count) as usize);
    out.extend_from_slice(&header_page(profile_id, slot_count, h, root_of(&leaves)));
    out.extend_from_slice(&live[..slot_region_len(slot_count) as usize]);
    for tp in 0..trailer_page_count(slot_count) {
        out.extend_from_slice(&trailer_page(&leaves, tp));
    }
    debug_assert_eq!(out.len() as u64, file_size(slot_count));
    out
}

#[cfg(feature = "fs")]
fn read_file(file: &Path) -> Result<Vec<u8>, NcError> {
    std::fs::read(file).map_err(|e| match e.kind() {
        ErrorKind::NotFound => NcError::new("NC-E-INPUT-MISSING", format!("{}: {e}", file.display())),
        _ => NcError::io(file.display(), e),
    })
}

#[cfg(feature = "fs")]
fn invalid(file: &Path, why: Invalid) -> NcError {
    NcError::new("NC-E-SAVEPOINT-INVALID", format!("{}: {why:?}", file.display()))
}

#[cfg(feature = "fs")]
/// `savepoint verify FILE`: validation of one file; never writes.
// @spec NC-CORE-STATE-031, NC-CORE-STATE-045
pub fn verify(file: &Path) -> Result<SavepointHeader, NcError> {
    let bytes = read_file(file)?;
    validate_bytes(&bytes).map_err(|why| invalid(file, why))
}

#[cfg(feature = "fs")]
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[cfg(feature = "fs")]
/// `savepoint inspect FILE`: the header as one JSON object, fields in byte order; never writes.
// @spec NC-CORE-STATE-045, NC-CORE-STATE-062
pub fn inspect(file: &Path) -> Result<String, NcError> {
    let bytes = read_file(file)?;
    if bytes.len() < 128 {
        return Err(invalid(file, Invalid::TooShort));
    }
    let h: SavepointHeader = bytemuck::pod_read_unaligned(&bytes[..128]);
    Ok(format!(
        concat!(
            "{{\"magic\":\"{}\",\"layout_version\":{},\"header_size\":{},\"slot_size\":{},\"profile_id\":{},",
            "\"chunk_size\":{},\"chunk_count\":{},\"slot_count\":{},\"epoch_id\":{},\"ingress_record_offset\":{},",
            "\"egress_record_offset\":{},\"dlq_record_offset\":{},\"state_root\":\"{}\",\"barrier_timestamp_ns\":{},",
            "\"slab_write_offset\":{},\"header_crc32\":{}}}"
        ),
        hex(&h.magic),
        h.layout_version,
        h.header_size,
        h.slot_size,
        h.profile_id,
        h.chunk_size,
        h.chunk_count,
        h.slot_count,
        h.epoch_id,
        h.ingress_record_offset,
        h.egress_record_offset,
        h.dlq_record_offset,
        hex(&h.state_root),
        h.barrier_timestamp_ns,
        h.slab_write_offset,
        h.header_crc32
    ))
}

#[cfg(feature = "fs")]
fn suffixed(base: &Path, suffix: &str) -> PathBuf {
    let mut s = base.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}

#[cfg(feature = "fs")]
/// Lexically normalized absolute path with its parent directory canonicalized when it
/// exists; the final component itself is never followed.
fn resolve(p: &Path) -> Result<PathBuf, NcError> {
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().map_err(|e| NcError::io("current directory", e))?.join(p)
    };
    let mut norm = PathBuf::new();
    for c in abs.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                norm.pop();
            }
            other => norm.push(other.as_os_str()),
        }
    }
    let (Some(parent), Some(name)) = (norm.parent(), norm.file_name()) else {
        return Ok(norm);
    };
    let parent = std::fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
    Ok(parent.join(name))
}

#[cfg(feature = "fs")]
fn sync_dir(dir: &Path) -> Result<(), NcError> {
    let d = if dir.as_os_str().is_empty() { Path::new(".") } else { dir };
    File::open(d).and_then(|f| f.sync_all()).map_err(|e| NcError::io(d.display(), e))
}

#[cfg(feature = "fs")]
/// Reads and validates `B.a` and `B.b`: `(exists, validation)` per file.
type Scan = [(bool, Option<Result<(SavepointHeader, Vec<u8>), Invalid>>); 2];

#[cfg(feature = "fs")]
/// The whole content of `path` through `st` (`open`, `len`, one `read_at`), `None` when absent.
fn read_through<S: Storage>(st: &mut S, path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    let mut f = match st.open(path, OpenMode::Read) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let len = st.len(&mut f)?;
    let len = usize::try_from(len).map_err(|_| std::io::Error::new(ErrorKind::OutOfMemory, "file larger than the address space"))?;
    let mut bytes = vec![0u8; len];
    st.read_at(&mut f, 0, &mut bytes)?;
    Ok(Some(bytes))
}

#[cfg(feature = "fs")]
/// Reads `B.a` then `B.b` through `st` and validates each; a failure other than not-found is
/// `NC-E-IO`, never a reason to call a file invalid or absent (NC-CORE-STATE-074).
fn scan<S: Storage>(st: &mut S, base: &Path, migrations: &Migrations) -> Result<Scan, NcError> {
    let mut out: Scan = [(false, None), (false, None)];
    for (i, path) in [suffixed(base, ".a"), suffixed(base, ".b")].iter().enumerate() {
        if let Some(bytes) = read_through(st, path).map_err(|e| NcError::io(path.display(), e))? {
            out[i] = (true, Some(validate_with(&bytes, migrations).map(|h| (h, bytes))));
        }
    }
    Ok(out)
}

#[cfg(feature = "fs")]
/// Picks the valid file with the greatest epoch (state-design §6 steps 4–5).
/// `Ok(None)` when neither file exists.
fn select(base: &Path, scan: Scan) -> Result<Option<(Which, SavepointHeader, Vec<u8>)>, NcError> {
    let [(ea, va), (eb, vb)] = scan;
    if !ea && !eb {
        return Ok(None);
    }
    let a = va.and_then(Result::ok);
    let b = vb.and_then(Result::ok);
    match (a, b) {
        (None, None) => Err(NcError::new("NC-E-SAVEPOINT-INVALID", format!("{}: no valid savepoint in .a or .b", base.display()))),
        (Some((h, x)), None) => Ok(Some((Which::A, h, x))),
        (None, Some((h, x))) => Ok(Some((Which::B, h, x))),
        (Some((ha, xa)), Some((hb, xb))) => {
            if ha.epoch_id == hb.epoch_id {
                Err(NcError::new("NC-E-INVARIANT", format!("{}: .a and .b both hold epoch {}", base.display(), ha.epoch_id)))
            } else if ha.epoch_id > hb.epoch_id {
                Ok(Some((Which::A, ha, xa)))
            } else {
                Ok(Some((Which::B, hb, xb)))
            }
        }
    }
}

#[cfg(feature = "fs")]
/// `savepoint export B --out F`.
// @spec NC-CORE-STATE-038, NC-CORE-STATE-045, NC-CORE-STATE-046, NC-CORE-STATE-047
pub fn export(base: &Path, out: &Path) -> Result<SavepointHeader, NcError> {
    export_with(base, out, write_synced)
}

#[cfg(feature = "fs")]
/// Creates or truncates `path`, writes `bytes` and `fdatasync`s it.
fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut f = OpenOptions::new().write(true).create(true).truncate(true).open(path)?;
    f.write_all(bytes)?;
    f.sync_data()
}

#[cfg(feature = "fs")]
/// `export` with the `F.tmp` writer as a parameter: whatever `write` leaves in `F.tmp` is what
/// the full validation reads back.
fn export_with(base: &Path, out: &Path, write: impl FnOnce(&Path, &[u8]) -> std::io::Result<()>) -> Result<SavepointHeader, NcError> {
    // Path guard, before validating or writing anything.
    let target = resolve(out)?;
    for suffix in [".a", ".b", ".a.tmp", ".b.tmp"] {
        if resolve(&suffixed(base, suffix))? == target {
            return Err(NcError::new("NC-E-USAGE", format!("--out {} names savepoint file {}{suffix}", out.display(), base.display())));
        }
    }
    let Some((_, _, bytes)) = select(base, scan(&mut FsStorage, base, &Migrations::new())?)? else {
        return Err(NcError::new("NC-E-INPUT-MISSING", format!("{}: neither .a nor .b exists", base.display())));
    };
    let tmp = suffixed(out, ".tmp");
    write(&tmp, &bytes).map_err(|e| NcError::io(tmp.display(), e))?;
    let reread = std::fs::read(&tmp).map_err(|e| NcError::io(tmp.display(), e))?;
    let h = match validate_bytes(&reread) {
        Ok(h) => h,
        Err(why) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(invalid(&tmp, why));
        }
    };
    std::fs::rename(&tmp, out).map_err(|e| NcError::io(out.display(), e))?;
    sync_dir(out.parent().unwrap_or(Path::new(".")))?;
    Ok(h)
}

/// One file of the A/B pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// The file `B.a`.
    A,
    /// The file `B.b`.
    B,
}

#[cfg(feature = "fs")]
impl Which {
    fn idx(self) -> usize {
        match self {
            Which::A => 0,
            Which::B => 1,
        }
    }
    fn other(self) -> Which {
        match self {
            Which::A => Which::B,
            Which::B => Which::A,
        }
    }
}

/// What restore expects from the selected savepoint.
#[derive(Clone, Copy, Debug)]
pub struct Expect {
    /// The configured slot count the savepoint must have.
    pub slot_count: u64,
    /// The configured profile id the savepoint must have.
    pub profile_id: u16,
}

/// The savepoint selected at restore.
#[derive(Clone, Copy, Debug)]
pub struct Restored {
    /// Which file was selected.
    pub which: Which,
    /// The selected file's validated header.
    pub header: SavepointHeader,
}

/// Header fields written by one commit.
#[derive(Clone, Copy, Debug)]
pub struct CommitHeader {
    /// The committed epoch (`sequence_id` of the barrier).
    pub epoch_id: u64,
    /// Ingress records consumed up to and including the barrier.
    pub ingress_record_offset: u64,
    /// Egress sink record count at the commit.
    pub egress_record_offset: u64,
    /// DLQ sink record count at the commit.
    pub dlq_record_offset: u64,
    /// `timestamp_ns` of the barrier record.
    pub barrier_timestamp_ns: u64,
    /// The source's sidecar cursor for the barrier (`Source::sidecar_offset`), written to header
    /// bytes 104..111 (`SH-SLAB-WRITE-OFFSET`); 0 for a source without a sidecar.
    pub slab_write_offset: u64,
}

/// What one commit wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommitStats {
    /// The file written.
    pub target: Which,
    /// The commit was a creation commit: the whole image went to `target.tmp`, which was renamed
    /// onto the target, whether or not a file was there. False for a commit in place.
    pub created: bool,
    /// 4 KiB slot pages written (in place) or the full slot page count (created).
    pub slot_pages_written: u64,
    /// 4 KiB Merkle trailer pages written.
    pub trailer_pages_written: u64,
}

impl CommitStats {
    /// Bytes this commit wrote (state-design §8): `4096 × (slot pages + trailer pages + 1)`.
    pub fn bytes(&self) -> u64 {
        PAGE * (self.slot_pages_written + self.trailer_pages_written + 1)
    }
}

#[cfg(feature = "fs")]
/// How `Storage::open` opens a file (state-design §9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenMode {
    /// Read only (`O_RDONLY`); `NotFound` when the file is absent.
    Read,
    /// Read and write (`O_RDWR`); `NotFound` when the file is absent.
    ReadWrite,
    /// Write only, created when absent and cut to 0 bytes when present (`O_WRONLY | O_CREAT | O_TRUNC`).
    CreateTruncate,
}

#[cfg(feature = "fs")]
/// The file operations through which the A/B `Store` restores and commits (state-design §9):
/// every operation on `B.a`, `B.b`, `B.a.tmp`, `B.b.tmp` and their parent directory goes through
/// one implementation. `FsStorage` is the file system; a simulation supplies its own, keeping
/// files in memory and injecting faults at chosen operations.
///
/// The store decides every operation from its own state, never from the implementation, so for
/// the same inputs every implementation sees the same operations in the same order.
// @spec NC-CORE-STATE-063
pub trait Storage {
    /// An open file.
    type File;
    /// Opens `path`; `NotFound` when it is absent and `mode` is `Read` or `ReadWrite`.
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File>;
    /// Whether `path` exists, without following a final symbolic link (a dangling link exists).
    fn exists(&mut self, path: &Path) -> std::io::Result<bool>;
    /// The byte length of `f`.
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64>;
    /// Sets the byte length of `f`, zero-filling any extension.
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()>;
    /// Writes all of `buf` at byte `offset` of `f`.
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()>;
    /// Fills all of `buf` from byte `offset` of `f`, failing when the file ends first.
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()>;
    /// Makes the data of `f` durable.
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()>;
    /// Starts writing back the pages of `f` without waiting and without making anything durable.
    /// The default does nothing.
    fn start_writeback(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        let _ = f;
        Ok(())
    }
    /// Renames `from` to `to`, replacing any file at `to` in one step. The first commit after a
    /// restore replaces an image this way.
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()>;
    /// Makes the entries of directory `dir` durable; an empty path is the current directory.
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()>;
    /// Removes `path`; `NotFound` when it is absent.
    fn remove(&mut self, path: &Path) -> std::io::Result<()>;
}

#[cfg(feature = "fs")]
/// `Storage` over `std::fs`, each operation the system call of state-design §9.
#[derive(Clone, Copy, Debug, Default)]
pub struct FsStorage;

#[cfg(feature = "fs")]
// @spec NC-CORE-STATE-065
impl Storage for FsStorage {
    type File = File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<File> {
        let mut o = OpenOptions::new();
        match mode {
            OpenMode::Read => o.read(true),
            OpenMode::ReadWrite => o.read(true).write(true),
            OpenMode::CreateTruncate => o.write(true).create(true).truncate(true),
        };
        o.open(path)
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        match std::fs::symlink_metadata(path) {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }
    fn len(&mut self, f: &mut File) -> std::io::Result<u64> {
        Ok(f.metadata()?.len())
    }
    fn set_len(&mut self, f: &mut File, len: u64) -> std::io::Result<()> {
        f.set_len(len)
    }
    fn write_at(&mut self, f: &mut File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        f.write_all_at(buf, offset)
    }
    fn read_at(&mut self, f: &mut File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        f.read_exact_at(buf, offset)
    }
    fn sync_data(&mut self, f: &mut File) -> std::io::Result<()> {
        f.sync_data()
    }
    /// Linux `sync_file_range(SYNC_FILE_RANGE_WRITE)` over the whole file; advisory, so a failure
    /// is left to surface at the next `fdatasync`.
    fn start_writeback(&mut self, f: &mut File) -> std::io::Result<()> {
        crate::pipeline::start_writeback(f, 0, 0);
        Ok(())
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        let d = if dir.as_os_str().is_empty() { Path::new(".") } else { dir };
        File::open(d)?.sync_all()
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        std::fs::remove_file(path)
    }
}

#[cfg(feature = "fs")]
/// The A/B savepoint pair at base path `B` (`B.a`, `B.b`), with its `D`, `DA`, `DB`, performing
/// every file operation through its `Storage` (`FsStorage` unless constructed with another).
///
/// **Disk space.** A commit writes a whole image to `B.a.tmp` or `B.b.tmp` and renames it over the
/// target unless the store restored from the target without migrating it, or committed to it, and
/// no later commit to it failed. The first commit after a restore always does, so leave room for
/// three images.
/// Without it the commit fails with `NC-E-IO` and both images stay as they were; every restart ends
/// the same way until there is room.
///
/// **The image is then a new file.** Its mode and owner are those of a newly created file, a
/// symbolic link at the path becomes a plain file, and another hard link keeps the old image. An
/// image that is itself a mount point cannot be replaced: the commit fails with `NC-E-IO`.
/// A reader that keeps an image open or mapped stays on the old image after the writer restarts: it
/// must open the path again to see later commits. The old image keeps its disk space until the
/// reader closes it.
///
/// **Loss of power.** A killed process loses no committed epoch. For a loss of power the same is
/// claimed only under an assumed model of the storage (state-design §5.1): local ext4 with its
/// journal, XFS, btrfs and F2FS; not ext2, ext4 without a journal, FAT, exFAT, FUSE, 9p or network
/// file systems. It is tested over that model in memory, not on a device.
pub struct Store<S: Storage = FsStorage> {
    storage: S,
    paths: [PathBuf; 2],
    slot_count: u64,
    profile_id: u16,
    d: DirtyBitmap,
    /// `DA`, `DB`.
    acc: [DirtyBitmap; 2],
    /// Merkle leaves of each file's slot region as last committed (or loaded); `None` when the
    /// file's content is unknown, and then the file is replaced and never written in place.
    leaves: [Option<Vec<[u8; 32]>>; 2],
    /// The file holding the latest valid epoch.
    latest: Option<Which>,
}

#[cfg(feature = "fs")]
impl Store {
    /// Startup for `run` over `FsStorage`: deletes stale `.tmp` files, validates `B.a`/`B.b`,
    /// selects and config-checks the restore file, and loads it into `state`.
    /// Returns `None` for a fresh start.
    // @spec NC-CORE-STATE-030, NC-CORE-STATE-031, NC-CORE-STATE-032, NC-CORE-STATE-033, NC-CORE-STATE-034, NC-CORE-STATE-035, NC-CORE-STATE-064
    pub fn open(base: &Path, expect: &Expect, state: &StateTable) -> Result<(Store, Option<Restored>), NcError> {
        Store::open_with(FsStorage, base, expect, state)
    }

    /// `open` with a layout migration registry: a valid file in an older layout the registry
    /// reaches is migrated slot by slot into live state, and both files are then fully dirty.
    pub fn open_migrating(base: &Path, expect: &Expect, state: &StateTable, migrations: &Migrations) -> Result<(Store, Option<Restored>), NcError> {
        Store::open_migrating_with(FsStorage, base, expect, state, migrations)
    }
}

#[cfg(feature = "fs")]
impl<S: Storage> Store<S> {
    /// `Store::open` performing every file operation of the restore and of later commits through
    /// `storage`. The config compare checks `slot_count` and `profile_id` only, and every slot byte
    /// loads as written, so a savepoint restores under any chain and partition of its profile.
    // @spec NC-CORE-STATE-063, NC-CORE-STATE-074, NC-CORE-STATE-075, NC-CORE-STATE-069, NC-CORE-STATE-070, NC-CORE-STATE-072
    pub fn open_with(storage: S, base: &Path, expect: &Expect, state: &StateTable) -> Result<(Store<S>, Option<Restored>), NcError> {
        Store::open_migrating_with(storage, base, expect, state, &Migrations::new())
    }

    /// `Store::open_migrating` performing every file operation through `storage`.
    // @spec NC-CORE-STATE-042, NC-CORE-STATE-051
    pub fn open_migrating_with(mut storage: S, base: &Path, expect: &Expect, state: &StateTable, migrations: &Migrations) -> Result<(Store<S>, Option<Restored>), NcError> {
        for suffix in [".a.tmp", ".b.tmp"] {
            let tmp = suffixed(base, suffix);
            match storage.remove(&tmp) {
                Ok(()) => {}
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(NcError::io(tmp.display(), e)),
            }
        }
        let scanned = scan(&mut storage, base, migrations)?;
        let mut full = DirtyBitmap::new(expect.slot_count);
        full.set_all();
        let mut store = Store {
            storage,
            paths: [suffixed(base, ".a"), suffixed(base, ".b")],
            slot_count: expect.slot_count,
            profile_id: expect.profile_id,
            d: DirtyBitmap::new(expect.slot_count),
            acc: [full.clone(), full.clone()],
            leaves: [None, None],
            latest: None,
        };
        let Some((which, header, bytes)) = select(base, scanned)? else {
            state.zero();
            return Ok((store, None));
        };
        if header.slot_count != expect.slot_count || header.profile_id != expect.profile_id {
            return Err(NcError::new(
                "NC-E-SAVEPOINT-CONFIG",
                format!(
                    "{}: savepoint slot_count {} profile {} vs configured slot_count {} profile {}",
                    store.paths[which.idx()].display(),
                    header.slot_count,
                    header.profile_id,
                    expect.slot_count,
                    expect.profile_id
                ),
            ));
        }
        if state.slot_count() != expect.slot_count {
            return Err(NcError::new("NC-E-INVARIANT", "live table slot_count differs from the configuration"));
        }
        let slot_bytes = &bytes[PAGE as usize..(PAGE + header.slot_count * 64) as usize];
        state.load(slot_bytes);
        if header.layout_version != nc_abi::NC_SAVEPOINT_LAYOUT_VERSION {
            // Live state now matches neither file: no leaf cache, both files fully dirty.
            for d in 0..header.slot_count {
                let d = d as u32;
                state.write_slot(d, &migrations.migrate_slot(header.layout_version, &state.read_slot(d)));
            }
            store.latest = Some(which);
            return Ok((store, Some(Restored { which, header })));
        }
        let trailer = trailer_offset(header.slot_count) as usize;
        let leaves = bytes[trailer..trailer + header.chunk_count as usize * 32].chunks(32).map(|c| c.try_into().unwrap()).collect();
        store.leaves[which.idx()] = Some(leaves);
        store.acc[which.idx()].clear();
        store.latest = Some(which);
        Ok((store, Some(Restored { which, header })))
    }

    /// Barrier merge: ORs every private bitmap into `D` and clears them, ORs `D`
    /// into `DA` and `DB`, and clears `D`.
    // @spec NC-CORE-STATE-004
    pub fn merge_barrier(&mut self, privates: &mut [DirtyBitmap]) {
        for p in privates.iter_mut() {
            self.d.or_from(p);
            p.clear();
        }
        for acc in self.acc.iter_mut() {
            acc.or_from(&self.d);
        }
        self.d.clear();
    }

    /// Commits epoch `h.epoch_id` from `state` to the selected target through the store's
    /// `Storage`. When an operation fails, the commit issues no further operation, keeps no leaf
    /// cache for the target (so a later commit to it is a creation commit) and returns `NC-E-IO`
    /// naming the file.
    // @spec NC-CORE-STATE-020, NC-CORE-STATE-021, NC-CORE-STATE-023, NC-CORE-STATE-137, NC-CORE-STATE-138, NC-CORE-STATE-139, NC-CORE-STATE-006, NC-CORE-STATE-057, NC-CORE-STATE-066, NC-CORE-STATE-067, NC-CORE-STATE-068
    pub fn commit(&mut self, state: &StateTable, h: &CommitHeader) -> Result<CommitStats, NcError> {
        assert_eq!(state.slot_count(), self.slot_count, "live table and store disagree on slot_count");
        if state.take_all_dirty() {
            // A whole-table request sets every page in D, which folds into DA and DB.
            self.d.set_all();
            for acc in self.acc.iter_mut() {
                acc.or_from(&self.d);
            }
            self.d.clear();
        }
        let target = match self.latest {
            Some(w) => w.other(),
            None => Which::A,
        };
        let path = self.paths[target.idx()].clone();
        // The target's content is unknown from here until this commit completes.
        let cached = self.leaves[target.idx()].take();
        let exists = self.storage.exists(&path).map_err(|e| NcError::io(path.display(), e))?;
        // A target of unknown content may be the only image on the device (state-design §5.1), so
        // it stays as it is until the rename of a creation commit replaces it.
        let stats = match cached {
            Some(leaves) if exists => self.commit_in_place(state, h, target, &path, leaves),
            _ => self.commit_create(state, h, target, &path),
        }
        .map_err(|e| NcError::io(path.display(), e))?;
        self.acc[target.idx()].clear();
        self.latest = Some(target);
        Ok(stats)
    }

    fn trailer_page_count(&self) -> u64 {
        trailer_page_count(self.slot_count)
    }

    /// Creation commit: full image to `target.tmp`, fdatasync, rename over any file at the target,
    /// fsync(dir).
    fn commit_create(&mut self, state: &StateTable, h: &CommitHeader, target: Which, path: &Path) -> std::io::Result<CommitStats> {
        let (slot_count, profile_id, tpages) = (self.slot_count, self.profile_id, self.trailer_page_count());
        let live = state.as_bytes();
        let slots = &live[..(slot_count * 64) as usize];
        let (leaves, root) = phases::time(Phase::CommitHash, || {
            let leaves = merkle_leaves(slots);
            let root = root_of(&leaves);
            (leaves, root)
        });
        let st = &mut self.storage;
        let tmp = suffixed(path, ".tmp");
        let span = phases::start(Phase::CommitWrite);
        let mut f = st.open(&tmp, OpenMode::CreateTruncate)?;
        st.set_len(&mut f, file_size(slot_count))?;
        st.write_at(&mut f, PAGE, &live[..slot_region_len(slot_count) as usize])?;
        st.write_at(&mut f, trailer_offset(slot_count), &trailer_pages(&leaves, 0, tpages))?;
        st.write_at(&mut f, 0, &header_page(profile_id, slot_count, h, root))?;
        span.stop();
        fault("tmp_written", h.epoch_id);
        let span = phases::start(Phase::CommitSync);
        st.sync_data(&mut f)?;
        fault("tmp_synced", h.epoch_id);
        drop(f);
        st.rename(&tmp, path)?;
        fault("renamed", h.epoch_id);
        st.sync_dir(path.parent().unwrap_or(Path::new("")))?;
        span.stop();
        fault("dir_synced", h.epoch_id);
        self.leaves[target.idx()] = Some(leaves);
        Ok(CommitStats { target, created: true, slot_pages_written: page_count(slot_count), trailer_pages_written: tpages })
    }

    /// In-place commit: dirty slot pages, touched trailer pages, fdatasync, header, fdatasync.
    /// `leaves` is the target's leaf cache: the file has its exact length and zero padding.
    fn commit_in_place(&mut self, state: &StateTable, h: &CommitHeader, target: Which, path: &Path, mut leaves: Vec<[u8; 32]>) -> std::io::Result<CommitStats> {
        let (slot_count, profile_id) = (self.slot_count, self.profile_id);
        let st = &mut self.storage;
        let span = phases::start(Phase::CommitWrite);
        let mut f = st.open(path, OpenMode::ReadWrite)?;
        let live = state.as_bytes();
        let slots = &live[..(slot_count * 64) as usize];
        // One write per run of consecutive dirty pages, the run holding the middle page split
        // after it for the `payload_partial` fault point.
        let pages: Vec<u64> = self.acc[target.idx()].pages().collect();
        let half = (pages.len() as u64).div_ceil(2);
        if half == 0 {
            fault("payload_partial", h.epoch_id);
        }
        let mut written = 0u64;
        for (first, n) in runs(pages.iter().copied()) {
            let mut parts = [(first, n), (0, 0)];
            if written < half && written + n > half {
                let k = half - written;
                parts = [(first, k), (first + k, n - k)];
            }
            for (p, k) in parts.into_iter().filter(|&(_, k)| k > 0) {
                let off = (p * PAGE) as usize;
                st.write_at(&mut f, PAGE + p * PAGE, &live[off..off + (k * PAGE) as usize])?;
                written += k;
                if written == half {
                    fault("payload_partial", h.epoch_id);
                }
            }
        }
        // The device takes the pages while the leaves are hashed (state-design §5 step 2).
        st.start_writeback(&mut f)?;
        span.stop();
        let span = phases::start(Phase::CommitHash);
        let mut touched_chunks: Vec<u64> = Vec::new();
        for &p in &pages {
            let c = p >> 4;
            if touched_chunks.last() != Some(&c) {
                touched_chunks.push(c);
            }
        }
        let fresh = chunk_leaves(slots, &touched_chunks, hashing_threads(touched_chunks.len()));
        let mut trailer_pages_touched: Vec<u64> = Vec::new();
        for (&c, leaf) in touched_chunks.iter().zip(fresh) {
            leaves[c as usize] = leaf;
            let tp = (c * 32) >> 12;
            if trailer_pages_touched.last() != Some(&tp) {
                trailer_pages_touched.push(tp);
            }
        }
        let root = root_of(&leaves);
        span.stop();
        let toff = trailer_offset(slot_count);
        phases::time(Phase::CommitWrite, || {
            runs(trailer_pages_touched.iter().copied()).into_iter().try_for_each(|(tp, n)| st.write_at(&mut f, toff + tp * PAGE, &trailer_pages(&leaves, tp, n)))
        })?;
        phases::time(Phase::CommitSync, || st.sync_data(&mut f))?;
        phases::time(Phase::CommitWrite, || st.write_at(&mut f, 0, &header_page(profile_id, slot_count, h, root)))?;
        fault("header_written", h.epoch_id);
        phases::time(Phase::CommitSync, || st.sync_data(&mut f))?;
        fault("synced", h.epoch_id);
        self.leaves[target.idx()] = Some(leaves);
        Ok(CommitStats {
            target,
            created: false,
            slot_pages_written: pages.len() as u64,
            trailer_pages_written: trailer_pages_touched.len() as u64,
        })
    }

    /// Words of `D`, the merged dirty bitmap not yet folded into `DA` and `DB`.
    pub fn d(&self) -> &[u64] {
        self.d.words()
    }
    /// Words of `DA`, the pages dirty relative to `B.a`.
    pub fn da(&self) -> &[u64] {
        self.acc[0].words()
    }
    /// Words of `DB`, the pages dirty relative to `B.b`.
    pub fn db(&self) -> &[u64] {
        self.acc[1].words()
    }
}

#[cfg(feature = "fs")]
/// The commit half of a `Store` of any `Storage`, for a pipeline that chose its storage at build
/// time (`PipelineBuilder::storage`).
pub(crate) trait Committer: Send {
    fn merge_barrier(&mut self, privates: &mut [DirtyBitmap]);
    fn commit(&mut self, state: &StateTable, h: &CommitHeader) -> Result<CommitStats, NcError>;
}

#[cfg(feature = "fs")]
impl<S: Storage + Send> Committer for Store<S> {
    fn merge_barrier(&mut self, privates: &mut [DirtyBitmap]) {
        Store::merge_barrier(self, privates)
    }
    fn commit(&mut self, state: &StateTable, h: &CommitHeader) -> Result<CommitStats, NcError> {
        Store::commit(self, state, h)
    }
}

#[cfg(all(test, feature = "fs"))]
mod tests {
    use super::*;

    /// A fresh scratch directory under the workspace's `target/tmp`.
    fn scratch(name: &str) -> PathBuf {
        let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/tmp/nc-core-unit").join(name);
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Every split of a hashing call across threads yields the leaves of a one-thread hash, each at
    /// its chunk's index: whole regions (with the unpadded short last chunk), scattered chunk
    /// lists, and more threads than blocks (state-design §5, Hashing threads).
    // @spec NC-CORE-STATE-012, NC-CORE-STATE-013
    #[test]
    fn leaves_are_independent_of_the_hashing_threads() {
        let slot_count = 40 * 1024 + 300; // 41 chunks, the last one 19,200 bytes
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let slots: Vec<u8> = (0..slot_count * 64)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x as u8
            })
            .collect();
        let one = |c: u64| merkle_leaf(&slots[(c * CHUNK) as usize..((c + 1) * CHUNK).min(slots.len() as u64) as usize]);
        let all: Vec<u64> = (0..chunk_count(slot_count as u64)).collect();
        let lists = [all.clone(), vec![0, 3, 4, 5, 17, 40], vec![40], (0..41).step_by(2).collect(), Vec::new()];
        for chunks in &lists {
            let want: Vec<[u8; 32]> = chunks.iter().map(|&c| one(c)).collect();
            for threads in 1..=12 {
                assert_eq!(chunk_leaves(&slots, chunks, threads), want, "chunks {chunks:?}, {threads} threads");
            }
        }
        assert_eq!(merkle_leaves(&slots), all.iter().map(|&c| one(c)).collect::<Vec<_>>());
        assert_eq!(hashing_threads(16), 1, "a call of at most 16 chunks stays on the calling thread");
        assert!((1..=8).contains(&hashing_threads(977)));
    }

    /// `B.a` (epoch 1) and `B.b` (epoch 2) of a 3000-slot table.
    fn two_savepoints(base: &Path) {
        let state = StateTable::new(3000);
        let (mut store, _) = Store::open(base, &Expect { slot_count: 3000, profile_id: 1 }, &state).unwrap();
        for e in 1..=2 {
            let h = CommitHeader { epoch_id: e, ingress_record_offset: e, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: e, slab_write_offset: 0 };
            store.commit(&state, &h).unwrap();
        }
    }

    /// When `F.tmp` does not hold a valid savepoint after its `fdatasync` (here the write itself
    /// is corrupted), export deletes `F.tmp`, leaves `F` and the savepoint files as they were,
    /// and fails with `NC-E-SAVEPOINT-INVALID` (exit 65).
    // @spec NC-CORE-STATE-047
    #[test]
    fn export_deletes_an_invalid_tmp_and_leaves_f_untouched() {
        type Corrupt = fn(&[u8]) -> Vec<u8>;
        let corruptions: [(&str, Corrupt); 3] = [
            ("flipped slot byte", |b| {
                let mut v = b.to_vec();
                v[4096 + 100] ^= 1;
                v
            }),
            ("truncated", |b| b[..b.len() - 4096].to_vec()),
            ("bad header crc", |b| {
                let mut v = b.to_vec();
                v[124] ^= 0xFF;
                v
            }),
        ];
        for (what, corrupt) in corruptions {
            for existing in [Some(&b"previous export"[..]), None] {
                let dir = scratch("export-invalid-tmp");
                let base = dir.join("sp");
                two_savepoints(&base);
                let sp_before: Vec<Option<Vec<u8>>> = [".a", ".b"].iter().map(|s| std::fs::read(suffixed(&base, s)).ok()).collect();
                let out = dir.join("export.bin");
                let tmp = suffixed(&out, ".tmp");
                if let Some(bytes) = existing {
                    std::fs::write(&out, bytes).unwrap();
                }
                std::fs::write(&tmp, b"stale").unwrap();
                let e = export_with(&base, &out, |path, bytes| write_synced(path, &corrupt(bytes))).expect_err(what);
                assert_eq!((e.code, e.exit_code), ("NC-E-SAVEPOINT-INVALID", 65), "{what}");
                assert!(!tmp.exists(), "{what}: F.tmp is deleted");
                assert_eq!(std::fs::read(&out).ok().as_deref(), existing, "{what}: F is untouched");
                let sp_after: Vec<Option<Vec<u8>>> = [".a", ".b"].iter().map(|s| std::fs::read(suffixed(&base, s)).ok()).collect();
                assert!(sp_after == sp_before, "{what}: savepoint files are untouched");
            }
        }
        // The same export with an exact write succeeds and replaces F.
        let dir = scratch("export-valid-tmp");
        let base = dir.join("sp");
        two_savepoints(&base);
        let out = dir.join("export.bin");
        std::fs::write(&out, b"previous export").unwrap();
        assert_eq!(export_with(&base, &out, write_synced).unwrap().epoch_id, 2);
        assert_eq!(std::fs::read(&out).unwrap(), std::fs::read(suffixed(&base, ".b")).unwrap());
    }
}
