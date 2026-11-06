//! Conformance matrix runner (conformance-design §6.1, §6.3).
mod common;
use common::*;

/// The distinct values of one axis over `cells`, sorted.
fn axis<T: Ord + Clone>(cells: &[&nc_conformance::matrix::Cell], f: impl Fn(&nc_conformance::matrix::Cell) -> T) -> Vec<T> {
    cells.iter().map(|c| f(c)).collect::<std::collections::BTreeSet<_>>().into_iter().collect()
}

// @spec NC-DST-CONF-021, NC-DST-CONF-034
#[test]
fn the_matrix_has_216_catalogue_cells_and_48_application_cells_over_the_named_axes() {
    let cells = nc_conformance::matrix::cells();
    assert_eq!(cells.len(), 3 * 2 * 3 * 3 * 2 * 2 + 2 * 2 * 3 * 2 * 2);
    let g: Vec<_> = cells.iter().filter(|c| c.fixture != "a1").collect();
    let a: Vec<_> = cells.iter().filter(|c| c.fixture == "a1").collect();
    assert_eq!((g.len(), a.len()), (216, 48));
    assert_eq!(axis(&g, |c| c.fixture), ["g1", "g2", "g3"]);
    assert_eq!(axis(&g, |c| c.runtime.slug()), ["nc-rust-c-ffi", "nc-rust-native"]);
    assert_eq!(axis(&g, |c| c.partition), ["1,1,1", "2,1", "3"]);
    assert_eq!(axis(&a, |c| c.runtime.slug()), ["nc-rust-c-ffi", "nc-rust-native"]);
    assert_eq!(axis(&a, |c| c.partition), ["1,1", "2"]);
    for set in [&g, &a] {
        assert_eq!(axis(set, |c| c.batch), [1, 7, 4096]);
        assert_eq!(axis(set, |c| c.ring), [2, 1024]);
        assert_eq!(set.iter().filter(|c| c.verify_ownership).count(), set.len() / 2);
    }
}

// @spec NC-DST-CONF-021
#[test]
fn every_nc_rust_cell_matches_the_committed_golden_digests() {
    let out = scratch("matrix");
    let o = run(&["matrix", "--out", out.to_str().unwrap()]);
    let t = text(&o);
    let tsv = std::fs::read_to_string(out.join("matrix.tsv")).unwrap();
    let rows: Vec<Vec<&str>> = tsv.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    assert_eq!(rows.len(), 264, "{t}");
    for r in &rows {
        assert!(r[1] == "nc-rust-native" || r[1] == "nc-rust-c-ffi", "{r:?}");
        assert_eq!(r[6], "match", "{r:?}");
    }
    // One line per cell: `<fixture> <runtime> p=<p> b=<b> r=<r> v=<v>: match` for each passing one.
    assert_eq!(t.lines().filter(|l| l.ends_with(": match")).count(), 264, "{t}");
    assert!(t.lines().any(|l| l == "g1 nc-rust-native p=3 b=4096 r=1024 v=off: match"), "{t}");
    assert!(t.lines().any(|l| l == "a1 nc-rust-c-ffi p=1,1 b=7 r=2 v=on: match"), "{t}");
    assert_eq!(rows.iter().filter(|r| r[0] == "a1" && r[6] == "match").count(), 48, "{t}");
    assert_eq!(o.status.code(), Some(0), "{t}");
    let s = summary(&o);
    assert!(s.starts_with("PASS: 264 cells, 264 run, 264 passed, 0 failed, 0 unavailable"), "{s}");
}

