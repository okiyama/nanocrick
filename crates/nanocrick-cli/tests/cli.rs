mod common;
use common::*;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

fn code_of(o: &std::process::Output) -> (i32, String) {
    (o.status.code().unwrap_or(-1), json_field(&stop_line(o), "code").unwrap_or_default())
}

// @spec NC-DST-CONF-020
#[test]
fn golden_fixture_digests_match_the_committed_values() {
    for (name, recs) in [("g1", nc_datagen::g1()), ("g2", nc_datagen::g2()), ("g3", nc_datagen::g3())] {
        let d = RunDir::new(name, &recs);
        assert!(d.run("3", &[]).status.success());
        let (egress, dlq, export) = d.artifacts();
        for (artifact, bytes) in [("egress", &egress), ("dlq", &dlq), ("export", &export)] {
            let want = std::fs::read_to_string(repo(&format!("conformance/fixtures/{name}/{artifact}.sha256"))).unwrap();
            assert_eq!(hex(bytes), want.trim(), "{name} {artifact}");
        }
    }
}

// @spec NC-CORE-RT-040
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

// @spec NC-CORE-RT-042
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

// @spec NC-DST-CONF-002
#[test]
fn c_reference_library_exports_the_prefixed_tier1_entry_points() {
    let src = repo("conformance/operators/fraud_ops.c");
    let dir = tmpdir("fraud-ops-c");
    let obj = dir.join("fraud_ops.o");
    let o = Command::new("cc")
        .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-c"])
        .arg(format!("-I{}", repo("crates/nanocrick-abi/include").display()))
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

// @spec NC-CORE-RT-043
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

// @spec NC-CORE-RT-043
#[test]
fn a_run_that_fails_before_restore_creates_no_sink_file() {
    let g1 = nc_datagen::g1();
    let set = |args: &mut Vec<String>, flag: &str, val: &str| {
        let i = args.iter().position(|x| x == flag).unwrap();
        args[i + 1] = val.to_string();
    };
    let run = |args: &[String]| code_of(&Command::new(EXE).args(args).output().unwrap());
    let no_sinks = |d: &RunDir, what: &str| assert!(!d.p("out.bin").exists() && !d.p("dlq.bin").exists(), "{what}: a sink file was created");

    // usage (64), missing input (66)
    let d = RunDir::new("no-sinks-64", &g1);
    assert_eq!(run(&d.run_args("3", &["--batch", "0"])), (64, "NC-E-USAGE".into()));
    no_sinks(&d, "usage");
    let d = RunDir::new("no-sinks-66", &g1);
    let mut a = d.run_args("3", &[]);
    set(&mut a, "--in", "/nonexistent/in.bin");
    assert_eq!(run(&a), (66, "NC-E-INPUT-MISSING".into()));
    no_sinks(&d, "missing input");

    // A missing parent directory of either sink (74) beats a bad partition (78), and creates neither sink.
    for flag in ["--out", "--dlq"] {
        let d = RunDir::new("no-sinks-74", &g1);
        let mut a = d.run_args("2,2", &[]);
        set(&mut a, flag, "/nonexistent/dir/sink.bin");
        assert_eq!(run(&a), (74, "NC-E-IO".into()), "{flag}");
        no_sinks(&d, flag);
        // ... and missing input (66) beats it.
        set(&mut a, "--in", "/nonexistent/in.bin");
        assert_eq!(run(&a), (66, "NC-E-INPUT-MISSING".into()), "{flag}");
    }

    // Every build-time configuration check (78) runs before a sink file is created.
    let d = RunDir::new("no-sinks-78-partition", &g1);
    assert_eq!(run(&d.run_args("2,2", &[])), (78, "NC-E-PARTITION".into()));
    no_sinks(&d, "partition");
    let d = RunDir::new("no-sinks-78-profile", &g1);
    assert_eq!(run(&d.run_args("3", &["--profile", "entity"])), (78, "NC-E-PROFILE-MISMATCH".into()));
    no_sinks(&d, "profile");
    let d = RunDir::new("no-sinks-78-ownership", &g1);
    let mut a = d.run_args("2", &[]);
    set(&mut a, "--operators", "fraud.spend,fraud.spend");
    assert_eq!(run(&a), (78, "NC-E-OWNERSHIP-OVERLAP".into()));
    no_sinks(&d, "ownership");

    // A savepoint of another configuration (78) fails the restore before the sinks are touched.
    let d = RunDir::new("no-sinks-78-savepoint", &g1);
    assert!(d.run("3", &[]).status.success());
    std::fs::remove_file(d.p("out.bin")).unwrap();
    std::fs::remove_file(d.p("dlq.bin")).unwrap();
    let mut a = d.run_args("3", &[]);
    set(&mut a, "--slots", "3001");
    assert_eq!(run(&a), (78, "NC-E-SAVEPOINT-CONFIG".into()));
    no_sinks(&d, "savepoint config");
}

/// After a successful restore, `--stop-at-epoch E <= restored epoch` is a usage error (64); any
/// restore failure (65, 70, 78) is reported instead of it.
// @spec NC-CORE-RT-043
#[test]
fn stop_at_epoch_is_checked_after_the_restore() {
    let g1 = nc_datagen::g1();
    let run = |args: &[String]| code_of(&Command::new(EXE).args(args).output().unwrap());
    let d = RunDir::new("stop-after-restore", &g1);
    assert!(d.run("3", &[]).status.success()); // commits epochs 1..=4
    for e in ["4", "1"] {
        assert_eq!(run(&d.run_args("3", &["--stop-at-epoch", e])), (64, "NC-E-USAGE".into()), "E = {e}");
    }
    // A restore failure of each kind beats it.
    let mut slots = d.run_args("3", &["--stop-at-epoch", "4"]);
    let i = slots.iter().position(|x| x == "--slots").unwrap();
    slots[i + 1] = "3001".into();
    assert_eq!(run(&slots), (78, "NC-E-SAVEPOINT-CONFIG".into()));
    std::fs::copy(d.p("sp.b"), d.p("sp.a")).unwrap(); // two valid files with equal epochs
    assert_eq!(run(&d.run_args("3", &["--stop-at-epoch", "4"])), (70, "NC-E-INVARIANT".into()));
    std::fs::write(d.p("sp.a"), vec![0u8; 8192]).unwrap();
    std::fs::write(d.p("sp.b"), vec![0u8; 8192]).unwrap();
    assert_eq!(run(&d.run_args("3", &["--stop-at-epoch", "4"])), (65, "NC-E-SAVEPOINT-INVALID".into()));
}

// @spec NC-CORE-RT-004
#[test]
fn ring_and_batch_beyond_2_pow_20_are_usage_errors() {
    let d = RunDir::new("bounds", &[]);
    // A multi-stage partition builds the rings, so only the bound keeps a huge --ring from being allocated.
    for (partition, flag, val) in [("2,1", "--ring", "4611686018427387904"), ("2,1", "--ring", "2097152"), ("3", "--batch", "1099511627776"), ("3", "--batch", "1048577")] {
        let o = d.run(partition, &[flag, val]);
        assert_eq!(code_of(&o), (64, "NC-E-USAGE".into()), "{flag} {val}: {}", String::from_utf8_lossy(&o.stderr));
    }
    // 2^20 is valid for both (a single stage builds no rings).
    let o = d.run("3", &["--ring", "1048576", "--batch", "1048576"]);
    assert_eq!(code_of(&o), (0, "NC-OK".into()), "{}", String::from_utf8_lossy(&o.stderr));
}

/// A panic outside an operator call is caught at the top level. No input makes a correct CLI
/// panic, so the `fault-inject` point `cli_panic` panics inside the command dispatch.
// @spec NC-CORE-RT-041
#[cfg(feature = "fault-inject")]
#[test]
fn a_panic_outside_an_operator_call_is_reported_as_an_invariant_failure() {
    let d = RunDir::new("panic", &nc_datagen::g1());
    let o = Command::new(EXE).args(d.run_args("3", &[])).env("NC_FAULT_POINT", "cli_panic").output().unwrap();
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(code_of(&o), (70, "NC-E-INVARIANT".into()), "{stderr}");
    assert_eq!(json_field(&stop_line(&o), "stop").as_deref(), Some("error"), "{stderr}");
    assert!(stderr.contains("panicked at"), "the default panic hook still reports: {stderr}");
    assert!(stderr.contains("nc-rust: panic: "), "{stderr}");
    assert!(!d.p("out.bin").exists() && !d.p("dlq.bin").exists(), "the panic precedes the command");
}

/// `savepoint verify` and `savepoint inspect` print one line on stdout; when stdout cannot be
/// written (/dev/full fails every write with ENOSPC) the command fails with `NC-E-IO` (exit 74)
/// and the JSON stop line, the §7 exit code of an I/O failure.
// @spec NC-CORE-RT-043, NC-CORE-RT-041
#[test]
fn a_failed_stdout_write_in_savepoint_verify_or_inspect_is_an_io_error() {
    let d = RunDir::new("stdout-full", &nc_datagen::g1());
    assert!(d.run("3", &[]).status.success());
    for cmd in ["verify", "inspect"] {
        let full = std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap();
        let o = Command::new(EXE).args(["savepoint", cmd]).arg(d.p("sp.b")).stdout(full).output().unwrap();
        let stderr = String::from_utf8_lossy(&o.stderr);
        assert_eq!(code_of(&o), (74, "NC-E-IO".into()), "{cmd}: {stderr}");
        assert_eq!(json_field(&stop_line(&o), "stop").as_deref(), Some("error"), "{cmd}: {stderr}");
        assert!(!stderr.contains("panicked at"), "{cmd}: {stderr}");
        // The same command with a writable stdout succeeds.
        let ok = Command::new(EXE).args(["savepoint", cmd]).arg(d.p("sp.b")).output().unwrap();
        assert_eq!(code_of(&ok), (0, "NC-OK".into()), "{cmd}");
    }
}

/// Peak RSS of one `nc-rust run` in KiB, via `/usr/bin/time -f %M`.
fn peak_rss_kib(d: &RunDir) -> u64 {
    let o = Command::new("/usr/bin/time").args(["-f", "%M", EXE]).args(d.run_args("3", &[])).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stderr).lines().rev().find_map(|l| l.trim().parse().ok()).expect("peak RSS line")
}

