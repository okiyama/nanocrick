//! Flags, start-up order, manifest and the headless JSON line (ants-design §5.4, §9).
mod common;
use common::*;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

fn nc_ants(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_nc-ants")).args(args).output().unwrap();
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// Every file in `dir` with its bytes (`None` when `dir` does not exist).
fn snapshot(dir: &Path) -> Option<BTreeMap<String, Vec<u8>>> {
    let rd = std::fs::read_dir(dir).ok()?;
    Some(rd.map(|e| e.unwrap()).map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::read(e.path()).unwrap())).collect())
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// A run directory after one headless run of 100 ants to tick 4, `checkpoint_every` 2.
fn ran(name: &str) -> std::path::PathBuf {
    let d = scratch(name).join("run");
    let (code, _, err) = nc_ants(&["--headless", "--ticks", "4", "--ants", "100", "--checkpoint-every", "2", "--dir", s(&d)]);
    assert_eq!(code, 0, "{err}");
    d
}

// @spec NC-ZOO-ANTS-CLI-001
#[test]
fn usage_errors_exit_64_before_touching_any_file() {
    let base = scratch("cli-usage");
    let fresh = base.join("never");
    let existing = ran("cli-usage-existing");
    let snap = snapshot(&existing);
    let bad: &[&[&str]] = &[
        &["--bogus"],
        &["--ants", "0"],
        &["--ants", "16777216"],
        &["--ants", "x"],
        &["--ants"],
        &["--seed", "-1"],
        &["--seed", "18446744073709551616"],
        &["--arena", "0x5"],
        &["--arena", "5x0"],
        &["--arena", "1073741825x5"],
        &["--arena", "5"],
        &["--tick-hz", "0"],
        &["--tick-hz", "1001"],
        &["--checkpoint-every", "0"],
        &["--checkpoint-every", "1048577"],
        &["--spawn-health", "0"],
        &["--spawn-health", "1073741825"],
        &["--rules", "chaos"],
        &["--dvr-depth", "65"],
        &["--ant-px", "0"],
        &["--ant-px", "17"],
        &["--ticks", "0", "--headless"],
        &["--ticks", "9223372036854775809", "--headless"],
        &["--headless", "--ticks", "4", "--swap-at", "0"],
        &["--headless"],
        &["--swap-at", "2"],
        &["--fresh", "--ants", "0"],
    ];
    for args in bad {
        for dir in [&fresh, &existing] {
            let mut a: Vec<&str> = args.to_vec();
            a.extend(["--dir", s(dir)]);
            let (code, _, err) = nc_ants(&a);
            assert_eq!(code, 64, "{a:?}: {err}");
            assert!(!err.is_empty());
        }
        assert!(!fresh.exists(), "{args:?} created the run directory");
        assert_eq!(snapshot(&existing), snap, "{args:?} changed a run file");
    }
    // The upper bounds themselves parse (checked through the start-up only).
    let (code, _, err) = nc_ants(&["--headless", "--ticks", "1", "--ants", "1", "--seed", "18446744073709551615", "--arena", "1073741824x1", "--tick-hz", "1000", "--checkpoint-every", "1048576", "--spawn-health", "1073741824", "--dvr-depth", "0", "--ant-px", "16", "--dir", s(&base.join("bounds"))]);
    assert_eq!(code, 0, "{err}");
}

// @spec NC-ZOO-ANTS-CLI-002
#[test]
fn a_fresh_start_writes_the_manifest() {
    let d = ran("cli-manifest");
    let m = std::fs::read_to_string(d.join("manifest")).unwrap();
    assert_eq!(m, "ants=100\nseed=1\nslot_count=1024\ntick_hz=20\ncheckpoint_every=2\narena=1600000x900000\nspawn_health=100\nrules=basic\n");
    // A failing run-directory check writes no manifest.
    let d = scratch("cli-manifest-fail").join("run");
    let (code, _, _) = nc_ants(&["--headless", "--ticks", "4", "--checkpoint-every", "2", "--swap-at", "3", "--ants", "10", "--dir", s(&d)]);
    assert_eq!(code, 64);
    assert!(!d.exists());
}

// @spec NC-ZOO-ANTS-CLI-003
#[test]
fn run_files_without_a_manifest_or_conflicting_flags_exit_64() {
    let d = scratch("cli-nomanifest");
    std::fs::write(d.join("ingress.bin"), [1u8; 128]).unwrap();
    let snap = snapshot(&d);
    let (code, _, _) = nc_ants(&["--headless", "--ticks", "2", "--ants", "10", "--dir", s(&d)]);
    assert_eq!(code, 64);
    assert_eq!(snapshot(&d), snap);
    let d = ran("cli-conflict");
    let snap = snapshot(&d);
    for flag in [["--ants", "101"], ["--seed", "2"], ["--checkpoint-every", "3"], ["--tick-hz", "21"], ["--arena", "1600000x900001"], ["--spawn-health", "99"], ["--rules", "berserker"]] {
        let (code, _, err) = nc_ants(&["--headless", "--ticks", "6", flag[0], flag[1], "--dir", s(&d)]);
        assert_eq!(code, 64, "{flag:?}: {err}");
        assert_eq!(snapshot(&d), snap, "{flag:?}");
    }
    // Matching flags resume.
    let (code, out, err) = nc_ants(&["--headless", "--ticks", "6", "--ants", "100", "--arena", "1600000x900000", "--rules", "basic", "--dir", s(&d)]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("\"ticks\":6"), "{out}");
}

