//! Deterministic SplitMix64 fixture generator (conformance-design §4–5).
use nc_abi::{bytemuck, record_crc32, status, WireRecord, NC_RECFLAG_CRC_PRESENT};
use std::path::Path;

/// `timestamp_ns` of position 0.
const T0: u64 = 1_700_000_000_000_000_000;
/// Spacing of positions in nanoseconds.
const STEP: u64 = 500_000;

/// SplitMix64 with wrapping 64-bit arithmetic.
pub struct SplitMix64 {
    pub state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> SplitMix64 {
        SplitMix64 { state: seed }
    }
    // @spec NC-LIB-CONF-010
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// One SplitMix64 step from `state = x`.
pub fn splitmix64_once(x: u64) -> u64 {
    SplitMix64::new(x).next()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dist {
    Uniform,
    Zipf,
}

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub seed: u64,
    /// Number of positions `i = 0..record_count` before the optional final CHECKPOINT and END_OF_STREAM.
    pub record_count: u64,
    pub slot_count: u64,
    pub barrier_every: u64,
    pub poison_every: u64,
    pub dist: Dist,
    /// `--zipf-layout contiguous`: `perm[k] = k`.
    pub zipf_contiguous: bool,
    /// `--crc on`.
    pub crc: bool,
}

/// The golden-fixture seed `0x4E41_4E4F_4352_4B01`.
pub const GOLDEN_SEED: u64 = 0x4E41_4E4F_4352_4B01;

/// This crate's version, recorded beside generated fixtures so a changed generator is detectable.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Sets `CRC_PRESENT` and computes `record_crc32` when `crc` is on.
fn seal(r: &mut WireRecord, crc: bool) {
    if crc {
        r.record_flags = NC_RECFLAG_CRC_PRESENT;
        r.record_crc32 = record_crc32(r);
    }
}

fn control(status_flag: u8, sequence_id: u64, timestamp_ns: u64, crc: bool) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = sequence_id;
    r.timestamp_ns = timestamp_ns;
    r.status_flag = status_flag;
    seal(&mut r, crc);
    r
}

/// Maps a draw to a slot: uniform, or Zipf(s=1) through the cumulative weights and `perm`.
struct Domains {
    dist: Dist,
    slot_count: u64,
    /// `C[k] = sum_{j<=k} floor(2^40 / (j + 1))` (Zipf only).
    cum: Vec<u64>,
    perm: Vec<u32>,
}

impl Domains {
    fn new(cfg: &Config) -> Domains {
        let n = cfg.slot_count;
        let (mut cum, mut perm) = (Vec::new(), Vec::new());
        if cfg.dist == Dist::Zipf {
            let mut acc = 0u64;
            cum = (0..n).map(|j| {
                acc = acc.wrapping_add((1u64 << 40) / (j + 1));
                acc
            }).collect();
            perm = (0..n as u32).collect();
            if !cfg.zipf_contiguous {
                let mut rng = SplitMix64::new(cfg.seed ^ 0x5A5A_5A5A_5A5A_5A5A);
                for i in (1..n as usize).rev() {
                    let j = (rng.next() % (i as u64 + 1)) as usize;
                    perm.swap(i, j);
                }
            }
        }
        Domains { dist: cfg.dist, slot_count: n, cum, perm }
    }
    fn domain(&self, w1: u64) -> u32 {
        match self.dist {
            Dist::Uniform => (w1 % self.slot_count) as u32,
            Dist::Zipf => {
                let x = w1 % self.cum[self.cum.len() - 1];
                // Smallest k with C[k] > x; C is strictly increasing.
                let rank = self.cum.partition_point(|&c| c <= x);
                self.perm[rank]
            }
        }
    }
}

/// Generates the full record stream for `cfg`.
// @spec NC-LIB-CONF-010, NC-LIB-CONF-011, NC-LIB-CONF-012, NC-LIB-CONF-013, NC-LIB-CONF-014
pub fn generate(cfg: &Config) -> Vec<WireRecord> {
    let mut out = Vec::with_capacity(cfg.record_count as usize + 2);
    generate_each(cfg, |r| {
        out.push(*r);
        Ok::<(), std::convert::Infallible>(())
    })
    .unwrap_or_else(|e| match e {});
    out
}

/// Streams `cfg`'s records to `path` (128 bytes each, buffered), returning how many were written.
/// Writes the same bytes as `write_file(path, &generate(cfg))` without holding the stream in memory.
// @spec NC-LIB-CONF-010
pub fn write_stream(path: &Path, cfg: &Config) -> std::io::Result<u64> {
    use std::io::Write;
    let mut w = std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(path)?);
    let mut n = 0u64;
    generate_each(cfg, |r| {
        n += 1;
        w.write_all(bytemuck::bytes_of(r))
    })?;
    w.into_inner().map_err(|e| e.into_error())?.sync_all()?;
    Ok(n)
}

