// lane: proof-kill
//! A small pipeline to hold the probe and the parent against the real engine without any payment code: three
//! trivial operators, a tick handler, 130 slots on three pages, and a stream of six epochs with rejected
//! control records in it. A life of it is a process of its own: this test binary, started again.

use super::super::check::{CheckReport, Invariant};
use super::super::common::ProofError;
use super::super::epochs::{EpochLine, Epochs, LifeLine, Mark};
use super::super::plan::{Cut, Kill, KillClass, KillIndex};
use super::super::predict::Barrier;
use super::{Observed, Probe, ProbeOptions, Records, SeenCall};
use crate::run::files;
use nanocrick::savepoint::{self, FsStorage, OpenMode, Storage};
use nanocrick::{
    Algebra, FileSink, FileSource, NcError, OpCtx, OpInfo, Operator, Pipeline, RunReport, SavepointHeader, Sink, SlotRef, Source,
    StateTable, TickHandler, Verdict, WireRecord, DROP, EMIT, PASS, REJECT,
};
use nc_abi::{bytemuck, status};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

pub(crate) const SLOTS: u64 = 130;
pub(crate) const LAYOUT: u8 = 0xA1;
pub(crate) const PROFILE: u16 = 0x80A1;
/// Records of an interval, its CHECKPOINT included and last.
pub(crate) const INTERVAL: u64 = 25;
/// The epoch ids: gaps, so that an id is not mistaken for a position in the barrier list.
pub(crate) const IDS: [u64; 6] = [1, 2, 3, 14, 15, 16];
/// The offsets of the TICKs in an interval; the last one stands directly before the CHECKPOINT.
pub(crate) const TICK_OFFSETS: [u64; 3] = [7, 15, 23];

/// Position of the CHECKPOINT of the `g`-th epoch, `g` from 1.
pub(crate) fn barrier(g: u64) -> u64 {
    g * INTERVAL - 1
}

pub(crate) fn barriers() -> Vec<Barrier> {
    (1..=6).map(|g| Barrier { position: barrier(g), epoch_id: IDS[g as usize - 1] }).collect()
}

pub(crate) fn ticks() -> Vec<u64> {
    (0..6).flat_map(|i| TICK_OFFSETS.map(|t| i * INTERVAL + t)).collect()
}

fn sealed(mut r: WireRecord) -> WireRecord {
    r.record_flags = nc_abi::NC_RECFLAG_CRC_PRESENT;
    r.record_crc32 = nc_abi::record_crc32(&r);
    r
}

fn control(status_flag: u8, sequence_id: u64, at: u64) -> WireRecord {
    sealed(WireRecord { sequence_id, timestamp_ns: 1_000 + at, status_flag, ..bytemuck::Zeroable::zeroed() })
}

/// 151 records. Interval 3 also holds a CHECKPOINT whose id has passed and a TICK with a non-zero field: the host
/// dead-letters both, so neither is a barrier or a tick.
pub(crate) fn stream() -> Vec<WireRecord> {
    let mut out: Vec<WireRecord> = Vec::new();
    for at in 0..6 * INTERVAL {
        let (g, offset) = (at / INTERVAL, at % INTERVAL);
        out.push(if offset == INTERVAL - 1 {
            control(status::CHECKPOINT, IDS[g as usize], at)
        } else if TICK_OFFSETS.contains(&offset) {
            control(status::TICK, at + 1, at)
        } else if (g, offset) == (2, 10) {
            control(status::CHECKPOINT, 1, at)
        } else if (g, offset) == (2, 11) {
            sealed(WireRecord { domain_id: 5, ..control(status::TICK, at + 1, at) })
        } else {
            sealed(WireRecord {
                sequence_id: at + 1,
                timestamp_ns: 1_000 + at,
                domain_id: ((at * at * 7 + 3 * at) % 20) as u32,
                category_code: if offset == 5 { 9 } else { 1 },
                status_flag: status::NORMAL,
                layout_id: LAYOUT,
                primary_value: (at * 31 % 97) as i64,
                ..bytemuck::Zeroable::zeroed()
            })
        });
    }
    out.push(control(status::END_OF_STREAM, 0, 6 * INTERVAL));
    out
}