// @spec NC-DST-CONF-021
#[test]
fn a_digest_differing_from_the_golden_value_fails_the_matrix() {
    let golden = scratch("bad-golden");
    for g in ["g1", "g2", "g3"] {
        std::fs::create_dir_all(golden.join(g)).unwrap();
        for a in ["egress", "dlq", "export"] {
            let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../fixtures/{g}/{a}.sha256"));
            std::fs::copy(src, golden.join(g).join(format!("{a}.sha256"))).unwrap();
        }
    }
    std::fs::write(golden.join("g1/dlq.sha256"), format!("{}\n", "0".repeat(64))).unwrap();
    let out = scratch("matrix-bad");
    let o = run(&[
        "matrix", "--out", out.to_str().unwrap(), "--golden", golden.to_str().unwrap(), "--fixture", "g1", "--runtime", "nc-rust-native",
        "--partition", "3", "--batch", "4096", "--ring", "1024",
    ]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(summary(&o).starts_with("FAIL"), "{t}");
    assert!(t.contains("MISMATCH") && t.contains("dlq"), "{t}");
}

/// The `matrix.tsv` rows below the header.
fn tsv_rows(out: &std::path::Path) -> Vec<Vec<String>> {
    let tsv = std::fs::read_to_string(out.join("matrix.tsv")).unwrap();
    tsv.lines().skip(1).map(|l| l.split('\t').map(str::to_owned).collect()).collect()
}

// @spec NC-DST-CONF-036
#[test]
fn a_filter_combination_that_selects_no_cell_is_a_usage_error() {
    for combo in [["--fixture", "a1", "--partition", "3"], ["--fixture", "a1", "--partition", "2,1"], ["--fixture", "g2", "--partition", "1,1"]] {
        let out = scratch("matrix-empty-combo").join("never-created");
        let o = bare(&["matrix", "--out", out.to_str().unwrap()]).args(combo).output().unwrap();
        let t = text(&o);
        assert_eq!(o.status.code(), Some(64), "{combo:?}: {t}");
        assert!(t.contains("selects no cell"), "{combo:?}: {t}");
        assert!(!out.exists(), "{combo:?}: something ran:\n{t}");
    }
}

const ONE_CELL: [&str; 10] = ["--fixture", "g1", "--partition", "3", "--batch", "4096", "--ring", "1024", "--verify", "off"];

// @spec NC-DST-CONF-021
#[test]
fn a_failed_nc_rust_build_fails_the_matrix_with_a_one_line_reason() {
    let bin = scratch("matrix-build-fail-bin");
    let out = scratch("matrix-build-fail");
    let o = bare(&["matrix", "--out", out.to_str().unwrap(), "--runtime", "nc-rust-native"]).args(ONE_CELL).env("CARGO", failing_cargo(&bin)).output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(summary(&o).starts_with("FAIL: 1 cells, 1 run, 0 passed, 1 failed, 0 unavailable"), "{t}");
    let rows = tsv_rows(&out);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].len(), 12, "{rows:?}");
    assert_eq!(rows[0][6], "failed", "{rows:?}");
    assert!(rows[0][7].starts_with("nc-rust build failed: ") && rows[0][7].contains("stub build failure / second line"), "{rows:?}");
    assert!(t.lines().any(|l| l.starts_with("FAILED g1 nc-rust-native p=3 b=4096 r=1024 v=off: nc-rust build failed: ")), "{t}");
}

// @spec NC-DST-CONF-021, NC-DST-CONF-037
#[test]
fn a_filter_value_off_its_axis_is_a_usage_error_naming_the_accepted_values() {
    for (flag, bad, named) in [
        ("--runtime", "nc-rust", "nc-rust-native"),
        ("--runtime", "nc-go", "nc-rust-c-ffi"),
        ("--fixture", "g4", "g2"),
        ("--partition", "4", "1,1,1"),
        ("--batch", "8", "4096"),
        ("--ring", "3", "1024"),
    ] {
        let out = scratch("matrix-bad-filter").join("never-created");
        let o = bare(&["matrix", "--out", out.to_str().unwrap(), flag, bad]).output().unwrap();
        let t = text(&o);
        assert_eq!(o.status.code(), Some(64), "{flag} {bad}: {t}");
        assert!(t.contains(bad) && t.contains(named), "{flag} {bad}: {t}");
        assert!(!out.exists(), "{flag} {bad}: something ran:\n{t}");
    }
}

// @spec NC-DST-CONF-021
#[test]
fn a_run_past_the_time_limit_fails_its_cell_and_its_whole_process_group_is_killed() {
    let bin = scratch("matrix-timeout-bin");
    let marker = bin.join("grandchild-survived");
    let stub = hanging_runtime(&bin, &marker);
    let out = scratch("matrix-timeout");
    let t0 = std::time::Instant::now();
    let o = bare(&["matrix", "--out", out.to_str().unwrap(), "--runtime", "nc-rust-native"])
        .args(ONE_CELL)
        .env("NC_RUST_BIN", &stub)
        .env("NC_CONFORMANCE_TIMEOUT_S", "1")
        .output()
        .unwrap();
    let t = text(&o);
    assert!(t0.elapsed().as_secs() < 20, "{t}");
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.lines().any(|l| l == "FAILED g1 nc-rust-native p=3 b=4096 r=1024 v=off: timeout after 1 s"), "{t}");
    assert_eq!(tsv_rows(&out)[0][6..8], ["failed".to_string(), "timeout after 1 s".to_string()]);
    std::thread::sleep(std::time::Duration::from_secs(4));
    assert!(!marker.exists(), "the stand-in's child outlived the timeout kill");
}

// @spec NC-DST-CONF-021
#[test]
fn a_time_limit_that_is_not_a_positive_whole_number_is_a_usage_error() {
    for bad in ["0", "-3", "1.5", "soon"] {
        let out = scratch("matrix-bad-timeout").join("never-created");
        let o = bare(&["matrix", "--out", out.to_str().unwrap()]).env("NC_CONFORMANCE_TIMEOUT_S", bad).output().unwrap();
        let t = text(&o);
        assert_eq!(o.status.code(), Some(64), "{bad}: {t}");
        assert!(t.contains("NC_CONFORMANCE_TIMEOUT_S"), "{bad}: {t}");
        assert!(!out.exists(), "{bad}: something ran:\n{t}");
    }
}
