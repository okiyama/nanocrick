//! Peak-RSS delta check (conformance-design §6.1, §6.3).
mod common;
use common::*;

// @spec NC-DST-CONF-026
#[test]
fn the_probe_reports_the_peak_rss_of_its_child() {
    let o = run(&["rss-probe", "--", "python3", "-c", "b = bytearray(64 << 20); b[::4096] = b'x' * len(b[::4096])"]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    let kib: u64 = t.split("maxrss_kib=").nth(1).and_then(|s| s.split_whitespace().next()).and_then(|s| s.parse().ok()).unwrap_or_else(|| panic!("{t}"));
    assert!(kib >= 64 * 1024, "{kib} KiB");
    assert!(kib < 1024 * 1024, "{kib} KiB");
}

// @spec NC-DST-CONF-026
#[test]
fn the_rss_check_compares_two_run_lengths_of_nc_rust() {
    let out = scratch("rss-small");
    let o = bare(&["rss", "--out", out.to_str().unwrap(), "--small", "10000", "--large", "100000"]).output().unwrap();
    let t = text(&o);
    assert!(t.contains("nc-rust 10000 records peak_rss_kib="), "{t}");
    assert!(t.contains("nc-rust 100000 records peak_rss_kib="), "{t}");
    assert!(t.contains("nc-rust delta_kib="), "{t}");
    assert!(t.lines().any(|l| l == "nc-rust pass"), "{t}");
    assert!(!t.contains("nc-go") && !t.contains("nc-elixir"), "{t}");
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(summary(&o).starts_with("PASS: 1 checks, 1 run, 1 passed"), "{t}");
}

// @spec NC-DST-CONF-026
#[test]
fn the_rss_runs_use_native_operators_partition_3_batch_4096_ring_1024_and_no_ownership_check() {
    let bin = scratch("rss-args-bin");
    let log = bin.join("args.log");
    let stub = bin.join("nc-rust-args");
    write_exe(&stub, &format!("#!/bin/sh\necho \"$*\" >> '{}'\n", log.display()));
    let out = scratch("rss-args");
    let o = bare(&["rss", "--out", out.to_str().unwrap(), "--small", "100", "--large", "200", "--runs", "1"]).env("NC_RUST_BIN", &stub).output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    let runs = std::fs::read_to_string(&log).unwrap();
    assert_eq!(runs.lines().count(), 2, "{runs}");
    for l in runs.lines() {
        let a: Vec<&str> = l.split(' ').collect();
        let after = |f: &str| a.iter().position(|x| *x == f).map(|i| a[i + 1]);
        assert_eq!(after("--operator-impl"), Some("native"), "{l}");
        assert_eq!(after("--partition"), Some("3"), "{l}");
        assert_eq!(after("--batch"), Some("4096"), "{l}");
        assert_eq!(after("--ring"), Some("1024"), "{l}");
        assert_eq!((after("--slots"), after("--operators")), (Some("3000"), Some("fraud.spend,fraud.velocity,fraud.geo")), "{l}");
        assert!(!a.contains(&"--verify-ownership"), "{l}");
    }
}

/// The peak (KiB) after `key=` on `line`.
fn kib_after(line: &str, key: &str) -> u64 {
    line.split(key).nth(1).and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse().ok()).unwrap_or_else(|| panic!("{line}"))
}

// @spec NC-DST-CONF-026
#[test]
fn each_length_is_measured_as_the_minimum_peak_of_its_runs() {
    let out = scratch("rss-runs");
    let o = bare(&["rss", "--out", out.to_str().unwrap(), "--small", "10000", "--large", "20000", "--runs", "3"]).output().unwrap();
    let t = text(&o);
    for n in [10000, 20000] {
        let runs: Vec<u64> = (1..=3)
            .map(|k| {
                let prefix = format!("nc-rust {n} records run {k}/3 peak_rss_kib=");
                kib_after(t.lines().find(|l| l.starts_with(&prefix)).unwrap_or_else(|| panic!("no {prefix:?} in:\n{t}")), "peak_rss_kib=")
            })
            .collect();
        let min_line = t.lines().find(|l| l.starts_with(&format!("nc-rust {n} records peak_rss_kib="))).unwrap_or_else(|| panic!("{t}"));
        assert_eq!(kib_after(min_line, "peak_rss_kib="), *runs.iter().min().unwrap(), "{min_line}");
        assert!(min_line.contains("minimum of 3 runs"), "{min_line}");
    }
    for bad in ["0", "x"] {
        let o = bare(&["rss", "--out", out.to_str().unwrap(), "--runs", bad]).output().unwrap();
        assert_eq!(o.status.code(), Some(64), "--runs {bad}: {}", text(&o));
    }
}

// @spec NC-DST-CONF-026
#[test]
fn a_failed_nc_rust_build_fails_the_rss_check() {
    let bin = scratch("rss-build-fail-bin");
    let out = scratch("rss-build-fail");
    let o = bare(&["rss", "--out", out.to_str().unwrap(), "--small", "1000", "--large", "2000"]).env("CARGO", failing_cargo(&bin)).output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.lines().any(|l| l.starts_with("nc-rust FAILED nc-rust build failed: ") && l.contains("stub build failure / second line")), "{t}");
}

// @spec NC-DST-CONF-026
#[test]
fn an_rss_run_past_the_time_limit_fails_and_its_process_group_is_killed() {
    let bin = scratch("rss-timeout-bin");
    let marker = bin.join("grandchild-survived");
    let stub = hanging_runtime(&bin, &marker);
    let out = scratch("rss-timeout");
    let o = bare(&["rss", "--out", out.to_str().unwrap(), "--small", "1000", "--large", "2000", "--runs", "1"])
        .env("NC_RUST_BIN", &stub)
        .env("NC_CONFORMANCE_TIMEOUT_S", "1")
        .output()
        .unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.lines().any(|l| l == "nc-rust FAILED timeout after 1 s"), "{t}");
    std::thread::sleep(std::time::Duration::from_secs(4));
    assert!(!marker.exists(), "the stand-in's child outlived the timeout kill");
}

// @spec NC-DST-CONF-026
#[test]
#[ignore = "full scale: generates 1.4 GB of fixtures; run with --ignored"]
fn nc_rust_peak_rss_at_ten_million_records_is_within_4_mib_of_one_million() {
    let out = scratch("rss-full");
    let o = run(&["rss", "--out", out.to_str().unwrap()]);
    let t = text(&o);
    assert!(t.contains("nc-rust delta_kib=") && t.contains("nc-rust pass"), "{t}");
}
