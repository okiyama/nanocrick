// lane: world-params
//! The write discipline of `world-design.md` §5.4 through the file seam, with an implementation that records
//! the operations and can fail any one of them, and the judgement of a target directory.

use super::*;
use crate::world::{Derivation, RecordCounts, WorldCounts, WorldParams};
use nc_abi::bytemuck::{bytes_of, Zeroable};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::rc::Rc;

const DIR: &str = "runs/one";

#[derive(Default)]
struct Disk {
    /// The operations in order; consecutive writes to one file count as one.
    ops: Vec<String>,
    files: BTreeMap<String, Vec<u8>>,
    /// The operation that fails, whenever it is tried.
    fail: Option<String>,
}

impl Disk {
    fn step(&mut self, op: String) -> io::Result<()> {
        if self.ops.last() != Some(&op) {
            self.ops.push(op.clone());
        }
        if self.fail.as_ref() == Some(&op) {
            return Err(io::Error::other(format!("injected: {op}")));
        }
        Ok(())
    }
}

#[derive(Clone, Default)]
struct Recorder(Rc<RefCell<Disk>>);

fn name(path: &Path) -> String {
    path.strip_prefix(DIR).expect("every file lies in the target directory").to_str().unwrap().to_owned()
}

impl Recorder {
    fn failing(op: &str) -> Recorder {
        let r = Recorder::default();
        r.0.borrow_mut().fail = Some(op.to_owned());
        r
    }
    fn put(&self, name: &str, bytes: &[u8]) {
        self.0.borrow_mut().files.insert(name.to_owned(), bytes.to_vec());
    }
    fn get(&self, name: &str) -> Option<Vec<u8>> {
        self.0.borrow().files.get(name).cloned()
    }
    fn ops(&self) -> Vec<String> {
        self.0.borrow().ops.clone()
    }
}

impl Files for Recorder {
    fn create_dir(&mut self, dir: &Path) -> io::Result<()> {
        assert_eq!(dir, Path::new(DIR));
        self.0.borrow_mut().step("create_dir".into())
    }
    fn create(&mut self, path: &Path) -> io::Result<Box<dyn OutFile>> {
        let name = name(path);
        self.0.borrow_mut().step(format!("create {name}"))?;
        self.put(&name, b"");
        Ok(Box::new(RecorderFile { disk: self.0.clone(), name }))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        let (from, to) = (name(from), name(to));
        let mut disk = self.0.borrow_mut();
        disk.step(format!("rename {from} to {to}"))?;
        let bytes = disk.files.remove(&from).ok_or(io::ErrorKind::NotFound)?;
        disk.files.insert(to, bytes);
        Ok(())
    }
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        assert_eq!(dir, Path::new(DIR));
        self.0.borrow_mut().step("sync_dir".into())
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        let name = name(path);
        let mut disk = self.0.borrow_mut();
        disk.step(format!("remove {name}"))?;
        disk.files.remove(&name).map(|_| ()).ok_or_else(|| io::ErrorKind::NotFound.into())
    }
}

struct RecorderFile {
    disk: Rc<RefCell<Disk>>,
    name: String,
}

