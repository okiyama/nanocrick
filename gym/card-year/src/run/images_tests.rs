// lane: run-assemble
//! Tests of the image check on images built byte by byte, the simulator's storage and its source. They
//! call `judge_pair`, which needs no manifest; `tests/run-assemble.rs` checks the code names and exit codes of
//! `check_images` itself.

use super::{judge_pair, Images, Refusal, RunKey};
use nanocrick::savepoint::{image, CommitHeader, OpenMode, Storage};
use nanocrick::{NcError, Source, StateTable, WireRecord};
use nc_abi::{bytemuck::Zeroable, status};
use nc_dst::world::{Method, Mode};
use nc_dst::{SimFile, SimSource, SimStorage, SimWorld};
use std::io;
use std::path::{Path, PathBuf};

/// A base whose name has a dot, in a directory that does not exist: only a `Storage` can find files there.
const BASE: &str = "/run-assemble/no-such-directory/sp.v1";
const A: &str = "/run-assemble/no-such-directory/sp.v1.a";
const B: &str = "/run-assemble/no-such-directory/sp.v1.b";
const TAG: u64 = 0x0807_0605_0403_0201;
const RUN: RunKey = RunKey { slot_count: 13, run_tag: TAG };

/// What an image says. The ingress of these tests holds six records, record `i` at time `1000 × (i + 1)`,
/// so an image at offset `k` belongs to it when its barrier time is `1000 × k`. Record 2, the barrier record
/// of [`OLDER`], is no CHECKPOINT: the check compares its time alone and leaves the rest to the engine.
#[derive(Clone, Copy)]
struct Image {
    slot_count: u64,
    profile: u16,
    epoch: u64,
    offset: u64,
    barrier: u64,
    tag: u64,
}

const OLDER: Image = Image { slot_count: 13, profile: 0x8020, epoch: 1, offset: 3, barrier: 3_000, tag: TAG };
const NEWER: Image = Image { epoch: 2, offset: 6, barrier: 6_000, ..OLDER };

impl Image {
    fn bytes(self) -> Vec<u8> {
        let table = StateTable::new(self.slot_count);
        let mut world = [0; 64];
        world[..8].copy_from_slice(&self.tag.to_le_bytes());
        table.write_slot(0, &world);
        let header = CommitHeader {
            epoch_id: self.epoch,
            ingress_record_offset: self.offset,
            egress_record_offset: 0,
            dlq_record_offset: 0,
            barrier_timestamp_ns: self.barrier,
            slab_write_offset: 0,
        };
        image(&table, self.profile, &header)
    }
}

/// Which call of the storage fails, on which file.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Broken {
    Open,
    Len,
    Read,
    /// `len` succeeds and names more bytes than can be had.
    Huge(u64),
}

