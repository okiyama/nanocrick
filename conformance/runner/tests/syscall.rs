//! Creation-commit syscall order (conformance-design §6.1, §6.3).
mod common;
use common::*;
use nc_conformance::strace::{check_creation_commits, parse, Event};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A real `strace -f -y -e trace=openat,write,pwrite64,fdatasync,fsync,rename,renameat,renameat2`
/// transcript (strace 7.3) of `nc-rust run` over `G1` with `--partition 1,1,1`, savepoint base
/// `/w/sp`. Taken from the run's lines 16..56 (up to the third in-place page write of the first
/// in-place commit) and 160..174 (the final in-place commit and end of stream); the 103 repeated
/// page `pwrite64` lines between them are removed and the run directory prefix is rewritten to
/// `/w`. Nothing else is edited, so the fsync of the directory is `fsync(6</w>)` and the
/// `<unfinished ...>` / `<... fdatasync resumed>` pairs are strace's own.
const REAL: &str = include_str!("fixtures/strace-nc-rust-g1.txt");

/// `REAL` with its pids rewritten to 3- and 4-digit ones in the layout `strace -f -o FILE` uses for
/// them (`%-5u `: left-aligned, padded with spaces to five columns, then one space): `3596315` →
/// `815`, `3596316` → `9816`, `3596317` → `9817`, `3596318` → `4818`. Derived from
/// `strace-nc-rust-g1.txt` by that rewrite alone (`sed 's/^3596315 /815   /'` and so on).
const SHORT_PIDS: &str = include_str!("fixtures/strace-nc-rust-g1-short-pids.txt");

/// Synthetic lines for syscalls and shapes `nc-rust` does not issue (`renameat2` with directory
/// handles, `[pid N]` prefixes, an interleaved other thread).
const OTHER_SHAPES: &str = r#"[pid  4242] pwrite64(7</w/sp.b.tmp>, "\0"..., 4096, 4096) = 4096
[pid  4242] fdatasync(7</w/sp.b.tmp> <unfinished ...>
[pid  4243] write(3</w/egress.bin>, "\1\2"..., 128) = 128
[pid  4242] <... fdatasync resumed>) = 0
[pid  4242] renameat2(AT_FDCWD</w>, "sp.b.tmp", AT_FDCWD</w>, "sp.b", 0) = 0
[pid  4242] fsync(8</w>) = 0
"#;

fn base() -> std::path::PathBuf {
    "/w/sp".into()
}

fn without_line(text: &str, containing: &str) -> String {
    let n = text.lines().filter(|l| l.contains(containing)).count();
    assert!(n >= 1, "no line contains {containing:?}");
    text.lines().filter(|l| !l.contains(containing)).map(|l| format!("{l}\n")).collect()
}

// @spec NC-DST-CONF-025
#[test]
fn a_real_nc_rust_trace_passes_with_two_creation_commits() {
    assert_eq!(REAL.lines().count(), 56);
    assert_eq!(check_creation_commits(&parse(REAL), &base()), Ok(2));
}

// @spec NC-DST-CONF-025
#[test]
fn the_parser_reads_a_real_traces_renames_directory_fsyncs_and_resumed_calls() {
    let ev = parse(REAL);
    let renames: Vec<_> = ev.iter().filter(|e| matches!(e, Event::Rename(..))).collect();
    assert_eq!(
        renames,
        [&Event::Rename("/w/sp.a.tmp".into(), "/w/sp.a".into()), &Event::Rename("/w/sp.b.tmp".into(), "/w/sp.b".into())]
    );
    assert_eq!(ev.iter().filter(|e| **e == Event::Fsync("/w".into())).count(), 2);
    // The two trailing fdatasyncs are `<unfinished ...>` lines completed by `<... resumed>` lines.
    let syncs: Vec<_> = ev.iter().filter(|e| matches!(e, Event::Fdatasync(_))).collect();
    assert_eq!(syncs[syncs.len() - 2..], [&Event::Fdatasync("/w/egress.bin".into()), &Event::Fdatasync("/w/dlq.bin".into())]);
    // The failed `openat` lines of the real trace (`= -1 ENOENT`) and exit lines produce no events.
    assert_eq!(ev.len(), REAL.lines().filter(|l| ["write(", "pwrite64(", "fdatasync(", "fsync(", "rename("].iter().any(|n| l.contains(n))).count());
}

