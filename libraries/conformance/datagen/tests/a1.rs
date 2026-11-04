//! The application stream `A1` (conformance-design §4.4), checked against an independent oracle
//! written from the design text, and the golden streams it must leave unchanged.
use nc_abi::{bytemuck, WireRecord};
use std::path::PathBuf;
use std::process::Command;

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

fn sealed(mut r: WireRecord) -> WireRecord {
    r.record_flags = 1;
    r.record_crc32 = 0;
    r.record_crc32 = crc32(bytemuck::bytes_of(&r));
    r
}

const T0: u64 = 1_700_000_000_000_000_000;

/// `A1` from conformance-design §4.4.
fn oracle() -> Vec<WireRecord> {
    let mut rng = Rng(0x4E41_4E4F_5441_4C59);
    let mut out = Vec::new();
    let mut epoch = 0;
    for i in 0..10_000u64 {
        let mut r: WireRecord = bytemuck::Zeroable::zeroed();
        if (i + 1) % 2500 == 0 {
            epoch += 1;
            r.sequence_id = epoch;
            r.timestamp_ns = T0 + i * 500_000;
            r.status_flag = 0xFF;
            out.push(sealed(r));
            continue;
        }
        let (w0, w1, w2, w3) = (rng.next(), rng.next(), rng.next(), rng.next());
        r.sequence_id = i + 1;
        r.timestamp_ns = T0 + i * 500_000 + w0 % 250_000;
        r.domain_id = (w1 % 2000) as u32;
        r.category_code = if i % 1009 == 17 { 0 } else { 1 + ((w2 >> 48) % 3) as u16 };
        r.status_flag = 0x01;
        r.layout_id = 0x80;
        r.primary_value = (w2 % 5_000) as i64 - 1_000;
        r.secondary_value = w3;
        for (k, w) in [w0, w1, w2, w3, !w0, !w1, !w2, !w3].into_iter().enumerate() {
            r.payload[k * 8..k * 8 + 8].copy_from_slice(&w.to_le_bytes());
        }
        r.payload[0..4].copy_from_slice(&((w3 % 70_000) as u32).to_le_bytes());
        r.payload[5..7].copy_from_slice(&((w3 >> 40) as u16).to_le_bytes());
        match i % 997 {
            300 => r.layout_id = 0x81,
            600 => r.layout_id = 1,
            900 => r.domain_id = 2000,
            _ => {}
        }
        out.push(sealed(r));
    }
    let mut eos: WireRecord = bytemuck::Zeroable::zeroed();
    eos.status_flag = 0xFE;
    out.push(sealed(eos));
    out
}

// @spec NC-LIB-CONF-033
#[test]
fn a1_is_the_stream_of_section_4_4_byte_for_byte() {
    let got = nc_datagen::a1();
    let want = oracle();
    assert_eq!(got.len(), 10_001);
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        assert_eq!(g, w, "record {i}");
    }
    // The stream exercises what it is for: four barriers, the REJECT, count-only, foreign-layout,
    // mismatched-layout and out-of-range positions, and a units alert.
    let data: Vec<&WireRecord> = got.iter().filter(|r| r.status_flag == 1).collect();
    assert_eq!(got.iter().filter(|r| r.status_flag == 0xFF).count(), 4);
    assert!(data.iter().any(|r| r.category_code == 0 && r.layout_id == 0x80));
    assert!(data.iter().any(|r| r.category_code == 2));
    assert!(data.iter().any(|r| r.layout_id == 0x81) && data.iter().any(|r| r.layout_id == 1));
    assert!(data.iter().any(|r| r.domain_id == 2000));
    assert!(data.iter().any(|r| r.payload_u32(0) >= 65_000));
}

// @spec NC-LIB-CONF-033
#[test]
fn the_golden_and_crash_streams_are_unchanged() {
    // SHA-256 of the G1, G2, G3 and K1 streams as the generator wrote them before A1 existed.
    let digest = |recs: &[WireRecord]| {
        let p = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("nc-datagen-a1-unchanged.bin");
        nc_datagen::write_file(&p, recs).unwrap();
        let o = Command::new("sha256sum").arg(&p).output().unwrap();
        String::from_utf8_lossy(&o.stdout).split_whitespace().next().unwrap().to_string()
    };
    for (name, recs, want) in [
        ("g1", nc_datagen::g1(), G1_SHA256),
        ("g2", nc_datagen::g2(), G2_SHA256),
        ("g3", nc_datagen::g3(), G3_SHA256),
        ("k1", nc_datagen::k1(), K1_SHA256),
    ] {
        assert_eq!(digest(&recs), want, "{name}");
    }
}

const G1_SHA256: &str = "308faea90cfb1722306eb7e7a012c5040f3528d0417c1e2a9bb152b3c3fc6f37";
const G2_SHA256: &str = "99f3882f45d4c483598c75f636fd982fbbf9a8f02627ad6ebec38595344e7cc5";
const G3_SHA256: &str = "488baaaeb92c74ce2d1d3e6a6ab2affac64a4c73b625732078b0317eadeecd76";
const K1_SHA256: &str = "586f43d7f64046bee4749a629b2f3fa3af306a44159e2f605989a8e05ba34527";

// @spec NC-LIB-CONF-033
#[test]
fn emit_a1_writes_the_generator_stream() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("nc-datagen-emit-a1");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("a1.bin");
    let o = Command::new(env!("CARGO_BIN_EXE_nc-datagen")).args(["emit", "a1", "--out", out.to_str().unwrap()]).output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(std::fs::read(&out).unwrap() == bytemuck::cast_slice::<WireRecord, u8>(&nc_datagen::a1()));
}
