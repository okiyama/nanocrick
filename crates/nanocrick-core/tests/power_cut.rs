//! What a loss of power leaves of the savepoint pair (state-design §5.1, §5.2).
mod common;
use common::lossy::*;
use common::*;
use nc_core::nc_abi::{bytemuck, SavepointHeader, NC_SAVEPOINT_LAYOUT_VERSION};
use nc_core::savepoint::{Migrations, OpenMode, Storage, Store};
use nc_core::state::{DirtyBitmap, StateTable};
use std::collections::{BTreeMap, HashMap};
use std::io::Result as Io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Four slot pages, the last one short, under one Merkle leaf page.
const N: u64 = 250;
const KEEPS: [Keep; 7] = [Keep::Nothing, Keep::Everything, Keep::NamesOnly, Keep::PagesOnly, Keep::Seeded(1), Keep::Seeded(2), Keep::Seeded(3)];

fn base() -> &'static Path {
    Path::new("sp")
}

/// Epoch `e` writes `e` into every slot of the pages `p` with `(p + e) % 3 == 0`: neighbouring
/// epochs share pages and differ in others.
fn writes(page: u64, e: u64) -> bool {
    (page + e) % 3 == 0
}

/// The byte that page `page` holds at epoch `e`.
fn held(page: u64, e: u64) -> u8 {
    (1..=e).rev().find(|&x| writes(page, x)).unwrap_or(0) as u8
}

/// The bytes of a slot in the older layout version from those in this one, and back: a slot that a
/// commit has written differs in every byte.
fn other_layout(slot: &[u8; 64]) -> [u8; 64] {
    if *slot == [0; 64] { *slot } else { slot.map(|b| b ^ 0x80) }
}

fn registry() -> Migrations {
    Migrations::new().step(NC_SAVEPOINT_LAYOUT_VERSION - 1, other_layout)
}

/// `disk` as a build of the older layout version leaves it: every valid header names that version.
fn of_the_older_version(disk: &Disk) -> Disk {
    disk.with_first_pages(|page| {
        let mut h: SavepointHeader = bytemuck::pod_read_unaligned(&page[..128]);
        if h.header_crc32 == oracle_crc32(&page[..124]) {
            h.layout_version = NC_SAVEPOINT_LAYOUT_VERSION - 1;
            h.header_crc32 = oracle_crc32(&bytemuck::bytes_of(&h)[..124]);
            page[..128].copy_from_slice(bytemuck::bytes_of(&h));
        }
    })
}

type Pair = (Store<Adapter>, StateTable);

/// Applies epoch `e` to the table and commits it, noting attempt and success on the disk. `older`:
/// the slots are written in the older layout.
fn commit(m: &Lossy, (store, state): &mut Pair, e: u64, older: bool) -> bool {
    let slot = if older { other_layout(&[e as u8; 64]) } else { [e as u8; 64] };
    let mut bm = DirtyBitmap::new(N);
    for d in (0..N).filter(|d| writes(d / 64, e)) {
        state.write_slot(d as u32, &slot);
        bm.mark(d as u32);
    }
    store.merge_barrier(std::slice::from_mut(&mut bm));
    {
        let mut m = m.0.lock().unwrap();
        m.disk.tried = m.disk.tried.max(e);
    }
    let ok = store.commit(state, &header(e, e, 0, 0)).is_ok();
    if ok {
        // The disk after the last operation is the disk after the commit returned.
        let mut m = m.0.lock().unwrap();
        m.disk.done = m.disk.done.max(e);
        let done = m.disk.done;
        m.after.last_mut().unwrap().done = done;
    }
    ok
}

/// One subject under test: the store with a defect, and how often the defect changed something.
struct Subject {
    defect: Defect,
    acted: Arc<Mutex<u32>>,
    /// Its commits write the slots of the older layout version.
    older: bool,
}