impl io::Write for RecorderFile {
    /// Takes at most 100 bytes at a time, as a file system may.
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut disk = self.disk.borrow_mut();
        disk.step(format!("write {}", self.name))?;
        let n = bytes.len().min(100);
        disk.files.get_mut(&self.name).expect("written before it is renamed").extend_from_slice(&bytes[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl OutFile for RecorderFile {
    fn sync(&mut self) -> io::Result<()> {
        self.disk.borrow_mut().step(format!("sync {}", self.name))
    }
}

fn records(n: u64) -> Vec<WireRecord> {
    (1..=n)
        .map(|i| {
            let mut r = WireRecord::zeroed();
            r.sequence_id = i;
            r.timestamp_ns = i.wrapping_mul(0x0101_0101_0101);
            r.payload = [i as u8; 64];
            r
        })
        .collect()
}

fn bytes(records: &[WireRecord]) -> Vec<u8> {
    records.iter().flat_map(|r| bytes_of(r).to_vec()).collect()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// What `generate` and `mutate` do with the writer.
fn write_stream(files: &mut dyn Files, records: &[WireRecord]) -> Result<FileFacts, WorldError> {
    let mut writer = StreamWriter::create(files, Path::new(DIR))?;
    for record in records {
        if let Err(e) = writer.push(record) {
            writer.abandon();
            return Err(e);
        }
    }
    writer.finish()
}

fn manifest() -> Manifest {
    Manifest {
        generator_version: 1,
        rules_version: 1,
        params: WorldParams::slice(),
        statements_per_account: 1,
        slot_count: 259_001,
        records: RecordCounts::default(),
        world: WorldCounts::default(),
        ingress_bytes: 0,
        ingress_sha256: sha256(b""),
        derivation: Derivation::None,
    }
}

const STREAM_OPS: [&str; 6] = [
    "create_dir",
    "create ingress.bin.tmp",
    "write ingress.bin.tmp",
    "sync ingress.bin.tmp",
    "rename ingress.bin.tmp to ingress.bin",
    "sync_dir",
];
const MANIFEST_OPS: [&str; 5] = [
    "create ingress.manifest.tmp",
    "write ingress.manifest.tmp",
    "sync ingress.manifest.tmp",
    "rename ingress.manifest.tmp to ingress.manifest",
    "sync_dir",
];

// @spec NC-GYM-CARD-WORLD-078, NC-GYM-CARD-WORLD-079
#[test]
fn a_stream_is_written_under_its_temporary_name_synced_renamed_and_its_directory_synced_in_this_order() {
    let mut disk = Recorder::default();
    write_stream(&mut disk, &records(100)).unwrap();
    assert_eq!(disk.ops(), STREAM_OPS);
}

// @spec NC-GYM-CARD-WORLD-076, NC-GYM-CARD-WORLD-104
#[test]
fn the_stream_file_is_the_records_and_nothing_else_and_its_length_and_hash_are_reported() {
    for n in [1, 2, 1_000] {
        let mut disk = Recorder::default();
        let facts = write_stream(&mut disk, &records(n)).unwrap();
        let expected = bytes(&records(n));
        assert_eq!(disk.get("ingress.bin").unwrap(), expected);
        assert_eq!(facts, FileFacts { bytes: 128 * n, sha256: sha256(&expected) });
    }
}

// @spec NC-GYM-CARD-WORLD-083
#[test]
fn what_a_killed_call_left_under_the_stream_names_is_replaced() {
    let mut disk = Recorder::default();
    disk.put("ingress.bin", &[7; 1_000]);
    disk.put("ingress.bin.tmp", &[8; 5_000]);
    write_stream(&mut disk, &records(3)).unwrap();
    assert_eq!(disk.get("ingress.bin").unwrap(), bytes(&records(3)));
    assert_eq!(disk.get("ingress.bin.tmp"), None);
}

// @spec NC-GYM-CARD-WORLD-082, NC-GYM-CARD-WORLD-208
#[test]
fn a_failure_at_any_step_of_the_stream_is_exit_74_and_leaves_no_temporary_file_and_no_manifest() {
    for op in STREAM_OPS {
        let mut disk = Recorder::failing(op);
        // Left by a call that was killed; WORLD-208 wants both gone after a failure.
        disk.put("ingress.bin.tmp", b"old");
        disk.put("ingress.manifest.tmp", b"old");
        let e = write_stream(&mut disk, &records(100)).expect_err(op);
        assert_eq!(e.exit, 74, "{op}: {e:?}");
        assert!(disk.ops().iter().any(|o| o == op), "{op} was tried");
        for gone in ["ingress.bin.tmp", "ingress.manifest.tmp", "ingress.manifest"] {
            assert_eq!(disk.get(gone), None, "{gone} after a failed {op}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-208
#[test]
fn an_abandoned_stream_leaves_no_temporary_file_and_an_older_stream_as_it_was() {
    let disk = Recorder::default();
    disk.put("ingress.bin", b"older");
    disk.put("ingress.manifest.tmp", b"old");
    let mut files = disk.clone();
    let mut writer = StreamWriter::create(&mut files, Path::new(DIR)).unwrap();
    for record in &records(100) {
        writer.push(record).unwrap();
    }
    writer.abandon();
    assert_eq!(disk.0.borrow().files, BTreeMap::from([("ingress.bin".to_owned(), b"older".to_vec())]));
}

// @spec NC-GYM-CARD-WORLD-077, NC-GYM-CARD-WORLD-081
#[test]
#[ignore = "needs lane wire"]
fn a_manifest_is_written_under_its_temporary_name_synced_renamed_and_its_directory_synced_in_this_order() {
    let mut disk = Recorder::default();
    disk.put("ingress.manifest.tmp", &[8; 9_000]);
    write_manifest(&mut disk, Path::new(DIR), &manifest()).unwrap();
    assert_eq!(disk.ops(), MANIFEST_OPS);
    assert_eq!(disk.get("ingress.manifest").unwrap(), manifest().to_bytes());
    assert_eq!(disk.get("ingress.manifest.tmp"), None);
}

// @spec NC-GYM-CARD-WORLD-080
#[test]
#[ignore = "needs lane wire"]
fn no_manifest_file_exists_under_any_name_before_the_stream_is_renamed_and_its_directory_synced() {
    let mut disk = Recorder::default();
    let facts = write_stream(&mut disk, &records(5)).unwrap();
    // The hash a manifest needs exists only now, so no caller can write one earlier.
    let m = Manifest { ingress_bytes: facts.bytes, ingress_sha256: facts.sha256, ..manifest() };
    write_manifest(&mut disk, Path::new(DIR), &m).unwrap();
    assert_eq!(disk.ops(), [&STREAM_OPS[..], &MANIFEST_OPS[..]].concat());
}

// @spec NC-GYM-CARD-WORLD-082, NC-GYM-CARD-WORLD-208
#[test]
#[ignore = "needs lane wire"]
fn a_failure_at_any_step_of_the_manifest_is_exit_74_and_leaves_no_manifest_under_either_name() {
    for op in MANIFEST_OPS {
        let mut disk = Recorder::failing(op);
        disk.put("ingress.bin", b"stream");
        disk.put("ingress.manifest.tmp", b"old");
        let e = write_manifest(&mut disk, Path::new(DIR), &manifest()).expect_err(op);
        assert_eq!(e.exit, 74, "{op}: {e:?}");
        assert!(disk.ops().iter().any(|o| o == op), "{op} was tried");
        assert_eq!(disk.0.borrow().files.keys().collect::<Vec<_>>(), ["ingress.bin"], "after a failed {op}");
    }
}

// @spec NC-GYM-CARD-WORLD-234
#[test]
#[ignore = "needs lane wire"]
fn a_manifest_that_fails_before_its_rename_leaves_the_manifest_that_stood_there() {
    for op in &MANIFEST_OPS[..4] {
        let mut disk = Recorder::failing(op);
        disk.put("ingress.manifest", b"standing");
        write_manifest(&mut disk, Path::new(DIR), &manifest()).expect_err(op);
        assert_eq!(disk.0.borrow().files, BTreeMap::from([("ingress.manifest".to_owned(), b"standing".to_vec())]), "{op}");
    }
}

fn scratch(name: &str) -> PathBuf {
    // CARGO_TARGET_TMPDIR is set for integration tests only.
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp").join(format!("world-files-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn listing(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap())
        .map(|e| (e.file_name().into_string().unwrap(), std::fs::read(e.path()).unwrap_or_default()))
        .collect()
}

// @spec NC-GYM-CARD-WORLD-078, NC-GYM-CARD-WORLD-083
#[test]
fn the_file_system_behind_the_seam_creates_nested_directories_truncates_replaces_and_removes() {
    let dir = scratch("os").join("a/b");
    let mut os = OsFiles;
    os.create_dir(&dir).unwrap();
    os.create_dir(&dir).expect("a directory that exists is no failure");
    std::fs::write(dir.join("x.tmp"), [1; 500]).unwrap();
    std::fs::write(dir.join("x"), [2; 500]).unwrap();
    let mut file = os.create(&dir.join("x.tmp")).unwrap();
    file.write_all(b"new").unwrap();
    file.sync().unwrap();
    drop(file);
    os.rename(&dir.join("x.tmp"), &dir.join("x")).unwrap();
    os.sync_dir(&dir).unwrap();
    assert_eq!(listing(&dir), BTreeMap::from([("x".to_owned(), b"new".to_vec())]));
    os.remove(&dir.join("x")).unwrap();
    assert!(listing(&dir).is_empty());
    assert!(os.sync_dir(&dir.join("missing")).is_err());
}

// @spec NC-GYM-CARD-WORLD-104
#[test]
fn a_files_facts_are_its_length_and_sha_256_at_any_length() {
    let dir = scratch("facts");
    for n in [0usize, 1, 127, 128, 1 << 20, (1 << 20) + 1] {
        let content: Vec<u8> = (0..n).map(|i| (i % 251) as u8).collect();
        std::fs::write(dir.join("f"), &content).unwrap();
        assert_eq!(file_facts(&dir.join("f")), Ok(FileFacts { bytes: n as u64, sha256: sha256(&content) }), "{n} bytes");
    }
}

// @spec NC-GYM-CARD-WORLD-210, NC-GYM-CARD-WORLD-211
#[test]
fn a_file_that_is_missing_is_exit_66_and_one_that_cannot_be_read_is_exit_74() {
    let dir = scratch("inputs");
    assert_eq!(file_facts(&dir.join("missing")).unwrap_err().exit, 66);
    std::fs::create_dir(dir.join("directory")).unwrap();
    assert_eq!(file_facts(&dir.join("directory")).unwrap_err().exit, 74);
}

// @spec NC-GYM-CARD-WORLD-078, NC-GYM-CARD-WORLD-083
#[test]
fn a_target_without_a_manifest_is_to_be_written_whatever_else_it_holds() {
    let dir = scratch("target-none");
    assert_eq!(inspect_target(&dir.join("missing"), &|_| unreachable!()), Ok(Target::Write));
    assert!(!dir.join("missing").exists());
    assert_eq!(inspect_target(&dir, &|_| unreachable!()), Ok(Target::Write));
    for left in ["ingress.bin", "ingress.bin.tmp", "ingress.manifest.tmp"] {
        std::fs::write(dir.join(left), b"left").unwrap();
    }
    let before = listing(&dir);
    assert_eq!(inspect_target(&dir, &|_| unreachable!()), Ok(Target::Write));
    assert_eq!(listing(&dir), before);
}

// @spec NC-GYM-CARD-WORLD-084, NC-GYM-CARD-WORLD-210
#[test]
fn a_target_whose_manifest_does_not_parse_is_exit_65_and_one_that_cannot_be_read_is_exit_74() {
    let dir = scratch("target-damaged");
    std::fs::write(dir.join("ingress.manifest"), b"not a manifest\n").unwrap();
    assert_eq!(inspect_target(&dir, &|_| true).unwrap_err().exit, 65);
    std::fs::remove_file(dir.join("ingress.manifest")).unwrap();
    std::fs::create_dir(dir.join("ingress.manifest")).unwrap();
    assert_eq!(inspect_target(&dir, &|_| true).unwrap_err().exit, 74);
}

/// A directory with a stream of 1,000 bytes and a manifest that describes it, but whose counts are wrong.
fn finished(name: &str) -> (PathBuf, Manifest) {
    let dir = scratch(name);
    let stream = [5u8; 1_000];
    let m = Manifest { ingress_bytes: 1_000, ingress_sha256: sha256(&stream), slot_count: 3, ..manifest() };
    std::fs::write(dir.join("ingress.bin"), stream).unwrap();
    std::fs::write(dir.join("ingress.manifest"), m.to_bytes()).unwrap();
    (dir, m)
}

// @spec NC-GYM-CARD-WORLD-088, NC-GYM-CARD-WORLD-089, NC-GYM-CARD-WORLD-212
#[test]
#[ignore = "needs lane wire"]
fn a_target_with_the_requested_stream_is_done_without_a_look_at_its_counts_or_slot_plan() {
    let (dir, m) = finished("target-done");
    let before = listing(&dir);
    assert_eq!(inspect_target(&dir, &|found| found.params == m.params), Ok(Target::Done(m.clone())));
    assert_eq!(listing(&dir), before);
}

// @spec NC-GYM-CARD-WORLD-085, NC-GYM-CARD-WORLD-086, NC-GYM-CARD-WORLD-131
#[test]
#[ignore = "needs lane wire"]
fn a_target_with_another_manifest_is_exit_64_and_named_even_when_its_stream_is_missing() {
    let (dir, _) = finished("target-other");
    for _ in 0..2 {
        let e = inspect_target(&dir, &|_| false).unwrap_err();
        assert_eq!(e.exit, 64, "{e:?}");
        assert!(e.message.contains(dir.to_str().unwrap()), "{e:?}");
        let _ = std::fs::remove_file(dir.join("ingress.bin"));
    }
}

// @spec NC-GYM-CARD-WORLD-087, NC-GYM-CARD-WORLD-210, NC-GYM-CARD-WORLD-230
#[test]
#[ignore = "needs lane wire"]
fn a_target_whose_stream_is_missing_or_differs_from_the_requested_manifest_is_exit_65() {
    let (dir, _) = finished("target-stream");
    let exit = || inspect_target(&dir, &|_| true).unwrap_err().exit;
    std::fs::write(dir.join("ingress.bin"), [5u8; 999]).unwrap();
    assert_eq!(exit(), 65, "shorter");
    let mut changed = [5u8; 1_000];
    changed[999] = 4;
    std::fs::write(dir.join("ingress.bin"), changed).unwrap();
    assert_eq!(exit(), 65, "same length, other bytes");
    std::fs::remove_file(dir.join("ingress.bin")).unwrap();
    assert_eq!(exit(), 65, "missing");
    std::fs::create_dir(dir.join("ingress.bin")).unwrap();
    assert_eq!(exit(), 74, "there, but not readable");
}
