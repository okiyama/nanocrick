// lane: run-start
//! `lock_dir`, `create_sinks`, `Options::validate`, `check_inputs` and `start` on run directories made by
//! hand (`engine-design.md` §5). What needs no file system is tested beside the code in `src/run/`.
use nanocrick::abi::{bytemuck, record_crc32, status, SavepointHeader, NC_RECFLAG_CRC_PRESENT};
use nanocrick::savepoint::{self, FsStorage, OpenMode, Storage};
use nanocrick::{FileSink, FileSource, NcError, RunReport, Sink, Source, StateTable, StopReason, TickHandler, WireRecord};
use nc_gym_card::run::error::refusal;
use nc_gym_card::run::{
    assemble, check_inputs, create_sinks, lock_dir, start, Begun, EndCheck, EndValue, Expected, FailedCheck, Images, NoWrappers, Options,
    Outcome, ResumePoint, Seams, Topology, Verdict, Wrappers, Written,
};
use nc_gym_card::settle::Settlement;
use nc_gym_card::world::params::HoldParams;
use nc_gym_card::world::{generate, mutate, Manifest, MutationRequest, Rules, WorldParams};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------- directories

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("run-start-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Every entry of a directory with its bytes; `None` for what is no regular file.
fn snapshot(dir: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let entries = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap());
    entries.map(|e| (e.file_name().into_string().unwrap(), if e.file_type().unwrap().is_file() { Some(std::fs::read(e.path()).unwrap()) } else { None })).collect()
}

/// A copy beside `from`, which is a scratch directory of one test.
fn copy_dir(from: &Path) -> PathBuf {
    let to = scratch(&format!("copy-of-{}", name_of(from)));
    for (file, bytes) in snapshot(from) {
        std::fs::write(to.join(file), bytes.unwrap()).unwrap();
    }
    to
}

fn write(dir: &Path, file: &str, bytes: &[u8]) {
    std::fs::write(dir.join(file), bytes).unwrap();
}

fn remove(dir: &Path, file: &str) {
    std::fs::remove_file(dir.join(file)).unwrap();
}

fn records(dir: &Path, file: &str) -> Vec<WireRecord> {
    let bytes = std::fs::read(dir.join(file)).unwrap();
    assert_eq!(bytes.len() % 128, 0);
    bytes.chunks_exact(128).map(bytemuck::pod_read_unaligned).collect()
}

fn assert_code(e: &NcError, code: &str, exit_code: i32) {
    assert_eq!((e.code, e.exit_code), (code, exit_code), "{e}");
}

// ---------------------------------------------------------------- a small stream, byte for byte by hand

const DAY_NS: u64 = 86_400_000_000_000;
const HOUR_NS: u64 = DAY_NS / 24;
/// 2028-01-01, the first day of the range.
const START_NS: u64 = 21_184 * DAY_NS;
/// Two accounts, one statement and four approvals each: WORLD, 2 AUTH, 2 LEDGER, 2 STATEMENT, 8 APPROVAL.
const SLOTS: u64 = 15;
const FIRST_APPROVAL: u32 = 7;

fn control(status_flag: u8, sequence_id: u64, timestamp_ns: u64) -> WireRecord {
    let mut r = <WireRecord as bytemuck::Zeroable>::zeroed();
    r.status_flag = status_flag;
    r.sequence_id = sequence_id;
    r.timestamp_ns = timestamp_ns;
    sealed(r)
}

fn sealed(mut r: WireRecord) -> WireRecord {
    r.record_flags = NC_RECFLAG_CRC_PRESENT;
    r.record_crc32 = record_crc32(&r);
    r
}

fn data(kind: u16, sequence_id: u64, timestamp_ns: u64, slot: u32, cents: i64) -> WireRecord {
    let mut r = control(status::NORMAL, sequence_id, timestamp_ns);
    r.layout_id = 0xA0;
    r.category_code = kind;
    r.domain_id = slot;
    r.primary_value = cents;
    r
}

fn open_account(account: u32) -> WireRecord {
    let mut r = data(1, u64::from(account), START_NS - DAY_NS, 1 + account, 100_000);
    r.set_payload_u8(0, 28);
    sealed(r)
}

/// The two legs of request 0 of an account; the first is approved.
fn request(account: u32, timestamp_ns: u64) -> [WireRecord; 2] {
    let approval = FIRST_APPROVAL + account * 4;
    [(2, 1 + account), (3, approval)].map(|(kind, slot)| {
        let mut r = data(kind, 100 + u64::from(account), timestamp_ns, slot, 1_000);
        r.set_payload_u32(0, 1 + account);
        r.set_payload_u32(4, approval);
        r.set_payload_u32(8, 77);
        r.set_payload_u16(12, 5_411);
        r.set_payload_u16(14, 1 + account as u16);
        sealed(r)
    })
}

/// Fourteen records: three epochs, two approvals (one in epoch 2, one in epoch 3) and one dead letter in epoch 2.
fn good_stream() -> Vec<WireRecord> {
    let mut s = vec![open_account(0), open_account(1), control(status::TICK, 1, START_NS), control(status::CHECKPOINT, 1, START_NS)];
    s.extend(request(0, START_NS + 1_000_000_000));
    s.push(control(status::POISON, 5, START_NS + 2_000_000_000));
    s.extend([control(status::TICK, 2, START_NS + HOUR_NS), control(status::CHECKPOINT, 2, START_NS + HOUR_NS)]);
    s.extend(request(1, START_NS + HOUR_NS + 1_000_000_000));
    s.extend([control(status::TICK, 3, START_NS + 2 * HOUR_NS), control(status::CHECKPOINT, 3, START_NS + 2 * HOUR_NS)]);
    s.push(control(status::END_OF_STREAM, 0, START_NS + 2 * HOUR_NS));
    s
}

const RECORDS: u64 = 14;
const OFFSETS: [u64; 3] = [4, 9, 13];
const ALL: Expected = Expected { last_epoch: Some(3), egress_records: Some(2), dead_letters: Some(1) };
const NONE: Expected = Expected { last_epoch: None, egress_records: None, dead_letters: None };

/// A manifest's text from the lines before `identity`: with that line, whatever the others say.
fn stated(lines: &str) -> String {
    let hex: String = Sha256::digest(lines).iter().map(|b| format!("{b:02x}")).collect();
    format!("{lines}identity = {hex}\n")
}

/// The lines before `identity`, which is the last one.
fn unstated(manifest: &str) -> &str {
    let (lines, last) = manifest.split_at(manifest.trim_end().rfind('\n').unwrap() + 1);
    assert!(last.starts_with("identity = "), "{last}");
    lines
}

/// The manifest text of `world-design.md` §6.1 for these stream bytes, without the line `identity`.
fn manifest_text(stream: &[u8]) -> String {
    let sha: String = Sha256::digest(stream).iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "format = 1\nkind = well-formed\ngenerator_version = 1\nrules_version = 1\nseed = 0000000000000007\naccounts = 2\n\
         start_date = 2028-01-01\nend_date = 2028-01-31\nsettlement_period_s = 3600\napprovals_per_account = 4\nissuers = 4\n\
         merchants = 500\nlimit_bands = 40:50000:150000,40:160000:800000,20:810000:2500000\nlimit_step = 10000\ncycle_day_min = 1\n\
         cycle_day_max = 28\nactivity_classes = 60:300,30:1200,10:4000\ncandidates_per_day = 24\n\
         hour_weights = 1,1,1,1,1,2,4,8,10,10,10,12,16,14,10,10,12,16,18,16,12,8,5,3\nburst_permille = 5\nburst_size_min = 2\n\
         burst_size_max = 20\nburst_gap_max_s = 90\ncategories = 5411:30:500:20000,5812:22:800:12000\nsubmission_step_s = 900\n\
         clearing_lag_weights = 55,30,10,3,2\nprompt_permille = 20\nprompt_max_s = 600\nstatements_per_account = 1\nslot_count = {SLOTS}\n\
         records_total = 14\nrecords_account_open = 2\nrecords_auth_decide = 2\nrecords_auth_record = 2\nrecords_clearing = 0\n\
         records_tick = 3\nrecords_checkpoint = 3\nrecords_end_of_stream = 1\nrecords_other = 1\nrequests = 2\n\
         requests_expected_approved = 2\nrequests_expected_declined = 0\nclearings = 0\nclearings_beyond_range = 0\n\
         ingress_bytes = {}\ningress_sha256 = {sha}\n",
        stream.len()
    )
}

fn write_stream(dir: &Path, stream: &[u8]) {
    write(dir, "ingress.bin", stream);
    write(dir, "ingress.manifest", stated(&manifest_text(stream)).as_bytes());
}

fn write_records(dir: &Path, stream: &[WireRecord]) {
    write_stream(dir, bytemuck::cast_slice(stream));
}

fn good_dir(name: &str) -> PathBuf {
    let dir = scratch(name);
    write_records(&dir, &good_stream());
    dir
}

/// Replaces one line of the manifest, states the new text's hash and leaves the stream alone.
fn edit_manifest(dir: &Path, from: &str, to: &str) {
    let text = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from}");
    write(dir, "ingress.manifest", stated(&unstated(&text).replace(from, to)).as_bytes());
}

fn stop_at(epoch: u64) -> Options {
    Options { stop_at_epoch: Some(epoch), ..Options::default() }
}

fn topology(partition: Option<&[usize]>, batch_size: Option<usize>, ring_capacity: Option<usize>) -> Options {
    let topology = Topology { partition: partition.map(<[usize]>::to_vec), batch_size, ring_capacity, verify_ownership: false };
    Options { topology, ..Options::default() }
}

/// A directory whose run was stopped after `epoch`.
fn stopped_dir(name: &str, epoch: u64) -> PathBuf {
    let dir = good_dir(name);
    let outcome = start(&dir, &stop_at(epoch), &NONE, &mut NoWrappers).unwrap();
    assert_eq!(outcome.verdict, Verdict::Pass);
    dir
}

// ---------------------------------------------------------------- wrappers that note every call

type Probe = Arc<dyn Fn(&str) + Send + Sync>;

/// Where the wrappers note what reaches them, each entry beginning with the seam's name; `probe` sees every entry
/// as it is made.
#[derive(Clone)]
struct Log {
    entries: Arc<Mutex<Vec<String>>>,
    probe: Probe,
}

impl Log {
    fn note(&self, entry: String) {
        self.entries.lock().unwrap().push(entry.clone());
        (self.probe)(&entry);
    }
}

struct Noted {
    log: Log,
    fail_at: Option<&'static str>,
    /// `len_records` of the sinks says 0.
    lying_sinks: bool,
    /// `pull` answers with one record more than it delivered.
    boasting_source: bool,
    /// Breaks a bound of settlement before its nth call.
    corrupt_tick: Option<u32>,
}

impl Noted {
    fn new() -> Noted {
        Noted::probed(|_| ())
    }
    fn probed(probe: impl Fn(&str) + Send + Sync + 'static) -> Noted {
        Noted { log: Log { entries: Arc::default(), probe: Arc::new(probe) }, fail_at: None, lying_sinks: false, boasting_source: false, corrupt_tick: None }
    }
    fn entries(&self) -> Vec<String> {
        self.log.entries.lock().unwrap().clone()
    }
    fn of(&self, seam: &str) -> Vec<String> {
        self.entries().into_iter().filter(|e| e.split(' ').next() == Some(seam)).collect()
    }
    fn make(&self, method: &'static str) -> Result<Log, NcError> {
        self.log.note(format!("make {method}"));
        if self.fail_at == Some(method) {
            return Err(own_error());
        }
        Ok(self.log.clone())
    }
}

/// An error no function of this leaf or the engine makes.
fn own_error() -> NcError {
    NcError { exit_code: 99, op_index: Some(3), ..NcError::new("TEST-E-WRAPPER", "the wrapper's own words") }
}

struct NotedSource(FileSource, Log, bool);
struct NotedSink(FileSink, Log, &'static str, bool);
struct NotedStorage(FsStorage, Log);
struct NotedTick {
    inner: Settlement,
    log: Log,
    corrupt: Option<u32>,
    calls: u32,
}

impl Source for NotedSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.1.note(format!("source pull {}", buf.len()));
        self.0.pull(buf).map(|n| n + usize::from(self.2))
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.1.note(format!("source seek {record_index}"));
        self.0.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.1.note("source len_records".into());
        self.0.len_records()
    }
    fn sidecar_offset(&self) -> u64 {
        self.1.note("source sidecar_offset".into());
        self.0.sidecar_offset()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.1.note(format!("source restore_sidecar {committed}"));
        self.0.restore_sidecar(committed)
    }
}

impl Sink for NotedSink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.1.note(format!("{} push {}", self.2, recs.len()));
        self.0.push(recs)
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.1.note(format!("{} sync", self.2));
        self.0.sync()
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.1.note(format!("{} truncate {record_count}", self.2));
        self.0.truncate(record_count)
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.1.note(format!("{} len_records", self.2));
        if self.3 {
            return Ok(0);
        }
        self.0.len_records()
    }
}

fn name_of(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

impl Storage for NotedStorage {
    type File = File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<File> {
        self.1.note(format!("storage open {} {mode:?}", name_of(path)));
        self.0.open(path, mode)
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.1.note(format!("storage exists {}", name_of(path)));
        self.0.exists(path)
    }
    fn len(&mut self, f: &mut File) -> std::io::Result<u64> {
        self.1.note("storage len".into());
        self.0.len(f)
    }
    fn set_len(&mut self, f: &mut File, len: u64) -> std::io::Result<()> {
        self.1.note(format!("storage set_len {len}"));
        self.0.set_len(f, len)
    }
    fn write_at(&mut self, f: &mut File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        self.1.note(format!("storage write_at {offset} {}", buf.len()));
        self.0.write_at(f, offset, buf)
    }
    fn read_at(&mut self, f: &mut File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.1.note(format!("storage read_at {offset} {}", buf.len()));
        self.0.read_at(f, offset, buf)
    }
    fn sync_data(&mut self, f: &mut File) -> std::io::Result<()> {
        self.1.note("storage sync_data".into());
        self.0.sync_data(f)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.1.note(format!("storage rename {} {}", name_of(from), name_of(to)));
        self.0.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.1.note("storage sync_dir".into());
        self.0.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.1.note(format!("storage remove {}", name_of(path)));
        self.0.remove(path)
    }
}

impl TickHandler for NotedTick {
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        self.log.note(format!("tick {tick_id}"));
        self.calls += 1;
        if self.corrupt == Some(self.calls) {
            // AUTH.window_base of account 0 above its window_next.
            let mut auth = state.read_slot(1);
            auth[2..4].copy_from_slice(&9u16.to_le_bytes());
            state.write_slot(1, &auth);
        }
        self.inner.on_tick(tick_id, timestamp_ns, state);
    }
}

impl Wrappers for Noted {
    type Source = NotedSource;
    type Egress = NotedSink;
    type Dlq = NotedSink;
    type Storage = NotedStorage;
    type Tick = NotedTick;
    fn source(&mut self, inner: FileSource) -> Result<NotedSource, NcError> {
        Ok(NotedSource(inner, self.make("source")?, self.boasting_source))
    }
    fn egress(&mut self, inner: FileSink) -> Result<NotedSink, NcError> {
        Ok(NotedSink(inner, self.make("egress")?, "egress", self.lying_sinks))
    }
    fn dlq(&mut self, inner: FileSink) -> Result<NotedSink, NcError> {
        Ok(NotedSink(inner, self.make("dlq")?, "dlq", self.lying_sinks))
    }
    fn storage(&mut self, inner: FsStorage) -> Result<NotedStorage, NcError> {
        Ok(NotedStorage(inner, self.make("storage")?))
    }
    fn tick(&mut self, inner: Settlement) -> Result<NotedTick, NcError> {
        Ok(NotedTick { inner, log: self.make("tick")?, corrupt: self.corrupt_tick, calls: 0 })
    }
}

/// The same pipeline without `start` around it.
fn run_bare(dir: &Path, options: &Options, noted: &mut Noted) -> Result<RunReport, NcError> {
    let manifest = Manifest::read(&dir.join("ingress.manifest")).unwrap();
    let seams = Seams {
        source: noted.source(FileSource::open(&dir.join("ingress.bin"))?)?,
        egress: noted.egress(FileSink::open_lazy(&dir.join("egress.bin"))?)?,
        dlq: noted.dlq(FileSink::open_lazy(&dir.join("dlq.bin"))?)?,
        storage: noted.storage(FsStorage)?,
    };
    assemble(&manifest, options, &dir.join("sp"), seams, |settlement| noted.tick(settlement))?.run()
}

// ---------------------------------------------------------------- refusals

/// `start` must refuse. It has then called no wrapper, changed no file and added none but an empty `lock`.
fn refused(dir: &Path, options: &Options, code: &str, exit_code: i32) -> NcError {
    let before = snapshot(dir);
    let mut noted = Noted::new();
    let e = start(dir, options, &NONE, &mut noted).expect_err("start must refuse");
    assert_code(&e, code, exit_code);
    assert_eq!(noted.entries(), Vec::<String>::new(), "a refused start calls no wrapper");
    let mut after = snapshot(dir);
    if !before.contains_key("lock") {
        assert_eq!(after.remove("lock"), Some(Some(Vec::new())), "the lock was taken first");
    }
    assert_eq!(after, before);
    drop(lock_dir(dir).expect("a refused start has released the lock"));
    e
}

