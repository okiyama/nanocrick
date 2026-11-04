//! In-memory hot path (fraud-velocity-design §1.2): the pipeline over records held in memory with
//! counting sinks and no barrier, so a run reads no file, writes no file and commits nothing. The
//! Rust cells run in this process; the Go cells run `BenchmarkHotPath` of `nc-go` through
//! `go test -bench`.
use crate::clock::raw_ns;
use nc_abi::{status, WireRecord};
use nc_core::pipeline::{Pipeline, RunReport, Sink, Source};
use nc_core::NcError;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

/// The chains of the in-memory cells.
pub const FRAUD: &str = "fraud";
/// The application chain (`tally.count,tally.limit`, conformance-design §3.4), Rust only.
pub const TALLY: &str = "tally";

/// One in-memory cell: (chain, stream, runtime, partition).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HotCell {
    pub chain: &'static str,
    /// `uniform` or `zipf` for the fraud chain, `a1x` for the tally chain.
    pub stream: &'static str,
    pub runtime: &'static str,
    pub partition: &'static str,
}

/// The cells, in report order: the fraud chain over both distributions in `nc-rust` (native and
/// c-ffi) and `nc-go`, then the tally chain in `nc-rust` (native and c-ffi).
pub fn hot_cells(dists: &[&'static str]) -> Vec<HotCell> {
    let mut v = Vec::new();
    for &stream in dists {
        for runtime in ["nc-rust-native", "nc-rust-c-ffi", "nc-go"] {
            for partition in crate::PARTITIONS {
                v.push(HotCell { chain: FRAUD, stream, runtime, partition });
            }
        }
    }
    for runtime in ["nc-rust-native", "nc-rust-c-ffi"] {
        for partition in ["2", "1,1"] {
            v.push(HotCell { chain: TALLY, stream: "a1x", runtime, partition });
        }
    }
    v
}

/// Serves records from memory.
struct MemSource {
    recs: Arc<Vec<WireRecord>>,
    pos: usize,
}

impl Source for MemSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let n = buf.len().min(self.recs.len() - self.pos);
        buf[..n].copy_from_slice(&self.recs[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.pos = record_index as usize;
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        Some(self.recs.len() as u64)
    }
}

/// Counts records without keeping them.
struct CountSink(u64);

impl Sink for CountSink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.0 += recs.len() as u64;
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        Ok(self.0)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.0 = record_count;
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        Ok(self.0)
    }
}

/// The fraud stream of the end-to-end fixture (`records` positions, `slots` slots, `G1` seed,
/// `poison_every = 997`, CRC on) without its CHECKPOINT records, ending with END_OF_STREAM.
pub fn fraud_stream(dist: &str, records: u64, slots: u64) -> Vec<WireRecord> {
    let cfg = nc_datagen::Config {
        seed: nc_datagen::GOLDEN_SEED,
        record_count: records,
        slot_count: slots,
        barrier_every: u64::MAX,
        poison_every: 997,
        dist: if dist == "zipf" { nc_datagen::Dist::Zipf } else { nc_datagen::Dist::Uniform },
        zipf_contiguous: false,
        crc: true,
    };
    let mut v = Vec::with_capacity(records as usize + 1);
    nc_datagen::generate_each(&cfg, |r| {
        if r.status_flag != status::CHECKPOINT {
            v.push(*r);
        }
        Ok::<(), std::convert::Infallible>(())
    })
    .unwrap_or_else(|e| match e {});
    v
}

/// The tally stream: the records of `A1` other than its CHECKPOINTs and END_OF_STREAM, repeated
/// until at least `records` are queued, then END_OF_STREAM; it runs over `A1_SLOTS` slots.
pub fn tally_stream(records: u64) -> Vec<WireRecord> {
    let a1 = nc_datagen::a1();
    let body: Vec<WireRecord> = a1.iter().copied().filter(|r| !nc_core::validate::is_control(r.status_flag)).collect();
    let eos = *a1.last().expect("A1 ends with END_OF_STREAM");
    let mut v = Vec::with_capacity(records as usize + body.len() + 1);
    while (v.len() as u64) < records {
        v.extend_from_slice(&body);
    }
    v.push(eos);
    v
}

