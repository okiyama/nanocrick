mod common;
use common::*;
use nc_core::savepoint::{export, inspect, validate_bytes, verify};
use std::path::{Path, PathBuf};

fn snapshot(paths: &[PathBuf]) -> Vec<Option<Vec<u8>>> {
    paths.iter().map(|p| std::fs::read(p).ok()).collect()
}

fn savepoint_files(base: &Path) -> Vec<PathBuf> {
    vec![file_a(base), file_b(base), tmp_of(&file_a(base)), tmp_of(&file_b(base))]
}

// @spec NC-CORE-STATE-038
#[test]
fn export_writes_the_latest_valid_file_atomically() {
    let dir = tmpdir("export");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 3); // A = epoch 3
    let out = dir.join("out").join("export.bin");
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    std::fs::write(tmp_of(&out), b"stale tmp").unwrap();
    let h = export(&base, &out).unwrap();
    assert_eq!(h.epoch_id, 3);
    assert_eq!(std::fs::read(&out).unwrap(), std::fs::read(file_a(&base)).unwrap());
    assert!(!tmp_of(&out).exists(), "F.tmp is renamed to F");
    assert!(validate_bytes(&std::fs::read(&out).unwrap()).is_ok());
}

/// The latest *valid* file is exported: a newer file that fails validation is passed over.
// @spec NC-CORE-STATE-038
#[test]
fn export_selects_the_latest_valid_file_of_a_and_b() {
    let dir = tmpdir("export-select");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 4); // A = epoch 3, B = epoch 4
    let out = dir.join("export.bin");
    assert_eq!(export(&base, &out).unwrap().epoch_id, 4);
    assert_eq!(std::fs::read(&out).unwrap(), std::fs::read(file_b(&base)).unwrap());
    // Corrupt one slot byte of B: its Merkle leaf no longer matches, so A (epoch 3) is exported.
    let mut b = std::fs::read(file_b(&base)).unwrap();
    b[4096 + 64 * 4] ^= 0xFF;
    std::fs::write(file_b(&base), &b).unwrap();
    assert_eq!(export(&base, &out).unwrap().epoch_id, 3);
    assert_eq!(std::fs::read(&out).unwrap(), std::fs::read(file_a(&base)).unwrap());
    assert!(!tmp_of(&out).exists());
}

// @spec NC-CORE-STATE-045
#[test]
fn read_only_commands_never_touch_savepoint_files() {
    let dir = tmpdir("read-only");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 2);
    std::fs::write(tmp_of(&file_a(&base)), b"stale").unwrap();
    std::fs::write(tmp_of(&file_b(&base)), b"stale").unwrap();
    let before = snapshot(&savepoint_files(&base));
    verify(&file_a(&base)).unwrap();
    verify(&file_b(&base)).unwrap();
    let json = inspect(&file_b(&base)).unwrap();
    assert!(json.contains("\"epoch_id\""));
    export(&base, &dir.join("e.bin")).unwrap();
    assert_eq!(snapshot(&savepoint_files(&base)), before);
}

// @spec NC-CORE-STATE-046
#[test]
fn export_refuses_an_output_path_naming_a_savepoint_file() {
    let dir = tmpdir("guard");
    let base = dir.join("sp");
    make_savepoints(&base, 3000, 2);
    std::os::unix::fs::symlink(&dir, dir.join("alias")).unwrap();
    let before = snapshot(&savepoint_files(&base));
    let targets = [
        file_a(&base),
        file_b(&base),
        tmp_of(&file_a(&base)),
        tmp_of(&file_b(&base)),
        dir.join(".").join("sp.a"),
        dir.join("sub").join("..").join("sp.b"),
        dir.join("alias").join("sp.a"), // parent directory canonicalized
    ];
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    for t in targets {
        let e = export(&base, &t).err().unwrap_or_else(|| panic!("{} must be refused", t.display()));
        assert_eq!((e.code, e.exit_code), ("NC-E-USAGE", 64), "{}", t.display());
    }
    assert_eq!(snapshot(&savepoint_files(&base)), before);
}
