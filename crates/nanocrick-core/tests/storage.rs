//! The storage seam of the A/B store (state-design §9) and of a pipeline (runtime-design §6.1).
mod common;
use common::storage::*;
use common::*;
use nc_core::nc_abi::{layout, profile, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::{Algebra, FileSink, FileSource, OpInfo, Operator, Pipeline, SlotRef, Verdict, EMIT};
use nc_core::savepoint::{image, validate_bytes, CommitHeader, FsStorage, OpenMode, Storage, Store};
use nc_core::state::{page_count, DirtyBitmap, StateTable};
use nc_core::NcError;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn hdr(e: u64) -> CommitHeader {
    CommitHeader { slab_write_offset: e * 1000, ..header(e, e * 10, e, 0) }
}

/// Writes epoch `e` into two slots and returns the private bitmap that saw them.
fn touch(state: &StateTable, e: u64) -> DirtyBitmap {
    let mut bm = DirtyBitmap::new(state.slot_count());
    for d in [(e * 37) % SLOTS, (e * 1301) % SLOTS] {
        let mut s = state.read_slot(d as u32);
        s[0] = s[0].wrapping_add(e as u8);
        state.write_slot(d as u32, &s);
        bm.mark(d as u32);
    }
    bm
}

/// A storage factory: every call yields a storage over the same files and the same `Control`.
type Mk<'a, S> = &'a dyn Fn() -> S;

/// Fresh start and four commits (the creations of `B.a` and `B.b`, one in place, one after a
/// whole-table request), then `stale()`, a restore and two more commits (the first one to the file
/// not restored from, whose content is unknown). Returns the log index where each phase began
/// (`[restore, commits 1..=4, restore, commits 5..=6, end]`) and the final table.
fn scenario<S: Storage>(mk: Mk<'_, S>, ctl: &Arc<Mutex<Control>>, base: &Path, stale: &dyn Fn()) -> (Vec<usize>, StateTable) {
    let mark = || ctl.lock().unwrap().log.len();
    let mut marks = vec![mark()];
    let state = StateTable::new(SLOTS);
    let (mut store, r) = Store::open_with(mk(), base, &expect(SLOTS), &state).unwrap();
    assert!(r.is_none());
    for e in 1..=4 {
        marks.push(mark());
        let mut bm = touch(&state, e);
        if e == 4 {
            state.mark_all_dirty();
        }
        store.merge_barrier(std::slice::from_mut(&mut bm));
        store.commit(&state, &hdr(e)).unwrap();
    }
    drop(store);
    stale();
    marks.push(mark());
    let state = StateTable::new(SLOTS);
    let (mut store, r) = Store::open_with(mk(), base, &expect(SLOTS), &state).unwrap();
    assert_eq!(r.unwrap().header.epoch_id, 4);
    for e in 5..=6 {
        marks.push(mark());
        let mut bm = touch(&state, e);
        store.merge_barrier(std::slice::from_mut(&mut bm));
        store.commit(&state, &hdr(e)).unwrap();
    }
    marks.push(mark());
    (marks, state)
}

fn sp_files(base: &Path) -> [PathBuf; 4] {
    [file_a(base), file_b(base), tmp_of(&file_a(base)), tmp_of(&file_b(base))]
}

/// Every file operation of restore and commit goes through the store's `Storage`: over an
/// in-memory storage nothing reaches the file system, and the files it holds are valid images.
// @spec NC-CORE-STATE-063
#[test]
fn the_store_performs_every_file_operation_through_its_storage() {
    let dir = tmpdir("seam-mem");
    let base = dir.join("sp");
    let mem = MemStorage::default();
    let (rec, ctl) = Recording::new(mem.clone());
    drop(rec);
    let mk = || Recording { inner: mem.clone(), ctl: ctl.clone() };
    let stale = || {
        mem.files.lock().unwrap().insert(tmp_of(&file_a(&base)), b"partial".to_vec());
    };
    let (_, state) = scenario(&mk, &ctl, &base, &stale);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "nothing was created on the file system");
    let files = mem.files.lock().unwrap();
    assert_eq!(files.keys().cloned().collect::<Vec<_>>(), vec![file_a(&base), file_b(&base)], "the stale .tmp was removed through the storage");
    assert_eq!(validate_bytes(&files[&file_a(&base)]).unwrap().epoch_id, 5);
    assert_eq!(files[&file_b(&base)], image(&state, profile::ACCOUNT, &hdr(6)), "B.b is the image of epoch 6");
    let allowed: Vec<PathBuf> = sp_files(&base).into_iter().chain([dir.clone()]).collect();
    for op in &ctl.lock().unwrap().log {
        let paths: Vec<&PathBuf> = match op {
            Op::Open(p, _) | Op::Exists(p) | Op::Len(p) | Op::SetLen(p, _) | Op::WriteAt(p, ..) | Op::ReadAt(p, ..) | Op::SyncData(p) | Op::StartWriteback(p) | Op::SyncDir(p) | Op::Remove(p) => vec![p],
            Op::Rename(a, b) => vec![a, b],
        };
        assert!(paths.iter().all(|p| allowed.contains(p)), "{op:?} names only B.a, B.b, their .tmp files and their directory");
    }
}