// @spec NC-DST-CONF-025
#[test]
fn a_trace_with_space_padded_short_pids_parses_like_the_original() {
    assert_eq!(SHORT_PIDS.lines().count(), REAL.lines().count());
    assert!(SHORT_PIDS.lines().all(|l| l.starts_with("815   ") || l.starts_with("9816  ") || l.starts_with("9817  ") || l.starts_with("4818  ")));
    assert_eq!(parse(SHORT_PIDS), parse(REAL));
    assert_eq!(check_creation_commits(&parse(SHORT_PIDS), &base()), Ok(2));
}

// @spec NC-DST-CONF-025
#[test]
fn an_unfinished_call_without_its_resumed_line_is_not_an_event() {
    // The real trace's two trailing fdatasyncs complete only through their `<... resumed>` lines.
    let cut = without_line(REAL, "<... fdatasync resumed>");
    let syncs = |t: &str| parse(t).into_iter().filter(|e| matches!(e, Event::Fdatasync(_))).count();
    assert_eq!(syncs(&cut), syncs(REAL) - 2);
    // An fdatasync of the tmp file that never resumes does not order the rename after it.
    let unresumed = without_line(OTHER_SHAPES, "<... fdatasync resumed>");
    let e = check_creation_commits(&parse(&unresumed), &base()).unwrap_err();
    assert!(e.contains("fdatasync"), "{e}");
    // Nor does one whose resumed line carries no result (`= ?`, the process died in the call).
    let no_result = OTHER_SHAPES.replace("<... fdatasync resumed>) = 0", "<... fdatasync resumed>) = ?");
    assert_ne!(no_result, OTHER_SHAPES);
    assert!(check_creation_commits(&parse(&no_result), &base()).is_err());
}

// @spec NC-DST-CONF-025
#[test]
fn a_rename_before_fdatasync_fails() {
    let sync = "3596318 fdatasync(6</w/sp.a.tmp>) = 0\n";
    let rename = "3596318 rename(\"/w/sp.a.tmp\", \"/w/sp.a\") = 0\n";
    assert!(REAL.contains(&format!("{sync}{rename}")));
    let bad = REAL.replace(&format!("{sync}{rename}"), &format!("{rename}{}", sync.replace("sp.a.tmp", "sp.a")));
    let e = check_creation_commits(&parse(&bad), &base()).unwrap_err();
    assert!(e.contains("fdatasync") && e.contains("sp.a"), "{e}");
}

// @spec NC-DST-CONF-025
#[test]
fn a_missing_directory_fsync_before_the_next_savepoint_write_fails() {
    let bad = REAL.replacen("3596318 fsync(6</w>) = 0\n", "", 1);
    assert_ne!(bad, REAL);
    let e = check_creation_commits(&parse(&bad), &base()).unwrap_err();
    assert!(e.contains("fsync") && e.contains("sp.a"), "{e}");
}

// @spec NC-DST-CONF-025
#[test]
fn a_failed_fdatasync_does_not_count() {
    let bad = REAL.replace("fdatasync(6</w/sp.a.tmp>) = 0", "fdatasync(6</w/sp.a.tmp>) = -1 EIO (Input/output error)");
    assert_ne!(bad, REAL);
    assert!(check_creation_commits(&parse(&bad), &base()).is_err());
}

// @spec NC-DST-CONF-025
#[test]
fn a_rename_without_image_writes_fails() {
    let bad = without_line(REAL, "pwrite64(6</w/sp.a.tmp>");
    let e = check_creation_commits(&parse(&bad), &base()).unwrap_err();
    assert!(e.contains("write") && e.contains("sp.a"), "{e}");
}

