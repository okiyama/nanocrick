//! Fraud-velocity benchmark harness (fraud-velocity-design §1.1): the `NC-DST-CONF` reference
//! chain over `{uniform, zipf} × {nc-rust native, nc-rust c-ffi} × partition`, every timed run
//! verified against the `nc-rust --operator-impl native --partition 3` baseline digests before its
//! time is kept; the in-memory hot path (§1.2) and the topological upgrade benchmark (§1.3).
pub mod clock;
pub mod hotpath;
pub mod slack;
pub mod upgrade;

use clock::{raw_ns, Pair};
use hotpath::HotCell;
use nc_conformance::cell::{json_field, one_line, resolve, run_limited, Digests, Exe, NotRun, RunDir, RunSpec, Runtime, Tally};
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
    /// `--hotpath`: also run the in-memory hot path cells (§1.2).
    pub hotpath: bool,
    /// `--phases`: also run the phase breakdown of `nc-rust --partition 3` (§1.1).
    pub phases: bool,
    /// `--skip-matrix`: run no end-to-end cell (with `--hotpath`, the hot path alone).
    pub skip_matrix: bool,
    /// `--lock FILE`: hold an exclusive `flock` on FILE around each timed run.
    pub lock: Option<PathBuf>,
    /// `--max-load L`: start a timed run only below this 1-minute load average.
    pub max_load: Option<f64>,
    /// `--upgrade`: also run the topological upgrade benchmark (§1.3).
    pub upgrade: bool,
    /// `--upgrade-epoch E` as given; after `parse_args`, with `--upgrade`, the validated `E`.
    pub upgrade_epoch: Option<u64>,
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
            hotpath: false,
            phases: false,
            skip_matrix: false,
            lock: None,
            max_load: None,
            upgrade: false,
            upgrade_epoch: None,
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

/// The 1-minute load average of `/proc/loadavg` (`f64::MAX` when it cannot be read).
pub fn load1() -> f64 {
    read_trim("/proc/loadavg").split_whitespace().next().and_then(|x| x.parse().ok()).unwrap_or(f64::MAX)
}

/// Quiet timing (§1.1): the lock held around each timed run and the load bound it starts under.
pub struct Gate {
    lock: Option<std::fs::File>,
    max_load: Option<f64>,
    /// The highest 1-minute load average at which a timed run started.
    pub max_seen: std::cell::Cell<f64>,
}

impl Gate {
    pub fn new(o: &Options) -> Result<Gate, String> {
        let lock = match &o.lock {
            Some(p) => Some(std::fs::OpenOptions::new().create(true).append(true).open(p).map_err(|e| format!("{}: {e}", p.display()))?),
            None => None,
        };
        Ok(Gate { lock, max_load: o.max_load, max_seen: std::cell::Cell::new(0.0) })
    }

    /// Runs `f` holding the lock, once the load is below the bound; returns its result and the
    /// 1-minute load average read just before it started.
    // @spec NC-GYM-FRAUD-006
    pub fn timed<R>(&self, f: impl FnOnce() -> R) -> (R, f64) {
        let mut said = false;
        loop {
            if let Some(l) = &self.lock {
                l.lock().expect("flock on the --lock file");
            }
            let load = load1();
            if let Some(m) = self.max_load.filter(|&m| load >= m) {
                if let Some(l) = &self.lock {
                    let _ = l.unlock();
                }
                if !said {
                    eprintln!("fraud-bench: 1-minute load {load:.2} >= {m}; waiting");
                    said = true;
                }
                std::thread::sleep(std::time::Duration::from_secs(15));
                continue;
            }
            let r = f();
            if let Some(l) = &self.lock {
                let _ = l.unlock();
            }
            self.max_seen.set(self.max_seen.get().max(load));
            return (r, load);
        }
    }

    fn describe(&self, o: &Options) -> String {
        let lock = o.lock.as_ref().map_or_else(|| "no lock".to_string(), |p| format!("an exclusive `flock` on `{}` held around each timed run", p.display()));
        let bound = o.max_load.map_or_else(|| "no load bound".to_string(), |m| format!("each timed run started at a 1-minute load average below {m}"));
        format!("{lock}; {bound}; highest 1-minute load average at the start of a timed run: {:.2}", self.max_seen.get())
    }
}