// @spec NC-DST-CONF-026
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

/// The partition check uses checked arithmetic: an entry of 0, an entry or a sum above the chain
/// length, or an entry too large for the integer type is `NC-E-PARTITION` (exit 78). It is a
/// build-time configuration check (step 3 of the precedence), so a missing input (66) is reported
/// first and no sink file is created; an entry that is not a decimal integer is a usage error (64).
// @spec NC-CORE-RT-003
#[test]
fn a_partition_that_overflows_or_exceeds_the_chain_is_a_partition_error() {
    let d = RunDir::new("partition-overflow", &nc_datagen::g1());
    for p in ["18446744073709551615,4", "18446744073709551616,4", "0,3", "4", "2,2", "1,1,1,1"] {
        let o = d.run(p, &[]);
        assert_eq!(code_of(&o), (78, "NC-E-PARTITION".into()), "--partition {p}: {}", String::from_utf8_lossy(&o.stderr));
    }
    for p in ["a,2", ",3", "-1,4"] {
        let o = d.run(p, &[]);
        assert_eq!(code_of(&o), (64, "NC-E-USAGE".into()), "--partition {p}: {}", String::from_utf8_lossy(&o.stderr));
    }
    let mut a = d.run_args("18446744073709551615,4", &[]);
    a[2] = "/nonexistent/in.bin".into();
    assert_eq!(code_of(&Command::new(EXE).args(&a).output().unwrap()), (66, "NC-E-INPUT-MISSING".into()));
    assert!(!d.p("out.bin").exists() && !d.p("dlq.bin").exists(), "a sink file was created");
}

