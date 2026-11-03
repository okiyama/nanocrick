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

/// A small bench over nc-rust alone: the foreign-runtime variables are cleared so the row counts the
/// tests assert do not depend on the environment (the full matrix is exercised by `RESULTS.md` runs).
fn small(out: &Path, extra: &[&str]) -> Output {
    Command::new(EXE)
        .args(["--out", out.to_str().unwrap(), "--records", "20000", "--slots", "3000", "--barrier", "2500", "--runs", "3"])
        .env_remove("NC_GO_BIN").env_remove("NC_ELIXIR_BIN").env_remove("NC_GO_FAULT_BIN").env_remove("NC_ELIXIR_FAULT_BIN")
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
    // The mismatched runs are listed in RESULTS.md and their run directories kept for inspection.
    assert!(md.contains("## Cells with failed or mismatched runs"), "{md}");
    for p in ["3", "2,1", "1,1,1"] {
        for run in 1..=3 {
            assert!(md.contains(&format!("| uniform | nc-rust-c-ffi | {p} | run {run} | mismatch | egress |")), "{p} run {run} in:\n{md}");
            let kept = out.join(format!("runs/mismatch/uniform-nc-rust-c-ffi-p{}-run{run}", p.replace(',', "_")));
            assert!(kept.join("egress.bin").is_file() && kept.join("export.bin").is_file(), "{} not kept", kept.display());
        }
    }
}

fn cpu_model() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("model name").map(|r| r.trim_start_matches([' ', '\t', ':']).to_string()))
        .unwrap()
}

// @spec NC-GYM-FRAUD-001
#[test]
fn results_md_states_the_detected_host_the_results_filesystem_and_how_the_fixture_is_cached() {
    let out = scratch("host");
    let results = out.join("RESULTS.md");
    let o = small(&out, &["--dist", "uniform", "--results", results.to_str().unwrap()]);
    let md = std::fs::read_to_string(&results).unwrap_or_else(|_| panic!("{}", text(&o)));
    let host = md.lines().find(|l| l.starts_with("- **Host**: ")).unwrap_or_else(|| panic!("{md}"));
    assert!(host.contains(&cpu_model()) && (host.contains("WSL2") || host.contains("native Linux")), "{host}");
    assert!(!md.contains("reference box"), "{md}");
    assert!(!md.contains("warm"), "{md}");
    assert!(md.contains("generated, or read by the untimed baseline run, immediately before its timed runs"), "{md}");
    let canon = out.canonicalize().unwrap();
    let dir = md.lines().find(|l| l.starts_with("- **Results directory**: ")).unwrap_or_else(|| panic!("{md}"));
    assert!(dir.contains(&format!("`{}`", canon.display())) && dir.contains("filesystem `"), "{dir}");
    let o = small(&out, &["--dist", "uniform", "--results", results.to_str().unwrap(), "--host", "bench box 7"]);
    let md = std::fs::read_to_string(&results).unwrap_or_else(|_| panic!("{}", text(&o)));
    assert!(md.lines().any(|l| l == "- **Host**: bench box 7"), "{md}");
}

// @spec NC-GYM-FRAUD-001
#[test]
fn a_barrier_of_zero_is_a_usage_error() {
    let out = scratch("barrier0");
    let o = Command::new(EXE).args(["--out", out.to_str().unwrap(), "--barrier", "0"]).output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(64), "{t}");
    assert!(t.contains("--barrier") && !t.contains("panicked"), "{t}");
}

// @spec NC-GYM-FRAUD-001
#[test]
fn a_fixture_is_reused_only_when_its_meta_sidecar_matches() {
    let out = scratch("meta");
    let generated = |o: &Output| text(o).lines().any(|l| l.starts_with("generated "));
    let o = small(&out, &["--dist", "uniform"]);
    assert!(generated(&o), "{}", text(&o));
    let fx = out.join("fixtures/uniform-r20000-s3000-b2500.bin");
    let meta_path = out.join("fixtures/uniform-r20000-s3000-b2500.bin.meta");
    let meta = std::fs::read_to_string(&meta_path).unwrap();
    for want in ["seed=0x4e414e4f43524b01", "poison_every=997", "crc=on", "nc-datagen="] {
        assert!(meta.lines().any(|l| l.starts_with(want)), "{want} in:\n{meta}");
    }
    let o = small(&out, &["--dist", "uniform"]);
    assert!(!generated(&o), "an unchanged fixture was regenerated:\n{}", text(&o));
    std::fs::write(&meta_path, meta.replace("poison_every=997", "poison_every=1000")).unwrap();
    assert!(generated(&small(&out, &["--dist", "uniform"])), "a fixture with a different .meta was reused");
    assert_eq!(std::fs::read_to_string(&meta_path).unwrap(), meta);
    std::fs::remove_file(&meta_path).unwrap();
    assert!(generated(&small(&out, &["--dist", "uniform"])), "a fixture without .meta was reused");
    assert!(fx.is_file());
}

// @spec NC-GYM-FRAUD-001
#[test]
fn an_unavailable_reason_is_one_markdown_safe_line() {
    let bin = scratch("reason-bin");
    for tool in ["go", "elixir"] {
        let p = bin.join(tool);
        std::fs::write(&p, "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(&p, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    }
    let out = scratch("reason");
    let results = out.join("RESULTS.md");
    let o = Command::new(EXE)
        .args(["--out", out.to_str().unwrap(), "--records", "20000", "--slots", "3000", "--barrier", "2500", "--runs", "3", "--dist", "uniform"])
        .arg("--results")
        .arg(&results)
        .env("NC_GO_BIN", "/nonexistent/a|b")
        .env_remove("NC_ELIXIR_BIN")
        .env("PATH", format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default()))
        .output()
        .unwrap();
    let md = std::fs::read_to_string(&results).unwrap_or_else(|_| panic!("{}", text(&o)));
    assert!(md.contains("| uniform | nc-go | 3 | runtime missing: nc-go (NC_GO_BIN=/nonexistent/a\\|b is not an executable file) |"), "{md}");
}
