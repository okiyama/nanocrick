//! Flags, the start-up order, the manifest, the headless JSON line and `nc-petri png`
//! (petri-design §5.4, §6.5, §7). Windowed start-up is driven through `cli::startup` with
//! injected `Monitor` values and adapter checks, so no test touches a display.
mod common;
use common::*;
use nc_petri::cli::{main_with_window, startup, Flags, Monitor};
use nc_petri::consts::Params;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn nc_petri(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_nc-petri")).args(args).output().unwrap();
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// In-process headless run (no window entry point).
fn run(args: &[&str]) -> (i32, String, String) {
    let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = main_with_window(&a, &mut out, &mut err, None);
    (code, String::from_utf8_lossy(&out).into_owned(), String::from_utf8_lossy(&err).into_owned())
}

/// Every file under `dir`, recursively, with its bytes (`None` when `dir` does not exist).
fn snapshot(dir: &Path) -> Option<BTreeMap<String, Vec<u8>>> {
    fn walk(base: &Path, d: &Path, m: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(d).unwrap() {
            let e = e.unwrap();
            let p = e.path();
            if p.is_dir() {
                m.insert(format!("{}/", p.strip_prefix(base).unwrap().display()), vec![]);
                walk(base, &p, m);
            } else {
                m.insert(p.strip_prefix(base).unwrap().display().to_string(), std::fs::read(&p).unwrap());
            }
        }
    }
    if !dir.exists() {
        return None;
    }
    let mut m = BTreeMap::new();
    walk(dir, dir, &mut m);
    Some(m)
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

const SMALL: &[&str] = &["--size", "64x36", "--checkpoint-every", "8"];

/// A run directory after one headless run to tick `t`.
fn ran(name: &str, t: u64) -> PathBuf {
    let d = scratch(name).join("run");
    let ts = t.to_string();
    let mut a = vec!["--headless", "--ticks", &ts, "--dir", s(&d)];
    a.extend_from_slice(SMALL);
    let (code, _, err) = run(&a);
    assert_eq!(code, 0, "{err}");
    d
}

fn flags(args: &[&str]) -> Flags {
    nc_petri::cli::parse_flags(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap()
}

// @spec NC-ZOO-PETRI-CLI-001
#[test]
fn usage_errors_exit_64_before_touching_any_file() {
    let base = scratch("cli-usage");
    let fresh = base.join("never");
    let existing = ran("cli-usage-existing", 4);
    let snap = snapshot(&existing);
    let bad: &[&[&str]] = &[
        &["--bogus"],
        &["--size", "7x36"],
        &["--size", "64x16385"],
        &["--size", "64"],
        &["--size", "x"],
        &["--max-fps", "19"],
        &["--max-fps", "1001"],
        &["--fps", "0"],
        &["--fps", "1001"],
        &["--seed", "-1"],
        &["--seed", "18446744073709551616"],
        &["--checkpoint-every", "0"],
        &["--checkpoint-every", "4294967296"],
        &["--spawn-energy", "0"],
        &["--photosynthesis", "65536"],
        &["--energy-cap", "0"],
        &["--longevity", "0"],
        &["--weather", "1048577"],
        &["--timelapse-every", "4294967296"],
        &["--frame-queue", "0"],
        &["--frame-queue", "65537"],
        &["--headless"],
        &["--ticks", "5"],
        &["--png", "x.png"],
        &["--headless", "--ticks", "0"],
        &["--seed"],
    ];
    for b in bad {
        for d in [&fresh, &existing] {
            let mut a: Vec<&str> = b.to_vec();
            a.extend(["--dir", s(d)]);
            if !a.contains(&"--headless") && !a.contains(&"--ticks") && !a.contains(&"--png") {
                a.extend(["--headless", "--ticks", "100"]);
            }
            let (code, out, _) = run(&a);
            assert_eq!(code, 64, "{a:?}");
            assert!(out.is_empty());
        }
        assert!(!fresh.exists(), "{b:?} created the run directory");
        assert_eq!(snapshot(&existing), snap, "{b:?} changed a file");
    }
    let outp = base.join("o.png");
    for b in [vec!["png"], vec!["png", "--dir", s(&existing)], vec!["png", "a.png", "b.png"], vec!["png", "--bogus", "x", "y.png"], vec!["png", "--dir", s(&existing), s(&outp), "z.png"]] {
        let (code, _, _) = nc_petri(&b);
        assert_eq!(code, 64, "{b:?}");
    }
    assert!(!outp.exists());
}

// @spec NC-ZOO-PETRI-CLI-002, NC-ZOO-PETRI-CLI-003, NC-ZOO-PETRI-CLI-026
#[test]
fn defaults_come_from_the_headless_rules_or_the_monitor() {
    let p = flags(&["--headless", "--ticks", "1"]).params(None, false);
    assert_eq!((p.w, p.h, p.tick_hz, p.checkpoint_every, p.weather), (2560, 1440, 144, 144 * 300, 256));
    assert_eq!(flags(&["--headless", "--ticks", "1", "--max-fps", "100"]).params(None, false).tick_hz, 100);
    let f = flags(&[]);
    for (mhz, want) in [(Some(59_940), 60), (None, 60), (Some(240_000), 144), (Some(10_000), 20), (Some(119_500), 120)] {
        let m = Monitor { w: 1920, h: 1080, refresh_mhz: mhz };
        let p = f.params(Some(&m), true);
        assert_eq!((p.w, p.h, p.tick_hz, p.checkpoint_every), (1920, 1080, want, u64::from(want) * 300), "{mhz:?}");
        assert_eq!(p.weather, 256 * 1920 * 1080 / 3_686_400);
    }
    assert_eq!(flags(&["--max-fps", "200"]).params(Some(&Monitor { w: 64, h: 64, refresh_mhz: Some(240_000) }), true).tick_hz, 200);
    assert_eq!(flags(&["--weather", "0"]).params(None, false).weather, 0);
}

// @spec NC-ZOO-PETRI-CLI-004, NC-ZOO-PETRI-CLI-024
#[test]
fn a_fresh_start_creates_the_directory_and_writes_the_manifest() {
    let d = scratch("cli-manifest").join("a").join("b");
    let (code, _, err) = run(&["--headless", "--ticks", "3", "--size", "64x36", "--seed", "9", "--fps", "30", "--dir", s(&d)]);
    assert_eq!(code, 0, "{err}");
    let text = std::fs::read_to_string(d.join("manifest")).unwrap();
    assert_eq!(text, "size=64x36\nseed=9\nslot_count=3072\ntick_hz=30\ncheckpoint_every=9000\nspawn_energy=1600\nphotosynthesis=1\nenergy_cap=65535\nlongevity=65536\nweather=8\n");
    assert!(!d.join("frames").exists(), "frames/ only before the first PNG");
}

// @spec NC-ZOO-PETRI-CLI-005
#[test]
fn run_files_without_a_manifest_or_a_conflicting_flag_exit_64() {
    let d = ran("cli-conflict", 4);
    let snap = snapshot(&d);
    for a in [vec!["--seed", "8"], vec!["--size", "64x37"], vec!["--fps", "21"], vec!["--weather", "9"], vec!["--checkpoint-every", "9"], vec!["--longevity", "5"]] {
        let mut args = vec!["--headless", "--ticks", "100", "--dir", s(&d)];
        args.extend(a.iter());
        let (code, _, _) = run(&args);
        assert_eq!(code, 64, "{a:?}");
        assert_eq!(snapshot(&d), snap);
    }
    // A flag equal to the manifest's value is no conflict.
    let (code, _, err) = run(&["--headless", "--ticks", "6", "--dir", s(&d), "--size", "64x36", "--fps", "144", "--weather", "8"]);
    assert_eq!(code, 0, "{err}");
    let d2 = ran("cli-nomanifest", 4);
    std::fs::remove_file(d2.join("manifest")).unwrap();
    let snap2 = snapshot(&d2);
    let (code, _, _) = run(&["--headless", "--ticks", "100", "--dir", s(&d2)]);
    assert_eq!(code, 64);
    assert_eq!(snapshot(&d2), snap2);
}

// @spec NC-ZOO-PETRI-CLI-006, NC-ZOO-PETRI-CLI-025
#[test]
fn a_resume_takes_the_manifest_and_never_reads_the_monitor() {
    let d = ran("cli-resume", 4);
    let f = flags(&["--dir", s(&d)]);
    let mut checked = None;
    let z = startup(&f, None, &mut |sc| {
        checked = Some(sc);
        Ok(())
    })
    .unwrap();
    assert_eq!((z.params.w, z.params.h, z.params.checkpoint_every), (64, 36, 8), "the manifest, not the (absent) monitor");
    assert_eq!(checked, Some(3072), "the adapter check runs with the manifest's slot_count");
    let m = Monitor { w: 7, h: 7, refresh_mhz: None }; // out of range, but never read on a resume
    assert!(startup(&f, Some(m), &mut |_| Ok(())).is_ok());
}

// @spec NC-ZOO-PETRI-CLI-007
#[test]
fn fresh_deletes_exactly_the_run_files_and_frames() {
    let d = ran("cli-fresh", 8);
    std::fs::create_dir_all(d.join("frames")).unwrap();
    std::fs::write(d.join("frames").join("x.png"), b"x").unwrap();
    std::fs::write(d.join("notes.txt"), b"keep").unwrap();
    std::fs::create_dir_all(d.join("other")).unwrap();
    let (code, _, err) = run(&["--headless", "--ticks", "2", "--fresh", "--dir", s(&d), "--size", "64x36", "--seed", "3"]);
    assert_eq!(code, 0, "{err}");
    assert!(!d.join("frames").exists());
    assert_eq!(std::fs::read(d.join("notes.txt")).unwrap(), b"keep");
    assert!(d.join("other").is_dir());
    assert!(std::fs::read_to_string(d.join("manifest")).unwrap().contains("seed=3\n"));
    assert_eq!(log(&d).iter().filter(|r| r.status_flag == nanocrick::abi::status::TICK).count(), 2, "a new log");
}

// @spec NC-ZOO-PETRI-CLI-008
#[test]
fn ticks_not_above_the_last_logged_tick_exit_64() {
    let d = ran("cli-ticks", 10);
    let snap = snapshot(&d);
    for t in ["10", "3"] {
        let (code, _, _) = run(&["--headless", "--ticks", t, "--dir", s(&d)]);
        assert_eq!(code, 64);
        assert_eq!(snapshot(&d), snap);
    }
}

// @spec NC-ZOO-PETRI-CLI-009, NC-ZOO-PETRI-CLI-021, NC-ZOO-PETRI-CLI-025
#[test]
fn a_windowed_fresh_start_needs_a_monitor_in_range_or_size_and_a_small_enough_grid() {
    let d = scratch("cli-win").join("run");
    let f = flags(&["--dir", s(&d)]);
    let mut called = false;
    let e = startup(&f, None, &mut |_| {
        called = true;
        Ok(())
    })
    .unwrap_err();
    assert!(e.0 == 64 && e.1.contains("--size"), "{e:?}");
    for m in [Monitor { w: 7, h: 1080, refresh_mhz: None }, Monitor { w: 1920, h: 16_385, refresh_mhz: None }] {
        let e = startup(&f, Some(m), &mut |_| {
            called = true;
            Ok(())
        })
        .unwrap_err();
        assert!(e.0 == 64 && e.1.contains("--size"), "{e:?}");
    }
    let big = flags(&["--dir", s(&d), "--size", "8192x8192"]); // 2^26 slots
    let e = startup(&big, None, &mut |_| {
        called = true;
        Ok(())
    })
    .unwrap_err();
    assert_eq!(e.0, 64);
    assert!(!called, "the adapter check comes after these checks");
    // The adapter check's verdict exits 69, before any file is created.
    let ok = flags(&["--dir", s(&d), "--size", "64x36"]);
    let e = startup(&ok, None, &mut |sc| Err(format!("no compute shaders for {sc} slots"))).unwrap_err();
    assert_eq!(e.0, 69);
    assert!(!d.exists());
    // A monitor in range and no --size: the monitor's size.
    let z = startup(&f, Some(Monitor { w: 80, h: 40, refresh_mhz: Some(75_000) }), &mut |_| Ok(())).unwrap();
    assert_eq!((z.params.w, z.params.h, z.params.tick_hz), (80, 40, 75));
}

// @spec NC-ZOO-PETRI-CLI-017
#[test]
fn spawn_energy_above_energy_cap_exits_64_at_the_run_directory_checks() {
    let d = scratch("cli-cap").join("run");
    for a in [vec!["--spawn-energy", "70000"], vec!["--energy-cap", "100", "--spawn-energy", "200"]] {
        let mut args = vec!["--headless", "--ticks", "3", "--dir", s(&d)];
        args.extend(a.iter());
        let (code, _, _) = run(&args);
        assert_eq!(code, 64, "{a:?}");
        assert!(!d.exists());
    }
}

// @spec NC-ZOO-PETRI-CLI-018
#[test]
fn a_malformed_manifest_exits_65_for_both_commands() {
    let good = Params { w: 64, h: 36, ..Params::with(64, 36, 20) }.manifest_text();
    let bad = [
        good.replace("seed=1\n", ""),
        good.replace("slot_count=3072", "slot_count=2304"),
        good.replace("size=64x36", "size=4x36"),
        good.replace("seed=1", "seed=x"),
        good.replace("weather=8", "weather=2000000"),
        good.replace("tick_hz=20\n", "") + "tick_hz=20\n",
        good.clone() + "seed=1\n",
    ];
    for (k, text) in bad.iter().enumerate() {
        let d = scratch("cli-badmf").join("run");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("manifest"), text).unwrap();
        let snap = snapshot(&d);
        let (code, _, _) = run(&["--headless", "--ticks", "3", "--dir", s(&d)]);
        assert_eq!(code, 65, "case {k}");
        assert_eq!(snapshot(&d), snap);
        let o = d.join("o.png");
        assert_eq!(nc_petri(&["png", "--dir", s(&d), s(&o)]).0, 65, "case {k}");
        assert!(!o.exists());
    }
}

// @spec NC-ZOO-PETRI-CLI-010, NC-ZOO-PETRI-CLI-020
#[test]
fn the_headless_json_line_has_every_key_and_the_committed_epoch() {
    let d = scratch("cli-json").join("run");
    let mut a = vec!["--headless", "--ticks", "20", "--dir", s(&d)];
    a.extend_from_slice(SMALL);
    let (code, out, err) = nc_petri(&a);
    assert_eq!(code, 0, "{err}");
    let line = out.trim();
    assert_eq!(out.lines().count(), 1);
    for k in ["\"w\":64", "\"h\":36", "\"slot_count\":3072", "\"ticks\":20", "\"last_epoch\":2", "\"state_root\":\"", "\"live\":", "\"remains\":", "\"spawns\":20", "\"tick_ns\":{\"p50\":", "\"p99\":", "\"max\":", "\"wall_ns\":"] {
        assert!(line.contains(k), "{k} in {line}");
    }
    // The state_root of the final-tick copy equals the committed root when T ends an epoch.
    let mut b = vec!["--headless", "--ticks", "24", "--dir", s(&d)];
    b.extend_from_slice(SMALL);
    let (_, out, _) = nc_petri(&b);
    let root = out.split("\"state_root\":\"").nth(1).unwrap()[..64].to_string();
    let h = nanocrick::savepoint::verify(&d.join("petri.a")).into_iter().chain(nanocrick::savepoint::verify(&d.join("petri.b"))).max_by_key(|h| h.epoch_id).unwrap();
    assert_eq!(h.epoch_id, 3);
    let hex: String = h.state_root.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(root, hex);
    assert!(out.contains("\"last_epoch\":3"));
    // A run that commits nothing reports last_epoch 0 (it restores epoch 3).
    let (_, out, _) = nc_petri(&["--headless", "--ticks", "26", "--dir", s(&d)]);
    assert!(out.contains("\"last_epoch\":0"), "{out}");
}

// @spec NC-ZOO-PETRI-CLI-019, NC-ZOO-PETRI-SIM-058
#[test]
fn a_failed_run_prints_no_json_and_exits_with_the_runtime_code() {
    let d = ran("cli-fail", 16);
    // Cut the log below the savepoint's cursor: restore fails with NC-E-INPUT-MISMATCH (65).
    let recs = log(&d);
    std::fs::write(d.join("ingress.bin"), bytemuck::cast_slice::<nanocrick::WireRecord, u8>(&recs[..5])).unwrap();
    let before = std::fs::read(d.join("ingress.bin")).unwrap();
    let png = d.join("x.png");
    let (code, out, err) = run(&["--headless", "--ticks", "30", "--png", s(&png), "--dir", s(&d)]);
    assert_eq!(code, 65, "{err}");
    assert!(err.contains("NC-E-INPUT-MISMATCH"), "{err}");
    assert!(out.is_empty(), "no JSON line");
    assert!(!png.exists(), "nothing written");
    assert_eq!(std::fs::read(d.join("ingress.bin")).unwrap(), before, "the source appended nothing");
}

// @spec NC-ZOO-PETRI-CLI-022
#[test]
fn cursor_to_cell_maps_like_the_shader_and_rejects_outside_points() {
    use nc_petri::controls::cursor_to_cell;
    assert_eq!(cursor_to_cell(0.0, 0.0, 128, 72, 64, 36), Some((0, 35)));
    assert_eq!(cursor_to_cell(127.9, 71.9, 128, 72, 64, 36), Some((63, 0)));
    assert_eq!(cursor_to_cell(64.5, 36.2, 128, 72, 64, 36), Some((32, 17)));
    assert_eq!(cursor_to_cell(128.0, 5.0, 128, 72, 64, 36), None);
    assert_eq!(cursor_to_cell(5.0, 72.0, 128, 72, 64, 36), None);
    assert_eq!(cursor_to_cell(-0.5, 5.0, 128, 72, 64, 36), None);
    assert_eq!(cursor_to_cell(5.0, -0.01, 128, 72, 64, 36), None);
}

// ---------------------------------------------------------------- nc-petri png

// @spec NC-ZOO-PETRI-VIEW-016, NC-ZOO-PETRI-VIEW-018, NC-ZOO-PETRI-VIEW-015
#[test]
fn png_of_a_run_directory_equals_the_headless_png_at_the_epoch_tick() {
    let d = scratch("png-eq").join("run");
    let want = d.parent().unwrap().join("headless.png");
    let mut a = vec!["--headless", "--ticks", "24", "--png", s(&want), "--dir", s(&d)];
    a.extend_from_slice(SMALL);
    let (code, _, err) = nc_petri(&a);
    assert_eq!(code, 0, "{err}");
    let got = d.parent().unwrap().join("png.png");
    let (code, _, err) = nc_petri(&["png", "--dir", s(&d), s(&got)]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(std::fs::read(&got).unwrap(), std::fs::read(&want).unwrap());
    let dec = png::Decoder::new(std::io::Cursor::new(std::fs::read(&got).unwrap())).read_info().unwrap();
    assert_eq!((dec.info().width, dec.info().height), (64, 36));
    // --dir defaults to petri-run in the working directory.
    let cwd = d.parent().unwrap();
    std::fs::rename(&d, cwd.join("petri-run")).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_nc-petri")).current_dir(cwd).args(["png", "def.png"]).output().unwrap();
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(std::fs::read(cwd.join("def.png")).unwrap(), std::fs::read(&want).unwrap());
}

// @spec NC-ZOO-PETRI-VIEW-017, NC-ZOO-PETRI-VIEW-026, NC-ZOO-PETRI-VIEW-027
#[test]
fn png_exits_65_66_and_74_without_writing_on_errors() {
    let d = ran("png-err", 16);
    let o = d.join("o.png");
    // 66: no valid savepoint.
    let empty = scratch("png-none").join("run");
    std::fs::create_dir_all(&empty).unwrap();
    std::fs::copy(d.join("manifest"), empty.join("manifest")).unwrap();
    assert_eq!(nc_petri(&["png", "--dir", s(&empty), s(&o)]).0, 66);
    // 65: missing manifest; wrong slot_count in the header's run.
    let nomf = scratch("png-nomf").join("run");
    std::fs::create_dir_all(&nomf).unwrap();
    for f in ["petri.a", "petri.b"] {
        std::fs::copy(d.join(f), nomf.join(f)).unwrap();
    }
    assert_eq!(nc_petri(&["png", "--dir", s(&nomf), s(&o)]).0, 65);
    let other = Params::with(32, 32, 20).manifest_text(); // slot_count 1024 != 3072
    std::fs::write(nomf.join("manifest"), other).unwrap();
    assert_eq!(nc_petri(&["png", "--dir", s(&nomf), s(&o)]).0, 65);
    assert!(!o.exists());
    // 74: the output cannot be written.
    let blocker = d.join("blocker");
    std::fs::write(&blocker, b"file").unwrap();
    assert_eq!(nc_petri(&["png", "--dir", s(&d), s(&blocker.join("o.png"))]).0, 74);
}

// @spec NC-ZOO-PETRI-VIEW-017
#[test]
fn png_rejects_a_valid_savepoint_of_another_profile() {
    let d = ran("png-profile", 16);
    let o = d.join("o.png");
    let t = nanocrick::StateTable::new(3072);
    let h = nanocrick::savepoint::CommitHeader { epoch_id: 99, ingress_record_offset: 0, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: 0, slab_write_offset: 0 };
    std::fs::write(d.join("petri.b"), nanocrick::savepoint::image(&t, 0x8012, &h)).unwrap();
    assert!(nanocrick::savepoint::verify(&d.join("petri.b")).is_ok());
    assert_eq!(nc_petri(&["png", "--dir", s(&d), s(&o)]).0, 65, "the greater epoch has profile 0x8012");
    assert!(!o.exists());
}

// ---------------------------------------------------------------- timelapse and P

// @spec NC-ZOO-PETRI-VIEW-025, NC-ZOO-PETRI-VIEW-012, NC-ZOO-PETRI-VIEW-028
#[test]
fn the_headless_timelapse_writes_twenty_digit_names_identically_across_runs() {
    let mut files = vec![];
    for k in 0..2 {
        let d = scratch(&format!("lapse{k}")).join("run");
        let mut a = vec!["--headless", "--ticks", "20", "--timelapse-every", "5", "--dir", s(&d)];
        a.extend_from_slice(SMALL);
        let (code, _, err) = run(&a);
        assert_eq!(code, 0, "{err}");
        let names: Vec<String> = std::fs::read_dir(d.join("frames")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        assert_eq!(names, ["00000000000000000005.png", "00000000000000000010.png", "00000000000000000015.png", "00000000000000000020.png"]);
        files.push(names.iter().map(|n| std::fs::read(d.join("frames").join(n)).unwrap()).collect::<Vec<_>>());
    }
    assert_eq!(files[0], files[1], "byte-identical across runs");
}

// @spec NC-ZOO-PETRI-CLI-027
#[test]
fn spawn_energy_defaults_to_sixteen_times_the_half_perimeter_capped() {
    assert_eq!(flags(&["--size", "64x36"]).params(None, false).spawn_energy, 16 * 100);
    assert_eq!(flags(&[]).params(None, false).spawn_energy, 16 * (2560 + 1440));
    assert_eq!(flags(&["--size", "64x36", "--energy-cap", "1000"]).params(None, false).spawn_energy, 1000);
    assert_eq!(flags(&["--size", "64x36", "--spawn-energy", "7"]).params(None, false).spawn_energy, 7);
    let d = scratch("cli-spawn").join("run");
    let (code, _, err) = run(&["--headless", "--ticks", "2", "--size", "64x36", "--energy-cap", "1000", "--dir", s(&d)]);
    assert_eq!(code, 0, "{err}");
    assert!(std::fs::read_to_string(d.join("manifest")).unwrap().contains("spawn_energy=1000\n"), "the effective value");
}