/// An argument that is not valid UTF-8 is a usage error (64) reported with the JSON stop line,
/// never an uncaught panic.
// @spec NC-CORE-RT-041
#[test]
fn a_non_utf8_argument_is_a_usage_error() {
    use std::ffi::{OsStr, OsString};
    use std::os::unix::ffi::OsStrExt;
    let d = RunDir::new("non-utf8", &nc_datagen::g1());
    let mut run: Vec<OsString> = d.run_args("3", &[]).into_iter().map(OsString::from).collect();
    run[4] = d.0.join(OsStr::from_bytes(b"out\xff.bin")).into_os_string();
    for args in [run, vec![OsString::from(OsStr::from_bytes(b"\xff\xfe"))]] {
        let o = Command::new(EXE).args(&args).output().unwrap();
        let stderr = String::from_utf8_lossy(&o.stderr);
        assert_eq!(code_of(&o), (64, "NC-E-USAGE".into()), "{args:?}: {stderr}");
        assert_eq!(json_field(&stop_line(&o), "stop").as_deref(), Some("error"), "{stderr}");
        assert!(!stderr.contains("panicked"), "{stderr}");
    }
    let names: Vec<_> = std::fs::read_dir(&d.0).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, vec![OsString::from("in.bin")], "no file is created");
}

