//! Topological upgrade benchmark (fraud-velocity-design §1.3).
use nc_core::pipeline::PASS;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const EXE: &str = env!("CARGO_BIN_EXE_fraud-bench");
const SLOTS: u64 = 3000;
/// The small fixture: 20000 positions, barrier 2500, so C = 8 CHECKPOINTs and E defaults to 4.
const SMALL: [&str; 10] = ["--records", "20000", "--slots", "3000", "--barrier", "2500", "--runs", "3", "--dist", "uniform"];

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("fraud-upgrade-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn bench(out: &Path, extra: &[&str]) -> Output {
    Command::new(EXE).arg("--out").arg(out).args(SMALL).args(extra).output().unwrap()
}

fn rows(out: &Path) -> Vec<Vec<String>> {
    std::fs::read_to_string(out.join("results.tsv")).unwrap().lines().skip(1).map(|l| l.split('\t').map(str::to_owned).collect()).collect()
}

fn nc_rust() -> PathBuf {
    nc_conformance::cell::nc_rust_bin(false).expect("nc-rust builds")
}

/// A shell wrapper around nc-rust: logs every invocation's arguments to `log`, then runs `body`
/// (which may use `$real`) in place of a plain `exec`.
fn wrapper(dir: &Path, name: &str, body: &str) -> (PathBuf, PathBuf) {
    let log = dir.join(format!("{name}.log"));
    let p = dir.join(name);
    std::fs::write(&p, format!("#!/bin/sh\nreal=\"{}\"\necho \"$*\" >> \"{}\"\n{body}\n", nc_rust().display(), log.display())).unwrap();
    std::fs::set_permissions(&p, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    (p, log)
}

fn header(nc: &Path, file: &Path) -> String {
    let o = Command::new(nc).args(["savepoint", "inspect"]).arg(file).output().unwrap();
    assert!(o.status.success(), "{}", text(&o));
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn field(line: &str, key: &str) -> u64 {
    nc_conformance::cell::json_field(line, key).and_then(|v| v.parse().ok()).unwrap_or_else(|| panic!("{key} in {line}"))
}

fn sha(p: &Path) -> String {
    nc_conformance::cell::sha256_file(p).unwrap()
}

/// The upgrade table rows of RESULTS.md, split into cells.
fn upgrade_rows(md: &str) -> Vec<Vec<String>> {
    let sec = md.split("## Topological upgrade").nth(1).unwrap_or_else(|| panic!("no upgrade section in:\n{md}"));
    let sec = sec.split("\n## ").next().unwrap();
    sec.lines()
        .filter(|l| l.starts_with("| uniform |") || l.starts_with("| zipf |"))
        .map(|l| l.trim_matches('|').split(" | ").map(|c| c.trim().to_string()).collect())
        .collect()
}

// ---------------------------------------------------------------------------------------------
// fraud.slack

// @spec NC-GYM-FRAUD-018
#[test]
fn fraud_slack_declares_the_slack_bytes_no_scratch_and_assoc_commutative() {
    let i = nc_gym_fraud::slack::operator().info();
    assert_eq!(i.name, "fraud.slack");
    assert_eq!(i.abi_version, 1);
    assert_eq!(i.layout_id, 1);
    assert_eq!(i.profile_id, 1);
    assert_eq!(i.owned_slot_bytes, 0x0000_FF00_0000_0000);
    assert_eq!(i.owned_scratch_bytes, 0);
    assert!(i.algebra.associative && i.algebra.commutative && !i.algebra.sticky_only, "{:?}", i.algebra);
}

// @spec NC-GYM-FRAUD-019
#[test]
fn fraud_slack_counts_each_record_with_wrapping_and_passes() {
    let table = nc_core::state::StateTable::new(4);
    let mut slot = [0x5Au8; 64];
    slot[40..48].copy_from_slice(&(u64::MAX - 1).to_le_bytes());
    table.write_slot(2, &slot);
    let mut op = nc_gym_fraud::slack::operator();
    let ctx = nc_abi::OpCtx { epoch_id: 0, op_index: 2, op_count: 4, abi_version: 1, _reserved: 0 };
    let mut rec: nc_abi::WireRecord = nc_abi::bytemuck::Zeroable::zeroed();
    rec.domain_id = 2;
    rec.timestamp_ns = 77;
    let before = rec;
    let owned = op.info().owned_slot_bytes;
    let mut counts = vec![];
    for _ in 0..3 {
        assert_eq!(op.apply(&ctx, &mut rec, table.slot(2).with_owned(owned)), PASS);
        let s = table.read_slot(2);
        counts.push(u64::from_le_bytes(s[40..48].try_into().unwrap()));
        assert!(s[..40].iter().chain(&s[48..]).all(|&b| b == 0x5A), "only bytes 40..47 change: {s:?}");
    }
    assert_eq!(counts, vec![u64::MAX, 0, 1]);
    assert_eq!(nc_abi::bytemuck::bytes_of(&rec), nc_abi::bytemuck::bytes_of(&before), "the record is not written");
    assert_eq!(table.read_slot(1), [0u8; 64]);
}

// ---------------------------------------------------------------------------------------------
// The slack-claim byte checks

fn export_image(slots: u64, f: impl Fn(u64, usize) -> u8) -> Vec<u8> {
    let mut v = vec![0xEEu8; 4096 + slots as usize * 64];
    for i in 0..slots {
        for b in 0..64 {
            v[4096 + i as usize * 64 + b] = f(i, b);
        }
    }
    v
}

// @spec NC-GYM-FRAUD-022, NC-GYM-FRAUD-023
#[test]
fn the_slack_check_compares_fraud_bytes_with_the_baseline_and_slack_bytes_with_the_reference() {
    let base = export_image(70, |i, b| (i as u8).wrapping_mul(3).wrapping_add(b as u8));
    let reference = export_image(70, |i, b| if (40..48).contains(&b) { (i as u8) ^ 0x33 } else { 0 });
    let got = export_image(70, |i, b| if (40..48).contains(&b) { (i as u8) ^ 0x33 } else { (i as u8).wrapping_mul(3).wrapping_add(b as u8) });
    nc_gym_fraud::upgrade::slack_check(&got, &base, &reference, 70).expect("equal bytes pass");
    // The headers (the first 4096 bytes) are not compared.
    let mut g = got.clone();
    g[10] ^= 1;
    nc_gym_fraud::upgrade::slack_check(&g, &base, &reference, 70).expect("header bytes are not compared");
    for (slot, byte, want) in [(0u64, 0usize, "0..39"), (69, 39, "0..39"), (5, 48, "48..63"), (12, 63, "48..63"), (7, 40, "40..47"), (69, 47, "40..47")] {
        let mut g = got.clone();
        g[4096 + slot as usize * 64 + byte] ^= 0x80;
        let e = nc_gym_fraud::upgrade::slack_check(&g, &base, &reference, 70).unwrap_err();
        assert!(e.contains(&format!("slot {slot}")) && e.contains(want), "{slot} {byte}: {e}");
    }
    assert!(nc_gym_fraud::upgrade::slack_check(&got[..got.len() - 64], &base, &reference, 70).is_err());
}

// ---------------------------------------------------------------------------------------------
// The leg child process

/// A small fixture and the epoch-4 stop base of it, made with nc-rust.
fn stop_base(dir: &Path) -> PathBuf {
    let fx = dir.join("fx.bin");
    let cfg = nc_datagen::Config {
        seed: nc_datagen::GOLDEN_SEED,
        record_count: 20_000,
        slot_count: SLOTS,
        barrier_every: 2500,
        poison_every: 997,
        dist: nc_datagen::Dist::Uniform,
        zipf_contiguous: false,
        crc: true,
    };
    nc_datagen::write_stream(&fx, &cfg).unwrap();
    for (name, stop) in [("full", None), ("stop", Some("4"))] {
        let d = dir.join(name);
        std::fs::create_dir_all(&d).unwrap();
        let mut c = Command::new(nc_rust());
        c.arg("run").arg("--in").arg(&fx).arg("--out").arg(d.join("egress.bin")).arg("--dlq").arg(d.join("dlq.bin")).arg("--savepoint").arg(d.join("sp"));
        c.args(["--profile", "account", "--layout", "fraud_auth", "--slots", "3000", "--operators", "fraud.spend,fraud.velocity,fraud.geo", "--partition", "3"]);
        if let Some(e) = stop {
            c.args(["--stop-at-epoch", e]);
        }
        let o = c.output().unwrap();
        assert!(o.status.success(), "{}", text(&o));
        let o = Command::new(nc_rust()).args(["savepoint", "export"]).arg(d.join("sp")).arg("--out").arg(d.join("export.bin")).output().unwrap();
        assert!(o.status.success(), "{}", text(&o));
    }
    fx
}

fn leg(fx: &Path, dir: &Path, ops: &str, partition: &str) -> Output {
    Command::new(EXE)
        .args(["__upgrade-leg", "--in"])
        .arg(fx)
        .arg("--dir")
        .arg(dir)
        .args(["--operators", ops, "--partition", partition, "--slots", "3000"])
        .env("NC_PHASE_TIMERS", "1")
        .output()
        .unwrap()
}

fn copy_base(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for f in ["sp.a", "sp.b", "egress.bin", "dlq.bin"] {
        std::fs::copy(from.join(f), to.join(f)).unwrap();
    }
}

// @spec NC-GYM-FRAUD-016, NC-GYM-FRAUD-025
#[test]
fn the_leg_child_restores_a_repartitioned_chain_and_reports_its_first_operator_call() {
    let dir = scratch("leg-repartition");
    let fx = stop_base(&dir);
    let run = dir.join("run");
    copy_base(&dir.join("stop"), &run);
    let o = leg(&fx, &run, "fraud.spend,fraud.velocity,fraud.geo", "1,1,1");
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    let stdout = String::from_utf8_lossy(&o.stdout).into_owned();
    let lines: Vec<&str> = stdout.lines().collect();
    let stop = *lines.last().unwrap();
    assert_eq!(nc_conformance::cell::json_field(stop, "code").as_deref(), Some("NC-OK"), "{t}");
    // 20001 records; epoch 4 ends at record 10000; the restored run consumes the rest.
    assert_eq!(field(stop, "records_in"), 10_001, "{t}");
    assert_eq!(field(stop, "last_epoch"), 8, "{t}");
    let m = lines.iter().find(|l| l.contains("\"first_apply_raw_ns\"")).unwrap_or_else(|| panic!("{t}"));
    let (s, f, e) = (field(m, "start_raw_ns"), field(m, "first_apply_raw_ns"), field(m, "end_raw_ns"));
    assert!(s < f && f < e, "start {s} first call {f} end {e}");
    assert!(field(m, "end_mono_ns") > field(m, "start_mono_ns"));
    // The restored three-stage run produces the uninterrupted one-stage run's bytes.
    let o = Command::new(nc_rust()).args(["savepoint", "export"]).arg(run.join("sp")).arg("--out").arg(run.join("export.bin")).output().unwrap();
    assert!(o.status.success(), "{}", text(&o));
    for f in ["egress.bin", "dlq.bin", "export.bin"] {
        assert_eq!(sha(&run.join(f)), sha(&dir.join("full").join(f)), "{f}");
    }
}

// @spec NC-GYM-FRAUD-026
#[test]
fn the_leg_child_reports_the_restore_phase_time() {
    let dir = scratch("leg-restore-phase");
    let fx = stop_base(&dir);
    let run = dir.join("run");
    copy_base(&dir.join("stop"), &run);
    let o = leg(&fx, &run, "fraud.spend,fraud.velocity,fraud.geo", "1,1,1");
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    let stdout = String::from_utf8_lossy(&o.stdout).into_owned();
    let m = stdout.lines().find(|l| l.contains("\"first_apply_raw_ns\"")).unwrap_or_else(|| panic!("{t}"));
    assert!(field(m, "restore_ns") > 0, "the restore of a 3000-slot pair takes time: {m}");
}

// @spec NC-GYM-FRAUD-020
#[test]
fn the_leg_child_restores_the_slack_chain_and_counts_from_zero() {
    let dir = scratch("leg-slack");
    let fx = stop_base(&dir);
    let run = dir.join("run");
    copy_base(&dir.join("stop"), &run);
    let o = leg(&fx, &run, "fraud.spend,fraud.velocity,fraud.slack,fraud.geo", "1,1,2");
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    let stop = String::from_utf8_lossy(&o.stdout).lines().last().unwrap().to_string();
    assert_eq!(field(&stop, "records_in"), 10_001, "{t}");
    let o = Command::new(nc_rust()).args(["savepoint", "export"]).arg(run.join("sp")).arg("--out").arg(run.join("export.bin")).output().unwrap();
    assert!(o.status.success(), "{}", text(&o));
    let got = std::fs::read(run.join("export.bin")).unwrap();
    let base = std::fs::read(dir.join("full/export.bin")).unwrap();
    let mut counted = 0u64;
    for i in 0..SLOTS as usize {
        let (g, b) = (&got[4096 + i * 64..4096 + i * 64 + 64], &base[4096 + i * 64..4096 + i * 64 + 64]);
        assert_eq!((&g[..40], &g[48..]), (&b[..40], &b[48..]), "slot {i}");
        counted += u64::from_le_bytes(g[40..48].try_into().unwrap());
    }
    // Only records after epoch 4 were counted: fewer than the 10000 positions that follow it,
    // and more than none.
    assert!(counted > 9000 && counted < 10_000, "{counted}");
}

// @spec NC-GYM-FRAUD-016
#[test]
fn the_leg_child_rejects_an_unknown_operator_and_a_missing_flag() {
    let dir = scratch("leg-usage");
    let o = Command::new(EXE).args(["__upgrade-leg", "--in", "/nonexistent", "--dir"]).arg(&dir).args(["--operators", "fraud.nope", "--partition", "1", "--slots", "3"]).output().unwrap();
    assert_eq!(o.status.code(), Some(64), "{}", text(&o));
    let o = Command::new(EXE).args(["__upgrade-leg", "--dir"]).arg(&dir).output().unwrap();
    assert_eq!(o.status.code(), Some(64), "{}", text(&o));
}

// ---------------------------------------------------------------------------------------------
// The harness

// @spec NC-GYM-FRAUD-015
#[test]
fn an_upgrade_epoch_outside_1_to_c_minus_1_is_a_usage_error_before_any_fixture() {
    let out = scratch("epoch");
    for extra in [
        &["--upgrade", "--upgrade-epoch", "0"][..],
        &["--upgrade", "--upgrade-epoch", "8"],
        &["--upgrade", "--upgrade-epoch", "99"],
        &["--upgrade", "--barrier", "20000"],
        &["--upgrade", "--barrier", "30000"],
    ] {
        let o = bench(&out, extra);
        let t = text(&o);
        assert_eq!(o.status.code(), Some(64), "{extra:?}: {t}");
        assert!(t.contains("--upgrade") && t.contains("1..=") && !t.contains("panicked"), "{t}");
        let fixtures = std::fs::read_dir(out.join("fixtures")).map(|d| d.count()).unwrap_or(0);
        assert_eq!(fixtures, 0, "{extra:?} generated a fixture");
    }
}

// @spec NC-GYM-FRAUD-013, NC-GYM-FRAUD-014, NC-GYM-FRAUD-021, NC-GYM-FRAUD-028, NC-GYM-FRAUD-029, NC-GYM-FRAUD-033
#[test]
fn skip_matrix_upgrade_runs_the_baseline_the_stop_leg_and_the_reference_and_writes_no_results_md() {
    let dir = scratch("legs");
    let (nc, log) = wrapper(&dir, "nc-rust-log", "exec \"$real\" \"$@\"");
    let out = dir.join("out");
    let o = bench(&out, &["--skip-matrix", "--upgrade", "--nc-rust", nc.to_str().unwrap()]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(!out.join("RESULTS.md").exists() && !dir.join("RESULTS.md").exists(), "no RESULTS.md without --results");
    let log = std::fs::read_to_string(&log).unwrap();
    let runs: Vec<&str> = log.lines().filter(|l| l.starts_with("run ")).collect();
    let fx = out.join("fixtures/uniform-r20000-s3000-b2500.bin");
    let chain = "--operators fraud.spend,fraud.velocity,fraud.geo --partition 3 --operator-impl native";
    // The upgrade baseline (FRAUD-028/029) and the stop leg at the default E = floor(8 / 2) = 4 (FRAUD-013/014).
    assert_eq!(runs.len(), 2, "{log}");
    assert!(runs[0].contains(&format!("--in {}", fx.display())) && runs[0].contains(chain) && !runs[0].contains("--stop-at-epoch"), "{}", runs[0]);
    assert!(runs[1].contains(&format!("--in {}", fx.display())) && runs[1].contains(chain) && runs[1].ends_with("--stop-at-epoch 4"), "{}", runs[1]);
    assert!(!log.contains("--verify-ownership"), "{log}");
    // The upgrade base: the stop leg's savepoint pair, egress and DLQ, at epoch 4.
    let up = out.join("runs/upgrade/uniform");
    let base = up.join("stop");
    for f in ["sp.a", "sp.b", "egress.bin", "dlq.bin"] {
        assert!(base.join(f).is_file(), "{f} of the upgrade base");
    }
    let epochs: Vec<u64> = ["sp.a", "sp.b"].iter().map(|f| field(&header(&nc_rust(), &base.join(f)), "epoch_id")).collect();
    assert_eq!(epochs.iter().max(), Some(&4), "{epochs:?}");
    let h4 = header(&nc_rust(), &base.join(if epochs[0] == 4 { "sp.a" } else { "sp.b" }));
    assert_eq!(std::fs::metadata(base.join("egress.bin")).unwrap().len(), field(&h4, "egress_record_offset") * 128);
    // The upgrade baseline's export file is kept, and is the uninterrupted run's export.
    let kept = up.join("baseline-export.bin");
    assert_eq!(field(&header(&nc_rust(), &kept), "epoch_id"), 8);
    // The reference input: the fixture from one past the epoch-4 CHECKPOINT, epochs kept (FRAUD-021).
    let off = field(&h4, "ingress_record_offset");
    assert_eq!(off, 10_000);
    let suffix = std::fs::read(up.join("suffix.bin")).unwrap();
    assert_eq!(suffix, std::fs::read(&fx).unwrap()[off as usize * 128..]);
    let first_cp = suffix.chunks(128).find(|r| r[22] == nc_abi::status::CHECKPOINT).unwrap();
    assert_eq!(u64::from_le_bytes(first_cp[0..8].try_into().unwrap()), 5, "the first CHECKPOINT of the suffix keeps epoch E+1");
    // The reference ran from a fresh base through epochs 5..=8.
    let r = header(&nc_rust(), &up.join("reference/export.bin"));
    assert_eq!(field(&r, "epoch_id"), 8, "{r}");
    assert_eq!(field(&r, "ingress_record_offset"), 20_000 - off, "{r}");
    assert!(t.lines().any(|l| l.contains("reference") && l.contains("fraud.spend,fraud.velocity,fraud.slack,fraud.geo") && l.contains("p=4")), "{t}");
    // Every leg ran and checked: three timed restore runs per variant.
    let rows = rows(&out);
    for (rt, p) in [("upgrade-repartition", "1,1,1"), ("upgrade-slack", "1,1,2")] {
        let mine: Vec<_> = rows.iter().filter(|r| r[1] == rt).collect();
        assert_eq!(mine.len(), 3, "{rows:?}");
        assert!(mine.iter().all(|r| r[0] == "uniform" && r[2] == p && r[4] == "match"), "{mine:?}");
    }
}

// @spec NC-GYM-FRAUD-025, NC-GYM-FRAUD-027, NC-GYM-FRAUD-031, NC-GYM-FRAUD-032
#[test]
fn the_upgrade_runs_last_and_writes_its_table_and_results_tsv_rows() {
    let out = scratch("full");
    let results = out.join("RESULTS.md");
    let o = bench(&out, &["--phases", "--hotpath", "--upgrade", "--results", results.to_str().unwrap()]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    // Order (FRAUD-031): every in-memory, end-to-end and phase line before the first upgrade line.
    let lines: Vec<&str> = t.lines().collect();
    let first_up = lines.iter().position(|l| l.starts_with("upgrade ")).unwrap_or_else(|| panic!("{t}"));
    for (i, l) in lines.iter().enumerate() {
        if l.starts_with("hotpath ") || l.starts_with("phase run ") || l.starts_with("uniform nc-rust-") {
            assert!(i < first_up, "{l} after the first upgrade line:\n{t}");
        }
    }
    // results.tsv (FRAUD-032).
    let rows = rows(&out);
    let mut resume: Vec<(String, Vec<u64>)> = vec![];
    for (rt, p) in [("upgrade-repartition", "1,1,1"), ("upgrade-slack", "1,1,2")] {
        let mine: Vec<_> = rows.iter().filter(|r| r[1] == rt).collect();
        assert_eq!(mine.len(), 3, "{rows:?}");
        for (k, r) in mine.iter().enumerate() {
            assert_eq!((r[0].as_str(), r[2].as_str(), r[3].as_str(), r[4].as_str()), ("uniform", p, &*(k + 1).to_string(), "match"), "{r:?}");
            assert_eq!(r[6], "10001", "{r:?}");
            assert!(r[7].is_empty(), "records_per_s is empty: {r:?}");
            let load: f64 = r[9].parse().unwrap();
            assert!(load >= 0.0, "{r:?}");
        }
        resume.push((rt.to_string(), mine.iter().map(|r| r[5].parse::<u64>().unwrap()).collect()));
    }
    // The table (FRAUD-025, FRAUD-027).
    let md = std::fs::read_to_string(&results).unwrap();
    assert!(md.contains("warm page cache"), "{md}");
    let table = upgrade_rows(&md);
    assert_eq!(table.len(), 2, "{md}");
    for (row, (variant, check), (_, ns)) in itertools(&table, &resume) {
        assert_eq!(row[1], variant, "{row:?}");
        assert_eq!(row[2], "4", "E: {row:?}");
        assert_eq!(row[3], "3", "runs: {row:?}");
        let ms = |c: &str| c.parse::<f64>().unwrap_or_else(|_| panic!("{c} in {row:?}"));
        let (med, lo, hi) = (ms(&row[4]), ms(&row[5]), ms(&row[6]));
        let mut s = ns.clone();
        s.sort();
        let close = |a: f64, b: u64| (a - b as f64 / 1e6).abs() < 0.0015;
        assert!(close(lo, s[0]) && close(med, s[1]) && close(hi, s[2]), "{row:?} vs results.tsv {s:?}");
        assert_eq!(row[8], check, "{row:?}");
    }
}

fn itertools<'a>(table: &'a [Vec<String>], resume: &'a [(String, Vec<u64>)]) -> Vec<(&'a Vec<String>, (&'static str, &'static str), &'a (String, Vec<u64>))> {
    let want = [("3 → 1,1,1", "digests equal"), ("3 → 1,1,2 + fraud.slack", "slots 0..39,48..63 equal baseline; 40..47 equal slack reference")];
    table.iter().zip(want).zip(resume).map(|((a, b), c)| (a, b, c)).collect()
}

// @spec NC-GYM-FRAUD-026
#[test]
fn the_upgrade_table_has_a_median_restore_validation_time() {
    let out = scratch("restore-col");
    let results = out.join("RESULTS.md");
    let o = bench(&out, &["--skip-matrix", "--upgrade", "--results", results.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let md = std::fs::read_to_string(&results).unwrap();
    for row in upgrade_rows(&md) {
        let v: f64 = row[7].parse().unwrap_or_else(|_| panic!("restore validation in {row:?}"));
        assert!(v > 0.0, "{row:?}");
    }
}

// @spec NC-GYM-FRAUD-017, NC-GYM-FRAUD-024
#[test]
fn a_repartition_run_whose_export_differs_is_discarded_kept_and_fails() {
    let dir = scratch("tamper");
    // Appends a byte to the export of every repartition restore run.
    let (nc, _) = wrapper(&dir, "nc-rust-tamper", "\"$real\" \"$@\"\nrc=$?\ncase \"$*\" in \"savepoint export \"*/repartition/sp*) printf x >> \"$5\";; esac\nexit $rc");
    let out = dir.join("out");
    let results = out.join("RESULTS.md");
    let o = bench(&out, &["--skip-matrix", "--upgrade", "--nc-rust", nc.to_str().unwrap(), "--results", results.to_str().unwrap()]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("MISMATCH"), "{t}");
    for r in rows(&out).iter().filter(|r| r[1] == "upgrade-repartition") {
        assert_eq!(r[4], "mismatch", "{r:?}");
        assert!(r[5].is_empty(), "a mismatched run records no time: {r:?}");
    }
    for k in 1..=3 {
        let kept = out.join(format!("runs/mismatch/upgrade-uniform-repartition-run{k}"));
        assert!(kept.join("export.bin").is_file() && kept.join("egress.bin").is_file(), "{} not kept", kept.display());
    }
    // The slack variant is unaffected.
    assert!(rows(&out).iter().filter(|r| r[1] == "upgrade-slack").all(|r| r[4] == "match"));
    let table = upgrade_rows(&std::fs::read_to_string(&results).unwrap());
    assert!(table[0][8].contains("export"), "{:?}", table[0]);
    assert_eq!(table[0][3], "0", "{:?}", table[0]);
}

// @spec NC-GYM-FRAUD-024
#[test]
fn a_failed_stop_leg_is_kept_and_fails_the_bench() {
    let dir = scratch("stopfail");
    let (nc, _) = wrapper(&dir, "nc-rust-stopfail", "case \"$*\" in *--stop-at-epoch*) \"$real\" \"$@\"; exit 70;; esac\nexec \"$real\" \"$@\"");
    let out = dir.join("out");
    let o = bench(&out, &["--skip-matrix", "--upgrade", "--nc-rust", nc.to_str().unwrap()]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    let kept = out.join("runs/mismatch/upgrade-uniform-stop-run1");
    assert!(kept.join("egress.bin").is_file(), "{} not kept: {t}", kept.display());
    assert!(!rows(&out).iter().any(|r| r[1].starts_with("upgrade-") && r[4] == "match"), "no restore run is timed without an upgrade base");
}

// @spec NC-GYM-FRAUD-030
#[test]
fn an_unavailable_nc_rust_lists_the_upgrade_rows_unavailable_and_exits_2() {
    let out = scratch("unavailable");
    let results = out.join("RESULTS.md");
    let o = bench(&out, &["--skip-matrix", "--upgrade", "--nc-rust", "/nonexistent/nc-rust", "--results", results.to_str().unwrap()]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(2), "{t}");
    let table = upgrade_rows(&std::fs::read_to_string(&results).unwrap());
    assert_eq!(table.len(), 2);
    for row in &table {
        assert!(row[8].starts_with("unavailable: runtime missing: nc-rust"), "{row:?}");
        assert_eq!(row[3], "0", "{row:?}");
    }
    let rows = rows(&out);
    let up: Vec<_> = rows.iter().filter(|r| r[1].starts_with("upgrade-")).collect();
    assert_eq!(up.len(), 2, "{rows:?}");
    assert!(up.iter().all(|r| r[4] == "unavailable" && r[5].is_empty()), "{up:?}");
}
