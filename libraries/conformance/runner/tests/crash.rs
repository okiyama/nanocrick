//! Crash-recovery harness (conformance-design §6.2, §6.3).
mod common;
use common::*;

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

// @spec NC-LIB-CONF-023
#[test]
fn nc_rust_recovers_from_every_fault_point_and_the_random_kill_loop() {
    let out = scratch("crash");
    let o = run(&["crash", "--out", out.to_str().unwrap()]);
    let t = text(&o);
    assert!(!t.contains("FAILED") && !t.contains("not exposed") && !t.contains("MISMATCH"), "{t}");
    for p in nc_conformance::crash::fault_pairs() {
        let line = format!("nc-rust {}@{} {}", p.point, p.epoch, if p.on_path { "killed, recovered, match" } else { "not on commit path, match" });
        assert!(t.contains(&line), "missing {line:?} in:\n{t}");
    }
    assert!(t.contains("nc-rust random-kill 50 iterations"), "{t}");
    let unavailable = ["go", "elixir"].iter().filter(|tool| !foreign_runtime_available(tool, if **tool == "go" { "NC_GO_BIN" } else { "NC_ELIXIR_BIN" })).count();
    assert_eq!(o.status.code(), Some(if unavailable > 0 { 2 } else { 0 }), "{t}");
    if unavailable > 0 {
        assert!(t.contains("unavailable") && t.contains("missing"), "{t}");
    }
}

// @spec NC-LIB-CONF-023
#[test]
fn a_build_without_fault_points_is_reported_as_not_exposing_them() {
    let plain = nc_conformance::cell::nc_rust_bin(false).expect("nc-rust builds");
    let out = scratch("crash-plain");
    let o = run(&["crash", "--out", out.to_str().unwrap(), "--nc-rust-fault", plain.to_str().unwrap(), "--random-iterations", "0"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("nc-rust tmp_written@1 fault point not exposed"), "{t}");
    assert!(t.contains("nc-rust synced@6 fault point not exposed"), "{t}");
}
