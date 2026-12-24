//! The simulation suite (sim-design §3–§9): `SimStorage`, `SimSource`, `SimSink`, the fault plan,
//! the oracle, the property suite, the torn-header and bit-flip sweeps and the slow-sink cases,
//! over the native reference chain (`nc_cli::fraud`).
use nc_abi::{bytemuck, layout, profile, status, WireRecord};
use nc_core::pipeline::{FileSink, FileSource, Operator, Pipeline, Sink, Source};
use nc_core::savepoint::{OpenMode, Storage};
use nc_datagen::SplitMix64;
use nc_dst::case::{self, case_strategy, run_case, run_strategy, CaseResult, FaultDraw, FlipRow, Region};
use nc_dst::marking::{self, marking_strategy, Handler, MarkingCase, Slots, Step, StepKind};
use nc_dst::scenario::{self, baseline, log_shape, order_violations, outputs, run_once, run_violations, Chain, Outcome, Partition, RunCfg, Scenario, BASELINE, HANG_LIMIT};
use nc_dst::seeds::{case_runner, case_seeds, SimEnv};
use nc_dst::stream::{self, StreamSpec};
use nc_dst::suite::{self, run_suite};
use nc_dst::world::{CommitTracker, Fault, FaultPlan, Method, Mode, OpEntry, Point, SimCrash, SimWorld, SinkKind, SlowSink, StallEnd, Trigger};
use nc_dst::{oracle, SimSink, SimSource, SimStorage};
use proptest::strategy::{Strategy, ValueTree};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

fn fraud() -> Chain {
    Arc::new(|| vec![nc_cli::fraud::spend(), nc_cli::fraud::velocity(), nc_cli::fraud::geo()])
}

fn env() -> SimEnv {
    SimEnv::from_env().unwrap_or_else(|e| panic!("{e}"))
}

fn is_crash(e: &std::io::Error) -> bool {
    e.get_ref().is_some_and(|i| i.downcast_ref::<SimCrash>().is_some())
}

fn p(s: &str) -> PathBuf {
    PathBuf::from(s)
}

// ------------------------------------------------------------------------------- seeds and cases

// @spec NC-DST-SIM-RUN-001
#[test]
fn the_seed_is_decimal_or_hex_and_defaults_to_42() {
    assert_eq!(SimEnv::from_values(None, None).unwrap().seed, 42);
    assert_eq!(SimEnv::from_values(Some("17"), None).unwrap().seed, 17);
    assert_eq!(SimEnv::from_values(Some("0x2A"), None).unwrap().seed, 42);
    assert_eq!(SimEnv::from_values(Some("0xFFFFFFFFFFFFFFFF"), None).unwrap().seed, u64::MAX);
    assert_eq!(SimEnv::from_values(Some("18446744073709551615"), None).unwrap().seed, u64::MAX);
}

// @spec NC-DST-SIM-RUN-002
#[test]
fn the_case_count_is_a_positive_decimal_and_defaults_to_64() {
    assert_eq!(SimEnv::from_values(None, None).unwrap().cases, 64);
    assert_eq!(SimEnv::from_values(None, Some("1000")).unwrap().cases, 1000);
}

// @spec NC-DST-SIM-RUN-003
#[test]
fn a_value_that_does_not_parse_names_its_variable() {
    for bad in ["x", "-1", "0xZZ", "1.5", "", "18446744073709551616"] {
        let e = SimEnv::from_values(Some(bad), None).unwrap_err();
        assert!(e.starts_with("NC_SIM_SEED"), "{bad}: {e}");
    }
    for bad in ["0", "-3", "abc", "1.5", "0x10", ""] {
        let e = SimEnv::from_values(None, Some(bad)).unwrap_err();
        assert!(e.starts_with("NC_SIM_CASES"), "{bad}: {e}");
    }
}

// @spec NC-DST-SIM-RUN-003
#[test]
fn the_property_suite_fails_before_its_first_case_on_a_bad_variable() {
    if std::env::var_os("NC_DST_CHILD").is_some() {
        return;
    }
    for (k, v) in [("NC_SIM_CASES", "0"), ("NC_SIM_SEED", "seven")] {
        let o = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "property_suite_matches_the_baseline_and_the_oracle", "--nocapture", "--test-threads=1"])
            .env(k, v)
            .env("NC_DST_CHILD", "1")
            .output()
            .unwrap();
        let t = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert!(!o.status.success(), "{k}={v}: {t}");
        assert!(t.contains(k), "{k}={v}: {t}");
        assert!(!t.contains("nc-dst: running"), "{k}={v} ran a case: {t}");
    }
}

// @spec NC-DST-SIM-RUN-004
#[test]
fn case_0_runs_on_the_base_seed_and_case_i_on_the_i_th_splitmix64_output() {
    let mut g = SplitMix64::new(42);
    assert_eq!(case_seeds(42, 4), vec![42, g.next(), g.next(), g.next()]);
    // NC_SIM_SEED=<seed of case i> NC_SIM_CASES=1 runs the case of seed i as its case 0.
    let s = case_seeds(42, 4)[3];
    assert_eq!(case_seeds(s, 1), vec![s]);
}

fn draw(seed: u64) -> case::Case {
    case_strategy().new_tree(&mut case_runner(seed)).unwrap().current()
}

// @spec NC-DST-SIM-RUN-005
#[test]
fn a_case_is_a_function_of_its_seed() {
    for seed in case_seeds(7, 20) {
        assert_eq!(draw(seed), draw(seed));
    }
    assert_ne!(draw(1), draw(2));
}

// @spec NC-DST-SIM-RUN-006, NC-DST-SIM-RUN-012
#[test]
fn every_case_runs_and_each_failure_is_shrunk_and_reported_with_its_reproduction_line() {
    let calls = std::sync::Mutex::new(Vec::new());
    let env = SimEnv { seed: 5, cases: 12 };
    let fail_if = |c: &case::Case| c.stream.positions > 100 && c.stream.slot_count > 64;
    let report = run_suite(env, &|c| {
        calls.lock().unwrap().push(c.stream.seed);
        let mut r = CaseResult::default();
        if fail_if(c) {
            r.failures.push(format!("positions {}", c.stream.positions));
        }
        r
    });
    let seeds = case_seeds(5, 12);
    let failing: Vec<usize> = (0..12).filter(|&i| fail_if(&draw(seeds[i]))).collect();
    assert!(!failing.is_empty() && failing.len() < 12, "{failing:?}");
    // Every case ran once before any shrinking (the first 12 calls are the 12 cases in order).
    let first: Vec<u64> = calls.lock().unwrap()[..12].to_vec();
    assert_eq!(first, seeds.iter().map(|&s| draw(s).stream.seed).collect::<Vec<_>>());
    assert_eq!(report.ran, 12);
    assert_eq!(report.failed.iter().map(|f| f.index as usize).collect::<Vec<_>>(), failing);
    let lines = report.failure_lines("property_suite");
    for f in &report.failed {
        assert!(f.case.stream.positions <= draw(f.seed).stream.positions);
        assert!(fail_if(&f.case), "the shrunk case still fails");
        assert!(lines.contains(&format!("nc-dst: case {} failed: seed {} ({:#x})", f.index, f.seed, f.seed)), "{lines:?}");
        let repro = format!("reproduce: NC_SIM_SEED={} NC_SIM_CASES=1 cargo test -p nanocrick-dst --test sim property_suite", f.seed);
        assert!(lines.iter().any(|l| l.trim_start().starts_with(&repro)), "{lines:?}");
    }
}

// @spec NC-DST-SIM-RUN-007
#[test]
fn proptest_failure_persistence_is_off() {
    assert!(case_runner(1).config().failure_persistence.is_none());
    let _ = run_suite(SimEnv { seed: 9, cases: 3 }, &|_| CaseResult { failures: vec!["x".into()], ..Default::default() });
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in [root.to_path_buf(), root.join("tests")] {
        assert!(!dir.join("proptest-regressions").exists(), "{}", dir.display());
    }
}

/// An operator that never returns.
struct Stuck;
impl Operator for Stuck {
    fn info(&self) -> nc_core::pipeline::OpInfo {
        nc_cli::fraud::spend().info()
    }
    fn apply(&mut self, _: &nc_abi::OpCtx, _: &mut WireRecord, _: nc_core::pipeline::SlotRef<'_>) -> u8 {
        loop {
            std::thread::sleep(Duration::from_secs(3600));
        }
    }
}

