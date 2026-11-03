//! Crash-recovery harness (conformance-design §6.2, §6.3).
mod common;
use common::*;
use nc_conformance::cell::nc_rust_bin;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

// @spec NC-LIB-CONF-023
#[test]
fn fault_pairs_cover_every_named_point_at_epochs_1_2_3_and_6() {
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
        want.push((p, 6));
    }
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

/// `crash` passed: every pair of every runtime in `labels` passed, `checks` checks ran in all, exit 0.
fn assert_passed(o: &Output, labels: &[&str], checks: usize) {
    let t = text(o);
    assert!(!t.contains("not exposed"), "{t}");
    for label in labels {
        assert_every_pair_passed(&t, label);
    }
    assert_eq!(o.status.code(), Some(0), "{t}");
    let want = format!("PASS: {checks} checks, {checks} run, {checks} passed, 0 failed, 0 unavailable");
    assert!(summary(o).starts_with(&want), "want {want:?} in:\n{t}");
}

// @spec NC-LIB-CONF-023
#[test]
fn nc_rust_recovers_from_every_fault_point_and_the_random_kill_loop() {
    let out = scratch("crash");
    // Restricted to nc-rust, so the result does not depend on NC_GO_BIN, NC_ELIXIR_BIN or their fault variables.
    let o = run(&["crash", "--out", out.to_str().unwrap(), "--runtime", "nc-rust"]);
    let t = text(&o);
    assert!(!t.contains("FAILED") && !t.contains("MISMATCH"), "{t}");
    assert_every_pair_passed(&t, "nc-rust");
    assert!(t.contains("nc-rust random-kill 50 iterations"), "{t}");
    assert_passed(&o, &["nc-rust"], 28 + 50);
}

// @spec NC-LIB-CONF-023
#[test]
fn a_build_without_fault_points_is_reported_as_not_exposing_them() {
    let plain = nc_rust_bin(false).expect("nc-rust builds");
    let out = scratch("crash-plain");
    let o = run(&["crash", "--out", out.to_str().unwrap(), "--nc-rust-fault", plain.to_str().unwrap(), "--runtime", "nc-rust", "--random-iterations", "0"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("nc-rust tmp_written@1 fault point not exposed"), "{t}");
    assert!(t.contains("nc-rust synced@6 fault point not exposed"), "{t}");
}

fn write_exe(path: &Path, body: &str) {
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
}

/// Stand-ins for `nc-go` and `nc-elixir` that forward to the real `nc-rust` builds, so they speak the
/// runtime CLI and the fault-inject one kills itself at the named fault point. Every start of a
/// stand-in is appended to its log.
struct Stubs {
    /// Holds a `go` and an `elixir` that exit 0 (the toolchain checks pass) and the stand-ins.
    bin: PathBuf,
    /// Forwards to the normal `nc-rust` build, which ignores `NC_FAULT_POINT`.
    plain: PathBuf,
    plain_log: PathBuf,
    /// Forwards to the `fault-inject` `nc-rust` build, which honours it.
    fault: PathBuf,
    fault_log: PathBuf,
    nc_rust: PathBuf,
    nc_rust_fault: PathBuf,
}

fn stubs(name: &str) -> Stubs {
    let bin = scratch(&format!("crash-stubs-{name}"));
    write_exe(&bin.join("go"), "#!/bin/sh\nexit 0\n");
    write_exe(&bin.join("elixir"), "#!/bin/sh\nexit 0\n");
    let nc_rust = nc_rust_bin(false).expect("nc-rust builds");
    let nc_rust_fault = nc_rust_bin(true).expect("the fault-inject nc-rust builds");
    let forward = |file: &str, target: &Path| {
        let (exe, log) = (bin.join(file), bin.join(format!("{file}.log")));
        write_exe(&exe, &format!("#!/bin/sh\necho \"$0\" >> '{}'\nexec '{}' \"$@\"\n", log.display(), target.display()));
        (exe, log)
    };
    let (plain, plain_log) = forward("runtime-plain", &nc_rust);
    let (fault, fault_log) = forward("runtime-fault", &nc_rust_fault);
    Stubs { bin, plain, plain_log, fault, fault_log, nc_rust, nc_rust_fault }
}

/// Runs `crash` with the nc-rust builds named by flag, the stand-in `go` and `elixir` first on
/// `PATH`, and `vars` as the only `NC_GO_*` / `NC_ELIXIR_*` variables, then `args`.
fn crash(name: &str, s: &Stubs, vars: &[(&str, &Path)], args: &[&str]) -> Output {
    let out = scratch(name);
    let mut c = Command::new(EXE);
    c.args(["crash", "--out"]).arg(&out).arg("--nc-rust").arg(&s.nc_rust).arg("--nc-rust-fault").arg(&s.nc_rust_fault).args(args);
    for v in ["NC_GO_BIN", "NC_GO_FAULT_BIN", "NC_ELIXIR_BIN", "NC_ELIXIR_FAULT_BIN"] {
        c.env_remove(v);
    }
    for (k, v) in vars {
        c.env(k, v);
    }
    c.env("PATH", format!("{}:{}", s.bin.display(), std::env::var("PATH").unwrap_or_default()));
    c.output().unwrap()
}

// @spec NC-LIB-CONF-023
#[test]
fn crash_runs_nc_go_and_nc_elixir_from_their_fault_variables_even_when_the_plain_ones_are_set() {
    let s = stubs("fault-vars");
    let vars = [
        ("NC_GO_BIN", s.plain.as_path()),
        ("NC_GO_FAULT_BIN", s.fault.as_path()),
        ("NC_ELIXIR_BIN", s.plain.as_path()),
        ("NC_ELIXIR_FAULT_BIN", s.fault.as_path()),
    ];
    let o = crash("crash-fault-vars", &s, &vars, &["--random-iterations", "0"]);
    assert_passed(&o, &["nc-rust", "nc-go", "nc-elixir"], 3 * 28);
    assert!(!s.plain_log.exists(), "the plain executable was started:\n{}", std::fs::read_to_string(&s.plain_log).unwrap_or_default());
    assert!(s.fault_log.exists(), "the fault executable was never started");
}

// @spec NC-LIB-CONF-023
#[test]
fn crash_falls_back_to_the_plain_variables_when_the_fault_variables_are_unset() {
    let s = stubs("fallback");
    let o = crash("crash-fallback", &s, &[("NC_GO_BIN", s.fault.as_path()), ("NC_ELIXIR_BIN", s.fault.as_path())], &["--random-iterations", "0"]);
    assert_passed(&o, &["nc-rust", "nc-go", "nc-elixir"], 3 * 28);
    assert!(s.fault_log.exists(), "the executable named by the plain variable was never started");
}

// @spec NC-LIB-CONF-023
#[test]
fn crash_reports_a_foreign_runtime_with_neither_variable_set_as_missing_and_the_run_as_incomplete() {
    let s = stubs("neither");
    let o = crash("crash-neither", &s, &[], &["--random-iterations", "0"]);
    let t = text(&o);
    assert!(t.contains("nc-go: 28 checks unavailable (runtime missing: nc-go"), "{t}");
    assert!(t.contains("nc-elixir: 28 checks unavailable (runtime missing: nc-elixir"), "{t}");
    assert_every_pair_passed(&t, "nc-rust");
    assert_eq!(o.status.code(), Some(2), "{t}");
    assert!(summary(&o).starts_with("INCOMPLETE: 84 checks, 28 run, 28 passed, 0 failed, 56 unavailable"), "{t}");
}

// @spec NC-LIB-CONF-023
#[test]
fn the_fault_variables_are_read_by_crash_alone() {
    let s = stubs("crash-only-vars");
    let out = scratch("crash-only-vars-matrix");
    let mut c = Command::new(EXE);
    c.args(["matrix", "--out"]).arg(&out).args(["--fixture", "g1", "--runtime", "nc-go", "--partition", "3", "--batch", "4096", "--ring", "1024", "--verify", "off"]);
    c.env_remove("NC_GO_BIN").env("NC_GO_FAULT_BIN", &s.fault).env("PATH", format!("{}:{}", s.bin.display(), std::env::var("PATH").unwrap_or_default()));
    let o = c.output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(2), "{t}");
    assert!(t.contains("nc-go: 1 cells unavailable (runtime missing: nc-go (set NC_GO_BIN to its executable))"), "{t}");
    assert!(!s.fault_log.exists(), "matrix started the executable named by NC_GO_FAULT_BIN");
}

