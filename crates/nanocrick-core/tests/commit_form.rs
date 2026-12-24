//! Which commits replace their target through `target.tmp` and which write it in place
//! (state-design §5 step 2, §5.1), read from the operations the store issues.
mod common;
use common::storage::*;
use common::*;
use nc_core::nc_abi::{bytemuck, SavepointHeader, NC_SAVEPOINT_LAYOUT_VERSION};
use nc_core::savepoint::{image, validate_bytes, Migrations, OpenMode, Store};
use nc_core::state::{DirtyBitmap, StateTable};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Creation,
    InPlace,
}
use Form::*;

fn base() -> &'static Path {
    Path::new("sp")
}

/// A store over files in memory, its last attempted commit, and every breach of the in-place rule.
struct Life {
    store: Store<Recording<MemStorage>>,
    state: StateTable,
    mem: MemStorage,
    ctl: Arc<Mutex<Control>>,
    last: Option<(PathBuf, bool)>,
    breaches: Vec<String>,
}

impl Life {
    fn open(mem: MemStorage, migrations: &Migrations) -> Life {
        let (storage, ctl) = Recording::new(mem.clone());
        let state = StateTable::new(SLOTS);
        let (store, _) = Store::open_migrating_with(storage, base(), &expect(SLOTS), &state, migrations).unwrap();
        Life { store, state, mem, ctl, last: None, breaches: Vec::new() }
    }
    fn ops(&self) -> usize {
        self.ctl.lock().unwrap().log.len()
    }
    /// Commits epoch `e`, which changes one slot; the operation `fail` of the commit returns an
    /// error. Returns the operations.
    fn commit(&mut self, e: u64, fail: Option<usize>) -> (bool, Vec<Op>) {
        let mut slot = self.state.read_slot(e as u32);
        slot[0] = e as u8;
        self.state.write_slot(e as u32, &slot);
        let mut bm = DirtyBitmap::new(SLOTS);
        bm.mark(e as u32);
        self.store.merge_barrier(std::slice::from_mut(&mut bm));
        let at = self.ops();
        self.ctl.lock().unwrap().fail_at = fail.map(|k| (at + k, ErrorKind::Other));
        let ok = self.store.commit(&self.state, &header(e, e * 10, e, 0)).is_ok();
        let log = self.ctl.lock().unwrap().log[at..].to_vec();
        let Some(Op::Exists(target)) = log.first().cloned() else { panic!("a commit asks first whether its target exists: {log:?}") };
        for op in &log {
            if let Op::Open(p, OpenMode::ReadWrite) | Op::WriteAt(p, ..) | Op::SetLen(p, _) = op {
                let image = *p == file_a(base()) || *p == file_b(base());
                if image && !matches!(&self.last, Some((other, true)) if other != p) {
                    self.breaches.push(format!("epoch {e}: {} on {} after {:?}", op.name(), p.display(), self.last));
                }
            }
        }
        self.last = Some((target, ok));
        (ok, log)
    }
    /// Commits epoch `e` without a failure and returns its form.
    fn form(&mut self, e: u64) -> Form {
        let (ok, log) = self.commit(e, None);
        assert!(ok, "epoch {e}");
        let target = self.last.clone().unwrap().0;
        let bytes = self.mem.files.lock().unwrap()[&target].clone();
        assert_eq!(bytes, image(&self.state, 1, &header(e, e * 10, e, 0)), "epoch {e}: the whole image");
        let on_target: Vec<&str> = log
            .iter()
            .filter(|op| match op {
                Op::Rename(from, to) => *from == target || *to == target,
                Op::Open(p, _) | Op::Exists(p) | Op::Len(p) | Op::SetLen(p, _) | Op::WriteAt(p, ..) | Op::ReadAt(p, ..) | Op::SyncData(p) | Op::StartWriteback(p) | Op::Remove(p) => *p == target,
                Op::SyncDir(_) => false,
            })
            .map(Op::name)
            .collect();
        if on_target == ["exists", "rename"] {
            Creation
        } else {
            assert!(!on_target.contains(&"rename") && !on_target.contains(&"remove"), "epoch {e}: {on_target:?}");
            InPlace
        }
    }
}

/// `B.a` and `B.b` after `epochs` commits of a fresh run.
fn committed(epochs: u64) -> MemStorage {
    let mut l = Life::open(MemStorage::default(), &Migrations::new());
    (1..=epochs).for_each(|e| assert!(l.commit(e, None).0));
    l.mem
}

/// The calls of a creation commit.
const CREATION_OPS: [&str; 9] = ["exists", "open", "set_len", "write_at", "write_at", "write_at", "sync_data", "rename", "sync_dir"];