pub(crate) fn write_stream(dir: &Path, records: &[WireRecord]) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(files::INGRESS), bytemuck::cast_slice::<WireRecord, u8>(records)).unwrap();
}

/// A new empty directory below the workspace's `target/tmp`.
pub(crate) fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/proof-kill").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

/// A run directory over [`stream`].
pub(crate) fn run_dir(name: &str) -> PathBuf {
    let dir = scratch(name);
    write_stream(&dir, &stream());
    dir
}

// ---------------------------------------------------------------- operators and tick handler

struct Op(usize);

impl Operator for Op {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: ["toy.count", "toy.sum", "toy.emit"][self.0],
            abi_version: nc_abi::NC_ABI_VERSION,
            layout_id: LAYOUT,
            profile_id: PROFILE,
            owned_slot_bytes: 0xFF << (8 * self.0),
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let at = 8 * self.0;
        match self.0 {
            0 if rec.category_code == 9 => REJECT,
            0 => {
                slot.set_u64(at, slot.get_u64(at).wrapping_add(1));
                PASS
            }
            1 => {
                slot.set_i64(at, slot.get_i64(at).wrapping_add(rec.primary_value));
                PASS
            }
            _ => {
                let seen = slot.get_u64(at).wrapping_add(1);
                slot.set_u64(at, seen);
                // Depends on state, so wrong state shows in egress.
                if seen % 3 == 0 {
                    DROP
                } else {
                    EMIT
                }
            }
        }
    }
}

/// Where the tick handler keeps its count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Counting {
    /// In the slots: sound.
    #[default]
    InSlots,
    /// In its own memory: lost at every kill (forbidden by NC-CORE-RT-083).
    InMemory,
}

struct Tick {
    counting: Counting,
    count: u64,
}

impl TickHandler for Tick {
    fn on_tick(&mut self, _: u64, _: u64, state: &StateTable) {
        self.count = self.count.wrapping_add(1);
        for slot in 0..state.slot_count() as u32 {
            let mut bytes = state.read_slot(slot);
            let before = u64::from_le_bytes(bytes[24..32].try_into().unwrap());
            let count = match self.counting {
                Counting::InSlots => before.wrapping_add(1),
                Counting::InMemory => self.count,
            };
            bytes[24..32].copy_from_slice(&count.to_le_bytes());
            // Never zero, so a write that stops short of these bytes can be told from a whole one.
            bytes[40..64].fill(0x80 | (count as u8 & 0x3F));
            state.write_slot(slot, &bytes);
        }
    }
}

// ---------------------------------------------------------------- records

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len() / 2).map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap()).collect()
}

/// A shared list of what really happened, in order.
pub(crate) type Log = Arc<Mutex<Vec<String>>>;

/// Records kept in the file `toy.tsv` and in `kept-<epoch id>`. `refuse` names a write that fails: `life`,
/// `epoch <id>` or `keep <id>`; `lose life` drops the `life` line without a word. `violate <id>` makes the check of that epoch find a violation instead, and
/// `the verdict` ends a life that did all its work with exit 1.
pub(crate) struct ToyRecords {
    dir: PathBuf,
    refuse: String,
    log: Log,
}

impl ToyRecords {
    fn append(&mut self, what: &str, line: String) -> Result<(), ProofError> {
        self.refused(what)?;
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(self.dir.join("toy.tsv")).unwrap();
        file.write_all(line.as_bytes()).unwrap();
        self.log.lock().unwrap().push(format!("line {what}"));
        Ok(())
    }
    fn refused(&self, what: &str) -> Result<(), ProofError> {
        match self.refuse == what {
            true => Err(ProofError { exit: 74, code: Some("NC-E-IO"), message: format!("toy refuses {what}") }),
            false => Ok(()),
        }
    }
}