/// The simulator's storage with one call that fails.
struct Disk {
    inner: SimStorage,
    broken: Option<(Broken, &'static str)>,
    opened: PathBuf,
}

impl Disk {
    fn trip(&self, call: Broken, path: &Path) -> io::Result<()> {
        match self.broken {
            Some((c, p)) if c == call && Path::new(p) == path => Err(io::Error::new(io::ErrorKind::PermissionDenied, "refused by the test")),
            _ => Ok(()),
        }
    }
}

impl Storage for Disk {
    type File = SimFile;
    fn open(&mut self, path: &Path, mode: OpenMode) -> io::Result<SimFile> {
        self.trip(Broken::Open, path)?;
        self.opened = path.to_path_buf();
        self.inner.open(path, mode)
    }
    fn exists(&mut self, path: &Path) -> io::Result<bool> {
        // An implementation may ask first or open at once; either way the file cannot be reached.
        self.trip(Broken::Open, path)?;
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut SimFile) -> io::Result<u64> {
        self.trip(Broken::Len, &self.opened)?;
        if let Some((Broken::Huge(len), path)) = self.broken {
            if Path::new(path) == self.opened {
                return Ok(len);
            }
        }
        self.inner.len(f)
    }
    fn set_len(&mut self, f: &mut SimFile, len: u64) -> io::Result<()> {
        self.inner.set_len(f, len)
    }
    fn write_at(&mut self, f: &mut SimFile, offset: u64, buf: &[u8]) -> io::Result<()> {
        self.inner.write_at(f, offset, buf)
    }
    fn read_at(&mut self, f: &mut SimFile, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        self.trip(Broken::Read, &self.opened)?;
        self.inner.read_at(f, offset, buf)
    }
    fn sync_data(&mut self, f: &mut SimFile) -> io::Result<()> {
        self.inner.sync_data(f)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.inner.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        self.inner.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.inner.remove(path)
    }
}

/// How the source answers for one record index.
#[derive(Clone, Copy, Debug)]
enum Fault {
    Seek(u64, &'static str),
    Pull(u64, &'static str),
}

/// The simulator's source, with the records asked for and one possible fault.
struct Tape {
    inner: SimSource,
    at: u64,
    /// Position and buffer length of every pull.
    pulled: Vec<(u64, usize)>,
    fault: Option<Fault>,
}

impl Source for Tape {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.pulled.push((self.at, buf.len()));
        match self.fault {
            Some(Fault::Pull(at, code)) if at == self.at => Err(NcError::new(code, "refused by the test")),
            _ => {
                let n = self.inner.pull(buf)?;
                self.at += n as u64;
                Ok(n)
            }
        }
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.at = record_index;
        match self.fault {
            Some(Fault::Seek(at, code)) if at == record_index => Err(NcError::new(code, "refused by the test")),
            _ => self.inner.seek(record_index),
        }
    }
    fn len_records(&self) -> Option<u64> {
        self.inner.len_records()
    }
}

/// The result of one check, in a form that compares, and what it did.
#[derive(Debug, PartialEq)]
enum Found {
    Absent,
    Invalid,
    Valid,
    Foreign,
    Untagged,
    Io,
}

struct Case {
    world: SimWorld,
    broken: Option<(Broken, &'static str)>,
    fault: Option<Fault>,
    message: String,
    pulled: Vec<(u64, usize)>,
}

impl Case {
    fn new(a: Option<Vec<u8>>, b: Option<Vec<u8>>) -> Case {
        let world = SimWorld::new();
        for (path, bytes) in [(A, a), (B, b)] {
            if let Some(bytes) = bytes {
                world.lock().files.put(Path::new(path), bytes);
            }
        }
        Case { world, broken: None, fault: None, message: String::new(), pulled: Vec::new() }
    }

    fn images(a: Image, b: Image) -> Case {
        Case::new(Some(a.bytes()), Some(b.bytes()))
    }

    fn breaking(mut self, call: Broken, path: &'static str) -> Case {
        self.broken = Some((call, path));
        self
    }

    fn faulting(mut self, fault: Fault) -> Case {
        self.fault = Some(fault);
        self
    }

