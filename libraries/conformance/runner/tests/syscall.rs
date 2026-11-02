//! Creation-commit syscall order (conformance-design §6.1, §6.3).
mod common;
use common::*;
use nc_conformance::strace::{check_creation_commits, parse, Event};

/// A real `strace -f -y -e trace=openat,write,pwrite64,fdatasync,fsync,rename,renameat,renameat2`
/// transcript (strace 7.3) of `nc-rust run` over `G1` with `--partition 1,1,1`, savepoint base
/// `/w/sp`. Taken from the run's lines 16..56 (up to the third in-place page write of the first
/// in-place commit) and 160..174 (the final in-place commit and end of stream); the 103 repeated
/// page `pwrite64` lines between them are removed and the run directory prefix is rewritten to
/// `/w`. Nothing else is edited, so the fsync of the directory is `fsync(6</w>)` and the
/// `<unfinished ...>` / `<... fdatasync resumed>` pairs are strace's own.
const REAL: &str = include_str!("fixtures/strace-nc-rust-g1.txt");

/// Synthetic lines for syscalls and shapes `nc-rust` does not issue (`renameat2` with directory
/// handles, `[pid N]` prefixes, an interleaved other thread); nc-go's trace may contain them.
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

// @spec NC-LIB-CONF-025
#[test]
fn a_real_nc_rust_trace_passes_with_two_creation_commits() {
    assert_eq!(REAL.lines().count(), 56);
    assert_eq!(check_creation_commits(&parse(REAL), &base()), Ok(2));
}

// @spec NC-LIB-CONF-025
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

// @spec NC-LIB-CONF-025
#[test]
fn a_rename_before_fdatasync_fails() {
    let sync = "3596318 fdatasync(6</w/sp.a.tmp>) = 0\n";
    let rename = "3596318 rename(\"/w/sp.a.tmp\", \"/w/sp.a\") = 0\n";
    assert!(REAL.contains(&format!("{sync}{rename}")));
    let bad = REAL.replace(&format!("{sync}{rename}"), &format!("{rename}{}", sync.replace("sp.a.tmp", "sp.a")));
    let e = check_creation_commits(&parse(&bad), &base()).unwrap_err();
    assert!(e.contains("fdatasync") && e.contains("sp.a"), "{e}");
}

// @spec NC-LIB-CONF-025
#[test]
fn a_missing_directory_fsync_before_the_next_savepoint_write_fails() {
    let bad = REAL.replacen("3596318 fsync(6</w>) = 0\n", "", 1);
    assert_ne!(bad, REAL);
    let e = check_creation_commits(&parse(&bad), &base()).unwrap_err();
    assert!(e.contains("fsync") && e.contains("sp.a"), "{e}");
}

// @spec NC-LIB-CONF-025
#[test]
fn a_failed_fdatasync_does_not_count() {
    let bad = REAL.replace("fdatasync(6</w/sp.a.tmp>) = 0", "fdatasync(6</w/sp.a.tmp>) = -1 EIO (Input/output error)");
    assert_ne!(bad, REAL);
    assert!(check_creation_commits(&parse(&bad), &base()).is_err());
}

// @spec NC-LIB-CONF-025
#[test]
fn a_rename_without_image_writes_fails() {
    let bad = without_line(REAL, "pwrite64(6</w/sp.a.tmp>");
    let e = check_creation_commits(&parse(&bad), &base()).unwrap_err();
    assert!(e.contains("write") && e.contains("sp.a"), "{e}");
}

// @spec NC-LIB-CONF-025
#[test]
fn other_syscall_shapes_with_pid_prefixes_and_directory_handles_are_parsed() {
    assert_eq!(check_creation_commits(&parse(OTHER_SHAPES), &base()), Ok(1));
    let no_dir_sync = without_line(OTHER_SHAPES, "fsync(8</w>)");
    assert!(check_creation_commits(&parse(&no_dir_sync), &base()).is_err());
}

// @spec NC-LIB-CONF-025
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
