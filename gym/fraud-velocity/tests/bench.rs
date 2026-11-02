//! Fraud-velocity benchmark harness (fraud-velocity-design §1.1).
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const EXE: &str = env!("CARGO_BIN_EXE_fraud-bench");

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("fraud-bench-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn small(out: &Path, extra: &[&str]) -> Output {
    Command::new(EXE)
        .args(["--out", out.to_str().unwrap(), "--records", "20000", "--slots", "3000", "--barrier", "2500", "--runs", "3"])
        .args(extra)
        .output()
        .unwrap()
}

fn rows(out: &Path) -> Vec<Vec<String>> {
    std::fs::read_to_string(out.join("results.tsv")).unwrap().lines().skip(1).map(|l| l.split('\t').map(str::to_owned).collect()).collect()
}

// @spec NC-GYM-FRAUD-001
#[test]
fn cells_cover_both_distributions_every_runtime_and_every_partition() {
    let cells = nc_gym_fraud::cells();
    assert_eq!(cells.len(), 2 * 4 * 3);
    for d in ["uniform", "zipf"] {
        for rt in ["nc-rust-native", "nc-rust-c-ffi", "nc-go", "nc-elixir"] {
            for p in ["3", "2,1", "1,1,1"] {
                assert!(cells.iter().any(|c| c.dist == d && c.runtime.slug() == rt && c.partition == p), "{d} {rt} {p}");
            }
        }
    }
}

// @spec NC-GYM-FRAUD-001, NC-GYM-FRAUD-002
#[test]
fn every_nc_rust_run_matches_the_baseline_before_its_time_is_recorded() {
    let out = scratch("ok");
    let results = out.join("RESULTS.md");
    let o = small(&out, &["--results", results.to_str().unwrap()]);
    let t = text(&o);
    let rows = rows(&out);
    // dist, runtime, partition, run, status, wall_ns, records_in, records_per_s
    let timed: Vec<_> = rows.iter().filter(|r| r[4] == "match").collect();
    assert_eq!(timed.len(), 2 * 2 * 3 * 3, "{t}");
    for r in &timed {
        assert!(r[1].starts_with("nc-rust-"), "{r:?}");
        assert!(r[5].parse::<u64>().unwrap() > 0 && r[7].parse::<f64>().unwrap() > 0.0, "{r:?}");
        assert_eq!(r[6], "20001", "records_in counts every consumed record: {r:?}");
    }
    assert!(!rows.iter().any(|r| r[4] == "mismatch"), "{t}");
    let md = std::fs::read_to_string(&results).unwrap();
    assert!(md.contains("WSL2") || md.contains("native Linux"), "{md}");
    for d in ["uniform", "zipf"] {
        for rt in ["nc-rust-native", "nc-rust-c-ffi"] {
            for p in ["3", "2,1", "1,1,1"] {
                assert!(md.contains(&format!("| {d} | {rt} | {p} | 3 |")), "{d} {rt} {p} missing from:\n{md}");
            }
        }
    }
    let missing = ["nc-go", "nc-elixir"].iter().filter(|rt| md.contains(&format!("| {rt} |")) && md.contains("missing")).count();
    assert_eq!(o.status.code(), Some(if missing > 0 { 2 } else { 0 }), "{t}");
}

// @spec NC-GYM-FRAUD-002
#[test]
fn a_run_whose_digests_differ_from_the_baseline_is_not_timed() {
    let real = nc_conformance::cell::nc_rust_bin(false).expect("nc-rust builds");
    let dir = scratch("tamper");
    let wrapper = dir.join("nc-rust-tamper");
    std::fs::write(
        &wrapper,
        format!(
            "#!/bin/sh\n\"{}\" \"$@\"\nrc=$?\nif [ \"$1\" = run ]; then\n  case \" $* \" in *\" c-ffi \"*)\n    prev=; for a in \"$@\"; do [ \"$prev\" = --out ] && out=$a; prev=$a; done\n    printf x >> \"$out\";;\n  esac\nfi\nexit $rc\n",
            real.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&wrapper, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let out = dir.join("out");
    let results = out.join("RESULTS.md");
    let o = small(&out, &["--nc-rust", wrapper.to_str().unwrap(), "--dist", "uniform", "--results", results.to_str().unwrap()]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("MISMATCH"), "{t}");
    for r in rows(&out).iter().filter(|r| r[1] == "nc-rust-c-ffi") {
        assert_eq!(r[4], "mismatch", "{r:?}");
        assert!(r[5].is_empty() && r[7].is_empty(), "a mismatched run records no timing: {r:?}");
    }
    let md = std::fs::read_to_string(&results).unwrap();
    assert!(!md.contains("| uniform | nc-rust-c-ffi | 3 | 3 |"), "{md}");
    assert!(md.contains("| uniform | nc-rust-native | 3 | 3 |"), "{md}");
}