/// Generates `cfg`'s records in order, passing each to `emit`; stops at the first error.
pub fn generate_each<E>(cfg: &Config, mut emit: impl FnMut(&WireRecord) -> Result<(), E>) -> Result<(), E> {
    let domains = Domains::new(cfg);
    let mut rng = SplitMix64::new(cfg.seed);
    let mut epoch = 0u64;
    let mut last_was_checkpoint = false;
    for i in 0..cfg.record_count {
        if (i + 1) % cfg.barrier_every == 0 {
            epoch += 1;
            emit(&control(status::CHECKPOINT, epoch, T0 + i * STEP, cfg.crc))?;
            last_was_checkpoint = true;
            continue;
        }
        last_was_checkpoint = false;
        let (w0, w1, w2, w3) = (rng.next(), rng.next(), rng.next(), rng.next());
        let mut r: WireRecord = bytemuck::Zeroable::zeroed();
        r.sequence_id = i + 1;
        r.timestamp_ns = T0 + i * STEP + (w0 % 250_000);
        if i % 997 == 500 {
            r.timestamp_ns -= 120_000_000_000;
        }
        r.domain_id = domains.domain(w1);
        r.category_code = (5411 + ((w2 >> 48) % 16)) as u16;
        r.status_flag = if cfg.poison_every > 0 && (i + 1) % cfg.poison_every == 0 { status::POISON } else { status::NORMAL };
        r.layout_id = nc_abi::layout::FRAUD_AUTH;
        r.primary_value = if (w2 >> 32) % 1000 == 0 {
            500_001 + (w2 % 2_000_000) as i64
        } else if (w2 >> 32) % 200 == 1 {
            -(((w2 % 20_000) + 100) as i64)
        } else {
            ((w2 % 20_000) + 100) as i64
        };
        r.secondary_value = if w3 % 500 == 0 { w3 >> 16 } else { splitmix64_once(cfg.seed ^ r.domain_id as u64) & 0xFFFF_FFFF };
        let p = nc_abi::FraudAuthPayload {
            merchant_id: w0 >> 32,
            terminal_id: (w1 >> 40) as u32,
            currency_numeric: 840,
            entry_mode: 5,
            card_present: 1,
            _reserved: [0; 48],
        };
        r.payload = bytemuck::cast(p);
        seal(&mut r, cfg.crc);
        emit(&r)?;
    }
    if !last_was_checkpoint {
        emit(&control(status::CHECKPOINT, epoch + 1, T0 + cfg.record_count * STEP, cfg.crc))?;
    }
    emit(&control(status::END_OF_STREAM, 0, 0, cfg.crc))
}

fn golden(dist: Dist, barrier_every: u64) -> Config {
    Config { seed: GOLDEN_SEED, record_count: 10_000, slot_count: 3000, barrier_every, poison_every: 997, dist, zipf_contiguous: false, crc: true }
}

