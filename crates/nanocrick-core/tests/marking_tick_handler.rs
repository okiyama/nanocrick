//! The two kinds of tick handler (runtime-design §4 TICK): which pages each leaves dirty, seen in
//! the bitmap a `MarkingTable` marks and in the writes a commit makes through its `Storage`.
mod common;
use common::storage::*;
use common::*;
use nc_core::nc_abi::{layout, profile, status, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::*;
use nc_core::savepoint::validate_bytes;
use nc_core::state::{page_count, DirtyBitmap, StateTable};
use nc_core::NcError;
use std::collections::BTreeSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

// ------------------------------------------------------------------------------------ the view

/// The marked pages of a bitmap, any bit past the last page included.
fn pages(bm: &DirtyBitmap) -> BTreeSet<u64> {
    let bit = |w: usize, b: u64| (bm.words()[w] >> b & 1 == 1).then_some(w as u64 * 64 + b);
    (0..bm.words().len()).flat_map(|w| (0..64).filter_map(move |b| bit(w, b))).collect()
}

/// Runs `f` on a view of `table` and returns the pages it marked.
fn marked(table: &StateTable, f: impl FnOnce(&MarkingTable<'_>)) -> BTreeSet<u64> {
    let mut bm = DirtyBitmap::new(table.slot_count());
    f(&MarkingTable::new(table, &mut bm));
    pages(&bm)
}

fn set<const N: usize>(p: [u64; N]) -> BTreeSet<u64> {
    p.into()
}

/// A table whose slot `d` holds `d + 1` in every eighth byte.
fn table() -> StateTable {
    let t = StateTable::new(SLOTS);
    for d in 0..SLOTS as u32 {
        t.write_slot(d, &filled(d));
    }
    t
}

fn filled(d: u32) -> [u8; 64] {
    let mut s = [0u8; 64];
    s.chunks_mut(8).for_each(|c| c.copy_from_slice(&(d as u64 + 1).to_le_bytes()));
    s
}

// @spec NC-CORE-RT-088, NC-CORE-RT-097
#[test]
fn taking_a_slot_marks_its_page_whether_or_not_a_byte_changes() {
    let t = table();
    let got = marked(&t, |m| {
        let s = m.slot(130);
        assert_eq!((s.owned(), s.get_u64(0), s.get_u64(56)), (u64::MAX, 131, 131), "slot 130, every byte owned");
    });
    assert_eq!(got, set([2]), "a slot taken and left alone");
    let got = marked(&t, |m| {
        m.slot(64).set_u64(0, 7);
        m.slot(SLOTS as u32 - 1).set_u8(63, 9);
    });
    assert_eq!(got, set([1, page_count(SLOTS) - 1]));
    assert_eq!((t.read_slot(64)[0], t.read_slot(SLOTS as u32 - 1)[63]), (7, 9));
}

// @spec NC-CORE-RT-089
#[test]
fn write_slot_writes_the_slot_and_marks_its_page_also_with_the_same_bytes() {
    let t = table();
    let got = marked(&t, |m| m.write_slot(200, &[5; 64]));
    assert_eq!(t.read_slot(200), [5; 64]);
    assert_eq!((t.read_slot(199), t.read_slot(201)), (filled(199), filled(201)));
    assert_eq!(got, set([3]));
    assert_eq!(marked(&t, |m| m.write_slot(200, &[5; 64])), set([3]), "the bytes were there before");
}

// @spec NC-CORE-RT-090, NC-CORE-RT-100
#[test]
fn load_replaces_the_table_and_marks_every_page_and_no_bit_beyond() {
    let t = table();
    let bytes = vec![3u8; SLOTS as usize * 64];
    let got = marked(&t, |m| m.load(&bytes));
    let by_table = StateTable::new(SLOTS);
    by_table.load(&bytes);
    assert!(t.as_bytes() == by_table.as_bytes(), "slots and zero tail as StateTable::load leaves them");
    assert_eq!(got, (0..page_count(SLOTS)).collect());
    for wrong in [0, 64, bytes.len() - 1, bytes.len() + 64] {
        let t = table();
        let r = catch_unwind(AssertUnwindSafe(|| marked(&t, |m| m.load(&vec![1; wrong]))));
        assert!(r.is_err(), "{wrong} bytes");
        assert!(t.as_bytes() == table().as_bytes(), "{wrong} bytes: the table is unchanged");
    }
}

// @spec NC-CORE-RT-091, NC-CORE-RT-097
#[test]
fn reading_returns_the_slots_bytes_and_marks_nothing() {
    let t = table();
    let got = marked(&t, |m| {
        assert_eq!(m.slot_count(), SLOTS);
        for d in 0..SLOTS as u32 {
            assert_eq!(m.read_slot(d), filled(d));
        }
        m.slot(700);
    });
    assert_eq!(got, set([10]), "the one slot taken for writing, and none of the 3000 read");
}

// @spec NC-CORE-RT-092
#[test]
fn a_domain_id_past_the_table_panics_and_marks_nothing() {
    let t = table();
    let past = SLOTS as u32;
    let calls: [(&str, fn(&MarkingTable<'_>, u32)); 3] = [
        ("slot", |m, d| {
            m.slot(d);
        }),
        ("write_slot", |m, d| m.write_slot(d, &[1; 64])),
        ("read_slot", |m, d| {
            m.read_slot(d);
        }),
    ];
    for (name, call) in calls {
        for d in [past, past + 1000, u32::MAX] {
            let got = marked(&t, |m| {
                assert!(catch_unwind(AssertUnwindSafe(|| call(m, d))).is_err(), "{name}({d})");
                m.slot(0);
            });
            assert_eq!(got, set([0]), "{name}({d})");
        }
    }
    assert!(t.as_bytes() == table().as_bytes());
}

/// Every way to a writable byte, in one handler's worth of calls: the pages that differ afterwards
/// are among the pages marked.
// @spec NC-CORE-RT-087
#[test]
fn every_page_that_changed_is_marked() {
    let ways: [(&str, fn(&MarkingTable<'_>, u32)); 7] = [
        ("setter", |m, d| m.slot(d).set_u8(17, 0xA5)),
        ("masked setter", |m, d| m.slot(d).with_owned(0xFF).set_u64(0, 0xA5)),
        ("store", |m, d| m.slot(d).store(&[0xA5u8; 64])),
        ("update", |m, d| m.slot(d).update(|v: &mut [u8; 64]| v[40] = 0xA5)),
        ("account", |m, d| m.slot(d).account().set_tx_count(0xA5A5)),
        ("write_slot", |m, d| m.write_slot(d, &[0xA5; 64])),
        ("load", |m, d| {
            let mut all: Vec<u8> = (0..m.slot_count() as u32).flat_map(|d| m.read_slot(d)).collect();
            all[d as usize * 64] ^= 0xA5;
            m.load(&all)
        }),
    ];
    for (name, way) in ways {
        for d in [0u32, 63, 64, 1500, SLOTS as u32 - 1] {
            let (t, before) = (table(), table());
            let got = marked(&t, |m| way(m, d));
            let changed: BTreeSet<u64> = t.as_bytes().chunks(4096).zip(before.as_bytes().chunks(4096)).enumerate().filter(|(_, (a, b))| a != b).map(|(p, _)| p as u64).collect();
            assert_eq!(changed, set([d as u64 >> 6]), "{name}({d}) changes one page");
            assert!(changed.is_subset(&got), "{name}({d}) changed {changed:?} and marked {got:?}");
        }
    }
}

// @spec NC-CORE-RT-094
#[test]
fn a_bitmap_of_another_page_count_is_refused() {
    let t = StateTable::new(200);
    for slots in [1, 192, 257, 200 * 64] {
        let mut bm = DirtyBitmap::new(slots);
        assert!(catch_unwind(AssertUnwindSafe(|| drop(MarkingTable::new(&t, &mut bm)))).is_err(), "a bitmap for {slots} slots");
    }
    // 193..=256 slots make the same four pages.
    MarkingTable::new(&t, &mut DirtyBitmap::new(256)).slot(199);
}

// @spec NC-CORE-RT-099
#[test]
fn slots_taken_on_the_handlers_thread_are_written_from_scoped_threads() {
    let t = table();
    let got = marked(&t, |m| {
        let slots: Vec<SlotRef<'_>> = [5u32, 500, 1000].iter().map(|&d| m.slot(d)).collect();
        std::thread::scope(|s| slots.iter().for_each(|&slot| drop(s.spawn(move || slot.set_u64(8, 77)))));
    });
    assert_eq!([5, 500, 1000].map(|d| t.read_slot(d)[8]), [77; 3]);
    assert_eq!(got, set([0, 7, 15]));
}

// -------------------------------------------------------------------------------- the pipeline

/// Adds 1 to the first word of the record's slot and emits.
struct Count;

impl Operator for Count {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "mark.count",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: 0xFF,
            owned_scratch_bytes: 1,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        slot.set_u64(0, slot.get_u64(0) + 1);
        EMIT
    }
}

/// Passes every record on, so that the handler does not run on the first stage's thread.
struct Pass;

impl Operator for Pass {
    fn info(&self) -> OpInfo {
        OpInfo { name: "mark.pass", owned_slot_bytes: 0xFF00, owned_scratch_bytes: 1, ..Count.info() }
    }
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        PASS
    }
}

fn tick(t: u64) -> WireRecord {
    control(status::TICK, t)
}

const DIR: &str = "/mark";

/// A pipeline over `recs` whose savepoints live in `mem` and whose sinks live in `dir`.
fn builder(dir: &Path, mem: &MemStorage, recs: &[WireRecord], partition: &[usize]) -> (PipelineBuilder, Arc<Mutex<Control>>) {
    write_records(&dir.join("in.bin"), recs);
    let (rec, ctl) = Recording::new(mem.clone());
    let second = OpInfo { owned_scratch_bytes: 2, ..Count.info() };
    struct Second(OpInfo);
    impl Operator for Second {
        fn info(&self) -> OpInfo {
            self.0.clone()
        }
        fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
            Count.apply(ctx, rec, slot)
        }
    }
    let b = Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(PathBuf::from(DIR).join("sp"))
        .storage(rec)
        .operators(vec![Box::new(Pass), Box::new(Second(second))])
        .partition(partition)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .batch_size(5)
        .ring_capacity(4);
    (b, ctl)
}

/// The slot pages each commit wrote, by path, in order.
fn commits(ctl: &Arc<Mutex<Control>>) -> Vec<(PathBuf, BTreeSet<u64>)> {
    let slot_end = 4096 + page_count(SLOTS) * 4096;
    let (mut out, mut cur) = (Vec::new(), BTreeSet::new());
    for op in &ctl.lock().unwrap().log {
        if let Op::WriteAt(p, off, bytes) = op {
            if *off >= 4096 && *off < slot_end {
                let end = off + bytes.len() as u64;
                assert!(off % 4096 == 0 && end % 4096 == 0 && end <= slot_end, "whole slot pages: {off}..{end}");
                cur.extend((off / 4096 - 1)..(end / 4096 - 1));
            } else if *off == 0 {
                out.push((p.clone(), std::mem::take(&mut cur)));
            }
        }
    }
    out
}

/// Epochs 1..=5; between two checkpoints one record and one TICK (the TICK of interval `e` has id
/// `e`). The record of interval `e` is on page `e`.
fn ingress() -> Vec<WireRecord> {
    let mut v = Vec::new();
    for e in 1..=5u64 {
        v.extend([data(e, 64 * e as u32), tick(e), checkpoint(e)]);
    }
    v.push(eos());
    v
}

const PARTITIONS: [&[usize]; 2] = [&[2], &[1, 1]];

/// The third and later commits write in place: the pages of the records and of the marks since the
/// same file's previous commit, which is two epochs back, and no other page.
// @spec NC-CORE-RT-086, NC-CORE-RT-098
#[test]
fn a_commit_after_a_marking_handler_writes_the_pages_it_took_and_the_records_pages() {
    for part in PARTITIONS {
        let (dir, mem) = (tmpdir("mark-pages"), MemStorage::default());
        let (b, ctl) = builder(&dir, &mem, &ingress(), part);
        // TICK t: writes page 10 + t, takes page 20 + t and changes nothing, reads page 30 + t.
        let h = |t: u64, _ts: u64, m: &MarkingTable<'_>| {
            m.write_slot(64 * (10 + t) as u32, &[t as u8; 64]);
            m.slot(64 * (20 + t) as u32 + 1);
            m.read_slot(64 * (30 + t) as u32 + 2);
        };
        b.marking_tick_handler(h).build().unwrap().run().unwrap();
        let c = commits(&ctl);
        assert_eq!(c.len(), 5);
        for e in 3..=5u64 {
            assert_eq!(c[e as usize - 1].1, set([e - 1, e, 10 + e - 1, 10 + e, 20 + e - 1, 20 + e]), "{part:?}: epoch {e}");
        }
        let files = mem.files.lock().unwrap();
        for f in ["sp.a", "sp.b"] {
            validate_bytes(&files[&PathBuf::from(DIR).join(f)]).unwrap_or_else(|e| panic!("{part:?}: {f}: {e:?}"));
        }
    }
}

// @spec NC-CORE-RT-086, NC-CORE-RT-090
#[test]
fn a_marking_handler_that_loads_the_table_commits_every_page() {
    let (dir, mem) = (tmpdir("mark-load"), MemStorage::default());
    let (b, ctl) = builder(&dir, &mem, &ingress(), &[1, 1]);
    let h = |t: u64, _ts: u64, m: &MarkingTable<'_>| {
        if t == 3 {
            m.load(&vec![9u8; SLOTS as usize * 64]);
        }
    };
    b.marking_tick_handler(h).build().unwrap().run().unwrap();
    let got: Vec<usize> = commits(&ctl).iter().map(|c| c.1.len()).collect();
    let all = page_count(SLOTS) as usize;
    assert_eq!(got[2..], [all, all, 2], "the load of interval 3 reaches both files once");
}

// @spec NC-CORE-RT-085
#[test]
fn a_commit_after_a_tick_handler_writes_every_page_also_when_it_wrote_nothing() {
    for part in PARTITIONS {
        let (dir, mem) = (tmpdir("whole-pages"), MemStorage::default());
        let (b, ctl) = builder(&dir, &mem, &ingress(), part);
        b.tick_handler(|_t: u64, _ts: u64, _s: &StateTable| {}).build().unwrap().run().unwrap();
        for (i, (p, pages)) in commits(&ctl).iter().enumerate() {
            assert_eq!(pages.len() as u64, page_count(SLOTS), "{part:?}: commit {} to {}", i + 1, p.display());
        }
    }
}

/// The same writes through either table, so that one function can be registered as either kind.
trait Write {
    fn put(&self, d: u32, bytes: &[u8; 64]);
    fn get(&self, d: u32) -> [u8; 64];
}
impl Write for StateTable {
    fn put(&self, d: u32, bytes: &[u8; 64]) {
        self.write_slot(d, bytes)
    }
    fn get(&self, d: u32) -> [u8; 64] {
        self.read_slot(d)
    }
}
impl Write for MarkingTable<'_> {
    fn put(&self, d: u32, bytes: &[u8; 64]) {
        self.write_slot(d, bytes)
    }
    fn get(&self, d: u32) -> [u8; 64] {
        self.read_slot(d)
    }
}