/// `--in` naming a directory or an unreadable file is `NC-E-IO` (74) at precedence step (2),
/// before the build-time checks, and no sink file is created.
// @spec NC-CORE-RT-043
#[test]
fn an_input_that_is_a_directory_or_unreadable_is_an_io_error_before_build_checks() {
    let g1 = nc_datagen::g1();
    let run = |args: &[String]| code_of(&Command::new(EXE).args(args).output().unwrap());
    let set = |args: &mut Vec<String>, flag: &str, val: &str| {
        let i = args.iter().position(|x| x == flag).unwrap();
        args[i + 1] = val.to_string();
    };
    let d = RunDir::new("in-is-dir", &g1);
    std::fs::create_dir(d.p("indir")).unwrap();
    let mut a = d.run_args("2,2", &[]);
    set(&mut a, "--in", &d.p("indir").display().to_string());
    assert_eq!(run(&a), (74, "NC-E-IO".into()));
    assert!(!d.p("out.bin").exists() && !d.p("dlq.bin").exists(), "a sink file was created");
    // Unreadable file (skipped when running as a user that can read it anyway).
    use std::os::unix::fs::PermissionsExt;
    let d = RunDir::new("in-unreadable", &g1);
    std::fs::set_permissions(d.p("in.bin"), std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::File::open(d.p("in.bin")).is_err() {
        assert_eq!(run(&d.run_args("2,2", &[])), (74, "NC-E-IO".into()));
        assert!(!d.p("out.bin").exists() && !d.p("dlq.bin").exists(), "a sink file was created");
    }
}

/// The sink parent is the path with trailing separators removed and its last component dropped.
// @spec NC-CORE-RT-043
#[test]
fn a_sink_path_ending_in_a_separator_passes_the_parent_check_and_fails_at_creation() {
    let g1 = nc_datagen::g1();
    let run = |args: &[String]| code_of(&Command::new(EXE).args(args).output().unwrap());
    let d = RunDir::new("sink-slash", &g1);
    let sink = format!("{}/nodir/", d.0.display());
    let mut a = d.run_args("2,2", &[]);
    let i = a.iter().position(|x| x == "--out").unwrap();
    a[i + 1] = sink.clone();
    assert_eq!(run(&a), (78, "NC-E-PARTITION".into()));
    let mut a = d.run_args("3", &[]);
    let i = a.iter().position(|x| x == "--out").unwrap();
    a[i + 1] = sink;
    assert_eq!(run(&a), (74, "NC-E-IO".into()));
    // A relative single component with a trailing slash has the current directory as parent.
    let mut a = d.run_args("2,2", &[]);
    let i = a.iter().position(|x| x == "--out").unwrap();
    a[i + 1] = "nodir/".into();
    assert_eq!(run(&a), (78, "NC-E-PARTITION".into()));
}

/// `last_epoch` is the restored epoch on every exit after a restore with nothing committed.
// @spec NC-CORE-RT-041
#[test]
fn last_epoch_is_the_restored_epoch_on_error_exits_after_restore() {
    let g1 = nc_datagen::g1();
    let d = RunDir::new("last-epoch", &g1);
    assert!(d.run("3", &[]).status.success()); // commits epochs 1..=4
    let o = d.run("3", &["--stop-at-epoch", "2"]);
    let line = stop_line(&o);
    assert_eq!((o.status.code(), json_field(&line, "last_epoch").as_deref(), json_field(&line, "epochs_committed").as_deref()), (Some(64), Some("4"), Some("0")), "{line}");
    // Input that no longer matches the savepoint's ingress cursor.
    nc_datagen::write_file(&d.p("in.bin"), &g1[..5]).unwrap();
    let o = d.run("3", &[]);
    let line = stop_line(&o);
    assert_eq!((o.status.code(), json_field(&line, "code").as_deref(), json_field(&line, "last_epoch").as_deref()), (Some(65), Some("NC-E-INPUT-MISMATCH"), Some("4")), "{line}");
}

/// The phase names of runtime-design §5.1, in report order.
const PHASES: [&str; 14] = [
    "read", "validate", "operators", "ring_send", "ring_recv", "ack_wait", "terminal", "sink_write", "sink_sync", "commit_merge", "commit_hash", "commit_write",
    "commit_sync", "restore",
];

// @spec NC-CORE-RT-062, NC-CORE-RT-063
#[test]
fn phase_timers_report_every_phase_before_the_stop_line_and_change_no_output() {
    let g1 = nc_datagen::g1();
    for p in ["3", "1,1,1"] {
        let plain = RunDir::new("phases-unset", &g1);
        let o = Command::new(EXE).args(plain.run_args(p, &[])).env_remove("NC_PHASE_TIMERS").output().unwrap();
        assert!(o.status.success());
        assert!(!String::from_utf8_lossy(&o.stderr).contains("phases_ns"), "unset: no phases line");
        let empty = RunDir::new("phases-empty", &g1);
        let o = Command::new(EXE).args(empty.run_args(p, &[])).env("NC_PHASE_TIMERS", "").output().unwrap();
        assert!(o.status.success());
        assert!(!String::from_utf8_lossy(&o.stderr).contains("phases_ns"), "empty: no phases line");
        let timed = RunDir::new("phases-on", &g1);
        let o = Command::new(EXE).args(timed.run_args(p, &[])).env("NC_PHASE_TIMERS", "1").output().unwrap();
        assert!(o.status.success());
        let err = String::from_utf8_lossy(&o.stderr).into_owned();
        let lines: Vec<&str> = err.lines().collect();
        assert!(lines.len() >= 2, "{err}");
        let line = lines[lines.len() - 2];
        assert!(json_field(lines[lines.len() - 1], "code").as_deref() == Some("NC-OK"), "the stop line stays last: {err}");
        let body = line.strip_prefix("{\"phases_ns\":{").and_then(|r| r.strip_suffix("}}")).unwrap_or_else(|| panic!("phases line: {line}"));
        let fields: Vec<(&str, u64)> = body
            .split(',')
            .map(|f| {
                let (k, v) = f.split_once(':').unwrap();
                (k.trim_matches('"'), v.parse().unwrap())
            })
            .collect();
        assert_eq!(fields.iter().map(|f| f.0).collect::<Vec<_>>(), PHASES, "{line}");
        let ns = |name: &str| fields.iter().find(|f| f.0 == name).unwrap().1;
        assert!(ns("read") > 0 && ns("validate") > 0 && ns("operators") > 0 && ns("commit_hash") > 0 && ns("commit_sync") > 0 && ns("restore") > 0, "{line}");
        assert_eq!(ns("ring_send") > 0, p != "3", "only a multi-stage partition hands sub-batches between stages: {line}");
        assert!(timed.artifacts() == plain.artifacts(), "partition {p}: phase timers changed the output");
    }
}

/// The `phases_ns` line of a timed run, if any, checked to sit just before the stop line.
fn phases_line_of(o: &std::process::Output) -> Option<String> {
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    let lines: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).collect();
    let at = lines.iter().position(|l| l.starts_with("{\"phases_ns\":"))?;
    assert_eq!(at + 2, lines.len(), "the phases line sits immediately before the stop line: {err}");
    Some(lines[at].to_string())
}