// @spec NC-DST-CONF-025
#[test]
fn other_syscall_shapes_with_pid_prefixes_and_directory_handles_are_parsed() {
    assert_eq!(check_creation_commits(&parse(OTHER_SHAPES), &base()), Ok(1));
    let no_dir_sync = without_line(OTHER_SHAPES, "fsync(8</w>)");
    assert!(check_creation_commits(&parse(&no_dir_sync), &base()).is_err());
}

// @spec NC-DST-CONF-025
#[test]
fn without_strace_the_check_reports_toolchain_missing_and_is_incomplete() {
    let empty = scratch("no-strace-path");
    let out = scratch("syscall");
    let o = std::process::Command::new(EXE).args(["syscall-order", "--out", out.to_str().unwrap()]).env("PATH", &empty).output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(2), "{t}");
    assert!(t.contains("toolchain missing: strace"), "{t}");
    assert!(summary(&o).starts_with("INCOMPLETE"), "{t}");
}

/// The two traced forms, by the runtime names `matrix.tsv` uses: `nc-rust` with native operators
/// and `nc-rust` with the C reference operators (`--operator-impl c-ffi`).
const TRACED: [&str; 2] = ["nc-rust-native", "nc-rust-c-ffi"];

/// The line the check printed for the runtime `label` (`<label>: ...`).
fn trace_line<'a>(t: &'a str, label: &str) -> &'a str {
    t.lines().find(|l| l.starts_with(&format!("{label}: "))).unwrap_or_else(|| panic!("no line for {label} in:\n{t}"))
}

// @spec NC-DST-CONF-039
#[test]
fn without_strace_each_of_the_two_traced_forms_is_reported_unavailable() {
    let empty = scratch("syscall-three-no-strace-path");
    let out = scratch("syscall-three-no-strace");
    let o = Command::new(EXE).args(["syscall-order", "--out", out.to_str().unwrap()]).env("PATH", &empty).output().unwrap();
    let t = text(&o);
    for label in TRACED {
        assert_eq!(trace_line(&t, label), format!("{label}: unavailable (toolchain missing: strace)"), "{t}");
    }
    assert_eq!(o.status.code(), Some(2), "{t}");
    assert!(summary(&o).starts_with("INCOMPLETE: 2 runtime traces, 0 run, 0 passed, 0 failed, 2 unavailable"), "{t}");
}

/// A stub runtime that performs the two creation commits of a `G1` run (epoch 1 to `BASE.a`, epoch 2
/// to `BASE.b`) as a write, an `fdatasync` (`sync -d`), a `rename` (`mv`) and an `fsync` of the
/// directory (`sync DIR`). Its personality is the `--operator-impl` value it is given (`native` or
/// `c-ffi`). The personality named by `STUB_OMIT_DIR_FSYNC` leaves out the directory `fsync`.
const STUB_RUNTIME: &str = r#"#!/bin/sh
base=
impl=
while [ $# -gt 0 ]; do
  case "$1" in
    --savepoint) base=$2; shift ;;
    --operator-impl) impl=$2; shift ;;
  esac
  shift
