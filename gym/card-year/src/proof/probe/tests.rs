// lane: proof-kill
//! The probe against fakes, and around the toy pipeline on the real engine and the real file system.

use super::super::common::ProofError;
use super::super::epochs::{LifeLine, Mark};
use super::super::life::{Evidence, Phase};
use super::super::schedule::CLOSING_SYNC;
use super::toy::{self, barrier, parse_kill, run, run_dir, ToyLife, INTERVAL};
use super::*;
use crate::run::files;
use nc_abi::bytemuck;
use nc_conformance::cell::{run_limited, Finished};
use std::os::unix::process::ExitStatusExt;
use std::sync::mpsc;
use std::time::Duration;

const HANG: Duration = Duration::from_secs(60);
const PAUSE: Duration = Duration::from_millis(200);

fn live(life: &ToyLife) -> Finished {
    run_limited(&mut life.command(), Some(HANG)).unwrap()
}

/// Runs a life that must die by its planned kill, and returns its evidence.
fn killed(life: &ToyLife) -> Evidence {
    let f = live(life);
    assert_eq!(f.status.signal(), Some(9), "{:?} did not die of SIGKILL: {:?}\n{}", life.kill, f.status, f.stderr);
    Evidence::read(&life.evidence).unwrap().expect("an evidence file")
}

fn bytes(dir: &Path, file: &str) -> Vec<u8> {
    std::fs::read(dir.join(file)).unwrap_or_default()
}

fn names(calls: &[SeenCall], phase: Phase, epoch_id: u64) -> Vec<&'static str> {
    calls.iter().filter(|c| c.phase == phase && c.epoch_id == epoch_id).map(|c| c.call).collect()
}

// ---------------------------------------------------------------- forwarding

type Calls = Arc<Mutex<Vec<String>>>;

/// Answers every call with a value of its own and writes down its arguments; `fail` makes it answer with errors.
#[derive(Clone)]
struct Fake {
    calls: Calls,
    fail: bool,
}

impl Fake {
    fn answer<T>(&self, call: String, value: T) -> Result<T, NcError> {
        self.calls.lock().unwrap().push(call.clone());
        if self.fail { Err(NcError::new("NC-E-IO", format!("fake {call}"))) } else { Ok(value) }
    }
    fn io<T>(&self, call: String, value: T) -> std::io::Result<T> {
        self.calls.lock().unwrap().push(call.clone());
        if self.fail { Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, format!("fake {call}"))) } else { Ok(value) }
    }
}

impl Source for Fake {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        buf[0].sequence_id = 4711;
        self.answer(format!("pull {}", buf.len()), 1)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.answer(format!("seek {record_index}"), ())
    }
    fn len_records(&self) -> Option<u64> {
        self.answer("source len_records".into(), 51).ok()
    }
    fn sidecar_offset(&self) -> u64 {
        self.answer("sidecar_offset".into(), 52).unwrap_or(53)
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.answer(format!("restore_sidecar {committed}"), ())
    }
}

impl Sink for Fake {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.answer(format!("push {:?}", recs.iter().map(|r| r.sequence_id).collect::<Vec<_>>()), ())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.answer("sync".into(), 61)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.answer(format!("truncate {record_count}"), ())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.answer("sink len_records".into(), 62)
    }
}

impl Storage for Fake {
    type File = u32;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<u32> {
        self.io(format!("open {} {mode:?}", path.display()), 71)
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.io(format!("exists {}", path.display()), true)
    }
    fn len(&mut self, f: &mut u32) -> std::io::Result<u64> {
        self.io(format!("len {f}"), 72)
    }
    fn set_len(&mut self, f: &mut u32, len: u64) -> std::io::Result<()> {
        self.io(format!("set_len {f} {len}"), ())
    }
    fn write_at(&mut self, f: &mut u32, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        self.io(format!("write_at {f} {offset} {buf:?}"), ())
    }
    fn read_at(&mut self, f: &mut u32, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        buf.fill(0x5A);
        self.io(format!("read_at {f} {offset} {}", buf.len()), ())
    }
    fn sync_data(&mut self, f: &mut u32) -> std::io::Result<()> {
        self.io(format!("sync_data {f}"), ())
    }
    fn start_writeback(&mut self, f: &mut u32) -> std::io::Result<()> {
        self.io(format!("start_writeback {f}"), ())
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.io(format!("rename {} {}", from.display(), to.display()), ())
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.io(format!("sync_dir {}", dir.display()), ())
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.io(format!("remove {}", path.display()), ())
    }
}

impl TickHandler for Fake {
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        let _ = self.answer(format!("on_tick {tick_id} {timestamp_ns} {}", state.as_bytes().as_ptr() as usize), ());
    }
}

/// Every method of the four seams once, each result as text.
fn call_everything<F>(source: &mut dyn Source, sink: &mut dyn Sink, storage: &mut dyn Storage<File = F>, mut file: F) -> Vec<String> {
    let (a, b) = (Path::new("/x/sp.a.tmp"), Path::new("/x/sp.a"));
    let mut recs = [<WireRecord as bytemuck::Zeroable>::zeroed(); 3];
    let mut buf = [0u8; 5];
    let mut out = vec![
        format!("{:?}", storage.remove(a)),
        format!("{:?}", storage.open(b, OpenMode::ReadWrite).map(|_| ())),
        format!("{:?}", storage.len(&mut file)),
        format!("{:?}", storage.read_at(&mut file, 7, &mut buf)),
        format!("{:?}", source.len_records()),
        format!("{:?}", source.seek(17)),
        format!("{:?}", source.pull(&mut recs)),
        format!("{:?}", recs[0].sequence_id),
        format!("{:?}", sink.len_records()),
        format!("{:?}", sink.truncate(9)),
        format!("{:?}", source.restore_sidecar(33)),
    ];
    out.push(format!("{buf:?} {:?}", source.pull(&mut recs)));
    out.push(format!("{:?}", source.sidecar_offset()));
    out.push(format!("{:?}", sink.push(&recs[..2])));
    out.push(format!("{:?}", sink.push(&[])));
    out.push(format!("{:?}", sink.sync()));
    out.push(format!("{:?}", storage.exists(b)));
    out.push(format!("{:?}", storage.set_len(&mut file, 99)));
    out.push(format!("{:?}", storage.write_at(&mut file, 4096, &[1, 2, 3])));
    out.push(format!("{:?}", storage.write_at(&mut file, 0, &[4; 128])));
    out.push(format!("{:?}", storage.start_writeback(&mut file)));
    out.push(format!("{:?}", storage.sync_data(&mut file)));
    out.push(format!("{:?}", storage.rename(a, b)));
    out.push(format!("{:?}", storage.sync_dir(Path::new("/x"))));
    out
}

/// Records nothing and refuses nothing.
struct NoRecords;

impl Records for NoRecords {
    fn open(&mut self) -> Result<u64, ProofError> {
        Ok(0)
    }
    fn life(&mut self, _: &LifeLine) -> Result<(), ProofError> {
        Ok(())
    }
    fn has_epoch(&self, _: u64) -> bool {
        false
    }
    fn epoch(&mut self, _: Mark, _: u64, _: &SavepointHeader) -> Result<(), ProofError> {
        Ok(())
    }
    fn has_image(&self, _: u64) -> bool {
        false
    }
    fn keep(&mut self, _: &Path, _: u64) -> Result<(), ProofError> {
        Ok(())
    }
    fn check(&mut self, _: &Path, _: &SavepointHeader) -> Result<CheckReport, ProofError> {
        Ok(CheckReport::default())
    }
}