fn settle(t: u64, table: &impl Write) {
    let d = (t * 977 % SLOTS) as u32;
    let mut s = table.get(d);
    s[8..16].copy_from_slice(&(t * 31).to_le_bytes());
    table.put(d, &s);
}

/// Everything a run leaves: both savepoint files, egress and DLQ.
type Left = (Vec<(PathBuf, Vec<u8>)>, Vec<u8>, Vec<u8>);

/// Runs to `stop_at`, then on to `then` (each `None`: the end of the stream), over the same files.
fn left(marking: bool, part: &[usize], stops: &[Option<u64>]) -> Left {
    let (dir, mem) = (tmpdir("either"), MemStorage::default());
    for stop in stops {
        let (mut b, _) = builder(&dir, &mem, &ingress(), part);
        if let Some(e) = stop {
            b = b.stop_at_epoch(*e);
        }
        b = match marking {
            true => b.marking_tick_handler(|t: u64, _: u64, m: &MarkingTable<'_>| settle(t, m)),
            false => b.tick_handler(|t: u64, _: u64, s: &StateTable| settle(t, s)),
        };
        b.build().unwrap().run().unwrap();
    }
    let files = mem.files.lock().unwrap().iter().map(|(p, b)| (p.clone(), b.clone())).collect();
    (files, std::fs::read(dir.join("out.bin")).unwrap(), std::fs::read(dir.join("dlq.bin")).unwrap())
}

// @spec NC-CORE-RT-096
#[test]
fn either_kind_of_handler_leaves_the_same_files_after_every_commit_and_after_a_restore() {
    for part in PARTITIONS {
        for e in 1..=5 {
            let stops = [Some(e)];
            assert!(left(true, part, &stops) == left(false, part, &stops), "{part:?}: after epoch {e}");
            let stops = [Some(e), None];
            assert!(e == 5 || left(true, part, &stops) == left(false, part, &stops), "{part:?}: restored at epoch {e}, then to the end");
        }
    }
}

fn usage_of(b: PipelineBuilder) -> Option<&'static str> {
    b.build().err().map(|e: NcError| e.code)
}