done
dir=${base%/*}
for t in a b; do
  printf 'image' > "$base.$t.tmp"
  sync -d "$base.$t.tmp"
  mv "$base.$t.tmp" "$base.$t"
  [ "$STUB_OMIT_DIR_FSYNC" = "$impl" ] || sync "$dir"
done
"#;

fn write_exe(path: &Path, body: &str) {
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
}

fn find_on_path(tool: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(tool)).find(|p| p.is_file())
}

/// Runs `syscall-order` over `STUB_RUNTIME` as `nc-rust`, under the real `strace`. `PATH` holds
/// `strace` and the system utilities the stub uses. `omit` names
/// the personality that leaves out the directory `fsync`. Returns the output and the `--out` directory.
fn trace_stubs(strace: &Path, omit: Option<&str>, name: &str) -> (Output, PathBuf) {
    let bin = scratch(&format!("syscall-stub-bin-{name}"));
    std::os::unix::fs::symlink(strace, bin.join("strace")).unwrap();
    let stub = bin.join("runtime");
    write_exe(&stub, STUB_RUNTIME);
    let out = scratch(&format!("syscall-stub-out-{name}"));
    let mut c = Command::new(EXE);
    c.args(["syscall-order", "--out"]).arg(&out).arg("--nc-rust").arg(&stub);
    c.env("PATH", format!("{}:/usr/bin:/bin", bin.display())).env_remove("STUB_OMIT_DIR_FSYNC");
    if let Some(p) = omit {
        c.env("STUB_OMIT_DIR_FSYNC", p);
    }
    (c.output().unwrap(), out)
}

// @spec NC-DST-CONF-025
#[test]
fn the_check_passes_only_when_both_traced_forms_are_in_order() {
    let Some(strace) = find_on_path("strace") else {
        eprintln!("strace is not on PATH: the stub-runtime traces are not run");
        return;
    };
    let (o, out) = trace_stubs(&strace, None, "all");
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(summary(&o).starts_with("PASS: 2 runtime traces, 2 run, 2 passed, 0 failed, 0 unavailable"), "{t}");
    for label in TRACED {
        assert!(trace_line(&t, label).contains("2 creation commits in order"), "{t}");
        assert!(out.join(label).join("strace.txt").is_file(), "no transcript kept for {label}");
    }
    // Leaving the directory fsync out of either traced form fails the check on that form's trace alone.
    for (omit, broken) in [("native", "nc-rust-native"), ("c-ffi", "nc-rust-c-ffi")] {
        let (o, _) = trace_stubs(&strace, Some(omit), omit);
        let t = text(&o);
        assert_eq!(o.status.code(), Some(1), "{omit}: {t}");
        assert!(summary(&o).starts_with("FAIL: 2 runtime traces, 2 run, 1 passed, 1 failed, 0 unavailable"), "{omit}: {t}");
        for label in TRACED {
            let l = trace_line(&t, label);
            if label == broken {
                assert!(l.contains("FAILED") && l.contains("fsync"), "{l}");
            } else {
                assert!(l.contains("2 creation commits in order"), "{l}");
            }
        }
    }
}

// @spec NC-DST-CONF-025
#[test]
fn the_real_runtimes_commit_in_order_in_each_traced_form() {
    let out = scratch("syscall-real");
    let o = run(&["syscall-order", "--out", out.to_str().unwrap()]);
    let t = text(&o);
    let strace = Command::new("strace").arg("-V").output().map(|o| o.status.success()).unwrap_or(false);
    let mut unavailable = 0;
    for label in TRACED {
        let l = trace_line(&t, label);
        if !strace {
            assert!(l.contains("unavailable") && l.contains("missing"), "{l}");
            unavailable += 1;
        } else {
            assert!(l.contains("2 creation commits in order"), "{l}");
        }
    }
    assert_eq!(o.status.code(), Some(if unavailable > 0 { 2 } else { 0 }), "{t}");
    let s = summary(&o);
    assert!(s.starts_with(if unavailable > 0 { "INCOMPLETE" } else { "PASS" }), "{s}");
    assert!(s.contains("2 runtime traces"), "{s}");
}

// @spec NC-DST-CONF-025
#[test]
fn a_relative_out_through_a_symbolic_link_is_resolved_before_tracing() {
    let Some(strace) = find_on_path("strace") else {
        eprintln!("strace is not on PATH: the stub-runtime traces are not run");
        return;
    };
    let bin = scratch("syscall-relative-bin");
    std::os::unix::fs::symlink(&strace, bin.join("strace")).unwrap();
    let stub = bin.join("runtime");
    write_exe(&stub, STUB_RUNTIME);
    let root = scratch("syscall-relative-root");
    std::fs::create_dir(root.join("real")).unwrap();
    std::os::unix::fs::symlink(root.join("real"), root.join("link")).unwrap();
    let mut c = Command::new(EXE);
    c.args(["syscall-order", "--out", "link/out", "--nc-rust"]).arg(&stub).current_dir(&root);
    c.env("PATH", format!("{}:/usr/bin:/bin", bin.display())).env_remove("STUB_OMIT_DIR_FSYNC");
    let o = c.output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(summary(&o).starts_with("PASS: 2 runtime traces, 2 run, 2 passed"), "{t}");
    assert!(root.join("real/out/nc-rust-native/strace.txt").is_file());
}

// @spec NC-DST-CONF-025
#[test]
fn a_failed_nc_rust_build_fails_the_syscall_check() {
    let Some(strace) = find_on_path("strace") else {
        eprintln!("strace is not on PATH: the check never reaches the nc-rust build");
        return;
    };
    let bin = scratch("syscall-build-fail-bin");
    std::os::unix::fs::symlink(&strace, bin.join("strace")).unwrap();
    let out = scratch("syscall-build-fail");
    let o = bare(&["syscall-order", "--out", out.to_str().unwrap()]).env("CARGO", failing_cargo(&bin)).env("PATH", format!("{}:/usr/bin:/bin", bin.display())).output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    for label in ["nc-rust-native", "nc-rust-c-ffi"] {
        let l = trace_line(&t, label);
        assert!(l.starts_with(&format!("{label}: FAILED nc-rust build failed: ")) && l.contains("stub build failure / second line"), "{l}");
    }
}

/// A `strace` stand-in: `-V` exits 0; a trace attempt prints `diag` on stderr, as `strace` does
/// when the kernel refuses `ptrace`, and exits 1.
fn refused_strace(dir: &Path, diag: &str) {
    write_exe(&dir.join("strace"), &format!("#!/bin/sh\n[ \"$1\" = -V ] && exit 0\necho '{diag}' >&2\nexit 1\n"));
}

// @spec NC-DST-CONF-041
#[test]
fn a_trace_attempt_refused_with_eperm_or_eacces_makes_that_form_unavailable() {
    for (errno, diag) in [
        ("EPERM", "strace: test_ptrace_get_syscall_info: PTRACE_TRACEME: Operation not permitted"),
        ("EACCES", "strace: attach: ptrace(PTRACE_SEIZE, 4242): Permission denied"),
    ] {
        let bin = scratch(&format!("syscall-refused-bin-{errno}"));
        refused_strace(&bin, diag);
        let stub = bin.join("runtime");
        write_exe(&stub, STUB_RUNTIME);
        let out = scratch(&format!("syscall-refused-{errno}"));
        let o = bare(&["syscall-order", "--out", out.to_str().unwrap(), "--nc-rust", stub.to_str().unwrap()])
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .output()
            .unwrap();
        let t = text(&o);
        for label in TRACED {
            let l = trace_line(&t, label);
            assert!(l.starts_with(&format!("{label}: unavailable (strace cannot trace ({errno}): ")) && l.contains(diag), "{l}");
        }
        assert_eq!(o.status.code(), Some(2), "{errno}: {t}");
        assert!(summary(&o).starts_with("INCOMPLETE: 2 runtime traces, 0 run, 0 passed, 0 failed, 2 unavailable"), "{t}");
    }
    // Any other failure of the traced run is a failure, not an unavailable trace.
    let bin = scratch("syscall-refused-bin-other");
    refused_strace(&bin, "strace: exec: No such file or directory");
    let out = scratch("syscall-refused-other");
    let o = bare(&["syscall-order", "--out", out.to_str().unwrap(), "--nc-rust", "/bin/true"]).env("PATH", format!("{}:/usr/bin:/bin", bin.display())).output().unwrap();
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(trace_line(&t, "nc-rust-native").contains("FAILED"), "{t}");
}