/// The content of a target is known after a restore from it and after a completed commit to it,
/// until a commit to it fails; every other target is replaced and touched by nothing but
/// `exists` and the `rename`.
// @spec NC-CORE-STATE-021, NC-CORE-STATE-023, NC-CORE-STATE-137
#[test]
fn a_target_of_unknown_content_is_replaced_and_a_known_one_written_in_place() {
    let mut wrong: Vec<String> = Vec::new();
    let mut check = |what: &str, mut l: Life, epochs: std::ops::RangeInclusive<u64>, want: &[Form]| {
        let got: Vec<Form> = epochs.map(|e| l.form(e)).collect();
        if got != want {
            wrong.push(format!("{what}: {got:?}, required {want:?}"));
        }
        wrong.extend(l.breaches.iter().map(|b| format!("{what}: {b}")));
    };
    let none = Migrations::new();
    check("fresh run", Life::open(MemStorage::default(), &none), 1..=5, &[Creation, Creation, InPlace, InPlace, InPlace]);
    check("restored from B.b", Life::open(committed(2), &none), 3..=6, &[Creation, InPlace, InPlace, InPlace]);
    check("restored from B.a", Life::open(committed(3), &none), 4..=6, &[Creation, InPlace, InPlace]);
    check("restored from B.a, no B.b", Life::open(committed(1), &none), 2..=4, &[Creation, InPlace, InPlace]);

    let damaged = committed(2);
    damaged.files.lock().unwrap().get_mut(&file_a(base())).unwrap()[5000] ^= 1;
    check("B.a failed validation at open", Life::open(damaged, &none), 3..=6, &[Creation, InPlace, InPlace, InPlace]);

    let placed = Life::open(MemStorage::default(), &none);
    placed.mem.files.lock().unwrap().insert(file_a(base()), b"not this store's".to_vec());
    check("a file put at B.a after open", placed, 1..=4, &[Creation, Creation, InPlace, InPlace]);

    let old = committed(2);
    for bytes in old.files.lock().unwrap().values_mut() {
        let mut h: SavepointHeader = bytemuck::pod_read_unaligned(&bytes[..128]);
        h.layout_version = NC_SAVEPOINT_LAYOUT_VERSION - 1;
        h.header_crc32 = oracle_crc32(&bytemuck::bytes_of(&h)[..124]);
        bytes[..128].copy_from_slice(bytemuck::bytes_of(&h));
    }
    let step = Migrations::new().step(NC_SAVEPOINT_LAYOUT_VERSION - 1, |s| *s);
    check("a migrating restore", Life::open(old, &step), 3..=6, &[Creation, Creation, InPlace, InPlace]);

    // A failed commit, whatever operation failed, makes its target unknown until one completes.
    for restored in [false, true] {
        let start = || if restored { Life::open(committed(2), &none) } else { let mut l = Life::open(MemStorage::default(), &none); (1..=2).for_each(|e| assert!(l.commit(e, None).0)); l };
        let n = start().commit(3, None).1.len();
        for k in 0..n {
            let mut l = start();
            assert!(!l.commit(3, Some(k)).0);
            check(&format!("commit 3 failed at operation {k}, restored {restored}"), l, 3..=6, &[Creation, InPlace, InPlace, InPlace]);
        }
    }
    assert!(wrong.is_empty(), "{} breaches:\n{}", wrong.len(), wrong.join("\n"));
}

/// A creation commit that fails, its `rename` included, leaves `B.a` and `B.b` as they were.
// @spec NC-CORE-STATE-139
#[test]
fn a_creation_commit_that_fails_up_to_its_rename_leaves_both_images_as_they_were() {
    let images = |m: &MemStorage| -> BTreeMap<PathBuf, Vec<u8>> { m.files.lock().unwrap().iter().filter(|(p, _)| **p == file_a(base()) || **p == file_b(base())).map(|(p, b)| (p.clone(), b.clone())).collect() };
    for epochs in 0..=3 {
        for k in 0..=7 {
            let mut l = Life::open(committed(epochs), &Migrations::new());
            let before = images(&l.mem);
            let (ok, log) = l.commit(epochs + 1, Some(k));
            let names: Vec<&str> = log.iter().map(Op::name).collect();
            assert!(!ok && names == CREATION_OPS[..=k], "{epochs} epochs restored, operation {k} failed: {names:?}");
            assert!(images(&l.mem) == before, "{epochs} epochs restored, {} failed: an image changed", names[k]);
            assert!(before.values().all(|b| validate_bytes(b).is_ok()));
        }
    }
}