impl Records for ToyRecords {
    fn open(&mut self) -> Result<u64, ProofError> {
        Ok(epochs(&self.dir).lives.len() as u64)
    }
    fn life(&mut self, l: &LifeLine) -> Result<(), ProofError> {
        if self.refuse == "lose life" {
            return Ok(());
        }
        self.append("life", format!("life {} {} {}\n", l.life, l.epoch_id, l.ingress))
    }
    fn has_epoch(&self, epoch_id: u64) -> bool {
        epochs(&self.dir).epochs.iter().any(|e| e.epoch_id == epoch_id)
    }
    fn epoch(&mut self, mark: Mark, life: u64, h: &SavepointHeader) -> Result<(), ProofError> {
        let mark = if mark == Mark::Closed { "closed" } else { "restored" };
        self.append(&format!("epoch {}", h.epoch_id), format!("epoch {mark} {life} {}\n", hex(bytemuck::bytes_of(h))))
    }
    fn has_image(&self, epoch_id: u64) -> bool {
        self.dir.join(format!("kept-{epoch_id}")).exists()
    }
    fn keep(&mut self, image: &Path, epoch_id: u64) -> Result<(), ProofError> {
        self.refused(&format!("keep {epoch_id}"))?;
        std::fs::copy(image, self.dir.join(format!("kept-{epoch_id}"))).unwrap();
        Ok(())
    }
    fn check(&mut self, image: &Path, h: &SavepointHeader) -> Result<CheckReport, ProofError> {
        // What is checked is on disk, whole and valid.
        assert_eq!(savepoint::verify(image).unwrap().epoch_id, h.epoch_id);
        self.log.lock().unwrap().push(format!("check {}", h.epoch_id));
        let violation = super::Violation {
            invariant: Invariant::V(1),
            epoch_id: h.epoch_id,
            slot: 3,
            field: "toy",
            expected: "1".into(),
            found: "2".into(),
        };
        // Epochs 2 and 14 allow less than the others.
        let skipped: &[u8] = if h.epoch_id == 2 { &[14, 18] } else if h.epoch_id == 14 { &[18] } else { &[] };
        Ok(CheckReport {
            violations: if self.refuse == format!("violate {}", h.epoch_id) { vec![violation] } else { Vec::new() },
            evaluated: (1..=18).filter(|v| !skipped.contains(v)).map(Invariant::V).collect(),
            skipped: skipped.iter().map(|&v| (Invariant::V(v), "toy")).collect(),
        })
    }
}

/// Reads `toy.tsv`.
pub(crate) fn epochs(dir: &Path) -> Epochs {
    let mut out = Epochs::default();
    for line in std::fs::read_to_string(dir.join("toy.tsv")).unwrap_or_default().lines() {
        let f: Vec<&str> = line.split(' ').collect();
        let n = |i: usize| f[i].parse::<u64>().unwrap();
        if f[0] == "life" {
            out.lives.push(LifeLine { life: n(1), epoch_id: n(2), ingress: n(3) });
        } else {
            let header: [u8; 128] = unhex(f[3]).try_into().unwrap();
            let mark = if f[1] == "closed" { Mark::Closed } else { Mark::Restored };
            out.epochs.push(epoch_line(mark, n(2), &bytemuck::pod_read_unaligned(&header)));
        }
    }
    out
}

pub(crate) fn epoch_line(mark: Mark, life: u64, h: &SavepointHeader) -> EpochLine {
    EpochLine {
        mark,
        life,
        epoch_id: h.epoch_id,
        ingress: h.ingress_record_offset,
        egress: h.egress_record_offset,
        dlq: h.dlq_record_offset,
        state_root: h.state_root,
        header: bytemuck::cast(*h),
    }
}