// @spec NC-GYM-CARD-PROOF-071
#[test]
fn every_method_of_the_four_seams_reaches_the_wrapped_object_with_its_arguments_and_returns_its_result() {
    let dir = toy::scratch("forward");
    for (fail, of_egress) in [(false, true), (true, true), (false, false), (true, false)] {
        let (bare, wrapped) = (Fake { calls: Calls::default(), fail }, Fake { calls: Calls::default(), fail });
        let want = call_everything::<u32>(&mut bare.clone(), &mut bare.clone(), &mut bare.clone(), 70);
        let mut probe = Probe::with_records(&dir, ProbeOptions::default(), Box::new(NoRecords));
        let mut source = probe.wrap_source(wrapped.clone()).unwrap();
        let (mut egress, mut dlq) = (probe.wrap_egress(wrapped.clone()), probe.wrap_dlq(wrapped.clone()));
        let sink: &mut dyn Sink = if of_egress { &mut egress } else { &mut dlq };
        let mut storage = probe.wrap_storage(wrapped.clone());
        let file = ProbeFile { inner: 70u32, path: PathBuf::from("/x/sp.a") };
        let got = call_everything(&mut source, sink, &mut storage, file);
        assert_eq!(got, want, "results, fail = {fail}");
        assert_eq!(*wrapped.calls.lock().unwrap(), *bare.calls.lock().unwrap(), "calls, fail = {fail}");

        let state = StateTable::new(1);
        wrapped.calls.lock().unwrap().clear();
        probe.wrap_tick(wrapped.clone()).on_tick(5, 6, &state);
        assert_eq!(*wrapped.calls.lock().unwrap(), [format!("on_tick 5 6 {}", state.as_bytes().as_ptr() as usize)]);
    }
}

// @spec NC-GYM-CARD-PROOF-071
#[test]
fn a_run_with_the_probe_leaves_the_files_and_the_report_of_a_run_without_it_in_any_topology() {
    let plain = run_dir("same-a");
    let first = toy::run_bare(&ToyLife::new(&plain)).unwrap();
    for (i, (partition, batch, ring)) in [(vec![3], 7, 4), (vec![1, 1, 1], 1, 1), (vec![2, 1], 333, 2), (vec![1, 2], 3, 16)].into_iter().enumerate() {
        let dir = run_dir(&format!("same-b{i}"));
        let ran = run(&ToyLife { partition, batch, ring, ..ToyLife::new(&dir) });
        assert_eq!(format!("{:?}", ran.report.unwrap()), format!("{first:?}"));
        for f in [files::EGRESS, files::DLQ, files::IMAGE_A, files::IMAGE_B] {
            assert!(!bytes(&dir, f).is_empty() && bytes(&dir, f) == bytes(&plain, f), "{f}");
        }
    }
}

// ---------------------------------------------------------------- kills

fn evidence(phase: Phase, epoch_id: u64, ordinal: u64, call: &str, file: &str, write: Option<(u64, u64, u64)>) -> Evidence {
    Evidence { phase, epoch_id, ordinal, call: call.into(), file: file.into(), write, calls: None }
}

