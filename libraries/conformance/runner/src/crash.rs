//! Crash-recovery harness (conformance-design §6.2, §6.3): every named fault point at epochs
//! 1, 2, 3 and 6 of `K1`, plus a seeded random `kill -9` loop, each recovered and compared with
//! the uninterrupted baseline.
use crate::cell::{
    append_garbage, kill_group, nc_rust_bin, one_line, resolve_fault, run_limited, spawn_in_group, time_limit, Digests, Exe, NotRun, RunDir, RunSpec, Runtime, Tally,
};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

pub const CREATION_POINTS: [&str; 4] = ["tmp_written", "tmp_synced", "renamed", "dir_synced"];
pub const IN_PLACE_POINTS: [&str; 3] = ["payload_partial", "header_written", "synced"];
pub const EPOCHS: [u64; 4] = [1, 2, 3, 6];
/// Seed of the random kill loop's SplitMix64 stream.
pub const RANDOM_SEED: u64 = 0x4352_4153_485F_4B31;

#[derive(Clone, Copy, Debug)]
pub struct FaultPair {
    pub point: &'static str,
    pub epoch: u64,
    /// Creation points exist on the commits of epochs 1 and 2, in-place points on epoch >= 3.
    pub on_path: bool,
}

pub fn fault_pairs() -> Vec<FaultPair> {
    let mut v = Vec::new();
    for point in CREATION_POINTS {
        for epoch in EPOCHS {
            v.push(FaultPair { point, epoch, on_path: epoch <= 2 });
        }
    }
    for point in IN_PLACE_POINTS {
        for epoch in EPOCHS {
            v.push(FaultPair { point, epoch, on_path: epoch >= 3 });
        }
    }
    v
}

/// The runtimes the harness drives, by the names `--runtime` takes and the output lines use.
pub const RUNTIMES: [(&str, Runtime); 3] = [("nc-rust", Runtime::RustNative), ("nc-go", Runtime::Go), ("nc-elixir", Runtime::Elixir)];

pub struct Options {
    pub out: PathBuf,
    pub nc_rust: Option<PathBuf>,
    pub nc_rust_fault: Option<PathBuf>,
    /// Names from [`RUNTIMES`] to run; empty runs all of them.
    pub runtimes: Vec<String>,
    pub random_iterations: usize,
}

const PARTITIONS: [&str; 3] = ["3", "2,1", "1,1,1"];

fn spec(partition: &str) -> RunSpec {
    RunSpec { chain: &crate::cell::FRAUD_CHAIN, slots: 3000, partition: partition.into(), batch: None, ring: None, verify_ownership: false }
}

/// Garbage past the committed cursors, restart without fault variables, run to END_OF_STREAM,
/// and compare with the baseline.
fn recover(exe: &Exe, input: &Path, d: &RunDir, partition: &str, want: &Digests, limit: Option<Duration>) -> Result<(), String> {
    append_garbage(&d.p("egress.bin")).map_err(|e| e.to_string())?;
    append_garbage(&d.p("dlq.bin")).map_err(|e| e.to_string())?;
    let r = d.run(exe, input, &spec(partition), limit).map_err(|e| format!("restart: {e}"))?;
    if !r.status.success() {
        return Err(format!("restart failed ({}): {}", r.status, r.stop_line()));
    }
    let got = d.digests(exe, limit)?;
    let bad = got.differing(want);
    if bad.is_empty() {
        Ok(())
    } else {
        Err(format!("MISMATCH {} differ from the baseline", bad.join(",")))
    }
}

/// How one random-kill iteration ended before recovery.
enum Landed {
    /// The process exited before the kill.
    Exited,
    /// Killed while no savepoint file existed yet.
    BeforeFirstCommit,
    /// Killed after the first commit created `sp.a`.
    AfterFirstCommit,
}

