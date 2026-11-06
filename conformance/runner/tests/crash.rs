//! Crash-recovery harness (conformance-design §6.2, §6.3).
mod common;
use common::*;
use nc_conformance::cell::nc_rust_bin;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

// @spec NC-DST-CONF-023
#[test]
fn fault_pairs_cover_every_named_point_at_epochs_1_2_3_and_10() {
    let pairs = nc_conformance::crash::fault_pairs();
    assert_eq!(pairs.len(), 7 * 4);
    let on: Vec<(&str, u64)> = pairs.iter().filter(|p| p.on_path).map(|p| (p.point, p.epoch)).collect();
    let mut want = Vec::new();
    for p in ["tmp_written", "tmp_synced", "renamed", "dir_synced"] {
        want.push((p, 1));
        want.push((p, 2));
    }
    for p in ["payload_partial", "header_written", "synced"] {
        want.push((p, 3));
        want.push((p, 10));
    }
    let epochs: std::collections::BTreeSet<u64> = pairs.iter().map(|p| p.epoch).collect();
    assert_eq!(epochs.into_iter().collect::<Vec<_>>(), [1, 2, 3, 10]);
    // Epoch 10 is K1's last epoch.
    assert_eq!(nc_datagen::k1().iter().filter(|r| r.status_flag == 0xFF).map(|r| r.sequence_id).max(), Some(10));
    let mut on_sorted = on.clone();
    on_sorted.sort();
    want.sort();
    assert_eq!(on_sorted, want);
}

/// The harness reported every fault pair of `label` as passing: killed and recovered on the commit
/// path, run to the end and matching the baseline off it.
fn assert_every_pair_passed(t: &str, label: &str) {
    for p in nc_conformance::crash::fault_pairs() {
        let line = format!("{label} {}@{} {}", p.point, p.epoch, if p.on_path { "killed, recovered, match" } else { "not on commit path, match" });
        assert!(t.contains(&line), "missing {line:?} in:\n{t}");
    }
}

/// `crash` passed: every pair passed, `checks` checks ran in all, exit 0.
fn assert_passed(o: &Output, checks: usize) {
    let t = text(o);
    assert!(!t.contains("not exposed"), "{t}");
    assert_every_pair_passed(&t, "nc-rust");
    assert_eq!(o.status.code(), Some(0), "{t}");
    let want = format!("PASS: {checks} checks, {checks} run, {checks} passed, 0 failed, 0 unavailable");
    assert!(summary(o).starts_with(&want), "want {want:?} in:\n{t}");
}

// @spec NC-DST-CONF-023, NC-DST-CONF-040
#[test]
fn nc_rust_recovers_from_every_fault_point_and_the_random_kill_loop() {
    let out = scratch("crash");
    let o = bare(&["crash", "--out", out.to_str().unwrap()]).output().unwrap();
    let t = text(&o);
    assert!(!t.contains("FAILED") && !t.contains("MISMATCH"), "{t}");
    assert_every_pair_passed(&t, "nc-rust");
    assert!(t.contains("nc-rust random-kill 50 iterations"), "{t}");
    // One line per iteration, and a count of the kills that landed after the first commit.
    for it in 0..50 {
        let prefix = format!("nc-rust random-kill iteration {it} p={} delay ", ["3", "2,1", "1,1,1"][it % 3]);
        assert_eq!(t.lines().filter(|l| l.starts_with(&prefix)).count(), 1, "{prefix:?} in:\n{t}");
    }
    let loop_line = t.lines().find(|l| l.starts_with("nc-rust random-kill 50 iterations")).unwrap();
    assert!(loop_line.contains("killed before exit") && loop_line.contains("after the first commit"), "{loop_line}");
    assert!(loop_line.contains(&format!("seed {:#x}", 0x4352_4153_485F_4B31u64)), "{loop_line}");
    assert_passed(&o, 28 + 50);
}

