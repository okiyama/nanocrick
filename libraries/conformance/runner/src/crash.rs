//! Crash-recovery harness (conformance-design §6.2, §6.3): every named fault point at epochs
//! 1, 2, 3 and 6 of `K1`, plus a seeded random `kill -9` loop, each recovered and compared with
//! the uninterrupted baseline.
use crate::cell::{append_garbage, nc_rust_bin, resolve_fault, Digests, Exe, RunDir, RunSpec, Runtime, Tally};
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
    RunSpec { slots: 3000, partition: partition.into(), batch: None, ring: None, verify_ownership: false }
}

/// Garbage past the committed cursors, restart without fault variables, run to END_OF_STREAM,
/// and compare with the baseline.
fn recover(exe: &Exe, input: &Path, d: &RunDir, partition: &str, want: &Digests) -> Result<(), String> {
    append_garbage(&d.p("egress.bin")).map_err(|e| e.to_string())?;
    append_garbage(&d.p("dlq.bin")).map_err(|e| e.to_string())?;
    let r = d.run(exe, input, &spec(partition))?;
    if !r.status.success() {
        return Err(format!("restart failed ({}): {}", r.status, r.stop_line()));
    }
    let got = d.digests(exe)?;
    let bad = got.differing(want);
    if bad.is_empty() {
        Ok(())
    } else {
        Err(format!("MISMATCH {} differ from the baseline", bad.join(",")))
    }
}

/// Runs the harness, printing one line per check and a summary; returns the exit code.
// @spec NC-LIB-CONF-023
pub fn run(o: &Options, print: &mut dyn FnMut(&str)) -> i32 {
    let t0 = Instant::now();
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
        let r = d.run(&base_exe, &input, &spec("3"))?;
        if !r.status.success() {
            return Err(format!("baseline run failed: {}", r.stop_line()));
        }
        Ok((d.digests(&base_exe)?, r.wall))
    })() {
        Ok(x) => x,
        Err(e) => {
            print(&format!("FAIL: {e}"));
            return 1;
        }
    };
    print(&format!("baseline K1 nc-rust native p=3: egress {} dlq {} export {} ({} ms)", want.egress, want.dlq, want.export, base_wall.as_millis()));

    for (label, rt) in RUNTIMES.into_iter().filter(|(label, _)| o.runtimes.is_empty() || o.runtimes.iter().any(|r| r == label)) {
        let exe = if rt == Runtime::RustNative {
            o.nc_rust_fault.clone().map(Ok).unwrap_or_else(|| nc_rust_bin(true)).map(|path| Exe { path, run_flags: vec![] })
        } else {
            resolve_fault(rt)
        };
        let exe = match exe {
            Ok(e) => e,
            Err(why) => {
                tally.total += checks_per_runtime;
                *tally.unavailable.entry((label.to_string(), why.clone())).or_default() += checks_per_runtime;
                print(&format!("{label}: {checks_per_runtime} checks unavailable ({why})"));
                continue;
            }
        };
        for (n, p) in fault_pairs().into_iter().enumerate() {
            tally.total += 1;
            let what = format!("{label} {}@{}", p.point, p.epoch);
            let res = (|| -> Result<String, String> {
                let d = RunDir::fresh(o.out.join(format!("{label}-fault-{n:02}"))).map_err(|e| e.to_string())?;
                let st = d
                    .command(&exe, &input, &spec("3"))
                    .env("NC_FAULT_POINT", p.point)
                    .env("NC_FAULT_EPOCH", p.epoch.to_string())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map_err(|e| e.to_string())?;
                let killed = st.signal() == Some(9);
                let r = match (p.on_path, killed) {
                    (true, true) => {
                        recover(&exe, &input, &d, "3", &want)?;
                        "killed, recovered, match".to_string()
                    }
                    (true, false) => return Err(format!("fault point not exposed (run ended with {st}, no SIGKILL)")),
                    (false, true) => return Err("FAILED: fired off the commit path".into()),
                    (false, false) if st.success() => {
                        let bad = d.digests(&exe)?.differing(&want);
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
                    print(&format!("{what} {m}"));
                }
            }
        }
        if o.random_iterations > 0 {
            let mut rng = nc_datagen::SplitMix64::new(RANDOM_SEED);
            let window = (base_wall.as_micros() as u64).max(1) * 2;
            let (mut reached, mut ok) = (0, 0);
            for it in 0..o.random_iterations {
                tally.total += 1;
                let partition = PARTITIONS[it % 3];
                let res = (|| -> Result<bool, String> {
                    let d = RunDir::fresh(o.out.join(format!("{label}-random-{it:02}"))).map_err(|e| e.to_string())?;
                    let mut child = d
                        .command(&exe, &input, &spec(partition))
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .spawn()
                        .map_err(|e| e.to_string())?;
                    std::thread::sleep(Duration::from_micros(rng.next() % window));
                    let _ = child.kill(); // SIGKILL; may arrive after a normal exit
                    let st = child.wait().map_err(|e| e.to_string())?;
                    recover(&exe, &input, &d, partition, &want)?;
                    let _ = std::fs::remove_dir_all(&d.0);
                    Ok(st.signal() == Some(9))
                })();
                match res {
                    Ok(k) => {
                        tally.passed += 1;
                        ok += 1;
                        reached += k as usize;
                    }
                    Err(m) => {
                        tally.failed += 1;
                        print(&format!("{label} random-kill iteration {it} (p={partition}) {m}"));
                    }
                }
            }
            print(&format!(
                "{label} random-kill {} iterations (seed {RANDOM_SEED:#x}, window {} us): {reached} killed before exit, {ok} recovered and match",
                o.random_iterations, window
            ));
        }
    }
    print(&tally.summary("checks", t0.elapsed()));
    tally.exit()
}
