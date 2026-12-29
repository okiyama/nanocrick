//! A storage in memory that loses what no sync covered (state-design §5.1), and an adapter that
//! turns the store above it into a defective one (§5.2).
#![allow(dead_code)]
use nc_core::savepoint::{OpenMode, Storage};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

const PAGE: usize = 4096;

/// Pages by number: equal bytes have equal numbers, so a file is a short list and two disks are
/// compared without looking at their bytes. Page 0 is all zero.
#[derive(Default)]
struct Pages {
    ids: HashMap<Vec<u8>, u32>,
    bytes: Vec<Vec<u8>>,
}

fn pages() -> &'static Mutex<Pages> {
    static P: OnceLock<Mutex<Pages>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(Pages { ids: HashMap::from([(vec![0; PAGE], 0)]), bytes: vec![vec![0; PAGE]] }))
}

fn page_id(bytes: &[u8]) -> u32 {
    let mut p = pages().lock().unwrap();
    if let Some(&id) = p.ids.get(bytes) {
        return id;
    }
    let id = p.bytes.len() as u32;
    p.bytes.push(bytes.to_vec());
    p.ids.insert(bytes.to_vec(), id);
    id
}

/// One file: what programs see, what the device holds, and where a later sync has work to do.
#[derive(Clone, Default)]
struct Inode {
    seen: Vec<u32>,
    device: Vec<u32>,
    dirty: BTreeSet<usize>,
    len_dirty: bool,
}

impl Inode {
    fn resize(&mut self, n: usize) {
        self.dirty.retain(|&p| p < n);
        self.dirty.extend(self.seen.len()..n);
        self.seen.resize(n, 0);
        self.len_dirty = true;
    }
    fn write_back(&mut self, p: usize) {
        if self.device.len() <= p {
            self.device.resize(p + 1, 0);
        }
        self.device[p] = self.seen[p];
    }
}

/// A change of the directory that no directory sync has covered.
#[derive(Clone)]
enum Name {
    Create(PathBuf, usize),
    Rename(PathBuf, PathBuf, usize),
    Remove(PathBuf),
}

impl Name {
    fn apply(&self, names: &mut BTreeMap<PathBuf, usize>) {
        match self {
            Name::Create(p, i) => drop(names.insert(p.clone(), *i)),
            Name::Rename(from, to, i) => {
                names.remove(from);
                names.insert(to.clone(), *i);
            }
            Name::Remove(p) => drop(names.remove(p)),
        }
    }
}

/// What a power cut keeps of the effects no sync covered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Keep {
    Nothing,
    Everything,
    NamesOnly,
    PagesOnly,
    /// Each page, length and name by a draw of its own.
    Seeded(u64),
}

/// The files and the directory at one instant, and the epochs of the commits made so far.
#[derive(Clone, Default)]
pub struct Disk {
    inodes: Vec<Inode>,
    names: BTreeMap<PathBuf, usize>,
    device_names: BTreeMap<PathBuf, usize>,
    pending: Vec<Name>,
    /// The greatest epoch whose commit returned success, and the greatest attempted.
    pub done: u64,
    pub tried: u64,
}

impl Disk {
    /// The disk after a loss of power: what the device held, and what `keep` adds to it.
    pub fn power_cut(&self, keep: Keep) -> Disk {
        let mut d = self.clone();
        let mut x = if let Keep::Seeded(s) = keep { s.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1 } else { 1 };
        let mut kept = |name: bool| match keep {
            Keep::Nothing => false,
            Keep::Everything => true,
            Keep::NamesOnly => name,
            Keep::PagesOnly => !name,
            Keep::Seeded(_) => {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x >> 32) & 1 == 1
            }
        };
        for i in &mut d.inodes {
            if std::mem::take(&mut i.len_dirty) && kept(false) {
                i.device.resize(i.seen.len(), 0);
            }
            for p in std::mem::take(&mut i.dirty) {
                if kept(false) {
                    i.write_back(p);
                }
            }
            i.seen = i.device.clone();
        }
        for n in std::mem::take(&mut d.pending) {
            if kept(true) {
                n.apply(&mut d.device_names);
            }
        }
        d.names = d.device_names.clone();
        d
    }
    /// The disk with `f` applied to the first page of every file, both to what programs see and to
    /// what the device holds.
    pub fn with_first_pages(&self, f: impl Fn(&mut [u8])) -> Disk {
        let mut d = self.clone();
        for first in d.inodes.iter_mut().flat_map(|i| [i.seen.first_mut(), i.device.first_mut()]).flatten() {
            let mut bytes = pages().lock().unwrap().bytes[*first as usize].clone();
            f(&mut bytes);
            *first = page_id(&bytes);
        }
        d
    }
    /// The files by name, as page numbers: equal for equal disks.
    pub fn content(&self) -> Vec<(PathBuf, Vec<u32>)> {
        self.names.iter().map(|(p, &i)| (p.clone(), self.inodes[i].seen.clone())).collect()
    }
    /// The bytes a program sees at `path`.
    pub fn bytes(&self, path: &Path) -> Option<Vec<u8>> {
        let i = *self.names.get(path)?;
        let p = pages().lock().unwrap();
        Some(self.inodes[i].seen.iter().flat_map(|&id| p.bytes[id as usize].clone()).collect())
    }
}