/// `Store::open` (no storage argument) is the store over `FsStorage`, writing real files.
// @spec NC-CORE-STATE-064
#[test]
fn a_store_without_a_storage_argument_uses_fs_storage() {
    let dir = tmpdir("seam-default");
    let base = dir.join("sp");
    let state = StateTable::new(SLOTS);
    let (mut store, _): (Store<FsStorage>, _) = Store::open(&base, &expect(SLOTS), &state).unwrap();
    store.commit(&state, &hdr(1)).unwrap();
    assert_eq!(std::fs::read(file_a(&base)).unwrap(), image(&state, profile::ACCOUNT, &hdr(1)));
    // The same commit through an explicit FsStorage writes the same bytes.
    let dir2 = tmpdir("seam-explicit");
    let (mut store, _) = Store::open_with(FsStorage, &dir2.join("sp"), &expect(SLOTS), &state).unwrap();
    store.commit(&state, &hdr(1)).unwrap();
    assert_eq!(std::fs::read(file_a(&dir2.join("sp"))).unwrap(), std::fs::read(file_a(&base)).unwrap());
}

/// For the same files, store state, table and header fields, restores and commits issue the same
/// operations (operation, path, offset, length, bytes written, in order) through `FsStorage` and
/// through an in-memory storage, and leave the same bytes.
// @spec NC-CORE-STATE-066, NC-CORE-STATE-075
#[test]
fn restore_and_commit_issue_the_same_operations_through_every_storage() {
    let dir = tmpdir("seam-same");
    let base = dir.join("sp");
    let (_, fs_ctl) = Recording::new(FsStorage);
    let mk_fs = || Recording { inner: FsStorage, ctl: fs_ctl.clone() };
    let stale_fs = || std::fs::write(tmp_of(&file_b(&base)), b"partial").unwrap();
    let (fs_marks, _) = scenario(&mk_fs, &fs_ctl, &base, &stale_fs);

    let mem = MemStorage::default();
    let (_, mem_ctl) = Recording::new(mem.clone());
    let mk_mem = || Recording { inner: mem.clone(), ctl: mem_ctl.clone() };
    let stale_mem = || {
        mem.files.lock().unwrap().insert(tmp_of(&file_b(&base)), b"partial".to_vec());
    };
    let (mem_marks, _) = scenario(&mk_mem, &mem_ctl, &base, &stale_mem);

    let (fs_log, mem_log) = (&fs_ctl.lock().unwrap().log, &mem_ctl.lock().unwrap().log);
    assert_eq!(fs_marks, mem_marks);
    let names = ["fresh-start restore", "commit 1", "commit 2", "commit 3", "commit 4", "restore", "commit 5", "commit 6"];
    for (i, what) in names.iter().enumerate() {
        let (lo, hi) = (fs_marks[i], fs_marks[i + 1]);
        assert!(fs_log[lo..hi] == mem_log[lo..hi], "{what}: the operation sequences differ");
    }
    assert!(fs_log[fs_marks[5]..fs_marks[6]].iter().any(|op| matches!(op, Op::ReadAt(..))), "the restore reads both files");
    for f in [file_a(&base), file_b(&base)] {
        assert_eq!(std::fs::read(&f).unwrap(), mem.files.lock().unwrap()[&f], "{}", f.display());
    }
    // The commit to the file not restored from (unknown content) cuts it, then sets its size.
    let c5 = &fs_log[fs_marks[6]..fs_marks[7]];
    let lens: Vec<u64> = c5.iter().filter_map(|op| if let Op::SetLen(_, n) = op { Some(*n) } else { None }).collect();
    assert_eq!(lens, vec![0, nc_core::savepoint::file_size(SLOTS)]);
}