/// The last few lines of a tool's output as one line, for a failure reason.
pub fn one_line_tail(s: &str) -> String {
    let lines: Vec<&str> = s.lines().filter(|l| !l.trim().is_empty()).collect();
    one_line(&lines[lines.len().saturating_sub(4)..].join("\n"))
}

/// One phase-timed run of the baseline cell: monotonic-raw wall, `records_in`, and each phase's
/// nanoseconds converted to `CLOCK_MONOTONIC_RAW`.
struct PhaseRun {
    wall_ns: u64,
    records_in: u64,
    phases: Vec<(String, f64)>,
}

/// One in-memory cell's timed runs: nanoseconds per run and the counters of its first run.
struct HotRuns {
    cell: HotCell,
    ns: Vec<u64>,
    counters: [u64; 5],
}

/// Parses the `{"phases_ns":{...}}` line of `nc-rust run` (runtime-design §5.1).
fn parse_phases(stderr: &str) -> Option<Vec<(String, u64)>> {
    let line = stderr.lines().find(|l| l.starts_with("{\"phases_ns\":"))?;
    let body = line.strip_prefix("{\"phases_ns\":{")?.strip_suffix("}}")?;
    body.split(',')
        .map(|f| {
            let (k, v) = f.split_once(':')?;
            Some((k.trim_matches('"').to_string(), v.parse().ok()?))
        })
        .collect()
}

fn tool_version(cmd: &str, arg: &str) -> String {
    std::process::Command::new(cmd)
        .arg(arg)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().next().unwrap_or("").trim().to_string())
        .unwrap_or_else(|| format!("{cmd}: not found"))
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

/// The `nc-rust` form of `rt`: unavailable (`runtime missing:`) when `--nc-rust PATH` names no
/// executable file, else `nc_conformance`'s resolution (a build of `nc-cli` when no path is given).
fn resolve_rust(rt: Runtime, o: &Options) -> Result<Exe, NotRun> {
    if let Some(p) = &o.nc_rust {
        use std::os::unix::fs::PermissionsExt;
        let ok = std::fs::metadata(p).map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false);
        if !ok {
            return Err(NotRun::Unavailable(format!("runtime missing: nc-rust (--nc-rust {} is not an executable file)", p.display())));
        }
    }
    resolve(rt, o.nc_rust.as_deref())
}

/// The fixture of `dist`, generated unless an equal one (by its `.meta`) is already present.
fn prepare_fixture(o: &Options, dist: &str, print: &mut dyn FnMut(&str)) -> Result<PathBuf, String> {
    let fx_dir = o.out.join("fixtures");
    std::fs::create_dir_all(&fx_dir).map_err(|e| format!("{}: {e}", fx_dir.display()))?;
    let cfg = config(o, dist);
    let input = fx_dir.join(format!("{dist}-r{}-s{}-b{}.bin", o.records, o.slots, o.barrier));
    let meta = fixture_meta(&cfg, dist);
    let reusable = std::fs::metadata(&input).map(|m| m.len()).ok() == Some(stream_len(o)) && std::fs::read_to_string(meta_path(&input)).ok().as_deref() == Some(meta.as_str());
    if !reusable {
        let t = Instant::now();
        let _ = std::fs::remove_file(meta_path(&input));
        nc_datagen::write_stream(&input, &cfg).and_then(|_| std::fs::write(meta_path(&input), &meta)).map_err(|e| format!("{}: {e}", input.display()))?;
        print(&format!("generated {} in {:.1} s", input.display(), t.elapsed().as_secs_f64()));
    }
    Ok(input)
}