// @spec NC-DST-SIM-RUN-008
#[test]
fn a_run_that_does_not_return_within_the_limit_is_a_hang() {
    let stuck: Chain = Arc::new(|| vec![Box::new(Stuck) as Box<dyn Operator>, nc_cli::fraud::velocity(), nc_cli::fraud::geo()]);
    let scen = Scenario::new(stream::sweep_fixture(), 3000, stuck);
    let t = std::time::Instant::now();
    let r = run_once(&SimWorld::new(), &scen, BASELINE, None, Some(Duration::from_millis(300)));
    assert!(matches!(r.outcome, Outcome::Hang), "{:?}", r.outcome);
    assert!(t.elapsed() < Duration::from_secs(5));
    assert_eq!(HANG_LIMIT, Duration::from_secs(120));
}

// @spec NC-DST-SIM-RUN-009
#[test]
fn the_results_line_names_cases_seed_faults_detections_mismatches_platform_and_wall_time() {
    let mut r = run_suite(SimEnv { seed: 0x2A, cases: 2 }, &|_| CaseResult::default());
    r.counters = nc_dst::world::Counters { crashes: 3, torn: 2, flips: 4, stalls: 1, detected: 4 };
    r.wall = Duration::from_millis(12_340);
    assert_eq!(r.results_line("WSL2"), "2 cases, seed 42, faults 3 crash / 2 torn / 4 flip / 1 stall, detected 4/4, mismatches 0, WSL2, 12.3 s");
    let v = std::fs::read_to_string("/proc/version").unwrap_or_default().to_lowercase();
    assert_eq!(suite::platform(), if v.contains("microsoft") { "WSL2" } else { "native Linux" });
}

// ------------------------------------------------------------------------------------- storage

fn open(s: &mut SimStorage, path: &str, m: OpenMode) -> std::io::Result<nc_dst::SimFile> {
    s.open(Path::new(path), m)
}

// @spec NC-DST-SIM-STOR-001, NC-DST-SIM-STOR-016
#[test]
fn sim_storage_holds_files_in_memory_and_create_truncate_creates_or_empties() {
    let w = SimWorld::new();
    let mut s = SimStorage::new(&w);
    let root = "/nc-dst-no-such-root";
    let mut f = open(&mut s, &format!("{root}/x"), OpenMode::CreateTruncate).unwrap();
    s.write_at(&mut f, 0, b"hello").unwrap();
    assert_eq!(w.file(&p(&format!("{root}/x"))).unwrap(), b"hello");
    assert!(!Path::new(root).exists(), "SimStorage touched the file system");
    let mut g = open(&mut s, &format!("{root}/x"), OpenMode::CreateTruncate).unwrap();
    assert_eq!(s.len(&mut g).unwrap(), 0);
    assert!(s.exists(Path::new(&format!("{root}/x"))).unwrap());
    // The library source makes no std::fs call outside the results file of the suite.
    for f in ["world.rs", "storage.rs", "io.rs", "scenario.rs", "case.rs", "stream.rs", "oracle.rs", "seeds.rs"] {
        let src = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(f)).unwrap();
        let code: String = src.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
        assert!(!code.contains("std::fs") && !code.contains("File::"), "src/{f} uses the file system");
    }
}