/// The strace binary, when installed (AGENTS.md, Environment).
fn strace() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let candidates = std::env::var_os("PATH").into_iter().flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).chain([home.join("micromamba/envs/nc-tools/bin")]);
    candidates.map(|d| d.join("strace")).find(|p| p.is_file())
}

/// One call of every `FsStorage` operation on files in `dir`, in a fixed order.
fn exercise_fs_storage(dir: &Path) {
    let mut s = FsStorage;
    let (f, g) = (dir.join("f"), dir.join("g"));
    let mut w = s.open(&f, OpenMode::CreateTruncate).unwrap();
    s.set_len(&mut w, 8192).unwrap();
    s.write_at(&mut w, 4096, b"payload").unwrap();
    s.start_writeback(&mut w).unwrap();
    s.sync_data(&mut w).unwrap();
    drop(w);
    let mut rw = s.open(&f, OpenMode::ReadWrite).unwrap();
    assert_eq!(s.len(&mut rw).unwrap(), 8192);
    drop(rw);
    let mut r = s.open(&f, OpenMode::Read).unwrap();
    let mut buf = [0u8; 7];
    s.read_at(&mut r, 4096, &mut buf).unwrap();
    assert_eq!(&buf, b"payload");
    drop(r);
    assert!(s.exists(&f).unwrap());
    s.rename(&f, &g).unwrap();
    s.sync_dir(dir).unwrap();
    s.remove(&g).unwrap();
}