// @spec NC-CORE-RT-095
#[test]
fn a_builder_given_a_handler_of_each_kind_is_refused() {
    let (dir, mem) = (tmpdir("mixed"), MemStorage::default());
    let new = || builder(&dir, &mem, &ingress(), &[2]).0;
    let whole = |_: u64, _: u64, _: &StateTable| {};
    let marking = |_: u64, _: u64, _: &MarkingTable<'_>| {};
    assert_eq!(usage_of(new().tick_handler(whole)), None);
    assert_eq!(usage_of(new().marking_tick_handler(marking)), None);
    assert_eq!(usage_of(new().tick_handler(whole).marking_tick_handler(marking)), Some("NC-E-USAGE"));
    assert_eq!(usage_of(new().marking_tick_handler(marking).tick_handler(whole)), Some("NC-E-USAGE"));
}

// @spec NC-CORE-RT-102
#[test]
fn the_last_handler_of_one_kind_is_the_one_called() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let note = |who: &'static str| {
        let calls = calls.clone();
        move || calls.lock().unwrap().push(who)
    };
    let (dir, mem) = (tmpdir("last"), MemStorage::default());
    let recs = [data(1, 1), tick(1), eos()];
    let (a, b) = (note("first whole"), note("last whole"));
    let p = builder(&dir, &mem, &recs, &[2]).0;
    p.tick_handler(move |_: u64, _: u64, _: &StateTable| a()).tick_handler(move |_: u64, _: u64, _: &StateTable| b()).build().unwrap().run().unwrap();
    let (a, b) = (note("first marking"), note("last marking"));
    let dir = tmpdir("last-marking");
    let p = builder(&dir, &mem, &recs, &[2]).0;
    p.marking_tick_handler(move |_: u64, _: u64, _: &MarkingTable<'_>| a()).marking_tick_handler(move |_: u64, _: u64, _: &MarkingTable<'_>| b()).build().unwrap().run().unwrap();
    assert_eq!(*calls.lock().unwrap(), ["last whole", "last marking"]);
}

