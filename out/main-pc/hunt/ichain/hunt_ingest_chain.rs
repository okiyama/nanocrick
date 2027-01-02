//! Break hunt of 2027-01-01: seeded differential runs of a pipeline fed by `JsonlSource` (coat
//! check, dense interner, rejects file). For each case one uninterrupted run, then the same input
//! as a chain of runs stopped with `stop_at_epoch` under changing partition, batch size and ring,
//! with bytes appended to the sidecars and the sinks between two lives as a crash after a barrier
//! would leave them. Every file of the chain must equal the uninterrupted run's.
//!
//! Not part of the repository: copy to `crates/nanocrick-ingress/tests/hunt_ingest_chain.rs` and run
//! `HUNT_SEED=1 HUNT_CASES=200 cargo test -p nanocrick-ingress --test hunt_ingest_chain -- --nocapture`.
mod common;
use common::*;
use nc_ingress::{IngressConfig, JsonlInput, JsonlSource, Mapping};
use std::path::Path;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[self.below(xs.len() as u64) as usize]
    }
}

const PM: &str = "layout: fraud_auth\nslot_count: 8\ncoat_check: true\nfields:\n  sequence_id: { sequence: auto }\n  timestamp_ns: { from: t, timestamp: epoch_s }\n  domain_id: { from: a, intern: dense }\n  category_code: { from: c }\n  primary_value: { from: p }\n  secondary_value: { from: m, hash: xxh64 }\n";

fn input(g: &mut Rng) -> Vec<u8> {
    let mut s: Vec<u8> = Vec::new();
    if g.below(8) == 0 {
        s.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    }
    let n = g.pick(&[0u64, 1, 2, 7, 30, 80, 160]);
    let accounts = g.pick(&[1u64, 3, 8, 9, 12]);
    let mut t = 1000u64;
    for i in 0..n {
        t += g.pick(&[0u64, 1, 30, 61, 3600]);
        let line = match g.below(20) {
            0 => "not json".to_string(),
            1 => String::new(),
            2 => "   ".to_string(),
            3 => "[1,2]".to_string(),
            4 => format!("{{\"t\":{t},\"a\":\"u{}\",\"m\":\"shop\"}}", g.below(accounts)),
            5 => format!("{{\"t\":{t},\"a\":\"u{}\",\"p\":1.5,\"c\":5411,\"m\":\"shop\"}}", g.below(accounts)),
            6 => format!("{{\"t\":{t},\"a\":{},\"p\":5,\"c\":5411,\"m\":\"shop\"}}", g.below(accounts)),
            7 => format!("{{\"t\":{t},\"a\":\"u{}\",\"p\":5,\"c\":70000,\"m\":\"shop\"}}", g.below(accounts)),
            8 => format!("{{\"t\":{t},\"a\":\"u{}\",\"p\":900000,\"c\":5411,\"m\":\"far-{i}\",\"pad\":\"{}\"}}  ", g.below(accounts), "x".repeat(g.below(300) as usize)),
            9 => "\u{feff}{\"t\":1}".to_string(),
            _ => {
                let amount = g.pick(&[1i64, 100, 9_999, 500_000, 500_001, 900_000, -5]);
                format!("{{\"t\":{t},\"a\":\"u{}\",\"p\":{amount},\"c\":{},\"m\":\"shop{}\"}}", g.below(accounts), 5400 + g.below(20), g.below(4))
            }
        };
        s.extend_from_slice(line.as_bytes());
        if i + 1 < n || g.below(4) != 0 {
            s.extend_from_slice(if g.below(6) == 0 { b"\r\n" } else { b"\n" });
        }
    }
    s
}

#[derive(Clone, Copy, Debug)]
struct Cfg {
    every: Option<u64>,
    bytes: Option<u64>,
}

#[derive(Clone, Copy, Debug)]
struct Shape {
    partition: &'static [usize],
    batch: usize,
    ring: usize,
}

fn shape(g: &mut Rng) -> Shape {
    Shape { partition: g.pick(&[&[3usize][..], &[2, 1], &[1, 2], &[1, 1, 1]]), batch: g.pick(&[1usize, 2, 3, 7, 64, 4096]), ring: g.pick(&[1usize, 2, 8, 1024]) }
}