/// The state behind a `Lossy` storage.
#[derive(Default)]
pub struct Machine {
    pub disk: Disk,
    /// Operations of this life, by name.
    pub ops: Vec<&'static str>,
    /// The operation of this index returns an error.
    pub fail_at: Option<usize>,
    /// What a failing `sync_data` wrote before it failed: every second dirty page, or nothing.
    pub fail_halfway: bool,
    /// The disk after every operation.
    pub after: Vec<Disk>,
}

/// The storage of state-design §5.1. A clone is another handle on the same machine.
#[derive(Clone, Default)]
pub struct Lossy(pub Arc<Mutex<Machine>>);

impl Lossy {
    /// A machine started on `disk`, whose operation `fail_at` returns an error.
    pub fn on(disk: Disk, fail_at: Option<usize>) -> Lossy {
        Lossy(Arc::new(Mutex::new(Machine { disk, fail_at, ..Machine::default() })))
    }
    /// One operation. `f` is told whether it is the failing one, and then whether it fails halfway,
    /// for the operations that leave a trace when they fail; every other one leaves the disk alone.
    fn op<R>(&self, name: &'static str, f: impl FnOnce(&mut Disk, Option<bool>) -> io::Result<R>) -> io::Result<R> {
        let mut m = self.0.lock().unwrap();
        let failing = m.fail_at == Some(m.ops.len());
        let halfway = m.fail_halfway;
        m.ops.push(name);
        let r = if failing {
            if name == "sync_data" {
                let _ = f(&mut m.disk, Some(halfway));
            }
            Err(io::Error::other("injected"))
        } else {
            f(&mut m.disk, None)
        };
        let now = m.disk.clone();
        m.after.push(now);
        r
    }
    fn has(&self, path: &Path) -> bool {
        self.0.lock().unwrap().disk.names.contains_key(path)
    }
}

fn whole_pages(n: usize) -> usize {
    assert_eq!(n % PAGE, 0, "the store writes whole pages");
    n / PAGE
}

impl Storage for Lossy {
    type File = usize;
    fn open(&mut self, path: &Path, mode: OpenMode) -> io::Result<usize> {
        self.op("open", |d, _| match (d.names.get(path).copied(), mode) {
            (Some(i), OpenMode::CreateTruncate) => {
                d.inodes[i].resize(0);
                Ok(i)
            }
            (Some(i), _) => Ok(i),
            (None, OpenMode::CreateTruncate) => {
                let i = d.inodes.len();
                d.inodes.push(Inode::default());
                d.names.insert(path.into(), i);
                d.pending.push(Name::Create(path.into(), i));
                Ok(i)
            }
            (None, _) => Err(ErrorKind::NotFound.into()),
        })
    }
    fn exists(&mut self, path: &Path) -> io::Result<bool> {
        self.op("exists", |d, _| Ok(d.names.contains_key(path)))
    }
    fn len(&mut self, f: &mut usize) -> io::Result<u64> {
        self.op("len", |d, _| Ok((d.inodes[*f].seen.len() * PAGE) as u64))
    }
    fn set_len(&mut self, f: &mut usize, len: u64) -> io::Result<()> {
        self.op("set_len", |d, _| {
            d.inodes[*f].resize(whole_pages(len as usize));
            Ok(())
        })
    }
    fn write_at(&mut self, f: &mut usize, offset: u64, buf: &[u8]) -> io::Result<()> {
        let first = whole_pages(offset as usize);
        let n = whole_pages(buf.len());
        self.op(if offset == 0 { "header" } else { "write_at" }, |d, _| {
            let i = &mut d.inodes[*f];
            if i.seen.len() < first + n {
                i.resize(first + n);
            }
            for (k, page) in buf.chunks(PAGE).enumerate() {
                i.seen[first + k] = page_id(page);
                i.dirty.insert(first + k);
            }
            Ok(())
        })
    }
    fn read_at(&mut self, f: &mut usize, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        assert_eq!(offset, 0, "restore reads a file from its first byte");
        self.op("read_at", |d, _| {
            let p = pages().lock().unwrap();
            for (k, page) in buf.chunks_mut(PAGE).enumerate() {
                page.copy_from_slice(&p.bytes[*d.inodes[*f].seen.get(k).ok_or(ErrorKind::UnexpectedEof)? as usize]);
            }
            Ok(())
        })
    }
    /// A failed one writes nothing, or every second page, and leaves every page counted as clean.
    fn sync_data(&mut self, f: &mut usize) -> io::Result<()> {
        self.op("sync_data", |d, failing| {
            let i = &mut d.inodes[*f];
            let dirty = std::mem::take(&mut i.dirty);
            if std::mem::take(&mut i.len_dirty) && failing.is_none() {
                i.device.resize(i.seen.len(), 0);
            }
            for (k, p) in dirty.into_iter().enumerate() {
                if failing.is_none_or(|halfway| halfway && k % 2 == 1) {
                    i.write_back(p);
                }
            }
            Ok(())
        })
    }
    fn start_writeback(&mut self, _f: &mut usize) -> io::Result<()> {
        self.op("start_writeback", |_, _| Ok(()))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.op("rename", |d, _| {
            let i = d.names.remove(from).ok_or(ErrorKind::NotFound)?;
            d.names.insert(to.into(), i);
            d.pending.push(Name::Rename(from.into(), to.into(), i));
            Ok(())
        })
    }
    /// A failed one leaves the changes to a later one that succeeds.
    fn sync_dir(&mut self, _dir: &Path) -> io::Result<()> {
        self.op("sync_dir", |d, _| {
            for n in std::mem::take(&mut d.pending) {
                n.apply(&mut d.device_names);
            }
            Ok(())
        })
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.op("remove", |d, _| {
            d.names.remove(path).ok_or(ErrorKind::NotFound)?;
            d.pending.push(Name::Remove(path.into()));
            Ok(())
        })
    }
}