// @spec NC-CORE-RT-027, NC-CORE-RT-028
#[test]
fn a_marking_handler_runs_at_the_drained_tick_and_its_panic_halts_without_a_commit() {
    for part in PARTITIONS {
        let (dir, mem) = (tmpdir("mark-panic"), MemStorage::default());
        let recs = [data(1, 7), checkpoint(1), data(2, 7), tick(1), data(3, 7), tick(2), data(4, 7), checkpoint(2), eos()];
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let h = move |t: u64, ts: u64, m: &MarkingTable<'_>| {
            log.lock().unwrap().push((t, ts, m.read_slot(7)[0]));
            m.write_slot(2000, &[1; 64]);
            assert!(t < 2, "marking handler test panic");
        };
        let err = builder(&dir, &mem, &recs, part).0.marking_tick_handler(h).build().unwrap().run().expect_err("a handler panic halts the run");
        assert_eq!(*seen.lock().unwrap(), [(1, tick(1).timestamp_ns, 2), (2, tick(2).timestamp_ns, 3)], "{part:?}");
        assert_eq!((err.code, err.exit_code), ("NC-E-INVARIANT", 70), "{part:?}");
        let rep = err.report.expect("counters up to the halt");
        assert_eq!((rep.records_in, rep.epochs_committed, rep.records_dlq), (6, 1, 0), "{part:?}");
        assert!(!mem.files.lock().unwrap().contains_key(&PathBuf::from(DIR).join("sp.b")), "{part:?}: no commit after the halt");
    }
}

/// A `TickHandler` written against `StateTable` alone, as a struct and as a closure.
// @spec NC-CORE-RT-101
#[test]
fn a_tick_handler_takes_the_state_table_and_every_method_of_it() {
    struct Old(Vec<u8>);
    impl TickHandler for Old {
        fn on_tick(&mut self, _tick_id: u64, _timestamp_ns: u64, state: &StateTable) {
            self.0 = state.as_bytes()[..state.slot_count() as usize * 64].to_vec();
            state.slot(1).set_u64(8, 1);
            state.write_slot(2, &state.read_slot(1));
            state.load(&self.0);
            state.mark_all_dirty();
        }
    }
    let (dir, mem) = (tmpdir("old"), MemStorage::default());
    let recs = [data(1, 1), tick(1), eos()];
    builder(&dir, &mem, &recs, &[2]).0.tick_handler(Old(Vec::new())).build().unwrap().run().unwrap();
    let dir = tmpdir("old-closure");
    let boxed: fn(u64, u64, &StateTable) = |_, _, s| s.slot(3).set_u8(9, 1);
    builder(&dir, &mem, &recs, &[2]).0.tick_handler(boxed).build().unwrap().run().unwrap();
}