// @spec NC-DST-CONF-023
#[test]
fn a_build_without_fault_points_is_reported_as_not_exposing_them() {
    let plain = nc_rust_bin(false).expect("nc-rust builds");
    let out = scratch("crash-plain");
    let o = run(&["crash", "--out", out.to_str().unwrap(), "--nc-rust-fault", plain.to_str().unwrap(), "--random-iterations", "0"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("nc-rust tmp_written@1 fault point not exposed"), "{t}");
    assert!(t.contains("nc-rust synced@10 fault point not exposed"), "{t}");
}

/// The two `nc-rust` builds, and a scratch directory for stand-ins.
struct Builds {
    bin: PathBuf,
    nc_rust: PathBuf,
    nc_rust_fault: PathBuf,
}

fn builds(name: &str) -> Builds {
    Builds { bin: scratch(&format!("crash-bin-{name}")), nc_rust: nc_rust_bin(false).expect("nc-rust builds"), nc_rust_fault: nc_rust_bin(true).expect("the fault-inject nc-rust builds") }
}

/// `crash --out <scratch> --nc-rust <plain> --nc-rust-fault <fault> ARGS` with both `nc-rust`
/// variables removed.
fn crash(name: &str, nc_rust: &Path, fault: &Path, args: &[&str]) -> Output {
    let out = scratch(name);
    let mut c = Command::new(EXE);
    c.args(["crash", "--out"]).arg(&out).arg("--nc-rust").arg(nc_rust).arg("--nc-rust-fault").arg(fault).args(args);
    for v in RUNTIME_VARS {
        c.env_remove(v);
    }
    c.output().unwrap()
}

// @spec NC-DST-CONF-023
#[test]
fn crash_has_no_runtime_filter_and_rejects_the_flag_before_running_anything() {
    for bad in ["nc-rust", "nc-go"] {
        let out = scratch("crash-bad-runtime");
        let o = run(&["crash", "--out", out.to_str().unwrap(), "--runtime", bad]);
        let t = text(&o);
        assert_eq!(o.status.code(), Some(64), "{bad}: {t}");
        assert!(t.contains("unknown flag --runtime"), "{bad}: {t}");
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "{bad}: something ran:\n{t}");
    }
}

/// The random-kill window (microseconds) the loop summary reports.
fn window_us(t: &str) -> u64 {
    let l = t.lines().find(|l| l.starts_with("nc-rust random-kill ") && l.contains(" iterations (")).unwrap_or_else(|| panic!("no loop line:\n{t}"));
    l.split("window ").nth(1).and_then(|r| r.split(' ').next()).and_then(|n| n.parse().ok()).unwrap_or_else(|| panic!("{l}"))
}

// @spec NC-DST-CONF-040
#[test]
fn the_random_kill_window_is_twice_the_fault_builds_own_k1_wall_time() {
    let b = builds("window");
    // A fault-inject stand-in that starts 0.4 s late, so its own K1 wall time exceeds 0.4 s.
    let slow = b.bin.join("runtime-slow");
    write_exe(&slow, &format!("#!/bin/sh\nsleep 0.4\nexec '{}' \"$@\"\n", b.nc_rust_fault.display()));
    let fast = crash("crash-window-fast", &b.nc_rust, &b.nc_rust_fault, &["--random-iterations", "3"]);
    let slowed = crash("crash-window-slow", &b.nc_rust, &slow, &["--random-iterations", "3"]);
    let (f, s) = (window_us(&text(&fast)), window_us(&text(&slowed)));
    assert!(s >= 800_000, "slowed window {s} us:\n{}", text(&slowed));
    assert!(f < s, "window {f} us, slowed {s} us");
    for o in [&fast, &slowed] {
        let t = text(o);
        for it in 0..3 {
            let prefix = format!("nc-rust random-kill iteration {it} p={} delay ", ["3", "2,1", "1,1,1"][it]);
            assert_eq!(t.lines().filter(|l| l.starts_with(&prefix)).count(), 1, "{prefix:?} in:\n{t}");
        }
        assert_passed(o, 28 + 3);
    }
}

// @spec NC-DST-CONF-023
#[test]
fn a_failed_fault_inject_build_of_nc_rust_fails_the_harness() {
    let b = builds("fault-build-fail");
    let out = scratch("crash-fault-build-fail");
    let mut c = Command::new(EXE);
    c.args(["crash", "--out"]).arg(&out).arg("--nc-rust").arg(&b.nc_rust).args(["--random-iterations", "2"]);
    for v in RUNTIME_VARS {
        c.env_remove(v);
    }
    let o = c.env("CARGO", failing_cargo(&b.bin)).output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(summary(&o).starts_with("FAIL: 30 checks, 30 run, 0 passed, 30 failed, 0 unavailable"), "{t}");
    assert!(t.contains("nc-rust build failed: ") && t.contains("stub build failure / second line"), "{t}");
}

// @spec NC-DST-CONF-023
#[test]
fn a_crash_run_past_the_time_limit_fails_with_a_timeout_reason() {
    let b = builds("timeout");
    let marker = b.bin.join("grandchild-survived");
    let hang = hanging_runtime(&b.bin, &marker);
    let out = scratch("crash-timeout");
    let mut c = Command::new(EXE);
    c.args(["crash", "--out"]).arg(&out).arg("--nc-rust").arg(&b.nc_rust).arg("--nc-rust-fault").arg(&hang).args(["--random-iterations", "1"]);
    for v in RUNTIME_VARS {
        c.env_remove(v);
    }
    let o = c.env("NC_CONFORMANCE_TIMEOUT_S", "1").output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(summary(&o).starts_with("FAIL: 29 checks, 29 run, 0 passed, 29 failed, 0 unavailable"), "{t}");
    assert_eq!(t.lines().filter(|l| l.starts_with("nc-rust ") && l.contains("timeout after 1 s")).count(), 29, "{t}");
    std::thread::sleep(std::time::Duration::from_secs(4));
    assert!(!marker.exists(), "a stand-in's child outlived the timeout kill");
}
