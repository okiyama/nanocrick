// lane: world-mutate
//! Streams built by hand for the tests of `mutate` and `manifest_for_edited`. Every id, offset and constant
//! is written out from the rules leaf (§2.4, §3), so that these tests judge the codecs as well as the edits.

use crate::world::{
    ActivityClass, Category, Derivation, LimitBand, Manifest, RecordCounts, WorldCounts, WorldParams,
};
use nanocrick::WireRecord;
use nc_abi::{bytemuck, record_crc32};
use std::path::{Path, PathBuf};

pub const HOUR: u64 = 3_600_000_000_000;
/// 2028-01-01T00:00:00Z.
pub const START: u64 = 21_184 * 24 * HOUR;

/// A stream with its parameters and counts.
pub struct Base {
    pub records: Vec<WireRecord>,
    pub manifest: Manifest,
}

pub fn sealed(mut r: WireRecord) -> WireRecord {
    r.record_crc32 = record_crc32(&r);
    r
}

pub fn has_valid_crc(r: &WireRecord) -> bool {
    r.record_flags & 1 == 1 && r.record_crc32 == record_crc32(r)
}

pub fn put_u32(r: &mut WireRecord, payload_offset: usize, v: u32) {
    r.payload[payload_offset..payload_offset + 4].copy_from_slice(&v.to_le_bytes());
}

pub fn put_u16(r: &mut WireRecord, payload_offset: usize, v: u16) {
    r.payload[payload_offset..payload_offset + 2].copy_from_slice(&v.to_le_bytes());
}

pub fn get_u32(r: &WireRecord, payload_offset: usize) -> u32 {
    let mut b = [0; 4];
    b.copy_from_slice(&r.payload[payload_offset..payload_offset + 4]);
    u32::from_le_bytes(b)
}

pub fn get_u16(r: &WireRecord, payload_offset: usize) -> u16 {
    u16::from_le_bytes([r.payload[payload_offset], r.payload[payload_offset + 1]])
}

pub fn file_bytes(records: &[WireRecord]) -> Vec<u8> {
    records.iter().flat_map(|r| bytemuck::bytes_of(r).to_vec()).collect()
}

fn blank(sequence_id: u64, timestamp_ns: u64, status_flag: u8) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = sequence_id;
    r.timestamp_ns = timestamp_ns;
    r.status_flag = status_flag;
    r.record_flags = 1;
    r
}

pub struct Builder {
    records: Vec<WireRecord>,
    params: WorldParams,
    period_h: u64,
    messages: u64,
    ticks: u64,
    checkpoints: u64,
    next_request: Vec<u32>,
}

impl Builder {
    /// Opens the accounts and writes the first TICK and CHECKPOINT. The range lies within January 2028, so
    /// each account has one statement slot.
    pub fn new(accounts: u32, days: u32, period_h: u64, approvals: u32) -> Builder {
        let params = WorldParams {
            seed: 7,
            accounts,
            start_date: 21_184,
            end_date: 21_184 + days - 1,
            settlement_period_s: period_h as u32 * 3_600,
            approvals_per_account: approvals,
            issuers: 2,
            merchants: 5,
            limit_bands: vec![LimitBand { weight: 1, low: 50_000, high: 150_000 }],
            limit_step: 10_000,
            cycle_day_min: 1,
            cycle_day_max: 28,
            activity_classes: vec![ActivityClass { weight: 1, rate: 300 }],
            candidates_per_day: 24,
            hour_weights: vec![1; 24],
            burst_permille: 5,
            burst_size_min: 2,
            burst_size_max: 20,
            burst_gap_max_s: 90,
            categories: vec![
                Category { code: 5411, weight: 1, low: 500, high: 20_000 },
                Category { code: 5812, weight: 1, low: 800, high: 12_000 },
            ],
            submission_step_s: 900,
            clearing_lag_weights: vec![55, 30, 10, 3, 2],
            prompt_permille: 20,
            prompt_max_s: 600,
        };
        let mut b = Builder {
            records: Vec::new(),
            params,
            period_h,
            messages: 0,
            ticks: 0,
            checkpoints: 0,
            next_request: vec![0; accounts as usize],
        };
        for a in 0..accounts {
            b.messages += 1;
            let mut r = blank(b.messages, START - period_h * HOUR, 0x01);
            r.domain_id = 1 + a;
            r.category_code = 1;
            r.layout_id = 0xA0;
            r.primary_value = 50_000 + 10_000 * i64::from(a % 10);
            r.payload[0] = 5 + a as u8;
            b.records.push(sealed(r));
        }
        b.tick();
        b
    }

