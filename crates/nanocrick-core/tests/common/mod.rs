#![allow(dead_code)]
use nc_core::nc_abi::{self, bytemuck, layout, status, SavepointHeader, WireRecord};
use nc_core::savepoint::{CommitHeader, Expect, Store};
use nc_core::state::{DirtyBitmap, StateTable};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

pub mod lossy;
pub mod storage;


/// Root for this test binary's scratch directories, under cargo's per-target temp dir. On first
/// use it removes directories left by earlier runs of the same test binary.
fn scratch_root() -> std::path::PathBuf {
    static ROOT: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        let exe = std::env::current_exe().ok().and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned())).unwrap_or_default();
        let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nc-core-{exe}"));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    })
    .clone()
}

pub const SLOTS: u64 = 3000;

/// A fresh, empty, uniquely named directory under the system temp dir.
pub fn tmpdir(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let d = scratch_root().join(format!("{}-{name}", N.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Independent bitwise CRC-32/ISO-HDLC oracle.
pub fn oracle_crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

pub fn oracle_record_crc(r: &WireRecord) -> u32 {
    let mut z = *r;
    z.record_crc32 = 0;
    oracle_crc32(bytemuck::bytes_of(&z))
}

/// A valid fraud-layout data record without a CRC.
pub fn data(seq: u64, domain: u32) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = seq;
    r.timestamp_ns = 1_700_000_000_000_000_000 + seq * 500_000;
    r.domain_id = domain;
    r.category_code = 5411;
    r.status_flag = status::NORMAL;
    r.layout_id = layout::FRAUD_AUTH;
    r.primary_value = 100;
    r.secondary_value = 7;
    r
}

pub fn control(status_flag: u8, seq: u64) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = seq;
    r.timestamp_ns = 1_700_000_000_000_000_000 + seq;
    r.status_flag = status_flag;
    r
}

pub fn checkpoint(epoch: u64) -> WireRecord {
    control(status::CHECKPOINT, epoch)
}

pub fn eos() -> WireRecord {
    control(status::END_OF_STREAM, 0)
}

pub fn with_crc(mut r: WireRecord) -> WireRecord {
    r.record_flags |= nc_abi::NC_RECFLAG_CRC_PRESENT;
    r.record_crc32 = oracle_record_crc(&r);
    r
}

pub fn write_records(path: &Path, recs: &[WireRecord]) {
    let mut bytes = Vec::with_capacity(recs.len() * 128);
    for r in recs {
        bytes.extend_from_slice(bytemuck::bytes_of(r));
    }
    std::fs::write(path, bytes).unwrap();
}

pub fn read_records(path: &Path) -> Vec<WireRecord> {
    let bytes = std::fs::read(path).unwrap_or_default();
    assert_eq!(bytes.len() % 128, 0, "{} is not whole records", path.display());
    bytes.chunks(128).map(bytemuck::pod_read_unaligned).collect()
}

pub fn read_header(file: &Path) -> SavepointHeader {
    let bytes = std::fs::read(file).unwrap();
    bytemuck::pod_read_unaligned(&bytes[..128])
}

pub fn expect(slot_count: u64) -> Expect {
    Expect { slot_count, profile_id: nc_abi::profile::ACCOUNT }
}

pub fn header(epoch: u64, ingress: u64, egress: u64, dlq: u64) -> CommitHeader {
    CommitHeader {
        epoch_id: epoch,
        ingress_record_offset: ingress,
        egress_record_offset: egress,
        dlq_record_offset: dlq,
        barrier_timestamp_ns: 1_700_000_000_000_000_000 + epoch,
        slab_write_offset: 0,
    }
}

/// Commits epochs `1..=epochs` at base `B` (each one marks domain `e` dirty and writes
/// `e` into its first byte), returning the live table.
pub fn make_savepoints(base: &Path, slot_count: u64, epochs: u64) -> StateTable {
    let state = StateTable::new(slot_count);
    let (mut store, restored) = Store::open(base, &expect(slot_count), &state).unwrap();
    assert!(restored.is_none());
    for e in 1..=epochs {
        let mut slot = [0u8; 64];
        slot[0] = e as u8;
        state.write_slot(e as u32, &slot);
        let mut bm = DirtyBitmap::new(slot_count);
        bm.mark(e as u32);
        store.merge_barrier(std::slice::from_mut(&mut bm));
        store.commit(&state, &header(e, e * 10, e, 0)).unwrap();
    }
    state
}

pub fn file_a(base: &Path) -> PathBuf {
    PathBuf::from(format!("{}.a", base.display()))
}
pub fn file_b(base: &Path) -> PathBuf {
    PathBuf::from(format!("{}.b", base.display()))
}
pub fn tmp_of(file: &Path) -> PathBuf {
    PathBuf::from(format!("{}.tmp", file.display()))
}