/// One random-kill iteration: start `K1` in its own process group, kill the group after `delay`,
/// note where the kill landed, recover and compare.
fn random_kill(exe: &Exe, input: &Path, d: &RunDir, partition: &str, delay: Duration, want: &Digests, limit: Option<Duration>) -> Result<Landed, String> {
    let mut c = d.command(exe, input, &spec(partition));
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = spawn_in_group(&mut c).map_err(|e| format!("spawn {}: {e}", exe.path.display()))?;
    std::thread::sleep(delay);
    kill_group(child.id()); // SIGKILL to the group; the leader may already have exited (not yet reaped)
    let st = child.wait().map_err(|e| e.to_string())?;
    let landed = match (st.signal() == Some(9), d.p("sp.a").exists()) {
        (false, _) => Landed::Exited,
        (true, false) => Landed::BeforeFirstCommit,
        (true, true) => Landed::AfterFirstCommit,
    };
    recover(exe, input, d, partition, want, limit)?;
    Ok(landed)
}

/// Runs the harness, printing one line per check and a summary; returns the exit code.
// @spec NC-LIB-CONF-023
pub fn run(o: &Options, print: &mut dyn FnMut(&str)) -> i32 {
    let t0 = Instant::now();
    let limit = Some(time_limit().unwrap_or(Duration::from_secs(crate::cell::DEFAULT_TIME_LIMIT_S)));
    let mut tally = Tally::default();
    let checks_per_runtime = fault_pairs().len() + o.random_iterations;
    let input = o.out.join("k1.bin");
    if let Err(e) = std::fs::create_dir_all(&o.out).and_then(|_| nc_datagen::write_file(&input, &nc_datagen::k1())) {
        print(&format!("FAIL: {}: {e}", input.display()));
        return 1;
    }
    // Baseline: uninterrupted nc-rust --operator-impl native --partition 3.
    let base_exe = match o.nc_rust.clone().map(Ok).unwrap_or_else(|| nc_rust_bin(false)) {
        Ok(p) => Exe { path: p, run_flags: vec!["--operator-impl".into(), "native".into()] },
        Err(e) => {
            print(&format!("FAIL: baseline: {e}"));
            return 1;
        }
    };
    let (want, base_wall) = match (|| {
        let d = RunDir::fresh(o.out.join("baseline")).map_err(|e| e.to_string())?;
        let r = d.run(&base_exe, &input, &spec("3"), limit)?;
        if !r.status.success() {
            return Err(format!("baseline run failed: {}", r.stop_line()));
        }
        Ok((d.digests(&base_exe, limit)?, r.wall))
    })() {
        Ok(x) => x,
        Err(e) => {
            print(&format!("FAIL: {}", one_line(&e)));
            return 1;
        }
    };
    print(&format!("baseline K1 nc-rust native p=3: egress {} dlq {} export {} ({} ms)", want.egress, want.dlq, want.export, base_wall.as_millis()));

    for (label, rt) in RUNTIMES.into_iter().filter(|(label, _)| o.runtimes.is_empty() || o.runtimes.iter().any(|r| r == label)) {
        let exe = match (rt, &o.nc_rust_fault) {
            (Runtime::RustNative, Some(p)) => Ok(Exe { path: p.clone(), run_flags: vec![] }),
            _ => resolve_fault(rt),
        };
        let exe = match exe {
            Ok(e) => e,
            Err(why) => {
                tally.total += checks_per_runtime;
                tally.not_run(label, &why, checks_per_runtime);
                match &why {
                    NotRun::Unavailable(r) => print(&format!("{label}: {checks_per_runtime} checks unavailable ({r})")),
                    NotRun::Failed(r) => print(&format!("{label}: {checks_per_runtime} checks FAILED ({r})")),
                }
                continue;
            }
        };
        for (n, p) in fault_pairs().into_iter().enumerate() {
            tally.total += 1;
            let what = format!("{label} {}@{}", p.point, p.epoch);
            let res = (|| -> Result<String, String> {
                let d = RunDir::fresh(o.out.join(format!("{label}-fault-{n:02}"))).map_err(|e| e.to_string())?;
                let mut c = d.command(&exe, &input, &spec("3"));
                c.env("NC_FAULT_POINT", p.point).env("NC_FAULT_EPOCH", p.epoch.to_string());
                let st = run_limited(&mut c, limit)?.status;
                let killed = st.signal() == Some(9);
                let r = match (p.on_path, killed) {
                    (true, true) => {
                        recover(&exe, &input, &d, "3", &want, limit)?;
                        "killed, recovered, match".to_string()
                    }
                    (true, false) => return Err(format!("fault point not exposed (run ended with {st}, no SIGKILL)")),
                    (false, true) => return Err("FAILED: fired off the commit path".into()),
                    (false, false) if st.success() => {
                        let bad = d.digests(&exe, limit)?.differing(&want);
                        if !bad.is_empty() {
                            return Err(format!("MISMATCH {} differ from the baseline", bad.join(",")));
                        }
                        "not on commit path, match".to_string()
                    }
                    (false, false) => return Err(format!("FAILED: run ended with {st}")),
                };
                let _ = std::fs::remove_dir_all(&d.0);
                Ok(r)
            })();
            match res {
                Ok(m) => {
                    tally.passed += 1;
                    print(&format!("{what} {m}"));
                }
                Err(m) => {
                    tally.failed += 1;
                    print(&format!("{what} {}", one_line(&m)));
                }
            }
        }
        if o.random_iterations > 0 {
            // The window: twice this runtime's own uninterrupted K1 wall time.
            let own = (|| -> Result<Duration, String> {
                let d = RunDir::fresh(o.out.join(format!("{label}-k1-wall"))).map_err(|e| e.to_string())?;
                let r = d.run(&exe, &input, &spec("3"), limit)?;
                if !r.status.success() {
                    return Err(format!("run failed ({}): {}", r.status, r.stop_line()));
                }
                let _ = std::fs::remove_dir_all(&d.0);
                Ok(r.wall)
            })();
            let own = match own {
                Ok(w) => w,
                Err(e) => {
                    let e = one_line(&e);
                    for it in 0..o.random_iterations {
                        tally.total += 1;
                        tally.failed += 1;
                        print(&format!("{label} random-kill iteration {it} p={}: FAILED uninterrupted K1 run for the window: {e}", PARTITIONS[it % 3]));
                    }
                    print(&format!("{label} random-kill {} iterations: no window (uninterrupted K1 run failed)", o.random_iterations));
                    continue;
                }
            };
            let mut rng = nc_datagen::SplitMix64::new(RANDOM_SEED);
            let window = (own.as_micros() as u64).max(1) * 2;
            let (mut killed, mut after_commit, mut ok) = (0, 0, 0);
            for it in 0..o.random_iterations {
                tally.total += 1;
                let partition = PARTITIONS[it % 3];
                let delay = rng.next() % window;
                let what = format!("{label} random-kill iteration {it} p={partition} delay {delay} us");
                let res = (|| -> Result<Landed, String> {
                    let d = RunDir::fresh(o.out.join(format!("{label}-random-{it:02}"))).map_err(|e| e.to_string())?;
                    let l = random_kill(&exe, &input, &d, partition, Duration::from_micros(delay), &want, limit)?;
                    let _ = std::fs::remove_dir_all(&d.0);
                    Ok(l)
                })();
                match res {
                    Ok(l) => {
                        tally.passed += 1;
                        ok += 1;
                        let how = match l {
                            Landed::Exited => "exited before the kill",
                            Landed::BeforeFirstCommit => {
                                killed += 1;
                                "killed before the first commit"
                            }
                            Landed::AfterFirstCommit => {
                                killed += 1;
                                after_commit += 1;
                                "killed after the first commit"
                            }
                        };
                        print(&format!("{what}: {how}, recovered, match"));
                    }
                    Err(m) => {
                        tally.failed += 1;
                        print(&format!("{what}: FAILED {}", one_line(&m)));
                    }
                }
            }
            print(&format!(
                "{label} random-kill {} iterations (seed {RANDOM_SEED:#x}, window {window} us = 2 x uninterrupted K1 {} ms): {killed} killed before exit, {after_commit} of them after the first commit, {ok} recovered and match",
                o.random_iterations,
                own.as_millis()
            ));
        }
    }
    print(&tally.summary("checks", t0.elapsed()));
    tally.exit()
}