impl Subject {
    fn new(defect: Defect) -> Subject {
        Subject { defect, acted: Arc::default(), older: false }
    }
    /// The same store in the build of the older layout version.
    fn older(&self) -> Subject {
        Subject { defect: self.defect, acted: self.acted.clone(), older: true }
    }
    fn open(&self, m: &Lossy) -> Option<(Pair, u64)> {
        let state = StateTable::new(N);
        let (store, r) = Store::open_migrating_with(Adapter::new(m.clone(), self.defect, self.acted.clone()), base(), &expect(N), &state, &registry()).ok()?;
        Some(((store, state), r.map_or(0, |r| r.header.epoch_id)))
    }
    /// A life on `disk` that makes `commits` commits or ends at its first error, that of the
    /// operation `fail` names, which is told whether to fail halfway. Returns the machine and the
    /// operation count at the end of each commit made.
    fn life(&self, disk: &Disk, commits: u64, fail: Option<(usize, bool)>) -> (Lossy, Vec<usize>) {
        let m = Lossy::on(disk.clone(), fail.map(|(k, _)| k));
        m.0.lock().unwrap().fail_halfway = fail.is_some_and(|(_, halfway)| halfway);
        let mut ends = Vec::new();
        if let Some((mut pair, at)) = self.open(&m) {
            for e in at + 1..=at + commits {
                if !commit(&m, &mut pair, e, self.older) {
                    break;
                }
                ends.push(m.0.lock().unwrap().ops.len());
            }
        }
        (m, ends)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    Kill,
    Error,
    Cut,
}

/// How an operation of this name can fail: a `sync_data` with nothing written, and halfway.
fn failures(op: &str) -> &'static [bool] {
    if op == "sync_data" { &[false, true] } else { &[false] }
}

/// The interruptions planned over the operations `ops`: a kill at each, and an error of each kind.
fn planned(ops: &[&str]) -> usize {
    ops.iter().map(|op| 1 + failures(op).len()).sum()
}

/// The disks that `event` at each of the operations `ops` of a life leaves, with the operation's
/// name. The life makes `commits` commits when nothing interrupts it.
fn interrupted(s: &Subject, disk: &Disk, commits: u64, ops: std::ops::Range<usize>, event: Event) -> Vec<(String, Disk)> {
    let (clean, _) = s.life(disk, commits, None);
    let clean = clean.0.lock().unwrap();
    let mut left = Vec::new();
    for k in ops {
        let name = clean.ops[k];
        match event {
            Event::Kill => left.push((format!("{event:?} at {name} (operation {k})"), clean.after[k].clone())),
            Event::Error => {
                for &halfway in failures(name) {
                    let (m, _) = s.life(disk, commits, Some((k, halfway)));
                    let m = m.0.lock().unwrap();
                    assert_eq!(m.ops.len(), k + 1, "{event:?} at operation {k} was not made, or did not end the life");
                    left.push((format!("{event:?} at {name} (operation {k}, halfway {halfway})"), m.disk.clone()));
                }
            }
            Event::Cut => unreachable!("a power cut leaves one disk for each thing it keeps"),
        }
    }
    left
}

/// Judges disks after a loss of power, each distinct one once.
#[derive(Default)]
struct Judge {
    seen: HashMap<(Vec<(PathBuf, Vec<u32>)>, u64, u64), Option<String>>,
    cuts: u64,
}

impl Judge {
    /// Why the pair on `disk` breaks NC-CORE-STATE-138 after a power cut that keeps `keep`.
    fn cut(&mut self, disk: &Disk, keep: Keep) -> Option<String> {
        self.cuts += 1;
        let left = disk.power_cut(keep);
        self.seen.entry((left.content(), left.done, left.tried)).or_insert_with(|| judge(left)).clone()
    }
}