/// The baseline cell (`nc-rust --operator-impl native --partition 3`), untimed, from a fresh
/// savepoint base: its digests. With `keep_export`, its export file is moved there, and a failed
/// run's directory is kept as the upgrade baseline's (`upgrade-<dist>-baseline-run1`).
fn baseline_run(o: &Options, exe: &Exe, dist: &str, input: &Path, keep_export: Option<&Path>) -> Result<Digests, String> {
    let d = RunDir::fresh(o.out.join("runs/baseline")).map_err(|e| e.to_string())?;
    let spec = RunSpec { chain: &nc_conformance::cell::FRAUD_CHAIN, slots: o.slots, partition: "3".into(), batch: None, ring: None, verify_ownership: false };
    let r = (|| {
        let r = d.run(exe, input, &spec, None)?;
        if !r.status.success() {
            return Err(format!("baseline run failed: {}", r.stop_line()));
        }
        let g = d.digests(exe, None)?;
        if let Some(k) = keep_export {
            std::fs::create_dir_all(k.parent().unwrap()).and_then(|_| std::fs::rename(d.p("export.bin"), k)).map_err(|e| format!("keeping {}: {e}", k.display()))?;
        }
        Ok(g)
    })();
    match (&r, keep_export) {
        (Err(_), Some(_)) => {
            let kept = o.out.join("runs/mismatch").join(format!("upgrade-{dist}-baseline-run1"));
            let _ = std::fs::remove_dir_all(&kept);
            let _ = std::fs::create_dir_all(o.out.join("runs/mismatch")).and_then(|_| std::fs::rename(&d.0, &kept));
        }
        _ => {
            let _ = std::fs::remove_dir_all(&d.0);
        }
    }
    r
}