/// One timed in-process run: (monotonic-raw nanoseconds, report).
pub fn run_rust(cell: &HotCell, recs: &Arc<Vec<WireRecord>>, slots: u64, scratch: &Path) -> Result<(u64, RunReport), String> {
    let c_ffi = cell.runtime == "nc-rust-c-ffi";
    let (names, layout, profile): (&[&str], u8, u16) = if cell.chain == TALLY {
        (&["tally.count", "tally.limit"], nc_datagen::A1_LAYOUT, 0x8000)
    } else {
        (&["fraud.spend", "fraud.velocity", "fraud.geo"], nc_abi::layout::FRAUD_AUTH, nc_abi::profile::ACCOUNT)
    };
    let ops = names.iter().map(|n| nc_cli::operator_by_name(n, c_ffi).ok_or_else(|| format!("no operator {n}"))).collect::<Result<Vec<_>, _>>()?;
    let partition: Vec<usize> = cell.partition.split(',').map(|x| x.parse().unwrap()).collect();
    let _ = std::fs::remove_dir_all(scratch);
    std::fs::create_dir_all(scratch).map_err(|e| e.to_string())?;
    let p = Pipeline::builder()
        .source(MemSource { recs: recs.clone(), pos: 0 })
        .sink(CountSink(0))
        .dlq(CountSink(0))
        .savepoint(scratch.join("sp"))
        .operators(ops)
        .partition(&partition)
        .layout(layout)
        .profile(profile)
        .slot_count(slots)
        .build()
        .map_err(|e| e.to_string())?;
    let t = raw_ns();
    let rep = p.run().map_err(|e| e.to_string())?;
    Ok((raw_ns() - t, rep))
}

/// One Go run's result line: (partition, ns, records_in, out, dlq, dropped, control).
pub type GoRun = (&'static str, u64, [u64; 5]);

/// The `nc-go` source directory of this repository.
pub fn go_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../libraries/runtimes/nc-go")
}

/// Runs `BenchmarkHotPath` `runs` times per partition over `fixture` with `go test` (the
/// toolchain on `PATH`, offline, with the module's `env.sh` settings). `Err` carries a one-line
/// reason: `toolchain missing: go` when `go version` does not run.
pub fn run_go(fixture: &Path, slots: u64, runs: usize) -> Result<Vec<GoRun>, String> {
    if !Command::new("go").arg("version").output().map(|o| o.status.success()).unwrap_or(false) {
        return Err("toolchain missing: go".into());
    }
    let dir = go_dir();
    let out = Command::new("go")
        .args(["test", "-run", "^$", "-bench", "^BenchmarkHotPath$", "-benchtime", "1x", "-count", &runs.to_string()])
        .current_dir(&dir)
        .env("GOFLAGS", "-mod=mod")
        .env("GOPATH", dir.join(".gopath"))
        .env("GOCACHE", dir.join(".gocache"))
        .env("GOTOOLCHAIN", "local")
        .env("GOPROXY", "off")
        .env("NC_HOTPATH_FIXTURE", fixture)
        .env("NC_HOTPATH_SLOTS", slots.to_string())
        .output()
        .map_err(|e| format!("go test: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        return Err(format!("go test failed: {}", crate::one_line_tail(&text)));
    }
    let v = parse_go_bench(&text);
    if v.len() != 3 * runs {
        return Err(format!("go test printed {} BenchmarkHotPath results, expected {}", v.len(), 3 * runs));
    }
    Ok(v)
}

/// Parses `BenchmarkHotPath/p3-16  1  N ns/op  X ns/record  N raw-ns  N in  N out  N dlq  N dropped  N control` lines.
pub fn parse_go_bench(text: &str) -> Vec<GoRun> {
    let mut v = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("BenchmarkHotPath/") else { continue };
        let mut f = rest.split_whitespace();
        let Some(name) = f.next() else { continue };
        let partition = match name.split('-').next() {
            Some("p3") => "3",
            Some("p21") => "2,1",
            Some("p111") => "1,1,1",
            _ => continue,
        };
        let words: Vec<&str> = f.collect();
        let metric = |unit: &str| words.windows(2).find(|w| w[1] == unit).and_then(|w| w[0].parse::<f64>().ok()).map(|x| x as u64);
        if let (Some(ns), Some(i), Some(o), Some(d), Some(dr), Some(c)) =
            (metric("raw-ns"), metric("in"), metric("out"), metric("dlq"), metric("dropped"), metric("control"))
        {
            v.push((partition, ns, [i, o, d, dr, c]));
        }
    }
    v
}

/// Writes `recs` back to back to `path`.
pub fn write_records(path: &Path, recs: &[WireRecord]) -> std::io::Result<()> {
    std::fs::write(path, nc_abi::bytemuck::cast_slice::<WireRecord, u8>(recs))
}

/// A report's counters: records in, out, DLQ, dropped, control.
pub fn counters(r: &RunReport) -> [u64; 5] {
    [r.records_in, r.records_out, r.records_dlq, r.records_dropped, r.records_control]
}