fn run_pipeline(dir: &Path, input: &Path, c: Cfg, sh: Shape, stop: Option<u64>) -> Result<nc_core::pipeline::RunReport, nc_core::NcError> {
    use nc_core::pipeline::{FileSink, Pipeline};
    let cfg = IngressConfig { slab: Some(dir.join("slab.bin")), interner: Some(dir.join("interner.bin")), rejects: Some(dir.join("rejects.jsonl")), barrier_every: c.every, barrier_bytes: c.bytes };
    let src = JsonlSource::open(Mapping::from_yaml(PM).unwrap(), JsonlInput::File(input.to_path_buf()), cfg)?;
    let mut b = Pipeline::builder()
        .source(src)
        .sink(FileSink::open_lazy(&dir.join("egress.bin")).unwrap())
        .dlq(FileSink::open_lazy(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(vec![nc_cli::fraud::spend(), nc_cli::fraud::velocity(), nc_cli::fraud::geo()])
        .partition(sh.partition)
        .batch_size(sh.batch)
        .ring_capacity(sh.ring)
        .profile(1)
        .layout(1)
        .slot_count(8);
    if let Some(e) = stop {
        b = b.stop_at_epoch(e);
    }
    b.build()?.run()
}

const FILES: [&str; 5] = ["egress.bin", "dlq.bin", "slab.bin", "interner.bin", "rejects.jsonl"];

fn export(dir: &Path) -> Vec<u8> {
    let out = dir.join("export.bin");
    let _ = std::fs::remove_file(&out);
    match nc_core::savepoint::export(&dir.join("sp"), &out) {
        Ok(_) => read(&out),
        Err(e) => e.code.as_bytes().to_vec(),
    }
}

#[test]
fn chains_of_stopped_runs_end_with_the_uninterrupted_files() {
    let seed: u64 = std::env::var("HUNT_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let cases: u64 = std::env::var("HUNT_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(20);
    let mut failed = 0;
    let (mut lives, mut commits) = (0u64, 0u64);
    for case in seed..seed + cases {
        let mut g = Rng(case);
        let bytes = input(&mut g);
        let c = Cfg { every: g.pick(&[None, Some(1), Some(2), Some(5), Some(17)]), bytes: g.pick(&[None, None, Some(1), Some(200), Some(4000)]) };
        let whole = scratch("hc-whole");
        let inp = write(&whole, "in.jsonl", &bytes);
        let rep = match run_pipeline(&whole, &inp, c, shape(&mut g), None) {
            Ok(r) => r,
            Err(e) => {
                println!("CASE {case}: the uninterrupted run failed: {} {}", e.code, e.detail);
                failed += 1;
                continue;
            }
        };
        commits += rep.epochs_committed;
        let want: Vec<Vec<u8>> = FILES.iter().map(|f| read(&whole.join(f))).collect();
        let want_export = export(&whole);
        for chain in 0..3 {
            let dir = scratch("hc-chain");
            let mut at = 0u64;
            let mut trail = Vec::new();
            let mut err = None;
            let mut done = false;
            for _ in 0..g.pick(&[1u64, 2, 3, 6]) {
                if at >= rep.last_epoch {
                    break;
                }
                let stop = at + 1 + g.below((rep.last_epoch - at).min(4));
                let sh = shape(&mut g);
                match run_pipeline(&dir, &inp, c, sh, Some(stop)) {
                    Ok(r) => {
                        lives += 1;
                        trail.push(format!("stop {stop} {sh:?} -> epoch {}", r.last_epoch));
                        if r.last_epoch < stop {
                            done = true;
                            break;
                        }
                        at = r.last_epoch;
                    }
                    Err(e) => {
                        err = Some(format!("stop {stop} {sh:?}: {} {}", e.code, e.detail));
                        break;
                    }
                }
                if g.below(2) == 0 {
                    for f in FILES {
                        let mut b = read(&dir.join(f));
                        b.extend_from_slice(&vec![0xA5u8; g.pick(&[1usize, 16, 128, 777])]);
                        std::fs::write(dir.join(f), b).unwrap();
                    }
                    trail.push("bytes appended".into());
                }
            }
            if err.is_none() && !done {
                let sh = shape(&mut g);
                match run_pipeline(&dir, &inp, c, sh, None) {
                    Ok(_) => lives += 1,
                    Err(e) => err = Some(format!("last run {sh:?}: {} {}", e.code, e.detail)),
                }
            }
            let mut bad: Vec<String> = FILES.iter().zip(&want).filter(|(f, w)| &read(&dir.join(f)) != *w).map(|(f, _)| f.to_string()).collect();
            if export(&dir) != want_export {
                bad.push("export".into());
            }
            if err.is_some() || !bad.is_empty() {
                failed += 1;
                println!("CASE {case} chain {chain} {c:?}: error {err:?}, differing {bad:?}, trail {trail:?}, kept {} and {}", whole.display(), dir.display());
            } else {
                let _ = std::fs::remove_dir_all(&dir);
            }
        }
        if failed == 0 {
            let _ = std::fs::remove_dir_all(&whole);
        }
    }
    println!("cases {cases} from seed {seed}: lives {lives}, commits of the uninterrupted runs {commits}, failed chains {failed}");
    assert_eq!(failed, 0);
}