/// With `NC_PHASE_TIMERS` set, every run whose restore succeeded writes the phases line, whatever
/// its exit code, and its output bytes are those of the same run without the variable.
// @spec NC-CORE-RT-062
#[test]
fn a_timed_run_writes_the_phases_line_on_every_exit_after_its_restore() {
    let g1 = nc_datagen::g1();
    let timed = |d: &RunDir, extra: &[&str]| Command::new(EXE).args(d.run_args("3", extra)).env("NC_PHASE_TIMERS", "1").output().unwrap();
    // Exit 0, fresh start and restore.
    let d = RunDir::new("phases-exit0", &g1);
    for stop in ["2", "3"] {
        let o = timed(&d, &["--stop-at-epoch", stop]);
        assert_eq!(o.status.code(), Some(0));
        let line = phases_line_of(&o).expect("exit 0 writes the phases line");
        assert!(line.contains("\"restore\":") && line.ends_with("}}"), "{line}");
    }
    // Exit 64 after the restore: --stop-at-epoch not after the restored epoch.
    let o = timed(&d, &["--stop-at-epoch", "1"]);
    assert_eq!(code_of(&o), (64, "NC-E-USAGE".into()));
    assert!(phases_line_of(&o).is_some(), "exit 64 after the restore");
    // Exit 65 after the restore: a truncated tail of the ingress.
    assert_eq!(g1.last().map(|r| r.status_flag), Some(0xFE), "G1 ends with END_OF_STREAM");
    let t = RunDir::new("phases-truncated", &g1[..g1.len() - 1]);
    append_garbage(&t.p("in.bin"));
    let o = timed(&t, &[]);
    assert_eq!(code_of(&o), (65, "NC-E-INPUT-TRUNCATED".into()));
    assert!(phases_line_of(&o).is_some(), "exit 65 from processing");
    // Output bytes match an untimed run.
    let (a, b) = (RunDir::new("phases-bytes-on", &g1), RunDir::new("phases-bytes-off", &g1));
    assert!(timed(&a, &[]).status.success());
    assert!(Command::new(EXE).args(b.run_args("3", &[])).env_remove("NC_PHASE_TIMERS").output().unwrap().status.success());
    assert!(a.artifacts() == b.artifacts());
}