/// The newest valid image, judged by the engine.
pub(crate) fn newest(dir: &Path) -> Option<SavepointHeader> {
    [files::IMAGE_A, files::IMAGE_B].iter().filter_map(|f| savepoint::verify(&dir.join(f)).ok()).max_by_key(|h| h.epoch_id)
}

/// `FsStorage` that logs each call as it returns, below the probe.
struct LoggedStorage(Log);

impl LoggedStorage {
    fn log<T>(&self, call: &str, r: std::io::Result<T>) -> std::io::Result<T> {
        self.0.lock().unwrap().push(call.to_string());
        r
    }
}

impl Storage for LoggedStorage {
    type File = File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<File> {
        self.log("open", FsStorage.open(path, mode))
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.log("exists", FsStorage.exists(path))
    }
    fn len(&mut self, f: &mut File) -> std::io::Result<u64> {
        self.log("len", FsStorage.len(f))
    }
    fn set_len(&mut self, f: &mut File, len: u64) -> std::io::Result<()> {
        self.log("set_len", FsStorage.set_len(f, len))
    }
    fn write_at(&mut self, f: &mut File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        self.log(if offset == 0 { "header" } else { "write_at" }, FsStorage.write_at(f, offset, buf))
    }
    fn read_at(&mut self, f: &mut File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.log("read_at", FsStorage.read_at(f, offset, buf))
    }
    fn sync_data(&mut self, f: &mut File) -> std::io::Result<()> {
        self.log("sync_data", FsStorage.sync_data(f))
    }
    fn start_writeback(&mut self, f: &mut File) -> std::io::Result<()> {
        self.log("start_writeback", FsStorage.start_writeback(f))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.log("rename", FsStorage.rename(from, to))
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.log("sync_dir", FsStorage.sync_dir(dir))
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.log("remove", FsStorage.remove(path))
    }
}

// ---------------------------------------------------------------- a life

/// One life of the toy.
#[derive(Clone, Debug)]
pub(crate) struct ToyLife {
    pub dir: PathBuf,
    pub life: Option<u64>,
    pub kill: Option<Kill>,
    /// The evidence file; `evidence.tsv` in `dir` unless changed.
    pub evidence: PathBuf,
    pub partition: Vec<usize>,
    pub batch: usize,
    pub ring: usize,
    pub stop_at: Option<u64>,
    pub pause_at: Option<u64>,
    /// Keep the images of every epoch.
    pub keep: bool,
    /// Check the invariants of every epoch.
    pub check: bool,
    pub counting: Counting,
    /// Remove both images before the run: a recovery that ignores the savepoint.
    pub forget: bool,
    /// Never end, with a child process that never ends either.
    pub hang: bool,
    /// See [`ToyRecords`].
    pub refuse: String,
}

