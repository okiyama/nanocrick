//! Case streams (sim-design §7.2) and the sweep fixture (§6.2).
use nc_abi::{bytemuck, layout, record_crc32, status, WireRecord, NC_RECFLAG_CRC_PRESENT};
use nc_core::validate::{validate, ValidationCtx};
use nc_datagen::{splitmix64_once, SplitMix64};

/// The parameters of a generated stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreamSpec {
    /// Seed of the stream's SplitMix64.
    pub seed: u64,
    /// Data and control positions before the final CHECKPOINT and END_OF_STREAM.
    pub positions: usize,
    /// The pipeline's slot count.
    pub slot_count: u64,
    /// `Zipf(s=1)` domain ids (the rank rule of `NC-DST-CONF-012`) instead of uniform.
    pub zipf: bool,
    /// Mean gap, in positions, between CHECKPOINTs (50, 200 or 1000).
    pub barrier_gap: u64,
    /// Out of every 1000 data positions, how many are poison (`0xEE`); the property cases use 20.
    pub poison_per_mille: u64,
    /// Out of every 1000 positions that hold no CHECKPOINT, how many are TICKs; the property cases use 10.
    pub tick_per_mille: u64,
}

const BASE_TS: u64 = 1_700_000_000_000_000_000;

fn zeroed() -> WireRecord {
    bytemuck::Zeroable::zeroed()
}

/// `CRC_PRESENT` and the record's CRC when `crc`.
fn seal(r: &mut WireRecord, crc: bool) {
    if crc {
        r.record_flags = NC_RECFLAG_CRC_PRESENT;
        r.record_crc32 = record_crc32(r);
    }
}

/// A control record.
fn control(status_flag: u8, sequence_id: u64, timestamp_ns: u64, crc: bool) -> WireRecord {
    let mut r = zeroed();
    r.status_flag = status_flag;
    r.sequence_id = sequence_id;
    r.timestamp_ns = timestamp_ns;
    seal(&mut r, crc);
    r
}

/// One in `n` (per mille `pm`) of the draws `x`.
fn per_mille(x: u64, pm: u64) -> bool {
    x % 1000 < pm
}

/// Generates the stream of `spec` at the rates of sim-design §7.2: domain ids uniform or Zipf with
/// 1% out of range, 1% amounts above 500,000 and 1% negative, 2% travel geo values, 1% late by
/// 120 s and 0.5% zero timestamps, poison records at `poison_per_mille`, 0.5% an invalid status, a
/// corrupted CRC or a wrong layout id, CRC present with probability ½; CHECKPOINTs at a mean gap
/// of `barrier_gap` with increasing epochs (2% regressed), valid TICKs with distinct ids at `tick_per_mille`; and a
/// final valid CHECKPOINT and END_OF_STREAM.
// @spec NC-DST-SIM-ORACLE-006, NC-DST-SIM-ORACLE-007
pub fn generate(spec: &StreamSpec) -> Vec<WireRecord> {
    let mut g = SplitMix64::new(spec.seed);
    let n = spec.slot_count;
    let cum: Vec<u64> = if spec.zipf {
        let mut acc = 0u64;
        (0..n).map(|j| {
            acc = acc.wrapping_add((1u64 << 40) / (j + 1));
            acc
        }).collect()
    } else {
        Vec::new()
    };
    let (mut epoch, mut tick_id) = (0u64, 0u64);
    let mut out = Vec::with_capacity(spec.positions + 2);
    for i in 0..spec.positions as u64 {
        let ts = BASE_TS + i * 500_000;
        let [c, w0, w1, w2, w3, w4] = [(); 6].map(|_| g.next());
        let crc = c & 1 == 1;
        if c % spec.barrier_gap.max(1) == 1 {
            // A CHECKPOINT: 2% regressed (sequence_id not above the last epoch).
            let seq = if per_mille(c >> 8, 20) {
                epoch.saturating_sub((c >> 20) % 2)
            } else {
                epoch += 1;
                epoch
            };
            out.push(control(status::CHECKPOINT, seq, ts, crc));
            continue;
        }
        if per_mille(c >> 16, spec.tick_per_mille) {
            tick_id += 1;
            out.push(control(status::TICK, tick_id, ts, crc));
            continue;
        }
        let mut r = zeroed();
        r.sequence_id = i + 1;
        r.status_flag = status::NORMAL;
        r.layout_id = layout::FRAUD_AUTH;
        r.category_code = (5411 + (w2 >> 48) % 16) as u16;
        r.domain_id = if per_mille(w0, 10) {
            (n + (w0 >> 10) % 1000) as u32
        } else if spec.zipf {
            let x = (w1 >> 3) % cum[cum.len() - 1];
            cum.partition_point(|&v| v <= x) as u32
        } else {
            ((w1 >> 3) % n) as u32
        };
        r.primary_value = match w2 % 100 {
            0 => 500_001 + (w2 >> 8) as i64 % 2_000_000,
            1 => -(100 + ((w2 >> 8) % 20_000) as i64),
            _ => 100 + ((w2 >> 8) % 20_000) as i64,
        };
        r.secondary_value = if per_mille(w3, 20) { w3 >> 16 } else { splitmix64_once(r.domain_id as u64) & 0xFFFF_FFFF };
        r.timestamp_ns = match w4 % 1000 {
            0..=9 => ts + (w4 >> 12) % 250_000 - 120_000_000_000,
            10..=14 => 0,
            _ => ts + (w4 >> 12) % 250_000,
        };
        r.payload[..8].copy_from_slice(&w0.to_le_bytes());
        if per_mille(w1 >> 40, spec.poison_per_mille) {
            r.status_flag = status::POISON;
        }
        let bad = (w3 >> 32) % 1000;
        match bad {
            0 => r.status_flag = 0x7F,
            1 => r.layout_id = layout::LOB_ORDER,
            _ => {}
        }
        seal(&mut r, crc || bad == 2);
        if bad == 2 {
            r.record_crc32 ^= 0xFFFF_FFFF;
        }
        out.push(r);
    }
    let ts = BASE_TS + spec.positions as u64 * 500_000;
    out.push(control(status::CHECKPOINT, epoch + 1, ts, true));
    out.push(control(status::END_OF_STREAM, 0, 0, true));
    out
}

