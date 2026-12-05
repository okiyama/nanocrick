//! Layout conformance driver (conformance-design §2.1).
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const EXE: &str = env!("CARGO_BIN_EXE_nc-layout");

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nc-layout-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn drive(out: &Path, extra: &[&str]) -> Output {
    Command::new(EXE).arg("--out").arg(out).args(extra).output().unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn fields_lines() -> usize {
    std::fs::read_to_string(crate_dir().join("fields.txt")).unwrap().lines().filter(|l| !l.trim().is_empty()).count()
}

/// The status line the driver printed for `dumper`.
fn status<'a>(text: &'a str, dumper: &str) -> &'a str {
    text.lines().find(|l| l.split_whitespace().next() == Some(dumper)).unwrap_or_else(|| panic!("no line for {dumper} in:\n{text}"))
}

// @spec NC-DST-CONF-001, NC-CORE-ABI-009
#[test]
fn c11_and_rust_listings_are_identical_for_every_fields_txt_line() {
    let out = scratch("ok");
    let o = drive(&out, &[]);
    let text = stdout(&o);
    assert!(status(&text, "c11").contains("reference"), "{text}");
    assert!(status(&text, "rust").contains("identical"), "{text}");
    let c = std::fs::read_to_string(out.join("c11.txt")).unwrap();
    let r = std::fs::read_to_string(out.join("rust.txt")).unwrap();
    assert_eq!(c.lines().count(), fields_lines());
    assert_eq!(c, r, "byte-identical listings");
    // Every line is `<record> <field> <offset> <size>`.
    for l in c.lines() {
        let cols: Vec<&str> = l.split(' ').collect();
        assert_eq!(cols.len(), 4, "{l}");
        cols[2].parse::<usize>().unwrap();
        cols[3].parse::<usize>().unwrap();
    }
    assert!(matches!(o.status.code(), Some(0) | Some(2)), "{text}");
}

// @spec NC-DST-CONF-001
#[test]
fn a_corrupted_offset_in_one_listing_fails_the_driver() {
    let out = scratch("corrupt");
    assert!(matches!(drive(&out, &[]).status.code(), Some(0) | Some(2)));
    let good = std::fs::read_to_string(out.join("c11.txt")).unwrap();
    let mut lines: Vec<String> = good.lines().map(str::to_owned).collect();
    let i = lines.iter().position(|l| l.starts_with("NC-STATE-SLOT SSA-TX-COUNT ")).unwrap();
    lines[i] = "NC-STATE-SLOT SSA-TX-COUNT 9 8".to_string();
    let bad = out.join("corrupt-input.txt");
    std::fs::write(&bad, lines.join("\n") + "\n").unwrap();
    let o = drive(&scratch("corrupt-run"), &["--listing", &format!("corrupt={}", bad.display())]);
    let text = stdout(&o);
    assert_eq!(o.status.code(), Some(1), "{text}");
    let line = status(&text, "corrupt");
    assert!(line.contains("DIFFERS") && line.contains("SSA-TX-COUNT"), "{line}");
}

// @spec NC-DST-CONF-001
#[test]
fn a_listing_missing_a_line_fails_the_driver() {
    let out = scratch("short");
    assert!(matches!(drive(&out, &[]).status.code(), Some(0) | Some(2)));
    let good = std::fs::read_to_string(out.join("c11.txt")).unwrap();
    let short: String = good.lines().skip(1).map(|l| format!("{l}\n")).collect();
    let bad = out.join("short-input.txt");
    std::fs::write(&bad, short).unwrap();
    let o = drive(&scratch("short-run"), &["--listing", &format!("short={}", bad.display())]);
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    assert!(status(&stdout(&o), "short").contains("DIFFERS"));
}

/// Runs a dumper stub with `PATH` holding only `bin` (plus nothing else).
fn stub(script: &str, args: &[&str], bin: &Path) -> Output {
    Command::new("/bin/sh")
        .arg(crate_dir().join("dumpers").join(script))
        .args(args)
        .arg(crate_dir().join("fields.txt"))
        .env("PATH", bin)
        .output()
        .unwrap()
}