/// How a store is made defective (state-design §5.2, *Defective stores*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Defect {
    /// The store as it is.
    None,
    /// The target is cut and rewritten in place, header last.
    InPlace,
    /// The restored image and the directory are synced first, then as `InPlace`.
    SyncThenInPlace,
    /// No directory sync reaches the device.
    NoDirSync,
    /// The target is removed before the rename.
    RemoveFirst,
}

/// A `Lossy` storage under a store whose creation commits it changes. `acted` counts the changes.
#[derive(Clone)]
pub struct Adapter {
    pub inner: Lossy,
    pub defect: Defect,
    pub acted: Arc<Mutex<u32>>,
    redirected: bool,
}

impl Adapter {
    pub fn new(inner: Lossy, defect: Defect, acted: Arc<Mutex<u32>>) -> Adapter {
        Adapter { inner, defect, acted, redirected: false }
    }
    fn act(&self) {
        *self.acted.lock().unwrap() += 1;
    }
}

impl Storage for Adapter {
    type File = usize;
    fn open(&mut self, path: &Path, mode: OpenMode) -> io::Result<usize> {
        let target = path.with_extension("");
        self.redirected = mode == OpenMode::CreateTruncate && matches!(self.defect, Defect::InPlace | Defect::SyncThenInPlace) && self.inner.has(&target);
        if !self.redirected {
            return self.inner.open(path, mode);
        }
        self.act();
        if self.defect == Defect::SyncThenInPlace {
            let other = target.with_extension(if target.extension().unwrap() == "a" { "b" } else { "a" });
            let mut f = self.inner.open(&other, OpenMode::ReadWrite)?;
            self.inner.sync_data(&mut f)?;
            self.inner.sync_dir(Path::new(""))?;
        }
        let mut f = self.inner.open(&target, OpenMode::ReadWrite)?;
        self.inner.set_len(&mut f, 0)?;
        Ok(f)
    }
    fn exists(&mut self, path: &Path) -> io::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut usize) -> io::Result<u64> {
        self.inner.len(f)
    }
    fn set_len(&mut self, f: &mut usize, len: u64) -> io::Result<()> {
        self.inner.set_len(f, len)
    }
    fn write_at(&mut self, f: &mut usize, offset: u64, buf: &[u8]) -> io::Result<()> {
        if self.redirected && offset == 0 {
            self.inner.sync_data(f)?;
        }
        self.inner.write_at(f, offset, buf)
    }
    fn read_at(&mut self, f: &mut usize, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        self.inner.read_at(f, offset, buf)
    }
    fn sync_data(&mut self, f: &mut usize) -> io::Result<()> {
        self.inner.sync_data(f)
    }
    fn start_writeback(&mut self, f: &mut usize) -> io::Result<()> {
        self.inner.start_writeback(f)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        if self.redirected {
            return Ok(());
        }
        if self.defect == Defect::RemoveFirst && self.inner.has(to) {
            self.act();
            self.inner.remove(to)?;
        }
        self.inner.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        if self.defect == Defect::NoDirSync {
            self.act();
            return Ok(());
        }
        if self.redirected {
            return Ok(());
        }
        self.inner.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.inner.remove(path)
    }
}