impl ToyLife {
    pub(crate) fn new(dir: &Path) -> ToyLife {
        ToyLife {
            dir: dir.to_path_buf(),
            life: None,
            kill: None,
            evidence: dir.join("evidence.tsv"),
            partition: vec![3],
            batch: 7,
            ring: 4,
            stop_at: None,
            pause_at: None,
            keep: false,
            check: false,
            counting: Counting::InSlots,
            forget: false,
            hang: false,
            refuse: String::new(),
        }
    }
    pub(crate) fn kill(mut self, kill: Kill) -> ToyLife {
        self.kill = Some(kill);
        self
    }
    /// The process of this life.
    pub(crate) fn command(&self) -> Command {
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "proof::probe::toy::the_process_of_a_toy_life", "--nocapture", "--test-threads", "1"]);
        let number = |n: Option<u64>| n.map_or(String::new(), |n| n.to_string());
        let sizes: Vec<String> = self.partition.iter().map(|s| s.to_string()).collect();
        c.env("NC_TOY_DIR", &self.dir)
            .env("NC_TOY_LIFE", number(self.life))
            .env("NC_TOY_KILL", self.kill.as_ref().map_or(String::new(), kill_text))
            .env("NC_TOY_EVIDENCE", &self.evidence)
            .env("NC_TOY_SHAPE", format!("{}/{}/{}", sizes.join(","), self.batch, self.ring))
            .env("NC_TOY_STOP", number(self.stop_at))
            .env("NC_TOY_PAUSE", number(self.pause_at))
            .env("NC_TOY_FLAGS", format!("{}/{}/{}/{}/{}", self.keep, self.counting == Counting::InMemory, self.forget, self.hang, self.check))
            .env("NC_TOY_REFUSE", &self.refuse);
        c
    }
    fn from_env() -> Option<ToyLife> {
        let var = |name: &str| std::env::var(name).ok();
        let number = |name: &str| var(name).filter(|v| !v.is_empty()).map(|v| v.parse::<u64>().unwrap());
        let mut life = ToyLife::new(Path::new(&var("NC_TOY_DIR")?));
        life.life = number("NC_TOY_LIFE");
        life.kill = var("NC_TOY_KILL").filter(|v| !v.is_empty()).map(|v| parse_kill(&v));
        life.evidence = PathBuf::from(var("NC_TOY_EVIDENCE")?);
        let shape = var("NC_TOY_SHAPE")?;
        let shape: Vec<&str> = shape.split('/').collect();
        life.partition = shape[0].split(',').map(|s| s.parse().unwrap()).collect();
        (life.batch, life.ring) = (shape[1].parse().unwrap(), shape[2].parse().unwrap());
        life.stop_at = number("NC_TOY_STOP");
        life.pause_at = number("NC_TOY_PAUSE");
        let flags: Vec<bool> = var("NC_TOY_FLAGS")?.split('/').map(|f| f == "true").collect();
        life.keep = flags[0];
        life.counting = if flags[1] { Counting::InMemory } else { Counting::InSlots };
        (life.forget, life.hang, life.check) = (flags[2], flags[3], flags[4]);
        life.refuse = var("NC_TOY_REFUSE")?;
        Some(life)
    }
}

/// `class:epoch:index:cut`, the toy's own form of a kill.
pub(crate) fn kill_text(k: &Kill) -> String {
    let index = match k.index {
        KillIndex::At(n) => n.to_string(),
        KillIndex::After => "after".to_string(),
    };
    let cut = match k.cut {
        Cut::Whole => "-".to_string(),
        Cut::Bytes(n) => n.to_string(),
        Cut::Drawn(n) => format!("~{n}"),
    };
    format!("{:?}:{}:{index}:{cut}", k.class, k.epoch_id)
}

/// The kill of a text of [`kill_text`].
pub(crate) fn parse_kill(text: &str) -> Kill {
    let f: Vec<&str> = text.split(':').collect();
    let classes = [KillClass::Commit, KillClass::Restore, KillClass::Source, KillClass::Egress, KillClass::Dlq, KillClass::Tick];
    Kill {
        class: classes.into_iter().find(|c| format!("{c:?}") == f[0]).unwrap(),
        epoch_id: f[1].parse().unwrap(),
        index: if f[2] == "after" { KillIndex::After } else { KillIndex::At(f[2].parse().unwrap()) },
        cut: match f[3].strip_prefix('~') {
            Some(drawn) => Cut::Drawn(drawn.parse().unwrap()),
            None if f[3] == "-" => Cut::Whole,
            None => Cut::Bytes(f[3].parse().unwrap()),
        },
    }
}

/// What a life that ended by itself left behind.
pub(crate) struct Ran {
    pub report: Result<RunReport, NcError>,
    pub observed: Observed,
    /// The probe's calls.
    pub calls: Vec<SeenCall>,
    /// The storage calls below the probe and the lines written, in the order they happened.
    pub log: Vec<String>,
}

