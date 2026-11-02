//! Creation-commit syscall order (conformance-design §6.1, §6.3).
mod common;
use common::*;
use nc_conformance::strace::{check_creation_commits, parse};

const GOOD: &str = r#"4242 openat(AT_FDCWD</w>, "/w/sp.a.tmp", O_WRONLY|O_CREAT|O_TRUNC|O_CLOEXEC, 0666) = 5</w/sp.a.tmp>
4243 write(3</w/egress.bin>, "\1\2"..., 128) = 128
4242 pwrite64(5</w/sp.a.tmp>, "\0"..., 4096, 4096) = 4096
4242 pwrite64(5</w/sp.a.tmp>, "NCRKSVPT"..., 4096, 0) = 4096
4242 fdatasync(5</w/sp.a.tmp>) = 0
4242 rename("/w/sp.a.tmp", "/w/sp.a") = 0
4242 openat(AT_FDCWD</w>, "/w", O_RDONLY|O_CLOEXEC) = 6</w>
4242 fsync(6</w>) = 0
4242 pwrite64(7</w/sp.b.tmp>, "\0"..., 4096, 4096) = 4096
4242 fdatasync(7</w/sp.b.tmp> <unfinished ...>
4243 write(3</w/egress.bin>, "\1\2"..., 128) = 128
4242 <... fdatasync resumed>) = 0
4242 renameat2(AT_FDCWD</w>, "sp.b.tmp", AT_FDCWD</w>, "sp.b", 0) = 0
4242 fsync(8</w>) = 0
4242 pwrite64(9</w/sp.a>, "\0"..., 4096, 4096) = 4096
4242 fdatasync(9</w/sp.a>) = 0
"#;

fn base() -> std::path::PathBuf {
    "/w/sp".into()
}

// @spec NC-LIB-CONF-025
#[test]
fn a_trace_in_the_required_order_passes_with_two_creation_commits() {
    assert_eq!(check_creation_commits(&parse(GOOD), &base()), Ok(2));
}

// @spec NC-LIB-CONF-025
#[test]
fn a_rename_before_fdatasync_fails() {
    let bad = GOOD.replace("4242 fdatasync(5</w/sp.a.tmp>) = 0\n4242 rename(\"/w/sp.a.tmp\", \"/w/sp.a\") = 0\n", "4242 rename(\"/w/sp.a.tmp\", \"/w/sp.a\") = 0\n4242 fdatasync(5</w/sp.a>) = 0\n");
    assert_ne!(bad, GOOD);
    let e = check_creation_commits(&parse(&bad), &base()).unwrap_err();
    assert!(e.contains("fdatasync") && e.contains("sp.a"), "{e}");
}

// @spec NC-LIB-CONF-025
#[test]
fn a_missing_directory_fsync_before_the_next_savepoint_write_fails() {
    let bad = GOOD.replace("4242 fsync(8</w>) = 0\n", "");
    let e = check_creation_commits(&parse(&bad), &base()).unwrap_err();
    assert!(e.contains("fsync") && e.contains("sp.b"), "{e}");
}

// @spec NC-LIB-CONF-025
#[test]
fn a_failed_fdatasync_does_not_count() {
    let bad = GOOD.replace("4242 fdatasync(5</w/sp.a.tmp>) = 0", "4242 fdatasync(5</w/sp.a.tmp>) = -1 EIO (Input/output error)");
    assert!(check_creation_commits(&parse(&bad), &base()).is_err());
}

// @spec NC-LIB-CONF-025
#[test]
fn a_rename_without_image_writes_fails() {
    let bad = GOOD.replace("4242 pwrite64(5</w/sp.a.tmp>, \"\\0\"..., 4096, 4096) = 4096\n4242 pwrite64(5</w/sp.a.tmp>, \"NCRKSVPT\"..., 4096, 0) = 4096\n", "");
    assert_ne!(bad, GOOD);
    let e = check_creation_commits(&parse(&bad), &base()).unwrap_err();
    assert!(e.contains("write"), "{e}");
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