/// `FsStorage` implements each operation with the system call of state-design §9: checked by the
/// operations' observable semantics and, where strace is installed, by tracing them.
// @spec NC-CORE-STATE-065
#[test]
fn fs_storage_issues_the_system_call_named_for_each_operation() {
    if let Some(d) = std::env::var_os("NC_FS_STORAGE_CHILD") {
        exercise_fs_storage(Path::new(&d));
        return;
    }
    let dir = tmpdir("fs-storage");
    let mut s = FsStorage;
    let missing = dir.join("missing");
    for mode in [OpenMode::Read, OpenMode::ReadWrite] {
        assert_eq!(s.open(&missing, mode).err().map(|e| e.kind()), Some(ErrorKind::NotFound), "{mode:?}");
    }
    assert_eq!(s.remove(&missing).err().map(|e| e.kind()), Some(ErrorKind::NotFound));
    assert!(!s.exists(&missing).unwrap());
    std::os::unix::fs::symlink(dir.join("nowhere"), dir.join("dangling")).unwrap();
    assert!(s.exists(&dir.join("dangling")).unwrap(), "exists is lstat: a dangling link exists");
    // CreateTruncate is O_WRONLY | O_CREAT | O_TRUNC: it cuts an existing file and cannot read.
    let f = dir.join("f");
    std::fs::write(&f, b"old content").unwrap();
    let mut w = s.open(&f, OpenMode::CreateTruncate).unwrap();
    assert_eq!(s.len(&mut w).unwrap(), 0);
    assert!(s.read_at(&mut w, 0, &mut [0u8; 1]).is_err(), "write only");
    s.write_at(&mut w, 10, b"abc").unwrap();
    s.set_len(&mut w, 20).unwrap();
    s.sync_data(&mut w).unwrap();
    drop(w);
    assert_eq!(std::fs::read(&f).unwrap(), [&[0u8; 10][..], b"abc", &[0u8; 7]].concat());
    // Read is O_RDONLY; ReadWrite is O_RDWR and does not truncate.
    let mut r = s.open(&f, OpenMode::Read).unwrap();
    assert!(s.write_at(&mut r, 0, b"x").is_err(), "read only");
    assert!(s.set_len(&mut r, 0).is_err(), "read only");
    let mut buf = [0u8; 3];
    s.read_at(&mut r, 10, &mut buf).unwrap();
    assert_eq!(&buf, b"abc");
    assert!(s.read_at(&mut r, 18, &mut [0u8; 4]).is_err(), "read_at reads all of the buffer or fails");
    let mut rw = s.open(&f, OpenMode::ReadWrite).unwrap();
    assert_eq!(s.len(&mut rw).unwrap(), 20);
    s.write_at(&mut rw, 0, b"z").unwrap();
    s.read_at(&mut rw, 0, &mut buf).unwrap();
    assert_eq!(buf[0], b'z');
    s.start_writeback(&mut rw).unwrap();
    drop((r, rw));
    s.rename(&f, &dir.join("g")).unwrap();
    assert!(!f.exists() && dir.join("g").exists());
    s.sync_dir(&dir).unwrap();
    s.sync_dir(Path::new("")).unwrap(); // the current directory
    s.remove(&dir.join("g")).unwrap();
    assert!(!dir.join("g").exists());

    let Some(strace) = strace() else {
        eprintln!("strace unavailable: the system-call trace of FsStorage is not checked");
        return;
    };
    let child = tmpdir("fs-storage-trace");
    let out = child.join("trace.txt");
    let st = std::process::Command::new(strace)
        .args(["-f", "-y", "-o"])
        .arg(&out)
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", "fs_storage_issues_the_system_call_named_for_each_operation", "--test-threads", "1"])
        .env("NC_FS_STORAGE_CHILD", &child)
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(st.success());
    let trace = std::fs::read_to_string(&out).unwrap();
    let lines: Vec<&str> = trace.lines().collect();
    let find = |what: &str, pred: &dyn Fn(&str) -> bool| -> usize { lines.iter().position(|l| pred(l)).unwrap_or_else(|| panic!("{what} not traced:\n{trace}")) };
    let (f, g) = (child.join("f").display().to_string(), child.join("g").display().to_string());
    let (qf, qg, fdf) = (format!("\"{f}\""), format!("\"{g}\""), format!("<{f}>"));
    let i_create = find("open(CreateTruncate)", &|l| l.contains("openat(") && l.contains(&qf) && l.contains("O_WRONLY|O_CREAT|O_TRUNC"));
    let i_rw = find("open(ReadWrite)", &|l| l.contains("openat(") && l.contains(&qf) && l.contains("O_RDWR") && !l.contains("O_CREAT"));
    let i_ro = find("open(Read)", &|l| l.contains("openat(") && l.contains(&qf) && l.contains("O_RDONLY") && !l.contains("O_CREAT"));
    assert!(i_create < i_rw && i_rw < i_ro);
    for (call, what) in [("ftruncate(", "set_len"), ("pwrite64(", "write_at"), ("sync_file_range(", "start_writeback"), ("fdatasync(", "sync_data"), ("pread64(", "read_at")] {
        find(what, &|l| l.contains(call) && l.contains(&fdf));
    }
    find("len (fstat of the open file)", &|l| (l.contains("fstat(") || l.contains("statx(") || l.contains("newfstatat(")) && l.contains(&fdf));
    find("exists (lstat)", &|l| l.contains(&qf) && (l.contains("lstat(") || ((l.contains("statx(") || l.contains("newfstatat(")) && l.contains("AT_SYMLINK_NOFOLLOW"))));
    find("rename", &|l| l.contains("rename") && l.contains(&qf) && l.contains(&qg));
    find("sync_dir (fsync of the directory)", &|l| l.contains("fsync(") && l.contains(&format!("<{}>", child.display())));
    find("remove (unlink)", &|l| l.contains("unlink") && l.contains(&qg));
}

/// The operations of one commit (or restore) between two log marks.
fn ops(ctl: &Arc<Mutex<Control>>) -> usize {
    ctl.lock().unwrap().log.len()
}

/// A store over a recording in-memory storage holding `B.a` (epoch 1) and `B.b` (epoch 2) when
/// `existing`, else nothing; returns the store, its table and the log length after the setup.
fn store_at(mem: &MemStorage, ctl: &Arc<Mutex<Control>>, base: &Path, existing: bool) -> (Store<Recording<MemStorage>>, StateTable, usize) {
    let state = StateTable::new(SLOTS);
    let (mut store, _) = Store::open_with(Recording { inner: mem.clone(), ctl: ctl.clone() }, base, &expect(SLOTS), &state).unwrap();
    if existing {
        for e in 1..=2 {
            let mut bm = touch(&state, e);
            store.merge_barrier(std::slice::from_mut(&mut bm));
            store.commit(&state, &hdr(e)).unwrap();
        }
    }
    let mut bm = touch(&state, 3);
    store.merge_barrier(std::slice::from_mut(&mut bm));
    (store, state, ops(ctl))
}