    fn check(&mut self) -> Found {
        let records: Vec<WireRecord> = (0..6)
            .map(|i| {
                let mut r = WireRecord::zeroed();
                r.status_flag = if i == 2 { status::TICK } else { status::CHECKPOINT };
                r.sequence_id = i + 1;
                r.timestamp_ns = 1_000 * (i + 1);
                r
            })
            .collect();
        let mut tape = Tape { inner: SimSource::new(&self.world, records.into()), at: 0, pulled: Vec::new(), fault: self.fault };
        let mut disk = Disk { inner: SimStorage::new(&self.world), broken: self.broken, opened: PathBuf::new() };
        let found = judge_pair(&mut disk, Path::new(BASE), RUN, &mut tape);
        self.pulled = tape.pulled;
        match found {
            Ok((Images::Absent, _)) => Found::Absent,
            Ok((Images::Invalid, _)) => Found::Invalid,
            Ok((Images::Valid, _)) => Found::Valid,
            Err(Refusal::Foreign(m)) => {
                self.message = m;
                Found::Foreign
            }
            Err(Refusal::Untagged(m)) => {
                self.message = m;
                Found::Untagged
            }
            Err(Refusal::Engine(e)) => {
                assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74), "{e}");
                Found::Io
            }
        }
    }
}

/// The check on one image, tried as `sp.a` alone and as `sp.b` alone, which must agree.
fn alone(image: Image, fault: Option<Fault>) -> Found {
    let one = |a: Option<Vec<u8>>, b: Option<Vec<u8>>| {
        let mut case = Case::new(a, b);
        case.fault = fault;
        case.check()
    };
    let (a, b) = (one(Some(image.bytes()), None), one(None, Some(image.bytes())));
    assert_eq!(a, b, "sp.a and sp.b are judged alike");
    a
}

/// Four ways to spoil an image.
fn spoiled(image: Image) -> [Vec<u8>; 4] {
    let good = image.bytes();
    let (mut slot, mut header) = (good.clone(), good.clone());
    slot[4096 + 64] ^= 1;
    header[32] ^= 1;
    [Vec::new(), good[..good.len() - 1].to_vec(), slot, header]
}

// @spec NC-GYM-CARD-ENGINE-RUN-048
#[test]
fn no_image_file_is_absent() {
    assert_eq!(Case::new(None, None).check(), Found::Absent);
}

// @spec NC-GYM-CARD-ENGINE-RUN-049, NC-GYM-CARD-ENGINE-RUN-059
#[test]
fn files_of_which_none_is_valid_are_invalid_whatever_run_they_name() {
    let foreign = Image { slot_count: 14, ..OLDER };
    for (i, bytes) in spoiled(OLDER).into_iter().chain(spoiled(foreign)).enumerate() {
        assert_eq!(Case::new(Some(bytes.clone()), None).check(), Found::Invalid, "way {i}, sp.a");
        assert_eq!(Case::new(None, Some(bytes.clone())).check(), Found::Invalid, "way {i}, sp.b");
        assert_eq!(Case::new(Some(bytes.clone()), Some(bytes)).check(), Found::Invalid, "way {i}, both");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-108, NC-GYM-CARD-ENGINE-RUN-060
#[test]
fn images_that_belong_to_the_run_are_valid_alone_as_a_pair_and_beside_a_spoiled_one() {
    assert_eq!(alone(OLDER, None), Found::Valid);
    assert_eq!(alone(NEWER, None), Found::Valid);
    let mut pair = Case::images(NEWER, OLDER);
    assert_eq!(pair.check(), Found::Valid);
    assert_eq!(pair.pulled, [(5, 1), (2, 1)], "the barrier record of each image, sp.a first, and no other");
    let foreign = Image { tag: TAG + 1, ..NEWER };
    for bytes in spoiled(foreign) {
        assert_eq!(Case::new(Some(OLDER.bytes()), Some(bytes.clone())).check(), Found::Valid);
        assert_eq!(Case::new(Some(bytes), Some(OLDER.bytes())).check(), Found::Valid);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-050
#[test]
fn an_image_with_another_slot_count_is_foreign() {
    for slot_count in [1, 12, 14, 2_000] {
        assert_eq!(alone(Image { slot_count, ..OLDER }, None), Found::Foreign, "{slot_count}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-051
#[test]
fn an_image_with_another_profile_is_foreign() {
    for profile in [1, 0x8000, 0x8021, 0x2080] {
        assert_eq!(alone(Image { profile, ..OLDER }, None), Found::Foreign, "{profile:#x}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-155
#[test]
fn an_image_of_epoch_zero_is_foreign_at_every_offset() {
    for offset in 1..=6 {
        assert_eq!(alone(Image { epoch: 0, offset, barrier: 1_000 * offset, ..OLDER }, None), Found::Foreign, "{offset}");
        assert_eq!(alone(Image { epoch: 1, offset, barrier: 1_000 * offset, ..OLDER }, None), Found::Valid, "{offset}, the control");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-052
#[test]
fn an_image_at_offset_zero_is_foreign_and_so_is_one_past_the_end_of_the_ingress() {
    // The times of no record, and of record 0, which must not be taken for the one before the offset.
    for barrier in [0, 1_000] {
        assert_eq!(alone(Image { offset: 0, barrier, ..OLDER }, None), Found::Foreign, "{barrier}");
    }
    for offset in [7, 8, u64::MAX] {
        assert_eq!(alone(Image { offset, barrier: 0, ..OLDER }, None), Found::Foreign, "{offset}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-052
#[test]
fn a_source_that_reports_its_end_as_a_truncated_input_holds_no_such_record() {
    for fault in [Fault::Pull(2, "NC-E-INPUT-TRUNCATED"), Fault::Seek(2, "NC-E-INPUT-TRUNCATED")] {
        assert_eq!(alone(OLDER, Some(fault)), Found::Foreign, "{fault:?}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-053
#[test]
fn an_image_whose_barrier_time_is_not_that_of_the_record_before_its_offset_is_foreign() {
    // One nanosecond off, and the times of the neighbouring records.
    for barrier in [2_999, 3_001, 2_000, 4_000, 0] {
        assert_eq!(alone(Image { barrier, ..OLDER }, None), Found::Foreign, "{barrier}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-054
#[test]
fn an_image_with_the_tag_of_another_run_is_foreign() {
    for tag in [1, TAG + 1, TAG.swap_bytes(), u64::from(TAG as u32), u64::MAX] {
        assert_eq!(alone(Image { tag, ..OLDER }, None), Found::Foreign, "{tag:#x}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-055, NC-GYM-CARD-ENGINE-RUN-056
#[test]
fn an_image_without_a_tag_is_untagged_and_the_message_says_to_start_over_from_the_first_record() {
    let untagged = Image { tag: 0, ..OLDER };
    assert_eq!(alone(untagged, None), Found::Untagged);
    // Also beside a newer image that carries the tag.
    let mut case = Case::images(NEWER, untagged);
    assert_eq!(case.check(), Found::Untagged);
    assert!(case.message.contains("run directory"), "{}", case.message);
    assert!(case.message.contains("started over from the first record"), "{}", case.message);
}

// @spec NC-GYM-CARD-ENGINE-RUN-057, NC-GYM-CARD-ENGINE-RUN-155
#[test]
fn the_older_of_two_valid_images_is_judged_like_the_newer() {
    let failures = [
        (Image { slot_count: 14, ..OLDER }, Found::Foreign),
        (Image { profile: 0x8021, ..OLDER }, Found::Foreign),
        (Image { epoch: 0, ..OLDER }, Found::Foreign),
        (Image { offset: 0, ..OLDER }, Found::Foreign),
        (Image { barrier: 3_001, ..OLDER }, Found::Foreign),
        (Image { tag: 9, ..OLDER }, Found::Foreign),
        (Image { tag: 0, ..OLDER }, Found::Untagged),
    ];
    for (i, (older, want)) in failures.into_iter().enumerate() {
        assert_eq!(Case::images(older, NEWER).check(), want, "failure {i} in sp.a");
        assert_eq!(Case::images(NEWER, older).check(), want, "failure {i} in sp.b");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-050, NC-GYM-CARD-ENGINE-RUN-051, NC-GYM-CARD-ENGINE-RUN-052, NC-GYM-CARD-ENGINE-RUN-053, NC-GYM-CARD-ENGINE-RUN-054, NC-GYM-CARD-ENGINE-RUN-055, NC-GYM-CARD-ENGINE-RUN-155
#[test]
fn a_valid_image_beside_a_damaged_file_is_judged_like_one_that_stands_alone() {
    let failures = [
        (Image { slot_count: 14, ..OLDER }, Found::Foreign),
        (Image { profile: 0x8021, ..OLDER }, Found::Foreign),
        (Image { epoch: 0, ..OLDER }, Found::Foreign),
        (Image { offset: 0, barrier: 1_000, ..OLDER }, Found::Foreign),
        (Image { barrier: 3_001, ..OLDER }, Found::Foreign),
        (Image { tag: 9, ..OLDER }, Found::Foreign),
        (Image { tag: 0, ..OLDER }, Found::Untagged),
    ];
    for (i, (image, want)) in failures.into_iter().enumerate() {
        for (way, damaged) in spoiled(NEWER).into_iter().enumerate() {
            assert_eq!(Case::new(Some(image.bytes()), Some(damaged.clone())).check(), want, "failure {i} in sp.a, way {way}");
            assert_eq!(Case::new(Some(damaged), Some(image.bytes())).check(), want, "failure {i} in sp.b, way {way}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-108, NC-GYM-CARD-ENGINE-RUN-054
#[test]
fn two_images_of_one_epoch_are_each_judged_and_left_to_the_engine_when_both_belong_to_the_run() {
    let foreign = Image { tag: TAG + 1, ..OLDER };
    assert_eq!(Case::images(OLDER, OLDER).check(), Found::Valid);
    assert_eq!(Case::images(foreign, OLDER).check(), Found::Foreign);
    assert_eq!(Case::images(OLDER, foreign).check(), Found::Foreign);
}

// @spec NC-GYM-CARD-ENGINE-RUN-109
#[test]
fn when_both_images_fail_the_error_is_that_of_the_first_file_whichever_is_newer() {
    let (untagged, foreign) = (Image { tag: 0, ..OLDER }, Image { slot_count: 14, ..NEWER });
    assert_eq!(Case::images(untagged, foreign).check(), Found::Untagged);
    assert_eq!(Case::images(foreign, untagged).check(), Found::Foreign);
}

// @spec NC-GYM-CARD-ENGINE-RUN-109, NC-GYM-CARD-ENGINE-RUN-141
#[test]
fn the_first_file_is_judged_completely_before_the_second() {
    let foreign = Image { slot_count: 14, ..OLDER };
    // The barrier record of the other image, record 5, cannot be read.
    let fault = Fault::Pull(5, "NC-E-IO");
    assert_eq!(Case::images(foreign, NEWER).faulting(fault).check(), Found::Foreign);
    assert_eq!(Case::images(NEWER, foreign).faulting(fault).check(), Found::Io);
    // Also when it is the last check that the first file fails.
    assert_eq!(Case::images(Image { tag: 0, ..OLDER }, NEWER).faulting(fault).check(), Found::Untagged);
}

// @spec NC-GYM-CARD-ENGINE-RUN-110
#[test]
fn slot_count_profile_and_epoch_are_checked_before_the_barrier_record() {
    // The source fails at the barrier record, which gives another error than a foreign image.
    for fault in [Fault::Seek(2, "NC-E-IO"), Fault::Pull(2, "NC-E-IO")] {
        assert_eq!(alone(Image { slot_count: 14, ..OLDER }, Some(fault)), Found::Foreign);
        assert_eq!(alone(Image { profile: 0x8021, ..OLDER }, Some(fault)), Found::Foreign);
        assert_eq!(alone(Image { epoch: 0, ..OLDER }, Some(fault)), Found::Foreign);
        assert_eq!(alone(OLDER, Some(fault)), Found::Io);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-110
#[test]
fn slot_count_profile_epoch_and_barrier_record_are_checked_before_the_tag() {
    // The tag 0 alone would give the other error.
    let untagged = Image { tag: 0, ..OLDER };
    assert_eq!(alone(Image { slot_count: 14, ..untagged }, None), Found::Foreign);
    assert_eq!(alone(Image { profile: 0x8021, ..untagged }, None), Found::Foreign);
    assert_eq!(alone(Image { epoch: 0, ..untagged }, None), Found::Foreign);
    assert_eq!(alone(Image { offset: 0, ..untagged }, None), Found::Foreign);
    assert_eq!(alone(Image { offset: 7, ..untagged }, None), Found::Foreign);
    assert_eq!(alone(Image { barrier: 3_001, ..untagged }, None), Found::Foreign);
}

// @spec NC-GYM-CARD-ENGINE-RUN-058, NC-GYM-CARD-ENGINE-RUN-061
#[test]
fn each_image_file_is_read_exactly_once_and_nothing_is_changed() {
    let foreign = Image { slot_count: 14, ..NEWER };
    let spoiled_one = spoiled(OLDER)[2].clone();
    let cases = [
        (Case::new(Some(foreign.bytes()), Some(OLDER.bytes())), Found::Foreign),
        (Case::new(Some(spoiled_one.clone()), Some(spoiled_one.clone())), Found::Invalid),
        (Case::new(None, Some(spoiled_one)), Found::Invalid),
        (Case::new(None, None), Found::Absent),
    ];
    for (i, (mut case, want)) in cases.into_iter().enumerate() {
        read_once_and_unchanged(&mut case, want, i);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-058, NC-GYM-CARD-ENGINE-RUN-061
#[test]
fn each_image_file_of_a_pair_that_passes_is_read_exactly_once_and_nothing_is_changed() {
    read_once_and_unchanged(&mut Case::images(OLDER, NEWER), Found::Valid, 0);
}

fn read_once_and_unchanged(case: &mut Case, want: Found, i: usize) {
    let files = |w: &SimWorld| {
        let paths: Vec<PathBuf> = w.lock().files.paths.keys().cloned().collect();
        paths.into_iter().map(|p| (w.file(&p), p)).collect::<Vec<_>>()
    };
    let before = files(&case.world);
    assert_eq!(case.check(), want, "case {i}");
    assert_eq!(files(&case.world), before, "case {i}: the files are as they were");
    let log = case.world.lock().run.log.clone();
    for op in &log {
        let reads = matches!(op.method, Method::Open(Mode::Read) | Method::Exists | Method::Len | Method::ReadAt);
        assert!(reads, "case {i}: {op:?}");
        assert!([Path::new(A), Path::new(B)].contains(&op.path.as_path()), "case {i}: {op:?}");
    }
    for (bytes, path) in &before {
        let opens = log.iter().filter(|op| op.path == *path && op.method == Method::Open(Mode::Read)).count();
        assert_eq!(opens, 1, "case {i}: {}", path.display());
        let mut at = 0;
        for op in log.iter().filter(|op| op.path == *path && op.method == Method::ReadAt) {
            assert_eq!(op.offset, at, "case {i}: {} is read front to back", path.display());
            at += op.length;
        }
        assert_eq!(Some(at), bytes.as_ref().map(|b| b.len() as u64), "case {i}: {}", path.display());
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-062
#[test]
fn an_image_that_cannot_be_read_is_an_io_error_whatever_the_other_image_holds() {
    let foreign = Image { slot_count: 14, ..NEWER };
    let others = [None, Some(OLDER.bytes()), Some(foreign.bytes()), Some(spoiled(OLDER)[3].clone())];
    for call in [Broken::Open, Broken::Len, Broken::Read] {
        for (i, other) in others.iter().enumerate() {
            let mut first = Case::new(Some(OLDER.bytes()), other.clone()).breaking(call, A);
            assert_eq!(first.check(), Found::Io, "{call:?} of sp.a, other {i}");
            let mut second = Case::new(other.clone(), Some(OLDER.bytes())).breaking(call, B);
            assert_eq!(second.check(), Found::Io, "{call:?} of sp.b, other {i}");
        }
    }
}

/// No allocator can give either length: one is beyond what a `Vec` may hold, the other beyond any address space.
// @spec NC-GYM-CARD-ENGINE-RUN-156
#[test]
fn an_image_too_large_for_the_memory_is_an_io_error_whatever_the_other_image_holds() {
    let foreign = Image { slot_count: 14, ..NEWER };
    for len in [u64::MAX, i64::MAX as u64] {
        for other in [None, Some(OLDER.bytes()), Some(foreign.bytes())] {
            assert_eq!(Case::new(Some(OLDER.bytes()), other.clone()).breaking(Broken::Huge(len), A).check(), Found::Io, "{len}, sp.a");
            assert_eq!(Case::new(other, Some(OLDER.bytes())).breaking(Broken::Huge(len), B).check(), Found::Io, "{len}, sp.b");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-111
#[test]
fn a_source_that_fails_is_an_io_error_whatever_code_it_gives() {
    for code in ["NC-E-IO", "NC-E-INVARIANT", "NC-E-INPUT-MISSING"] {
        assert_eq!(alone(OLDER, Some(Fault::Seek(2, code))), Found::Io, "seek, {code}");
        assert_eq!(alone(OLDER, Some(Fault::Pull(2, code))), Found::Io, "pull, {code}");
    }
}
