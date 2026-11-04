//! Fraud-velocity benchmark harness (fraud-velocity-design §1.1): the `NC-LIB-CONF` reference
//! chain over `{uniform, zipf} × runtime × partition`, every timed run verified against the
//! `nc-rust --partition 3` baseline digests before its time is kept.
use nc_conformance::cell::{json_field, one_line, resolve, Digests, Exe, NotRun, RunDir, RunSpec, Runtime, Tally};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub const DISTS: [&str; 2] = ["uniform", "zipf"];
pub const PARTITIONS: [&str; 3] = ["3", "2,1", "1,1,1"];

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub dist: &'static str,
    pub runtime: Runtime,
    pub partition: &'static str,
}

pub fn cells() -> Vec<Cell> {
    let mut v = Vec::new();
    for dist in DISTS {
        for runtime in Runtime::ALL {
            for partition in PARTITIONS {
                v.push(Cell { dist, runtime, partition });
            }
        }
    }
    v
}

pub struct Options {
    pub out: PathBuf,
    pub records: u64,
    pub slots: u64,
    pub barrier: u64,
    pub runs: usize,
    pub dists: Vec<String>,
    pub nc_rust: Option<PathBuf>,
    pub results: Option<PathBuf>,
    /// `--host`: replaces the detected host line (CPU model and platform) in RESULTS.md.
    pub host: Option<String>,
}

impl Options {
    pub fn defaults() -> Options {
        Options {
            out: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/bench"),
            records: 10_000_000,
            slots: 1_000_000,
            barrier: 250_000,
            runs: 3,
            dists: vec![],
            nc_rust: None,
            results: None,
            host: None,
        }
    }
}

fn config(o: &Options, dist: &str) -> nc_datagen::Config {
    nc_datagen::Config {
        seed: nc_datagen::GOLDEN_SEED,
        record_count: o.records,
        slot_count: o.slots,
        barrier_every: o.barrier,
        poison_every: 997,
        dist: if dist == "zipf" { nc_datagen::Dist::Zipf } else { nc_datagen::Dist::Uniform },
        zipf_contiguous: false,
        crc: true,
    }
}

/// The `<fixture>.meta` sidecar: every generator parameter and the `nc-datagen` version.
fn fixture_meta(cfg: &nc_datagen::Config, dist: &str) -> String {
    format!(
        "seed={:#018x}\nrecord_count={}\nslot_count={}\nbarrier_every={}\ndist={dist}\nzipf_contiguous={}\npoison_every={}\ncrc={}\nnc-datagen={}\n",
        cfg.seed,
        cfg.record_count,
        cfg.slot_count,
        cfg.barrier_every,
        cfg.zipf_contiguous,
        cfg.poison_every,
        if cfg.crc { "on" } else { "off" },
        nc_datagen::VERSION
    )
}

fn meta_path(fixture: &Path) -> PathBuf {
    let mut p = fixture.as_os_str().to_owned();
    p.push(".meta");
    PathBuf::from(p)
}

/// A reason as one Markdown table cell: one line, `|` escaped.
fn md_cell(s: &str) -> String {
    one_line(s).replace('|', "\\|")
}

/// The filesystem type of the longest `/proc/mounts` mount point containing `dir`.
fn filesystem_of(dir: &Path) -> String {
    let unescape = |s: &str| {
        let mut out = String::new();
        let mut it = s.chars().peekable();
        while let Some(c) = it.next() {
            if c == '\\' {
                let oct: String = (0..3).filter_map(|_| it.next()).collect();
                match u8::from_str_radix(&oct, 8) {
                    Ok(b) => out.push(b as char),
                    Err(_) => out.push_str(&oct),
                }
            } else {
                out.push(c);
            }
        }
        out
    };
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    mounts
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            (f.len() >= 3).then(|| (PathBuf::from(unescape(f[1])), f[2].to_string()))
        })
        .filter(|(m, _)| dir.starts_with(m))
        .max_by_key(|(m, _)| m.components().count())
        .map(|(_, t)| t)
        .unwrap_or_else(|| "unknown".into())
}