fn judge(left: Disk) -> Option<String> {
    let (done, tried) = (left.done, left.tried);
    let state = StateTable::new(N);
    match Store::open_migrating_with(Lossy::on(left, None), base(), &expect(N), &state, &registry()) {
        Err(e) => Some(format!("no image is left: {} (last completed commit {done})", e.code)),
        Ok((_, r)) => {
            let e = r.map_or(0, |r| r.header.epoch_id);
            if e < done || e > tried {
                return Some(format!("epoch {e} restored, last completed {done}, last attempted {tried}"));
            }
            (0..N).find(|&d| state.read_slot(d as u32) != [held(d / 64, e); 64]).map(|d| format!("slot {d} is not that of epoch {e}"))
        }
    }
}

/// Violations by the kind of the first event, with one example each.
#[derive(Default)]
struct Found {
    count: BTreeMap<Event, u64>,
    example: BTreeMap<Event, String>,
}

/// A restart on `disk` that makes three commits, with a power cut after every call.
fn cuts_of_a_restart(s: &Subject, j: &mut Judge, disk: &Disk, first: Event, what: &str, found: &mut Found) {
    let (m, ends) = s.life(disk, 3, None);
    let m = m.0.lock().unwrap();
    assert_eq!(ends.len(), 3, "{what}: the restarted run did not make its three commits");
    cuts(j, &m.after, first, what, found);
}

fn cuts(j: &mut Judge, after: &[Disk], first: Event, what: &str, found: &mut Found) {
    for (c, d) in after.iter().enumerate() {
        for keep in KEEPS {
            if let Some(why) = j.cut(d, keep) {
                *found.count.entry(first).or_default() += 1;
                found.example.entry(first).or_insert_with(|| format!("{what}, power cut after operation {c} of the next run keeping {keep:?}: {why}"));
            }
        }
    }
}

/// The first five commits of a fresh run and the operations of each: two creations, three commits
/// in place, each of the calls that make it one.
fn first_five(s: &Subject) -> Vec<std::ops::Range<usize>> {
    let (m, ends) = s.life(&Disk::default(), 5, None);
    let ops = m.0.lock().unwrap().ops.clone();
    assert_eq!(ends.len(), 5);
    let start = ops.iter().position(|&o| o == "exists").expect("a commit asks whether its target exists");
    let ranges: Vec<_> = std::iter::once(start).chain(ends.iter().copied()).zip(ends.iter().copied()).map(|(a, b)| a..b).collect();
    for (e, r) in ranges.iter().enumerate() {
        let names = &ops[r.clone()];
        let last = if e < 2 { ["rename", "sync_dir"] } else { ["header", "sync_data"] };
        // A creation without its directory sync is one of the defective stores.
        assert!(names.ends_with(&last) || (e < 2 && names.ends_with(&last[..1])), "commit {}: {names:?}", e + 1);
    }
    ranges
}

/// The cases *One event* for `s`, or *Migrating restore*: the first run is then of the older layout
/// version.
fn one_event(s: &Subject, migrating: bool) -> (Found, u64) {
    let (mut found, mut j, mut made) = (Found::default(), Judge::default(), 0);
    let first = if migrating { &s.older() } else { s };
    let all = first_five(first);
    for event in [Event::Kill, Event::Error] {
        for (e, ops) in all.iter().enumerate() {
            for (what, disk) in interrupted(first, &Disk::default(), 5, ops.clone(), event) {
                let disk = if migrating { of_the_older_version(&disk) } else { disk };
                cuts_of_a_restart(s, &mut j, &disk, event, &format!("commit {}, {what}", e + 1), &mut found);
                made += 1;
            }
        }
    }
    let (m, _) = first.life(&Disk::default(), 5, None);
    let ops = m.0.lock().unwrap().ops.clone();
    assert_eq!(made, planned(&ops[all[0].start..all[4].end]) as u64, "a planned case was not made");
    assert!(j.cuts > made * 7 * 20, "{} power cuts over {made} cases", j.cuts);
    (found, made)
}

// @spec NC-CORE-STATE-138, NC-CORE-STATE-141
#[test]
fn a_power_cut_after_one_interruption_and_a_restart_leaves_the_last_completed_commit() {
    let (found, _) = one_event(&Subject::new(Defect::None), false);
    assert!(found.count.is_empty(), "{:?}: {:#?}", found.count, found.example);
}