/// When an operation of a commit fails, the commit issues no further operation and returns
/// `NC-E-IO`; a pipeline whose commit fails returns `NC-E-IO` (exit 74) from `run`.
// @spec NC-CORE-STATE-067
#[test]
fn a_failed_commit_operation_ends_the_commit_with_nc_e_io() {
    let base = tmpdir("commit-fail").join("sp");
    for existing in [false, true] {
        let what = if existing { "in-place commit" } else { "creation commit" };
        let mem = MemStorage::default();
        let (_, ctl) = Recording::new(mem.clone());
        let (mut store, state, at) = store_at(&mem, &ctl, &base, existing);
        store.commit(&state, &hdr(3)).unwrap();
        let n = ops(&ctl) - at;
        assert!(n >= 8, "{what}: {n} operations");
        for k in 0..n {
            let mem = MemStorage::default();
            let (_, ctl) = Recording::new(mem.clone());
            let (mut store, state, at) = store_at(&mem, &ctl, &base, existing);
            ctl.lock().unwrap().fail_at = Some((at + k, ErrorKind::Other));
            let e = store.commit(&state, &hdr(3)).unwrap_err();
            assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74), "{what}, operation {k}");
            assert_eq!(ops(&ctl), at + k + 1, "{what}, operation {k}: no operation after the failing one");
        }
    }
    // Through a pipeline: every operation of its first commit, failed in turn.
    let ingress = [data(1, 1), data(2, 2), checkpoint(1), data(3, 3), checkpoint(2), eos()];
    let clean = run_pipeline("commit-fail-run", &ingress, None).1;
    let first = clean.iter().position(|op| matches!(op, Op::Exists(_))).expect("the first commit tests its target");
    let last = clean.iter().position(|op| matches!(op, Op::SyncDir(_))).expect("the first commit is a creation");
    for k in first..=last {
        let (r, log) = run_pipeline("commit-fail-run", &ingress, Some(k));
        let e = r.unwrap_err();
        assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74), "operation {k} ({:?})", clean[k].name());
        assert_eq!(log.len(), k + 1, "operation {k}: no further operation");
    }
}

/// A store reused after a failed commit treats the failed target's content as unknown: the next
/// commit to it rewrites it in full and leaves the exact image.
// @spec NC-CORE-STATE-068
#[test]
fn a_store_reused_after_a_failed_commit_rewrites_the_target_in_full() {
    let base = tmpdir("commit-retry").join("sp");
    for existing in [false, true] {
        let what = if existing { "in-place commit" } else { "creation commit" };
        let n = {
            let mem = MemStorage::default();
            let (_, ctl) = Recording::new(mem.clone());
            let (mut store, state, at) = store_at(&mem, &ctl, &base, existing);
            store.commit(&state, &hdr(3)).unwrap();
            ops(&ctl) - at
        };
        assert!(n >= 8, "{what}: {n} operations");
        for k in 0..n {
            let mem = MemStorage::default();
            let (_, ctl) = Recording::new(mem.clone());
            let (mut store, state, at) = store_at(&mem, &ctl, &base, existing);
            ctl.lock().unwrap().fail_at = Some((at + k, ErrorKind::Other));
            store.commit(&state, &hdr(3)).unwrap_err();
            ctl.lock().unwrap().fail_at = None;
            let target = file_a(&base);
            let target_exists = mem.files.lock().unwrap().contains_key(&target);
            let stats = store.commit(&state, &hdr(3)).unwrap();
            assert_eq!(stats.slot_pages_written, page_count(SLOTS), "{what}, failed at {k}: every page is rewritten");
            if target_exists {
                assert!(stats.truncated && !stats.created, "{what}, failed at {k}: the target is cut and rewritten in place");
            } else {
                assert!(stats.created, "{what}, failed at {k}: the absent target is created");
            }
            assert_eq!(mem.files.lock().unwrap()[&target], image(&state, profile::ACCOUNT, &hdr(3)), "{what}, failed at {k}");
        }
    }
}