/// G1: uniform golden fixture (10,001 records).
// @spec NC-LIB-CONF-020
pub fn g1() -> Vec<WireRecord> {
    generate(&golden(Dist::Uniform, 2500))
}
/// G2: Zipf golden fixture.
// @spec NC-LIB-CONF-020
pub fn g2() -> Vec<WireRecord> {
    generate(&golden(Dist::Zipf, 2500))
}
/// G3: G1 with the bad records of conformance-design §5.
// @spec NC-LIB-CONF-020
pub fn g3() -> Vec<WireRecord> {
    let mut g = g1();
    // Mutate a record in place and recompute its CRC.
    fn m(g: &mut [WireRecord], i: usize, f: impl FnOnce(&mut WireRecord)) {
        f(&mut g[i]);
        g[i].record_crc32 = record_crc32(&g[i]);
    }
    // Overwrite a record with a control record (timestamp kept) and recompute its CRC.
    fn c(g: &mut [WireRecord], i: usize, status_flag: u8, seq: u64, f: impl FnOnce(&mut WireRecord)) {
        let mut r = control(status_flag, seq, g[i].timestamp_ns, false);
        r.record_flags = NC_RECFLAG_CRC_PRESENT;
        f(&mut r);
        r.record_crc32 = record_crc32(&r);
        g[i] = r;
    }
    // Epoch 1.
    m(&mut g, 100, |r| r.status_flag = status::INVALID);
    m(&mut g, 200, |r| r.status_flag = 0x7F);
    m(&mut g, 300, |r| r.status_flag = status::ALERT);
    g[400].record_crc32 ^= 0xFFFF_FFFF;
    g[501].status_flag = status::POISON;
    g[501].dlq_op_index = 9;
    g[501].domain_id = 99_999;
    g[501].record_crc32 ^= 0xFFFF_FFFF;
    // Epoch 2.
    m(&mut g, 2600, |r| r.record_flags = 0x03);
    m(&mut g, 2700, |r| r.dlq_op_index = 1);
    m(&mut g, 2800, |r| r.dlq_reason = 1);
    m(&mut g, 2900, |r| r.op_scratch[0] = 1);
    m(&mut g, 3000, |r| {
        r.status_flag = status::POISON;
        r.op_scratch[0] = 1;
        r.domain_id = 99_999;
    });
    // Epoch 3.
    m(&mut g, 5100, |r| r.layout_id = 99);
    m(&mut g, 5200, |r| r.layout_id = nc_abi::layout::LOB_ORDER);
    m(&mut g, 5300, |r| r.domain_id = 3000);
    m(&mut g, 5400, |r| r.domain_id = 99_999);
    c(&mut g, 5500, status::CHECKPOINT, 2, |_| {});
    // Epoch 4.
    c(&mut g, 7600, status::CHECKPOINT, 99, |r| r.domain_id = 1);
    c(&mut g, 7700, status::TICK, 1, |r| r.payload[0] = 1);
    m(&mut g, 7800, |r| r.timestamp_ns = 0);
    m(&mut g, 7900, |r| {
        r.op_scratch[3] = 7;
        r.domain_id = 99_999;
        r.timestamp_ns = 0;
    });
    g
}
/// K1: crash fixture — G1 parameters with `barrier_every = 1000` (10 epochs).
// @spec NC-LIB-CONF-023
pub fn k1() -> Vec<WireRecord> {
    generate(&golden(Dist::Uniform, 1000))
}

/// The seed of the application fixture `A1`.
pub const A1_SEED: u64 = 0x4E41_4E4F_5441_4C59;
/// The application layout of `A1`'s records (conformance-design §3.4, `TALLY_EVENT`).
pub const A1_LAYOUT: u8 = 0x80;
/// The slot count `A1` is generated for.
pub const A1_SLOTS: u64 = 2000;

/// A1: the application stream of conformance-design §4.4 for the tally chain: 10,000 positions in
/// 4 epochs plus END_OF_STREAM (10,001 records), layout `0x80`, CRC on, no poison or late records.
// @spec NC-LIB-CONF-033
pub fn a1() -> Vec<WireRecord> {
    let mut rng = SplitMix64::new(A1_SEED);
    let mut out = Vec::with_capacity(10_001);
    let mut epoch = 0u64;
    for i in 0..10_000u64 {
        if (i + 1) % 2500 == 0 {
            epoch += 1;
            out.push(control(status::CHECKPOINT, epoch, T0 + i * STEP, true));
            continue;
        }
        let (w0, w1, w2, w3) = (rng.next(), rng.next(), rng.next(), rng.next());
        let mut r: WireRecord = bytemuck::Zeroable::zeroed();
        r.sequence_id = i + 1;
        r.timestamp_ns = T0 + i * STEP + (w0 % 250_000);
        r.domain_id = (w1 % A1_SLOTS) as u32;
        r.category_code = if i % 1009 == 17 { 0 } else { 1 + ((w2 >> 48) % 3) as u16 };
        r.status_flag = status::NORMAL;
        r.layout_id = A1_LAYOUT;
        r.primary_value = (w2 % 5_000) as i64 - 1_000;
        r.secondary_value = w3;
        for (k, w) in [w0, w1, w2, w3, !w0, !w1, !w2, !w3].into_iter().enumerate() {
            r.payload[k * 8..k * 8 + 8].copy_from_slice(&w.to_le_bytes());
        }
        r.set_payload_u32(0, (w3 % 70_000) as u32);
        r.set_payload_u16(5, (w3 >> 40) as u16);
        match i % 997 {
            300 => r.layout_id = 0x81,
            600 => r.layout_id = nc_abi::layout::FRAUD_AUTH,
            900 => r.domain_id = A1_SLOTS as u32,
            _ => {}
        }
        seal(&mut r, true);
        out.push(r);
    }
    out.push(control(status::END_OF_STREAM, 0, 0, true));
    out
}

/// Writes records back to back, 128 bytes each.
pub fn write_file(path: &Path, recs: &[WireRecord]) -> std::io::Result<()> {
    std::fs::write(path, bytemuck::cast_slice::<WireRecord, u8>(recs))
}