// @spec NC-DST-CONF-038
#[test]
fn the_cobol_dumpers_without_a_runnable_cobc_exit_69_naming_the_tool() {
    let empty = scratch("empty-path");
    let broken = scratch("broken-path");
    let p = broken.join("cobc");
    std::fs::write(&p, "#!/bin/sh\nexit 127\n").unwrap();
    std::fs::set_permissions(&p, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    // No `cobc` on PATH, and a `cobc` on PATH whose version command fails: both count as missing.
    for bin in [&empty, &broken] {
        for mode in ["fixed", "free"] {
            let o = stub("cobol.sh", &[mode], bin);
            assert_eq!(o.status.code(), Some(69), "cobol.sh {mode} with PATH={}", bin.display());
            assert_eq!(String::from_utf8_lossy(&o.stderr).trim(), "toolchain missing: cobc");
        }
    }
}

/// `nc-layout --out OUT` with `cobc` hidden: a directory holding a `cobc` whose version command
/// fails is put first on `PATH`, so `cobc` counts as missing while `cc` and the rest of `PATH`
/// stay reachable (a system `cobc` shares `/usr/bin` with `cc`).
fn drive_without_cobc(out: &Path) -> Output {
    let shadow = scratch("shadow-cobc");
    let p = shadow.join("cobc");
    std::fs::write(&p, "#!/bin/sh\nexit 127\n").unwrap();
    std::fs::set_permissions(&p, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let path = std::env::var_os("PATH").unwrap_or_default();
    let dirs = std::iter::once(shadow).chain(std::env::split_paths(&path));
    Command::new(EXE).arg("--out").arg(out).env("PATH", std::env::join_paths(dirs).unwrap()).output().unwrap()
}

// @spec NC-DST-CONF-038
#[test]
fn without_cobc_both_cobol_dumpers_are_missing_and_the_verdict_is_incomplete() {
    let out = scratch("no-cobc");
    let o = drive_without_cobc(&out);
    let text = stdout(&o);
    for d in ["cobol-fixed", "cobol-free"] {
        assert_eq!(status(&text, d), format!("{d} toolchain missing: cobc"), "{text}");
    }
    assert!(status(&text, "c11").contains("reference"), "{text}");
    assert_eq!(status(&text, "rust"), "rust identical", "{text}");
    assert_eq!(o.status.code(), Some(2), "{text}");
    let summary = text.lines().last().unwrap();
    assert!(summary.starts_with("INCOMPLETE: 2 of 4 listings identical, 0 differ, 0 failed, 2 unavailable"), "{summary}");
}

// @spec NC-DST-CONF-001, NC-DST-CONF-038
#[test]
fn every_unavailable_dumper_is_named_and_the_verdict_is_never_a_pass() {
    let o = drive(&scratch("verdict"), &[]);
    let text = stdout(&o);
    let mut unavailable = 0;
    for d in ["cobol-fixed", "cobol-free"] {
        let l = status(&text, d);
        if l.contains("toolchain missing:") || l.contains("binding missing:") {
            unavailable += 1;
        } else {
            assert!(l.contains("identical"), "{l}");
        }
    }
    let want = if unavailable > 0 { 2 } else { 0 };
    assert_eq!(o.status.code(), Some(want), "{text}");
    let summary = text.lines().last().unwrap();
    assert!(summary.starts_with(if want == 0 { "PASS: 4 of 4 listings identical" } else { "INCOMPLETE" }), "{summary}");
    assert!(text.lines().all(|l| !l.starts_with("go ") && !l.starts_with("elixir ")), "{text}");
}

fn cobc_runs() -> bool {
    Command::new("cobc").arg("--version").output().map(|o| o.status.success()).unwrap_or(false)
}

// @spec NC-DST-CONF-001, NC-CORE-ABI-009
#[test]
fn gnucobol_fixed_and_free_listings_equal_the_c11_listing() {
    if !cobc_runs() {
        eprintln!("skipped: cobc does not run");
        return;
    }
    let out = scratch("cobol");
    let text = stdout(&drive(&out, &[]));
    let c = std::fs::read_to_string(out.join("c11.txt")).unwrap();
    for d in ["cobol-fixed", "cobol-free"] {
        assert!(status(&text, d).contains("identical"), "{text}");
        let l = std::fs::read_to_string(out.join(format!("{d}.txt"))).unwrap();
        assert_eq!(l.lines().count(), fields_lines(), "{d}");
        assert_eq!(c, l, "{d} listing equals the C listing byte for byte");
    }
}

/// Runs `cobol.sh MODE` over a fields file made from `fields.txt` by `edit`.
fn cobol_on_edited_fields(name: &str, mode: &str, edit: impl Fn(&str) -> String) -> Output {
    let dir = scratch(name);
    let f = dir.join("fields.txt");
    std::fs::write(&f, edit(&std::fs::read_to_string(crate_dir().join("fields.txt")).unwrap())).unwrap();
    Command::new("/bin/sh").arg(crate_dir().join("dumpers/cobol.sh")).arg(mode).arg(&f).output().unwrap()
}

// @spec NC-DST-CONF-001
#[test]
fn a_field_row_naming_a_non_copybook_name_or_the_wrong_record_fails_the_cobol_dumper() {
    if !cobc_runs() {
        eprintln!("skipped: cobc does not run");
        return;
    }
    let o = cobol_on_edited_fields("cobol-unknown", "fixed", |t| t.replace("WR-SEQUENCE-ID", "WR-NO-SUCH-FIELD"));
    assert_eq!(o.status.code(), Some(1));
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(e.contains("row 1") && e.contains("WR-NO-SUCH-FIELD"), "{e}");
    let o = cobol_on_edited_fields("cobol-record", "free", |t| t.replace("NC-WIRE-RECORD WR-SEQUENCE-ID", "NC-STATE-SLOT WR-SEQUENCE-ID"));
    assert_eq!(o.status.code(), Some(1));
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(e.contains("WR-SEQUENCE-ID belongs to NC-WIRE-RECORD, not NC-STATE-SLOT"), "{e}");
}

// @spec NC-DST-CONF-001, NC-CORE-ABI-009
#[test]
fn the_cobol_dumper_leaves_the_copybooks_unmodified() {
    if !cobc_runs() {
        eprintln!("skipped: cobc does not run");
        return;
    }
    let book = crate_dir().join("../../crates/nanocrick-abi/copybooks");
    let before: Vec<_> = std::fs::read_dir(&book).unwrap().map(|e| std::fs::read(e.unwrap().path()).unwrap()).collect();
    let o = cobol_on_edited_fields("cobol-clean", "free", |t| t.to_string());
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    let after: Vec<_> = std::fs::read_dir(&book).unwrap().map(|e| std::fs::read(e.unwrap().path()).unwrap()).collect();
    assert_eq!(before.len(), after.len());
    assert!(before.iter().all(|b| after.contains(b)), "copybooks changed");
}

// @spec NC-DST-CONF-001
#[test]
fn without_a_c_compiler_the_c11_dumper_is_missing_and_the_verdict_incomplete() {
    let empty = scratch("no-cc-path");
    let out = scratch("no-cc");
    let o = Command::new(EXE).arg("--out").arg(&out).env("PATH", &empty).output().unwrap();
    let text = stdout(&o);
    assert_eq!(status(&text, "c11"), "c11 toolchain missing: cc", "{text}");
    assert_eq!(status(&text, "rust"), "rust not compared (no c11 reference)", "{text}");
    assert_eq!(o.status.code(), Some(2), "{text}");
    let summary = text.lines().last().unwrap();
    assert!(summary.starts_with("INCOMPLETE: 0 of 4 listings identical, 0 differ, 0 failed"), "{summary}");
    assert!(out.join("rust.txt").is_file());
}

// @spec NC-DST-CONF-001, NC-CORE-ABI-009
#[test]
fn the_rust_listing_requires_the_binding_table_in_fields_txt_order() {
    let text = std::fs::read_to_string(crate_dir().join("fields.txt")).unwrap();
    let rows = nc_layout::parse_fields(&text).unwrap();
    assert!(nc_layout::rust_listing(&rows).is_ok());
    let mut swapped = rows.clone();
    swapped.swap(0, 1);
    let e = nc_layout::rust_listing(&swapped).unwrap_err();
    assert!(e.contains("order") && e.contains(&rows[0].field), "{e}");
}