// @spec NC-CORE-STATE-138, NC-CORE-STATE-141
#[test]
fn a_power_cut_after_an_interruption_and_a_migrating_restart_leaves_the_last_completed_commit() {
    // The disk of the older build is one that only a migration restores.
    let s = Subject::new(Defect::None);
    let (m, _) = s.older().life(&Disk::default(), 2, None);
    let old = of_the_older_version(&m.0.lock().unwrap().disk);
    let e = Store::open_with(Lossy::on(old.clone(), None), base(), &expect(N), &StateTable::new(N)).err().expect("no migration, no restore");
    assert_eq!(e.code, "NC-E-SAVEPOINT-INVALID");
    assert_eq!(judge(old), None);
    let (found, _) = one_event(&s, true);
    assert!(found.count.is_empty(), "{:?}: {:#?}", found.count, found.example);
}

// @spec NC-CORE-STATE-138, NC-CORE-STATE-141
#[test]
fn a_power_cut_after_two_interruptions_leaves_the_last_completed_commit() {
    let s = Subject::new(Defect::None);
    let (mut found, mut j) = (Found::default(), Judge::default());
    let (mut due, mut made) = (0, 0);
    for first in [Event::Kill, Event::Error] {
        for ops in first_five(&s) {
            for (what, disk) in interrupted(&s, &Disk::default(), 5, ops, first) {
                let (m, ends) = s.life(&disk, 1, None);
                assert_eq!(ends.len(), 1, "{what}: the restarted run did not commit");
                due += planned(&m.0.lock().unwrap().ops[..ends[0]]);
                for second in [Event::Kill, Event::Error] {
                    for (then, disk) in interrupted(&s, &disk, 1, 0..ends[0], second) {
                        cuts_of_a_restart(&s, &mut j, &disk, first, &format!("{what}, then {then}"), &mut found);
                        made += 1;
                    }
                }
            }
        }
    }
    assert_eq!(made, due, "a planned case was not made");
    assert!(found.count.is_empty(), "{:?}: {:#?}", found.count, found.example);
}

// @spec NC-CORE-STATE-138, NC-CORE-STATE-141
#[test]
fn a_power_cut_after_a_power_cut_and_a_restart_leaves_the_last_completed_commit() {
    let s = Subject::new(Defect::None);
    let (mut found, mut j, mut met) = (Found::default(), Judge::default(), std::collections::BTreeSet::new());
    let ops = first_five(&s).last().unwrap().end;
    let (m, _) = s.life(&Disk::default(), 5, None);
    let m = m.0.lock().unwrap();
    assert_eq!(m.after.len(), ops, "a power cut after every call");
    for (k, disk) in m.after.iter().enumerate() {
        for keep in KEEPS {
            let left = disk.power_cut(keep);
            // Disks that hold the same files after the same commits have the same future.
            if met.insert((left.content(), left.done, left.tried)) {
                cuts_of_a_restart(&s, &mut j, &left, Event::Cut, &format!("power cut after operation {k} ({}) keeping {keep:?}", m.ops[k]), &mut found);
            }
        }
    }
    assert!(met.len() > ops, "{} disks after {ops} operations", met.len());
    assert!(found.count.is_empty(), "{:?}: {:#?}", found.count, found.example);
}

// @spec NC-CORE-STATE-138, NC-CORE-STATE-141
#[test]
fn a_power_cut_after_a_failed_commit_and_more_commits_of_the_same_store() {
    let s = Subject::new(Defect::None);
    let (mut found, mut j) = (Found::default(), Judge::default());
    let (clean, _) = s.life(&Disk::default(), 5, None);
    let clean = clean.0.lock().unwrap().ops.clone();
    for k in first_five(&s)[4].clone() {
        for &halfway in failures(clean[k]) {
            let m = Lossy::on(Disk::default(), Some(k));
            m.0.lock().unwrap().fail_halfway = halfway;
            let (mut pair, _) = s.open(&m).unwrap();
            let ok: Vec<bool> = [1, 2, 3, 4, 5, 5, 6, 7].iter().map(|&e| commit(&m, &mut pair, e, false)).collect();
            assert_eq!(ok, [true, true, true, true, false, true, true, true], "error at operation {k}, halfway {halfway}");
            let m = m.0.lock().unwrap();
            cuts(&mut j, &m.after[k..], Event::Error, &format!("commit 5, error at {}, halfway {halfway}", m.ops[k]), &mut found);
        }
    }
    assert!(found.count.is_empty(), "{:?}: {:#?}", found.count, found.example);
}