/// A refusal of steps 2 to 6: `check_inputs` and `start` must give the same error, and `check_inputs` must leave
/// not even a `lock`.
fn refused_by_both(dir: &Path, options: &Options, code: &str, exit_code: i32) -> NcError {
    let before = snapshot(dir);
    let checked = check_inputs(dir, options).expect_err("check_inputs must refuse");
    assert_eq!(snapshot(dir), before, "check_inputs only reads");
    let started = refused(dir, options, code, exit_code);
    assert_eq!((checked.code, checked.exit_code, &checked.detail), (started.code, started.exit_code, &started.detail));
    started
}

// ---------------------------------------------------------------- errors

/// The table of `engine-design.md` §5.6.
#[test]
fn every_code_name_of_this_leaf_has_the_exit_code_of_the_table() {
    let table = [
        ("CARD-E-LOCKED", 75),
        ("CARD-E-MANIFEST", 65),
        ("CARD-E-INGRESS-MISMATCH", 65),
        ("CARD-E-STREAM-END", 65),
        ("CARD-E-IMAGE-FOREIGN", 65),
        ("CARD-E-IMAGE-UNTAGGED", 65),
        ("CARD-E-SINK-MISSING", 65),
        ("CARD-E-FILE-KIND", 65),
        ("CARD-E-CHANGED", 65),
    ];
    for (code, exit_code) in table {
        let e = refusal(code, "why");
        assert_code(&e, code, exit_code);
        assert_eq!(e.detail, "why");
        assert!(e.op_index.is_none() && e.sequence_id.is_none() && e.report.is_none() && !e.after_restore);
    }
}

// ---------------------------------------------------------------- the lock

// @spec NC-GYM-CARD-ENGINE-RUN-020
#[test]
fn a_run_directory_that_does_not_exist_is_missing_input_and_is_not_created() {
    let parent = scratch("no-dir");
    let dir = parent.join("absent");
    let mut noted = Noted::new();
    assert_code(&start(&dir, &Options::default(), &NONE, &mut noted).unwrap_err(), "NC-E-INPUT-MISSING", 66);
    assert_code(&lock_dir(&dir).unwrap_err(), "NC-E-INPUT-MISSING", 66);
    assert!(snapshot(&parent).is_empty() && noted.entries().is_empty());
}

// @spec NC-GYM-CARD-ENGINE-RUN-101
#[test]
fn a_run_directory_that_is_a_file_or_lies_below_one_is_missing_input() {
    let parent = scratch("dir-is-file");
    write(&parent, "file", b"not a directory");
    let before = snapshot(&parent);
    for path in [parent.join("file"), parent.join("file/below")] {
        assert_code(&start(&path, &Options::default(), &NONE, &mut Noted::new()).unwrap_err(), "NC-E-INPUT-MISSING", 66);
        assert_code(&lock_dir(&path).unwrap_err(), "NC-E-INPUT-MISSING", 66);
    }
    assert_eq!(snapshot(&parent), before);
}

// @spec NC-GYM-CARD-ENGINE-RUN-022, NC-GYM-CARD-ENGINE-RUN-105
#[test]
fn locking_a_directory_creates_an_empty_lock_file_and_nothing_else() {
    let dir = scratch("lock-created");
    let lock = lock_dir(&dir).unwrap();
    let want = BTreeMap::from([("lock".to_owned(), Some(Vec::new()))]);
    assert_eq!(snapshot(&dir), want);
    drop(lock);
    assert_eq!(snapshot(&dir), want);
}

/// Seen from outside: a plain `try_lock` on the file and `lock_dir` keep each other out.
// @spec NC-GYM-CARD-ENGINE-RUN-102
#[test]
fn the_lock_is_the_one_file_try_lock_takes_on_the_file_lock() {
    let dir = scratch("lock-kind");
    let held = lock_dir(&dir).unwrap();
    let other = File::open(dir.join("lock")).unwrap();
    assert!(matches!(other.try_lock(), Err(std::fs::TryLockError::WouldBlock)));
    assert!(matches!(other.try_lock_shared(), Err(std::fs::TryLockError::WouldBlock)), "the lock is exclusive");
    drop(held);
    other.try_lock().unwrap();
    assert_code(&lock_dir(&dir).unwrap_err(), "CARD-E-LOCKED", 75);
}

/// Seen from outside, as above, now on the directory itself.
// @spec NC-GYM-CARD-ENGINE-RUN-150, NC-GYM-CARD-ENGINE-RUN-104
#[test]
fn the_directory_itself_is_locked_beside_the_file_lock() {
    let dir = scratch("lock-directory");
    let held = lock_dir(&dir).unwrap();
    let other = File::open(&dir).unwrap();
    assert!(matches!(other.try_lock(), Err(std::fs::TryLockError::WouldBlock)));
    assert!(matches!(other.try_lock_shared(), Err(std::fs::TryLockError::WouldBlock)), "the lock is exclusive");
    drop(held);
    other.try_lock().expect("released with the `DirLock`");
    assert_code(&lock_dir(&dir).unwrap_err(), "CARD-E-LOCKED", 75);
    other.unlock().unwrap();
    drop(lock_dir(&dir).expect("the refused attempt has kept no lock"));
}