// @spec NC-ZOO-ANTS-CLI-004
#[test]
fn fresh_deletes_exactly_the_six_run_files() {
    let d = ran("cli-fresh");
    std::fs::write(d.join("keep.txt"), b"mine").unwrap();
    let (code, out, err) = nc_ants(&["--headless", "--ticks", "2", "--ants", "50", "--fresh", "--dir", s(&d)]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("\"ants\":50") && out.contains("\"ticks\":2"), "{out}");
    assert_eq!(std::fs::read(d.join("keep.txt")).unwrap(), b"mine");
    assert!(std::fs::read_to_string(d.join("manifest")).unwrap().starts_with("ants=50\n"));
    // --fresh with a run-directory problem: the files are deleted (step 3), then the check fails
    // only if one remains; with every run file gone the start is fresh.
    let d = scratch("cli-fresh-orphan");
    std::fs::write(d.join("ingress.bin"), [1u8; 128]).unwrap();
    std::fs::write(d.join("ants.a"), [1u8; 9]).unwrap();
    let (code, _, err) = nc_ants(&["--headless", "--ticks", "1", "--ants", "5", "--fresh", "--dir", s(&d)]);
    assert_eq!(code, 0, "{err}");
}

// @spec NC-ZOO-ANTS-CLI-005
#[test]
fn headless_prints_one_json_line_with_absolute_ticks() {
    let d = scratch("cli-json").join("run");
    let (code, out, err) = nc_ants(&["--headless", "--ticks", "5", "--ants", "300", "--checkpoint-every", "2", "--dir", s(&d)]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out.lines().count(), 1, "{out}");
    let l = out.trim_end();
    assert!(l.starts_with("{\"ants\":300,\"slot_count\":1024,\"rules\":\"basic\",\"ticks\":5,\"last_epoch\":2,\"state_root\":\""), "{l}");
    let root = l.split("\"state_root\":\"").nth(1).unwrap().split('"').next().unwrap();
    assert_eq!(root.len(), 64);
    assert!(root.bytes().all(|b| b.is_ascii_hexdigit()));
    assert!(l.contains(",\"tick_ns\":{\"p50\":") && l.contains(",\"p99\":") && l.contains(",\"max\":") && l.contains("},\"wall_ns\":") && l.ends_with('}'), "{l}");
    assert!(!l.contains("swap_resume_ns"));
    let (code, out, _) = nc_ants(&["--headless", "--ticks", "7", "--dir", s(&d)]);
    assert_eq!(code, 0);
    assert!(out.contains("\"ticks\":7,\"last_epoch\":3"), "{out}");
    assert!(!d.join("window").exists());
}

// @spec NC-ZOO-ANTS-CLI-010
#[test]
fn swap_at_checks_exit_64() {
    let d = ran("cli-swap"); // epoch 2 committed at tick 4
    let snap = snapshot(&d);
    for args in [["--swap-at", "2", "--ticks", "10"], ["--swap-at", "1", "--ticks", "10"], ["--swap-at", "6", "--ticks", "11"]] {
        let mut a = vec!["--headless"];
        a.extend(args);
        a.extend(["--dir", s(&d)]);
        let (code, _, err) = nc_ants(&a);
        assert_eq!(code, 64, "{a:?}: {err}");
        assert_eq!(snapshot(&d), snap);
    }
    let (code, out, err) = nc_ants(&["--headless", "--swap-at", "3", "--ticks", "8", "--dir", s(&d)]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("\"rules\":\"berserker\"") && out.contains("\"swap_resume_ns\":"), "{out}");
    let snap = snapshot(&d);
    let (code, _, _) = nc_ants(&["--headless", "--swap-at", "9", "--ticks", "20", "--dir", s(&d)]);
    assert_eq!(code, 64, "manifest says berserker");
    assert_eq!(snapshot(&d), snap);
}

// @spec NC-ZOO-ANTS-CLI-011
#[test]
fn ticks_below_the_last_logged_tick_exit_64() {
    let d = ran("cli-ticks");
    let snap = snapshot(&d);
    let (code, _, _) = nc_ants(&["--headless", "--ticks", "3", "--dir", s(&d)]);
    assert_eq!(code, 64);
    assert_eq!(snapshot(&d), snap);
    let (code, out, err) = nc_ants(&["--headless", "--ticks", "4", "--dir", s(&d)]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("\"ticks\":4"), "{out}");
}

// @spec NC-ZOO-ANTS-VIEW-007
#[test]
fn a_window_adapter_lacking_capabilities_exits_69_before_any_file() {
    // The largest run needs a 1 GiB binding; adapters below that are refused at step 2.
    let Err(why) = nc_ants::render::probe_adapter(16_777_216) else {
        eprintln!("VIEW-007 exit-69 check unavailable: this adapter can bind 1 GiB");
        return;
    };
    let d = scratch("cli-69").join("run");
    let (code, _, err) = nc_ants(&["--ants", "16777215", "--dir", s(&d)]);
    assert_eq!(code, 69, "{err}");
    assert!(err.contains(why.split(' ').nth(2).unwrap_or("adapter")), "{err} / {why}");
    assert!(!d.exists(), "no file before the adapter check");
    // Usage errors come first.
    let (code, _, _) = nc_ants(&["--ants", "16777216", "--dir", s(&d)]);
    assert_eq!(code, 64);
}
