mod common;
use common::*;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").join(rel)
}

fn hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

fn code_of(o: &std::process::Output) -> (i32, String) {
    (o.status.code().unwrap_or(-1), json_field(&stop_line(o), "code").unwrap_or_default())
}

// @spec NC-LIB-CONF-020
#[test]
fn golden_fixture_digests_match_the_committed_values() {
    for (name, recs) in [("g1", nc_datagen::g1()), ("g2", nc_datagen::g2()), ("g3", nc_datagen::g3())] {
        let d = RunDir::new(name, &recs);
        assert!(d.run("3", &[]).status.success());
        let (egress, dlq, export) = d.artifacts();
        for (artifact, bytes) in [("egress", &egress), ("dlq", &dlq), ("export", &export)] {
            let want = std::fs::read_to_string(repo(&format!("libraries/conformance/fixtures/{name}/{artifact}.sha256"))).unwrap();
            assert_eq!(hex(bytes), want.trim(), "{name} {artifact}");
        }
    }
}

// @spec NC-LIB-RT-040
#[test]
fn numeric_ids_and_the_topology_alias_are_equivalent() {
    let g1 = nc_datagen::g1();
    let a = RunDir::new("symbolic", &g1);
    assert!(a.run("2,1", &[]).status.success());
    let b = RunDir::new("numeric", &g1);
    let mut args = b.run_args("3", &[]);
    let i = args.iter().position(|x| x == "--partition").unwrap();
    args.splice(i..i + 2, ["--topology-stages".to_string(), "2".to_string()]);
    for (flag, val) in [("--profile", "1"), ("--layout", "1")] {
        let j = args.iter().position(|x| x == flag).unwrap();
        args[j + 1] = val.to_string();
    }
    let o = Command::new(EXE).args(&args).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(a.artifacts() == b.artifacts());
    for sub in ["verify", "inspect"] {
        let file = a.p("sp.b");
        let o = Command::new(EXE).args(["savepoint", sub]).arg(&file).output().unwrap();
        assert!(o.status.success(), "savepoint {sub}: {}", String::from_utf8_lossy(&o.stderr));
    }
}

// @spec NC-LIB-RT-042
#[test]
fn c_ffi_reference_operators_are_byte_identical_to_native() {
    for (name, recs) in [("g1", nc_datagen::g1()), ("g2", nc_datagen::g2()), ("g3", nc_datagen::g3())] {
        let native = RunDir::new(name, &recs);
        assert!(native.run("3", &["--operator-impl", "native"]).status.success());
        let want = native.artifacts();
        for p in ["3", "2,1", "1,1,1"] {
            for batch in ["1", "4096"] {
                let d = RunDir::new(name, &recs);
                let o = d.run(p, &["--operator-impl", "c-ffi", "--batch", batch]);
                assert!(o.status.success(), "{name} {p} c-ffi: {}", String::from_utf8_lossy(&o.stderr));
                assert!(d.artifacts() == want, "{name} partition {p} batch {batch}: c-ffi differs from native");
            }
        }
    }
}

// @spec NC-LIB-CONF-002
#[test]
fn c_reference_library_exports_the_prefixed_tier1_entry_points() {
    let src = repo("libraries/conformance/operators/fraud_ops.c");
    let dir = tmpdir("fraud-ops-c");
    let obj = dir.join("fraud_ops.o");
    let o = Command::new("cc")
        .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-c"])
        .arg(format!("-I{}", repo("libraries/abi").display()))
        .arg(&src)
        .arg("-o")
        .arg(&obj)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let syms = String::from_utf8(Command::new("nm").arg("-g").arg(&obj).output().unwrap().stdout).unwrap();
    for op in ["spend", "velocity", "geo"] {
        for f in ["abi_version", "info", "apply", "apply_batch"] {
            let name = format!("nc_op_fraud_{op}_{f}");
            assert!(syms.lines().any(|l| l.ends_with(&format!(" T {name}"))), "missing export {name}");
        }
    }
}

// @spec NC-LIB-RT-043
#[test]
fn the_first_error_in_precedence_order_decides_the_exit_code() {
    let g1 = nc_datagen::g1();
    let d = RunDir::new("precedence", &g1);
    let set = |args: &mut Vec<String>, flag: &str, val: &str| {
        let i = args.iter().position(|x| x == flag).unwrap();
        args[i + 1] = val.to_string();
    };
    let run = |args: &[String]| code_of(&Command::new(EXE).args(args).output().unwrap());

    // usage (64) beats missing input (66)
    let mut a = d.run_args("3", &["--batch", "0"]);
    set(&mut a, "--in", "/nonexistent/in.bin");
    assert_eq!(run(&a), (64, "NC-E-USAGE".into()));
    // missing input (66) beats missing sink directory (74)
    let mut a = d.run_args("3", &[]);
    set(&mut a, "--in", "/nonexistent/in.bin");
    set(&mut a, "--out", "/nonexistent/dir/out.bin");
    assert_eq!(run(&a), (66, "NC-E-INPUT-MISSING".into()));
    // missing sink directory (74) beats a bad partition (78)
    let mut a = d.run_args("2,2", &[]);
    set(&mut a, "--out", "/nonexistent/dir/out.bin");
    assert_eq!(run(&a), (74, "NC-E-IO".into()));
    // build-time configuration (78) beats an invalid savepoint (65)
    std::fs::write(d.p("sp.a"), vec![0u8; 8192]).unwrap();
    assert_eq!(run(&d.run_args("2,2", &[])), (78, "NC-E-PARTITION".into()));
    // restore (65) beats --stop-at-epoch <= restored epoch (64)
    assert_eq!(run(&d.run_args("3", &["--stop-at-epoch", "1"])), (65, "NC-E-SAVEPOINT-INVALID".into()));
    // --operator-impl is a usage error for runtimes other than nc-rust: not applicable here.
}

/// Peak RSS of one `nc-rust run` in KiB, via `/usr/bin/time -f %M`.
fn peak_rss_kib(d: &RunDir) -> u64 {
    let o = Command::new("/usr/bin/time").args(["-f", "%M", EXE]).args(d.run_args("3", &[])).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stderr).lines().rev().find_map(|l| l.trim().parse().ok()).expect("peak RSS line")
}

// @spec NC-LIB-CONF-026
#[test]
#[ignore = "slow: writes a 1.28 GB ingress file; run with --ignored"]
fn peak_rss_does_not_grow_with_input_length() {
    let mut cfg = nc_datagen::Config {
        seed: nc_datagen::GOLDEN_SEED,
        record_count: 1_000_000,
        slot_count: 3000,
        barrier_every: 250_000,
        poison_every: 997,
        dist: nc_datagen::Dist::Uniform,
        zipf_contiguous: false,
        crc: true,
    };
    let small = RunDir::new("rss-1e6", &nc_datagen::generate(&cfg));
    cfg.record_count = 10_000_000;
    cfg.barrier_every = 2_500_000;
    let large = RunDir::new("rss-1e7", &nc_datagen::generate(&cfg));
    let (a, b) = (peak_rss_kib(&small), peak_rss_kib(&large));
    assert!(b.saturating_sub(a) < 4 * 1024, "peak RSS grew from {a} KiB to {b} KiB");
}