/// The upgrade baseline's kept export file of `dist`.
fn upgrade_export(o: &Options, dist: &str) -> PathBuf {
    o.out.join("runs/upgrade").join(dist).join("baseline-export.bin")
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
    let gate = match Gate::new(o) {
        Ok(g) => g,
        Err(e) => {
            print(&format!("FAIL: --lock {e}"));
            return 1;
        }
    };
    let tsv_path = o.out.join("results.tsv");
    let mut tsv = match std::fs::File::create(&tsv_path) {
        Ok(f) => std::io::BufWriter::new(f),
        Err(e) => {
            print(&format!("FAIL: {}: {e}", tsv_path.display()));
            return 1;
        }
    };
    let _ = writeln!(tsv, "dist\truntime\tpartition\trun\tstatus\twall_ns\trecords_in\trecords_per_s\tdetail\tload1");
    let mut exes: BTreeMap<Runtime, Result<Exe, NotRun>> = BTreeMap::new();
    for rt in Runtime::ALL {
        exes.insert(rt, resolve_rust(rt, o));
    }
    let mut medians: Vec<(Cell, usize, f64, f64, f64, f64)> = Vec::new(); // cell, runs, median wall s, median rec/s, min, max
    let mut baselines: Vec<(String, Digests)> = Vec::new();
    let mut unavailable: Vec<(Cell, String)> = Vec::new();
    let mut bad_runs: Vec<(Cell, usize, &'static str, String)> = Vec::new(); // cell, run, status, reason
    // The in-memory cells run first: they are short, and need no fixture file.
    let hot = if o.hotpath { Some(hot_path(o, &gate, print)) } else { None };
    if let Some(h) = &hot {
        if !h.failed.is_empty() {
            tally.failed += 1;
        }
    }
    let mut phase_runs: Vec<(String, Result<Vec<PhaseRun>, String>)> = Vec::new();
    // dist → the upgrade baseline's digests, when the matrix ran it (§1.3 leg 1).
    let mut upgrade_bases: BTreeMap<&'static str, Digests> = BTreeMap::new();
    for dist in selected_dists(o).into_iter().filter(|_| !o.skip_matrix) {
        let input = match prepare_fixture(o, dist, print) {
            Ok(i) => i,
            Err(e) => {
                print(&format!("FAIL: {e}"));
                return 1;
            }
        };
        let spec = |partition: &str| RunSpec { chain: &nc_conformance::cell::FRAUD_CHAIN, slots: o.slots, partition: partition.into(), batch: None, ring: None, verify_ownership: false };
        // Baseline: nc-rust --operator-impl native --partition 3, untimed, before any timed run.
        let base = match &exes[&Runtime::RustNative] {
            Ok(exe) => {
                let keep = o.upgrade.then(|| upgrade_export(o, dist));
                match baseline_run(o, exe, dist, &input, keep.as_deref()) {
                    Ok(b) => Some(b),
                    Err(e) => {
                        print(&format!("FAIL: {dist} baseline: {}", one_line(&e)));
                        return 1;
                    }
                }
            }
            Err(NotRun::Unavailable(_)) => None,
            Err(e) => {
                print(&format!("FAIL: {dist} baseline: {}", one_line(e.reason())));
                return 1;
            }
        };
        if let Some(base) = &base {
            print(&format!("{dist} baseline nc-rust native p=3: egress {} dlq {} export {}", base.egress, base.dlq, base.export));
            baselines.push((dist.to_string(), base.clone()));
            if o.upgrade {
                upgrade_bases.insert(dist, base.clone());
            }
        }
        // The phase breakdown runs right after the baseline, before the timed cells.
        if o.phases {
            let runs = match (&exes[&Runtime::RustNative], &base) {
                (Ok(exe), Some(base)) => phase_breakdown(o, &gate, exe, &input, &spec("3"), base, print),
                (Err(e), _) => {
                    tally.not_run(Runtime::RustNative.slug(), e, 1);
                    Err(e.reason().to_string())
                }
                (Ok(_), None) => unreachable!("an available nc-rust has a baseline"),
            };
            if let (Err(e), Ok(_)) = (&runs, &exes[&Runtime::RustNative]) {
                print(&format!("FAILED {dist} phase breakdown: {}", one_line(e)));
                tally.failed += 1;
            }
            phase_runs.push((dist.to_string(), runs));
        }
        let Some(base) = base else {
            // nc-rust is unavailable: every cell below is listed unavailable.
            for c in cells().into_iter().filter(|c| c.dist == dist) {
                tally.total += 1;
                let why = exes[&c.runtime].as_ref().err().expect("unavailable");
                tally.not_run(c.runtime.slug(), why, 1);
                unavailable.push((c, why.reason().to_string()));
                let _ = writeln!(tsv, "{dist}\t{}\t{}\t\tunavailable\t\t\t\t{}", c.runtime.slug(), c.partition, one_line(why.reason()));
            }
            continue;
        };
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
            let run_load = std::cell::Cell::new(0.0f64);
            for run in 1..=o.runs {
                let res = (|| -> Result<Result<Timed, Vec<&'static str>>, String> {
                    let d = RunDir::fresh(o.out.join("runs/cell")).map_err(|e| e.to_string())?;
                    let ((r, wall_ns), load) = gate.timed(|| {
                        let t = raw_ns();
                        let r = d.run(exe, &input, &spec(c.partition), None);
                        (r, raw_ns() - t)
                    });
                    run_load.set(load);
                    let r = r?;
                    if !r.status.success() {
                        return Err(format!("run failed ({}): {}", r.status, r.stop_line()));
                    }
                    let records_in = json_field(&r.stop_line(), "records_in").and_then(|v| v.parse().ok()).ok_or("no records_in in the stop line")?;
                    let got = d.digests(exe, None)?;
                    let bad = got.differing(&base);
                    if bad.is_empty() {
                        let _ = std::fs::remove_dir_all(&d.0);
                        return Ok(Ok(Timed { wall_ns: wall_ns as u128, records_in }));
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
                        let _ = writeln!(tsv, "{id}\tmatch\t{}\t{}\t{:.0}\t\t{:.2}", t.wall_ns, t.records_in, t.per_s(), run_load.get());
                        let _ = tsv.flush();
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
    // The upgrade legs run last (§1.3 Order).
    let mut upgrade_rows: Vec<upgrade::Row> = Vec::new();
    if o.upgrade {
        let epoch = o.upgrade_epoch.expect("validated by parse_args");
        for dist in selected_dists(o) {
            let exe = match &exes[&Runtime::RustNative] {
                Ok(exe) => exe,
                Err(why @ NotRun::Unavailable(_)) => {
                    print(&format!("upgrade {dist}: unavailable: {}", one_line(why.reason())));
                    upgrade_rows.extend(upgrade::unavailable(dist, epoch, why, &mut tsv, &mut tally));
                    continue;
                }
                Err(why) => {
                    print(&format!("FAILED upgrade {dist}: {}", one_line(why.reason())));
                    tally.total += 2;
                    tally.failed += 2;
                    continue;
                }
            };
            let input = match prepare_fixture(o, dist, print) {
                Ok(i) => i,
                Err(e) => {
                    print(&format!("FAIL: {e}"));
                    return 1;
                }
            };
            let base = match upgrade_bases.get(dist) {
                Some(b) => Ok(b.clone()),
                None => baseline_run(o, exe, dist, &input, Some(&upgrade_export(o, dist))),
            };
            match base {
                Ok(base) => {
                    print(&format!("upgrade {dist} baseline nc-rust native p=3: egress {} dlq {} export {}", base.egress, base.dlq, base.export));
                    if !baselines.iter().any(|(d, _)| d == dist) {
                        baselines.push((dist.to_string(), base.clone()));
                    }
                    upgrade_rows.extend(upgrade::run_dist(o, &gate, exe, dist, &input, epoch, &base, &upgrade_export(o, dist), &mut tsv, print, &mut tally));
                }
                Err(e) => {
                    let why = format!("upgrade baseline: {}", one_line(&e));
                    print(&format!("FAILED upgrade {dist} {why}"));
                    tally.total += 2;
                    tally.failed += 2;
                    for v in upgrade::Variant::ALL {
                        let _ = writeln!(tsv, "{dist}\t{}\t{}\t\tfailed\t\t\t\t{why}\t", v.runtime(), v.partition());
                        upgrade_rows.push(upgrade::Row { dist: dist.into(), variant: v, epoch, resume_ns: vec![], restore_ns: vec![], problem: Some(why.clone()), unavailable: false });
                    }
                }
            }
        }
    }
    let _ = tsv.flush();
    let summary = tally.summary("cells", t0.elapsed());
    if let Some(path) = &o.results {
        let load = format!("`{load_start}` at start, `{}` at end", read_trim("/proc/loadavg"));
        let md = results_md(o, &medians, &baselines, &unavailable, &bad_runs, &summary, &load, &phase_runs, hot.as_ref(), &upgrade_rows, &gate);
        if let Err(e) = std::fs::write(path, md) {
            print(&format!("FAIL: {}: {e}", path.display()));
            return 1;
        }
        print(&format!("wrote {}", path.display()));
    }
    print(&summary);
    tally.exit()
}

/// The distributions `--dist` selects (all when none is given).
fn selected_dists(o: &Options) -> Vec<&'static str> {
    DISTS.iter().copied().filter(|d| o.dists.is_empty() || o.dists.iter().any(|x| x == d)).collect()
}

/// `--runs` phase-timed runs of the baseline cell, each verified against the baseline digests.
// @spec NC-GYM-FRAUD-004
fn phase_breakdown(o: &Options, gate: &Gate, exe: &Exe, input: &Path, spec: &RunSpec, base: &Digests, print: &mut dyn FnMut(&str)) -> Result<Vec<PhaseRun>, String> {
    let mut runs = Vec::new();
    for run in 1..=o.runs {
        let d = RunDir::fresh(o.out.join("runs/phases")).map_err(|e| e.to_string())?;
        let mut cmd = d.command(exe, input, spec);
        cmd.env("NC_PHASE_TIMERS", "1");
        let ((f, wall_ns, ratio), _) = gate.timed(|| {
            let pair = Pair::now();
            let t = raw_ns();
            let f = run_limited(&mut cmd, None);
            let wall_ns = raw_ns() - t;
            (f, wall_ns, pair.mono_over_raw())
        });
        let f = f?;
        if !f.status.success() {
            return Err(format!("phase run {run} failed ({}): {}", f.status, nc_conformance::cell::stop_line(&f.stderr)));
        }
        let records_in = json_field(&nc_conformance::cell::stop_line(&f.stderr), "records_in").and_then(|v| v.parse().ok()).ok_or("no records_in in the stop line")?;
        let phases = parse_phases(&f.stderr).ok_or_else(|| format!("phase run {run}: no phases_ns line (an nc-rust without phase timers?)"))?;
        let bad = d.digests(exe, None)?.differing(base);
        if !bad.is_empty() {
            return Err(format!("phase run {run}: {} differ from the baseline", bad.join(",")));
        }
        let _ = std::fs::remove_dir_all(&d.0);
        let phases = phases.into_iter().map(|(k, ns)| (k, ns as f64 / ratio)).collect();
        print(&format!("phase run {run}: {:.3} s", wall_ns as f64 / 1e9));
        runs.push(PhaseRun { wall_ns, records_in, phases });
    }
    let per = |k: &str| median(runs.iter().map(|x| x.phases.iter().find(|p| p.0 == k).map_or(0.0, |p| p.1) / x.records_in as f64).collect());
    let names: Vec<String> = runs[0].phases.iter().map(|p| p.0.clone()).collect();
    let wall = median(runs.iter().map(|x| x.wall_ns as f64 / x.records_in as f64).collect());
    print(&format!("phases ns/record: run {wall:.1}; {}", names.iter().map(|k| format!("{k} {:.1}", per(k))).collect::<Vec<_>>().join(", ")));
    Ok(runs)
}

/// The in-memory hot path's results.
pub struct HotResult {
    runs: Vec<HotRuns>,
    unavailable: Vec<(HotCell, String)>,
    failed: Vec<(HotCell, String)>,
    load: String,
    mono_over_raw: f64,
    versions: Vec<String>,
}

/// Runs every in-memory cell `--runs` times and checks that all cells of one stream report the
/// same counters.
// @spec NC-GYM-FRAUD-003
fn hot_path(o: &Options, gate: &Gate, print: &mut dyn FnMut(&str)) -> HotResult {
    let load_start = read_trim("/proc/loadavg");
    let pair = Pair::now();
    let mut r = HotResult { runs: Vec::new(), unavailable: Vec::new(), failed: Vec::new(), load: String::new(), mono_over_raw: 0.0, versions: Vec::new() };
    r.versions.push(tool_version("rustc", "--version"));
    let scratch = o.out.join("runs/hotpath");
    let dists = selected_dists(o);
    let cells = hotpath::hot_cells(&dists);
    let mut streams: Vec<(&'static str, Vec<HotCell>)> = Vec::new();
    for c in &cells {
        match streams.iter_mut().find(|(s, _)| *s == c.stream) {
            Some((_, v)) => v.push(*c),
            None => streams.push((c.stream, vec![*c])),
        }
    }
    for (stream, cells) in streams {
        let (recs, slots) = if stream == "a1x" {
            (hotpath::tally_stream(o.records), nc_datagen::A1_SLOTS)
        } else {
            (hotpath::fraud_stream(stream, o.records, o.slots), o.slots)
        };
        let recs = std::sync::Arc::new(recs);
        let mut first: Option<[u64; 5]> = None;
        let mut check = |cell: HotCell, c: [u64; 5], r: &mut HotResult| match first {
            None => {
                first = Some(c);
                true
            }
            Some(f) if f == c => true,
            Some(f) => {
                r.failed.push((cell, format!("counters {c:?} differ from {f:?} of the stream's first cell")));
                false
            }
        };
        for cell in &cells {
            let mut ns = Vec::new();
            let mut counters = [0; 5];
            let mut ok = true;
            for _ in 0..o.runs {
                match gate.timed(|| hotpath::run_rust(cell, &recs, slots, &scratch)).0 {
                    Ok((t, rep)) => {
                        counters = hotpath::counters(&rep);
                        ns.push(t);
                    }
                    Err(e) => {
                        r.failed.push((*cell, one_line(&e)));
                        ok = false;
                        break;
                    }
                }
            }
            if ok && check(*cell, counters, &mut r) {
                print(&format!("hotpath {} {} {} p={}: median {:.1} ns/record", cell.chain, cell.stream, cell.runtime, cell.partition, median(ns.iter().map(|&t| t as f64).collect()) / counters[0] as f64));
                r.runs.push(HotRuns { cell: *cell, ns, counters });
            }
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    for (c, why) in &r.failed {
        print(&format!("FAILED hotpath {} {} {} p={}: {why}", c.chain, c.stream, c.runtime, c.partition));
    }
    r.mono_over_raw = pair.mono_over_raw();
    r.load = format!("`{load_start}` at start, `{}` at end", read_trim("/proc/loadavg"));
    r
}

#[allow(clippy::too_many_arguments)]
fn results_md(
    o: &Options,
    medians: &[(Cell, usize, f64, f64, f64, f64)],
    baselines: &[(String, Digests)],
    unavailable: &[(Cell, String)],
    bad_runs: &[(Cell, usize, &'static str, String)],
    summary: &str,
    load: &str,
    phase_runs: &[(String, Result<Vec<PhaseRun>, String>)],
    hot: Option<&HotResult>,
    upgrade_rows: &[upgrade::Row],
    gate: &Gate,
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
    let tick = clock::adjtimex_tick().map_or_else(|| "unknown".to_string(), |t| t.to_string());
    let _ = writeln!(
        s,
        "- **Clock**: every duration is read from `CLOCK_MONOTONIC_RAW`; the kernel's `adjtimex` tick was {tick} when this file was written (10000 is the nominal rate, and at 11000 `CLOCK_MONOTONIC` runs 10% fast)"
    );
    let _ = writeln!(s, "- **Timing discipline**: {}", gate.describe(o));
    let _ = writeln!(s, "- **Harness build**: `fraud-bench` {} build", if cfg!(debug_assertions) { "debug (in-memory timings are not representative)" } else { "release" });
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
    let _ = writeln!(s, "- Time: `CLOCK_MONOTONIC_RAW` from spawning `run` to its exit; throughput: `records_in` of the stop line (every consumed record, control records included) / time");
    let _ = writeln!(s, "- `nc-rust-native` runs the Rust reference operators, `nc-rust-c-ffi` the statically linked C reference operators (`conformance/operators/`); both use the same host, rings and savepoint writer\n");
    let _ = writeln!(s, "## Throughput (median of runs)\n");
    let _ = writeln!(s, "| Distribution | Runtime | Partition | Runs | Median wall (s) | Median throughput (M records/s) | Min–max (M records/s) |");
    let _ = writeln!(s, "|---|---|---|---|---|---|---|");
    for (c, n, w, r, lo, hi) in medians {
        let _ = writeln!(s, "| {} | {} | {} | {n} | {w:.3} | {:.2} | {:.2}–{:.2} |", c.dist, c.runtime.slug(), c.partition, r / 1e6, lo / 1e6, hi / 1e6);
    }
    if !phase_runs.is_empty() {
        phases_md(&mut s, phase_runs);
    }
    if let Some(h) = hot {
        hot_md(&mut s, o, h);
    }
    if o.upgrade {
        upgrade::md(&mut s, upgrade_rows);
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

/// The phase breakdown section: median nanoseconds per record of each phase over the runs.
fn phases_md(s: &mut String, phase_runs: &[(String, Result<Vec<PhaseRun>, String>)]) {
    let _ = writeln!(s, "\n## Where the time goes (`nc-rust --operator-impl native --partition 3`)\n");
    let _ = writeln!(
        s,
        "Phase timers of `runtime-design.md` §5.1 (`NC_PHASE_TIMERS=1`), from separate runs of the baseline cell, each verified against the baseline digests. A phase's value is its median over the runs, in nanoseconds per consumed record; partition `3` runs every phase on one thread, so the phases add up to the run except start-up (allocating and zeroing the state table, opening the savepoint pair) and exit. nc-rust reads the phase timers from `CLOCK_MONOTONIC`, converted here to `CLOCK_MONOTONIC_RAW` by the ratio of the two clocks over the run.\n"
    );
    let ok: Vec<(&String, &Vec<PhaseRun>)> = phase_runs.iter().filter_map(|(d, r)| r.as_ref().ok().map(|r| (d, r))).collect();
    if !ok.is_empty() {
        let _ = write!(s, "| Phase |");
        for (d, _) in &ok {
            let _ = write!(s, " {d} (ns/record) | {d} (share) |");
        }
        let _ = writeln!(s);
        let _ = writeln!(s, "|---|{}", "---|---|".repeat(ok.len()));
        let names: Vec<String> = ok[0].1[0].phases.iter().map(|(k, _)| k.clone()).collect();
        let walls: Vec<f64> = ok.iter().map(|(_, r)| median(r.iter().map(|x| x.wall_ns as f64 / x.records_in as f64).collect())).collect();
        let per = |r: &Vec<PhaseRun>, k: &str| median(r.iter().map(|x| x.phases.iter().find(|p| p.0 == k).map_or(0.0, |p| p.1) / x.records_in as f64).collect());
        for k in names.iter().map(String::as_str).chain(["start-up and exit"]) {
            let _ = write!(s, "| {k} |");
            for (i, (_, r)) in ok.iter().enumerate() {
                let v = if k == "start-up and exit" {
                    median(r.iter().map(|x| (x.wall_ns as f64 - x.phases.iter().map(|p| p.1).sum::<f64>()).max(0.0) / x.records_in as f64).collect())
                } else {
                    per(r, k)
                };
                let _ = write!(s, " {v:.1} | {:.1}% |", 100.0 * v / walls[i]);
            }
            let _ = writeln!(s);
        }
        let _ = write!(s, "| **run (wall)** |");
        for w in &walls {
            let _ = write!(s, " **{w:.1}** | 100% |");
        }
        let _ = writeln!(s);
    }
    for (d, r) in phase_runs {
        if let Err(e) = r {
            let _ = writeln!(s, "\n- {d}: not measured: {}", md_cell(e));
        }
    }
}

/// The in-memory hot path section.
fn hot_md(s: &mut String, o: &Options, h: &HotResult) {
    let _ = writeln!(s, "\n## In-memory hot path (no file I/O)\n");
    let _ = writeln!(
        s,
        "The pipeline over records held in memory, with sinks that only count and no CHECKPOINT, so a run reads no file, writes no file and commits nothing (`fraud-velocity-design.md` §1.2): host validation, the operator chain, the stage rings and the terminal stage's egress and DLQ forms. Fraud streams: the fixtures above ({} positions, `slot_count = {}`) without their CHECKPOINT records; tally stream: the data records of `A1` repeated to at least {} records over its {} slots (an application layout and profile). Time: `CLOCK_MONOTONIC_RAW` around one whole run, start-up included; ns/record = time / `records_in`. Each run builds a `nc_core::pipeline::Pipeline` inside `fraud-bench` with `--batch 4096 --ring 1024`. `nc-rust-native` runs the Rust reference operators through the library's default per-record `apply`, `nc-rust-c-ffi` the C reference operators' `apply_batch`. Every cell of a stream reported the same counters.\n",
        o.records, o.slots, o.records, nc_datagen::A1_SLOTS
    );
    let _ = writeln!(s, "- **Load average**: {}", h.load);
    let _ = writeln!(s, "- **Clock drift over the section**: `CLOCK_MONOTONIC` advanced {:.4}× as fast as `CLOCK_MONOTONIC_RAW`", h.mono_over_raw);
    let _ = writeln!(s, "- **Toolchains**: {}\n", h.versions.iter().map(|v| format!("`{v}`")).collect::<Vec<_>>().join(", "));
    let _ = writeln!(s, "| Chain | Stream | Runtime | Partition | Runs | Median (ns/record) | Min–max (ns/record) | Median (M records/s) |");
    let _ = writeln!(s, "|---|---|---|---|---|---|---|---|");
    for r in &h.runs {
        let per: Vec<f64> = r.ns.iter().map(|&t| t as f64 / r.counters[0] as f64).collect();
        let (lo, hi) = per.iter().fold((f64::MAX, 0f64), |(a, b), &x| (a.min(x), b.max(x)));
        let m = median(per);
        let _ = writeln!(s, "| {} | {} | {} | {} | {} | {m:.1} | {lo:.1}–{hi:.1} | {:.2} |", r.cell.chain, r.cell.stream, r.cell.runtime, r.cell.partition, r.ns.len(), 1e3 / m);
    }
    for (c, why) in h.unavailable.iter().chain(&h.failed) {
        let _ = writeln!(s, "| {} | {} | {} | {} | – | – | – | {} |", c.chain, c.stream, c.runtime, c.partition, md_cell(why));
    }
}

/// Parses the CLI into options.
pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut o = Options::defaults();
    let mut it = args.iter();
    while let Some(f) = it.next() {
        match f.as_str() {
            "--hotpath" => {
                o.hotpath = true;
                continue;
            }
            "--phases" => {
                o.phases = true;
                continue;
            }
            "--skip-matrix" => {
                o.skip_matrix = true;
                continue;
            }
            "--lock" => {
                o.lock = Some(it.next().ok_or("--lock needs a value")?.into());
                continue;
            }
            "--upgrade" => {
                o.upgrade = true;
                continue;
            }
            "--max-load" => {
                let v = it.next().ok_or("--max-load needs a value")?;
                o.max_load = Some(v.parse().ok().filter(|x: &f64| *x > 0.0).ok_or_else(|| format!("--max-load expects a positive number, got {v}"))?);
                continue;
            }
            _ => {}
        }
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
            "--upgrade-epoch" => o.upgrade_epoch = Some(num(v)?),
            _ => return Err(format!("unknown flag {f}")),
        }
    }
    if o.barrier == 0 {
        return Err("--barrier expects a positive number of records".into());
    }
    if o.dists.iter().any(|d| !DISTS.contains(&d.as_str())) {
        return Err("--dist expects uniform or zipf".into());
    }
    if o.upgrade {
        o.upgrade_epoch = Some(upgrade::upgrade_epoch(o.upgrade_epoch, o.records, o.barrier)?);
    }
    Ok(o)
}
