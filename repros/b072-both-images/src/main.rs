// A kill between a commit's header write and its last fdatasync, a restart, then a power cut in the restart's first commit.
use nc_core::savepoint::*;
use nc_core::state::StateTable;
use std::{cell::RefCell, collections::BTreeMap, io, path::{Path, PathBuf}, rc::Rc};
#[derive(Default)]
struct Disk { seen: BTreeMap<PathBuf, Vec<u8>>, durable: BTreeMap<PathBuf, Vec<u8>>, ops: Vec<String>, stop_after: Option<usize>, dead: bool }
#[derive(Clone, Default)]
struct Fs(Rc<RefCell<Disk>>);
impl Fs {
    fn op<T>(&self, name: &str, f: impl FnOnce(&mut Disk) -> io::Result<T>) -> io::Result<T> {
        let mut d = self.0.borrow_mut();
        if d.dead { return Err(io::Error::other("dead")); }
        let n = d.ops.len();
        d.ops.push(name.into());
        let r = f(&mut d);
        if d.stop_after == Some(n) { d.dead = true; return Err(io::Error::other("dead")); }
        r
    }
    fn arm(&self, k: Option<usize>) { let mut d = self.0.borrow_mut(); d.ops.clear(); d.stop_after = k; d.dead = false; }
}
fn nf() -> io::Error { io::ErrorKind::NotFound.into() }
impl Storage for Fs {
    type File = PathBuf;
    fn open(&mut self, p: &Path, m: OpenMode) -> io::Result<PathBuf> { self.op("open", |d| { if m == OpenMode::CreateTruncate { d.seen.insert(p.into(), vec![]); } d.seen.get(p).map(|_| p.to_path_buf()).ok_or_else(nf) }) }
    fn exists(&mut self, p: &Path) -> io::Result<bool> { self.op("exists", |d| Ok(d.seen.contains_key(p))) }
    fn len(&mut self, f: &mut PathBuf) -> io::Result<u64> { self.op("len", |d| Ok(d.seen[f].len() as u64)) }
    fn set_len(&mut self, f: &mut PathBuf, n: u64) -> io::Result<()> { self.op("set_len", |d| Ok(d.seen.get_mut(f).unwrap().resize(n as usize, 0))) }
    fn write_at(&mut self, f: &mut PathBuf, o: u64, b: &[u8]) -> io::Result<()> { self.op(if o == 0 { "header" } else { "write_at" }, |d| Ok(d.seen.get_mut(f).unwrap()[o as usize..o as usize + b.len()].copy_from_slice(b))) }
    fn read_at(&mut self, f: &mut PathBuf, o: u64, b: &mut [u8]) -> io::Result<()> { self.op("read_at", |d| Ok(b.copy_from_slice(&d.seen[f][o as usize..o as usize + b.len()]))) }
    fn sync_data(&mut self, f: &mut PathBuf) -> io::Result<()> { self.op("sync_data", |d| { let c = d.seen[f].clone(); d.durable.insert(f.clone(), c); Ok(()) }) }
    fn rename(&mut self, a: &Path, b: &Path) -> io::Result<()> { self.op("rename", |d| { for m in [&mut d.seen, &mut d.durable] { if let Some(c) = m.remove(a) { m.insert(b.into(), c); } } Ok(()) }) }
    fn sync_dir(&mut self, _: &Path) -> io::Result<()> { self.op("sync_dir", |_| Ok(())) }
    fn remove(&mut self, p: &Path) -> io::Result<()> { self.op("remove", |d| { d.durable.remove(p); d.seen.remove(p).map(|_| ()).ok_or_else(nf) }) }
}
const N: u64 = 3000;
type Life = (Store<Fs>, StateTable, Option<u64>);
fn open(fs: &Fs) -> Result<Life, String> {
    let t = StateTable::new(N);
    Store::open_with(fs.clone(), Path::new("sp"), &Expect { slot_count: N, profile_id: 1 }, &t).map(|(s, r)| (s, t, r.map(|r| r.header.epoch_id))).map_err(|e| format!("{} {}", e.code, e.detail))
}
fn commit(l: &mut Life, e: u64) -> bool {
    for d in 0..N as u32 { l.1.write_slot(d, &[e as u8; 64]); }
    l.1.mark_all_dirty();
    l.0.commit(&l.1, &CommitHeader { epoch_id: e, ingress_record_offset: e, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: e, slab_write_offset: 0 }).is_ok()
}
fn main() {
    let run = |kill: bool, cut: usize| {
        let fs = Fs::default();
        let mut l = open(&fs).unwrap();
        for e in 1..=4 { assert!(commit(&mut l, e)); }
        fs.arm(None);
        if kill {
            // the header write is the operation before the last sync_data
            let probe = Fs::default(); let mut p = open(&probe).unwrap(); for e in 1..=4 { commit(&mut p, e); } probe.arm(None); commit(&mut p, 5);
            let k = probe.0.borrow().ops.iter().rposition(|o| o == "header").unwrap();
            fs.arm(Some(k));
            assert!(!commit(&mut l, 5));
        } else { assert!(commit(&mut l, 5)); }
        fs.arm(None);                      // the process is gone; the page cache is not
        let mut l = open(&fs).unwrap();
        assert_eq!(l.2, Some(5));
        fs.arm(Some(cut));
        let done = commit(&mut l, 6);
        let last = fs.0.borrow().ops.last().unwrap().clone();
        fs.arm(None);
        { let mut d = fs.0.borrow_mut(); d.seen = d.durable.clone(); } // the power cut
        (done, last, open(&fs).map(|l| l.2))
    };
    for kill in [false, true] { for cut in 0..12 {
        let (done, last, r) = run(kill, cut);
        println!("killed after header write of 5: {kill}; power cut after op {cut} ({last}) of commit 6, finished {done}: restart {r:?}");
        if done { break; }
    } }
}