/// A restore operation that fails with an error other than not-found is `NC-E-IO`, never a reason
/// to treat a file as invalid or absent; not-found means absent.
// @spec NC-CORE-STATE-074
#[test]
fn a_failed_restore_operation_is_an_io_error() {
    let base = tmpdir("restore-fail").join("sp");
    let setup = || {
        let mem = MemStorage::default();
        let (_, ctl) = Recording::new(mem.clone());
        let (mut store, state, _) = store_at(&mem, &ctl, &base, true);
        store.commit(&state, &hdr(3)).unwrap(); // B.a = 3, B.b = 2
        mem.files.lock().unwrap().insert(tmp_of(&file_b(&base)), b"partial".to_vec());
        let (_, ctl) = Recording::new(mem.clone());
        (mem, ctl)
    };
    let (mem, ctl) = setup();
    let (_, r) = Store::open_with(Recording { inner: mem, ctl: ctl.clone() }, &base, &expect(SLOTS), &StateTable::new(SLOTS)).unwrap();
    assert_eq!(r.unwrap().header.epoch_id, 3);
    let clean: Vec<Op> = ctl.lock().unwrap().log.clone();
    let names: Vec<&str> = clean.iter().map(Op::name).collect();
    assert_eq!(names, ["remove", "remove", "open", "len", "read_at", "open", "len", "read_at"], "{clean:?}");
    for k in 0..clean.len() {
        for kind in [ErrorKind::PermissionDenied, ErrorKind::Other, ErrorKind::UnexpectedEof] {
            let (mem, ctl) = setup();
            ctl.lock().unwrap().fail_at = Some((k, kind));
            let e = Store::open_with(Recording { inner: mem, ctl }, &base, &expect(SLOTS), &StateTable::new(SLOTS)).err().unwrap_or_else(|| panic!("{:?} failing with {kind:?} was ignored", clean[k]));
            assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74), "{:?} failing with {kind:?}", clean[k]);
        }
    }
    // Not-found: a stale .tmp that is already gone, or a savepoint file that is absent.
    for (k, want) in [(0usize, 3u64), (1, 3), (2, 2)] {
        let (mem, ctl) = setup();
        ctl.lock().unwrap().fail_at = Some((k, ErrorKind::NotFound));
        let (_, r) = Store::open_with(Recording { inner: mem, ctl }, &base, &expect(SLOTS), &StateTable::new(SLOTS)).unwrap();
        assert_eq!(r.unwrap().header.epoch_id, want, "{:?} not found", clean[k]);
    }
}

/// Operator 0: counts records into `tx_count` and emits them.
struct Tally;
impl Operator for Tally {
    fn info(&self) -> OpInfo {
        OpInfo { name: "tally", abi_version: NC_ABI_VERSION, layout_id: layout::FRAUD_AUTH, profile_id: profile::ACCOUNT, owned_slot_bytes: 0xFF00, owned_scratch_bytes: 1, algebra: Algebra::default() }
    }
    fn apply(&mut self, _c: &OpCtx, _r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
        let a = s.account();
        a.set_tx_count(a.tx_count() + 1);
        EMIT
    }
}

/// Runs a one-operator pipeline over `ingress` with a recording in-memory storage, failing
/// operation `fail` when given; returns the result and the storage log.
fn run_pipeline(name: &str, ingress: &[WireRecord], fail: Option<usize>) -> (Result<nc_core::pipeline::RunReport, NcError>, Vec<Op>) {
    let d = tmpdir(name);
    write_records(&d.join("in.bin"), ingress);
    let (rec, ctl) = Recording::new(MemStorage::default());
    ctl.lock().unwrap().fail_at = fail.map(|k| (k, ErrorKind::Other));
    let r = Pipeline::builder()
        .source(FileSource::open(&d.join("in.bin")).unwrap())
        .sink(FileSink::open(&d.join("out.bin")).unwrap())
        .dlq(FileSink::open(&d.join("dlq.bin")).unwrap())
        .savepoint(d.join("sp"))
        .storage(rec)
        .operators(vec![Box::new(Tally)])
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .build()
        .and_then(Pipeline::run);
    let log = ctl.lock().unwrap().log.clone();
    (r, log)
}

