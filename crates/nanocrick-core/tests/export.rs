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

/// `inspect` reports `slab_write_offset` as a JSON number immediately after `barrier_timestamp_ns`.
// @spec NC-CORE-STATE-062
#[test]
fn inspect_reports_slab_write_offset_after_barrier_timestamp_ns() {
    let dir = tmpdir("inspect-slab");
    let base = dir.join("sp");
    let state = nc_core::state::StateTable::new(3000);
    let (mut store, _) = nc_core::savepoint::Store::open(&base, &expect(3000), &state).unwrap();
    let h = nc_core::savepoint::CommitHeader { slab_write_offset: 987_654_321_012, ..header(1, 1, 0, 0) };
    store.commit(&state, &h).unwrap();
    let json = inspect(&file_a(&base)).unwrap();
    let want = format!("\"barrier_timestamp_ns\":{},\"slab_write_offset\":987654321012,\"header_crc32\":", h.barrier_timestamp_ns);
    assert!(json.contains(&want), "{json}");
    let keys: Vec<&str> = json.trim_matches(|c| c == '{' || c == '}').split(',').map(|kv| kv.split(':').next().unwrap().trim_matches('"')).collect();
    assert_eq!(
        keys,
        [
            "magic", "layout_version", "header_size", "slot_size", "profile_id", "chunk_size", "chunk_count", "slot_count", "epoch_id", "ingress_record_offset",
            "egress_record_offset", "dlq_record_offset", "state_root", "barrier_timestamp_ns", "slab_write_offset", "header_crc32"
        ]
    );
}

/// Only a run refuses epoch 0 (NC-CORE-STATE-097): the file itself is a valid savepoint, so `verify`,
/// `inspect` and `export` accept it.
// @spec NC-CORE-STATE-031, NC-CORE-STATE-038
#[test]
fn an_image_of_epoch_0_is_a_valid_file_to_verify_inspect_and_export() {
    let dir = tmpdir("epoch-0-file");
    let base = dir.join("sp");
    let img = nc_core::savepoint::image(&nc_core::state::StateTable::new(3000), 1, &header(0, 9, 5, 2));
    std::fs::write(file_a(&base), &img).unwrap();
    assert_eq!(verify(&file_a(&base)).unwrap().epoch_id, 0);
    assert!(inspect(&file_a(&base)).unwrap().contains("\"epoch_id\":0,"));
    assert_eq!(export(&base, &dir.join("out.sp")).unwrap().epoch_id, 0);
    assert!(std::fs::read(dir.join("out.sp")).unwrap() == img);
}
