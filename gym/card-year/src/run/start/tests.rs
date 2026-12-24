// lane: run-start
use super::*;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

/// A directory that holds these sinks, each with one byte.
fn dir_with(name: &str, sinks: &[&str]) -> PathBuf {
    let dir = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/run-start-unit")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for sink in sinks {
        std::fs::write(dir.join(sink), [1]).unwrap();
    }
    dir
}

fn refused(dir: &Path, code: &str, exit_code: i32, names: &str) {
    let e = check_sinks(dir).unwrap_err();
    assert_eq!((e.code, e.exit_code), (code, exit_code), "{e}");
    assert!(e.detail.contains(names), "{e}");
}

// @spec NC-GYM-CARD-ENGINE-RUN-112, NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_missing_sink_is_refused_egress_before_dead_letters_and_none_is_created() {
    check_sinks(&dir_with("both-sinks", &["egress.bin", "dlq.bin"])).unwrap();
    for (present, missing) in [(&["dlq.bin"][..], "egress.bin"), (&["egress.bin"], "dlq.bin"), (&[], "egress.bin")] {
        let dir = dir_with("missing-sinks", present);
        refused(&dir, "CARD-E-SINK-MISSING", 65, missing);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), present.len());
    }
}

/// A dangling link names a file that is gone, and its records with it.
// @spec NC-GYM-CARD-ENGINE-RUN-112, NC-GYM-CARD-ENGINE-RUN-044
#[test]
fn a_link_to_a_file_is_a_sink_a_dangling_one_is_none_and_a_loop_is_an_io_error() {
    let dir = dir_with("linked-sinks", &["elsewhere", "dlq.bin"]);
    symlink("elsewhere", dir.join("egress.bin")).unwrap();
    check_sinks(&dir).unwrap();
    std::fs::remove_file(dir.join("elsewhere")).unwrap();
    refused(&dir, "CARD-E-SINK-MISSING", 65, "egress.bin");
    std::fs::remove_file(dir.join("egress.bin")).unwrap();
    symlink("egress.bin", dir.join("egress.bin")).unwrap();
    refused(&dir, "NC-E-IO", 74, "egress.bin");
}