// @spec NC-DST-SIM-STOR-002
#[test]
fn missing_files_are_not_found() {
    let w = SimWorld::new();
    let mut s = SimStorage::new(&w);
    for m in [OpenMode::Read, OpenMode::ReadWrite] {
        assert_eq!(open(&mut s, "/a", m).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    }
    assert_eq!(s.remove(Path::new("/a")).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    assert_eq!(s.rename(Path::new("/a"), Path::new("/b")).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    assert!(!s.exists(Path::new("/a")).unwrap());
}

// @spec NC-DST-SIM-STOR-003
#[test]
fn bytes_added_by_a_write_past_the_end_or_a_growing_set_len_are_zero() {
    let w = SimWorld::new();
    let mut s = SimStorage::new(&w);
    let mut f = open(&mut s, "/f", OpenMode::CreateTruncate).unwrap();
    s.write_at(&mut f, 4, &[7, 7]).unwrap();
    assert_eq!(w.file(&p("/f")).unwrap(), [0, 0, 0, 0, 7, 7]);
    s.set_len(&mut f, 9).unwrap();
    assert_eq!(w.file(&p("/f")).unwrap(), [0, 0, 0, 0, 7, 7, 0, 0, 0]);
    s.set_len(&mut f, 5).unwrap();
    assert_eq!(w.file(&p("/f")).unwrap(), [0, 0, 0, 0, 7]);
}

// @spec NC-DST-SIM-STOR-004
#[test]
fn rename_replaces_the_target_and_removes_the_source_in_one_operation() {
    let w = SimWorld::new();
    let mut s = SimStorage::new(&w);
    for (path, b) in [("/d/x.tmp", b"new"), ("/d/x", b"old")] {
        let mut f = open(&mut s, path, OpenMode::CreateTruncate).unwrap();
        s.write_at(&mut f, 0, b).unwrap();
    }
    w.begin_run(vec![], 1);
    s.rename(Path::new("/d/x.tmp"), Path::new("/d/x")).unwrap();
    assert_eq!(w.file(&p("/d/x")).unwrap(), b"new");
    assert!(w.file(&p("/d/x.tmp")).is_none());
    assert_eq!(w.take_run().log.len(), 1);
}

// @spec NC-DST-SIM-STOR-005, NC-DST-SIM-FAULT-001
#[test]
fn a_crash_applies_its_operation_and_keeps_every_applied_one() {
    let w = SimWorld::new();
    w.lock().plan = FaultPlan::new([(Trigger::Op(2), Fault::Crash)]);
    let mut s = SimStorage::new(&w);
    let mut f = open(&mut s, "/f", OpenMode::CreateTruncate).unwrap();
    s.write_at(&mut f, 0, b"one").unwrap();
    let e = s.write_at(&mut f, 3, b"two").unwrap_err();
    assert!(is_crash(&e) && e.kind() == std::io::ErrorKind::Other, "{e:?}");
    assert!(w.crashed());
    assert_eq!(w.file(&p("/f")).unwrap(), b"onetwo");
    w.clear_crash();
    assert_eq!(w.file(&p("/f")).unwrap(), b"onetwo");
    assert_eq!(w.lock().counters.crashes, 1);
}

// @spec NC-DST-SIM-STOR-006, NC-DST-SIM-STOR-017, NC-DST-SIM-STOR-010
#[test]
fn each_call_gets_the_next_index_of_its_run_and_a_crashed_world_refuses_without_logging() {
    let w = SimWorld::new();
    let mut s = SimStorage::new(&w);
    w.begin_run(vec![], 1);
    let mut f = open(&mut s, "/f", OpenMode::CreateTruncate).unwrap();
    s.write_at(&mut f, 8, &[1; 4]).unwrap();
    s.sync_data(&mut f).unwrap();
    let log = w.take_run().log;
    let want = [(0, Method::Open(Mode::CreateTruncate), 0, 0), (1, Method::WriteAt, 8, 4), (2, Method::SyncData, 0, 0)];
    assert_eq!(log.iter().map(|o| (o.index, o.method.clone(), o.offset, o.length)).collect::<Vec<_>>(), want);
    assert!(log.iter().all(|o| o.path == p("/f")));
    // A new run restarts at 0.
    w.begin_run(vec![], 1);
    s.len(&mut f).unwrap();
    assert_eq!(w.lock().run.log[0].index, 0);
    // Crashed: refused, no index, no entry, no effect; sinks refuse too.
    w.lock().crashed = true;
    let before = w.file(&p("/f"));
    assert!(is_crash(&s.write_at(&mut f, 0, &[9; 4]).unwrap_err()));
    assert!(is_crash(&s.remove(Path::new("/f")).unwrap_err()));
    assert_eq!(w.file(&p("/f")), before);
    let (n, next) = {
        let g = w.lock();
        (g.run.log.len(), g.next_op)
    };
    assert_eq!((n, next), (1, 1));
    let mut sink = SimSink::new(&w, SinkKind::Egress);
    assert!(sink.push(&[bytemuck::Zeroable::zeroed()]).is_err());
    assert!(sink.sync().is_err() && sink.truncate(0).is_err() && sink.len_records().is_err());
    assert!(w.lock().egress.is_empty());
}

// @spec NC-DST-SIM-STOR-014, NC-DST-SIM-STOR-015
#[test]
fn syncs_change_no_byte_and_a_read_past_the_end_is_unexpected_eof() {
    let w = SimWorld::new();
    let mut s = SimStorage::new(&w);
    let mut f = open(&mut s, "/d/f", OpenMode::CreateTruncate).unwrap();
    s.write_at(&mut f, 0, &[5; 10]).unwrap();
    s.sync_data(&mut f).unwrap();
    s.start_writeback(&mut f).unwrap();
    s.sync_dir(Path::new("/d")).unwrap();
    assert_eq!(w.file(&p("/d/f")).unwrap(), [5; 10]);
    let mut buf = [0u8; 4];
    s.read_at(&mut f, 6, &mut buf).unwrap();
    assert_eq!(s.read_at(&mut f, 7, &mut buf).unwrap_err().kind(), std::io::ErrorKind::UnexpectedEof);
}

// @spec NC-DST-SIM-FAULT-002
#[test]
fn a_torn_write_applies_only_its_first_bytes_and_crashes() {
    let w = SimWorld::new();
    w.lock().plan = FaultPlan::new([(Trigger::Op(1), Fault::TornWrite { at_byte: 3 })]);
    let mut s = SimStorage::new(&w);
    let mut f = open(&mut s, "/f", OpenMode::CreateTruncate).unwrap();
    assert!(is_crash(&s.write_at(&mut f, 2, b"abcdef").unwrap_err()));
    assert!(w.crashed());
    assert_eq!(w.file(&p("/f")).unwrap(), b"\0\0abc");
    assert_eq!(w.lock().counters.torn, 1);
}

// @spec NC-DST-SIM-FAULT-003, NC-DST-SIM-FAULT-023
#[test]
fn op_triggers_match_the_index_of_the_current_run_and_fire_once() {
    let w = SimWorld::new();
    w.lock().plan = FaultPlan::new([(Trigger::Op(1), Fault::Crash)]);
    let mut s = SimStorage::new(&w);
    for run in 0..3 {
        w.begin_run(vec![], 1);
        let mut f = open(&mut s, "/f", OpenMode::CreateTruncate).unwrap();
        let r = s.write_at(&mut f, 0, b"x");
        assert_eq!(r.is_err(), run == 0, "run {run}");
        w.clear_crash();
    }
    assert_eq!(w.lock().counters.crashes, 1);
}

/// The operations of a restore, a creation commit (epoch 5) and an in-place commit (epoch 6) of a
/// 64-slot store, as a store issues them, through `s`; stops at the first error.
fn commits(s: &mut SimStorage, w: &SimWorld) -> std::io::Result<()> {
    let _ = s.remove(Path::new("/sim/sp.a.tmp"));
    s.exists(Path::new("/sim/sp.a"))?;
    SimSource::new(w, Arc::from(vec![])).seek(0).unwrap();
    let mut t = open(s, "/sim/sp.a.tmp", OpenMode::CreateTruncate)?;
    s.write_at(&mut t, 4096, &[0; 4096])?;
    s.write_at(&mut t, 8192, &[0; 4096])?;
    s.write_at(&mut t, 0, &[0; 4096])?;
    s.sync_data(&mut t)?;
    s.rename(Path::new("/sim/sp.a.tmp"), Path::new("/sim/sp.a"))?;
    s.sync_dir(Path::new("/sim"))?;
    let mut a = open(s, "/sim/sp.a", OpenMode::ReadWrite)?;
    s.write_at(&mut a, 4096, &[1; 64])?;
    s.write_at(&mut a, 4160, &[1; 64])?;
    s.write_at(&mut a, 8192, &[1; 32])?;
    s.sync_data(&mut a)?;
    s.write_at(&mut a, 0, &[2; 4096])?;
    s.sync_data(&mut a)
}

// @spec NC-DST-SIM-FAULT-003
#[test]
fn named_points_name_the_operations_of_the_commit_of_their_epoch() {
    let w = SimWorld::new();
    let mut s = SimStorage::new(&w);
    w.begin_run(vec![5, 6], 64);
    commits(&mut s, &w).unwrap();
    let obs = w.take_run();
    let want = [
        (Point::TmpWritten, 5, 5),
        (Point::TmpSynced, 5, 6),
        (Point::Renamed, 5, 7),
        (Point::DirSynced, 5, 8),
        (Point::PayloadPartial(1), 6, 10),
        (Point::PayloadPartial(2), 6, 11),
        (Point::HeaderWritten, 6, 14),
        (Point::Synced, 6, 15),
    ];
    assert_eq!(obs.points, want);
    assert_eq!(obs.restore_ops, Some(2));
    assert_eq!(CommitTracker::points_of(&obs.log, 2, vec![5, 6], 64), want);
    assert!(order_violations(&obs.log).is_empty(), "{:?}", order_violations(&obs.log));
    // A Point trigger fires on that operation, applied then crashed.
    for (point, epoch, index) in want {
        let w = SimWorld::new();
        w.lock().plan = FaultPlan::new([(Trigger::Point(point, epoch), Fault::Crash)]);
        let mut s = SimStorage::new(&w);
        w.begin_run(vec![5, 6], 64);
        assert!(commits(&mut s, &w).is_err());
        assert!(w.crashed(), "{point:?}");
        assert_eq!(w.lock().run.log.last().unwrap().index, index, "{point:?}");
    }
    // An epoch the run does not commit names no operation.
    let w = SimWorld::new();
    w.lock().plan = FaultPlan::new([(Trigger::Point(Point::Renamed, 6), Fault::Crash)]);
    w.begin_run(vec![5, 6], 64);
    commits(&mut SimStorage::new(&w), &w).unwrap();
}

fn entry(index: u64, method: Method, path: &str, offset: u64, length: u64) -> OpEntry {
    OpEntry { index, method, path: p(path), offset, length }
}

// @spec NC-DST-SIM-STOR-011, NC-DST-SIM-STOR-012
#[test]
fn the_order_checks_reject_each_missing_sync() {
    let w = SimWorld::new();
    let mut s = SimStorage::new(&w);
    w.begin_run(vec![5, 6], 64);
    commits(&mut s, &w).unwrap();
    let log = w.take_run().log;
    let without = |i: u64| log.iter().filter(|o| o.index != i).cloned().collect::<Vec<_>>();
    // 6: sync_data(tmp); 8: sync_dir; 13: the sync before the header.
    for (i, what) in [(6, "sync_data"), (8, "sync_dir"), (13, "before the header")] {
        let mut l = without(i);
        l.push(entry(99, Method::WriteAt, "/sim/sp.b.tmp", 4096, 64));
        let v = order_violations(&l);
        assert!(v.iter().any(|m| m.contains(what)), "without op {i}: {v:?}");
    }
    let mut next = without(15);
    next.push(entry(99, Method::WriteAt, "/sim/sp.b.tmp", 4096, 64));
    assert!(order_violations(&next).iter().any(|m| m.contains("after the header write")), "{:?}", order_violations(&next));
    let bare = vec![entry(0, Method::Rename(p("/sim/sp.b")), "/sim/sp.b.tmp", 0, 0), entry(1, Method::SyncDir, "/sim", 0, 0)];
    assert!(order_violations(&bare).iter().any(|m| m.contains("no write_at")));
    // A commit the run crashed within (the log ends after its rename) is not checked for its sync_dir.
    assert!(order_violations(&log[..8]).is_empty());
}

// --------------------------------------------------------------------------- source and sinks

fn records(n: u64) -> Arc<[WireRecord]> {
    (0..n)
        .map(|i| {
            let mut r: WireRecord = bytemuck::Zeroable::zeroed();
            r.sequence_id = i;
            r
        })
        .collect::<Vec<_>>()
        .into()
}

// @spec NC-DST-SIM-STOR-007, NC-DST-SIM-STOR-008
#[test]
fn the_source_hands_out_min_of_buffer_and_remaining_and_records_its_last_seek() {
    let w = SimWorld::new();
    w.begin_run(vec![], 1);
    let mut s = SimSource::new(&w, records(10));
    let mut buf = vec![bytemuck::Zeroable::zeroed(); 4];
    assert_eq!(s.pull(&mut buf).unwrap(), 4);
    assert_eq!(w.clock(), 4);
    s.seek(8).unwrap();
    assert_eq!((w.clock(), w.lock().run.last_seek), (8, Some(8)));
    assert_eq!(s.pull(&mut buf).unwrap(), 2);
    assert_eq!(buf[1].sequence_id, 9);
    assert_eq!((w.clock(), s.pull(&mut buf).unwrap()), (10, 0));
    s.seek(3).unwrap();
    assert_eq!(w.lock().run.last_seek, Some(3));
    assert_eq!(s.len_records(), Some(10));
}

// @spec NC-DST-SIM-STOR-009
#[test]
fn the_sinks_append_count_and_truncate() {
    let w = SimWorld::new();
    let (mut e, mut d) = (SimSink::new(&w, SinkKind::Egress), SimSink::new(&w, SinkKind::Dlq));
    e.push(&records(3)).unwrap();
    d.push(&records(1)).unwrap();
    assert_eq!((e.sync().unwrap(), e.len_records().unwrap(), d.len_records().unwrap()), (3, 3, 1));
    e.truncate(1).unwrap();
    assert_eq!(w.lock().egress.len(), 1);
    assert_eq!(w.lock().dlq.len(), 1);
}

// @spec NC-DST-SIM-FAULT-019
#[test]
fn a_stall_ends_after_k_records_at_exhaustion_or_after_10000_idle_polls() {
    let w = SimWorld::new();
    let mut src = SimSource::new(&w, records(10_000));
    assert_eq!(nc_dst::io::stall(&w, 5), (0, 0, StallEnd::Saturated));
    src.seek(10_000).unwrap();
    assert_eq!(nc_dst::io::stall(&w, 5).2, StallEnd::Exhausted);
    // Ticks: another thread hands out records. Whether it is scheduled during the stall's
    // 10,000 polls depends on the host's load, so the stall gets several tries.
    drop(src);
    let ends: Vec<(u64, u64, StallEnd)> = (0..50)
        .map(|_| {
            let mut src = SimSource::new(&w, records(10_000));
            let h = std::thread::spawn(move || {
                let mut buf = vec![bytemuck::Zeroable::zeroed(); 1];
                while src.pull(&mut buf).unwrap() == 1 {
                    std::thread::yield_now();
                }
            });
            let r = nc_dst::io::stall(&w, 7);
            h.join().unwrap();
            r
        })
        .collect();
    let (t0, t1, _) = *ends.iter().find(|e| e.2 == StallEnd::Ticks).unwrap_or_else(|| panic!("{ends:?}"));
    assert!(ends.iter().all(|e| e.2 != StallEnd::Ticks || e.1 - e.0 >= 7));
    assert!(t1 - t0 >= 7);
    // The stalled push is the at_push-th of its sink in the run, and fires once.
    let w = SimWorld::new();
    let _src = SimSource::new(&w, records(10));
    w.lock().plan = FaultPlan::default().with_stalls([SlowSink { sink: SinkKind::Dlq, at_push: 2, ticks: 1 }]);
    let mut d = SimSink::new(&w, SinkKind::Dlq);
    for _ in 0..4 {
        d.push(&records(1)).unwrap();
    }
    assert_eq!(w.take_run().stalls.len(), 1);
    assert_eq!(w.lock().dlq.len(), 4);
    assert_eq!(w.lock().counters.stalls, 1);
}

// ------------------------------------------------------------------------------------- oracle

// @spec NC-DST-SIM-ORACLE-001
#[test]
fn the_oracle_is_at_most_30_rustfmt_formatted_lines_and_shares_no_operator_code() {
    let src = include_str!("../src/oracle.rs");
    let body = src.split("// oracle-begin").nth(1).and_then(|s| s.split("// oracle-end").next()).unwrap();
    let lines = body.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")).count();
    assert!(lines <= 30, "{lines} lines");
    let code: String = src.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
    for name in ["nc_cli", "fraud_ops", "SlotRef", "AccountRef", "pipeline::"] {
        assert!(!code.contains(name), "oracle.rs uses {name}");
    }
    assert!(body.contains("validate(r, &ctx)"));
    let fmt = std::process::Command::new("rustfmt").args(["--edition", "2021", "--check"]).arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/oracle.rs")).output();
    match fmt {
        Ok(o) => assert!(o.status.success(), "src/oracle.rs is not rustfmt-formatted:\n{}", String::from_utf8_lossy(&o.stdout)),
        Err(_) => eprintln!("rustfmt is not available: the formatting check is skipped"),
    }
}

/// The reference chain over `recs` through real files (no simulation): egress, DLQ, export.
fn engine(recs: &[WireRecord], slot_count: u64, name: &str) -> (Vec<WireRecord>, Vec<WireRecord>, Vec<u8>) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nc-dst-engine-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    nc_datagen::write_file(&dir.join("in.bin"), recs).unwrap();
    Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("e.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("d.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators((fraud())())
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(slot_count)
        .build()
        .unwrap()
        .run()
        .unwrap();
    nc_core::savepoint::export(&dir.join("sp"), &dir.join("x.bin")).unwrap();
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap().chunks(128).map(bytemuck::pod_read_unaligned::<WireRecord>).collect::<Vec<_>>();
    (read("e.bin"), read("d.bin"), std::fs::read(dir.join("x.bin")).unwrap())
}

// @spec NC-DST-SIM-ORACLE-002, NC-DST-SIM-ORACLE-003, NC-DST-SIM-ORACLE-004, NC-DST-SIM-ORACLE-005
#[test]
fn the_oracle_agrees_with_the_engine_on_the_golden_fixtures_and_generated_streams() {
    let mut streams = vec![("g1", nc_datagen::g1(), 3000), ("g3", nc_datagen::g3(), 3000)];
    for (i, seed) in case_seeds(11, 4).into_iter().enumerate() {
        let spec = StreamSpec { seed, positions: 2000, slot_count: [40, 700, 3000, 1][i], zipf: i % 2 == 1, barrier_gap: 200, poison_per_mille: 20, tick_per_mille: 10 };
        streams.push(("gen", stream::generate(&spec), spec.slot_count));
    }
    for (k, (name, recs, n)) in streams.into_iter().enumerate() {
        let x = oracle(&recs, n);
        let (e, d, img) = engine(&recs, n, &format!("{name}-{k}"));
        assert_eq!(e.iter().map(|r| r.sequence_id).collect::<Vec<_>>(), x.alerts, "{name} {k}");
        assert_eq!(d.iter().map(|r| (r.sequence_id, r.dlq_reason)).collect::<Vec<_>>(), x.dead, "{name} {k}");
        assert_eq!(&img[4096..4096 + n as usize * 64], &nc_dst::oracle::slot_array(&x, n)[..], "{name} {k}");
    }
    // G3 covers every reason 1..11.
    let x = oracle(&nc_datagen::g3(), 3000);
    for reason in 1..=11u16 {
        assert!(x.dead.iter().any(|&(_, r)| r == reason), "reason {reason}");
    }
    // A valid END_OF_STREAM ends the stream.
    let mut extra = nc_datagen::g1();
    let mut more = extra[100];
    more.sequence_id = 999_999;
    extra.push(more);
    assert_eq!(oracle(&extra, 3000), oracle(&nc_datagen::g1(), 3000), "a record after END_OF_STREAM was read");
}

// @spec NC-DST-SIM-ORACLE-006, NC-DST-SIM-ORACLE-007
#[test]
fn generated_streams_carry_every_record_kind_at_the_stated_rates() {
    let spec = StreamSpec { seed: 3, positions: 200_000, slot_count: 1000, zipf: false, barrier_gap: 200, poison_per_mille: 20, tick_per_mille: 10 };
    let recs = stream::generate(&spec);
    let data: Vec<&WireRecord> = recs.iter().filter(|r| !nc_core::validate::is_control(r.status_flag)).collect();
    let rate = |f: &dyn Fn(&WireRecord) -> bool| data.iter().filter(|r| f(r)).count() as f64 / data.len() as f64;
    let near = |x: f64, want: f64| (x - want).abs() < want * 0.25 + 0.0005;
    assert!(near(rate(&|r| r.domain_id as u64 >= 1000), 0.01));
    assert!(near(rate(&|r| r.primary_value > 500_000), 0.01));
    assert!(near(rate(&|r| r.primary_value < 0), 0.01));
    assert!(near(rate(&|r| r.timestamp_ns == 0), 0.005));
    assert!(near(rate(&|r| r.status_flag == status::POISON), 0.02));
    assert!(near(rate(&|r| r.record_flags & 1 == 1), 0.5));
    assert!(rate(&|r| r.status_flag == 0x7F) > 0.0 && rate(&|r| r.layout_id == layout::LOB_ORDER) > 0.0);
    assert!(rate(&|r| r.secondary_value != nc_datagen::splitmix64_once(r.domain_id as u64) & 0xFFFF_FFFF) > 0.015);
    let late = data.windows(2).filter(|w| w[1].timestamp_ns != 0 && w[1].timestamp_ns + 100_000_000_000 < w[0].timestamp_ns).count();
    assert!(near(late as f64 / data.len() as f64, 0.01), "{late} late records");
    let x = oracle(&recs, 1000);
    assert!(x.dead.iter().any(|&(_, r)| r == nc_abi::dlq::CRC_MISMATCH));
    assert!(x.dead.iter().any(|&(_, r)| r == nc_abi::dlq::BARRIER_REGRESSION));
    let cps = recs.iter().filter(|r| r.status_flag == status::CHECKPOINT).count();
    assert!(cps > 700 && cps < 1300, "{cps} CHECKPOINTs at a mean gap of 200");
    let ticks: Vec<u64> = recs.iter().filter(|r| r.status_flag == status::TICK).map(|r| r.sequence_id).collect();
    assert!(near(ticks.len() as f64 / recs.len() as f64, 0.01));
    assert!(ticks.windows(2).all(|w| w[0] < w[1]), "distinct tick ids");
    let (last, eos) = (recs[recs.len() - 2], recs[recs.len() - 1]);
    assert_eq!((last.status_flag, eos.status_flag), (status::CHECKPOINT, status::END_OF_STREAM));
    let epochs = stream::barrier_offsets(&recs, 1000);
    assert_eq!(epochs.last().unwrap().1, recs.len() as u64 - 1, "the final CHECKPOINT is valid");
    assert!(epochs.windows(2).all(|w| w[0].0 < w[1].0));
    // Zipf: domain 0 is the hottest.
    let z = stream::generate(&StreamSpec { zipf: true, ..spec });
    let hot = z.iter().filter(|r| r.layout_id == 1 && r.domain_id == 0).count();
    let cold = z.iter().filter(|r| r.layout_id == 1 && r.domain_id == 999).count();
    assert!(hot > 50 * cold.max(1), "{hot} vs {cold}");
}

// @spec NC-DST-SIM-ORACLE-008
#[test]
fn each_run_draws_its_settings_from_the_stated_sets() {
    let mut seen = std::collections::HashSet::new();
    let mut runner = case_runner(1);
    for _ in 0..2000 {
        let r = run_strategy().new_tree(&mut runner).unwrap().current();
        assert!(case::BATCHES.contains(&r.batch) && case::RINGS.contains(&r.ring));
        seen.insert((format!("{:?}", r.partition), r.batch, r.ring, r.verify, r.tick));
    }
    for part in ["P3", "P21", "P111"] {
        for b in case::BATCHES {
            assert!(seen.iter().any(|s| s.0 == part && s.1 == b), "{part} b={b}");
        }
    }
    for r in case::RINGS {
        assert!(seen.iter().any(|s| s.2 == r));
    }
    assert!(seen.iter().any(|s| s.3) && seen.iter().any(|s| !s.3) && seen.iter().any(|s| s.4) && seen.iter().any(|s| !s.4));
    assert!(draw(3).runs.len() >= 4, "the first run and restarts each draw their settings");
}

// ------------------------------------------------------------------------- case generation

// @spec NC-DST-SIM-FAULT-022, NC-DST-SIM-FAULT-025
#[test]
fn cases_draw_zero_to_three_faults_and_a_flip_a_quarter_of_the_time() {
    let cases: Vec<case::Case> = case_seeds(99, 600).into_iter().map(draw).collect();
    for k in 0..=3 {
        assert!(cases.iter().any(|c| c.faults.len() == k), "{k} faults");
    }
    assert!(cases.iter().all(|c| c.faults.len() <= 3));
    let flips = cases.iter().filter(|c| c.flip.is_some()).count() as f64 / 600.0;
    assert!((0.19..0.31).contains(&flips), "{flips}");
    for region in Region::ALL {
        assert!(cases.iter().any(|c| c.flip.is_some_and(|f| f.region == region)), "{region:?}");
    }
    let small = cases.iter().filter(|c| c.stream.slot_count <= 64).count();
    let large = cases.iter().filter(|c| c.stream.slot_count > 1024).count();
    assert!(small > 120 && large > 120, "{small} {large}");
    assert!(cases.iter().all(|c| c.stream.positions <= 2000 && (1..=3000).contains(&c.stream.slot_count)));
}

// @spec NC-DST-SIM-FAULT-024, NC-DST-SIM-FAULT-022
#[test]
fn faults_are_placed_against_the_baseline_log() {
    let scen = Scenario::new(stream::sweep_fixture(), 3000, fraud());
    let (_, base) = baseline(&scen, Some(HANG_LIMIT)).unwrap();
    let log = &base.obs.log;
    assert!(!log.is_empty());
    let draws: Vec<FaultDraw> = case_seeds(4, 300)
        .into_iter()
        .map(|s| {
            let mut g = SplitMix64::new(s);
            FaultDraw { torn: g.next() % 2 == 0, at_point: g.next() % 2 == 0, pick: g.next(), byte_pick: g.next() }
        })
        .collect();
    let placed = case::place_faults(&draws, &base, 3000);
    assert_eq!(placed.len(), draws.len());
    let points = CommitTracker::points_of(log, base.obs.restore_ops.unwrap(), base.epochs.clone(), 3000);
    assert!(!points.is_empty());
    for (t, f) in placed {
        let idx = match t {
            Trigger::Op(n) => {
                assert!(n < log.len() as u64);
                n
            }
            Trigger::Point(p, e) => points.iter().find(|x| x.0 == p && x.1 == e).expect("a point of the baseline").2,
        };
        if let Fault::TornWrite { at_byte } = f {
            let op = &log[idx as usize];
            assert!(op.method == Method::WriteAt && op.length > at_byte as u64, "{op:?} at_byte {at_byte}");
        }
    }
}

// @spec NC-DST-SIM-FAULT-006
#[test]
fn restarts_append_zero_to_three_garbage_records_to_each_sink() {
    let mut counts = std::collections::HashSet::new();
    let mut g = SplitMix64::new(1);
    for _ in 0..200 {
        let w = SimWorld::new();
        case::append_garbage(&w, &mut g);
        let (e, d) = {
            let g = w.lock();
            (g.egress.len(), g.dlq.len())
        };
        assert!(e <= 3 && d <= 3);
        counts.insert(e);
        counts.insert(d);
    }
    assert_eq!(counts.len(), 4);
}

// @spec NC-DST-SIM-FAULT-008
#[test]
fn the_export_is_the_valid_image_with_the_greatest_epoch() {
    let state = nc_core::state::StateTable::new(10);
    let img = |e: u64| {
        let h = nc_core::savepoint::CommitHeader { epoch_id: e, ingress_record_offset: e * 10, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: 1, slab_write_offset: 0 };
        nc_core::savepoint::image(&state, profile::ACCOUNT, &h)
    };
    let w = SimWorld::new();
    let [a, b] = scenario::image_paths();
    w.lock().files.put(&a, img(4));
    w.lock().files.put(&b, img(3));
    assert_eq!(scenario::export(&w).unwrap().1.epoch_id, 4);
    w.lock().files.get_mut(&a).unwrap()[5] ^= 1;
    assert_eq!(scenario::export(&w).unwrap().1.epoch_id, 3);
    w.lock().files.get_mut(&b).unwrap()[5000] ^= 1;
    assert!(scenario::export(&w).is_none());
}

// ---------------------------------------------------------------------- pipelines over the seam

// @spec NC-DST-SIM-FAULT-026, NC-DST-SIM-STOR-013, NC-DST-SIM-RUN-010, NC-DST-SIM-RUN-011
#[test]
fn every_partition_batch_and_ring_issues_the_baselines_operations_and_drains_at_barriers_and_ticks() {
    assert_eq!(BASELINE, RunCfg { partition: Partition::P3, batch: 4096, ring: 1024, verify: false, tick: false });
    let spec = StreamSpec { seed: 8, positions: 1500, slot_count: 700, zipf: false, barrier_gap: 50, poison_per_mille: 20, tick_per_mille: 10 };
    let scen = Scenario::new(stream::generate(&spec), 700, fraud());
    assert!(!scen.ticks.is_empty());
    let (bw, base) = baseline(&scen, Some(HANG_LIMIT)).unwrap();
    assert!(run_violations(&base, &scen).is_empty(), "{:?}", run_violations(&base, &scen));
    assert!(base.obs.header_writes.len() >= base.epochs.len() && !base.epochs.is_empty());
    let want = outputs(&bw);
    for partition in Partition::ALL {
        for (batch, ring) in [(1, 1), (7, 2), (333, 16)] {
            let cfg = RunCfg { partition, batch, ring, verify: false, tick: false };
            let w = SimWorld::new();
            let r = run_once(&w, &scen, cfg, None, Some(HANG_LIMIT));
            assert!(matches!(r.outcome, Outcome::Returned(Ok(_))), "{cfg:?}: {:?}", r.outcome);
            assert_eq!(log_shape(&r.obs.log), log_shape(&base.obs.log), "{cfg:?}");
            assert_eq!(outputs(&w), want, "{cfg:?}");
            assert!(run_violations(&r, &scen).is_empty(), "{cfg:?}: {:?}", run_violations(&r, &scen));
            let t = RunCfg { tick: true, ..cfg };
            let r = run_once(&SimWorld::new(), &scen, t, None, Some(HANG_LIMIT));
            assert!(matches!(r.outcome, Outcome::Returned(Ok(_))), "{t:?}: {:?}", r.outcome);
            assert_eq!(r.obs.tick_calls.len(), scen.ticks.len(), "{t:?}");
            assert!(run_violations(&r, &scen).is_empty(), "{t:?}: {:?}", run_violations(&r, &scen));
        }
    }
}

/// An operator returning a bad verdict.
struct BadVerdict;
impl Operator for BadVerdict {
    fn info(&self) -> nc_core::pipeline::OpInfo {
        nc_cli::fraud::spend().info()
    }
    fn apply(&mut self, _: &nc_abi::OpCtx, _: &mut WireRecord, _: nc_core::pipeline::SlotRef<'_>) -> u8 {
        9
    }
}

/// An operator that panics.
struct Panics;
impl Operator for Panics {
    fn info(&self) -> nc_core::pipeline::OpInfo {
        nc_cli::fraud::spend().info()
    }
    fn apply(&mut self, _: &nc_abi::OpCtx, _: &mut WireRecord, _: nc_core::pipeline::SlotRef<'_>) -> u8 {
        panic!("operator panic")
    }
}

// @spec NC-DST-SIM-FAULT-004
#[test]
fn an_error_with_the_world_not_crashed_or_a_panic_fails_the_case() {
    let c = case::Case { faults: vec![], flip: None, ..draw(12) };
    let c = case::Case { stream: StreamSpec { positions: 50, ..c.stream }, ..c };
    let bad: Chain = Arc::new(|| vec![Box::new(BadVerdict) as Box<dyn Operator>]);
    let r = run_case(&c, &bad, Some(HANG_LIMIT));
    assert!(r.failed() && r.failures[0].contains("baseline run failed"), "{:?}", r.failures);
    let w = SimWorld::new();
    let scen = Scenario::new(stream::generate(&c.stream), c.stream.slot_count, Arc::new(|| vec![Box::new(Panics) as Box<dyn Operator>]));
    let r = run_once(&w, &scen, BASELINE, None, Some(HANG_LIMIT));
    assert!(!r.crashed && !matches!(r.outcome, Outcome::Returned(Ok(_))), "{:?}", r.outcome);
}

/// The property cases (sim-design §7): `NC_SIM_CASES` cases from `NC_SIM_SEED`.
// @spec NC-DST-SIM-FAULT-005, NC-DST-SIM-FAULT-007, NC-DST-SIM-FAULT-028, NC-DST-SIM-ORACLE-009, NC-DST-SIM-ORACLE-010, NC-DST-SIM-ORACLE-011, NC-DST-SIM-ORACLE-012, NC-DST-SIM-ORACLE-013, NC-DST-SIM-RUN-009, NC-DST-SIM-RUN-012
#[test]
fn property_suite_matches_the_baseline_and_the_oracle() {
    let env = env();
    println!("nc-dst: running {} cases from seed {}", env.cases, env.seed);
    let chain = fraud();
    let report = run_suite(env, &|c| run_case(c, &chain, Some(HANG_LIMIT)));
    let lines = report.failure_lines("property_suite_matches_the_baseline_and_the_oracle");
    for l in &lines {
        println!("{l}");
    }
    let line = report.results_line(suite::platform());
    println!("nc-dst: {line}");
    if std::env::var("NC_SIM_RESULTS").as_deref() == Ok("1") {
        suite::append_results(&line).unwrap();
    }
    assert!(report.failed.is_empty(), "{} of {} cases failed:\n{}", report.failed.len(), report.ran, lines.join("\n"));
    assert!(report.counters.crashes + report.counters.torn > 0 || env.cases < 8, "no storage fault fired: {line}");
}

// ----------------------------------------------------------------------------------- sweeps

fn restart_cfgs(seed: u64, n: usize) -> Vec<RunCfg> {
    let mut runner = case_runner(seed);
    (0..n).map(|_| run_strategy().new_tree(&mut runner).unwrap().current()).collect()
}

// @spec NC-DST-SIM-FAULT-009, NC-DST-SIM-FAULT-010, NC-DST-SIM-FAULT-011
#[test]
fn torn_header_sweep() {
    let scen = Scenario::new(stream::sweep_fixture(), 3000, fraud());
    assert_eq!(stream::barrier_offsets(&scen.stream, 3000).len(), 5);
    let (bw, _) = baseline(&scen, Some(HANG_LIMIT)).unwrap();
    let want = outputs(&bw);
    let ks: Vec<usize> = (0..128).chain([128, 129, 2048, 4095]).collect();
    let cfgs = restart_cfgs(env().seed, 2 * ks.len());
    let mut failures = Vec::new();
    for (i, (n, k)) in [3u64, 4].into_iter().flat_map(|n| ks.iter().map(move |&k| (n, k))).enumerate() {
        failures.extend(case::torn_header(&scen, &want, n, k, cfgs[i], Some(HANG_LIMIT)).failures);
    }
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

// @spec NC-DST-SIM-FAULT-012
#[test]
fn image_bit_flip_sweep() {
    let state = nc_core::state::StateTable::new(70);
    let mut g = SplitMix64::new(0x5EED);
    for d in 0..70 {
        let mut s = [0u8; 64];
        s.chunks_mut(8).for_each(|c| c.copy_from_slice(&g.next().to_le_bytes()));
        state.write_slot(d, &s);
    }
    let h = nc_core::savepoint::CommitHeader { epoch_id: 7, ingress_record_offset: 70, egress_record_offset: 3, dlq_record_offset: 2, barrier_timestamp_ns: 1_700_000_000_000_000_000, slab_write_offset: 0 };
    let mut img = nc_core::savepoint::image(&state, profile::ACCOUNT, &h);
    assert_eq!(img.len(), 16_384);
    assert!(nc_core::savepoint::validate_bytes(&img).is_ok());
    let mut accepted = Vec::new();
    for bit in 0..img.len() * 8 {
        img[bit / 8] ^= 1 << (bit % 8);
        if nc_core::savepoint::validate_bytes(&img).is_ok() {
            accepted.push(bit);
        }
        img[bit / 8] ^= 1 << (bit % 8);
    }
    assert!(accepted.is_empty(), "{} flipped images accepted, first bit {:?}", accepted.len(), accepted.first());
    assert!(nc_core::savepoint::validate_bytes(&img).is_ok());
}

// @spec NC-DST-SIM-FAULT-013, NC-DST-SIM-FAULT-014, NC-DST-SIM-FAULT-015, NC-DST-SIM-FAULT-016, NC-DST-SIM-FAULT-017, NC-DST-SIM-FAULT-027, NC-DST-SIM-FAULT-028
#[test]
fn restore_bit_flip_scenarios() {
    let scen = Scenario::new(stream::sweep_fixture(), 3000, fraud());
    let (bw, _) = baseline(&scen, Some(HANG_LIMIT)).unwrap();
    let want = outputs(&bw);
    let seed = env().seed;
    let cfgs = restart_cfgs(seed, 18);
    let mut g = SplitMix64::new(seed);
    let (mut failures, mut detected, mut i) = (Vec::new(), 0, 0);
    for row in [FlipRow::OnlyImage, FlipRow::Older(3), FlipRow::Newer(3)] {
        for region in Region::ALL {
            let r = case::restore_flip(&scen, &want, row, region, g.next(), cfgs[i], Some(HANG_LIMIT));
            detected += r.counters.detected;
            failures.extend(r.failures);
            i += 1;
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(detected, 18);
}

// @spec NC-DST-SIM-FAULT-020, NC-DST-SIM-FAULT-021
#[test]
fn slow_sink_cases() {
    let seed = env().seed;
    let mut g = SplitMix64::new(seed ^ 0x510E);
    let (mut failures, mut fired) = (Vec::new(), 0);
    for (c, cseed) in case_seeds(seed, 4).into_iter().enumerate() {
        let spec = case::slow_sink_stream(cseed);
        let recs = stream::generate(&spec);
        let data = recs.iter().filter(|r| !nc_core::validate::is_control(r.status_flag)).count();
        let poison = recs.iter().filter(|r| r.status_flag == status::POISON).count();
        assert!(poison * 8 >= data, "{poison} poison in {data} data positions");
        let scen = Scenario::new(recs, spec.slot_count, fraud());
        let (bw, _) = baseline(&scen, Some(HANG_LIMIT)).unwrap();
        let want = outputs(&bw);
        for partition in Partition::ALL {
            let n = 1 + g.next() % 4;
            let stalls: Vec<SlowSink> = (0..n)
                .map(|_| SlowSink { sink: if g.next() % 2 == 0 { SinkKind::Egress } else { SinkKind::Dlq }, at_push: 1 + g.next() % 6, ticks: [1, 64, 100_000][(g.next() % 3) as usize] })
                .collect();
            let cfg = RunCfg { partition, batch: [7, 64, 333][c % 3], ring: [2, 4, 16][(c + 1) % 3], verify: false, tick: c % 2 == 0 };
            let r = case::slow_sink(&scen, &want, cfg, &stalls, Some(HANG_LIMIT));
            fired += r.counters.stalls;
            failures.extend(r.failures);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(fired > 0, "no stall fired");
}

/// The coat-check fault (sim-design §6.3, *Slab*): a JSONL coat-check source whose `slab.bin` is
/// held by `SimStorage` runs the fraud chain; one seeded bit inside the blob of the first alerted
/// record's ticket is flipped between the run and the claim-ticket egress, which must send that
/// record, and only it, to the unclaimed output with `blob_crc_mismatch` (`NC-INGRESS-EGRESS-002`).
// @spec NC-DST-SIM-FAULT-018
#[test]
fn a_flipped_slab_bit_sends_its_alert_to_unclaimed_with_blob_crc_mismatch() {
    use nc_ingress::{ClaimTicketEgress, CoatTicket, IngressConfig, JsonlInput, JsonlSource, Mapping};
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nanocrick-ingress/tests/fixtures");
    let yaml = std::fs::read_to_string(fixtures.join("mapping.yaml")).unwrap().replace("slot_count: 1000000", "slot_count: 1000");
    let mapping = Mapping::from_yaml(&yaml).unwrap();
    let world = SimWorld::new();
    let slab = p("/sim/slab.bin");
    let cfg = IngressConfig { slab: Some(slab.clone()), interner: Some(p("/sim/interner.bin")), rejects: None, barrier_every: Some(5), barrier_bytes: None };
    let source = JsonlSource::open_with_storage(mapping, JsonlInput::File(fixtures.join("auth.jsonl")), cfg, SimStorage::new(&world)).unwrap();
    Pipeline::builder()
        .source(source)
        .sink(SimSink::new(&world, SinkKind::Egress))
        .dlq(SimSink::new(&world, SinkKind::Dlq))
        .savepoint(scenario::BASE)
        .storage(SimStorage::new(&world))
        .operators((fraud())())
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(1000)
        .build()
        .unwrap()
        .run()
        .unwrap();
    let egress = world.lock().egress.clone();
    assert!(egress.len() >= 2, "the fixture alerts more than once: {}", egress.len());
    assert!(!Path::new("/sim").exists(), "the slab went to the file system");
    // Flip one seeded bit inside the first alert's blob.
    let t = CoatTicket::read(&egress[0]);
    let mut g = SplitMix64::new(env().seed);
    let (byte, bit) = (t.slab_offset + g.next() % t.slab_len as u64, g.next() % 8);
    world.lock().files.get_mut(&slab).expect("slab.bin in SimStorage")[byte as usize] ^= 1 << bit;
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("nc-dst-slab-flip");
    std::fs::create_dir_all(&dir).unwrap();
    let egress_file = dir.join("egress.bin");
    std::fs::write(&egress_file, scenario::bytes_of(&egress)).unwrap();
    let mut claim = ClaimTicketEgress::open_with_storage(&slab, None, SimStorage::new(&world)).unwrap();
    let (mut alerts, mut unclaimed) = (Vec::new(), Vec::new());
    let stats = claim.process(&egress_file, &mut alerts, Some(&mut unclaimed)).unwrap();
    let unclaimed = String::from_utf8(unclaimed).unwrap();
    assert_eq!((stats.unclaimed, stats.alerts_out), (1, egress.len() as u64 - 1), "{unclaimed}");
    assert_eq!(unclaimed, format!("{{\"egress_index\":0,\"reason\":\"blob_crc_mismatch\",\"sequence_id\":{},\"domain_id\":{}}}\n", egress[0].sequence_id, egress[0].domain_id));
}

// ----------------------------------------------------------------------------- marking handlers

/// `NC_SIM_CASES` marking cases (sim-design §7.4) from `NC_SIM_SEED`.
// @spec NC-DST-SIM-FAULT-005, NC-DST-SIM-ORACLE-014, NC-DST-SIM-ORACLE-015, NC-DST-SIM-ORACLE-016, NC-DST-SIM-ORACLE-019, NC-DST-SIM-ORACLE-021
#[test]
fn marking_suite_commits_what_the_whole_table_mark_commits() {
    let env = env();
    let chain = fraud();
    let reaches = std::sync::Mutex::new(Vec::new());
    let report = suite::run_suite_of(env, marking_strategy(), &|c| {
        let (r, reach) = marking::run_marking_case(c, &chain, Some(HANG_LIMIT));
        reaches.lock().unwrap().push(reach);
        r
    });
    assert_eq!(report.ran, env.cases);
    let lines = report.failure_lines("marking_suite_commits_what_the_whole_table_mark_commits");
    assert!(report.failed.is_empty(), "{} of {} marking cases failed:\n{}", report.failed.len(), report.ran, lines.join("\n"));
    let reaches = reaches.into_inner().unwrap();
    println!("nc-dst: marking: {}; {} cases with a partial commit after a TICK", report.results_line(suite::platform()), reaches.iter().filter(|r| r.partial > 0).count());
    let missed = marking::missed_floors(report.ran, &reaches);
    assert!(missed.is_empty(), "{missed:?}");
}

fn draw_marking(seed: u64) -> MarkingCase {
    marking_strategy().new_tree(&mut case_runner(seed)).unwrap().current()
}

// @spec NC-DST-SIM-ORACLE-014
#[test]
fn a_marking_case_is_a_function_of_its_seed_at_the_stated_rates() {
    let n = 2000;
    let cases: Vec<MarkingCase> = case_seeds(3, n).into_iter().map(draw_marking).collect();
    assert_eq!(cases[1], draw_marking(case_seeds(3, 2)[1]));
    let share = |f: &dyn Fn(&MarkingCase) -> bool| cases.iter().filter(|c| f(c)).count() as f64 / n as f64;
    assert!((0.10..0.15).contains(&share(&|c| c.stream.slot_count <= 64)));
    assert!((0.58..0.67).contains(&share(&|c| c.stream.slot_count > 1024)));
    assert!(cases.iter().all(|c| (1..=6000).contains(&c.stream.slot_count) && c.stream.positions <= 1200));
    assert!(cases.iter().all(|c| [20, 50].contains(&c.stream.barrier_gap) && (1..=3).contains(&c.faults.len()) && c.runs.iter().all(|r| !r.tick)));
    let recs = stream::generate(&StreamSpec { seed: 3, positions: 100_000, slot_count: 1000, zipf: false, barrier_gap: 50, poison_per_mille: 20, tick_per_mille: 50 });
    let ticks = recs.iter().filter(|r| r.status_flag == status::TICK).count();
    assert!((4_500..5_500).contains(&ticks), "{ticks} TICKs in 100,000 positions");
}

/// A table of `slots` slots holding distinct bytes.
fn some_table(slots: u64) -> nc_core::state::StateTable {
    let t = nc_core::state::StateTable::new(slots);
    (0..slots as u32).for_each(|d| t.write_slot(d, &[d as u8 ^ 0x5A; 64]));
    t
}

// @spec NC-DST-SIM-ORACLE-017
#[test]
fn a_marking_cases_handler_is_a_function_of_seed_tick_and_table() {
    let run = |seed: u64, first: u8| {
        let t = some_table(300);
        t.write_slot(0, &[first; 64]);
        let done: Vec<Vec<Step>> = (1..=200).map(|tick| marking::steps(seed, tick, &t)).collect();
        (done, t.as_bytes().to_vec())
    };
    let a = run(9, 1);
    assert_eq!(a, run(9, 1));
    assert_ne!(a.0, run(10, 1).0);
    assert_ne!(a.1, run(9, 2).1);
    let n = |f: &dyn Fn(&Vec<Step>) -> bool| a.0.iter().filter(|s| f(s)).count();
    assert!((30..70).contains(&n(&|s| s.is_empty())), "about a quarter of the TICKs do no step");
    assert!((4..25).contains(&n(&|s| s.iter().any(|s| s.kind == StepKind::Load))), "about one in sixteen loads");
    assert!(a.0.iter().all(|s| s.len() <= 9 && s.iter().all(|s| s.changed == StepKind::WRITES.contains(&s.kind))));
}

/// Six epochs over ten pages: before CHECKPOINT `e` stand a record on page 0 and TICK `e`.
fn six_epochs() -> Scenario {
    let rec = |status_flag: u8, sequence_id: u64| {
        let mut r: WireRecord = bytemuck::Zeroable::zeroed();
        r.status_flag = status_flag;
        r.sequence_id = sequence_id;
        r.timestamp_ns = 1_700_000_000_000_000_000 + sequence_id;
        r
    };
    let mut v = Vec::new();
    for e in 1..=6 {
        v.push(WireRecord { layout_id: layout::FRAUD_AUTH, category_code: 5411, primary_value: 100, domain_id: e as u32, ..rec(status::NORMAL, e) });
        v.push(rec(status::TICK, e));
        v.push(rec(status::CHECKPOINT, e));
    }
    v.push(rec(status::END_OF_STREAM, 0));
    Scenario::new(v, 640, fraud())
}

/// At TICK 3 (or after a restart at every TICK) writes slot 300, on page 4, which nothing else
/// marks: through `write_slot`, or by a pointer taken from slot 0 when `unmarked` says so.
fn page_4(unmarked: fn(usize) -> bool) -> Handler {
    Arc::new(move |started, tick, table: &dyn Slots| {
        if tick < 3 {
            return Vec::new();
        }
        let bytes = [tick as u8; 64];
        if unmarked(started) {
            // SAFETY: slot 300 lies in the same allocation as slot 0 (640 slots), and no other
            // thread touches the table while the handler runs.
            unsafe { table.slot(0).as_ptr().cast::<[u8; 64]>().add(300).write(bytes) };
        } else {
            table.write_slot(300, &bytes);
        }
        Vec::new()
    })
}

// @spec NC-DST-SIM-ORACLE-018
#[test]
fn a_write_without_a_mark_is_reported_at_the_commit_that_lacks_it() {
    let scen = six_epochs();
    let sound = marking::compare_kinds(&scen, BASELINE, &page_4(|_| false), Some(HANG_LIMIT));
    assert_eq!(sound.reference.obs.images.len(), 6);
    assert_eq!(sound.failures, Vec::<String>::new());
    let bad = marking::compare_kinds(&scen, BASELINE, &page_4(|_| true), Some(HANG_LIMIT)).failures;
    assert!(bad.iter().any(|f| f.starts_with("image of epoch 3 in /sim/sp.a differs")), "{bad:?}");
    assert!(!bad.iter().any(|f| f.contains("epoch 1 ") || f.contains("epoch 2 ")), "{bad:?}");
}

// @spec NC-DST-SIM-ORACLE-020
#[test]
fn a_write_without_a_mark_after_a_restart_is_reported_under_faults_only() {
    let scen = six_epochs();
    let crash = || vec![(Trigger::Point(Point::Synced, 3), Fault::Crash)];
    let faulted = |h: &Handler| {
        let free = marking::compare_kinds(&scen, BASELINE, h, Some(HANG_LIMIT));
        assert_eq!(free.failures, Vec::<String>::new());
        let r = marking::compare_faulted(&scen, crash(), &[BASELINE], h, &free, 1, Some(HANG_LIMIT));
        assert_eq!(r.counters.crashes, 1);
        r.failures
    };
    assert_eq!(faulted(&page_4(|_| false)), Vec::<String>::new());
    // Epoch 4 rewrites the file of unknown content whole; epoch 5 is the restored file's.
    let bad = faulted(&page_4(|started| started > 0));
    assert!(bad.iter().any(|f| f.starts_with("run 1: image of epoch 5 in /sim/sp.a differs")), "{bad:?}");
}

// @spec NC-DST-SIM-ORACLE-019
#[test]
fn the_floors_hold_for_a_whole_suite_and_not_for_one_case() {
    let full = marking::Reach { done: StepKind::ALL.into(), idle_tick: true, partial: 1, alone: StepKind::WRITES.into() };
    let blind = marking::Reach::default();
    let suite = |sound: usize| (0..64).map(|i| if i < sound { full.clone() } else { blind.clone() }).collect::<Vec<_>>();
    assert_eq!(marking::missed_floors(64, &suite(16)), Vec::<String>::new());
    assert_eq!(marking::missed_floors(64, &suite(15)).len(), 1, "partial commits in fewer than a quarter");
    assert_eq!(marking::missed_floors(64, &suite(0)).len(), 6 + 1 + 1 + 4);
    assert_eq!(marking::missed_floors(1, &[blind]), Vec::<String>::new());
    // The reach is read off a real run: page 4 is written by a step that nothing else covers.
    let scen = six_epochs();
    let h: Handler = Arc::new(|_, tick, table: &dyn Slots| {
        table.write_slot(300, &[tick as u8; 64]);
        vec![Step { kind: StepKind::Write, slot: 300, changed: true }]
    });
    let free = marking::compare_kinds(&scen, BASELINE, &h, Some(HANG_LIMIT));
    let r = marking::reach(&scen, &free.marking, &free.ticks);
    assert_eq!((r.partial, r.alone, r.idle_tick), (4, [StepKind::Write].into(), false));
    let r = marking::reach(&scen, &free.reference, &free.ticks);
    assert_eq!(r.partial, 0, "the reference run leaves out no page");
}

// @spec NC-DST-SIM-ORACLE-021
#[test]
fn the_checks_of_every_run_apply_to_a_marking_run() {
    let scen = six_epochs();
    let (r, _) = marking::run_kind(&SimWorld::new(), &scen, BASELINE, &page_4(|_| false), marking::Kind::Marking, 0, Some(HANG_LIMIT));
    assert_eq!(marking::run_failures(&r, &scen), Vec::<String>::new());
    assert_eq!((r.obs.tick_calls.len(), r.obs.header_writes.len()), (6, 6), "the observations the drain checks read");
    let cfg = RunCfg { batch: 1, ..BASELINE };
    let broken = |f: &dyn Fn(&mut scenario::RunResult)| {
        let (mut r, _) = marking::run_kind(&SimWorld::new(), &scen, cfg, &page_4(|_| false), marking::Kind::Marking, 0, Some(HANG_LIMIT));
        f(&mut r);
        marking::run_failures(&r, &scen)
    };
    assert_eq!(broken(&|_| ()), Vec::<String>::new());
    assert_eq!(broken(&|r| r.obs.tick_calls[0].0 += 2).len(), 1, "RUN-011");
    assert_eq!(broken(&|r| r.obs.header_writes[2].t += 2).len(), 1, "RUN-010");
    assert_eq!(broken(&|r| r.outcome = Outcome::Hang).len(), 1, "RUN-008");
    assert!(!broken(&|r| r.obs.log.retain(|o| o.method != Method::SyncData)).is_empty(), "STOR-011, STOR-012");
    // RUN-006, RUN-012: a failed marking case is shrunk and reported with its reproduction line.
    let report = suite::run_suite_of(SimEnv { seed: 5, cases: 6 }, marking_strategy(), &|c: &MarkingCase| CaseResult { failures: if c.stream.positions > 300 { vec!["x".into()] } else { vec![] }, ..Default::default() });
    assert!(report.ran == 6 && !report.failed.is_empty() && report.failed.iter().all(|f| f.case.stream.positions > 300));
    let lines = report.failure_lines("marking_suite").join("\n");
    assert!(lines.contains("shrunk case: marking case:") && lines.contains("NC_SIM_CASES=1 cargo test -p nanocrick-dst --test sim marking_suite"), "{lines}");
}
