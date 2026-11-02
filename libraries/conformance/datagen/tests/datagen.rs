use nc_abi::{bytemuck, status, WireRecord};
use nc_datagen::*;

// ---------------------------------------------------------------------------
// Independent oracle written from conformance-design §4 (not shared with src/).
// ---------------------------------------------------------------------------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn once(x: u64) -> u64 {
    Rng(x).next()
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in bytes {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

fn seal(r: &mut WireRecord, crc: bool) {
    if crc {
        r.record_flags = 1;
        r.record_crc32 = 0;
        r.record_crc32 = crc32(bytemuck::bytes_of(r));
    }
}

const T0: u64 = 1_700_000_000_000_000_000;

fn oracle(cfg: &Config) -> Vec<WireRecord> {
    let n = cfg.slot_count;
    let mut perm: Vec<u64> = (0..n).collect();
    if cfg.dist == Dist::Zipf && !cfg.zipf_contiguous {
        let mut r = Rng(cfg.seed ^ 0x5A5A_5A5A_5A5A_5A5A);
        for i in (1..n as usize).rev() {
            let j = (r.next() % (i as u64 + 1)) as usize;
            perm.swap(i, j);
        }
    }
    let mut cum = Vec::with_capacity(n as usize);
    let mut acc = 0u64;
    for j in 0..n {
        acc += (1u64 << 40) / (j + 1);
        cum.push(acc);
    }
    let mut rng = Rng(cfg.seed);
    let mut out = Vec::new();
    let mut epoch = 0u64;
    let mut last_was_checkpoint = false;
    for i in 0..cfg.record_count {
        let mut r: WireRecord = bytemuck::Zeroable::zeroed();
        if (i + 1) % cfg.barrier_every == 0 {
            epoch += 1;
            r.sequence_id = epoch;
            r.timestamp_ns = T0 + i * 500_000;
            r.status_flag = status::CHECKPOINT;
            seal(&mut r, cfg.crc);
            out.push(r);
            last_was_checkpoint = true;
            continue;
        }
        last_was_checkpoint = false;
        let (w0, w1, w2, w3) = (rng.next(), rng.next(), rng.next(), rng.next());
        r.sequence_id = i + 1;
        r.timestamp_ns = T0 + i * 500_000 + (w0 % 250_000);
        if i % 997 == 500 {
            r.timestamp_ns -= 120_000_000_000;
        }
        r.domain_id = match cfg.dist {
            Dist::Uniform => (w1 % n) as u32,
            Dist::Zipf => {
                let x = w1 % cum[n as usize - 1];
                let rank = cum.iter().position(|&c| c > x).unwrap();
                perm[rank] as u32
            }
        };
        r.category_code = (5411 + ((w2 >> 48) % 16)) as u16;
        r.status_flag = if cfg.poison_every > 0 && (i + 1) % cfg.poison_every == 0 { status::POISON } else { status::NORMAL };
        r.layout_id = 1;
        r.primary_value = if (w2 >> 32) % 1000 == 0 {
            500_001 + (w2 % 2_000_000) as i64
        } else if (w2 >> 32) % 200 == 1 {
            -(((w2 % 20_000) + 100) as i64)
        } else {
            ((w2 % 20_000) + 100) as i64
        };
        r.secondary_value = if w3 % 500 == 0 { w3 >> 16 } else { once(cfg.seed ^ r.domain_id as u64) & 0xFFFF_FFFF };
        r.payload[0..8].copy_from_slice(&(w0 >> 32).to_le_bytes());
        r.payload[8..12].copy_from_slice(&((w1 >> 40) as u32).to_le_bytes());
        r.payload[12..14].copy_from_slice(&840u16.to_le_bytes());
        r.payload[14] = 5;
        r.payload[15] = 1;
        seal(&mut r, cfg.crc);
        out.push(r);
    }
    if !last_was_checkpoint {
        let mut r: WireRecord = bytemuck::Zeroable::zeroed();
        r.sequence_id = epoch + 1;
        r.timestamp_ns = T0 + cfg.record_count * 500_000;
        r.status_flag = status::CHECKPOINT;
        seal(&mut r, cfg.crc);
        out.push(r);
    }
    let mut e: WireRecord = bytemuck::Zeroable::zeroed();
    e.status_flag = status::END_OF_STREAM;
    seal(&mut e, cfg.crc);
    out.push(e);
    out
}

fn golden(dist: Dist, barrier_every: u64) -> Config {
    Config { seed: GOLDEN_SEED, record_count: 10_000, slot_count: 3000, barrier_every, poison_every: 997, dist, zipf_contiguous: false, crc: true }
}

fn first_diff(a: &[WireRecord], b: &[WireRecord]) -> Option<usize> {
    (0..a.len().min(b.len())).find(|&i| a[i] != b[i]).or(if a.len() != b.len() { Some(a.len().min(b.len())) } else { None })
}

// @spec NC-LIB-CONF-010
#[test]
fn splitmix64_reference_values() {
    assert_eq!(SplitMix64::new(0).next(), 0xE220_A839_7B1D_CDAF);
    let mut r = SplitMix64::new(1_234_567);
    assert_eq!([r.next(), r.next(), r.next()], [6_457_827_717_110_365_317, 3_203_168_211_198_807_973, 9_817_491_932_198_370_423]);
    assert_eq!(splitmix64_once(0), 0xE220_A839_7B1D_CDAF);
}

// @spec NC-LIB-CONF-010, NC-LIB-CONF-011
#[test]
fn uniform_stream_matches_the_oracle_byte_for_byte() {
    let cfg = golden(Dist::Uniform, 2500);
    let got = generate(&cfg);
    assert_eq!(first_diff(&got, &oracle(&cfg)), None);
    let cfg = Config { crc: false, poison_every: 0, ..golden(Dist::Uniform, 700) };
    assert_eq!(first_diff(&generate(&cfg), &oracle(&cfg)), None);
}

// @spec NC-LIB-CONF-012
#[test]
fn zipf_stream_matches_the_oracle_byte_for_byte() {
    for contiguous in [false, true] {
        let cfg = Config { slot_count: 50, record_count: 3000, zipf_contiguous: contiguous, ..golden(Dist::Zipf, 1000) };
        assert_eq!(first_diff(&generate(&cfg), &oracle(&cfg)), None, "contiguous = {contiguous}");
    }
    let cfg = golden(Dist::Zipf, 2500);
    assert_eq!(first_diff(&generate(&cfg), &oracle(&cfg)), None);
}

// @spec NC-LIB-CONF-013
#[test]
fn late_records_at_residue_500_of_997() {
    let recs = generate(&golden(Dist::Uniform, 2500));
    let late: Vec<usize> = (0..10_000).filter(|&i| recs[i].timestamp_ns < T0 + i as u64 * 500_000).collect();
    assert_eq!(late, vec![500, 1497, 2494, 3491, 4488, 5485, 6482, 7479, 8476, 9473]);
}

// @spec NC-LIB-CONF-014
#[test]
fn checkpoints_final_checkpoint_and_end_of_stream() {
    let recs = generate(&golden(Dist::Uniform, 2500));
    assert_eq!(recs.len(), 10_001, "10,000 positions already end on a CHECKPOINT, so none is appended");
    for (k, i) in [2499usize, 4999, 7499, 9999].into_iter().enumerate() {
        let c = recs[i];
        assert_eq!((c.status_flag, c.sequence_id, c.timestamp_ns), (status::CHECKPOINT, k as u64 + 1, T0 + i as u64 * 500_000));
        assert_eq!((c.record_flags, c.record_crc32), (1, { let mut z = c; z.record_crc32 = 0; crc32(bytemuck::bytes_of(&z)) }));
    }
    let e = recs[10_000];
    assert_eq!((e.status_flag, e.sequence_id, e.timestamp_ns, e.layout_id), (status::END_OF_STREAM, 0, 0, 0));

    let cfg = Config { record_count: 10_100, ..golden(Dist::Uniform, 2500) };
    let recs = generate(&cfg);
    assert_eq!(recs.len(), 10_102, "a final CHECKPOINT is appended");
    let f = recs[10_100];
    assert_eq!((f.status_flag, f.sequence_id, f.timestamp_ns), (status::CHECKPOINT, 5, T0 + 10_100 * 500_000));
}

// @spec NC-LIB-CONF-020
#[test]
fn golden_fixture_shapes() {
    let g1 = g1();
    assert_eq!(g1, generate(&golden(Dist::Uniform, 2500)));
    assert_eq!(g2(), generate(&golden(Dist::Zipf, 2500)));
    assert_eq!(g1.len(), 10_001);
    let g3 = g3();
    assert_eq!(g3.len(), 10_001);
    let mutated = [100usize, 200, 300, 400, 501, 2600, 2700, 2800, 2900, 3000, 5100, 5200, 5300, 5400, 5500, 7600, 7700, 7800, 7900];
    for i in 0..10_001 {
        if mutated.contains(&i) {
            assert_ne!(g3[i], g1[i], "G3[{i}] is mutated");
        } else {
            assert_eq!(g3[i], g1[i], "G3[{i}] equals G1[{i}]");
        }
    }
    assert_eq!(g3[100].status_flag, 0x00);
    assert_eq!((g3[501].status_flag, g3[501].dlq_op_index, g3[501].domain_id), (status::POISON, 9, 99_999));
    assert_eq!(g3[501].record_crc32, g1[501].record_crc32 ^ 0xFFFF_FFFF, "i = 501: CRC inverted, not recomputed");
    assert_eq!((g3[5500].status_flag, g3[5500].sequence_id, g3[5500].timestamp_ns), (status::CHECKPOINT, 2, g1[5500].timestamp_ns));
    assert_eq!((g3[7700].status_flag, g3[7700].payload[0]), (status::TICK, 1));
    assert_eq!(g3[7800].timestamp_ns, 0);
}

// @spec NC-LIB-CONF-023
#[test]
fn crash_fixture_k1_has_ten_epochs() {
    let k1 = k1();
    assert_eq!(k1, generate(&golden(Dist::Uniform, 1000)));
    assert_eq!(k1.len(), 10_001);
    assert_eq!(k1.iter().filter(|r| r.status_flag == status::CHECKPOINT).count(), 10);
}

// @spec NC-LIB-CONF-010
#[test]
fn streamed_generation_writes_the_same_bytes_as_generate() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("datagen-stream");
    std::fs::create_dir_all(&dir).unwrap();
    let mut zipf_tail = golden(Dist::Zipf, 2500);
    zipf_tail.record_count = 12_345; // final CHECKPOINT appended after the loop
    for (name, cfg) in [("g1", golden(Dist::Uniform, 2500)), ("zipf-tail", zipf_tail)] {
        let path = dir.join(format!("{name}.bin"));
        let n = write_stream(&path, &cfg).unwrap();
        let want = generate(&cfg);
        assert_eq!(n, want.len() as u64, "{name}: record count");
        assert!(std::fs::read(&path).unwrap() == bytemuck::cast_slice::<WireRecord, u8>(&want), "{name}: bytes differ");
    }
}