/// The pipeline of a life over any seams.
fn pipeline<S, E, D, St, T>(life: &ToyLife, source: S, egress: E, dlq: D, storage: St, tick: T) -> Pipeline
where
    S: Source + 'static,
    E: Sink + 'static,
    D: Sink + 'static,
    St: Storage + Send + 'static,
    T: TickHandler,
{
    let builder = Pipeline::builder()
        .source(source)
        .sink(egress)
        .dlq(dlq)
        .savepoint(life.dir.join(files::SAVEPOINT_BASE))
        .storage(storage)
        .operators(vec![Box::new(Op(0)), Box::new(Op(1)), Box::new(Op(2))])
        .partition(&life.partition)
        .profile(PROFILE)
        .layout(LAYOUT)
        .slot_count(SLOTS)
        .batch_size(life.batch)
        .ring_capacity(life.ring)
        .tick_handler(tick);
    match life.stop_at {
        Some(epoch) => builder.stop_at_epoch(epoch),
        None => builder,
    }
    .build()
    .unwrap()
}

/// Runs a life without a probe.
pub(crate) fn run_bare(life: &ToyLife) -> Result<RunReport, NcError> {
    let sink = |f: &str| FileSink::open_lazy(&life.dir.join(f)).unwrap();
    let source = FileSource::open(&life.dir.join(files::INGRESS)).unwrap();
    let tick = Tick { counting: life.counting, count: 0 };
    pipeline(life, source, sink(files::EGRESS), sink(files::DLQ), FsStorage, tick).run()
}

/// Runs a life in this process.
pub(crate) fn run(life: &ToyLife) -> Ran {
    let dir = &life.dir;
    if life.forget {
        for f in [files::IMAGE_A, files::IMAGE_B] {
            let _ = std::fs::remove_file(dir.join(f));
        }
    }
    let log = Log::default();
    let records = ToyRecords { dir: dir.clone(), refuse: life.refuse.clone(), log: log.clone() };
    let options = ProbeOptions {
        life: life.life,
        kill: life.kill.map(|k| (k, life.evidence.clone())),
        pause_at: life.pause_at,
        check_invariants: life.check,
        keep_images: life.keep.then_some(super::EpochSelection::All),
        ..ProbeOptions::default()
    };
    let mut probe = Probe::with_records(dir, options, Box::new(records));
    probe.trace_calls();
    let source = probe.wrap_source(FileSource::open(&dir.join(files::INGRESS)).unwrap()).unwrap();
    let egress = probe.wrap_egress(FileSink::open_lazy(&dir.join(files::EGRESS)).unwrap());
    let dlq = probe.wrap_dlq(FileSink::open_lazy(&dir.join(files::DLQ)).unwrap());
    let storage = probe.wrap_storage(LoggedStorage(log.clone()));
    let tick = probe.wrap_tick(Tick { counting: life.counting, count: 0 });
    let report = pipeline(life, source, egress, dlq, storage, tick).run();
    let log = log.lock().unwrap().clone();
    Ran { report, observed: probe.observed(), calls: probe.calls(), log }
}

/// Not a test: with `NC_TOY_DIR` set this test binary is one life of the toy.
#[test]
fn the_process_of_a_toy_life() {
    let Some(life) = ToyLife::from_env() else { return };
    if life.hang {
        let mut child = Command::new("sleep").arg("600").spawn().unwrap();
        std::fs::write(life.dir.join("grandchild"), child.id().to_string()).unwrap();
        let _ = child.wait();
    }
    let ran = run(&life);
    // Reached only when neither a kill nor a refused record ended the process inside a seam call.
    println!("the engine returned: {:?}", ran.report.as_ref().map(|r| r.stop));
    // As `card-year life` ends: 1 for a failed check, 2 when it checked fewer epochs than there are.
    let checked = ran.observed.checked.len();
    let verdict = if life.refuse == "the verdict" || !ran.observed.violations.is_empty() {
        1
    } else if life.check && checked < IDS.len() {
        2
    } else {
        0
    };
    std::process::exit(ran.report.map_or_else(|e| e.exit_code, |_| verdict));
}