    /// The next TICK, and the CHECKPOINT after it at 00:00 UTC.
    pub fn tick(&mut self) {
        let at = self.ticks * self.period_h;
        self.ticks += 1;
        self.records.push(sealed(blank(self.ticks, START + at * HOUR, 0xFC)));
        if at % 24 == 0 {
            self.checkpoints += 1;
            self.records.push(sealed(blank(self.checkpoints, START + at * HOUR, 0xFF)));
        }
    }

    fn approval(&self, a: u32, n: u32) -> u32 {
        1 + 3 * self.params.accounts + a * self.params.approvals_per_account + n
    }

    /// Account `a`'s next request, `at` nanoseconds after the start.
    pub fn request(&mut self, a: u32, at: u64, amount: i64) {
        let n = self.next_request[a as usize];
        self.next_request[a as usize] += 1;
        self.messages += 1;
        let slot = self.approval(a, n);
        let mut r = blank(self.messages, START + at, 0x01);
        r.domain_id = 1 + a;
        r.category_code = 2;
        r.layout_id = 0xA0;
        r.primary_value = amount;
        let merchant = (a * 7 + n) % 5;
        put_u32(&mut r, 0, 1 + a);
        put_u32(&mut r, 4, slot);
        put_u32(&mut r, 8, merchant);
        put_u16(&mut r, 12, if merchant % 2 == 0 { 5411 } else { 5812 });
        put_u16(&mut r, 14, (1 + a % 2) as u16);
        self.records.push(sealed(r));
        r.domain_id = slot;
        r.category_code = 3;
        self.records.push(sealed(r));
    }

    /// The clearing of request `n` of account `a`.
    pub fn clearing(&mut self, a: u32, n: u32, at: u64) {
        let slot = self.approval(a, n);
        let of = self.records.iter().find(|r| r.category_code == 3 && r.domain_id == slot);
        let mut r = *of.expect("the request stands earlier");
        self.messages += 1;
        r.sequence_id = self.messages;
        r.timestamp_ns = START + at;
        r.category_code = 4;
        self.records.push(sealed(r));
    }

    pub fn finish(mut self) -> Base {
        let end = START + (self.ticks - 1) * self.period_h * HOUR;
        self.records.push(sealed(blank(0, end, 0xFE)));
        let mut c = RecordCounts { total: self.records.len() as u64, ..RecordCounts::default() };
        for r in &self.records {
            *match (r.status_flag, r.category_code) {
                (0xFC, _) => &mut c.tick,
                (0xFF, _) => &mut c.checkpoint,
                (0xFE, _) => &mut c.end_of_stream,
                (_, 1) => &mut c.account_open,
                (_, 2) => &mut c.auth_decide,
                (_, 3) => &mut c.auth_record,
                _ => &mut c.clearing,
            } += 1;
        }
        let world = WorldCounts {
            requests: c.auth_decide,
            requests_expected_approved: c.auth_decide - 1,
            requests_expected_declined: 1,
            clearings: c.clearing,
            clearings_beyond_range: 3,
        };
        let bytes = file_bytes(&self.records);
        let p = &self.params;
        let slot_count = 1 + u64::from(p.accounts) * (3 + u64::from(p.approvals_per_account));
        let manifest = Manifest {
            generator_version: 1,
            rules_version: 1,
            params: self.params.clone(),
            statements_per_account: 1,
            slot_count,
            records: c,
            world,
            ingress_bytes: bytes.len() as u64,
            ingress_sha256: sha256(&bytes),
            derivation: Derivation::None,
        };
        Base { records: self.records, manifest }
    }
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).into()
}