/// A timed run that ends before or during its restore writes no phases line.
// @spec NC-CORE-RT-079
#[test]
fn a_timed_run_ending_before_or_during_restore_writes_no_phases_line() {
    let g1 = nc_datagen::g1();
    let timed = |args: &[String]| Command::new(EXE).args(args).env("NC_PHASE_TIMERS", "1").output().unwrap();
    let set = |mut args: Vec<String>, flag: &str, val: &str| {
        let i = args.iter().position(|x| x == flag).unwrap();
        args[i + 1] = val.to_string();
        args
    };
    let d = RunDir::new("phases-none", &g1);
    let mut cases: Vec<(&str, Vec<String>, (i32, &str))> = vec![
        ("usage", d.run_args("3", &["--batch", "0"]), (64, "NC-E-USAGE")),
        ("missing input", set(d.run_args("3", &[]), "--in", "/nonexistent/in.bin"), (66, "NC-E-INPUT-MISSING")),
        ("missing sink directory", set(d.run_args("3", &[]), "--out", "/nonexistent/dir/out.bin"), (74, "NC-E-IO")),
        ("partition", d.run_args("2,2", &[]), (78, "NC-E-PARTITION")),
    ];
    for (what, args, want) in cases.drain(..) {
        let o = timed(&args);
        assert_eq!(code_of(&o), (want.0, want.1.into()), "{what}");
        assert!(phases_line_of(&o).is_none(), "{what}: no phases line");
    }
    // Failures of the restore itself.
    let restore_fail = |what: &str, spoil: &dyn Fn(&RunDir), want: (i32, &str)| {
        let d = RunDir::new("phases-restore", &g1);
        assert!(d.run("3", &["--stop-at-epoch", "2"]).status.success());
        spoil(&d);
        let o = timed(&d.run_args("3", &[]));
        assert_eq!(code_of(&o), (want.0, want.1.into()), "{what}");
        assert!(phases_line_of(&o).is_none(), "{what}: no phases line");
    };
    restore_fail("invalid savepoint", &|d| {
        std::fs::write(d.p("sp.a"), vec![0u8; 8192]).unwrap();
        std::fs::write(d.p("sp.b"), vec![0u8; 8192]).unwrap();
    }, (65, "NC-E-SAVEPOINT-INVALID"));
    restore_fail("equal epochs", &|d| {
        std::fs::copy(d.p("sp.b"), d.p("sp.a")).unwrap();
    }, (70, "NC-E-INVARIANT"));
    restore_fail("ingress mismatch", &|d| nc_datagen::write_file(&d.p("in.bin"), &nc_datagen::g1()[..5]).unwrap(), (65, "NC-E-INPUT-MISMATCH"));
    restore_fail("short sink", &|d| std::fs::write(d.p("out.bin"), b"").unwrap(), (65, "NC-E-SINK-SHORT"));
    let d = RunDir::new("phases-config", &g1);
    assert!(d.run("3", &[]).status.success());
    let o = timed(&set(d.run_args("3", &[]), "--slots", "3001"));
    assert_eq!(code_of(&o), (78, "NC-E-SAVEPOINT-CONFIG".into()));
    assert!(phases_line_of(&o).is_none(), "savepoint config: no phases line");
}