// @spec NC-LIB-CONF-023
#[test]
fn crash_restricted_to_nc_rust_runs_nothing_else_even_when_the_foreign_variables_name_executables() {
    let s = stubs("only-rust");
    let (spy, log) = (s.bin.join("spy"), s.bin.join("spy.log"));
    write_exe(&spy, &format!("#!/bin/sh\necho \"$0 $*\" >> '{}'\nexit 1\n", log.display()));
    let vars = [
        ("NC_GO_BIN", spy.as_path()),
        ("NC_GO_FAULT_BIN", spy.as_path()),
        ("NC_ELIXIR_BIN", spy.as_path()),
        ("NC_ELIXIR_FAULT_BIN", spy.as_path()),
    ];
    let o = crash("crash-only-rust", &s, &vars, &["--runtime", "nc-rust", "--random-iterations", "2"]);
    let t = text(&o);
    assert_passed(&o, &["nc-rust"], 28 + 2);
    assert!(t.contains("nc-rust random-kill 2 iterations"), "{t}");
    assert!(!t.contains("nc-go") && !t.contains("nc-elixir"), "{t}");
    assert!(!log.exists(), "a foreign runtime was started:\n{}", std::fs::read_to_string(&log).unwrap_or_default());
}

// @spec NC-LIB-CONF-023
#[test]
fn crash_restricted_to_the_named_foreign_runtimes_skips_the_nc_rust_pairs_and_loop() {
    let s = stubs("only-foreign");
    let vars = [("NC_GO_FAULT_BIN", s.fault.as_path()), ("NC_ELIXIR_FAULT_BIN", s.fault.as_path())];
    let o = crash("crash-only-foreign", &s, &vars, &["--runtime", "nc-go", "--runtime", "nc-elixir", "--random-iterations", "1"]);
    let t = text(&o);
    assert_passed(&o, &["nc-go", "nc-elixir"], 2 * (28 + 1));
    for label in ["nc-go", "nc-elixir"] {
        assert!(t.contains(&format!("{label} random-kill 1 iterations")), "{t}");
    }
    assert!(t.lines().all(|l| !l.starts_with("nc-rust ")), "{t}");
}

// @spec NC-LIB-CONF-023
#[test]
fn crash_rejects_a_runtime_name_it_does_not_have_before_running_anything() {
    for bad in ["nc-rust-native", "nc-erlang"] {
        let out = scratch("crash-bad-runtime");
        let o = run(&["crash", "--out", out.to_str().unwrap(), "--runtime", bad]);
        let t = text(&o);
        assert_eq!(o.status.code(), Some(64), "{bad}: {t}");
        assert!(t.contains(bad), "{bad}: {t}");
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "{bad}: something ran:\n{t}");
    }
}