// @spec NC-GYM-CARD-ENGINE-RUN-151, NC-GYM-CARD-ENGINE-RUN-023, NC-GYM-CARD-ENGINE-RUN-103
#[test]
fn a_directory_stays_locked_when_the_file_lock_is_removed_or_replaced() {
    for replace in [false, true] {
        let dir = good_dir("lock-gone");
        let held = lock_dir(&dir).unwrap();
        for _ in 0..2 {
            if replace {
                write(&dir, "another", b"");
                std::fs::rename(dir.join("another"), dir.join("lock")).unwrap();
            } else {
                remove(&dir, "lock");
            }
            assert_code(&lock_dir(&dir).unwrap_err(), "CARD-E-LOCKED", 75);
            let mut noted = Noted::new();
            assert_code(&start(&dir, &Options::default(), &NONE, &mut noted).unwrap_err(), "CARD-E-LOCKED", 75);
            assert!(noted.entries().is_empty());
        }
        drop(held);
        assert_eq!(start(&dir, &Options::default(), &ALL, &mut NoWrappers).unwrap().verdict, Verdict::Pass);
        assert_eq!(snapshot(&dir)["lock"], Some(Vec::new()));
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-103, NC-GYM-CARD-ENGINE-RUN-104
#[test]
fn a_second_lock_in_the_same_process_is_refused_until_the_first_is_dropped() {
    let dir = scratch("lock-twice");
    let first = lock_dir(&dir).unwrap();
    for _ in 0..2 {
        assert_code(&lock_dir(&dir).unwrap_err(), "CARD-E-LOCKED", 75);
    }
    let elsewhere = lock_dir(&scratch("lock-twice-other")).expect("another directory has a lock of its own");
    drop(first);
    drop(lock_dir(&dir).unwrap());
    drop(lock_dir(&dir).unwrap());
    drop(elsewhere);
}

/// The directory holds nothing a run needs and the options are wrong, so any other check made first would show.
// @spec NC-GYM-CARD-ENGINE-RUN-023, NC-GYM-CARD-ENGINE-RUN-021, NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn start_on_a_locked_directory_is_refused_for_the_lock_before_any_other_check() {
    let dir = scratch("start-locked");
    let held = lock_dir(&dir).unwrap();
    let before = snapshot(&dir);
    for options in [Options::default(), topology(Some(&[9]), Some(0), Some(3))] {
        let mut noted = Noted::new();
        assert_code(&start(&dir, &options, &NONE, &mut noted).unwrap_err(), "CARD-E-LOCKED", 75);
        assert!(noted.entries().is_empty());
    }
    assert_eq!(snapshot(&dir), before);
    drop(held);
    assert_code(&start(&dir, &Options::default(), &NONE, &mut Noted::new()).unwrap_err(), "NC-E-INPUT-MISSING", 66);
}

// @spec NC-GYM-CARD-ENGINE-RUN-024
#[test]
fn a_lock_file_that_cannot_be_opened_is_an_io_error() {
    let dir = scratch("lock-is-dir");
    std::fs::create_dir(dir.join("lock")).unwrap();
    assert_code(&lock_dir(&dir).unwrap_err(), "NC-E-IO", 74);
    assert_code(&start(&dir, &Options::default(), &NONE, &mut Noted::new()).unwrap_err(), "NC-E-IO", 74);
}

/// A directory without the right to read it can still take the file `lock`. Root may read it all the same.
// @spec NC-GYM-CARD-ENGINE-RUN-152
#[test]
fn a_directory_that_cannot_be_opened_is_an_io_error() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("dir-unreadable");
    let allow = |mode| std::fs::set_permissions(&dir, PermissionsExt::from_mode(mode)).unwrap();
    allow(0o300);
    let readable = File::open(&dir).is_ok();
    let locked = lock_dir(&dir).map(|_| ());
    allow(0o700);
    if !readable {
        assert_code(&locked.unwrap_err(), "NC-E-IO", 74);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-027, NC-GYM-CARD-ENGINE-RUN-105
#[test]
fn a_lock_file_that_holds_bytes_keeps_them_and_stays() {
    let dir = scratch("lock-bytes");
    write(&dir, "lock", b"left by someone");
    let before = snapshot(&dir);
    drop(lock_dir(&dir).unwrap());
    assert_eq!(snapshot(&dir), before);
    refused(&dir, &Options::default(), "NC-E-INPUT-MISSING", 66);
    assert_eq!(snapshot(&dir), before);
}

// @spec NC-GYM-CARD-ENGINE-RUN-026
#[test]
fn start_releases_the_lock_when_it_refuses() {
    let dir = scratch("released-on-error");
    for options in [Options::default(), stop_at(0)] {
        start(&dir, &options, &NONE, &mut NoWrappers).unwrap_err();
        drop(lock_dir(&dir).unwrap());
    }
}

// ---------------------------------------------------------------- another process

const ROLE: &str = "CARD_RUN_START_ROLE";
const DIR: &str = "CARD_RUN_START_DIR";

/// This test program again, running only the test below in the given role.
fn helper(role: &str, dir: &Path) -> Command {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["--exact", "the_other_process_of_the_tests_that_need_one", "--include-ignored", "--nocapture", "--test-threads=1"]);
    c.env(ROLE, role).env(DIR, dir).stdin(Stdio::piped()).stdout(Stdio::piped());
    c
}

/// Starts a helper that takes the lock and waits until it is killed.
fn holder(role: &str, dir: &Path) -> Child {
    let mut child = helper(role, dir).spawn().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    assert!(lines.any(|l| l.unwrap().contains("HOLDING")), "the helper ended without taking the lock");
    child
}

fn hold_until_killed() {
    println!("HOLDING");
    std::io::stdout().flush().unwrap();
    let _ = std::io::stdin().read(&mut [0]);
}

/// What `f` prints stands between two marks, on both streams.
fn between_marks(f: impl FnOnce()) {
    println!("<<<");
    eprintln!("<<<");
    f();
    println!(">>>");
    eprintln!(">>>");
}

fn printed_between_marks(role: &str, dir: &Path) -> [String; 2] {
    let o = helper(role, dir).stdin(Stdio::null()).stderr(Stdio::piped()).output().unwrap();
    assert!(o.status.success(), "{o:?}");
    [o.stdout, o.stderr].map(|bytes| {
        let text = String::from_utf8(bytes).unwrap();
        text.split_once("<<<\n").unwrap().1.split_once(">>>\n").unwrap().0.to_owned()
    })
}

#[test]
#[ignore = "helper process of other tests; does nothing by itself"]
fn the_other_process_of_the_tests_that_need_one() {
    let (Ok(role), Some(dir)) = (std::env::var(ROLE), std::env::var_os(DIR)) else { return };
    let dir = PathBuf::from(dir);
    match role.as_str() {
        "lock" => {
            let _lock = lock_dir(&dir).unwrap();
            hold_until_killed();
        }
        "start" => {
            let mut noted = Noted::probed(|entry| {
                if entry.starts_with("source pull") {
                    hold_until_killed();
                }
            });
            let _ = start(&dir, &Options::default(), &NONE, &mut noted);
        }
        "quiet-refusal" => between_marks(|| {
            start(&dir, &Options::default(), &NONE, &mut NoWrappers).unwrap_err();
        }),
        "quiet-run" => between_marks(|| {
            start(&dir, &Options::default(), &Expected { last_epoch: Some(77), ..NONE }, &mut NoWrappers).unwrap();
        }),
        other => panic!("{other}"),
    }
}

/// `Child::kill` is SIGKILL.
// @spec NC-GYM-CARD-ENGINE-RUN-103, NC-GYM-CARD-ENGINE-RUN-023
#[test]
fn a_lock_held_by_another_process_refuses_lock_dir_and_start_until_that_process_dies() {
    let dir = scratch("lock-other-process");
    let mut child = holder("lock", &dir);
    let locked = [lock_dir(&dir).unwrap_err(), start(&dir, &Options::default(), &NONE, &mut Noted::new()).unwrap_err()];
    child.kill().unwrap();
    child.wait().unwrap();
    for e in locked {
        assert_code(&e, "CARD-E-LOCKED", 75);
    }
    drop(lock_dir(&dir).expect("the kernel released the lock with the process"));
}

// @spec NC-GYM-CARD-ENGINE-RUN-151
#[test]
fn a_lock_held_by_another_process_outlasts_the_file_lock() {
    let dir = scratch("lock-gone-other-process");
    let mut child = holder("lock", &dir);
    remove(&dir, "lock");
    let locked = lock_dir(&dir).map(|_| ());
    child.kill().unwrap();
    child.wait().unwrap();
    assert_code(&locked.unwrap_err(), "CARD-E-LOCKED", 75);
    drop(lock_dir(&dir).expect("the kernel released the lock with the process"));
}

// @spec NC-GYM-CARD-ENGINE-RUN-028
#[test]
fn a_start_killed_while_it_runs_leaves_a_directory_the_next_start_can_lock_and_run() {
    let dir = good_dir("start-killed");
    let mut child = holder("start", &dir);
    let while_running = start(&dir, &Options::default(), &NONE, &mut Noted::new()).unwrap_err();
    child.kill().unwrap();
    child.wait().unwrap();
    assert_code(&while_running, "CARD-E-LOCKED", 75);
    assert_eq!(start(&dir, &Options::default(), &ALL, &mut NoWrappers).unwrap().verdict, Verdict::Pass);
}

// @spec NC-GYM-CARD-ENGINE-RUN-093
#[test]
fn a_refused_start_prints_nothing() {
    assert_eq!(printed_between_marks("quiet-refusal", &scratch("quiet-refusal")), ["", ""]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-093
#[test]
fn a_run_prints_nothing_even_when_its_verdict_is_a_failure() {
    assert_eq!(printed_between_marks("quiet-run", &good_dir("quiet-run")), ["", ""]);
}

// ---------------------------------------------------------------- options

/// All four options share a code name and an exit code; the message names the option.
/// `dir` is a scratch name of the calling test alone, since tests run side by side.
fn option_refused(dir: &str, options: &Options, names: &str) {
    let e = options.validate().unwrap_err();
    assert_code(&e, "NC-E-USAGE", 64);
    for option in ["partition", "batch_size", "ring_capacity", "stop_at_epoch"] {
        assert_eq!(e.detail.contains(option), option == names, "{options:?}: {e}");
    }
    let dir = scratch(dir);
    assert_eq!(refused_by_both(&dir, options, "NC-E-USAGE", 64).detail, e.detail);
}

/// Whatever the version: the options are judged before the manifest is looked for.
// @spec NC-GYM-CARD-ENGINE-RUN-029, NC-GYM-CARD-ENGINE-RUN-134, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_partition_that_splits_neither_three_nor_four_operators_into_nonempty_stages_is_refused() {
    let bad: [&[usize]; 13] =
        [&[], &[0], &[2], &[5], &[1, 1], &[0, 3], &[0, 4], &[1, 0, 2], &[1, 0, 3], &[3, 2], &[1, 1, 1, 1, 1], &[usize::MAX, 4], &[usize::MAX, 5]];
    for partition in bad {
        option_refused("options-partition", &topology(Some(partition), None, None), "partition");
    }
}

/// The partition is judged once the version is known: after the manifest, before the stream.
// @spec NC-GYM-CARD-ENGINE-RUN-029, NC-GYM-CARD-ENGINE-RUN-045, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_partition_of_four_operators_is_refused_below_version_5_when_the_manifest_is_read_and_before_the_stream() {
    let four: [&[usize]; 8] = [&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]];
    for (i, partition) in four.into_iter().enumerate() {
        let options = topology(Some(partition), None, None);
        options.validate().unwrap();
        let dir = good_dir(&format!("options-four-{i}"));
        if i % 2 == 1 {
            to_version_2(&dir);
        }
        write(&dir, "ingress.bin", b"short");
        let e = refused_by_both(&dir, &options, "NC-E-USAGE", 64);
        assert!(e.detail.contains("partition") && e.detail.contains("the 3 operators"), "{e}");
        let text = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
        write(&dir, "ingress.manifest", text.replace("format = 1", "format = 2").as_bytes());
        refused_by_both(&dir, &options, "CARD-E-MANIFEST", 65);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-030, NC-GYM-CARD-ENGINE-RUN-134, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_batch_size_outside_its_range_is_refused() {
    for batch_size in [0, (1 << 20) + 1, usize::MAX] {
        option_refused("options-batch", &topology(None, Some(batch_size), None), "batch_size");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-031, NC-GYM-CARD-ENGINE-RUN-134, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_ring_capacity_that_is_no_power_of_two_in_its_range_is_refused() {
    for ring_capacity in [0, 3, 1_000, (1 << 20) - 1, 1 << 21, usize::MAX] {
        option_refused("options-ring", &topology(None, None, Some(ring_capacity)), "ring_capacity");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-032, NC-GYM-CARD-ENGINE-RUN-134, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_stop_epoch_of_zero_is_refused() {
    option_refused("options-stop", &stop_at(0), "stop_at_epoch");
}

// @spec NC-GYM-CARD-ENGINE-RUN-134
#[test]
fn options_in_range_are_accepted_up_to_their_bounds() {
    Options::default().validate().unwrap();
    for partition in [&[3][..], &[2, 1], &[1, 2], &[1, 1, 1], &[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]] {
        topology(Some(partition), None, None).validate().unwrap();
    }
    for size in [1, 2, 4_096, 1 << 20] {
        topology(None, Some(size), Some(size)).validate().unwrap();
    }
    topology(None, Some(7), None).validate().unwrap();
    for epoch in [1, u64::MAX] {
        stop_at(epoch).validate().unwrap();
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-045, NC-GYM-CARD-ENGINE-RUN-134
#[test]
fn a_bad_partition_is_reported_before_a_bad_batch_size() {
    option_refused("options-partition-first", &topology(Some(&[2]), Some(0), None), "partition");
}

// @spec NC-GYM-CARD-ENGINE-RUN-045, NC-GYM-CARD-ENGINE-RUN-134
#[test]
fn a_bad_batch_size_is_reported_before_a_bad_ring_capacity() {
    option_refused("options-batch-first", &topology(None, Some(0), Some(3)), "batch_size");
}

// @spec NC-GYM-CARD-ENGINE-RUN-045, NC-GYM-CARD-ENGINE-RUN-134
#[test]
fn a_bad_ring_capacity_is_reported_before_a_stop_epoch_of_zero() {
    option_refused("options-ring-first", &Options { stop_at_epoch: Some(0), ..topology(None, None, Some(3)) }, "ring_capacity");
}

/// The directory is empty, so the manifest is missing too.
// @spec NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_stop_epoch_of_zero_is_reported_before_a_missing_manifest() {
    refused_by_both(&scratch("stop-before-manifest"), &stop_at(0), "NC-E-USAGE", 64);
}

/// `validate` is given no path; the scan holds its body to the values of the options.
// @spec NC-GYM-CARD-ENGINE-RUN-135
#[test]
fn validating_options_touches_no_file() {
    Options::default().validate().unwrap();
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/run/options.rs")).unwrap();
    let body = source.split_once("pub fn validate(&self)").unwrap().1.split_once("\n    }\n").unwrap().0;
    for word in ["fs::", "File", "Path", "open(", "Storage"] {
        assert!(!body.contains(word), "{word}");
    }
}

// ---------------------------------------------------------------- opening the two input files

// @spec NC-GYM-CARD-ENGINE-RUN-033, NC-GYM-CARD-ENGINE-RUN-136, NC-GYM-CARD-ENGINE-RUN-140, NC-GYM-CARD-RULES-WIRE-116
#[test]
fn a_directory_without_a_manifest_is_missing_input_and_no_other_run_tag_takes_its_place() {
    let dir = good_dir("no-manifest");
    write(&dir, "egress.bin", &[7; 256]);
    remove(&dir, "ingress.manifest");
    let e = refused_by_both(&dir, &Options::default(), "NC-E-INPUT-MISSING", 66);
    assert!(e.detail.contains("ingress.manifest"), "{e}");
}

// @spec NC-GYM-CARD-ENGINE-RUN-034, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_directory_without_a_stream_is_missing_input() {
    let dir = good_dir("no-ingress");
    remove(&dir, "ingress.bin");
    let e = refused_by_both(&dir, &Options::default(), "NC-E-INPUT-MISSING", 66);
    assert!(e.detail.contains("ingress.bin"), "{e}");
}

// @spec NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_missing_manifest_is_reported_before_a_missing_stream() {
    let e = refused_by_both(&scratch("neither-input"), &Options::default(), "NC-E-INPUT-MISSING", 66);
    assert!(e.detail.contains("ingress.manifest") && !e.detail.contains("ingress.bin"), "{e}");
}

// @spec NC-GYM-CARD-ENGINE-RUN-106, NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_missing_stream_is_reported_before_a_manifest_that_would_be_refused() {
    let dir = scratch("missing-before-content");
    for text in [&b"no manifest at all"[..], b"", &[0xFF, 0xFE]] {
        write(&dir, "ingress.manifest", text);
        let e = refused_by_both(&dir, &Options::default(), "NC-E-INPUT-MISSING", 66);
        assert!(e.detail.contains("ingress.bin"), "{e}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-044, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn an_input_that_exists_and_cannot_be_opened_as_a_file_is_an_io_error() {
    for file in ["ingress.manifest", "ingress.bin"] {
        let dir = good_dir("input-is-a-loop");
        remove(&dir, file);
        std::os::unix::fs::symlink(file, dir.join(file)).unwrap();
        assert!(refused_by_both(&dir, &Options::default(), "NC-E-IO", 74).detail.contains(file));
        remove(&dir, file);
        std::fs::create_dir(dir.join(file)).unwrap();
        assert!(refused_by_both(&dir, &Options::default(), "NC-E-IO", 74).detail.contains(file));
    }
}

/// Opening a directory succeeds on Linux; it counts as a failure to open all the same.
// @spec NC-GYM-CARD-ENGINE-RUN-106, NC-GYM-CARD-ENGINE-RUN-044, NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn an_input_that_is_a_directory_is_reported_at_the_opening_and_so_before_the_manifest_is_judged() {
    let dir = scratch("directory-before-content");
    write(&dir, "ingress.manifest", b"no manifest at all");
    std::fs::create_dir(dir.join("ingress.bin")).unwrap();
    assert!(refused_by_both(&dir, &Options::default(), "NC-E-IO", 74).detail.contains("ingress.bin"));
    // The manifest is opened first: a directory in its place wins over a stream that is missing.
    let dir = scratch("directory-before-missing");
    std::fs::create_dir(dir.join("ingress.manifest")).unwrap();
    assert!(refused_by_both(&dir, &Options::default(), "NC-E-IO", 74).detail.contains("ingress.manifest"));
}

/// `check_inputs` makes no directory test of its own before the options.
// @spec NC-GYM-CARD-ENGINE-RUN-138
#[test]
fn check_inputs_on_a_path_that_is_no_directory_is_missing_input_after_the_options() {
    let parent = scratch("check-no-dir");
    write(&parent, "file", b"not a directory");
    let before = snapshot(&parent);
    for path in [parent.join("absent"), parent.join("file"), parent.join("file/below")] {
        assert_code(&check_inputs(&path, &Options::default()).unwrap_err(), "NC-E-INPUT-MISSING", 66);
        assert_code(&check_inputs(&path, &stop_at(0)).unwrap_err(), "NC-E-USAGE", 64);
    }
    assert_eq!(snapshot(&parent), before);
}

// @spec NC-GYM-CARD-ENGINE-RUN-139
#[test]
fn check_inputs_gives_the_same_refusal_while_the_directory_is_locked() {
    let dir = scratch("check-locked");
    let free = check_inputs(&dir, &Options::default()).unwrap_err();
    let _held = lock_dir(&dir).unwrap();
    let locked = check_inputs(&dir, &Options::default()).unwrap_err();
    assert_code(&locked, "NC-E-INPUT-MISSING", 66);
    assert_eq!(locked.detail, free.detail);
}

// ---------------------------------------------------------------- manifest and stream, through the reader

// @spec NC-GYM-CARD-ENGINE-RUN-137, NC-GYM-CARD-ENGINE-RUN-139, NC-GYM-CARD-ENGINE-RUN-140
#[test]
fn check_inputs_returns_the_parsed_manifest_and_leaves_the_directory_alone_locked_or_not() {
    let dir = good_dir("check-good");
    let before = snapshot(&dir);
    let manifest = check_inputs(&dir, &Options::default()).unwrap();
    assert_eq!(snapshot(&dir), before, "not even a lock");
    assert_eq!(manifest, Manifest::parse(&before["ingress.manifest"].clone().unwrap()).unwrap());
    let _held = lock_dir(&dir).unwrap();
    assert_eq!(check_inputs(&dir, &topology(Some(&[1, 2]), Some(1), Some(1))).unwrap(), manifest);
}

// @spec NC-GYM-CARD-ENGINE-RUN-035, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_manifest_outside_the_grammar_is_refused_with_this_leafs_code_name() {
    let dir = good_dir("manifest-grammar");
    let text = std::fs::read(dir.join("ingress.manifest")).unwrap();
    for bad in [&b""[..], b"no manifest at all", &[0xFF, 0xFE], &text[..text.len() - 1], &[&text[..], b"\n"].concat()] {
        write(&dir, "ingress.manifest", bad);
        refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
    }
    // The same with a hash that is right, so that the grammar itself refuses.
    for lines in ["", "no manifest at all\n", &format!("{}\n", unstated(std::str::from_utf8(&text).unwrap()))] {
        write(&dir, "ingress.manifest", stated(lines).as_bytes());
        let e = refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
        assert!(!e.detail.contains("generate the stream again"), "{e}");
    }
}

/// The directory holds outputs and an image of an earlier run; `refused` compares every byte.
// @spec NC-GYM-CARD-ENGINE-RUN-037, NC-GYM-CARD-ENGINE-RUN-136, NC-GYM-CARD-RULES-WIRE-009
#[test]
fn a_run_refused_for_a_parameter_applies_no_record_and_changes_no_output_and_no_table() {
    let (accounts, approvals) = ("accounts = 2\n", "approvals_per_account = 4\n");
    let edits: [&[(&str, &str)]; 9] = [
        &[(accounts, "accounts = 0\n")],
        &[("start_date = 2028-01-01\n", "start_date = 1970-01-01\n")],
        &[("end_date = 2028-01-31\n", "end_date = 2027-12-31\n")],
        &[("end_date = 2028-01-31\n", "end_date = 2099-12-31\n")],
        &[(approvals, "approvals_per_account = 0\n")],
        &[(approvals, "approvals_per_account = 65536\n")],
        &[("issuers = 4\n", "issuers = 0\n")],
        &[("issuers = 4\n", "issuers = 65536\n")],
        &[(accounts, "accounts = 4294967295\n"), (approvals, "approvals_per_account = 65535\n")],
    ];
    for edit in edits {
        let dir = good_dir("bad-parameter");
        for file in ["egress.bin", "dlq.bin", "sp.a", "sp.b"] {
            write(&dir, file, format!("the bytes of {file}").as_bytes());
        }
        for (from, to) in edit {
            edit_manifest(&dir, &format!("\n{from}"), &format!("\n{to}"));
        }
        refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-187, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_manifest_changed_before_the_first_run_is_refused_as_damaged_whichever_line_was_changed() {
    let dir = good_dir("damaged-manifest");
    let good = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
    for (from, to) in [
        ("clearings_beyond_range = 0\n", "clearings_beyond_range = 1\n"),
        ("seed = 0000000000000007\n", "seed = 0000000000000006\n"),
        ("generator_version = 1\n", "generator_version = 3\n"),
        // Not a version this program does not know: nobody wrote that line.
        ("rules_version = 1\n", "rules_version = 6\n"),
        ("format = 1\n", "format = 3\n"),
    ] {
        assert_eq!(good.matches(from).count(), 1, "{from}");
        write(&dir, "ingress.manifest", good.replace(from, to).as_bytes());
        let e = refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
        assert!(e.detail.contains("generate the stream again") && !e.detail.contains("rules_version"), "{e}");
    }
    write(&dir, "ingress.manifest", unstated(&good).as_bytes());
    let e = refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
    assert!(e.detail.contains("generate the stream again"), "{e}");
}

// @spec NC-GYM-CARD-ENGINE-RUN-036, NC-GYM-CARD-ENGINE-RUN-038, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_manifest_of_another_rules_version_or_with_a_wrong_derived_line_is_refused() {
    let edits = [
        ("rules_version = 1\n", "rules_version = 0\n"),
        ("rules_version = 1\n", "rules_version = 6\n"),
        ("statements_per_account = 1\n", "statements_per_account = 2\n"),
        ("slot_count = 15\n", "slot_count = 16\n"),
    ];
    for (from, to) in edits {
        let dir = good_dir("manifest-content");
        edit_manifest(&dir, from, to);
        let e = refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
        // The reader accepts each of these texts, so it is this leaf that names the line.
        assert!(e.detail.contains(from.split(" = ").next().unwrap()), "{e}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-037, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_manifest_of_version_3_or_4_with_a_late_fee_out_of_range_is_refused_and_one_at_the_limit_runs() {
    for to_version in [to_version_3, to_version_4] {
        for (line, amount) in [("late_fee_first = 2000\n", "late_fee_first"), ("late_fee_repeat = 2900\n", "late_fee_repeat")] {
            let dir = good_dir("bad-late-fee");
            to_version(&dir);
            edit_manifest(&dir, line, &format!("{amount} = 65536\n"));
            refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
            edit_manifest(&dir, &format!("{amount} = 65536\n"), &format!("{amount} = 65535\n"));
            assert_eq!(start(&dir, &Options::default(), &NONE, &mut NoWrappers).unwrap().verdict, Verdict::Pass, "{amount}");
        }
    }
}

/// Three epochs without a TICK after the first; account 1 pays 700 cents in the third.
fn stream_with_a_payment() -> Vec<WireRecord> {
    let mut payment = data(5, 200, START_NS + 1, 4, 700);
    payment.set_payload_u32(0, 2);
    payment.set_payload_u16(4, 6);
    vec![
        open_account(0),
        open_account(1),
        control(status::TICK, 1, START_NS),
        control(status::CHECKPOINT, 1, START_NS),
        control(status::CHECKPOINT, 2, START_NS),
        sealed(payment),
        control(status::CHECKPOINT, 3, START_NS + 2),
        control(status::END_OF_STREAM, 0, START_NS + 3),
    ]
}

/// Turns the version 1 manifest of a directory into that of the same stream under version 2.
fn to_version_2(dir: &Path) {
    let settings = "payer_classes = full:1\npayment_lead_weights = 1\npayment_late_max_days = 10\npayment_stop_max = 6\n\
                    payment_over_max = 20000\npayment_split_permille = 100\npayment_edge_permille = 100\n";
    for (from, to) in [
        ("rules_version = 1\n", "rules_version = 2\n".to_string()),
        ("prompt_max_s = 600\n", format!("prompt_max_s = 600\n{settings}")),
        ("records_clearing = 0\n", "records_clearing = 0\nrecords_payment = 1\n".to_string()),
        ("clearings_beyond_range = 0\n", "clearings_beyond_range = 0\npayments = 1\npayments_beyond_range = 0\n".to_string()),
    ] {
        edit_manifest(dir, from, &to);
    }
}

/// Turns the version 1 manifest of a directory into that of the same stream under version 3, with fee amounts that are
/// not the defaults.
fn to_version_3(dir: &Path) {
    to_version_2(dir);
    edit_manifest(dir, "rules_version = 2\n", "rules_version = 3\n");
    edit_manifest(dir, "payment_edge_permille = 100\n", "payment_edge_permille = 100\nlate_fee_first = 2000\nlate_fee_repeat = 2900\n");
}

/// The same under version 4, with a term of five days, the least that the manifest's five clearing lags allow.
fn to_version_4(dir: &Path) {
    to_version_3(dir);
    edit_manifest(dir, "rules_version = 3\n", "rules_version = 4\n");
    edit_manifest(dir, "late_fee_repeat = 2900\n", "late_fee_repeat = 2900\nhold_days = 5\nuncleared_permille = 10\n");
    edit_manifest(dir, "payments_beyond_range = 0\n", "payments_beyond_range = 0\napprovals_never_cleared = 0\n");
}

/// Runs `dir` to its end; returns the number of dead letters and bytes `32..40` of account 1's LEDGER slot in the
/// image of epoch 3, after checking that slot 0 there carries the tag of the manifest's text.
fn dead_letters_and_payment_bytes(dir: &Path) -> (u64, [u8; 8]) {
    let outcome = start(dir, &Options::default(), &NONE, &mut NoWrappers).unwrap();
    assert_eq!(outcome.verdict, Verdict::Pass);
    let images = ["sp.a", "sp.b"].map(|f| std::fs::read(dir.join(f)).unwrap());
    let newest = images.iter().find(|i| i[32..40] == 3u64.to_le_bytes()).expect("an image of epoch 3");
    let identity = Sha256::digest(unstated(&std::fs::read_to_string(dir.join("ingress.manifest")).unwrap()));
    assert_eq!(newest[4_096..4_104], identity[..8]);
    let ledger = 4_096 + 64 * 4;
    (outcome.report.records_dlq, newest[ledger + 32..ledger + 40].try_into().unwrap())
}

// @spec NC-GYM-CARD-ENGINE-RUN-144
#[test]
fn a_manifest_of_rules_version_1_runs_its_stream_under_version_1() {
    let dir = scratch("runs-version-1");
    write_records(&dir, &stream_with_a_payment());
    assert_eq!(dead_letters_and_payment_bytes(&dir), (1, [0; 8]), "a record of kind 5 is a dead letter");
}

// @spec NC-GYM-CARD-ENGINE-RUN-144
#[test]
fn a_manifest_of_rules_version_2_runs_the_same_stream_under_version_2() {
    let dir = scratch("runs-version-2");
    write_records(&dir, &stream_with_a_payment());
    to_version_2(&dir);
    assert_eq!(dead_letters_and_payment_bytes(&dir), (0, (700 | 7u64 << 48).to_le_bytes()), "the payment is taken");
}

// Payment 6 is the account's first. From version 3 on the five numbers below it are owed, the five bits from 43 on.
// @spec NC-GYM-CARD-ENGINE-RUN-144
#[test]
fn a_manifest_of_rules_version_3_or_4_runs_the_same_stream_under_a_version_that_notes_overtaken_payments() {
    for (name, to_version) in [("runs-version-3", to_version_3 as fn(&Path)), ("runs-version-4", to_version_4)] {
        let dir = scratch(name);
        write_records(&dir, &stream_with_a_payment());
        to_version(&dir);
        assert_eq!(dead_letters_and_payment_bytes(&dir), (0, (700 | 31u64 << 43 | 7u64 << 48).to_le_bytes()), "{name}");
    }
}

/// Request 0 of account 0 is confirmed at 01:00 of the first day and never cleared; TICKs with a CHECKPOINT at 00:00 of the
/// sixth and of the seventh day follow.
fn stream_with_a_hold() -> Vec<WireRecord> {
    let mut s = vec![open_account(0), open_account(1), control(status::TICK, 1, START_NS), control(status::CHECKPOINT, 1, START_NS)];
    s.extend(request(0, START_NS + 1_000_000_000));
    for (id, ts) in (2..).zip([START_NS + HOUR_NS, START_NS + 5 * DAY_NS, START_NS + 6 * DAY_NS]) {
        s.extend([control(status::TICK, id, ts), control(status::CHECKPOINT, id, ts)]);
    }
    s.push(control(status::END_OF_STREAM, 0, START_NS + 6 * DAY_NS));
    s
}

/// `state`, `flags`, `hold` and `settled_s` of an APPROVAL slot in the newest image of a run directory
/// (`rules-design.md` §4.6).
fn approval_of(dir: &Path, epoch: u64, slot: u64) -> (u8, u8, u32, u32) {
    let images = ["sp.a", "sp.b"].map(|f| std::fs::read(dir.join(f)).unwrap());
    let newest = images.iter().find(|i| i[32..40] == epoch.to_le_bytes()).unwrap_or_else(|| panic!("no image of epoch {epoch}"));
    let bytes = &newest[4_096 + 64 * slot as usize..][..64];
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    (bytes[48], bytes[50], u32_at(52), u32_at(60))
}

// The term is five days: over an hour after 00:00 of the sixth day, so the hold ends with the seventh.
// @spec NC-GYM-CARD-ENGINE-RUN-144
#[test]
fn a_manifest_of_rules_version_4_ends_the_hold_that_one_of_version_3_keeps() {
    let confirmed = 86_400 + 3_600;
    for (name, to_version, last) in [("keeps-hold", to_version_3 as fn(&Path), (1, 0, 1_000, confirmed)), ("ends-hold", to_version_4, (4, 0, 0, 7 * 86_400))] {
        let dir = scratch(name);
        write_records(&dir, &stream_with_a_hold());
        to_version(&dir);
        for (epoch, want) in [(3, (1, 0, 1_000, confirmed)), (4, last)] {
            let outcome = start(&dir, &stop_at(epoch), &NONE, &mut NoWrappers).unwrap();
            assert_eq!(outcome.verdict, Verdict::Pass);
            assert_eq!(approval_of(&dir, epoch, FIRST_APPROVAL.into()), want, "{name}, epoch {epoch}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-147
#[test]
fn a_stopped_run_is_not_resumed_under_another_rules_version() {
    let versions: [(u32, fn(&Path)); 4] = [(1, |_| ()), (2, to_version_2), (3, to_version_3), (4, to_version_4)];
    for (ran, to_ran) in versions {
        for (given, to_given) in versions {
            let dir = good_dir("other-version");
            let first = snapshot(&dir)["ingress.manifest"].clone().unwrap();
            to_ran(&dir);
            assert_eq!(start(&dir, &stop_at(2), &NONE, &mut NoWrappers).unwrap().verdict, Verdict::Pass);
            write(&dir, "ingress.manifest", &first);
            to_given(&dir);
            if ran == given {
                assert!(start(&dir, &Options::default(), &NONE, &mut NoWrappers).unwrap().resume.resumed, "version {ran}");
            } else {
                refused(&dir, &Options::default(), "CARD-E-IMAGE-FOREIGN", 65);
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-201, NC-GYM-CARD-ENGINE-RUN-206
#[test]
fn a_stopped_run_is_not_resumed_with_another_late_fee_amount_or_another_term() {
    let fees = [("late_fee_first = 2000\n", "late_fee_first = 2001\n"), ("late_fee_repeat = 2900\n", "late_fee_repeat = 2899\n")];
    let term = [("hold_days = 5\n", "hold_days = 6\n")];
    let of_3 = fees.map(|edit| (to_version_3 as fn(&Path), edit));
    let of_4 = fees.iter().chain(&term).map(|edit| (to_version_4 as fn(&Path), *edit));
    for (to_version, (from, to)) in of_3.into_iter().chain(of_4) {
        let dir = good_dir("other-amount");
        to_version(&dir);
        assert_eq!(start(&dir, &stop_at(2), &NONE, &mut NoWrappers).unwrap().verdict, Verdict::Pass);
        edit_manifest(&dir, from, to);
        refused(&dir, &Options::default(), "CARD-E-IMAGE-FOREIGN", 65);
        edit_manifest(&dir, to, from);
        assert!(start(&dir, &Options::default(), &NONE, &mut NoWrappers).unwrap().resume.resumed, "{from}");
    }
}

/// The directory holds outputs and an image of an earlier run; `refused_by_both` compares every byte.
// @spec NC-GYM-CARD-RULES-LIFE-004
#[test]
fn a_run_of_version_4_whose_manifest_states_no_term_of_a_hold_is_refused_and_changes_no_file() {
    let dir = good_dir("no-term");
    for file in ["egress.bin", "dlq.bin", "sp.a", "sp.b"] {
        write(&dir, file, format!("the bytes of {file}").as_bytes());
    }
    to_version_4(&dir);
    assert_eq!(check_inputs(&dir, &Options::default()).unwrap().rules_version(), 4, "with its term the manifest is accepted");
    edit_manifest(&dir, "hold_days = 5\n", "");
    let e = refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
    assert!(e.detail.contains("hold_days"), "{e}");
    // A line without a value states none.
    edit_manifest(&dir, "uncleared_permille = 10\n", "hold_days = \nuncleared_permille = 10\n");
    refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
}

// @spec NC-GYM-CARD-ENGINE-RUN-037, NC-GYM-CARD-RULES-LIFE-001
#[test]
fn a_run_of_version_4_with_a_term_outside_the_rules_is_refused_and_changes_no_file() {
    for term in ["0", "3661", "4294967295"] {
        let dir = good_dir("bad-term");
        to_version_4(&dir);
        edit_manifest(&dir, "hold_days = 5\n", &format!("hold_days = {term}\n"));
        refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
    }
}

// ---------------------------------------------------------------- a generated stream of rules version 4

/// The parameter set `expiry` run to its end, and the text's own account of each approval: a hold ends with the first TICK at
/// 00:00 UTC that stands at least three days after the TICK that confirmed it, unless a clearing came before.
fn a_run_of_expiry(name: &str, request: Option<&MutationRequest>) -> (PathBuf, Manifest) {
    let dir = scratch(name);
    let base = dir.join("base");
    let mut manifest = generate(&WorldParams::expiry(), &base).unwrap();
    let mut run = base.clone();
    let mut egress_records = Some(manifest.world.requests_expected_approved);
    if let Some(request) = request {
        run = dir.join("mutated");
        manifest = mutate(&base, &run, request).unwrap();
        // The base's count: credit that a hold releases before its late clearing can bring one more approval.
        egress_records = None;
    }
    let expected = Expected { last_epoch: Some(71), egress_records, dead_letters: Some(0) };
    let outcome = start(&run, &Options::default(), &expected, &mut NoWrappers).unwrap();
    assert_eq!(outcome.verdict, Verdict::Pass);
    assert_eq!(outcome.report.records_dlq, 0);
    (run, manifest)
}

/// Every approval in egress as the stream tells it: its slot, the stored second at which it expires, `None` when its clearing
/// is in time or the range ends first, and whether a clearing for it stands in the stream.
fn told(dir: &Path) -> Vec<(u32, Option<u32>, bool)> {
    let approval_slot = |r: &WireRecord| u32::from_le_bytes(r.payload[4..8].try_into().unwrap());
    let stored = |ts: u64| u32::try_from((ts - (START_NS - DAY_NS)) / 1_000_000_000).unwrap();
    let stream = records(dir, "ingress.bin");
    let ticks: Vec<(usize, u64)> = stream.iter().enumerate().filter(|(_, r)| r.status_flag == status::TICK).map(|(i, r)| (i, r.timestamp_ns)).collect();
    let leg = |kind: u16| -> BTreeMap<u32, usize> {
        let of_kind = stream.iter().enumerate().filter(|(_, r)| r.status_flag == status::NORMAL && r.category_code == kind);
        of_kind.map(|(i, r)| (approval_slot(r), i)).collect()
    };
    let (recorded, cleared) = (leg(3), leg(4));
    let approved = records(dir, "egress.bin").iter().map(approval_slot).collect::<Vec<_>>();
    let expiry = |slot: &u32| {
        let confirmed = ticks.iter().find(|(i, _)| *i > recorded[slot])?.1;
        let (at, ts) = ticks.iter().find(|(_, ts)| ts % DAY_NS == 0 && *ts >= confirmed + 3 * DAY_NS)?;
        cleared.get(slot).is_none_or(|clearing| clearing > at).then(|| stored(*ts))
    };
    approved.iter().map(|slot| (*slot, expiry(slot), cleared.contains_key(slot))).collect()
}

// @spec NC-GYM-CARD-ENGINE-RUN-144, NC-GYM-CARD-ENGINE-RUN-205
#[test]
fn the_set_expiry_runs_to_its_end_and_exactly_the_holds_without_a_clearing_whose_term_is_over_have_ended() {
    let (dir, manifest) = a_run_of_expiry("expiry", None);
    let told = told(&dir);
    assert_eq!(told.len() as u64, manifest.world.requests_expected_approved);
    let mut ended = 0;
    for &(slot, expiry, has_clearing) in &told {
        let (state, flags, hold, settled_s) = approval_of(&dir, 71, slot.into());
        let why = format!("slot {slot}, expiry {expiry:?}, cleared {has_clearing}");
        assert_eq!(flags, 0, "{why}");
        match (expiry, has_clearing) {
            (Some(second), false) => assert_eq!((state, hold, settled_s), (4, 0, second), "{why}"),
            (Some(_), true) => panic!("no clearing of a well-formed stream is late: {why}"),
            (None, true) => assert_eq!((state, hold), (2, 0), "{why}"),
            (None, false) => assert!(state == 1 && hold > 0, "{why}: state {state}, hold {hold}"),
        }
        ended += u64::from(state == 4);
    }
    // The manifest counts the approvals that get no clearing: those that never have one and those whose clearing lies
    // beyond the range. Those that did not end stand open because the range ends before their term.
    let without = told.iter().filter(|t| !t.2).count() as u64;
    assert_eq!(without, manifest.world.approvals_never_cleared + manifest.world.clearings_beyond_range);
    let open = told.iter().filter(|t| !t.2 && t.1.is_none()).count() as u64;
    assert_eq!(ended + open, without);
    assert!(ended > 100 && open > 0, "{ended} ended, {open} open");
}

// @spec NC-GYM-CARD-ENGINE-RUN-144, NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-023
#[test]
fn a_clearing_that_a_mutation_moves_behind_the_expiry_is_posted_and_marked_in_the_run_of_its_manifest() {
    let request = MutationRequest { seed: 1, kinds: vec![("clearing_after_expiry".into(), 1)] };
    let (dir, _) = a_run_of_expiry("late-clearing", Some(&request));
    let late: Vec<_> = told(&dir).into_iter().filter(|t| t.1.is_some() && t.2).collect();
    assert_eq!(late.len(), 1);
    let marked: Vec<_> = told(&dir).into_iter().map(|t| (t.0, approval_of(&dir, 71, t.0.into()))).filter(|(_, a)| a.1 != 0).collect();
    let [(slot, (state, flags, hold, settled_s))] = marked[..] else { panic!("{marked:?}") };
    assert_eq!((slot, state, flags, hold), (late[0].0, 4, 4, 0));
    assert_eq!(settled_s, late[0].1.unwrap() + 14_400, "posted by the step after the one that ended the hold");
}

// @spec NC-GYM-CARD-RULES-LIFE-003
#[test]
fn a_named_set_that_has_no_term_of_a_hold_gets_seven_days_in_the_manifest_of_its_version_4() {
    for (name, mut params) in [("slice", WorldParams::slice()), ("payments", WorldParams::payments()), ("fees", WorldParams::fees())] {
        params.set_rules_version(4).unwrap();
        (params.accounts, params.end_date) = (2, params.start_date + 2);
        let dir = scratch(&format!("default-term-{name}"));
        generate(&params, &dir).unwrap();
        let text = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
        assert_eq!(text.lines().filter(|l| l.starts_with("hold_days")).collect::<Vec<_>>(), ["hold_days = 7"], "{name}");
        let read = check_inputs(&dir, &Options::default()).unwrap();
        assert_eq!(nc_gym_card::run::run_constants(&read).unwrap().hold_days(), Some(7), "{name}");
        assert!(matches!(read.params.rules, Rules::V4(_, _, HoldParams { hold_days: 7, .. })), "{name}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-045, NC-GYM-CARD-ENGINE-RUN-036
#[test]
fn a_bad_manifest_is_reported_before_a_stream_of_the_wrong_length() {
    // The reader refuses the first; the second passes the reader and is refused by the check of its lines.
    for (from, to) in [("format = 1\n", "format = 2\n"), ("rules_version = 1\n", "rules_version = 6\n")] {
        let dir = good_dir("manifest-before-length");
        edit_manifest(&dir, from, to);
        write(&dir, "ingress.bin", b"short");
        refused_by_both(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-039, NC-GYM-CARD-ENGINE-RUN-040, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_stream_that_is_not_the_manifests_is_refused() {
    let dir = good_dir("other-stream");
    let bytes = std::fs::read(dir.join("ingress.bin")).unwrap();
    let mut flipped = bytes.clone();
    flipped[700] ^= 1;
    for other in [&bytes[..bytes.len() - 128], &flipped] {
        write(&dir, "ingress.bin", other);
        refused_by_both(&dir, &Options::default(), "CARD-E-INGRESS-MISMATCH", 65);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-041, NC-GYM-CARD-ENGINE-RUN-042, NC-GYM-CARD-ENGINE-RUN-107, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_stream_that_does_not_end_in_checkpoint_and_end_of_stream_is_refused() {
    let good: Vec<u8> = bytemuck::cast_slice(&good_stream()).to_vec();
    let last = good.len() - 128;
    for stream in [&good[..last], &good[..last - 128], &good[last..], &[][..], &[&good[..], &[0; 5]].concat()] {
        let dir = scratch("stream-end");
        write_stream(&dir, stream);
        refused_by_both(&dir, &Options::default(), "CARD-E-STREAM-END", 65);
    }
}

// ---------------------------------------------------------------- images and sinks at a start
// Foreign images, missing sinks and a run without wrappers (RUN-063, RUN-112, RUN-017) are in `run-assemble.rs`.

// @spec NC-GYM-CARD-ENGINE-RUN-063
#[test]
fn a_savepoint_committed_before_the_first_tick_is_refused_as_untagged() {
    let dir = scratch("untagged");
    let mut stream = vec![control(status::CHECKPOINT, 1, 1)];
    stream.extend(good_stream().into_iter().map(|r| if r.status_flag == status::CHECKPOINT { control(status::CHECKPOINT, r.sequence_id + 1, r.timestamp_ns) } else { r }));
    write_records(&dir, &stream);
    start(&dir, &stop_at(1), &NONE, &mut NoWrappers).unwrap();
    refused(&dir, &Options::default(), "CARD-E-IMAGE-UNTAGGED", 65);
}

// @spec NC-GYM-CARD-ENGINE-RUN-044
#[test]
fn an_image_or_a_sink_that_cannot_be_looked_at_is_an_io_error() {
    for file in WRITTEN {
        let dir = stopped_dir("unreadable", 1);
        let _ = std::fs::remove_file(dir.join(file));
        std::fs::create_dir(dir.join(file)).unwrap();
        refused(&dir, &Options::default(), "NC-E-IO", 74);
    }
}

/// Rewrites fields of a savepoint header and its CRC. The state, its hashes and the run tag stay as they are.
fn forge(image: &Path, edit: impl FnOnce(&mut SavepointHeader)) {
    let mut bytes = std::fs::read(image).unwrap();
    let mut header: SavepointHeader = bytemuck::pod_read_unaligned(&bytes[..128]);
    edit(&mut header);
    header.header_crc32 = savepoint::header_crc32(&header);
    bytes[..128].copy_from_slice(bytemuck::bytes_of(&header));
    std::fs::write(image, bytes).unwrap();
    savepoint::verify(image).expect("the engine calls the image valid");
}

/// The engine tests the barrier record of an image only when its epoch is not 0. The control is the same image
/// with its epoch left at 1: at its own offset it resumes, at any other the engine refuses it.
// @spec NC-GYM-CARD-ENGINE-RUN-155, NC-GYM-CARD-ENGINE-RUN-063, NC-GYM-CARD-ENGINE-RUN-046
#[test]
fn an_image_whose_epoch_is_zero_is_refused_as_foreign_at_every_offset() {
    let dir = stopped_dir("epoch-zero", 1);
    let stream = good_stream();
    for offset in 1..RECORDS {
        let at = |epoch| {
            let copy = copy_dir(&dir);
            forge(&copy.join("sp.a"), |h| {
                h.epoch_id = epoch;
                h.ingress_record_offset = offset;
                h.barrier_timestamp_ns = stream[offset as usize - 1].timestamp_ns;
            });
            copy
        };
        let e = refused(&at(0), &Options::default(), "CARD-E-IMAGE-FOREIGN", 65);
        assert!(e.detail.contains("sp.a") && e.detail.contains("epoch 0"), "{e}");
        let control = at(1);
        if offset == OFFSETS[0] {
            let outcome = start(&control, &Options::default(), &ALL, &mut NoWrappers).unwrap();
            assert_eq!((outcome.verdict, outcome.resume), (Verdict::Pass, ResumePoint { resumed: true, epoch: 1, first_record: offset }));
        } else {
            assert_code(&start(&control, &Options::default(), &NONE, &mut NoWrappers).unwrap_err(), "NC-E-INPUT-MISMATCH", 65);
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_bad_end_of_the_stream_is_reported_before_a_foreign_image() {
    let dir = stopped_dir("end-before-image", 1);
    write_records(&dir, &good_stream()[..8]);
    refused(&dir, &Options::default(), "CARD-E-STREAM-END", 65);
}

// @spec NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_foreign_image_is_reported_before_a_missing_egress_file() {
    let dir = stopped_dir("image-before-sink", 1);
    edit_manifest(&dir, "seed = 0000000000000007\n", "seed = 0000000000000008\n");
    remove(&dir, "egress.bin");
    refused(&dir, &Options::default(), "CARD-E-IMAGE-FOREIGN", 65);
}

// @spec NC-GYM-CARD-ENGINE-RUN-112, NC-GYM-CARD-ENGINE-RUN-046, NC-GYM-CARD-ENGINE-RUN-047
#[test]
fn a_start_refused_for_one_missing_sink_leaves_the_directory_as_it_was() {
    for sink in ["egress.bin", "dlq.bin"] {
        let dir = stopped_dir("one-sink-missing", 2);
        remove(&dir, sink);
        assert!(refused(&dir, &Options::default(), "CARD-E-SINK-MISSING", 65).detail.contains(sink));
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-045, NC-GYM-CARD-ENGINE-RUN-112
#[test]
fn a_missing_egress_file_is_reported_before_a_missing_dead_letter_file() {
    let dir = stopped_dir("egress-before-dlq", 1);
    remove(&dir, "egress.bin");
    remove(&dir, "dlq.bin");
    let e = refused(&dir, &Options::default(), "CARD-E-SINK-MISSING", 65);
    assert!(e.detail.contains("egress.bin") && !e.detail.contains("dlq.bin"), "{e}");
}

/// Each kind of refusal once, on a directory that holds the files of an earlier run and some that are no run's.
/// `refused` compares every byte.
// @spec NC-GYM-CARD-ENGINE-RUN-046, NC-GYM-CARD-ENGINE-RUN-047, NC-GYM-CARD-ENGINE-RUN-120
#[test]
fn a_start_refused_before_the_manifest_is_read_changes_no_file_and_creates_only_the_lock() {
    let dir = good_dir("refusal-changes-nothing");
    for file in ["sp.a", "sp.b", "sp.a.tmp", "egress.bin", "dlq.bin", "notes.txt"] {
        write(&dir, file, format!("the bytes of {file}").as_bytes());
    }
    refused(&dir, &stop_at(0), "NC-E-USAGE", 64);
    remove(&dir, "ingress.bin");
    refused(&dir, &Options::default(), "NC-E-INPUT-MISSING", 66);
    remove(&dir, "ingress.manifest");
    refused(&dir, &Options::default(), "NC-E-INPUT-MISSING", 66);
}

// @spec NC-GYM-CARD-ENGINE-RUN-046, NC-GYM-CARD-ENGINE-RUN-047, NC-GYM-CARD-ENGINE-RUN-120
#[test]
fn a_start_refused_after_the_manifest_is_read_changes_no_file_and_calls_no_wrapper() {
    let dir = stopped_dir("late-refusal-changes-nothing", 2);
    write(&dir, "sp.a.tmp", b"stale");
    write(&dir, "notes.txt", b"mine");
    edit_manifest(&dir, "seed = 0000000000000007\n", "seed = 0000000000000008\n");
    refused(&dir, &Options::default(), "CARD-E-IMAGE-FOREIGN", 65);
    edit_manifest(&dir, "rules_version = 1\n", "rules_version = 9\n");
    refused(&dir, &Options::default(), "CARD-E-MANIFEST", 65);
}

// ---------------------------------------------------------------- create_sinks

/// A file system in memory that notes every operation and can fail one of them.
#[derive(Default)]
struct ModelStorage {
    files: BTreeMap<PathBuf, Vec<u8>>,
    log: Vec<String>,
    fail_at: Option<usize>,
}

impl ModelStorage {
    fn step(&mut self, entry: String) -> std::io::Result<()> {
        self.log.push(entry);
        if self.fail_at == Some(self.log.len() - 1) {
            return Err(std::io::Error::other("the modelled disk refuses"));
        }
        Ok(())
    }
}

impl Storage for ModelStorage {
    type File = PathBuf;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<PathBuf> {
        self.step(format!("open {} {mode:?}", path.display()))?;
        match mode {
            OpenMode::CreateTruncate => {
                self.files.insert(path.to_path_buf(), Vec::new());
            }
            _ if !self.files.contains_key(path) => return Err(std::io::ErrorKind::NotFound.into()),
            _ => {}
        }
        Ok(path.to_path_buf())
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.step(format!("exists {}", path.display()))?;
        Ok(self.files.contains_key(path))
    }
    fn len(&mut self, f: &mut PathBuf) -> std::io::Result<u64> {
        self.step(format!("len {}", f.display()))?;
        Ok(self.files[f].len() as u64)
    }
    fn set_len(&mut self, f: &mut PathBuf, len: u64) -> std::io::Result<()> {
        self.step(format!("set_len {} {len}", f.display()))?;
        self.files.get_mut(f).unwrap().resize(len as usize, 0);
        Ok(())
    }
    fn write_at(&mut self, f: &mut PathBuf, offset: u64, _buf: &[u8]) -> std::io::Result<()> {
        self.step(format!("write_at {} {offset}", f.display()))?;
        panic!("create_sinks has nothing to write")
    }
    fn read_at(&mut self, f: &mut PathBuf, offset: u64, _buf: &mut [u8]) -> std::io::Result<()> {
        self.step(format!("read_at {} {offset}", f.display()))?;
        panic!("create_sinks has nothing to read")
    }
    fn sync_data(&mut self, f: &mut PathBuf) -> std::io::Result<()> {
        self.step(format!("sync_data {}", f.display()))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.step(format!("rename {} {}", from.display(), to.display()))?;
        panic!("create_sinks renames nothing")
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.step(format!("sync_dir {}", dir.display()))
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.step(format!("remove {}", path.display()))?;
        self.files.remove(path);
        Ok(())
    }
}

/// A directory of the model; it does not exist on disk.
const MODEL_DIR: &str = "/modelled/run";

fn model(present: &[&str]) -> ModelStorage {
    let files = present.iter().map(|f| (Path::new(MODEL_DIR).join(f), format!("bytes of {f}").into_bytes())).collect();
    ModelStorage { files, ..ModelStorage::default() }
}

const ALL_IMAGES: [Images; 3] = [Images::Absent, Images::Invalid, Images::Valid];
const PRESENT: [&[&str]; 4] = [&[], &["egress.bin"], &["dlq.bin"], &["egress.bin", "dlq.bin"]];

// @spec NC-GYM-CARD-ENGINE-RUN-066, NC-GYM-CARD-ENGINE-RUN-113, NC-GYM-CARD-ENGINE-RUN-114
#[test]
fn beside_an_image_file_missing_sinks_are_created_empty_and_existing_ones_keep_their_bytes_all_through_the_storage() {
    for (images, present) in [Images::Valid, Images::Invalid].into_iter().flat_map(|images| PRESENT.map(|present| (images, present))) {
        let mut storage = model(present);
        create_sinks(&mut storage, Path::new(MODEL_DIR), images).unwrap();
        let mut want = model(present).files;
        for sink in ["egress.bin", "dlq.bin"] {
            want.entry(Path::new(MODEL_DIR).join(sink)).or_default();
        }
        assert_eq!(storage.files, want, "present before: {present:?}");
        assert!(!storage.log.iter().any(|l| l.starts_with("remove")), "{:?}", storage.log);
    }
    assert!(!Path::new(MODEL_DIR).exists());
}

// @spec NC-GYM-CARD-ENGINE-RUN-067
#[test]
fn the_directory_is_synced_exactly_once_and_after_both_sinks_exist() {
    for images in ALL_IMAGES {
        for present in PRESENT {
            let mut storage = model(present);
            create_sinks(&mut storage, Path::new(MODEL_DIR), images).unwrap();
            let syncs: Vec<usize> = (0..storage.log.len()).filter(|i| storage.log[*i].starts_with("sync_dir")).collect();
            assert_eq!(syncs, [storage.log.len() - 1], "{:?}", storage.log);
            assert_eq!(storage.log.last().unwrap(), &format!("sync_dir {MODEL_DIR}"));
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-115, NC-GYM-CARD-ENGINE-RUN-116
#[test]
fn whichever_file_operation_fails_the_error_is_io_and_a_sink_already_created_stays() {
    for images in ALL_IMAGES {
        for present in PRESENT {
            let mut clean = model(present);
            create_sinks(&mut clean, Path::new(MODEL_DIR), images).unwrap();
            for fail_at in 0..clean.log.len() {
                let mut storage = ModelStorage { fail_at: Some(fail_at), ..model(present) };
                let e = create_sinks(&mut storage, Path::new(MODEL_DIR), images).unwrap_err();
                assert_code(&e, "NC-E-IO", 74);
                assert_eq!(storage.log, clean.log[..=fail_at], "nothing is done after the failure");
                let opened = clean.log[..fail_at].iter().filter(|l| l.contains("CreateTruncate")).count();
                let removed = clean.log[..fail_at].iter().filter(|l| l.starts_with("remove")).count();
                assert_eq!(storage.files.len(), present.len() + opened - removed, "{:?}", storage.log);
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-066, NC-GYM-CARD-ENGINE-RUN-113
#[test]
fn on_the_real_file_system_create_sinks_adds_the_missing_file_and_nothing_else() {
    let dir = scratch("sinks-on-disk");
    write(&dir, "dlq.bin", b"kept");
    create_sinks(&mut FsStorage, &dir, Images::Valid).unwrap();
    assert_eq!(snapshot(&dir), BTreeMap::from([("dlq.bin".to_owned(), Some(b"kept".to_vec())), ("egress.bin".to_owned(), Some(Vec::new()))]));
}

// The link points nowhere: a check that followed it would find no sink and make one.
// @spec NC-GYM-CARD-ENGINE-RUN-113
#[test]
fn beside_an_image_file_a_dangling_link_in_the_place_of_a_sink_is_left_as_it_is() {
    for images in [Images::Valid, Images::Invalid] {
        for sink in ["egress.bin", "dlq.bin"] {
            let dir = scratch("sinks-dangling");
            let nowhere = dir.join("nowhere");
            std::os::unix::fs::symlink(&nowhere, dir.join(sink)).unwrap();
            create_sinks(&mut FsStorage, &dir, images).unwrap();
            assert_eq!(std::fs::read_link(dir.join(sink)).unwrap(), nowhere, "{images:?}, {sink}");
            assert!(!nowhere.exists(), "{images:?}, {sink}: what the link names was made");
        }
    }
}

// A sync of the directory after a failed one may write nothing, so the names are changed again before it.
// @spec NC-GYM-CARD-ENGINE-RUN-193, NC-GYM-CARD-ENGINE-RUN-114
#[test]
fn without_an_image_file_both_sinks_are_removed_and_created_anew_before_the_directory_is_synced() {
    for present in PRESENT {
        let mut storage = model(present);
        create_sinks(&mut storage, Path::new(MODEL_DIR), Images::Absent).unwrap();
        let mut want = Vec::new();
        for sink in ["egress.bin", "dlq.bin"] {
            want.push(format!("exists {MODEL_DIR}/{sink}"));
            if present.contains(&sink) {
                want.push(format!("remove {MODEL_DIR}/{sink}"));
            }
            want.push(format!("open {MODEL_DIR}/{sink} CreateTruncate"));
        }
        want.push(format!("sync_dir {MODEL_DIR}"));
        assert_eq!(storage.log, want, "present before: {present:?}");
        assert!(storage.files.len() == 2 && storage.files.values().all(Vec::is_empty));
    }
}

// `start` refuses a link in the place of a sink before it gets here, so the link is given to `create_sinks` itself.
// @spec NC-GYM-CARD-ENGINE-RUN-193
#[test]
fn without_an_image_file_a_linked_sink_is_replaced_by_a_file_and_what_it_pointed_to_stays() {
    let dir = scratch("sinks-anew-link");
    let elsewhere = scratch("sinks-anew-elsewhere");
    write(&elsewhere, "old.bin", b"kept");
    std::os::unix::fs::symlink(elsewhere.join("old.bin"), dir.join("egress.bin")).unwrap();
    create_sinks(&mut FsStorage, &dir, Images::Absent).unwrap();
    assert!(std::fs::symlink_metadata(dir.join("egress.bin")).unwrap().is_file());
    assert_eq!(std::fs::read(dir.join("egress.bin")).unwrap(), b"");
    assert_eq!(std::fs::read(elsewhere.join("old.bin")).unwrap(), b"kept");
}

// A file held open keeps its number, so a new file under the name has another one.
// @spec NC-GYM-CARD-ENGINE-RUN-193, NC-GYM-CARD-ENGINE-RUN-117
#[test]
fn a_start_without_an_image_file_gives_the_sinks_an_earlier_one_left_new_files() {
    use std::os::unix::fs::MetadataExt;
    let dir = good_dir("sinks-anew");
    let left = ["egress.bin", "dlq.bin"].map(|sink| {
        write(&dir, sink, &[7; 256]);
        std::fs::File::open(dir.join(sink)).unwrap()
    });
    let outcome = start(&dir, &Options::default(), &ALL, &mut NoWrappers).unwrap();
    assert_eq!(outcome.verdict, Verdict::Pass);
    for (sink, left) in ["egress.bin", "dlq.bin"].into_iter().zip(&left) {
        assert_ne!(std::fs::metadata(dir.join(sink)).unwrap().ino(), left.metadata().unwrap().ino(), "{sink}");
    }
}

// ---------------------------------------------------------------- wrappers

/// `tick` is called inside `assemble`; the sinks appear after it and before the engine touches a seam.
// @spec NC-GYM-CARD-ENGINE-RUN-121, NC-GYM-CARD-ENGINE-RUN-117
#[test]
fn the_wrappers_are_called_once_each_in_order_and_the_sinks_are_created_after_them_and_before_the_restore() {
    let dir = good_dir("wrapper-order");
    let watched = dir.clone();
    let mut noted = Noted::probed(move |entry| {
        let exist = ["egress.bin", "dlq.bin"].map(|sink| watched.join(sink).exists());
        assert_eq!(exist, [!entry.starts_with("make"); 2], "{entry}");
    });
    start(&dir, &Options::default(), &ALL, &mut noted).unwrap();
    assert_eq!(noted.of("make"), ["make source", "make egress", "make dlq", "make storage", "make tick"]);
    assert_eq!(noted.entries()[..5], noted.of("make"), "before any call of the engine");
}

// @spec NC-GYM-CARD-ENGINE-RUN-122, NC-GYM-CARD-ENGINE-RUN-123, NC-GYM-CARD-ENGINE-RUN-119
#[test]
fn an_error_of_a_wrapper_comes_back_unchanged_with_no_sink_created_and_no_engine_run() {
    let order = ["source", "egress", "dlq", "storage", "tick"];
    for (i, method) in order.into_iter().enumerate() {
        let dir = good_dir("wrapper-error");
        let mut noted = Noted { fail_at: Some(method), ..Noted::new() };
        let e = start(&dir, &Options::default(), &NONE, &mut noted).unwrap_err();
        assert_eq!(format!("{e:?}"), format!("{:?}", own_error()));
        assert_eq!(noted.entries().len(), i + 1, "nothing after the failure: {:?}", noted.entries());
        assert_eq!(snapshot(&dir).into_keys().collect::<Vec<_>>(), ["ingress.bin", "ingress.manifest", "lock"]);
        drop(lock_dir(&dir).unwrap());
    }
}

/// The last wrapper method takes the directory away, so the sinks cannot be created.
// @spec NC-GYM-CARD-ENGINE-RUN-118
#[test]
fn when_the_sinks_cannot_be_created_the_engine_does_not_run() {
    let dir = good_dir("sinks-fail");
    let doomed = dir.clone();
    let mut noted = Noted::probed(move |entry| {
        if entry == "make tick" {
            std::fs::remove_dir_all(&doomed).unwrap();
        }
    });
    assert_code(&start(&dir, &Options::default(), &NONE, &mut noted).unwrap_err(), "NC-E-IO", 74);
    assert_eq!(noted.entries(), noted.of("make"), "no seam was called");
}

/// The same pipeline run by hand gives each wrapped seam the same calls, so `start` adds none and withholds none.
// @spec NC-GYM-CARD-ENGINE-RUN-069, NC-GYM-CARD-ENGINE-RUN-070, NC-GYM-CARD-ENGINE-RUN-129, NC-GYM-CARD-ENGINE-RUN-068, NC-GYM-CARD-ENGINE-RUN-079
#[test]
fn the_wrapped_seams_get_the_calls_the_bare_engine_makes_and_the_report_is_the_engines() {
    let batch_of_two = topology(None, Some(2), Some(2)); // one stage, so the calls come in a fixed order
    for (options, resumed) in [(Options::default(), false), (batch_of_two.clone(), false), (batch_of_two, true), (stop_at(2), true)] {
        let ours = if resumed { stopped_dir("same-calls", 1) } else { good_dir("same-calls") };
        let bare = copy_dir(&ours);
        for sink in ["egress.bin", "dlq.bin"] {
            File::options().append(true).create(true).open(bare.join(sink)).unwrap();
        }
        let (mut by_start, mut by_hand) = (Noted::new(), Noted::new());
        let outcome = start(&ours, &options, &ALL, &mut by_start).unwrap();
        let report = run_bare(&bare, &options, &mut by_hand).unwrap();
        for seam in ["source", "egress", "dlq", "storage", "tick"] {
            assert_eq!(by_start.of(seam), by_hand.of(seam), "{options:?}");
            assert!(!by_start.of(seam).is_empty(), "{seam}");
        }
        let pull = format!("source pull {}", options.topology.batch_size.unwrap_or(4_096));
        assert!(by_start.of("source").contains(&pull), "the caller's options reach the engine");
        assert_eq!(format!("{:?}", outcome.report), format!("{report:?}"));
    }
}

// ---------------------------------------------------------------- running

fn run(dir: &Path, options: &Options) -> Outcome {
    start(dir, options, &NONE, &mut NoWrappers).unwrap()
}

fn outputs(dir: &Path) -> [Vec<u8>; 3] {
    let export = dir.join("export.out");
    savepoint::export(&dir.join("sp"), &export).unwrap();
    let out = ["egress.bin", "dlq.bin", "export.out"].map(|f| std::fs::read(dir.join(f)).unwrap());
    std::fs::remove_file(export).unwrap();
    out
}

// @spec NC-GYM-CARD-ENGINE-RUN-064, NC-GYM-CARD-ENGINE-RUN-065, NC-GYM-CARD-ENGINE-RUN-076, NC-GYM-CARD-ENGINE-RUN-131, NC-GYM-CARD-ENGINE-RUN-026
#[test]
fn a_fresh_run_passes_every_check_and_writes_the_files_of_the_run_directory() {
    let dir = good_dir("fresh");
    let outcome = start(&dir, &Options::default(), &ALL, &mut NoWrappers).unwrap();
    assert_eq!(outcome.verdict, Verdict::Pass);
    assert_eq!(outcome.resume, ResumePoint { resumed: false, epoch: 0, first_record: 0 });
    assert_eq!((outcome.report.records_in, outcome.report.stop), (RECORDS, StopReason::EndOfStream));
    let names: Vec<String> = snapshot(&dir).into_keys().collect();
    assert_eq!(names, ["dlq.bin", "egress.bin", "ingress.bin", "ingress.manifest", "lock", "sp.a", "sp.b"]);
    assert_eq!(records(&dir, "egress.bin").iter().map(|r| r.sequence_id).collect::<Vec<_>>(), [100, 101]);
    assert_eq!(records(&dir, "dlq.bin").iter().map(|r| r.dlq_reason).collect::<Vec<_>>(), [1]);
    drop(lock_dir(&dir).unwrap());
}

// @spec NC-GYM-CARD-ENGINE-RUN-025, NC-GYM-CARD-ENGINE-RUN-026, NC-GYM-CARD-ENGINE-RUN-027, NC-GYM-CARD-ENGINE-RUN-105
#[test]
fn the_lock_is_held_at_every_call_of_a_wrapper_and_the_engine_and_free_afterwards() {
    let dir = good_dir("held-throughout");
    let watched = dir.clone();
    let mut noted = Noted::probed(move |entry| assert_eq!(lock_dir(&watched).map(|_| ()).unwrap_err().code, "CARD-E-LOCKED", "{entry}"));
    start(&dir, &Options::default(), &ALL, &mut noted).unwrap();
    assert!(!noted.of("storage").is_empty());
    drop(lock_dir(&dir).unwrap());
    assert_eq!(snapshot(&dir)["lock"], Some(Vec::new()));
}

// @spec NC-GYM-CARD-ENGINE-RUN-153
#[test]
fn the_directory_itself_is_locked_at_every_call_of_a_wrapper_and_the_engine() {
    let dir = good_dir("directory-held-throughout");
    let watched = dir.clone();
    let mut noted = Noted::probed(move |entry| {
        let taken = File::open(&watched).unwrap().try_lock();
        assert!(matches!(taken, Err(std::fs::TryLockError::WouldBlock)), "{entry}");
    });
    start(&dir, &Options::default(), &ALL, &mut noted).unwrap();
    assert!(!noted.of("storage").is_empty());
}

/// A link to the first of two run directories, which hold the same stream; `turn` leads it to the second. The
/// second is locked by the test, which `start` must not notice, and must stay as it is.
struct TwoDirs {
    first: PathBuf,
    second: PathBuf,
    link: PathBuf,
}

impl TwoDirs {
    fn new(name: &str) -> TwoDirs {
        let (first, second) = (good_dir(&format!("{name}-first")), good_dir(&format!("{name}-second")));
        let link = scratch(&format!("{name}-link")).join("run");
        std::os::unix::fs::symlink(&first, &link).unwrap();
        TwoDirs { first, second, link }
    }
    fn turn(&self) -> impl Fn() + Send + Sync + 'static {
        let (second, link) = (self.second.clone(), self.link.clone());
        move || {
            let new = link.with_file_name("turned");
            std::os::unix::fs::symlink(&second, &new).unwrap();
            std::fs::rename(&new, &link).unwrap();
        }
    }
    /// Runs through the link and checks that the run is whole and lies in the first directory.
    fn run(&self, noted: &mut Noted) {
        let held = lock_dir(&self.second).unwrap();
        let before = snapshot(&self.second);
        let outcome = start(&self.link, &Options::default(), &ALL, noted);
        assert_eq!(std::fs::read_link(&self.link).unwrap(), self.second, "the link was turned");
        assert!(snapshot(&self.second) == before, "the second directory is as it was");
        assert_eq!(outcome.unwrap().verdict, Verdict::Pass);
        drop(held);
        let clean = good_dir(&format!("clean-{}", name_of(&self.first)));
        run(&clean, &Options::default());
        assert_eq!(outputs(&self.first), outputs(&clean));
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-154
#[test]
fn a_link_turned_after_the_start_checks_does_not_lead_the_run_into_another_directory() {
    let dirs = TwoDirs::new("turned-late");
    let turn = dirs.turn();
    dirs.run(&mut Noted::probed(move |entry| {
        if entry == "make source" {
            turn();
        }
    }));
}

/// The link is turned when the file `lock` has appeared, which is after the path was resolved, and at the latest before
/// the first wrapper goes on. The starts are repeated until one was still at its checks when the link was turned.
// @spec NC-GYM-CARD-ENGINE-RUN-154
#[test]
fn a_link_turned_during_the_start_checks_does_not_lead_the_run_into_another_directory() {
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    for _ in 0..1_000 {
        let dirs = TwoDirs::new("turned-early");
        let (turn, lock) = (dirs.turn(), dirs.first.join("lock"));
        let (turned, early) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let (done, seen, note) = (turned.clone(), turned, early.clone());
        let writer = std::thread::spawn(move || {
            while !lock.exists() {
                std::thread::yield_now();
            }
            turn();
            done.store(true, SeqCst);
        });
        dirs.run(&mut Noted::probed(move |entry| {
            if entry == "make source" {
                note.store(seen.load(SeqCst), SeqCst);
                while !seen.load(SeqCst) {
                    std::thread::yield_now();
                }
            }
        }));
        writer.join().unwrap();
        if early.load(SeqCst) {
            return;
        }
    }
    panic!("the link was never turned during the start checks");
}

// @spec NC-GYM-CARD-ENGINE-RUN-071, NC-GYM-CARD-ENGINE-RUN-124
#[test]
fn without_an_image_the_stream_runs_from_the_start_and_the_sinks_hold_only_this_run() {
    let clean = good_dir("fresh-clean");
    run(&clean, &Options::default());
    let dir = good_dir("fresh-littered");
    for file in ["egress.bin", "dlq.bin", "epochs.txt", "sp", "sp.c", "digest"] {
        write(&dir, file, &[7; 1_280]);
    }
    let outcome = start(&dir, &Options::default(), &ALL, &mut NoWrappers).unwrap();
    assert_eq!((outcome.verdict, outcome.resume.first_record, outcome.report.records_in), (Verdict::Pass, 0, RECORDS));
    assert_eq!(outputs(&dir), outputs(&clean));
    assert_eq!(std::fs::read(dir.join("epochs.txt")).unwrap(), [7; 1_280]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-072, NC-GYM-CARD-ENGINE-RUN-075, NC-GYM-CARD-ENGINE-RUN-077, NC-GYM-CARD-ENGINE-RUN-078, NC-GYM-CARD-RULES-WIRE-059
#[test]
fn a_stopped_run_resumes_after_its_barrier_in_any_other_topology_and_ends_as_an_uninterrupted_one() {
    let clean = good_dir("resume-clean");
    run(&clean, &Options::default());
    for epoch in [1, 2] {
        for options in [topology(Some(&[1, 1, 1]), Some(1), Some(1)), topology(Some(&[2, 1]), Some(3), Some(8)), topology(Some(&[1, 2]), None, None)] {
            let dir = stopped_dir("resume", epoch);
            let outcome = start(&dir, &options, &ALL, &mut NoWrappers).unwrap();
            let first_record = OFFSETS[epoch as usize - 1];
            assert_eq!(outcome.resume, ResumePoint { resumed: true, epoch, first_record });
            assert_eq!((outcome.verdict, outcome.report.records_in), (Verdict::Pass, RECORDS - first_record));
            assert_eq!(outputs(&dir), outputs(&clean));
        }
    }
}

/// Everything is committed; only END_OF_STREAM is left to read.
// @spec NC-GYM-CARD-ENGINE-RUN-075, NC-GYM-CARD-ENGINE-RUN-131
#[test]
fn a_finished_run_started_again_resumes_at_its_last_record_and_passes() {
    let dir = good_dir("again");
    run(&dir, &Options::default());
    let before = outputs(&dir);
    let outcome = start(&dir, &Options::default(), &ALL, &mut NoWrappers).unwrap();
    assert_eq!(outcome.resume, ResumePoint { resumed: true, epoch: 3, first_record: 13 });
    assert_eq!((outcome.verdict, outcome.report.records_in, outcome.report.epochs_committed), (Verdict::Pass, 1, 0));
    assert_eq!(outputs(&dir), before);
}

// ---------------------------------------------------------------- refusals of the engine

/// The error of the bare engine on the same files; `start` must return the same one.
fn engine_refuses(dir: &Path, options: &Options, code: &str, exit_code: i32) {
    let bare = copy_dir(dir);
    let want = run_bare(&bare, options, &mut Noted::new()).unwrap_err();
    let e = start(dir, options, &NONE, &mut NoWrappers).unwrap_err();
    assert_code(&e, code, exit_code);
    let bare_detail = want.detail.replace(bare.to_str().unwrap(), dir.to_str().unwrap());
    assert_eq!((e.code, e.exit_code, &e.detail, e.after_restore), (want.code, want.exit_code, &bare_detail, want.after_restore));
    assert_eq!(format!("{:?}", e.report), format!("{:?}", want.report));
    drop(lock_dir(dir).unwrap());
}

// @spec NC-GYM-CARD-ENGINE-RUN-073, NC-GYM-CARD-ENGINE-RUN-125, NC-GYM-CARD-ENGINE-RUN-096
#[test]
fn images_of_which_none_is_valid_are_the_engines_to_refuse_and_the_sinks_keep_their_bytes() {
    let dir = stopped_dir("invalid-images", 2);
    let sinks = || ["egress.bin", "dlq.bin"].map(|f| std::fs::read(dir.join(f)).unwrap());
    let before = sinks();
    write(&dir, "sp.a", b"torn");
    write(&dir, "sp.b", b"");
    engine_refuses(&dir, &Options::default(), "NC-E-SAVEPOINT-INVALID", 65);
    assert_eq!(sinks(), before);
    assert!(!before[0].is_empty() && !before[1].is_empty());
}

// @spec NC-GYM-CARD-ENGINE-RUN-074, NC-GYM-CARD-ENGINE-RUN-096
#[test]
fn two_valid_images_of_one_epoch_are_the_engines_to_refuse() {
    let dir = stopped_dir("twin-images", 1);
    std::fs::copy(dir.join("sp.a"), dir.join("sp.b")).unwrap();
    engine_refuses(&dir, &Options::default(), "NC-E-INVARIANT", 70);
}

// @spec NC-GYM-CARD-ENGINE-RUN-096
#[test]
fn a_sink_that_is_too_short_is_the_engines_to_refuse() {
    let dir = stopped_dir("short-sink", 2);
    write(&dir, "egress.bin", b"");
    engine_refuses(&dir, &Options::default(), "NC-E-SINK-SHORT", 65);
}

// @spec NC-GYM-CARD-ENGINE-RUN-127
#[test]
fn a_stop_epoch_not_above_the_restored_one_is_the_engines_to_refuse() {
    for epoch in [1, 2] {
        engine_refuses(&stopped_dir("stop-too-low", 2), &stop_at(epoch), "NC-E-USAGE", 64);
    }
}

/// Restore pulls one record and is told of two.
// @spec NC-GYM-CARD-ENGINE-RUN-129, NC-GYM-CARD-ENGINE-RUN-096
#[test]
fn a_source_that_answers_with_more_records_than_it_was_asked_for_is_the_engines_to_refuse() {
    let dir = stopped_dir("boasting-source", 1);
    let boasting = || Noted { boasting_source: true, ..Noted::new() };
    let bare = run_bare(&copy_dir(&dir), &Options::default(), &mut boasting()).unwrap_err();
    let e = start(&dir, &Options::default(), &NONE, &mut boasting()).unwrap_err();
    assert_code(&e, "NC-E-INPUT-MISMATCH", 65);
    assert_eq!((e.code, e.exit_code, e.detail), (bare.code, bare.exit_code, bare.detail));
}

// @spec NC-GYM-CARD-ENGINE-RUN-126
#[test]
fn a_panic_of_settlement_ends_the_run_with_the_engines_invariant_error_and_commits_nothing_more() {
    let dir = good_dir("settlement-panics");
    let mut noted = Noted { corrupt_tick: Some(2), ..Noted::new() };
    assert_code(&start(&dir, &Options::default(), &NONE, &mut noted).unwrap_err(), "NC-E-INVARIANT", 70);
    assert_eq!(savepoint::verify(&dir.join("sp.a")).unwrap().epoch_id, 1);
    assert!(!dir.join("sp.b").exists());
    drop(lock_dir(&dir).expect("released"));
}

/// The panic comes from the caller's code, inside `start` and outside the engine.
// @spec NC-GYM-CARD-ENGINE-RUN-026
#[test]
fn a_panic_that_unwinds_through_start_releases_the_lock() {
    let dir = good_dir("panic-through-start");
    let mut noted = Noted::probed(|entry| assert_ne!(entry, "make egress", "the wrapper panics"));
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| start(&dir, &Options::default(), &NONE, &mut noted).map(|_| ())));
    assert!(unwound.is_err());
    drop(lock_dir(&dir).expect("released by the drop"));
}

// ---------------------------------------------------------------- the verdict of whole runs

fn failed(check: EndCheck, required: u64, found: u64) -> FailedCheck {
    FailedCheck { check, required: EndValue::Number(required), found: EndValue::Number(found) }
}

// @spec NC-GYM-CARD-ENGINE-RUN-043, NC-GYM-CARD-ENGINE-RUN-082, NC-GYM-CARD-ENGINE-RUN-092
#[test]
fn a_last_checkpoint_the_host_rejects_is_run_and_fails_the_last_commit_check() {
    let dir = scratch("rejected-checkpoint");
    let mut stream = good_stream();
    stream[12] = control(status::CHECKPOINT, 2, START_NS + 2 * HOUR_NS); // epoch 2 again
    write_records(&dir, &stream);
    let outcome = run(&dir, &Options::default());
    assert_eq!(outcome.verdict, Verdict::Fail(vec![failed(EndCheck::LastCommit, 13, 9)]));
    assert_eq!(outcome.report.records_dlq, 2);
}

/// The second CHECKPOINT names an epoch far ahead: it commits, every later one is dead-lettered, and the engine
/// still returns success.
// @spec NC-GYM-CARD-ENGINE-RUN-082, NC-GYM-CARD-ENGINE-RUN-086, NC-GYM-CARD-ENGINE-RUN-092
#[test]
fn a_forged_epoch_far_ahead_does_not_pass_on_the_first_run_or_when_started_again() {
    let mut stream = good_stream();
    stream[8] = control(status::CHECKPOINT, 1 << 63, START_NS + HOUR_NS);
    let last_commit = failed(EndCheck::LastCommit, 13, 9);
    let last_epoch = failed(EndCheck::LastEpoch, 3, 1 << 63);
    for (expected, want) in [(NONE, vec![last_commit]), (Expected { last_epoch: Some(3), ..NONE }, vec![last_commit, last_epoch])] {
        let dir = scratch("forged-epoch");
        write_records(&dir, &stream);
        for resumed in [false, true] {
            let outcome = start(&dir, &Options::default(), &expected, &mut NoWrappers).unwrap();
            assert_eq!((outcome.verdict, outcome.resume.resumed), (Verdict::Fail(want.clone()), resumed));
        }
        assert_eq!(records(&dir, "dlq.bin").iter().map(|r| r.dlq_reason).collect::<Vec<_>>(), [1, 9]);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-083, NC-GYM-CARD-ENGINE-RUN-092, NC-GYM-CARD-RULES-WIRE-119
#[test]
fn a_run_whose_only_checkpoint_is_rejected_ends_with_no_image_as_the_value_found() {
    let dir = scratch("no-image");
    write_records(&dir, &[control(status::TICK, 1, START_NS), control(status::CHECKPOINT, 0, START_NS), control(status::END_OF_STREAM, 0, START_NS)]);
    let want = FailedCheck { check: EndCheck::LastCommit, required: EndValue::Number(2), found: EndValue::NoImage };
    assert_eq!(run(&dir, &Options::default()).verdict, Verdict::Fail(vec![want]));
}

// @spec NC-GYM-CARD-ENGINE-RUN-081, NC-GYM-CARD-ENGINE-RUN-090, NC-GYM-CARD-ENGINE-RUN-130
#[test]
fn an_end_of_stream_in_the_middle_leaves_records_unread_and_fails_both_checks_that_show_it() {
    let dir = scratch("early-end");
    let mut stream = good_stream();
    stream.insert(9, control(status::END_OF_STREAM, 0, START_NS + HOUR_NS));
    write_records(&dir, &stream);
    let want = Verdict::Fail(vec![failed(EndCheck::RecordsRead, 15, 10), failed(EndCheck::LastCommit, 14, 9)]);
    assert_eq!(run(&dir, &Options::default()).verdict, want);
    assert_eq!(run(&dir, &Options::default()).verdict, want, "a resumed run counts from its first record");
}

/// The sinks tell their caller they are empty. The end checks look at the files.
// @spec NC-GYM-CARD-ENGINE-RUN-133, NC-GYM-CARD-ENGINE-RUN-086, NC-GYM-CARD-ENGINE-RUN-087, NC-GYM-CARD-ENGINE-RUN-088
#[test]
fn expected_values_are_compared_with_the_plain_files_and_not_with_what_a_wrapper_says() {
    let lying = || Noted { lying_sinks: true, ..Noted::new() };
    let dir = good_dir("lying-sinks");
    assert_eq!(start(&dir, &Options::default(), &ALL, &mut lying()).unwrap().verdict, Verdict::Pass);
    let dir = good_dir("lying-sinks");
    let wrong = Expected { last_epoch: Some(4), egress_records: Some(0), dead_letters: Some(0) };
    let want = vec![failed(EndCheck::LastEpoch, 4, 3), failed(EndCheck::EgressRecords, 0, 2), failed(EndCheck::DeadLetters, 0, 1)];
    assert_eq!(start(&dir, &Options::default(), &wrong, &mut lying()).unwrap().verdict, Verdict::Fail(want));
}

// @spec NC-GYM-CARD-ENGINE-RUN-084, NC-GYM-CARD-ENGINE-RUN-085
#[test]
fn a_run_with_a_stop_epoch_passes_at_that_epoch_and_fails_when_the_stream_ends_before_it() {
    let dir = good_dir("stop-epoch");
    let outcome = run(&dir, &stop_at(2));
    assert_eq!((outcome.verdict, outcome.report.stop), (Verdict::Pass, StopReason::StopAtEpoch(2)));
    let want = FailedCheck { check: EndCheck::Stop, required: EndValue::Stop(StopReason::StopAtEpoch(9)), found: EndValue::Stop(StopReason::EndOfStream) };
    assert_eq!(run(&dir, &stop_at(9)).verdict, Verdict::Fail(vec![want]));
}

/// The last call the engine makes on a seam is followed by the end checks. Here the egress file goes during the last
/// sync of the other sink, after the last look at its length.
// @spec NC-GYM-CARD-ENGINE-RUN-132
#[test]
fn a_sink_that_vanishes_after_the_last_sync_is_an_io_error_and_no_outcome() {
    let mut whole = Noted::new();
    start(&good_dir("sink-vanishes-count"), &Options::default(), &ALL, &mut whole).unwrap();
    let last = whole.of("dlq").iter().filter(|e| *e == "dlq sync").count();
    let dir = good_dir("sink-vanishes");
    let watched = dir.clone();
    let syncs = Mutex::new(0);
    let mut noted = Noted::probed(move |entry| {
        if entry == "dlq sync" {
            *syncs.lock().unwrap() += 1;
            if *syncs.lock().unwrap() == last {
                std::fs::remove_file(watched.join("egress.bin")).unwrap();
            }
        }
    });
    assert_code(&start(&dir, &Options::default(), &ALL, &mut noted).unwrap_err(), "NC-E-IO", 74);
    drop(lock_dir(&dir).expect("released"));
}

/// Every change of the length, in either sink, before each commit and before the end of the stream; begun anew and
/// resumed. No byte of an image is written after it.
// @spec NC-GYM-CARD-ENGINE-RUN-175
#[test]
fn a_sink_of_another_length_ends_the_run_before_the_next_commit_writes_anything() {
    type Change = fn(&Path);
    let changes: [(&str, Change); 4] = [
        ("ten bytes", |p| std::fs::write(p, [&std::fs::read(p).unwrap()[..], &[7; 10]].concat()).unwrap()),
        ("a record", |p| std::fs::write(p, [&std::fs::read(p).unwrap()[..], &[7; 128]].concat()).unwrap()),
        ("a byte less, or one more in an empty file", |p| {
            let mut bytes = std::fs::read(p).unwrap();
            if bytes.pop().is_none() {
                bytes.push(7);
            }
            std::fs::write(p, bytes).unwrap();
        }),
        ("gone", |p| std::fs::remove_file(p).unwrap()),
    ];
    // The entry at which the change is made: a tick is noted between the records before its checkpoint and that one.
    for (case, change) in changes {
        for sink in ["egress.bin", "dlq.bin"] {
            for (resumed, at) in [(false, "tick 1"), (false, "tick 2"), (false, "tick 3"), (true, "tick 2"), (true, "tick 3")] {
                let dir = if resumed { stopped_dir("length", 1) } else { good_dir("length") };
                let path = dir.join(sink);
                let mut noted = Noted::probed(move |entry| {
                    if entry == at {
                        change(&path);
                    }
                });
                let e = start(&dir, &Options::default(), &NONE, &mut noted).expect_err(case);
                assert_code(&e, "CARD-E-CHANGED", 65);
                assert!(e.to_string().contains(sink), "{case}, {at}: {e}");
                let entries = noted.entries();
                let after = &entries[entries.iter().position(|e| e == at).unwrap()..];
                assert!(!after.iter().any(|e| e.starts_with("storage")), "{case}, {sink}, {at}: {after:?}");
            }
        }
    }
}

/// The error and the entries of a run whose sink loses a byte, or gains one if it is empty, as the entry of this index
/// is noted.
fn changed_at(sink: &str, index: usize) -> (NcError, Vec<String>) {
    let dir = good_dir("changed-at");
    let path = dir.join(format!("{sink}.bin"));
    let seen = Mutex::new(0);
    let mut noted = Noted::probed(move |_| {
        let mut seen = seen.lock().unwrap();
        if *seen == index {
            let mut bytes = std::fs::read(&path).unwrap();
            if bytes.pop().is_none() {
                bytes.push(7);
            }
            std::fs::write(&path, bytes).unwrap();
        }
        *seen += 1;
    });
    let e = start(&dir, &topology(None, Some(1), None), &NONE, &mut noted).expect_err(&format!("{sink}, entry {index}"));
    (e, noted.entries())
}

/// The change is made just before every push in turn, and in another run just before every sync in turn. In the second
/// case no push comes between the change and the image, or the end of the stream, so only the look at the sync finds it.
// @spec NC-GYM-CARD-ENGINE-RUN-175, NC-GYM-CARD-ENGINE-RUN-176
#[test]
fn a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync() {
    let mut clean = Noted::new();
    start(&good_dir("changed-at-clean"), &topology(None, Some(1), None), &NONE, &mut clean).unwrap();
    let clean = clean.entries();
    for sink in ["egress", "dlq"] {
        for (call, least) in [("push", 2), ("sync", 4)] {
            let calls: Vec<usize> = (1..clean.len()).filter(|&i| clean[i].starts_with(&format!("{sink} {call}"))).collect();
            assert!(calls.len() >= least, "{sink} {call}: {clean:?}");
            for at in calls {
                // A push appends nothing; a sync is made and then judged, and nothing follows it.
                let last = if call == "push" { at - 1 } else { at };
                let (e, entries) = changed_at(sink, last);
                assert_code(&e, "CARD-E-CHANGED", 65);
                assert!(e.to_string().contains(&format!("{sink}.bin")), "{e}");
                assert_eq!(entries, clean[..=last], "{sink} {call}: something was called after the change");
            }
        }
    }
}

/// Bytes added after the last commit are met at the sync that ends the stream.
// @spec NC-GYM-CARD-ENGINE-RUN-175
#[test]
fn a_sink_that_grows_after_the_last_commit_is_found_at_the_end_of_the_stream() {
    let dir = good_dir("length-end");
    let path = dir.join("egress.bin");
    let tapped = Mutex::new(false);
    let mut noted = Noted::probed(move |entry| {
        // The last commit makes its image durable after the third tick; what follows is END_OF_STREAM.
        let mut third = tapped.lock().unwrap();
        *third |= entry == "tick 3";
        if *third && entry.starts_with("storage sync") {
            let mut bytes = std::fs::read(&path).unwrap();
            bytes.truncate(256);
            bytes.extend([7; 10]);
            std::fs::write(&path, bytes).unwrap();
        }
    });
    assert_code(&start(&dir, &Options::default(), &NONE, &mut noted).unwrap_err(), "CARD-E-CHANGED", 65);
}

// ---------------------------------------------------------------- where a stream ends, and what comes after it
// `start` refuses such streams before the first record; these are applied by the engine without it.

/// Two topologies: everything in one batch of one stage, and one record at a time through three threads.
fn both_topologies() -> [Options; 2] {
    [Options::default(), topology(Some(&[1, 1, 1]), Some(1), Some(1))]
}

/// What a run left: egress, dead letters and the images `sp.a` and `sp.b`, `None` for a file that is not there.
type Left = [Option<Vec<u8>>; 4];

/// Runs these ingress bytes without `start`, under the manifest of the good stream, so under the same run tag. The
/// result, what the run left, and the TICKs settlement got.
fn apply(name: &str, ingress: &[u8], options: &Options) -> (Result<RunReport, NcError>, Left, Vec<String>) {
    let dir = good_dir(name);
    write(&dir, "ingress.bin", ingress);
    let mut noted = Noted::new();
    let result = run_bare(&dir, options, &mut noted);
    let left = ["egress.bin", "dlq.bin", "sp.a", "sp.b"].map(|f| std::fs::read(dir.join(f)).ok());
    let ticks = noted.of("tick");
    (result, left, ticks)
}

fn bytes_of(stream: &[WireRecord]) -> Vec<u8> {
    bytemuck::cast_slice(stream).to_vec()
}

// @spec NC-GYM-CARD-RULES-WIRE-065, NC-GYM-CARD-RULES-WIRE-119
#[test]
fn an_input_that_stops_after_a_whole_record_ends_the_run_as_complete_and_only_an_accepted_checkpoint_commits() {
    let good = good_stream();
    let whole = apply("ends-whole", &bytes_of(&good), &Options::default()).1;
    for options in both_topologies() {
        let (result, at_epoch_2, _) = apply("ends-at-epoch-2", &bytes_of(&good[..9]), &options);
        assert_eq!(result.unwrap().epochs_committed, 2);
        assert!(at_epoch_2[2].is_some() && at_epoch_2[3].is_some());

        // Both legs of a request and a TICK follow the last CHECKPOINT: applied, and not committed.
        let end = control(status::END_OF_STREAM, 0, START_NS + 2 * HOUR_NS);
        let stale = control(status::CHECKPOINT, 2, START_NS + 2 * HOUR_NS); // epoch 2 again, a dead letter
        for (last, stop, dead) in
            [(vec![], StopReason::EndOfInput, 1), (vec![stale], StopReason::EndOfInput, 2), (vec![end], StopReason::EndOfStream, 1)]
        {
            let stream = [&good[..12], &last[..]].concat();
            let (result, left, ticks) = apply("ends-uncommitted", &bytes_of(&stream), &options);
            let report = result.unwrap();
            assert_eq!((report.stop, report.records_in, report.epochs_committed), (stop, stream.len() as u64, 2));
            assert_eq!(ticks, ["tick 1", "tick 2", "tick 3"]);
            assert_eq!(left[0], whole[0], "the approval after the last CHECKPOINT is in egress");
            assert_eq!(left[1].as_ref().unwrap().len(), dead * 128);
            assert!(left[2..] == at_epoch_2[2..], "the images are those of epoch 2");
        }

        // Without an accepted CHECKPOINT there is no table at all.
        for last in [vec![], vec![control(status::CHECKPOINT, 0, START_NS)], vec![end]] {
            let (result, left, _) = apply("ends-without-image", &bytes_of(&[&good[..3], &last[..]].concat()), &options);
            assert_eq!(result.unwrap().epochs_committed, 0);
            assert_eq!((&left[2], &left[3]), (&None, &None));
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-066, NC-GYM-CARD-RULES-WIRE-121, NC-GYM-CARD-RULES-WIRE-067
#[test]
fn an_input_cut_inside_a_record_applies_every_whole_record_and_no_byte_of_the_cut_one_and_then_fails() {
    let good = good_stream();
    for options in both_topologies() {
        // The record cut is an approved request, a record the host rejects, another request, a TICK and a CHECKPOINT.
        for cut in [4, 6, 9, 11, 12] {
            let (result, whole, whole_ticks) = apply("cut-between", &bytes_of(&good[..cut]), &options);
            assert_eq!(result.unwrap().records_in, cut as u64);
            for extra in [1, 64, 127] {
                let (result, left, ticks) = apply("cut-inside", &bytes_of(&good)[..cut * 128 + extra], &options);
                let e = result.expect_err("a partial record is no end of a run");
                assert_code(&e, "NC-E-INPUT-TRUNCATED", 65);
                assert_eq!(e.report.unwrap().records_in, cut as u64);
                assert!(left == whole, "record {cut}, {extra} bytes of it: the outputs are those of the whole records");
                assert_eq!(ticks, whole_ticks);
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-120, NC-GYM-CARD-RULES-WIRE-067
#[test]
fn bytes_of_a_partial_record_after_an_accepted_end_of_stream_neither_fail_the_run_nor_change_its_outputs() {
    let good = good_stream();
    for options in both_topologies() {
        let (result, whole, whole_ticks) = apply("trailing-none", &bytes_of(&good), &options);
        assert_eq!(result.unwrap().stop, StopReason::EndOfStream);
        // A record the host rejects, a request, a TICK and a CHECKPOINT.
        for next in [6, 4, 11, 12] {
            for extra in [1, 64, 127] {
                let ingress = [&bytes_of(&good)[..], &bytes_of(&good[next..=next])[..extra]].concat();
                let (result, left, ticks) = apply("trailing", &ingress, &options);
                let report = result.unwrap();
                assert_eq!((report.stop, report.records_in), (StopReason::EndOfStream, RECORDS));
                assert!(left == whole, "{extra} bytes of record {next}");
                assert_eq!(ticks, whole_ticks);
            }
        }
    }
}

/// For every `k`: the first `k` records alone, and with two different streams after them.
// @spec NC-GYM-CARD-RULES-INV-026
#[test]
fn what_the_first_k_records_put_into_egress_and_dead_letters_does_not_depend_on_the_records_after_them() {
    let good = good_stream();
    let mut other = request(1, START_NS + 5 * HOUR_NS).to_vec();
    other.extend([control(status::POISON, 9, 0), control(status::TICK, 9, START_NS + 6 * HOUR_NS), control(status::CHECKPOINT, 9, 0)]);
    for options in both_topologies() {
        let mut lengths = Vec::new();
        for k in 0..=good.len() {
            let sinks = |stream: &[WireRecord]| {
                let (result, [egress, dlq, ..], _) = apply("prefix", &bytes_of(stream), &options);
                result.unwrap();
                [egress, dlq].map(Option::unwrap_or_default)
            };
            let alone = sinks(&good[..k]);
            for after in [&good[k..], &other] {
                let with = sinks(&[&good[..k], after].concat());
                for (alone, with) in alone.iter().zip(&with) {
                    assert!(with.starts_with(alone), "k = {k}: the outputs of the first records changed with what follows");
                }
            }
            lengths.push(alone.map(|sink| sink.len() / 128));
        }
        // Record 4 and record 9 are approved, record 6 is a dead letter.
        let want: Vec<[usize; 2]> = (0..=good.len()).map(|k| [usize::from(k > 4) + usize::from(k > 9), usize::from(k > 6)]).collect();
        assert_eq!(lengths, want);
    }
}

// ---------------------------------------------------------------- the kinds of the files

/// The files of the engine leaf that a run writes, `lock` aside.
const WRITTEN: [&str; 6] = ["sp.a", "sp.b", "sp.a.tmp", "sp.b.tmp", "egress.bin", "dlq.bin"];

/// Gives up on what waits for ever: a FIFO opened by its name waits for its other end.
fn in_time<T: Send + 'static>(what: &str, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || tx.send(f()));
    rx.recv_timeout(std::time::Duration::from_secs(60)).unwrap_or_else(|e| panic!("{what}: {e}"))
}

/// Puts something that is no plain file at `file`. A name it leads to is `elsewhere` or the ingress.
fn put_other_kind(dir: &Path, file: &str, kind: &str) {
    let _ = std::fs::remove_file(dir.join(file));
    let link = |to: &str| std::os::unix::fs::symlink(to, dir.join(file)).unwrap();
    match kind {
        "fifo" => assert!(Command::new("mkfifo").arg(dir.join(file)).status().unwrap().success()),
        "link to the ingress" => link("ingress.bin"),
        "link to a directory" => link("."),
        "dangling link" => link("elsewhere"),
        "link to itself" => link(file),
        "second name of the ingress" => std::fs::hard_link(dir.join("ingress.bin"), dir.join(file)).unwrap(),
        _ => unreachable!(),
    }
}

const OTHER_KINDS: [&str; 6] = ["fifo", "link to the ingress", "link to a directory", "dangling link", "link to itself", "second name of the ingress"];

// @spec NC-GYM-CARD-ENGINE-RUN-157
#[test]
fn a_lock_file_that_is_no_plain_file_is_refused_and_nothing_is_created_behind_it() {
    for kind in OTHER_KINDS {
        let dir = good_dir("lock-kind");
        put_other_kind(&dir, "lock", kind);
        let before = snapshot(&dir);
        let at = dir.clone();
        let e = in_time(kind, move || lock_dir(&at).map(|_| ()).expect_err("refused"));
        assert_code(&e, "CARD-E-FILE-KIND", 65);
        assert!(e.detail.contains("lock"), "{kind}: {e}");
        assert_eq!(snapshot(&dir), before, "{kind}");
        assert!(File::open(dir.join("ingress.bin")).unwrap().try_lock().is_ok(), "{kind}: the ingress is locked");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-158
#[test]
fn an_input_that_is_no_regular_file_is_refused_without_being_opened() {
    for file in ["ingress.manifest", "ingress.bin"] {
        for device in [false, true] {
            let dir = good_dir("input-kind");
            remove(&dir, file);
            if device {
                std::os::unix::fs::symlink("/dev/null", dir.join(file)).unwrap();
            } else {
                put_other_kind(&dir, file, "fifo");
            }
            let e = in_time(file, move || refused_by_both(&dir, &Options::default(), "CARD-E-FILE-KIND", 65));
            assert!(e.detail.contains(file), "{e}");
        }
    }
}

// The kill runs and `compare` share an ingress in this way.
// @spec NC-GYM-CARD-ENGINE-RUN-159
#[test]
fn an_input_with_a_second_name_or_behind_a_link_runs_with_the_same_outputs() {
    let clean = good_dir("input-names-clean");
    run(&clean, &Options::default());
    for file in ["ingress.manifest", "ingress.bin"] {
        let named = good_dir("input-names");
        std::fs::hard_link(named.join(file), named.join("second")).unwrap();
        let linked = good_dir("input-linked");
        std::fs::rename(linked.join(file), linked.join("elsewhere")).unwrap();
        std::os::unix::fs::symlink("elsewhere", linked.join(file)).unwrap();
        for dir in [named, linked] {
            check_inputs(&dir, &Options::default()).unwrap();
            assert_eq!(start(&dir, &Options::default(), &ALL, &mut NoWrappers).unwrap().verdict, Verdict::Pass);
            assert_eq!(outputs(&dir), outputs(&clean));
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-160
#[test]
fn a_file_a_run_writes_that_is_no_plain_file_is_refused_before_a_wrapper_is_called() {
    for file in WRITTEN {
        for kind in OTHER_KINDS {
            let dir = stopped_dir("written-kind", 2);
            put_other_kind(&dir, file, kind);
            let e = in_time(kind, move || refused(&dir, &Options::default(), "CARD-E-FILE-KIND", 65));
            assert!(e.detail.contains(file), "{file}, {kind}: {e}");
        }
    }
}

// ---------------------------------------------------------------- the restore's refusals, made at the start

/// Makes one of the directories the engine's restore refuses, with the options it refuses them under.
fn unrestorable(case: &str) -> (PathBuf, Options, &'static str, i32) {
    let dir = stopped_dir("unrestorable", 2);
    match case {
        "no valid image and no sink" => {
            write(&dir, "sp.a", b"torn");
            write(&dir, "sp.b", b"");
            remove(&dir, "egress.bin");
            remove(&dir, "dlq.bin");
            (dir, Options::default(), "NC-E-SAVEPOINT-INVALID", 65)
        }
        "one epoch twice" => {
            std::fs::copy(dir.join("sp.a"), dir.join("sp.b")).unwrap();
            (dir, Options::default(), "NC-E-INVARIANT", 70)
        }
        "no barrier before the offset" => {
            let stream = good_stream();
            forge(&dir.join("sp.b"), |h| {
                h.ingress_record_offset = 6;
                h.barrier_timestamp_ns = stream[5].timestamp_ns;
            });
            (dir, Options::default(), "NC-E-INPUT-MISMATCH", 65)
        }
        "short egress" => {
            write(&dir, "egress.bin", &[0; 127]);
            (dir, Options::default(), "NC-E-SINK-SHORT", 65)
        }
        // The engine has cut nothing yet when it finds this, but both sinks hold a tail it would cut.
        "short dead letters" => {
            let egress = std::fs::read(dir.join("egress.bin")).unwrap();
            write(&dir, "egress.bin", &[&egress[..], &[7; 300]].concat());
            write(&dir, "dlq.bin", b"");
            (dir, Options::default(), "NC-E-SINK-SHORT", 65)
        }
        "stop epoch reached" => {
            let egress = std::fs::read(dir.join("egress.bin")).unwrap();
            write(&dir, "egress.bin", &[&egress[..], &[7; 300]].concat());
            (dir, stop_at(2), "NC-E-USAGE", 64)
        }
        _ => unreachable!(),
    }
}

// The engine runs over the same directory after `start`, so that the messages name the same paths.
// @spec NC-GYM-CARD-ENGINE-RUN-073, NC-GYM-CARD-ENGINE-RUN-074, NC-GYM-CARD-ENGINE-RUN-127, NC-GYM-CARD-ENGINE-RUN-162
// @spec NC-GYM-CARD-ENGINE-RUN-163, NC-GYM-CARD-ENGINE-RUN-164, NC-GYM-CARD-ENGINE-RUN-173
#[test]
fn what_the_restore_would_refuse_is_refused_before_a_wrapper_is_called_or_a_sink_is_created_or_cut() {
    for case in ["no valid image and no sink", "one epoch twice", "no barrier before the offset", "short egress", "short dead letters", "stop epoch reached"] {
        let (dir, options, code, exit_code) = unrestorable(case);
        let e = refused(&dir, &options, code, exit_code);
        let bare = run_bare(&dir, &options, &mut Noted::new()).expect_err(case);
        assert_eq!((e.code, e.exit_code, &e.detail), (bare.code, bare.exit_code, &bare.detail), "{case}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-161, NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_sink_that_cannot_be_written_is_refused_before_a_wrapper_is_called_and_before_a_short_one() {
    for (file, short) in [("egress.bin", None), ("dlq.bin", None), ("egress.bin", Some("dlq.bin"))] {
        let dir = stopped_dir("read-only-sink", 2);
        if let Some(short) = short {
            write(&dir, short, b"");
        }
        let mut read_only = std::fs::metadata(dir.join(file)).unwrap().permissions();
        read_only.set_readonly(true);
        std::fs::set_permissions(dir.join(file), read_only).unwrap();
        let e = refused(&dir, &Options::default(), "NC-E-IO", 74);
        assert!(e.detail.contains(file), "{e}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn of_two_refusals_the_kind_of_a_file_comes_before_the_images_and_a_missing_sink_before_the_restore() {
    // A stream that is refused, beside a dead-letter file of another kind.
    let dir = stopped_dir("order-stream", 2);
    put_other_kind(&dir, "dlq.bin", "dangling link");
    write(&dir, "ingress.bin", b"short");
    refused(&dir, &Options::default(), "CARD-E-INGRESS-MISMATCH", 65);
    // An image of another run beside one.
    let dir = stopped_dir("order-image", 2);
    put_other_kind(&dir, "dlq.bin", "dangling link");
    forge(&dir.join("sp.b"), |h| h.epoch_id = 0);
    refused(&dir, &Options::default(), "CARD-E-FILE-KIND", 65);
    remove(&dir, "dlq.bin");
    refused(&dir, &Options::default(), "CARD-E-IMAGE-FOREIGN", 65);
    // One epoch twice beside a missing sink, a short sink beside a stop epoch already reached.
    let dir = stopped_dir("order-sink", 2);
    std::fs::copy(dir.join("sp.a"), dir.join("sp.b")).unwrap();
    remove(&dir, "dlq.bin");
    refused(&dir, &Options::default(), "CARD-E-SINK-MISSING", 65);
    let dir = stopped_dir("order-stop", 2);
    write(&dir, "dlq.bin", b"");
    refused(&dir, &stop_at(1), "NC-E-SINK-SHORT", 65);
}

// ---------------------------------------------------------------- what the engine wrote, and files changed under a run

/// The good stream with a second dead letter, in its third epoch.
fn letters_on_both_sides() -> Vec<WireRecord> {
    let mut s = good_stream();
    s.insert(9, control(status::POISON, 6, START_NS + HOUR_NS));
    s
}

// @spec NC-GYM-CARD-ENGINE-RUN-165
#[test]
fn the_outcome_counts_what_was_committed_before_the_resume_point_and_what_this_run_wrote() {
    let dir = scratch("written");
    write_records(&dir, &letters_on_both_sides());
    let first = start(&dir, &stop_at(2), &NONE, &mut NoWrappers).unwrap();
    assert_eq!(first.written, Written { egress: 1, dead_letters: 1 });
    // A tail that the restore cuts is no record the engine counts.
    let egress = std::fs::read(dir.join("egress.bin")).unwrap();
    write(&dir, "egress.bin", &[&egress[..], &[7; 300]].concat());
    let second = run(&dir, &Options::default());
    assert_eq!(second.written, Written { egress: 2, dead_letters: 2 });
    let again = run(&dir, &Options::default());
    assert_eq!(again.written, second.written);
    assert_eq!(["egress.bin", "dlq.bin"].map(|f| records(&dir, f).len()), [2, 2]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-166
#[test]
fn images_exchanged_after_the_start_checks_end_the_start_with_an_error_and_no_outcome() {
    let later = good_dir("exchanged-later");
    run(&later, &Options::default());
    let dir = stopped_dir("exchanged", 1);
    let (from, to) = (later.clone(), dir.clone());
    let mut noted = Noted::probed(move |entry| {
        if entry == "make source" {
            for file in ["sp.a", "sp.b", "egress.bin", "dlq.bin"] {
                std::fs::copy(from.join(file), to.join(file)).unwrap();
            }
        }
    });
    let e = start(&dir, &Options::default(), &NONE, &mut noted).expect_err("the engine resumed from an image that was never checked");
    assert_code(&e, "CARD-E-CHANGED", 65);
}

/// A finished run, what was noted before it, and what it wrote.
fn begun(name: &str) -> (PathBuf, Begun, Written) {
    let dir = good_dir(name);
    let begun = Begun::note(&dir, &check_inputs(&dir, &Options::default()).unwrap()).unwrap();
    let written = run(&dir, &Options::default()).written;
    (dir, begun, written)
}

// @spec NC-GYM-CARD-ENGINE-RUN-171, NC-GYM-CARD-ENGINE-RUN-172
#[test]
fn a_directory_that_nothing_else_touched_passes_and_the_comparison_leaves_it_as_it_was() {
    let (dir, begun, written) = begun("untouched");
    assert_eq!(written, Written { egress: 2, dead_letters: 1 });
    let before = snapshot(&dir);
    begun.check(&Options::default(), &written).unwrap();
    begun.check_dir().unwrap();
    assert_eq!(snapshot(&dir), before);
}

// @spec NC-GYM-CARD-ENGINE-RUN-167, NC-GYM-CARD-ENGINE-RUN-172
#[test]
fn a_directory_that_was_moved_away_is_a_change_whether_or_not_another_took_its_place() {
    for replaced in [false, true] {
        let (dir, begun, written) = begun("moved");
        let away = scratch("moved-away");
        std::fs::remove_dir_all(&away).unwrap();
        std::fs::rename(&dir, &away).unwrap();
        if replaced {
            copy_dir(&away);
            std::fs::rename(dir.with_file_name("run-start-copy-of-run-start-moved-away"), &dir).unwrap();
        }
        assert_code(&begun.check(&Options::default(), &written).unwrap_err(), "CARD-E-CHANGED", 65);
        assert_code(&begun.check_dir().unwrap_err(), "CARD-E-CHANGED", 65);
        assert_eq!(dir.exists(), replaced);
        // The same directory at its path again is no change.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::rename(&away, &dir).unwrap();
        begun.check(&Options::default(), &written).unwrap();
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-168, NC-GYM-CARD-ENGINE-RUN-169, NC-GYM-CARD-ENGINE-RUN-170, NC-GYM-CARD-ENGINE-RUN-172
#[test]
fn every_change_that_is_still_there_is_found_and_named() {
    type Change = fn(&Path);
    let cases: [(&str, Change, &str, i32, &str); 9] = [
        ("ingress byte", |d| flip_byte(d, "ingress.bin", 200), "CARD-E-INGRESS-MISMATCH", 65, "ingress.bin"),
        ("ingress gone", |d| remove(d, "ingress.bin"), "NC-E-INPUT-MISSING", 66, "ingress.bin"),
        ("another manifest", |d| edit_manifest(d, "issuers = 4", "issuers = 5"), "CARD-E-CHANGED", 65, "ingress.manifest"),
        ("egress longer by less than a record", |d| grow_file(d, "egress.bin", 10), "CARD-E-CHANGED", 65, "egress.bin"),
        ("egress longer by a record", |d| grow_file(d, "egress.bin", 128), "CARD-E-CHANGED", 65, "egress.bin"),
        ("egress shorter", |d| write(d, "egress.bin", b""), "CARD-E-CHANGED", 65, "egress.bin"),
        ("egress gone", |d| remove(d, "egress.bin"), "CARD-E-CHANGED", 65, "egress.bin"),
        ("dead letters longer", |d| grow_file(d, "dlq.bin", 1), "CARD-E-CHANGED", 65, "dlq.bin"),
        ("dead letters gone", |d| remove(d, "dlq.bin"), "CARD-E-CHANGED", 65, "dlq.bin"),
    ];
    for (name, change, code, exit_code, names) in cases {
        let (dir, begun, written) = begun("changed");
        change(&dir);
        let before = snapshot(&dir);
        let e = begun.check(&Options::default(), &written).expect_err(name);
        assert_code(&e, code, exit_code);
        assert!(e.detail.contains(names), "{name}: {e}");
        assert_eq!(snapshot(&dir), before, "{name}");
    }
    let (dir, begun, written) = begun("changed-lengths");
    grow_file(&dir, "egress.bin", 10);
    let e = begun.check(&Options::default(), &written).unwrap_err();
    assert!(e.detail.contains("256") && e.detail.contains("266"), "both lengths: {e}");
}

fn flip_byte(dir: &Path, file: &str, at: usize) {
    let mut bytes = std::fs::read(dir.join(file)).unwrap();
    bytes[at] ^= 1;
    write(dir, file, &bytes);
}

fn grow_file(dir: &Path, file: &str, by: usize) {
    let bytes = std::fs::read(dir.join(file)).unwrap();
    write(dir, file, &[&bytes[..], &vec![7; by]].concat());
}

// @spec NC-GYM-CARD-ENGINE-RUN-174
#[test]
fn of_several_changes_the_first_of_directory_inputs_manifest_egress_and_dead_letters_is_named() {
    let (dir, begun, written) = begun("changes");
    let names = |e: NcError| (e.code, ["ingress.bin", "ingress.manifest", "egress.bin", "dlq.bin"].into_iter().find(|f| e.detail.contains(f)));
    let check = || begun.check(&Options::default(), &written).map_err(names);
    grow_file(&dir, "dlq.bin", 1);
    assert_eq!(check(), Err(("CARD-E-CHANGED", Some("dlq.bin"))));
    grow_file(&dir, "egress.bin", 1);
    assert_eq!(check(), Err(("CARD-E-CHANGED", Some("egress.bin"))));
    edit_manifest(&dir, "issuers = 4", "issuers = 5");
    assert_eq!(check(), Err(("CARD-E-CHANGED", Some("ingress.manifest"))));
    flip_byte(&dir, "ingress.bin", 200);
    assert_eq!(check(), Err(("CARD-E-INGRESS-MISMATCH", Some("ingress.bin"))));
    let away = scratch("changes-away");
    std::fs::remove_dir_all(&away).unwrap();
    std::fs::rename(&dir, &away).unwrap();
    assert_eq!(check().unwrap_err().0, "CARD-E-CHANGED");
}