/// The sweep fixture of sim-design §6.2: `G1`'s parameters with `barrier_every = 1000` and 5,000
/// positions (five epochs and END_OF_STREAM).
pub fn sweep_fixture() -> Vec<WireRecord> {
    nc_datagen::generate(&nc_datagen::Config {
        seed: nc_datagen::GOLDEN_SEED,
        record_count: 5000,
        slot_count: 3000,
        barrier_every: 1000,
        poison_every: 997,
        dist: nc_datagen::Dist::Uniform,
        zipf_contiguous: false,
        crc: true,
    })
}

/// The ingress index after the valid CHECKPOINT of each epoch: epoch → `ingress_record_offset`.
pub fn barrier_offsets(stream: &[WireRecord], slot_count: u64) -> Vec<(u64, u64)> {
    let mut ctx = ValidationCtx { layout_id: layout::FRAUD_AUTH, slot_count, last_committed_epoch: 0 };
    let mut v = Vec::new();
    for (i, r) in stream.iter().enumerate() {
        if validate(r, &ctx).is_ok() {
            match r.status_flag {
                status::CHECKPOINT => {
                    ctx.last_committed_epoch = r.sequence_id;
                    v.push((r.sequence_id, i as u64 + 1));
                }
                status::END_OF_STREAM => break,
                _ => {}
            }
        }
    }
    v
}

/// The ingress index of each valid TICK: tick id → index.
pub fn tick_indices(stream: &[WireRecord], slot_count: u64) -> std::collections::HashMap<u64, u64> {
    let mut ctx = ValidationCtx { layout_id: layout::FRAUD_AUTH, slot_count, last_committed_epoch: 0 };
    let mut m = std::collections::HashMap::new();
    for (i, r) in stream.iter().enumerate() {
        if validate(r, &ctx).is_ok() {
            match r.status_flag {
                status::CHECKPOINT => ctx.last_committed_epoch = r.sequence_id,
                status::TICK => {
                    m.insert(r.sequence_id, i as u64);
                }
                status::END_OF_STREAM => break,
                _ => {}
            }
        }
    }
    m
}

/// The epochs a run starting at ingress index `start` after `restored_epoch` commits: the
/// CHECKPOINTs from `start` on that pass host validation, up to the first at or above `stop_at`
/// and before a valid END_OF_STREAM (sim-design §4.4).
pub fn predicted_epochs(stream: &[WireRecord], slot_count: u64, start: u64, restored_epoch: u64, stop_at: Option<u64>) -> Vec<u64> {
    let mut ctx = ValidationCtx { layout_id: layout::FRAUD_AUTH, slot_count, last_committed_epoch: restored_epoch };
    let mut v = Vec::new();
    for r in stream.iter().skip(start as usize) {
        if validate(r, &ctx).is_ok() {
            match r.status_flag {
                status::CHECKPOINT => {
                    ctx.last_committed_epoch = r.sequence_id;
                    v.push(r.sequence_id);
                    if stop_at.is_some_and(|s| r.sequence_id >= s) {
                        break;
                    }
                }
                status::END_OF_STREAM => break,
                _ => {}
            }
        }
    }
    v
}
