//! Peak-RSS delta check (conformance-design §6.1 `C3`, §6.3): a `10^7`-record run's peak RSS
//! exceeds a `10^6`-record run's by less than 4 MiB, per runtime.
use crate::cell::{one_line, resolve, run_limited, time_limit, NotRun, RunDir, RunSpec, Runtime, Tally};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// `struct rusage` on 64-bit Linux: two `timeval`s, then 14 `long`s starting with `ru_maxrss` (KiB).
#[repr(C)]
struct Rusage {
    utime: [i64; 2],
    stime: [i64; 2],
    maxrss: i64,
    rest: [i64; 13],
}

extern "C" {
    fn getrusage(who: i32, usage: *mut Rusage) -> i32;
}

const RUSAGE_CHILDREN: i32 = -1;

/// The probe: spawns `cmd` as this process's only child, waits, and returns (exit status, peak
/// RSS in KiB of the reaped children, which is that child's `ru_maxrss`).
pub fn probe(cmd: &[String]) -> Result<(std::process::ExitStatus, u64), String> {
    let st = Command::new(&cmd[0]).args(&cmd[1..]).status().map_err(|e| format!("spawn {}: {e}", cmd[0]))?;
    let mut u = Rusage { utime: [0; 2], stime: [0; 2], maxrss: 0, rest: [0; 13] };
    // SAFETY: `u` is a valid `struct rusage` for the duration of the call.
    if unsafe { getrusage(RUSAGE_CHILDREN, &mut u) } != 0 {
        return Err("getrusage failed".into());
    }
    Ok((st, u.maxrss as u64))
}

/// Peak RSS (KiB) of one command, measured in a fresh probe process (this binary's `rss-probe`),
/// which runs in its own process group with the command under `limit`.
fn measure(probe_exe: &Path, cmd: Command, limit: Option<Duration>) -> Result<u64, String> {
    let mut p = Command::new(probe_exe);
    p.arg("rss-probe").arg("--").arg(cmd.get_program()).args(cmd.get_args());
    let o = run_limited(&mut p, limit)?;
    let out = String::from_utf8_lossy(&o.stdout);
    let line = out.lines().find(|l| l.starts_with("maxrss_kib=")).ok_or_else(|| format!("probe printed no result: {}", o.stderr.trim()))?;
    let kib = line["maxrss_kib=".len()..].split_whitespace().next().and_then(|s| s.parse().ok()).ok_or("bad probe line")?;
    if !line.contains("exit=0") {
        return Err(format!("run failed: {line}: {}", crate::cell::stop_line(&o.stderr)));
    }
    Ok(kib)
}

/// `G1` parameters with `record_count` positions.
pub fn g1_stream(record_count: u64) -> nc_datagen::Config {
    nc_datagen::Config {
        seed: nc_datagen::GOLDEN_SEED,
        record_count,
        slot_count: 3000,
        barrier_every: 2500,
        poison_every: 997,
        dist: nc_datagen::Dist::Uniform,
        zipf_contiguous: false,
        crc: true,
    }
}

pub struct Options {
    pub out: PathBuf,
    pub nc_rust: Option<PathBuf>,
    pub small: u64,
    pub large: u64,
    pub limit_kib: u64,
    /// Runs per length; each length's peak is the minimum over them.
    pub runs: usize,
}

/// Runs the check; returns the exit code.
// @spec NC-DST-CONF-026
pub fn run(o: &Options, print: &mut dyn FnMut(&str)) -> i32 {
    let t0 = Instant::now();
    let limit = Some(time_limit().unwrap_or(Duration::from_secs(crate::cell::DEFAULT_TIME_LIMIT_S)));
    let mut tally = Tally::default();
    let probe_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            print(&format!("FAIL: current_exe: {e}"));
            return 1;
        }
    };
    let runtimes = [("nc-rust", Runtime::RustNative), ("nc-go", Runtime::Go), ("nc-elixir", Runtime::Elixir)];
    let exes: Vec<_> = runtimes.iter().map(|(l, rt)| (*l, resolve(*rt, o.nc_rust.as_deref()))).collect();
    let mut inputs = Vec::new();
    if exes.iter().any(|(_, e)| e.is_ok()) {
        for n in [o.small, o.large] {
            let p = o.out.join(format!("g1-{n}.bin"));
            let t = Instant::now();
            if let Err(e) = std::fs::create_dir_all(&o.out).and_then(|_| nc_datagen::write_stream(&p, &g1_stream(n))) {
                print(&format!("FAIL: {}: {e}", p.display()));
                return 1;
            }
            print(&format!("generated {} ({n} positions) in {:.1} s", p.display(), t.elapsed().as_secs_f64()));
            inputs.push((n, p));
        }
    }
    for (label, exe) in exes {
        tally.total += 1;
        let exe = match exe {
            Ok(e) => e,
            Err(why) => {
                tally.not_run(label, &why, 1);
                match &why {
                    NotRun::Unavailable(r) => print(&format!("{label}: unavailable ({r})")),
                    NotRun::Failed(r) => print(&format!("{label} FAILED {r}")),
                }
                continue;
            }
        };
        let res = (|| -> Result<(u64, u64), String> {
            let mut peaks = Vec::new();
            for (n, input) in &inputs {
                let mut runs = Vec::new();
                for k in 1..=o.runs {
                    let d = RunDir::fresh(o.out.join(format!("{label}-{n}"))).map_err(|e| e.to_string())?;
                    let spec = RunSpec { chain: &crate::cell::FRAUD_CHAIN, slots: 3000, partition: "3".into(), batch: None, ring: None, verify_ownership: false };
                    let t = Instant::now();
                    let kib = measure(&probe_exe, d.command(&exe, input, &spec), limit)?;
                    print(&format!("{label} {n} records run {k}/{} peak_rss_kib={kib} ({:.1} s)", o.runs, t.elapsed().as_secs_f64()));
                    let _ = std::fs::remove_dir_all(&d.0);
                    runs.push(kib);
                }
                let min = *runs.iter().min().ok_or("no runs")?;
                print(&format!("{label} {n} records peak_rss_kib={min} (minimum of {} runs)", o.runs));
                peaks.push(min);
            }
            Ok((peaks[0], peaks[1]))
        })();
        match res {
            Ok((small, large)) => {
                let delta = large as i64 - small as i64;
                print(&format!("{label} delta_kib={delta} (limit < {} KiB)", o.limit_kib));
                if delta < o.limit_kib as i64 {
                    tally.passed += 1;
                    print(&format!("{label} pass"));
                } else {
                    tally.failed += 1;
                    print(&format!("{label} FAILED peak RSS grew by {delta} KiB"));
                }
            }
            Err(m) => {
                tally.failed += 1;
                print(&format!("{label} FAILED {}", one_line(&m)));
            }
        }
    }
    print(&tally.summary("runtimes", t0.elapsed()));
    tally.exit()
}