fn pipeline(d: &Path, storage: Option<Recording<MemStorage>>) -> Result<nc_core::pipeline::RunReport, NcError> {
    let mut b = Pipeline::builder()
        .source(FileSource::open(&d.join("in.bin")).unwrap())
        .sink(FileSink::open(&d.join("out.bin")).unwrap())
        .dlq(FileSink::open(&d.join("dlq.bin")).unwrap())
        .savepoint(d.join("sp"))
        .operators(vec![Box::new(Tally)])
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS);
    if let Some(s) = storage {
        b = b.storage(s);
    }
    b.build().and_then(Pipeline::run)
}

/// With `PipelineBuilder::storage`, restore and every commit of the run go through that storage
/// and nothing reaches the file system under the savepoint base.
// @spec NC-CORE-RT-080
#[test]
fn a_pipeline_storage_carries_every_savepoint_operation_of_the_run() {
    let d = tmpdir("pipeline-storage");
    write_records(&d.join("in.bin"), &[data(1, 1), checkpoint(1), data(2, 2), checkpoint(2), data(3, 3), checkpoint(3), eos()]);
    let mem = MemStorage::default();
    let (_, ctl) = Recording::new(mem.clone());
    mem.files.lock().unwrap().insert(tmp_of(&file_a(&d.join("sp"))), b"stale".to_vec());
    let rep = pipeline(&d, Some(Recording { inner: mem.clone(), ctl: ctl.clone() })).unwrap();
    assert_eq!(rep.epochs_committed, 3);
    let on_disk = |d: &Path| sp_files(&d.join("sp")).iter().filter(|p| p.exists()).count();
    assert_eq!(on_disk(&d), 0, "no savepoint file on the file system");
    let files = mem.files.lock().unwrap().clone();
    assert_eq!(files.len(), 2);
    assert_eq!(validate_bytes(&files[&file_a(&d.join("sp"))]).unwrap().epoch_id, 3);
    assert_eq!(validate_bytes(&files[&file_b(&d.join("sp"))]).unwrap().epoch_id, 2);
    let log = ctl.lock().unwrap().log.clone();
    assert_eq!((log[0].name(), log[1].name()), ("remove", "remove"), "the restore runs through the storage: {log:?}");
    // A second run restores epoch 3 through the storage.
    write_records(&d.join("in.bin"), &[data(1, 1), checkpoint(1), data(2, 2), checkpoint(2), data(3, 3), checkpoint(3), data(4, 4), checkpoint(4), eos()]);
    let rep = pipeline(&d, Some(Recording { inner: mem.clone(), ctl: ctl.clone() })).unwrap();
    assert_eq!((rep.records_in, rep.last_epoch), (3, 4));
    assert_eq!(on_disk(&d), 0);
    assert_eq!(validate_bytes(&mem.files.lock().unwrap()[&file_b(&d.join("sp"))]).unwrap().epoch_id, 4);
}

/// Without `PipelineBuilder::storage` the pipeline's store uses `FsStorage`.
// @spec NC-CORE-RT-081
#[test]
fn a_pipeline_without_a_storage_uses_fs_storage() {
    let d = tmpdir("pipeline-fs");
    write_records(&d.join("in.bin"), &[data(1, 1), checkpoint(1), data(2, 2), checkpoint(2), eos()]);
    pipeline(&d, None).unwrap();
    assert_eq!(read_header(&file_a(&d.join("sp"))).epoch_id, 1);
    assert_eq!(read_header(&file_b(&d.join("sp"))).epoch_id, 2);
    // The same run through an in-memory storage commits the same bytes.
    let d2 = tmpdir("pipeline-mem");
    write_records(&d2.join("in.bin"), &[data(1, 1), checkpoint(1), data(2, 2), checkpoint(2), eos()]);
    let mem = MemStorage::default();
    let (_, ctl) = Recording::new(mem.clone());
    pipeline(&d2, Some(Recording { inner: mem.clone(), ctl })).unwrap();
    assert_eq!(std::fs::read(file_b(&d.join("sp"))).unwrap(), mem.files.lock().unwrap()[&file_b(&d2.join("sp"))]);
}