/// Each defective store is reported after the events the table of state-design §5.2 names, and the
/// one that only syncs first is not reported after a kill: what catches it is the failed sync.
// @spec NC-CORE-STATE-142
#[test]
fn the_power_cut_test_reports_each_defective_store() {
    for (defect, kill, error) in [(Defect::InPlace, true, true), (Defect::SyncThenInPlace, false, true), (Defect::NoDirSync, true, true), (Defect::RemoveFirst, true, true)] {
        for migrating in [false, true] {
            let s = Subject::new(defect);
            let (found, _) = one_event(&s, migrating);
            assert!(*s.acted.lock().unwrap() > 0, "{defect:?}: the store made no creation commit over an existing target");
            for (event, want) in [(Event::Kill, kill), (Event::Error, error)] {
                assert_eq!(found.count.contains_key(&event), want, "{defect:?} after {event:?}, migrating {migrating}: {:?} {:#?}", found.count, found.example);
            }
        }
    }
}

// --------------------------------------------------------------------------- the storage itself

fn page(x: u8) -> Vec<u8> {
    vec![x; 4096]
}

/// `f` holds pages 1 and 1 on the device; what follows is left to `then`.
fn with_file(then: impl FnOnce(&mut Lossy, &mut usize) -> Io<()>) -> Disk {
    let mut s = Lossy::default();
    let mut f = s.open(Path::new("f"), OpenMode::CreateTruncate).unwrap();
    s.write_at(&mut f, 0, &[page(1), page(1)].concat()).unwrap();
    s.sync_data(&mut f).unwrap();
    s.sync_dir(Path::new("")).unwrap();
    then(&mut s, &mut f).unwrap();
    let d = s.0.lock().unwrap().disk.clone();
    d
}

fn left(d: &Disk, keep: Keep, name: &str) -> Option<Vec<u8>> {
    d.power_cut(keep).bytes(Path::new(name))
}

fn fail_next(s: &Lossy) {
    let mut m = s.0.lock().unwrap();
    m.fail_at = Some(m.ops.len());
}

/// Bytes: unsynced pages and lengths are kept or lost one by one, synced ones are kept.
// @spec NC-CORE-STATE-140
#[test]
fn a_power_cut_keeps_any_subset_of_the_unsynced_pages() {
    let d = with_file(|s, f| s.write_at(f, 0, &[page(2), page(3)].concat()));
    assert_eq!(d.bytes(Path::new("f")), Some([page(2), page(3)].concat()), "a kill loses nothing");
    assert_eq!(left(&d, Keep::Nothing, "f"), Some([page(1), page(1)].concat()));
    assert_eq!(left(&d, Keep::Everything, "f"), Some([page(2), page(3)].concat()));
    let subsets: std::collections::BTreeSet<_> = (0..64).map(|k| left(&d, Keep::Seeded(k), "f").unwrap()).collect();
    assert_eq!(subsets.len(), 4, "every subset of two pages");
    let d = with_file(|s, f| s.set_len(f, 0));
    assert_eq!(left(&d, Keep::Nothing, "f"), Some([page(1), page(1)].concat()));
    assert_eq!(left(&d, Keep::Everything, "f"), Some(vec![]));
    let d = with_file(|s, f| s.write_at(f, 0, &page(2)).and_then(|()| s.sync_data(f)));
    assert_eq!(left(&d, Keep::Nothing, "f"), Some([page(2), page(1)].concat()));
}

