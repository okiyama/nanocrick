//! Conformance matrix runner (conformance-design §6.1, §6.3).
mod common;
use common::*;

// @spec NC-LIB-CONF-021
#[test]
fn the_matrix_has_432_cells_over_the_named_axes() {
    let cells = nc_conformance::matrix::cells();
    assert_eq!(cells.len(), 3 * 4 * 3 * 3 * 2 * 2);
    let rt: std::collections::BTreeSet<_> = cells.iter().map(|c| c.runtime.slug()).collect();
    assert_eq!(rt.into_iter().collect::<Vec<_>>(), ["nc-elixir", "nc-go", "nc-rust-c-ffi", "nc-rust-native"]);
    let parts: std::collections::BTreeSet<_> = cells.iter().map(|c| c.partition).collect();
    assert_eq!(parts.into_iter().collect::<Vec<_>>(), ["1,1,1", "2,1", "3"]);
    let batches: std::collections::BTreeSet<_> = cells.iter().map(|c| c.batch).collect();
    assert_eq!(batches.into_iter().collect::<Vec<_>>(), [1, 7, 4096]);
    let rings: std::collections::BTreeSet<_> = cells.iter().map(|c| c.ring).collect();
    assert_eq!(rings.into_iter().collect::<Vec<_>>(), [2, 1024]);
    assert_eq!(cells.iter().filter(|c| c.verify_ownership).count(), cells.len() / 2);
    let fx: std::collections::BTreeSet<_> = cells.iter().map(|c| c.fixture).collect();
    assert_eq!(fx.into_iter().collect::<Vec<_>>(), ["g1", "g2", "g3"]);
}

// @spec NC-LIB-CONF-021
#[test]
fn every_nc_rust_cell_matches_the_committed_golden_digests() {
    let out = scratch("matrix");
    let o = run(&["matrix", "--out", out.to_str().unwrap()]);
    let t = text(&o);
    let tsv = std::fs::read_to_string(out.join("matrix.tsv")).unwrap();
    let rows: Vec<Vec<&str>> = tsv.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    assert_eq!(rows.len(), 432, "{t}");
    for r in &rows {
        match r[1] {
            "nc-rust-native" | "nc-rust-c-ffi" => assert_eq!(r[6], "match", "{r:?}"),
            "nc-go" if !foreign_runtime_available("go", "NC_GO_BIN") => assert!(r[6] == "unavailable" && r[7].contains("missing"), "{r:?}"),
            "nc-elixir" if !foreign_runtime_available("elixir", "NC_ELIXIR_BIN") => assert!(r[6] == "unavailable" && r[7].contains("missing"), "{r:?}"),
            _ => assert_eq!(r[6], "match", "{r:?}"),
        }
    }
    let unavailable = rows.iter().filter(|r| r[6] == "unavailable").count();
    assert_eq!(o.status.code(), Some(if unavailable > 0 { 2 } else { 0 }), "{t}");
    let s = summary(&o);
    assert!(s.starts_with(if unavailable > 0 { "INCOMPLETE" } else { "PASS" }), "{s}");
    assert!(s.contains("432 cells"), "{s}");
}

// @spec NC-LIB-CONF-021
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