/// Bytes of a generated stream: positions, a final CHECKPOINT when the last position is not one, END_OF_STREAM.
fn stream_len(o: &Options) -> u64 {
    (o.records + u64::from(o.records % o.barrier != 0) + 1) * 128
}

/// One timed run that matched the baseline.
struct Timed {
    wall_ns: u128,
    records_in: u64,
}

impl Timed {
    fn per_s(&self) -> f64 {
        self.records_in as f64 / (self.wall_ns as f64 / 1e9)
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

fn read_trim(p: &str) -> String {
    std::fs::read_to_string(p).map(|s| s.trim().to_string()).unwrap_or_default()
}

/// (platform line, CPU model, memory).
fn platform() -> (String, String, String) {
    let os = read_trim("/proc/sys/kernel/osrelease");
    let plat = if os.to_lowercase().contains("microsoft") { "WSL2" } else { "native Linux" };
    let cpu = std::fs::read_to_string("/proc/cpuinfo")
        .unwrap_or_default()
        .lines()
        .find_map(|l| l.strip_prefix("model name").map(|r| r.trim_start_matches([' ', '\t', ':']).to_string()))
        .unwrap_or_else(|| "unknown CPU".into());
    let mem = std::fs::read_to_string("/proc/meminfo")
        .unwrap_or_default()
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:").map(|r| r.trim().to_string()))
        .unwrap_or_default();
    (format!("{plat} (kernel {os})"), cpu, mem)
}

/// Runs the benchmark; returns the exit code (0 all cells timed, 1 any mismatch or failure,
/// 2 none failed but cells unavailable).
// @spec NC-GYM-FRAUD-001, NC-GYM-FRAUD-002
pub fn run(o: &Options, print: &mut dyn FnMut(&str)) -> i32 {
    let t0 = Instant::now();
    let load_start = read_trim("/proc/loadavg");
    let mut tally = Tally::default();
    if o.runs < 3 {
        print("FAIL: --runs must be at least 3");
        return 64;
    }
    let fx_dir = o.out.join("fixtures");
    if let Err(e) = std::fs::create_dir_all(&fx_dir) {
        print(&format!("FAIL: {}: {e}", fx_dir.display()));
        return 1;
    }
    let tsv_path = o.out.join("results.tsv");
    let mut tsv = match std::fs::File::create(&tsv_path) {
        Ok(f) => std::io::BufWriter::new(f),
        Err(e) => {
            print(&format!("FAIL: {}: {e}", tsv_path.display()));
            return 1;
        }
    };
    let _ = writeln!(tsv, "dist\truntime\tpartition\trun\tstatus\twall_ns\trecords_in\trecords_per_s\tdetail");
    let mut exes: BTreeMap<Runtime, Result<Exe, NotRun>> = BTreeMap::new();
    for rt in Runtime::ALL {
        exes.insert(rt, resolve(rt, o.nc_rust.as_deref()));
    }
    let mut medians: Vec<(Cell, usize, f64, f64, f64, f64)> = Vec::new(); // cell, runs, median wall s, median rec/s, min, max
    let mut baselines: Vec<(String, Digests)> = Vec::new();
    let mut unavailable: Vec<(Cell, String)> = Vec::new();
    let mut bad_runs: Vec<(Cell, usize, &'static str, String)> = Vec::new(); // cell, run, status, reason
    for dist in DISTS.iter().copied().filter(|d| o.dists.is_empty() || o.dists.iter().any(|x| x == d)) {
        let cfg = config(o, dist);
        let input = fx_dir.join(format!("{dist}-r{}-s{}-b{}.bin", o.records, o.slots, o.barrier));
        let meta = fixture_meta(&cfg, dist);
        let reusable = std::fs::metadata(&input).map(|m| m.len()).ok() == Some(stream_len(o))
            && std::fs::read_to_string(meta_path(&input)).ok().as_deref() == Some(meta.as_str());
        if !reusable {
            let t = Instant::now();
            let _ = std::fs::remove_file(meta_path(&input));
            if let Err(e) = nc_datagen::write_stream(&input, &cfg).and_then(|_| std::fs::write(meta_path(&input), &meta)) {
                print(&format!("FAIL: {}: {e}", input.display()));
                return 1;
            }
            print(&format!("generated {} in {:.1} s", input.display(), t.elapsed().as_secs_f64()));
        }
        let spec = |partition: &str| RunSpec { chain: &nc_conformance::cell::FRAUD_CHAIN, slots: o.slots, partition: partition.into(), batch: None, ring: None, verify_ownership: false };
        // Baseline: nc-rust --operator-impl native --partition 3, untimed, before any timed run.
        let base = match &exes[&Runtime::RustNative] {
            Ok(exe) => (|| -> Result<Digests, String> {
                let d = RunDir::fresh(o.out.join("runs/baseline")).map_err(|e| e.to_string())?;
                let r = d.run(exe, &input, &spec("3"), None)?;
                if !r.status.success() {
                    return Err(format!("baseline run failed: {}", r.stop_line()));
                }
                let g = d.digests(exe, None)?;
                let _ = std::fs::remove_dir_all(&d.0);
                Ok(g)
            })(),
            Err(e) => Err(e.reason().to_string()),
        };
        let base = match base {
            Ok(b) => b,
            Err(e) => {
                print(&format!("FAIL: {dist} baseline: {}", one_line(&e)));
                return 1;
            }
        };
        print(&format!("{dist} baseline nc-rust native p=3: egress {} dlq {} export {}", base.egress, base.dlq, base.export));
        baselines.push((dist.to_string(), base.clone()));
        for c in cells().into_iter().filter(|c| c.dist == dist) {
            tally.total += 1;
            let exe = match &exes[&c.runtime] {
                Ok(e) => e,
                Err(why) => {
                    tally.not_run(c.runtime.slug(), why, 1);
                    let r = why.reason();
                    match why {
                        NotRun::Unavailable(_) => {
                            unavailable.push((c, r.to_string()));
                            let _ = writeln!(tsv, "{dist}\t{}\t{}\t\tunavailable\t\t\t\t{r}", c.runtime.slug(), c.partition);
                        }
                        NotRun::Failed(_) => {
                            print(&format!("FAILED {dist} {} p={}: {r}", c.runtime.slug(), c.partition));
                            bad_runs.push((c, 0, "failed", r.to_string()));
                            let _ = writeln!(tsv, "{dist}\t{}\t{}\t\tfailed\t\t\t\t{r}", c.runtime.slug(), c.partition);
                        }
                    }
                    continue;
                }
            };
            let mut timed = Vec::new();
            let mut cell_ok = true;
            for run in 1..=o.runs {
                let res = (|| -> Result<Result<Timed, Vec<&'static str>>, String> {
                    let d = RunDir::fresh(o.out.join("runs/cell")).map_err(|e| e.to_string())?;
                    let r = d.run(exe, &input, &spec(c.partition), None)?;
                    if !r.status.success() {
                        return Err(format!("run failed ({}): {}", r.status, r.stop_line()));
                    }
                    let records_in = json_field(&r.stop_line(), "records_in").and_then(|v| v.parse().ok()).ok_or("no records_in in the stop line")?;
                    let got = d.digests(exe, None)?;
                    let bad = got.differing(&base);
                    if bad.is_empty() {
                        let _ = std::fs::remove_dir_all(&d.0);
                        return Ok(Ok(Timed { wall_ns: r.wall.as_nanos(), records_in }));
                    }
                    // Kept for inspection.
                    let kept = o.out.join("runs/mismatch").join(format!("{dist}-{}-p{}-run{run}", c.runtime.slug(), c.partition.replace(',', "_")));
                    let _ = std::fs::remove_dir_all(&kept);
                    std::fs::create_dir_all(o.out.join("runs/mismatch")).and_then(|_| std::fs::rename(&d.0, &kept)).map_err(|e| format!("keeping {}: {e}", kept.display()))?;
                    Ok(Err(bad))
                })();
                let id = format!("{dist}\t{}\t{}\t{run}", c.runtime.slug(), c.partition);
                match res {
                    Ok(Ok(t)) => {
                        let _ = writeln!(tsv, "{id}\tmatch\t{}\t{}\t{:.0}\t", t.wall_ns, t.records_in, t.per_s());
                        timed.push(t);
                    }
                    Ok(Err(bad)) => {
                        cell_ok = false;
                        print(&format!("MISMATCH {dist} {} p={} run {run}: {} differ from the baseline; timing discarded", c.runtime.slug(), c.partition, bad.join(",")));
                        let _ = writeln!(tsv, "{id}\tmismatch\t\t\t\t{}", bad.join(","));
                        bad_runs.push((c, run, "mismatch", bad.join(",")));
                    }
                    Err(m) => {
                        let m = one_line(&m);
                        cell_ok = false;
                        print(&format!("FAILED {dist} {} p={} run {run}: {m}", c.runtime.slug(), c.partition));
                        let _ = writeln!(tsv, "{id}\tfailed\t\t\t\t{m}");
                        bad_runs.push((c, run, "failed", m));
                    }
                }
            }
            if cell_ok {
                tally.passed += 1;
                let rates: Vec<f64> = timed.iter().map(Timed::per_s).collect();
                let walls: Vec<f64> = timed.iter().map(|t| t.wall_ns as f64 / 1e9).collect();
                let (lo, hi) = rates.iter().fold((f64::MAX, 0f64), |(a, b), &x| (a.min(x), b.max(x)));
                let (mw, mr) = (median(walls), median(rates));
                print(&format!("{dist} {} p={}: {} runs match the baseline; median {:.3} s, {:.2} M records/s", c.runtime.slug(), c.partition, timed.len(), mw, mr / 1e6));
                medians.push((c, timed.len(), mw, mr, lo, hi));
            } else {
                tally.failed += 1;
            }
        }
    }
    let _ = tsv.flush();
    let summary = tally.summary("cells", t0.elapsed());
    if let Some(path) = &o.results {
        let load = format!("`{load_start}` at start, `{}` at end", read_trim("/proc/loadavg"));
        let md = results_md(o, &medians, &baselines, &unavailable, &bad_runs, &summary, &load);
        if let Err(e) = std::fs::write(path, md) {
            print(&format!("FAIL: {}: {e}", path.display()));
            return 1;
        }
        print(&format!("wrote {}", path.display()));
    }
    print(&summary);
    tally.exit()
}

fn results_md(
    o: &Options,
    medians: &[(Cell, usize, f64, f64, f64, f64)],
    baselines: &[(String, Digests)],
    unavailable: &[(Cell, String)],
    bad_runs: &[(Cell, usize, &'static str, String)],
    summary: &str,
    load: &str,
) -> String {
    let (plat, cpu, mem) = platform();
    let host = o.host.clone().unwrap_or_else(|| format!("{cpu}, {plat}"));
    let out_dir = o.out.canonicalize().unwrap_or_else(|_| o.out.clone());
    let rev = std::process::Command::new("git")
        .args(["-C", env!("CARGO_MANIFEST_DIR"), "rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|x| x.status.success())
        .map(|x| String::from_utf8_lossy(&x.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".into());
    let mut s = String::new();
    let _ = writeln!(s, "# fraud-velocity — Results\n");
    let _ = writeln!(s, "Written by `fraud-bench --results` (`fraud-velocity-design.md` §1.1). Measurements, not requirements.\n");
    let _ = writeln!(s, "## Platform\n");
    let _ = writeln!(s, "- **Platform**: {plat}");
    let _ = writeln!(s, "- **Host**: {host}");
    let _ = writeln!(s, "- **CPU (detected)**: {cpu}");
    let _ = writeln!(s, "- **Memory visible to the OS**: {mem}");
    let _ = writeln!(s, "- **Source revision**: `{rev}`; `nc-rust` release build");
    let _ = writeln!(s, "- **Load average** (`/proc/loadavg`): {load}");
    let _ = writeln!(s, "- **Results directory**: `{}` (filesystem `{}`, from `/proc/mounts`)", out_dir.display(), filesystem_of(&out_dir));
    let _ = writeln!(
        s,
        "- **Page cache**: not controlled; each fixture is generated, or read by the untimed baseline run, immediately before its timed runs\n"
    );
    let _ = writeln!(s, "## Fixture and method\n");
    let _ = writeln!(
        s,
        "- `nc-datagen` with the `G1` seed `0x4E41_4E4F_4352_4B01`, `poison_every = 997`, CRC on; {} positions, `slot_count = {}`, `barrier_every = {}` ({} bytes per fixture)",
        o.records,
        o.slots,
        o.barrier,
        stream_len(o)
    );
    let _ = writeln!(s, "- Chain `fraud.spend,fraud.velocity,fraud.geo`, profile `account`, layout `fraud_auth`, default `--batch 4096 --ring 1024`, `--verify-ownership` omitted");
    let _ = writeln!(s, "- {} timed runs per cell, each in fresh sink and savepoint files, each verified against the baseline digests before its time is kept", o.runs);
    let _ = writeln!(s, "- Time: wall clock from spawning `run` to its exit; throughput: `records_in` of the stop line (every consumed record, control records included) / time\n");
    let _ = writeln!(s, "## Throughput (median of runs)\n");
    let _ = writeln!(s, "| Distribution | Runtime | Partition | Runs | Median wall (s) | Median throughput (M records/s) | Min–max (M records/s) |");
    let _ = writeln!(s, "|---|---|---|---|---|---|---|");
    for (c, n, w, r, lo, hi) in medians {
        let _ = writeln!(s, "| {} | {} | {} | {n} | {w:.3} | {:.2} | {:.2}–{:.2} |", c.dist, c.runtime.slug(), c.partition, r / 1e6, lo / 1e6, hi / 1e6);
    }
    let _ = writeln!(s, "\n## Baseline digests (`nc-rust --operator-impl native --partition 3`)\n");
    let _ = writeln!(s, "| Distribution | `egress.bin` SHA-256 | `dlq.bin` SHA-256 | `savepoint export` SHA-256 |");
    let _ = writeln!(s, "|---|---|---|---|");
    for (d, g) in baselines {
        let _ = writeln!(s, "| {d} | `{}` | `{}` | `{}` |", g.egress, g.dlq, g.export);
    }
    if !bad_runs.is_empty() {
        let _ = writeln!(s, "\n## Cells with failed or mismatched runs\n");
        let _ = writeln!(s, "Their timings are discarded; a mismatched run's directory is kept under `runs/mismatch/` of the results directory.\n");
        let _ = writeln!(s, "| Distribution | Runtime | Partition | Run | Status | Reason |");
        let _ = writeln!(s, "|---|---|---|---|---|---|");
        for (c, run, status, why) in bad_runs {
            let run = if *run == 0 { "–".to_string() } else { format!("run {run}") };
            let _ = writeln!(s, "| {} | {} | {} | {run} | {status} | {} |", c.dist, c.runtime.slug(), c.partition, md_cell(why));
        }
    }
    if !unavailable.is_empty() {
        let _ = writeln!(s, "\n## Cells not run\n");
        let _ = writeln!(s, "| Distribution | Runtime | Partition | Reason |");
        let _ = writeln!(s, "|---|---|---|---|");
        for (c, why) in unavailable {
            let _ = writeln!(s, "| {} | {} | {} | {} |", c.dist, c.runtime.slug(), c.partition, md_cell(why));
        }
    }
    let _ = writeln!(s, "\n## Verdict\n\n`{summary}`");
    s
}

/// Parses the CLI into options.
pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut o = Options::defaults();
    let mut it = args.iter();
    while let Some(f) = it.next() {
        let v = it.next().ok_or_else(|| format!("{f} needs a value"))?;
        let num = |v: &str| v.parse::<u64>().map_err(|_| format!("{f} expects a number, got {v}"));
        match f.as_str() {
            "--out" => o.out = v.into(),
            "--records" => o.records = num(v)?,
            "--slots" => o.slots = num(v)?,
            "--barrier" => o.barrier = num(v)?,
            "--runs" => o.runs = num(v)? as usize,
            "--dist" => o.dists.push(v.clone()),
            "--nc-rust" => o.nc_rust = Some(v.into()),
            "--results" => o.results = Some(v.into()),
            "--host" => o.host = Some(v.clone()),
            _ => return Err(format!("unknown flag {f}")),
        }
    }
    if o.barrier == 0 {
        return Err("--barrier expects a positive number of records".into());
    }
    if o.dists.iter().any(|d| !DISTS.contains(&d.as_str())) {
        return Err("--dist expects uniform or zipf".into());
    }
    Ok(o)
}