/// Names: each unsynced change is kept or undone, a synced one is kept, a failed rename has not happened.
// @spec NC-CORE-STATE-140
#[test]
fn a_power_cut_keeps_or_undoes_each_unsynced_name() {
    let (f, g) = (Path::new("f"), Path::new("g"));
    let d = with_file(|s, _| s.rename(f, g));
    assert!(d.bytes(f).is_none() && d.bytes(g).is_some(), "a kill loses nothing");
    assert!(left(&d, Keep::Nothing, "f").is_some() && left(&d, Keep::Nothing, "g").is_none());
    assert!(left(&d, Keep::NamesOnly, "f").is_none() && left(&d, Keep::NamesOnly, "g").is_some());
    let d = with_file(|s, _| s.rename(f, g).and_then(|()| s.sync_dir(Path::new(""))));
    assert!(left(&d, Keep::Nothing, "g").is_some());
    let d = with_file(|s, _| {
        fail_next(s);
        assert!(s.rename(f, g).is_err());
        s.sync_dir(Path::new(""))
    });
    assert!(d.bytes(f).is_some() && left(&d, Keep::Everything, "g").is_none());
    // Two changes, kept or undone on their own: the first one alone, too.
    let d = with_file(|s, _| s.remove(f).and_then(|()| s.open(g, OpenMode::CreateTruncate).map(|_| ())));
    let ways: std::collections::BTreeSet<_> = (0..64).map(|k| (left(&d, Keep::Seeded(k), "f").is_some(), left(&d, Keep::Seeded(k), "g").is_some())).collect();
    assert_eq!(ways.len(), 4);
}

/// A failed `fdatasync` leaves the pages counted as clean: a second one returns success, writes
/// nothing, and a power cut loses the pages whatever it keeps. Writing them again repairs it.
// @spec NC-CORE-STATE-140
#[test]
fn after_a_failed_sync_a_second_one_succeeds_and_the_pages_are_lost() {
    let lost = |s: &mut Lossy, f: &mut usize| {
        s.write_at(f, 0, &page(2))?;
        fail_next(s);
        assert!(s.sync_data(f).is_err());
        s.sync_data(f)
    };
    let d = with_file(lost);
    assert_eq!(d.bytes(Path::new("f")), Some([page(2), page(1)].concat()), "programs still see the write");
    for keep in KEEPS {
        assert_eq!(left(&d, keep, "f"), Some([page(1), page(1)].concat()), "{keep:?}");
    }
    let d = with_file(|s, f| lost(s, f).and_then(|()| s.write_at(f, 0, &page(2))).and_then(|()| s.sync_data(f)));
    assert_eq!(left(&d, Keep::Nothing, "f"), Some([page(2), page(1)].concat()));
    // One that fails halfway has written the second of two pages; the first is lost all the same.
    let d = with_file(|s, f| {
        s.write_at(f, 0, &[page(2), page(3)].concat())?;
        s.0.lock().unwrap().fail_halfway = true;
        fail_next(s);
        assert!(s.sync_data(f).is_err());
        s.sync_data(f)
    });
    for keep in KEEPS {
        assert_eq!(left(&d, keep, "f"), Some([page(1), page(3)].concat()), "{keep:?}");
    }
}

/// A failed directory sync is covered by a later one that succeeds (the assumption of §5.1).
// @spec NC-CORE-STATE-140
#[test]
fn a_later_directory_sync_covers_a_failed_one() {
    let (f, g) = (Path::new("f"), Path::new("g"));
    let failed = |s: &mut Lossy, _: &mut usize| {
        s.rename(f, g)?;
        fail_next(s);
        assert!(s.sync_dir(Path::new("")).is_err());
        Ok(())
    };
    assert!(left(&with_file(failed), Keep::Nothing, "g").is_none());
    let d = with_file(|s, f| failed(s, f).and_then(|()| s.sync_dir(Path::new(""))));
    assert!(left(&d, Keep::Nothing, "g").is_some());
}