/// `nc-rust savepoint inspect` prints `slab_write_offset` immediately after `barrier_timestamp_ns`.
// @spec NC-CORE-RT-072
#[test]
fn savepoint_inspect_prints_slab_write_offset() {
    let d = tmpdir("inspect-slab");
    let state = nc_core::state::StateTable::new(64);
    let h = nc_core::savepoint::CommitHeader {
        epoch_id: 3,
        ingress_record_offset: 9,
        egress_record_offset: 4,
        dlq_record_offset: 1,
        barrier_timestamp_ns: 1234,
        slab_write_offset: 0x1_0000_0001,
    };
    std::fs::write(d.join("sp.a"), nc_core::savepoint::image(&state, 1, &h)).unwrap();
    let o = Command::new(EXE).args(["savepoint", "inspect"]).arg(d.join("sp.a")).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(out.contains("\"barrier_timestamp_ns\":1234,\"slab_write_offset\":4294967297,\"header_crc32\":"), "{out}");
    assert_eq!(json_field(&out, "slab_write_offset").as_deref(), Some("4294967297"));
    // A CLI run writes 0: FileSource keeps no sidecar.
    let r = RunDir::new("inspect-run", &nc_datagen::g1());
    assert!(r.run("3", &[]).status.success());
    let o = Command::new(EXE).args(["savepoint", "inspect"]).arg(r.p("sp.a")).output().unwrap();
    assert_eq!(json_field(&String::from_utf8_lossy(&o.stdout), "slab_write_offset").as_deref(), Some("0"));
}

// @spec NC-CORE-STATE-073
#[test]
fn savepoint_export_with_neither_image_present_fails_66_and_writes_nothing() {
    let d = tmpdir("export-missing");
    let out = d.join("export.bin");
    let o = Command::new(EXE).args(["savepoint", "export"]).arg(d.join("sp")).arg("--out").arg(&out).output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(66), "{err}");
    assert!(err.contains("NC-E-INPUT-MISSING"), "{err}");
    assert!(!out.exists() && !d.join("export.bin.tmp").exists(), "export wrote a file");
    let left: Vec<_> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert!(left.is_empty(), "export left {left:?}");
}