/// The small stream. `A = 3`, two days, `P` = 8 h, `N = 34`, so `slot_count = 112`,
/// `auth(a) = 1 + a` and `approval(a, n) = 10 + 34a + n`. Hours count from the start:
///
/// ```text
///  0.. 2  openings of accounts 0, 1, 2          19 TICK 24 h   20 CHECKPOINT 2
///  3 TICK 0 h    4 CHECKPOINT 1                 21,22  request a2 n0  25 h  MAX_AMOUNT - 99
///  5, 6  request a0 n0  1 h                     23     clearing a0 n1 26 h
///  7, 8  request a1 n0  2 h  MAX_AMOUNT - 100   24,25  request a0 n3  27 h
///  9,10  request a0 n1  3 h                     26 TICK 32 h
/// 11,12  request a0 n2  3 h                     27     clearing a2 n0 33 h
/// 13 TICK 8 h                                   28 TICK 40 h
/// 14 TICK 16 h                                  29,30  request a2 n1  41 h
/// 15     clearing a0 n0 16 h                    31     clearing a1 n1 42 h
/// 16,17  request a1 n1 18 h                     32 TICK 48 h   33 CHECKPOINT 3   34 END_OF_STREAM
/// 18     clearing a1 n0 19 h
/// ```
pub fn small() -> Base {
    let mut b = Builder::new(3, 2, 8, 34);
    b.request(0, HOUR, 1_000);
    b.request(1, 2 * HOUR, 99_999_899);
    b.request(0, 3 * HOUR, 3_000);
    b.request(0, 3 * HOUR, 4_000);
    b.tick();
    b.tick();
    b.clearing(0, 0, 16 * HOUR);
    b.request(1, 18 * HOUR, 5_000);
    b.clearing(1, 0, 19 * HOUR);
    b.tick();
    b.request(2, 25 * HOUR, 99_999_900);
    b.clearing(0, 1, 26 * HOUR);
    b.request(0, 27 * HOUR, 7_000);
    b.tick();
    b.clearing(2, 0, 33 * HOUR);
    b.tick();
    b.request(2, 41 * HOUR, 8_000);
    b.clearing(1, 1, 42 * HOUR);
    b.tick();
    b.finish()
}

/// Many targets of every kind: ten days of four windows; in each window every account makes one request,
/// and every second request is cleared in the next window.
pub fn wide(accounts: u32) -> Base {
    const MINUTE: u64 = HOUR / 60;
    let mut b = Builder::new(accounts, 10, 6, 64);
    for w in 0..40u32 {
        let open = u64::from(w) * 6 * HOUR;
        for a in (0..accounts).filter(|a| w > 0 && (w - 1 + a) % 2 == 0) {
            b.clearing(a, w - 1, open + MINUTE * u64::from(1 + a));
        }
        for a in 0..accounts {
            b.request(a, open + HOUR + MINUTE * u64::from(a), 1_000 + i64::from(100 * w + a));
        }
        b.tick();
    }
    b.finish()
}

/// An empty directory of this test under the worktree's `target/`.
pub fn scratch(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/world-mutate-tests").join(test);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("old scratch directory");
    }
    std::fs::create_dir_all(&dir).expect("scratch directory");
    dir
}

/// Writes a stream directory.
pub fn write_stream(dir: &Path, stream: &[u8], manifest: &Manifest) {
    std::fs::create_dir_all(dir).expect("stream directory");
    std::fs::write(dir.join("ingress.bin"), stream).expect("ingress.bin");
    std::fs::write(dir.join("ingress.manifest"), manifest.to_bytes()).expect("ingress.manifest");
}

/// Every file and directory below `dir`, with inode and content: equal before and after means nothing was
/// created, replaced, changed or removed.
pub fn snapshot(dir: &Path) -> Vec<(PathBuf, u64, Vec<u8>)> {
    use std::os::unix::fs::MetadataExt;
    let mut found = Vec::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(d) = open.pop() {
        for entry in std::fs::read_dir(&d).expect("directory") {
            let path = entry.expect("entry").path();
            let meta = std::fs::metadata(&path).expect("metadata");
            if meta.is_dir() {
                found.push((path.clone(), meta.ino(), Vec::new()));
                open.push(path);
            } else {
                let content = std::fs::read(&path).expect("content");
                found.push((path, meta.ino(), content));
            }
        }
    }
    found.sort();
    found
}