// @spec NC-GYM-CARD-PROOF-072, NC-GYM-CARD-PROOF-073, NC-GYM-CARD-PROOF-079, NC-GYM-CARD-PROOF-090, NC-GYM-CARD-PROOF-092, NC-GYM-CARD-PROOF-094, NC-GYM-CARD-PROOF-546, NC-GYM-CARD-PROOF-549
#[test]
fn a_kill_at_a_call_of_any_class_dies_by_sigkill_after_the_call_and_leaves_evidence_of_it() {
    use Phase::*;
    let cases = [
        ("Restore:0:0:-", evidence(Restore, 0, 0, "remove", "sp.a.tmp", None)),
        ("Restore:0:4:-", evidence(Restore, 0, 4, "seek", "ingress.bin", None)),
        ("Restore:0:9:-", evidence(Restore, 0, 9, "restore_sidecar", "ingress.bin", None)),
        ("Source:1:10:-", evidence(Source, 0, 10, "pull", "ingress.bin", None)),
        ("Source:2:30:-", evidence(Source, 1, 30, "pull", "ingress.bin", None)),
        ("Source:16:150:-", evidence(Source, 16, 150, "pull", "ingress.bin", None)),
        ("Tick:14:82:-", evidence(Tick, 3, 82, "on_tick", "-", None)),
        // Position 61 holds a TICK the host rejects: it is not counted, and 65 is still the TICK at 65.
        ("Tick:3:65:-", evidence(Tick, 2, 65, "on_tick", "-", None)),
        ("Commit:1:0:-", evidence(Commit, 1, 0, "sync", "egress.bin", None)),
        ("Commit:14:0:-", evidence(Commit, 14, 0, "sync", "egress.bin", None)),
        ("Commit:1:1:-", evidence(Commit, 1, 1, "sync", "dlq.bin", None)),
        ("Commit:1:5:-", evidence(Commit, 1, 5, "write_at", "sp.a.tmp", Some((4096, 12288, 12288)))),
        // The one `sync_data` of a creation comes after its header too, and closes nothing.
        ("Commit:1:8:-", evidence(Commit, 1, 8, "sync_data", "sp.a.tmp", None)),
        ("Commit:1:9:-", evidence(Commit, 1, 9, "rename", "sp.a", None)),
        ("Commit:3:8:-", evidence(Commit, 3, 8, "sync_data", "sp.a", None)),
        ("Commit:3:9:-", evidence(Commit, 3, 9, "header", "sp.a", Some((0, 4096, 4096)))),
        ("Commit:3:10:-", evidence(Commit, 3, 10, CLOSING_SYNC, "sp.a", None)),
    ];
    for (i, (kill, want)) in cases.into_iter().enumerate() {
        for partition in [vec![3], vec![1, 1, 1]] {
            let dir = run_dir(&format!("kill-{i}-{}", partition.len()));
            let got = killed(&ToyLife { partition, ..ToyLife::new(&dir) }.kill(parse_kill(kill)));
            assert_eq!(got, want, "{kill}");
            // The call took effect.
            match kill {
                "Commit:1:9:-" => assert_eq!(toy::newest(&dir).map(|h| h.epoch_id), Some(1), "the rename was made"),
                "Commit:3:9:-" => assert_eq!(toy::newest(&dir).map(|h| h.epoch_id), Some(3), "the header was written"),
                "Commit:1:5:-" => assert!(bytes(&dir, "sp.a.tmp")[4096 + 40] >= 0x80, "the slots were written"),
                _ => {}
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-076
#[test]
fn a_torn_write_puts_exactly_the_planned_leading_bytes_into_the_file() {
    let whole = run_dir("torn-reference");
    run(&ToyLife { stop_at: Some(1), ..ToyLife::new(&whole) }).report.unwrap();
    let whole = bytes(&whole, files::IMAGE_A);
    // The slots end at 8320, with bytes that are not zero.
    for cut in [0usize, 1, 1000, 8319] {
        let dir = run_dir(&format!("torn-{cut}"));
        let got = killed(&ToyLife::new(&dir).kill(parse_kill(&format!("Commit:1:5:{cut}"))));
        assert_eq!(got.write, Some((4096, 12288, cut as u64)));
        let torn = bytes(&dir, "sp.a.tmp");
        assert_eq!(torn.len(), whole.len());
        assert!(torn[4096..4096 + cut] == whole[4096..4096 + cut], "the first {cut} bytes");
        assert!(torn[4096 + cut..].iter().all(|&b| b == 0), "nothing after {cut} bytes");
    }
    // A header torn in place: the new bytes up to the cut, then what the file held.
    let before = run_dir("torn-header-reference");
    run(&ToyLife { stop_at: Some(2), ..ToyLife::new(&before) }).report.unwrap();
    let after = run_dir("torn-header-after");
    run(&ToyLife { stop_at: Some(3), ..ToyLife::new(&after) }).report.unwrap();
    let (old, new) = (bytes(&before, files::IMAGE_A), bytes(&after, files::IMAGE_A));
    let dir = run_dir("torn-header");
    let got = killed(&ToyLife::new(&dir).kill(parse_kill("Commit:3:9:70")));
    assert_eq!(got, evidence(Phase::Commit, 3, 9, "header", "sp.a", Some((0, 4096, 70))));
    let torn = bytes(&dir, files::IMAGE_A);
    assert_eq!(torn[..70], new[..70]);
    assert_eq!(torn[70..128], old[70..128]);
    assert_ne!(old[70..128], new[70..128], "the case can tell the two headers apart");
}

// @spec NC-GYM-CARD-PROOF-077, NC-GYM-CARD-PROOF-091
#[test]
fn a_kill_inside_a_sink_record_leaves_every_earlier_record_and_the_planned_bytes_of_that_one() {
    let whole = run_dir("sink-reference");
    run(&ToyLife::new(&whole)).report.unwrap();
    let line = toy::epochs(&whole).epochs[2].clone();
    for (class, file, index) in [("Egress", files::EGRESS, line.egress - 2), ("Dlq", files::DLQ, 3)] {
        for cut in [0u64, 57, 127] {
            for (partition, batch) in [(vec![3], 4096), (vec![1, 1, 1], 2)] {
                let dir = run_dir(&format!("sink-{class}-{cut}-{batch}"));
                let life = ToyLife { partition, batch, ..ToyLife::new(&dir) }.kill(parse_kill(&format!("{class}:3:{index}:{cut}")));
                let got = killed(&life);
                let phase = if class == "Egress" { Phase::Egress } else { Phase::Dlq };
                assert_eq!(got, evidence(phase, 2, index, "push", file, Some((index * 128, 128, cut))));
                let length = (index * 128 + cut) as usize;
                assert!(bytes(&dir, file) == bytes(&whole, file)[..length], "{class} holds {} bytes, not {length}", bytes(&dir, file).len());
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-433
#[test]
fn the_evidence_holds_what_happened_where_the_plan_says_something_else() {
    // The plans name epochs, a cut and an index that do not occur at the instant they hit.
    let dir = run_dir("observed-epoch");
    assert_eq!(killed(&ToyLife::new(&dir).kill(parse_kill("Source:16:30:-"))), evidence(Phase::Source, 1, 30, "pull", "ingress.bin", None));
    let dir = run_dir("observed-tick");
    assert_eq!(killed(&ToyLife::new(&dir).kill(parse_kill("Tick:99:7:-"))), evidence(Phase::Tick, 0, 7, "on_tick", "-", None));
    let dir = run_dir("observed-cut");
    let got = killed(&ToyLife::new(&dir).kill(parse_kill("Commit:1:5:999999")));
    assert_eq!(got.write, Some((4096, 12288, 12288)), "the bytes written, not the bytes planned");
}

// @spec NC-GYM-CARD-PROOF-433, NC-GYM-CARD-PROOF-076
#[test]
fn a_drawn_cut_is_resolved_against_the_write_it_meets_and_the_evidence_holds_the_bytes() {
    let dir = run_dir("observed-drawn");
    let got = killed(&ToyLife::new(&dir).kill(parse_kill("Commit:1:5:~2001")));
    assert_eq!(got.write, Some((4096, 12288, 1000)), "(2001 >> 1) mod 12288");
    let dir = run_dir("observed-drawn-header");
    let got = killed(&ToyLife::new(&dir).kill(parse_kill("Commit:3:9:~261")));
    assert_eq!(got.write, Some((0, 4096, 1)), "(261 >> 1) mod 129");
    let dir = run_dir("observed-drawn-whole");
    let got = killed(&ToyLife::new(&dir).kill(parse_kill("Commit:1:5:~2000")));
    assert_eq!(got.write, Some((4096, 12288, 12288)));
}

// @spec NC-GYM-CARD-PROOF-073, NC-GYM-CARD-PROOF-089, NC-GYM-CARD-PROOF-549
#[test]
fn evidence_from_within_a_restore_says_epoch_0_whatever_is_on_disk_and_after_it_the_epoch_restored() {
    // One image, of epoch 1: 15 calls, and the last is the restore of the sidecar.
    let dir = run_dir("restore-evidence");
    run(&ToyLife { stop_at: Some(1), ..ToyLife::new(&dir) }).report.unwrap();
    let got = killed(&ToyLife::new(&dir).kill(parse_kill("Restore:1:14:-")));
    assert_eq!(got, evidence(Phase::Restore, 0, 14, "restore_sidecar", "ingress.bin", None));
    let got = killed(&ToyLife::new(&dir).kill(parse_kill("Restore:1:15:-")));
    assert_eq!((got.phase, got.epoch_id, got.ordinal, got.calls), (Phase::After, 1, 15, Some(15)));
}

// @spec NC-GYM-CARD-PROOF-094
#[test]
fn a_tick_kill_aimed_at_a_tick_the_host_rejects_never_lands() {
    let dir = run_dir("rejected-tick");
    let life = ToyLife::new(&dir).kill(parse_kill("Tick:3:61:-"));
    let f = live(&life);
    assert_eq!(f.status.code(), Some(0), "{}", f.stderr);
    assert!(!life.evidence.exists());
}

// @spec NC-GYM-CARD-PROOF-089, NC-GYM-CARD-PROOF-455
#[test]
fn an_index_past_the_last_call_kills_in_the_next_call_of_any_seam_and_says_how_many_there_were() {
    for (i, (kill, epoch_id, calls)) in
        [("Commit:2:11:-", 2, 11), ("Commit:2:99:~7", 2, 11), ("Commit:2:after:-", 2, 11), ("Restore:0:10:-", 0, 10), ("Restore:0:after:-", 0, 10)]
            .into_iter()
            .enumerate()
    {
        let dir = run_dir(&format!("after-{i}"));
        let got = killed(&ToyLife { partition: vec![1, 2], ..ToyLife::new(&dir) }.kill(parse_kill(kill)));
        assert_eq!((got.phase, got.epoch_id, got.calls), (Phase::After, epoch_id, Some(calls)), "{kill}");
        assert_eq!((got.ordinal, got.write), (calls, None), "{kill}: no write was planned there");
        assert_eq!(toy::newest(&dir).map_or(0, |h| h.epoch_id), epoch_id, "{kill}: the commit was finished");
    }
}

// @spec NC-GYM-CARD-PROOF-074
#[test]
fn no_seam_call_of_another_thread_completes_once_the_planned_call_was_performed() {
    // The evidence file is a pipe without a reader, so the probe stands still between the planned call and the signal.
    let dir = run_dir("frozen");
    let pipe = dir.join("pipe");
    assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
    let mut life = ToyLife { partition: vec![1, 1, 1], batch: 1, ring: 1024, ..ToyLife::new(&dir) }.kill(parse_kill("Egress:1:4:64"));
    life.evidence = pipe.clone();
    let mut child = life.command().stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
    let torn = 4 * 128 + 64;
    for _ in 0..3000 {
        if bytes(&dir, files::EGRESS).len() >= torn || child.try_wait().unwrap().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let sizes = || [files::EGRESS, files::DLQ].map(|f| bytes(&dir, f).len());
    let first = sizes();
    std::thread::sleep(PAUSE);
    let (second, alive) = (sizes(), child.try_wait().unwrap().is_none());
    let _ = child.kill();
    child.wait().unwrap();
    assert!(alive, "the life stands still at its kill");
    assert_eq!((first[0], first), (torn, second));
}

// @spec NC-GYM-CARD-PROOF-074, NC-GYM-CARD-PROOF-090
#[test]
fn a_call_on_every_other_seam_blocks_for_good_behind_a_kill_that_is_being_carried_out() {
    let dir = run_dir("frozen-seams");
    let unwritten = dir.join("scratch");
    let pipe = dir.join("pipe");
    assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
    let options = ProbeOptions { kill: Some((parse_kill("Source:1:0:-"), pipe)), ..ProbeOptions::default() };
    let mut probe = Probe::with_records(&dir, options, Box::new(NoRecords));
    let ingress = Fake { calls: Calls::default(), fail: false };
    let mut source = probe.wrap_source(ingress.clone()).unwrap();
    let (mut egress, mut dlq) = (probe.wrap_egress(Fake { calls: Calls::default(), fail: false }), probe.wrap_dlq(Fake { calls: Calls::default(), fail: false }));
    let (mut storage, mut tick) = (probe.wrap_storage(FsStorage), probe.wrap_tick(|_: u64, _: u64, _: &StateTable| {}));
    source.seek(0).unwrap();
    source.restore_sidecar(0).unwrap();
    let (done, finished) = mpsc::channel::<&'static str>();
    let spawn = |name: &'static str, call: Box<dyn FnOnce() + Send>| {
        let done = done.clone();
        std::thread::spawn(move || {
            call();
            let _ = done.send(name);
        });
    };
    // The threads stay behind blocked; nobody ever reads the pipe.
    spawn("pull", Box::new(move || drop(source.pull(&mut [<WireRecord as bytemuck::Zeroable>::zeroed(); 4]))));
    wait_for(|| ingress.calls.lock().unwrap().iter().any(|c| c == "pull 4"));
    spawn("egress push", Box::new(move || drop(egress.push(&[]))));
    spawn("dlq sync", Box::new(move || drop(dlq.sync())));
    spawn("storage write_at", Box::new(move || {
        let mut file = storage.open(&dir.join("scratch"), OpenMode::CreateTruncate);
        drop(file.as_mut().map(|f| storage.write_at(f, 0, &[1; 8])));
    }));
    spawn("tick", Box::new(move || tick.on_tick(1, 1, &StateTable::new(1))));
    drop(done);
    assert_eq!(finished.recv_timeout(PAUSE), Err(mpsc::RecvTimeoutError::Timeout));
    assert!(!unwritten.exists(), "the blocked call had no effect");
}

// @spec NC-GYM-CARD-PROOF-074
#[test]
fn with_a_kill_planned_no_call_of_another_thread_runs_during_a_call_and_without_one_the_threads_run_side_by_side() {
    for (kill, reached_during_the_call) in [(Some("Source:3:60:-"), false), (None, true)] {
        let dir = run_dir("side-by-side");
        let options = ProbeOptions { kill: kill.map(|k| (parse_kill(k), dir.join("life-0.tsv"))), ..ProbeOptions::default() };
        let mut probe = Probe::with_records(&dir, options, Box::new(NoRecords));
        let (began, begun) = mpsc::channel::<()>();
        let (release, released) = mpsc::channel::<()>();
        let mut tick = probe.wrap_tick(move |_: u64, _: u64, _: &StateTable| {
            began.send(()).unwrap();
            released.recv().unwrap();
        });
        let sink = Fake { calls: Calls::default(), fail: false };
        let mut egress = probe.wrap_egress(sink.clone());
        let mut source = probe.wrap_source(sink.clone()).unwrap();
        source.seek(0).unwrap();
        source.restore_sidecar(0).unwrap();
        let handler = std::thread::spawn(move || tick.on_tick(1, 1, &StateTable::new(1)));
        begun.recv().unwrap();
        let (done, finished) = mpsc::channel::<()>();
        let pusher = std::thread::spawn(move || {
            egress.push(&[]).unwrap();
            done.send(()).unwrap();
        });
        // Only a call that must not run is waited for in vain.
        let limit = if reached_during_the_call { HANG } else { PAUSE };
        assert_eq!(finished.recv_timeout(limit).is_ok(), reached_during_the_call, "{kill:?}");
        assert_eq!(sink.calls.lock().unwrap().iter().any(|c| c == "push []"), reached_during_the_call, "{kill:?}");
        release.send(()).unwrap();
        handler.join().unwrap();
        pusher.join().unwrap();
        assert!(sink.calls.lock().unwrap().iter().any(|c| c == "push []"), "{kill:?}: the call was held up, not lost");
    }
}

/// Waits for something another thread or process does.
fn wait_for(what: impl Fn() -> bool) {
    for _ in 0..6000 {
        if what() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("it did not happen");
}

// @spec NC-GYM-CARD-PROOF-072, NC-GYM-CARD-PROOF-074
#[test]
fn every_call_of_a_restore_and_of_a_commit_reaches_the_wrapped_object_before_the_kill_and_no_later_one_does() {
    let sequence = ["sync", "sync", "exists", "open", "set_len", "write_at", "write_at", "write_at", "sync_data", "rename", "sync_dir"];
    for planned in 0..=sequence.len() {
        let dir = run_dir(&format!("performed-{planned}"));
        let pipe = dir.join("pipe");
        assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
        // The last round is a kill in the restore, at the removal of a temporary file.
        let kill = if planned < sequence.len() { format!("Commit:1:{planned}:-") } else { "Restore:0:0:-".into() };
        let mut probe = Probe::with_records(&dir, ProbeOptions { kill: Some((parse_kill(&kill), pipe)), ..ProbeOptions::default() }, Box::new(NoRecords));
        let fake = Fake { calls: Calls::default(), fail: false };
        let mut source = probe.wrap_source(FileSource::open(&dir.join(files::INGRESS)).unwrap()).unwrap();
        let (mut egress, mut dlq, mut storage) = (probe.wrap_egress(fake.clone()), probe.wrap_dlq(fake.clone()), probe.wrap_storage(fake.clone()));
        std::thread::spawn(move || {
            let (tmp, image) = (Path::new("/x/sp.a.tmp"), Path::new("/x/sp.a"));
            storage.remove(tmp).unwrap();
            source.seek(0).unwrap();
            source.restore_sidecar(0).unwrap();
            source.pull(&mut [<WireRecord as bytemuck::Zeroable>::zeroed(); 25]).unwrap();
            egress.sync().unwrap();
            dlq.sync().unwrap();
            storage.exists(image).unwrap();
            let mut f = storage.open(tmp, OpenMode::CreateTruncate).unwrap();
            storage.set_len(&mut f, 1).unwrap();
            storage.write_at(&mut f, 4096, &[1]).unwrap();
            storage.write_at(&mut f, 8192, &[1]).unwrap();
            storage.write_at(&mut f, 0, &[1; 128]).unwrap();
            storage.sync_data(&mut f).unwrap();
            storage.rename(tmp, image).unwrap();
            storage.sync_dir(Path::new("/x")).unwrap();
            storage.exists(image).unwrap();
        });
        let want: Vec<&str> = std::iter::once("remove").chain(sequence).take(if planned < sequence.len() { planned + 2 } else { 1 }).collect();
        wait_for(|| fake.calls.lock().unwrap().len() >= want.len());
        std::thread::sleep(Duration::from_millis(20));
        let seen: Vec<String> = fake.calls.lock().unwrap().iter().map(|c| c.split(' ').next().unwrap().to_string()).collect();
        assert_eq!(seen, want, "{kill}");
    }
}

// @spec NC-GYM-CARD-PROOF-092
#[test]
fn a_tick_kill_strikes_when_the_handler_has_returned_from_the_tick_at_the_planned_position() {
    let dir = run_dir("frozen-tick");
    let pipe = dir.join("pipe");
    assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
    let options = ProbeOptions { kill: Some((parse_kill("Tick:1:15:-"), pipe)), ..ProbeOptions::default() };
    let mut probe = Probe::with_records(&dir, options, Box::new(NoRecords));
    let mut source = probe.wrap_source(FileSource::open(&dir.join(files::INGRESS)).unwrap()).unwrap();
    source.seek(0).unwrap();
    source.restore_sidecar(0).unwrap();
    source.pull(&mut [<WireRecord as bytemuck::Zeroable>::zeroed(); 20]).unwrap();
    let handler = Fake { calls: Calls::default(), fail: false };
    let mut tick = probe.wrap_tick(handler.clone());
    let (done, finished) = mpsc::channel::<u64>();
    std::thread::spawn(move || {
        for id in [8, 16] {
            tick.on_tick(id, 1, &StateTable::new(1));
            let _ = done.send(id);
        }
    });
    assert_eq!(finished.recv_timeout(HANG), Ok(8), "the TICK at position 7 passes");
    assert_eq!(finished.recv_timeout(PAUSE), Err(mpsc::RecvTimeoutError::Timeout), "the one at 15 does not");
    assert_eq!(handler.calls.lock().unwrap().len(), 2, "and its handler had run");
}

// ---------------------------------------------------------------- pulls and pauses

// @spec NC-GYM-CARD-PROOF-075
#[test]
fn a_pause_creates_the_file_paused_and_blocks_every_seam_until_the_file_continue_exists() {
    let dir = run_dir("pause");
    let mut probe = Probe::with_records(&dir, ProbeOptions { pause_at: Some(30), ..ProbeOptions::default() }, Box::new(NoRecords));
    let mut source = probe.wrap_source(FileSource::open(&dir.join(files::INGRESS)).unwrap()).unwrap();
    let mut egress = probe.wrap_egress(Fake { calls: Calls::default(), fail: false });
    source.seek(0).unwrap();
    source.restore_sidecar(0).unwrap();
    let mut buf = [<WireRecord as bytemuck::Zeroable>::zeroed(); 30];
    assert_eq!(source.pull(&mut buf).unwrap(), 30);
    assert!(!dir.join("paused").exists(), "not before position 30");
    let (done, finished) = mpsc::channel::<(&'static str, usize, u64)>();
    let other = done.clone();
    std::thread::spawn(move || {
        let n = source.pull(&mut buf).unwrap();
        let _ = done.send(("pull", n, buf[0].timestamp_ns));
    });
    for _ in 0..500 {
        if dir.join("paused").exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(dir.join("paused").exists());
    std::thread::spawn(move || {
        let _ = other.send(("push", egress.push(&[]).map_or(1, |()| 0), 0));
    });
    assert_eq!(finished.recv_timeout(PAUSE), Err(mpsc::RecvTimeoutError::Timeout), "both seams are blocked");
    std::fs::write(dir.join("continue"), "").unwrap();
    let mut ended = [finished.recv_timeout(HANG).unwrap(), finished.recv_timeout(HANG).unwrap()];
    ended.sort_unstable();
    assert_eq!(ended, [("pull", 30, 1_030), ("push", 0, 0)], "the pull returns the records from position 30 on");
}

// @spec NC-GYM-CARD-PROOF-436, NC-GYM-CARD-PROOF-437
#[test]
fn a_pull_is_cut_at_the_planned_position_and_never_to_no_records() {
    for (at, batch, want) in [(100, 64, vec![64, 36, 51]), (64, 64, vec![64, 64, 23]), (1, 4096, vec![1, 150]), (0, 100, vec![100, 51])] {
        let dir = run_dir(&format!("cut-pull-{at}"));
        std::fs::write(dir.join("continue"), "").unwrap();
        let mut probe = Probe::with_records(&dir, ProbeOptions { pause_at: Some(at), ..ProbeOptions::default() }, Box::new(NoRecords));
        let mut source = probe.wrap_source(FileSource::open(&dir.join(files::INGRESS)).unwrap()).unwrap();
        source.seek(0).unwrap();
        source.restore_sidecar(0).unwrap();
        let mut buf = vec![<WireRecord as bytemuck::Zeroable>::zeroed(); batch];
        let pulls: Vec<usize> = std::iter::from_fn(|| Some(source.pull(&mut buf).unwrap()).filter(|&n| n > 0)).collect();
        assert_eq!(pulls, want, "position {at}, batch {batch}");
        assert!(dir.join("paused").exists());
    }
}

// ---------------------------------------------------------------- evidence that cannot be written

// @spec NC-GYM-CARD-PROOF-542, NC-GYM-CARD-PROOF-029, NC-GYM-CARD-PROOF-033, NC-GYM-CARD-PROOF-437
#[test]
fn a_life_that_cannot_write_its_evidence_exits_74_inside_the_seam_call_and_never_returns_to_the_engine() {
    let cases: [(&str, Option<&str>, &str, Option<u64>); 5] = [
        ("evidence", Some("Source:2:30:-"), "", Some(1)),
        ("life", None, "life", None),
        ("epoch", None, "epoch 2", Some(2)),
        ("keep", None, "keep 3", Some(3)),
        ("evidence-commit", Some("Commit:2:3:-"), "", Some(1)),
    ];
    for (name, kill, refuse, survivor) in cases {
        for partition in [vec![3], vec![1, 1, 1]] {
            let dir = run_dir(&format!("unwritable-{name}-{}", partition.len()));
            let mut life = ToyLife { partition, keep: true, refuse: refuse.into(), ..ToyLife::new(&dir) };
            life.kill = kill.map(parse_kill);
            life.evidence = dir.join("no such directory/life-0.tsv");
            let f = live(&life);
            assert_eq!(f.status.code(), Some(74), "{name}: {:?}\n{}", f.status, f.stderr);
            assert!(f.stderr.contains("NC-E-IO"), "{name}: {}", f.stderr);
            assert!(!String::from_utf8_lossy(&f.stdout).contains("the engine returned"), "{name}: an error went through the seam");
            assert_eq!(toy::newest(&dir).map(|h| h.epoch_id), survivor, "{name}: nothing was committed afterwards");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-542, NC-GYM-CARD-PROOF-073
#[test]
fn evidence_that_can_be_written_but_not_synced_ends_the_life_with_74_and_not_with_the_signal() {
    // The null device takes every write and refuses to be synced.
    let null = std::fs::File::create("/dev/null").unwrap();
    std::io::Write::write_all(&mut &null, b"evidence").unwrap();
    assert!(null.sync_all().is_err() && null.sync_data().is_err(), "the premise of this test");
    for kill in ["Source:2:30:-", "Commit:1:5:100", "Egress:1:2:5", "Restore:0:after:-"] {
        let dir = run_dir("unsynced");
        let mut life = ToyLife::new(&dir).kill(parse_kill(kill));
        life.evidence = "/dev/null".into();
        let f = live(&life);
        assert_eq!(f.status.code(), Some(74), "{kill}: {:?}\n{}", f.status, f.stderr);
        assert!(f.stderr.contains("NC-E-IO"), "{kill}: {}", f.stderr);
    }
}

// ---------------------------------------------------------------- phases

// @spec NC-GYM-CARD-PROOF-078
#[test]
fn a_restore_is_every_call_up_to_and_including_restore_sidecar_and_the_life_line_follows_it() {
    let dir = run_dir("restore-end");
    let first = run(&ToyLife { stop_at: Some(14), ..ToyLife::new(&dir) });
    let second = run(&ToyLife::new(&dir));
    for (ran, line) in [(&first, LifeLine { life: 0, epoch_id: 0, ingress: 0 }), (&second, LifeLine { life: 1, epoch_id: 14, ingress: 100 })] {
        let end = ran.calls.iter().position(|c| c.call == "restore_sidecar").unwrap();
        assert!(ran.calls[..=end].iter().enumerate().all(|(i, c)| c.phase == Phase::Restore && c.ordinal == i as u64));
        assert!(ran.calls[end + 1..].iter().all(|c| c.phase != Phase::Restore));
        assert_eq!(toy::epochs(&dir).lives[line.life as usize], line);
    }
}

// @spec NC-GYM-CARD-PROOF-079, NC-GYM-CARD-PROOF-080
#[test]
fn each_egress_sync_opens_the_next_commit_and_the_sync_at_the_end_of_the_stream_opens_none() {
    for batch in [1, 7, 4096] {
        let dir = run_dir(&format!("syncs-{batch}"));
        let first = run(&ToyLife { stop_at: Some(2), batch, ..ToyLife::new(&dir) });
        let second = run(&ToyLife { batch, ..ToyLife::new(&dir) });
        for (ran, ids) in [(first, vec![1, 2]), (second, vec![3, 14, 15, 16])] {
            let opened: Vec<u64> = ran.calls.iter().filter(|c| c.phase == Phase::Commit && c.ordinal == 0).map(|c| c.epoch_id).collect();
            assert_eq!(opened, ids);
            assert!(ran.calls.iter().filter(|c| c.phase == Phase::Commit && c.ordinal == 0).all(|c| c.call == "sync" && c.file == "egress.bin"));
            assert_eq!(ran.observed.committed.len(), ids.len(), "one commit recorded for each");
            let last: Vec<&SeenCall> = ran.calls.iter().rev().filter(|c| c.call == "sync").take(2).collect();
            if ids.contains(&16) {
                assert!(last.iter().all(|c| c.phase != Phase::Commit), "END_OF_STREAM: {last:?}");
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-081
#[test]
fn a_commit_closes_at_sync_dir_after_a_rename_and_at_the_sync_data_after_the_header_in_place() {
    let dir = run_dir("closes");
    let ran = run(&ToyLife::new(&dir));
    ran.report.unwrap();
    let before = |line: &str| {
        let at = ran.log.iter().position(|l| l == line).unwrap_or_else(|| panic!("no {line} in {:?}", ran.log));
        ran.log[at - 2..at].to_vec()
    };
    for id in [1, 2] {
        assert_eq!(before(&format!("line epoch {id}")), ["rename", "sync_dir"], "{id}");
    }
    for id in [3, 14, 15, 16] {
        assert_eq!(before(&format!("line epoch {id}")), ["header", "sync_data"]);
    }
    let lines = toy::epochs(&dir);
    assert_eq!(lines.epochs.iter().map(|e| (e.mark, e.life, e.epoch_id, e.ingress)).collect::<Vec<_>>(),
        (1..=6).map(|g| (Mark::Closed, 0, toy::IDS[g as usize - 1], g * INTERVAL)).collect::<Vec<_>>());
    let newest = toy::newest(&dir).unwrap();
    assert_eq!(lines.epochs[5], toy::epoch_line(Mark::Closed, 0, &newest), "the line is that of the header on disk");
}

// @spec NC-GYM-CARD-PROOF-434
#[test]
fn the_calls_of_a_creation_a_replacement_and_a_cached_commit_are_those_of_the_commit_table() {
    let dir = run_dir("commit-table");
    let first = run(&ToyLife { stop_at: Some(3), ..ToyLife::new(&dir) });
    let second = run(&ToyLife::new(&dir));
    let creation = ["sync", "sync", "exists", "open", "set_len", "write_at", "write_at", "header", "sync_data", "rename", "sync_dir"];
    let cached = ["sync", "sync", "exists", "open", "write_at", "write_at", "start_writeback", "write_at", "sync_data", "header", CLOSING_SYNC];
    assert_eq!(names(&first.calls, Phase::Commit, 1), creation);
    assert_eq!(names(&first.calls, Phase::Commit, 2), creation);
    assert_eq!(names(&first.calls, Phase::Commit, 3), cached);
    assert_eq!(names(&second.calls, Phase::Commit, 14), creation, "a replacement makes the calls of a creation");
    assert_eq!(names(&second.calls, Phase::Commit, 15), cached);
    let files: Vec<&str> = first.calls.iter().filter(|c| c.phase == Phase::Commit && c.epoch_id == 1).map(|c| c.file.as_str()).collect();
    assert_eq!(files[..3], ["egress.bin", "dlq.bin", "sp.a"]);
    // The replacement names the image twice, to ask whether it exists and to rename onto it, and writes beside it.
    let written: Vec<&str> = second.calls.iter().filter(|c| c.phase == Phase::Commit && c.epoch_id == 14 && ["open", "set_len", "write_at", "header", "sync_data"].contains(&c.call)).map(|c| c.file.as_str()).collect();
    assert_eq!(written, ["sp.b.tmp"; 6]);
    // What the probe saw is what reached the file system.
    let below: Vec<&str> = first.log.iter().filter(|l| !l.starts_with("line")).map(String::as_str).collect();
    let seen: Vec<&str> = first.calls.iter().filter(|c| c.file.starts_with("sp.") || c.call == "sync_dir").map(|c| if c.call == CLOSING_SYNC { "sync_data" } else { c.call }).collect();
    assert_eq!(seen, below);
}

// @spec NC-GYM-CARD-PROOF-435
#[test]
fn the_calls_of_a_restore_from_two_images_from_one_and_from_none_are_those_of_the_restore_table() {
    let dir = run_dir("restore-table");
    let none = run(&ToyLife { stop_at: Some(1), ..ToyLife::new(&dir) });
    let one = run(&ToyLife { stop_at: Some(2), ..ToyLife::new(&dir) });
    let two = run(&ToyLife::new(&dir));
    let calls = |ran: &toy::Ran| ran.calls.iter().filter(|c| c.phase == Phase::Restore).map(|c| format!("{} {}", c.call, c.file)).collect::<Vec<_>>();
    let sinks = ["len_records egress.bin", "len_records dlq.bin", "truncate egress.bin", "truncate dlq.bin", "restore_sidecar ingress.bin"];
    let removes = ["remove sp.a.tmp", "remove sp.b.tmp"];
    let image = |f: &str| [format!("open {f}"), format!("len {f}"), format!("read_at {f}")];
    let cursor = ["len_records ingress.bin", "seek ingress.bin", "pull ingress.bin", "seek ingress.bin"];
    let list = |parts: &[&[&str]]| parts.concat().iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let (a, b) = (image("sp.a"), image("sp.b"));
    let (a, b): (Vec<&str>, Vec<&str>) = (a.iter().map(|s| s.as_str()).collect(), b.iter().map(|s| s.as_str()).collect());
    assert_eq!(calls(&none), list(&[&removes, &["open sp.a", "open sp.b", "seek ingress.bin"], &sinks]));
    assert_eq!(calls(&one), list(&[&removes, &a, &["open sp.b"], &cursor, &sinks]));
    assert_eq!(calls(&two), list(&[&removes, &a, &b, &cursor, &sinks]));
    assert_eq!([calls(&none).len(), calls(&one).len(), calls(&two).len()], [10, 15, 17]);
}

// ---------------------------------------------------------------- what the next life makes up for

// @spec NC-GYM-CARD-PROOF-025, NC-GYM-CARD-PROOF-026, NC-GYM-CARD-PROOF-032, NC-GYM-CARD-PROOF-553
#[test]
fn an_epoch_installed_by_a_life_that_died_up_to_the_close_gets_its_line_and_its_copy_at_the_next_restore() {
    // The rename, the closing `sync_dir`, the header write in place and the closing `sync_data`.
    for (kill, id) in [("Commit:1:9:-", 1u64), ("Commit:1:10:-", 1), ("Commit:3:9:-", 3), ("Commit:3:10:-", 3)] {
        let dir = run_dir("restored-line");
        killed(&ToyLife { keep: true, ..ToyLife::new(&dir) }.kill(parse_kill(kill)));
        let before = toy::epochs(&dir).epochs;
        assert_eq!(before.len() as u64, id - 1, "{kill}: no line for epoch {id}");
        assert!(!dir.join(format!("kept-{id}")).exists(), "{kill}: and no copy");
        let image = bytes(&dir, files::IMAGE_A);
        run(&ToyLife { keep: true, ..ToyLife::new(&dir) }).report.unwrap();
        let lines = toy::epochs(&dir);
        assert_eq!(lines.lives, [LifeLine { life: 0, epoch_id: 0, ingress: 0 }, LifeLine { life: 1, epoch_id: id, ingress: barrier(id) + 1 }]);
        assert_eq!(lines.epochs.iter().map(|e| e.epoch_id).collect::<Vec<_>>(), toy::IDS, "{kill}: one line for each epoch");
        for e in &lines.epochs {
            let want = if e.epoch_id == id { (Mark::Restored, 1) } else { (Mark::Closed, u64::from(e.epoch_id > id)) };
            assert_eq!((e.mark, e.life), want, "{kill}: epoch {}", e.epoch_id);
        }
        assert!(bytes(&dir, &format!("kept-{id}")) == image, "{kill}: the restored image was copied");
    }
}

// @spec NC-GYM-CARD-PROOF-423
#[test]
fn an_image_is_copied_under_another_name_first_and_a_failed_copy_leaves_no_file_of_the_final_name() {
    let dir = toy::scratch("copy");
    std::fs::write(dir.join("sp.a"), [7u8; 9000]).unwrap();
    copy_image(&dir.join("sp.a"), &dir.join("epoch-1.img")).unwrap();
    assert!(bytes(&dir, "epoch-1.img") == [7u8; 9000]);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2, "the temporary name is gone");
    assert!(copy_image(&dir.join("sp.b"), &dir.join("epoch-2.img")).is_err());
    assert!(!dir.join("epoch-2.img").exists());
}

// @spec NC-GYM-CARD-PROOF-190, NC-GYM-CARD-PROOF-191, NC-GYM-CARD-PROOF-192, NC-GYM-CARD-PROOF-702
#[test]
fn invariants_are_checked_on_the_image_on_disk_at_each_close_and_at_a_restore_without_a_line_and_a_violation_ends_nothing() {
    let dir = run_dir("checked");
    killed(&ToyLife { check: true, ..ToyLife::new(&dir) }.kill(parse_kill("Commit:1:9:-")));
    let ran = run(&ToyLife { check: true, stop_at: Some(14), refuse: "violate 2".into(), ..ToyLife::new(&dir) });
    ran.report.unwrap();
    assert_eq!(ran.observed.checked, [1, 2, 3, 14], "epoch 1 was installed by the life before and had no line");
    let skipped = |epoch: u64| ran.observed.checks[&epoch].iter().map(String::as_str).collect::<Vec<_>>();
    assert_eq!([1, 2, 3, 14].map(skipped), [vec![], vec!["V14", "V18"], vec![], vec!["V18"]]);
    assert_eq!(evaluated_less(&ran.observed.checks), [("V14".to_owned(), 3), ("V18".to_owned(), 2)]);
    assert_eq!(ran.observed.violations.iter().map(|v| (v.epoch_id, v.slot)).collect::<Vec<_>>(), [(2, 3)]);
    let again = run(&ToyLife { check: true, ..ToyLife::new(&dir) });
    assert_eq!(again.observed.checked, [15, 16], "epoch 14 had its line");
    let without = run_dir("not-checked");
    assert!(run(&ToyLife::new(&without)).observed.checked.is_empty());
}

/// What a life is told of an image comes from the file: one byte flipped there after the commit is found, whatever the life
/// holds in memory.
// @spec NC-GYM-CARD-PROOF-190
#[test]
fn a_life_of_version_5_judges_the_bytes_of_the_image_on_the_disk() {
    let dir = toy::scratch("flipped").join("run");
    let mut world = crate::world::WorldParams { accounts: 2, end_date: 21_187, ..crate::world::WorldParams::slice() };
    world.set_rules_version(5).unwrap();
    let manifest = crate::world::generate(&world, &dir).unwrap();
    crate::proof::run_cmd::run_directory(&dir, &crate::run::Options::default(), ProbeOptions::default()).unwrap();
    let mut records = RunRecords {
        constants: run_constants(&manifest).unwrap(),
        well_formed: true,
        manifest,
        writer: None,
        known: BTreeSet::new(),
        notes: None,
        previous: None,
        resumed: 0,
        unrecorded: None,
        dir: dir.clone(),
    };
    let path = ["sp.a", "sp.b"].map(|f| dir.join(f)).into_iter().max_by_key(|p| Image::read(p).unwrap().unwrap().unwrap().header.epoch_id).unwrap();
    let header = Image::read(&path).unwrap().unwrap().unwrap().header;
    let report = records.check(&path, &header).unwrap();
    assert!(report.violations.is_empty() && report.evaluated.len() > 30, "{report:?}");
    let mut bytes = std::fs::read(&path).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    std::fs::write(&path, bytes).unwrap();
    let e = records.check(&path, &header).unwrap_err();
    assert!(e.exit == 74 && e.message.contains(&path.display().to_string()), "{e:?}");
}

/// The file system, which puts an image with one wrong mark in the place of that of one epoch as soon as its commit has
/// written it. Everything that is in memory stays as it was.
struct Exchanging {
    dir: PathBuf,
    epoch_id: u64,
    done: bool,
}

impl Exchanging {
    fn exchange(&mut self) {
        for path in [files::IMAGE_A, files::IMAGE_B].map(|f| self.dir.join(f)) {
            if let (false, Ok(Some(Ok(mut image)))) = (self.done, Image::read(&path)) {
                if image.header.epoch_id == self.epoch_id {
                    image.slots[7 * 64 + 50] = 4;
                    let table = StateTable::new(image.header.slot_count);
                    table.load(&image.slots);
                    let h = image.header;
                    let commit = nanocrick::savepoint::CommitHeader {
                        epoch_id: h.epoch_id,
                        ingress_record_offset: h.ingress_record_offset,
                        egress_record_offset: h.egress_record_offset,
                        dlq_record_offset: h.dlq_record_offset,
                        barrier_timestamp_ns: h.barrier_timestamp_ns,
                        slab_write_offset: h.slab_write_offset,
                    };
                    std::fs::write(&path, nanocrick::savepoint::image(&table, crate::wire::PROFILE_ID, &commit)).unwrap();
                    self.done = true;
                }
            }
        }
    }
}

impl Storage for Exchanging {
    type File = <FsStorage as Storage>::File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File> {
        FsStorage.open(path, mode)
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        FsStorage.exists(path)
    }
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64> {
        FsStorage.len(f)
    }
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()> {
        FsStorage.set_len(f, len)
    }
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        FsStorage.write_at(f, offset, buf)
    }
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        FsStorage.read_at(f, offset, buf)
    }
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        FsStorage.sync_data(f).map(|()| self.exchange())
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        FsStorage.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        FsStorage.sync_dir(dir).map(|()| self.exchange())
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        FsStorage.remove(path)
    }
}

/// The probe with that file system under it.
struct Over(Probe, Option<Exchanging>);

impl Wrappers for Over {
    type Source = ProbeSource;
    type Egress = ProbeSink;
    type Dlq = ProbeSink;
    type Storage = ProbeStorage<Exchanging>;
    type Tick = ProbeTick;
    fn source(&mut self, inner: FileSource) -> Result<ProbeSource, NcError> {
        self.0.source(inner)
    }
    fn egress(&mut self, inner: FileSink) -> Result<ProbeSink, NcError> {
        self.0.egress(inner)
    }
    fn dlq(&mut self, inner: FileSink) -> Result<ProbeSink, NcError> {
        self.0.dlq(inner)
    }
    fn storage(&mut self, _: FsStorage) -> Result<Self::Storage, NcError> {
        Ok(self.0.wrap_storage(self.1.take().expect("one storage")))
    }
    fn tick(&mut self, inner: Settlement) -> Result<ProbeTick, NcError> {
        self.0.tick(inner)
    }
}

/// The table in memory is right at every barrier of L1, and the file of epoch 20 is not: what is judged is the file.
// @spec NC-GYM-CARD-PROOF-190
#[test]
fn the_invariants_judge_the_image_a_commit_left_on_disk_and_not_the_table_in_memory() {
    let dir = run_dir("exchanged");
    std::fs::remove_dir_all(&dir).unwrap();
    let manifest = crate::proof::compare::payments::expiry::expiry_stream("L1").unwrap().write(&dir, "l1").unwrap();
    let options = ProbeOptions { check_invariants: true, ..ProbeOptions::default() };
    let storage = Exchanging { dir: dir.clone(), epoch_id: 20, done: false };
    let mut over = Over(Probe::new(&dir, &manifest, options).unwrap(), Some(storage));
    let stop = crate::run::Options { stop_at_epoch: Some(20), ..crate::run::Options::default() };
    crate::run::start(&dir, &stop, &crate::run::Expected::default(), &mut over).unwrap();
    let observed = over.0.observed();
    assert_eq!(observed.checked, (1..=20).collect::<Vec<_>>());
    let found: Vec<String> = observed.violations.iter().map(ToString::to_string).collect();
    assert_eq!(found, ["V27: epoch 20, slot 7, field flags: expected AFTER_END clear, found 4"]);
}

// ---------------------------------------------------------------- instants

/// A clock that counts how often it was read.
fn ticking() -> (Arc<Mutex<u64>>, Box<dyn FnMut() -> u64 + Send>) {
    let now = Arc::new(Mutex::new(0));
    let read = now.clone();
    let clock = move || {
        let mut now = read.lock().unwrap();
        *now += 10;
        *now
    };
    (now, Box::new(clock))
}

/// One interval of the stream through a probe over fakes: the restore, two pulls, a tick, a push and a commit.
fn one_interval(name: &str, timed: bool) -> (Observed, u64) {
    let dir = run_dir(name);
    let mut probe = Probe::with_records(&dir, ProbeOptions { timed, ..ProbeOptions::default() }, Box::new(NoRecords));
    let (now, clock) = ticking();
    probe.set_clock(clock);
    let fake = Fake { calls: Calls::default(), fail: false };
    let mut source = probe.wrap_source(FileSource::open(&dir.join(files::INGRESS)).unwrap()).unwrap();
    let (mut egress, mut dlq, mut storage) = (probe.wrap_egress(fake.clone()), probe.wrap_dlq(fake.clone()), probe.wrap_storage(fake.clone()));
    let mut buf = [<WireRecord as bytemuck::Zeroable>::zeroed(); 20];
    source.seek(0).unwrap();
    egress.truncate(4).unwrap();
    source.restore_sidecar(0).unwrap();
    source.pull(&mut buf).unwrap();
    probe.wrap_tick(fake.clone()).on_tick(8, 1_007, &StateTable::new(1));
    source.pull(&mut buf[..5]).unwrap();
    egress.push(&buf[..3]).unwrap();
    dlq.push(&buf[..1]).unwrap();
    egress.sync().unwrap();
    dlq.sync().unwrap();
    let image = Path::new("/x/sp.a");
    let mut f = storage.open(image, OpenMode::ReadWrite).unwrap();
    storage.sync_data(&mut f).unwrap();
    storage.write_at(&mut f, 0, bytemuck::bytes_of(&<SavepointHeader as bytemuck::Zeroable>::zeroed())).unwrap();
    storage.sync_data(&mut f).unwrap();
    // As at END_OF_STREAM, with no CHECKPOINT left: this opens no commit.
    egress.sync().unwrap();
    dlq.sync().unwrap();
    let reads = *now.lock().unwrap() / 10;
    (probe.observed(), reads)
}

#[test]
fn a_timed_probe_notes_each_pull_push_commit_and_settlement_but_no_commit_at_the_end_and_an_untimed_one_reads_no_clock() {
    let (observed, reads) = one_interval("timed", true);
    assert_eq!(
        observed.timings,
        [
            Timing::Pulled { at: 0, records: 20, ns: 10 },
            Timing::Settled { timestamp_ns: 1_007, took_ns: 10 },
            Timing::Pulled { at: 20, records: 5, ns: 40 },
            Timing::Pushed { records: 7, ns: 50 },
            Timing::CommitOpened { ns: 60 },
            Timing::CommitClosed { ns: 70 },
        ]
    );
    assert_eq!(reads, 7);
    let (observed, reads) = one_interval("untimed", false);
    assert_eq!((observed.timings, reads), (vec![], 0));
    assert_eq!(observed.committed.len(), 1, "the same calls");
}

#[test]
fn the_raw_monotonic_clock_advances_and_does_not_go_back() {
    let mut last = monotonic_raw_ns();
    assert!(last > 0);
    let mut follow = |readings: u32| {
        for _ in 0..readings {
            let now = monotonic_raw_ns();
            assert!(now >= last, "{now} after {last}");
            last = now;
        }
        last
    };
    let before = follow(10_000);
    std::thread::sleep(Duration::from_millis(2));
    let slept = follow(1) - before;
    follow(10_000);
    // The sleep ends by the monotonic clock, which Linux runs up to a tenth faster than the raw one while it corrects
    // the time (adjtimex(2), `tick`), so 2 ms of sleep may be 1.8 ms here. Half the sleep still tells a clock in
    // nanoseconds from one in microseconds or one that stands still.
    assert!((1_000_000..HANG.as_nanos() as u64).contains(&slept), "{slept} ns");
}
