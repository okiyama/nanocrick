// lane: proof-sim
//! The simulator sweeps (`proof-design.md` §6): the runner, the plans of a scale, the judges, and the sweeps over
//! `short`. The lost-write model and its sweep are in `proof-sim/power.rs`.

#[path = "proof-sim/power.rs"]
mod power;

use nanocrick::savepoint::{file_size, validate_bytes};
use nanocrick::validate::is_control;
use nanocrick::{NcError, RunReport, Sink, StopReason, WireRecord};
use nc_abi::bytemuck::{self, Zeroable};
use nc_dst::case::Region;
use nc_dst::scenario::{Outputs, HANG_LIMIT};
use nc_dst::world::{Method, Mode, OpEntry, StallEnd};
use nc_dst::{SimSource, SimWorld, SinkKind};
use nc_gym_card::proof::check::{CheckReport, Invariant, Violation};
use nc_gym_card::proof::digest::sha256;
use nc_gym_card::proof::fixtures::{fixture, Stream};
use nc_gym_card::proof::rundir::lock_file;
use nc_gym_card::proof::sim::cases::{
    self, fault_cases, fault_group, fault_streams, flip, middle, places, planned_faults, planned_stalls, remove_older, required_faults, stall_cases, stall_streams, Case, CaseKind, FlipRow, Flipped, Reference, NO_TRACE, STALL_LENGTHS,
};
use nc_gym_card::proof::sim::judge::{self, *};
use nc_gym_card::proof::sim::runner::{self, baseline_gaps, offset_of, predicted_survivor, restart_partition, Baseline, Ending, RunSetup, StallPlan, StallSeen, StallSink, SweepStream, PARTITIONS};
use nc_gym_card::proof::sim::tally::{landed_gaps, or_ended, plan_gaps, report, trace_gaps, CaseResult, Check, Plan};
use nc_gym_card::proof::sim::{flip_landed, run_case, run_directory_case, sim, suite_failures, sweep_faults, sweep_stalls, CONDITIONAL};
use nc_gym_card::proof::{Scale, Suite, SuiteContext, SuiteReport};
use nc_gym_card::world::{generate, Derivation, Kind, Manifest};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const SCALES: [Scale; 3] = [Scale::Fast, Scale::Release, Scale::Long];

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-sim-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn context(name: &str, scale: Scale) -> SuiteContext {
    SuiteContext { scale, binary: PathBuf::from(env!("CARGO_BIN_EXE_card-year")), scratch: scratch(name), case: None }
}

fn stream_of(name: &str, manifest: Manifest, dir: &Path) -> SweepStream {
    let bytes = std::fs::read(dir.join("ingress.bin")).unwrap();
    let records: Vec<WireRecord> = bytes.chunks_exact(128).map(bytemuck::pod_read_unaligned).collect();
    SweepStream::new(name, manifest, records.into()).unwrap()
}

/// The fixture `short`, made once.
fn short() -> &'static SweepStream {
    static SHORT: OnceLock<SweepStream> = OnceLock::new();
    SHORT.get_or_init(|| {
        let dir = scratch("short");
        let manifest = generate(&fixture("short").unwrap().params, &dir).unwrap();
        stream_of("short", manifest, &dir)
    })
}

/// `short` with every 40th data record damaged after it was sealed, so that it has dead letters.
fn short_with_dead_letters() -> SweepStream {
    let mut records = short().records.to_vec();
    for (n, r) in records.iter_mut().filter(|r| !is_control(r.status_flag)).enumerate() {
        if n % 40 == 7 {
            r.payload[30] ^= 1;
        }
    }
    edited("short-damaged", records.into())
}

/// `records` as an edited stream: its manifest says so, so nothing that holds in a well-formed stream only is
/// required of it, and its run tag is its own.
fn edited(name: &str, records: Arc<[WireRecord]>) -> SweepStream {
    let base = &short().manifest;
    let bytes: &[u8] = bytemuck::cast_slice(&records);
    let derivation = Derivation::Edited { base_ingress_sha256: base.ingress_sha256, base_kind: Kind::WellFormed, label: name.to_owned() };
    let manifest = Manifest { ingress_bytes: bytes.len() as u64, ingress_sha256: sha256(bytes), derivation, ..base.clone() };
    SweepStream::new(name, manifest, records).unwrap()
}

fn short_reference() -> &'static Reference {
    static REFERENCE: OnceLock<Reference> = OnceLock::new();
    REFERENCE.get_or_init(|| cases::reference(short(), HANG_LIMIT).unwrap())
}

/// The report of `attack sim` at scale `fast`, made once.
fn fast_report() -> &'static SuiteReport {
    static REPORT: OnceLock<SuiteReport> = OnceLock::new();
    REPORT.get_or_init(|| sim(&context("suite", Scale::Fast)).unwrap())
}

/// One after another, in place of the pool.
fn in_turn<C, R>(cases: Vec<C>, run: &(dyn Fn(C) -> R + Sync)) -> Vec<R> {
    cases.into_iter().map(run).collect()
}

fn failures(results: &[CaseResult]) -> Vec<String> {
    results.iter().flat_map(CaseResult::failures).collect()
}

fn check<'a>(result: &'a CaseResult, name: &str) -> Option<&'a Check> {
    result.checks.iter().find(|c| c.name == name)
}

/// The names of the checks that did not hold.
fn broken(result: &CaseResult) -> Vec<&'static str> {
    result.checks.iter().filter(|c| !c.holds).map(|c| c.name).collect()
}

fn returned(stop: StopReason) -> Ending {
    Ending::Returned(RunReport { records_in: 9, records_out: 1, records_dlq: 0, records_dropped: 0, records_control: 1, epochs_committed: 1, last_epoch: 9, stop })
}

fn outputs() -> Outputs {
    Outputs { egress: vec![1; 256], dlq: vec![2; 128], export: vec![3; 4096] }
}

fn no_violation() -> CheckReport {
    CheckReport { violations: vec![], evaluated: vec![Invariant::V(1)], skipped: vec![] }
}

/// A restart that keeps every requirement.
fn good() -> Observed {
    Observed { ending: returned(StopReason::EndOfStream), last_seek: Some(40), outputs: outputs(), checked: Some(no_violation()) }
}

fn finish_checks(observed: &Observed) -> CaseResult {
    let mut result = CaseResult::new("made", &[NO_HANG, FINISHES, OUTPUTS, INVARIANTS]);
    judge_finish(&outputs(), observed, &mut result);
    result
}

// ---- Runner -------------------------------------------------------------------------------------

/// What the suites use of the crates that can build a pipeline. A name added here must not run or build one.
const OF_THE_ENGINE: [(&str, &[&str]); 4] = [
    ("nanocrick", &["abi", "savepoint", "status", "validate_bytes", "FileSink", "FsStorage", "NcError", "OpenMode", "Pipeline", "RunReport", "SavepointHeader", "Sink", "StopReason", "Storage", "WireRecord"]),
    ("nc_core", &[]),
    ("nc_dst", &[
        "case", "io", "scenario", "world", "append_garbage", "bytes_of", "differing", "flip_bit", "image_paths", "order_violations", "outputs", "stall", "valid_images", "BASE", "Fault", "FaultPlan", "HANG_LIMIT", "Method", "Mode", "OpEntry",
        "Outputs", "Region", "RunObs", "SimSink", "SimSource", "SimStorage", "SimWorld", "SinkKind", "StallEnd", "Trigger",
    ]),
    ("nc_conformance", &[]),
];

fn words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).map(move |w| (w.as_ptr() as usize - text.as_ptr() as usize, w))
}

/// The lines of a source text that are no comment.
fn code_of(text: &str) -> String {
    text.lines().filter(|l| !l.trim_start().starts_with("//")).map(|l| format!("{l}\n")).collect()
}

/// What a file of a suite says that could build a pipeline without `assemble`. The crates of the engine may stand in
/// `use` statements alone, which rename nothing and name each thing; so no other name hides the builder. What
/// `Pipeline` is called does not matter: its one constructor is `builder`.
fn other_ways(text: &str) -> Vec<String> {
    let code = code_of(text);
    let mut found: Vec<String> = words(&code).filter(|(_, w)| ["builder", "PipelineBuilder", "run_once", "macro_rules", "include"].contains(w)).map(|(_, w)| w.to_owned()).collect();
    for (at, name) in words(&code) {
        let Some((_, allowed)) = OF_THE_ENGINE.iter().find(|(c, _)| *c == name) else { continue };
        let imported = code[..at].trim_end_matches("::").ends_with("use ").then(|| code[at + name.len()..].split(';').next().unwrap());
        match imported {
            Some(names) if !names.contains('*') => found.extend(words(names).filter(|(_, w)| !allowed.contains(w)).map(|(_, w)| format!("{name}: {w}"))),
            _ => found.push(name.to_owned()),
        }
    }
    found
}

// The suites also call functions of this package; of those only `assemble` calls the builder. What this reading of the source
// cannot see: a function of the package outside the suites that runs a pipeline of `nc_dst`, such as `nc_dst::case::run_case`,
// and a macro defined there that spells the builder in pieces.
// @spec NC-GYM-CARD-PROOF-269
#[test]
fn the_suites_sim_power_and_errors_build_their_pipelines_with_assemble_and_in_no_other_way() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let root = src.join("proof");
    let read = |file: &str| std::fs::read_to_string(root.join(file)).unwrap();
    // Every file of the directory of a suite, so that one added later is read as well.
    for (suite, files) in [("sim", 4), ("power", 1), ("errors", 5)] {
        let mut of_suite = vec![format!("{suite}.rs")];
        of_suite.extend(std::fs::read_dir(root.join(suite)).unwrap().map(|entry| format!("{suite}/{}", entry.unwrap().file_name().into_string().unwrap())));
        assert!(of_suite.len() > files, "{of_suite:?}");
        for file in of_suite {
            assert_eq!(other_ways(&read(&file)), Vec::<String>::new(), "{file}");
        }
    }
    for (suite, runner) in [("sim", "sim/runner.rs"), ("power", "power.rs"), ("errors", "errors.rs")] {
        assert!(read(runner).contains("assemble("), "the runner of attack {suite} does not call assemble");
    }

    let (mut dirs, mut builds) = (vec![src.clone()], Vec::new());
    while let Some(dir) = dirs.pop() {
        for path in std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path()) {
            let name = path.strip_prefix(&src).unwrap().to_str().unwrap().to_owned();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            // Compiled for tests alone.
            if name.contains("tests") || name == "proof/probe/toy.rs" || !name.ends_with(".rs") {
                continue;
            }
            let code = code_of(&std::fs::read_to_string(&path).unwrap());
            let shipped = code.split("#[cfg(test)]\nmod tests {").next().unwrap();
            if shipped.contains("::builder") || words(shipped).any(|(_, w)| ["PipelineBuilder", "run_once"].contains(&w)) {
                builds.push(name);
            }
        }
    }
    assert_eq!(builds, ["run/assemble.rs"]);
}

// @spec NC-GYM-CARD-PROOF-269
#[test]
fn a_pipeline_built_in_another_way_is_seen_under_any_name() {
    let clean = "// Pipeline::builder\nuse crate::run::assemble;\nuse nanocrick::{NcError, Pipeline};\nuse nc_dst::scenario::{outputs, BASE};\nfn f(pipeline: Pipeline) {\n    pipeline.run();\n}\n";
    assert_eq!(other_ways(clean), Vec::<String>::new());
    for other in [
        "fn g() {\n    let _ = nanocrick::Pipeline::builder;\n}",
        "fn g() {\n    use nanocrick::Pipeline as Line;\n    let _ = Line::builder;\n}",
        "fn g() {\n    let _ = Pipeline::builder;\n}",
        "type Line = Pipeline;\nfn g() {\n    let _ = Line::builder;\n}",
        "use nanocrick as n;",
        "use nanocrick::{self as n};",
        "extern crate nanocrick as n;",
        "use nanocrick::*;",
        "use nanocrick::PipelineBuilder as B;",
        "use nc_core::Pipeline as Line;",
        "use nc_dst::scenario as s;",
        "use nc_dst::scenario::{outputs, pipeline as p};",
        "use nc_dst::scenario::run_once as go;",
        "use nc_dst::case::run_case;",
        "use ::nc_dst::scenario::baseline;",
        "fn g() {\n    nc_dst::scenario::pipeline(w, s, c, None);\n}",
    ] {
        assert!(!other_ways(&format!("{clean}{other}\n")).is_empty(), "{other}");
    }
}

// @spec NC-GYM-CARD-PROOF-270
#[test]
fn a_restart_never_has_the_partition_of_the_run_before_it_and_every_other_one_occurs() {
    for before in PARTITIONS {
        let after: BTreeSet<&[usize]> = (0..12).map(|n| restart_partition(before, n)).collect();
        let others: BTreeSet<&[usize]> = PARTITIONS.into_iter().filter(|p| *p != before).collect();
        assert_eq!(after, others, "after {before:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-270
#[test]
fn the_runs_of_a_crash_a_tear_and_a_flip_change_partition_at_the_restart() {
    let all = fault_cases("short", short_reference(), Scale::Release);
    let some = |wanted: fn(&CaseKind) -> bool| all.iter().find(|c| wanted(&c.kind)).unwrap();
    for case in [
        some(|k| matches!(k, CaseKind::Crash { from: 0, op: 30 })),
        some(|k| matches!(k, CaseKind::Crash { from: 1, op: 3 })),
        some(|k| matches!(k, CaseKind::TornWrite { .. })),
        some(|k| matches!(k, CaseKind::TornHeader { .. })),
        some(|k| matches!(k, CaseKind::Flip { row: FlipRow::Newer, .. })),
    ] {
        let result = run_case(short(), short_reference(), case, HANG_LIMIT);
        assert!(result.partitions.len() >= 2, "{}: {:?}", case.id, result.partitions);
        assert!(result.partitions.windows(2).all(|p| p[0] != p[1]), "{}: {:?}", case.id, result.partitions);
    }
}

// @spec NC-GYM-CARD-PROOF-271, NC-GYM-CARD-PROOF-296
#[test]
fn a_run_that_finishes_with_one_other_byte_in_egress_dlq_or_export_fails_its_case() {
    assert_eq!(finish_checks(&good()).failures(), Vec::<String>::new());
    let alter: [fn(&mut Outputs); 6] = [
        |o| o.egress[255] ^= 1,
        |o| o.dlq[0] ^= 1,
        |o| o.export[100] ^= 1,
        |o| o.egress.truncate(128),
        |o| o.dlq.extend([2; 128]),
        |o| o.export.clear(),
    ];
    for (n, alter) in alter.into_iter().enumerate() {
        let mut observed = good();
        alter(&mut observed.outputs);
        let result = finish_checks(&observed);
        assert_eq!(broken(&result), [OUTPUTS], "alteration {n}");
        assert!(!result.passed());
    }
}

// @spec NC-GYM-CARD-PROOF-487
#[test]
fn a_restart_that_errs_panics_or_stops_before_the_end_of_the_stream_fails_and_its_outputs_do_not_count_as_compared() {
    for ending in [
        Ending::Failed(NcError::new("NC-E-IO", "made")),
        Ending::Failed(NcError::new("NC-E-SAVEPOINT-INVALID", "made")),
        Ending::Panicked("made".into()),
        returned(StopReason::EndOfInput),
        returned(StopReason::StopAtEpoch(9)),
    ] {
        let result = finish_checks(&Observed { ending: ending.clone(), ..good() });
        assert_eq!(broken(&result), [FINISHES], "{ending:?}");
        assert_eq!((check(&result, OUTPUTS), check(&result, INVARIANTS)), (None, None), "{ending:?}");
        assert!(!result.passed());
    }
}

// @spec NC-GYM-CARD-PROOF-272
#[test]
fn a_restart_positioned_one_record_off_the_survivor_or_never_positioned_fails() {
    for (seek, holds) in [(Some(40), true), (Some(39), false), (Some(41), false), (Some(0), false), (None, false)] {
        let mut result = CaseResult::new("made", &[RESUME]);
        judge_resume(Some(40), &Observed { last_seek: seek, ..good() }, &mut result);
        assert_eq!(check(&result, RESUME).map(|c| c.holds), Some(holds), "{seek:?}");
        assert_eq!(result.passed(), holds);
    }
    // A survivor past the end of the barrier list is no offset, also not that of a source that was never positioned.
    for seek in [None, Some(0)] {
        let mut result = CaseResult::new("made", &[RESUME]);
        judge_resume(None, &Observed { last_seek: seek, ..good() }, &mut result);
        assert_eq!(broken(&result), [RESUME]);
    }
}

/// Whether epoch `g` was installed, told from the log alone: a rename onto an image, or a header page written in
/// place, installs the next epoch.
fn installed(log: &[OpEntry]) -> u64 {
    log.iter().filter(|o| matches!(o.method, Method::Rename(_)) || is_header_in_place(o)).count() as u64
}

fn is_tmp(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "tmp")
}

fn is_header_in_place(op: &OpEntry) -> bool {
    op.method == Method::WriteAt && op.offset == 0 && !is_tmp(&op.path)
}

// @spec NC-GYM-CARD-PROOF-486
#[test]
fn the_survivor_of_a_crash_after_each_operation_is_the_last_epoch_the_log_shows_installed() {
    let Baseline { log, restore_ops, timeline, .. } = &short_reference().baseline;
    assert_eq!(timeline.epochs.len(), 9);
    for end in 1..=log.len() {
        let crashed = &log[..end];
        let seen_restore = (end as u64 > *restore_ops).then_some(*restore_ops);
        let survivor = predicted_survivor(crashed, seen_restore, None, 0, timeline).unwrap();
        assert_eq!(survivor, installed(crashed), "after operation {}: {:?}", end - 1, crashed.last());
    }
}

// @spec NC-GYM-CARD-PROOF-486
#[test]
fn the_survivor_of_a_torn_header_follows_from_the_bytes_of_the_old_and_the_new_one() {
    let Baseline { log, restore_ops, timeline, .. } = &short_reference().baseline;
    let headers = log.iter().filter(|o| is_header_in_place(o));
    for (g, op) in (3u64..).zip(headers) {
        let (old, new) = (&timeline.epochs[g as usize - 3].header, &timeline.epochs[g as usize - 1].header);
        for cut in (0..=128).chain([2048, 4095]) {
            let mut page = *old;
            let n = cut.min(128) as usize;
            page[..n].copy_from_slice(&new[..n]);
            let expected = if page == *new { g } else { g - 1 };
            let found = predicted_survivor(&log[..=op.index as usize], Some(*restore_ops), Some(cut), 0, timeline).unwrap();
            assert_eq!(found, expected, "epoch {g} torn at {cut}");
        }
    }
    // A creation commit tears its temporary file, at every length.
    let creations = log.iter().filter(|o| o.method == Method::WriteAt && o.offset == 0 && is_tmp(&o.path));
    for (g, op) in (1u64..).zip(creations) {
        for cut in [0, 1, 127, 128, 4095] {
            assert_eq!(predicted_survivor(&log[..=op.index as usize], Some(*restore_ops), Some(cut), 0, timeline).unwrap(), g - 1);
        }
    }
}

// The logs are those of real restarts. From epoch 1 the first commit creates the second image; from epoch 5 it replaces
// the image of epoch 4 through a temporary file. Either way it installs its epoch with the rename, and a tear of any of
// its writes leaves the epoch the run started from. The commits after it write in place, over the header two epochs back.
// @spec NC-GYM-CARD-PROOF-486
#[test]
fn the_survivor_in_a_restarted_run_counts_from_the_epoch_it_started_at() {
    let timeline = &short_reference().baseline.timeline;
    for from in [1u64, 5] {
        let world = SimWorld::new();
        let setup = RunSetup::new(short(), &[3]);
        runner::run(&world, &RunSetup { stop_at: Some(timeline.epochs[from as usize - 1].epoch_id), ..setup });
        let run = runner::run(&world, &setup);
        assert!(matches!(run.ending, Ending::Returned(_)), "{:?}", run.ending);
        let (log, restore_ops) = (&run.obs.log, run.obs.restore_ops.unwrap());
        let survivor = |end: usize, written| predicted_survivor(&log[..end], (end as u64 > restore_ops).then_some(restore_ops), written, from, timeline).unwrap();

        let renames: Vec<usize> = (0..log.len()).filter(|&i| matches!(log[i].method, Method::Rename(_))).collect();
        let [rename] = renames[..] else { panic!("from epoch {from}: renames at {renames:?}") };
        for end in 1..=log.len() {
            assert_eq!(survivor(end, None), from + installed(&log[..end]), "from epoch {from}, after operation {}: {:?}", end - 1, log[end - 1]);
        }
        assert_eq!((survivor(rename, None), survivor(rename + 1, None), survivor(log.len(), None)), (from, from + 1, 9));

        let writes: Vec<usize> = (0..rename).filter(|&i| log[i].method == Method::WriteAt).collect();
        assert!(writes.iter().all(|&i| is_tmp(&log[i].path)) && writes.iter().any(|&i| log[i].offset == 0), "from epoch {from}: {writes:?}");
        for i in writes {
            for cut in [0, 1, 127, 128, log[i].length - 1] {
                assert_eq!(survivor(i + 1, Some(cut)), from, "from epoch {from}, write {i} torn at {cut}");
            }
        }
        let headers: Vec<usize> = (0..log.len()).filter(|&i| is_header_in_place(&log[i])).collect();
        assert_eq!(headers.len() as u64, 9 - from - 1);
        for (g, i) in (from + 2..).zip(headers) {
            let (old, new) = (&timeline.epochs[g as usize - 3].header, &timeline.epochs[g as usize - 1].header);
            for cut in (0..=128).chain([4095]) {
                let kept = cut.min(128) as usize;
                let expected = if old[kept..] == new[kept..] { g } else { g - 1 };
                assert_eq!(survivor(i + 1, Some(cut)), expected, "from epoch {from}, epoch {g} torn at {cut}");
            }
            // The headers of real neighbours differ up to their checksums, so they do not tell whose header stood there.
            // With one that differs from the new header in its first byte alone, one byte of the write installs it.
            let mut near = timeline.clone();
            near.epochs[g as usize - 3].header = *new;
            near.epochs[g as usize - 3].header[0] ^= 1;
            let torn = |cut| predicted_survivor(&log[..=i], Some(restore_ops), Some(cut), from, &near).unwrap();
            assert_eq!((torn(0), torn(1)), (g - 1, g), "from epoch {from}, epoch {g}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-488
#[test]
fn every_storage_operation_of_a_run_names_the_pair_at_sim_sp_or_its_directory() {
    let world = SimWorld::new();
    let run = runner::run(&world, &RunSetup::new(short(), &[3]));
    assert!(matches!(run.ending, Ending::Returned(_)), "{:?}", run.ending);
    let paths: BTreeSet<PathBuf> = run.obs.log.iter().map(|o| o.path.clone()).collect();
    let expected = ["/sim", "/sim/sp.a", "/sim/sp.a.tmp", "/sim/sp.b", "/sim/sp.b.tmp"].map(PathBuf::from);
    assert_eq!(paths, BTreeSet::from(expected));
    assert!(world.file(Path::new("/sim/sp.a")).is_some() && world.file(Path::new("/sim/sp.b")).is_some());
}

// @spec NC-GYM-CARD-PROOF-489
#[test]
fn a_run_without_faults_that_lacks_egress_an_image_a_creation_or_a_commit_in_place_is_named_for_it() {
    let whole = &short_reference().baseline;
    assert_eq!(baseline_gaps(whole), Vec::<String>::new());
    let lacking: [(&str, fn(&mut Baseline)); 5] = [
        ("egress", |b| b.outputs.egress.clear()),
        ("image", |b| b.outputs.export.clear()),
        ("creation", |b| b.log.retain(|o| !matches!(o.method, Method::Rename(_)) && !is_tmp(&o.path))),
        // One of the two is not enough.
        ("creation", |b| {
            let first = b.log.iter().position(|o| matches!(o.method, Method::Rename(_))).unwrap();
            b.log.remove(first);
        }),
        ("in place", |b| b.log.retain(|o| !is_header_in_place(o))),
    ];
    for (what, take) in lacking {
        let mut baseline = whole.clone();
        take(&mut baseline);
        let gaps = baseline_gaps(&baseline);
        assert!(gaps.len() == 1 && gaps[0].contains(what), "without {what}: {gaps:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-273
#[test]
fn a_log_whose_header_is_written_before_the_data_is_synced_fails_the_commit_order() {
    let log = &short_reference().baseline.log;
    let mut result = CaseResult::new("made", &[ORDER]);
    judge_order(log, &mut result);
    assert!(result.passed(), "{:?}", result.failures());

    let header = log.iter().position(is_header_in_place).unwrap();
    let sync = log[..header].iter().rposition(|o| o.method == Method::SyncData).unwrap();
    let mut wrong = log.clone();
    wrong.remove(sync);
    judge_order(&wrong, &mut result);
    assert_eq!(broken(&result), [ORDER]);
    // A later good log does not clear it.
    judge_order(log, &mut result);
    assert_eq!(broken(&result), [ORDER]);
}

// @spec NC-GYM-CARD-PROOF-274
#[test]
fn a_violated_invariant_on_the_final_image_fails_the_case_and_so_does_an_image_that_was_never_checked() {
    let violation = Violation { invariant: Invariant::V(3), epoch_id: 9, slot: 4, field: "posted", expected: "1".into(), found: "2".into() };
    let violated = Observed { checked: Some(CheckReport { violations: vec![violation], ..no_violation() }), ..good() };
    let result = finish_checks(&violated);
    assert_eq!(broken(&result), [INVARIANTS]);
    assert!(result.failures().iter().any(|f| f.contains("V3") && f.contains("slot 4")), "{:?}", result.failures());

    for checked in [None, Some(CheckReport { evaluated: vec![], ..no_violation() })] {
        assert!(!finish_checks(&Observed { checked, ..good() }).passed());
    }
}

// @spec NC-GYM-CARD-PROOF-274
#[test]
fn the_final_image_of_short_is_checked_against_the_one_before_it_and_a_cut_egress_is_found() {
    let world = SimWorld::new();
    runner::run(&world, &RunSetup::new(short(), &[3]));
    let files = || [world.file(Path::new("/sim/sp.a")), world.file(Path::new("/sim/sp.b"))];
    let egress = &short_reference().baseline.outputs.egress;
    let clean = judge::check_final(short(), files(), egress).unwrap();
    assert_eq!((clean.violations.len(), clean.skipped.len()), (0, 0), "{clean:?}");
    assert!(clean.evaluated.contains(&Invariant::V(18)) && clean.evaluated.contains(&Invariant::V(17)));
    // Egress that the image counts and that is not there.
    let cut = judge::check_final(short(), files(), &egress[..egress.len() - 128]).unwrap();
    assert!(!cut.violations.is_empty());
    assert!(judge::check_final(short(), [None, None], egress).is_none());
}

// @spec NC-GYM-CARD-PROOF-275
#[test]
fn a_run_that_exceeds_its_limit_is_a_hang_and_fails_and_the_limit_is_that_of_the_simulator() {
    assert_eq!(RunSetup::new(short(), &[3]).limit, HANG_LIMIT);
    let stall = StallPlan { sink: SinkKind::Egress, record: 0, length: 1 };
    assert_eq!(RunSetup::stalled(short(), &[3], stall).limit, HANG_LIMIT);

    let run = runner::run(&SimWorld::new(), &RunSetup { limit: Duration::ZERO, ..RunSetup::new(short(), &[3]) });
    assert!(matches!(run.ending, Ending::Hung), "{:?}", run.ending);
    let result = finish_checks(&Observed { ending: Ending::Hung, ..good() });
    assert!(broken(&result).contains(&NO_HANG));
    let mut result = CaseResult::new("made", &[NO_HANG]);
    judge_ending(&Ending::Hung, &mut result);
    assert!(!result.passed());
    let mut refusal = CaseResult::new("made", &[NO_HANG, REFUSED, SINKS_KEPT]);
    judge_refusal(&outputs(), &Observed { ending: Ending::Hung, ..good() }, &mut refusal);
    assert!(broken(&refusal).contains(&NO_HANG));
}

// ---- The plans of a scale -------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-276, NC-GYM-CARD-PROOF-277, NC-GYM-CARD-PROOF-280, NC-GYM-CARD-PROOF-281
#[test]
fn crashes_tears_and_flips_run_over_short_then_hostile_short_then_golden_and_hostile() {
    let set = |scale| fault_streams(scale).into_iter().collect::<BTreeSet<_>>();
    assert_eq!(fault_streams(Scale::Fast), ["short"]);
    assert_eq!(set(Scale::Release), BTreeSet::from(["short", "hostile-short"]));
    assert_eq!(set(Scale::Long), BTreeSet::from(["short", "hostile-short", "golden", "hostile"]));
}

// @spec NC-GYM-CARD-PROOF-278, NC-GYM-CARD-PROOF-279, NC-GYM-CARD-PROOF-280
#[test]
fn stalls_run_over_dense_hostile_in_three_partitions_then_in_four_then_over_hostile_too() {
    let of = |scale| stall_streams(scale).into_iter().map(|(s, p)| (s, p.into_iter().collect::<BTreeSet<_>>())).collect::<BTreeMap<_, _>>();
    let three: BTreeSet<&[usize]> = BTreeSet::from([&[3][..], &[2, 1], &[1, 1, 1]]);
    let four: BTreeSet<&[usize]> = PARTITIONS.into_iter().collect();
    assert_eq!(of(Scale::Fast), BTreeMap::from([("dense-hostile", three)]));
    assert_eq!(of(Scale::Release), BTreeMap::from([("dense-hostile", four.clone())]));
    let long = of(Scale::Long);
    assert_eq!(long.keys().copied().collect::<Vec<_>>(), ["dense-hostile", "hostile"]);
    assert_eq!((&long["dense-hostile"], &long["hostile"]), (&four, &four));
}

fn planned(scale: Scale) -> Vec<Case> {
    fault_cases("short", short_reference(), scale)
}

// @spec NC-GYM-CARD-PROOF-282
#[test]
fn a_crash_is_planned_after_every_operation_of_the_log_reads_and_opens_included() {
    let log = &short_reference().baseline.log;
    assert!(log.iter().any(|o| o.method == Method::Open(Mode::Read)) && log.iter().any(|o| o.method == Method::Exists));
    for scale in SCALES {
        let ops: Vec<u64> = planned(scale).iter().filter_map(|c| if let CaseKind::Crash { from: 0, op } = c.kind { Some(op) } else { None }).collect();
        assert_eq!(ops, (0..log.len() as u64).collect::<Vec<_>>(), "{scale:?}");
    }
}

// The restore of one image takes 6 storage calls and that of two takes 8; the first commit after it, a creation or a
// replacement, takes 9 (`proof-design.md` §5.3).
// @spec NC-GYM-CARD-PROOF-283
#[test]
fn restarted_runs_crash_after_each_operation_of_the_restore_and_of_the_first_commit_from_release_on() {
    assert_eq!(short_reference().restarts, [(1, 15), (5, 17)]);
    for scale in SCALES {
        let mut ops: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for case in planned(scale) {
            match case.kind {
                CaseKind::Crash { from, op } if from > 0 => ops.entry(from).or_default().push(op),
                _ => {}
            }
        }
        if scale == Scale::Fast {
            assert!(ops.is_empty());
        } else {
            assert_eq!(ops, BTreeMap::from([(1, (0..15).collect()), (5, (0..17).collect())]), "{scale:?}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-284
#[test]
fn every_write_of_the_log_is_torn_at_one_byte_at_half_and_one_byte_short() {
    let writes = short_reference().baseline.log.iter().filter(|o| o.method == Method::WriteAt);
    let expected: BTreeSet<(u64, u64)> = writes.flat_map(|o| [1, o.length / 2, o.length - 1].map(|at| (o.index, at))).collect();
    assert!(expected.len() >= 3 * 9);
    for scale in SCALES {
        let found: Vec<(u64, u64)> = planned(scale).iter().filter_map(|c| if let CaseKind::TornWrite { op, at } = c.kind { Some((op, at)) } else { None }).collect();
        assert_eq!((found.len(), found.into_iter().collect::<BTreeSet<_>>()), (expected.len(), expected.clone()), "{scale:?}");
    }
}

fn torn_headers(scale: Scale) -> BTreeMap<u64, BTreeSet<u64>> {
    let mut lengths: BTreeMap<u64, BTreeSet<u64>> = BTreeMap::new();
    for case in planned(scale) {
        if let CaseKind::TornHeader { op, at } = case.kind {
            assert!(lengths.entry(op).or_default().insert(at), "{} twice", case.id);
        }
    }
    lengths
}

// @spec NC-GYM-CARD-PROOF-285
#[test]
fn the_torn_headers_are_one_of_a_creation_and_those_of_two_consecutive_commits_in_place_to_both_files() {
    let log = &short_reference().baseline.log;
    let in_place: Vec<u64> = log.iter().filter(|o| is_header_in_place(o)).map(|o| o.index).collect();
    for scale in SCALES {
        let ops: Vec<&OpEntry> = torn_headers(scale).keys().map(|&op| &log[op as usize]).collect();
        assert_eq!(ops.len(), 3, "{scale:?}");
        assert!(ops.iter().all(|o| o.method == Method::WriteAt && o.offset == 0 && o.length == 4096));
        assert!(is_tmp(&ops[0].path) && !is_tmp(&ops[1].path) && !is_tmp(&ops[2].path));
        assert_ne!(ops[1].path, ops[2].path);
        // The creation is that of epoch 2: a torn one then has an epoch to fall back to.
        let created = log.iter().filter(|o| o.method == Method::WriteAt && o.offset == 0 && is_tmp(&o.path));
        assert_eq!(created.map(|o| o.index).nth(1), Some(ops[0].index));
        let at = in_place.iter().position(|&i| i == ops[1].index).unwrap();
        assert_eq!(in_place[at + 1], ops[2].index);
    }
}

// @spec NC-GYM-CARD-PROOF-286, NC-GYM-CARD-PROOF-287
#[test]
fn a_header_is_torn_at_every_eighth_length_at_fast_and_at_every_length_from_release_on() {
    let eighth: BTreeSet<u64> = (0..=16).map(|n| 8 * n).chain([4095]).collect();
    let every: BTreeSet<u64> = (0..=128).chain([4095]).collect();
    assert!(torn_headers(Scale::Fast).values().all(|l| *l == eighth));
    for scale in [Scale::Release, Scale::Long] {
        assert!(torn_headers(scale).values().all(|l| *l == every));
    }
}

// @spec NC-GYM-CARD-PROOF-292, NC-GYM-CARD-PROOF-490
#[test]
fn each_region_and_row_gets_one_four_or_sixteen_seeded_bits() {
    for (scale, bits) in [(Scale::Fast, 1), (Scale::Release, 4), (Scale::Long, 16)] {
        let cases = planned(scale);
        for row in FlipRow::ALL {
            for region in Region::ALL {
                let picks: Vec<u64> = cases.iter().filter_map(|c| match c.kind { CaseKind::Flip { row: r, region: g, pick } if (r, g) == (row, region) => Some(pick), _ => None }).collect();
                assert_eq!((picks.len(), picks.iter().collect::<BTreeSet<_>>().len()), (bits, bits), "{scale:?} {row:?} {region:?}");
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-491
#[test]
fn every_flip_is_made_after_the_middle_epoch_rounded_up_and_the_only_image_is_the_newer_one_with_the_older_removed() {
    assert_eq!([9, 4, 32, 33].map(middle), [5, 2, 16, 17]);
    let world = stopped_after(5);
    let before = images(&world);
    let removed = remove_older(&world).unwrap();
    assert_eq!(validate_bytes(&before[&removed]).unwrap().epoch_id, short_reference().baseline.timeline.epochs[3].epoch_id);
    let left = images(&world);
    assert!(left.len() == 1 && left.iter().all(|(path, bytes)| *path != removed && before[path] == *bytes));
    assert_eq!(remove_older(&world), None, "one image has no older one");
    // The image left counts records, so a refusal has something to leave alone.
    assert!(short_reference().baseline.timeline.epochs[4].egress > 0 && short_reference().baseline.timeline.epochs[0].egress == 0);
    assert_eq!(FlipRow::ALL.map(|row| row.restores(5)), [Some(5), Some(4), None, None]);
}

// @spec NC-GYM-CARD-PROOF-457
#[test]
fn a_larger_scale_plans_every_case_of_the_smaller_ones_under_the_same_unique_id() {
    let mut smaller: BTreeMap<String, CaseKind> = BTreeMap::new();
    for scale in SCALES {
        let cases = planned(scale);
        let by_id: BTreeMap<String, CaseKind> = cases.iter().map(|c| (c.id.clone(), c.kind)).collect();
        assert_eq!(by_id.len(), cases.len(), "ids are unique at {scale:?}");
        assert!(smaller.iter().all(|(id, kind)| by_id.get(id) == Some(kind)), "{scale:?}");
        smaller = by_id;
    }
}

// ---- Bit flips ------------------------------------------------------------------------------------

/// A world stopped after position `stop` of `short`.
fn stopped_after(stop: u64) -> SimWorld {
    let world = SimWorld::new();
    let epoch_id = short_reference().baseline.timeline.epochs[stop as usize - 1].epoch_id;
    let run = runner::run(&world, &RunSetup { stop_at: Some(epoch_id), ..RunSetup::new(short(), &[3]) });
    assert!(matches!(&run.ending, Ending::Returned(r) if r.stop == StopReason::StopAtEpoch(epoch_id)), "{:?}", run.ending);
    world
}

const IMAGES: [&str; 2] = ["/sim/sp.a", "/sim/sp.b"];

fn images(world: &SimWorld) -> BTreeMap<PathBuf, Vec<u8>> {
    IMAGES.iter().filter_map(|p| Some((PathBuf::from(p), world.file(Path::new(p))?))).collect()
}

// @spec NC-GYM-CARD-PROOF-292, NC-GYM-CARD-PROOF-300
#[test]
fn a_flip_changes_one_bit_of_its_region_in_each_image_its_row_names_and_validation_rejects_the_image() {
    let slots = short().constants.slot_count();
    for row in FlipRow::ALL {
        let stop = middle(9);
        for region in Region::ALL {
            for pick in [0, 1, 0xDEAD_BEEF_0123_4567] {
                let world = stopped_after(stop);
                if row == FlipRow::Only {
                    remove_older(&world);
                }
                let before = images(&world);
                assert_eq!(before.len(), if row == FlipRow::Only { 1 } else { 2 });
                let flipped = flip(&world, row, region, pick, slots);
                let epochs: BTreeSet<u64> = flipped.iter().map(|f| f.epoch_id).collect();
                let expected = match row {
                    FlipRow::Older => BTreeSet::from([4]),
                    FlipRow::Newer | FlipRow::Only => BTreeSet::from([5]),
                    FlipRow::Both => BTreeSet::from([4, 5]),
                };
                assert_eq!(epochs, expected, "{row:?} {region:?}");
                for (path, after) in images(&world) {
                    let changed: Vec<usize> = (0..after.len()).filter(|&i| after[i] != before[&path][i]).collect();
                    if flipped.iter().any(|f| f.path == path) {
                        let [at] = changed[..] else { panic!("{row:?} {region:?}: {changed:?}") };
                        assert_eq!((after[at] ^ before[&path][at]).count_ones(), 1);
                        assert!(region.range(slots).contains(&at), "{region:?}: byte {at}");
                        assert!(validate_bytes(&after).is_err(), "{row:?} {region:?}: byte {at} flipped and accepted");
                    } else {
                        assert!(changed.is_empty());
                    }
                }
            }
        }
    }
    assert_eq!(Region::TrailerTail.range(slots).end as u64, file_size(slots));
}

// @spec NC-GYM-CARD-PROOF-299
#[test]
fn a_flip_without_an_image_to_flip_does_not_count_as_landed() {
    let slots = short().constants.slot_count();
    assert!(flip(&SimWorld::new(), FlipRow::Only, Region::Slots, 0, slots).is_empty());
    assert!(flip(&stopped_after(1), FlipRow::Both, Region::Slots, 0, slots).len() < 2);
}

// @spec NC-GYM-CARD-PROOF-300
#[test]
fn an_image_that_validation_accepts_after_the_flip_fails_the_case() {
    let image = &short_reference().baseline.outputs.export;
    let mut accepted = CaseResult::new("made", &[FLIP_REJECTED]);
    judge_flipped(image, &mut accepted);
    assert_eq!(broken(&accepted), [FLIP_REJECTED]);
    let mut damaged = image.clone();
    damaged[5000] ^= 4;
    let mut rejected = CaseResult::new("made", &[FLIP_REJECTED]);
    judge_flipped(&damaged, &mut rejected);
    assert!(rejected.passed());
}

/// Runs every flip of a row at scale fast.
fn flips(row: FlipRow) -> Vec<CaseResult> {
    let cases: Vec<Case> = planned(Scale::Fast).into_iter().filter(|c| matches!(c.kind, CaseKind::Flip { row: r, .. } if r == row)).collect();
    assert_eq!(cases.len(), 6);
    cases.iter().map(|c| run_case(short(), short_reference(), c, HANG_LIMIT)).collect()
}

fn made_checks(result: &CaseResult, names: &[&str]) {
    for name in names {
        assert!(check(result, name).is_some_and(|c| c.holds), "{}: {name}: {:?}", result.id, result.checks);
        assert!(result.required.contains(name), "{}: {name} is not required", result.id);
    }
}

// @spec NC-GYM-CARD-PROOF-288, NC-GYM-CARD-PROOF-289
#[test]
fn a_flip_in_one_of_two_images_is_survived_from_the_other_with_the_outputs_of_a_run_without_faults() {
    for row in [FlipRow::Older, FlipRow::Newer] {
        for result in flips(row) {
            assert_eq!(result.failures(), Vec::<String>::new());
            made_checks(&result, &[FINISHES, OUTPUTS, RESUME, ORDER, INVARIANTS, NO_HANG, FLIP_REJECTED]);
            assert_eq!((result.resumed, result.fresh), (1, 0));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-290, NC-GYM-CARD-PROOF-291
#[test]
fn a_flip_in_every_valid_image_is_refused_and_leaves_both_sinks_as_they_were() {
    for row in [FlipRow::Both, FlipRow::Only] {
        for result in flips(row) {
            assert_eq!(result.failures(), Vec::<String>::new());
            made_checks(&result, &[REFUSED, SINKS_KEPT, NO_HANG, FLIP_REJECTED]);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-290, NC-GYM-CARD-PROOF-291
#[test]
fn a_restart_that_succeeds_on_damage_refuses_for_another_reason_or_touches_a_sink_fails() {
    let judged = |ending: Ending, outputs: Outputs| {
        let mut result = CaseResult::new("made", &[NO_HANG, REFUSED, SINKS_KEPT]);
        judge_refusal(&self::outputs(), &Observed { ending, last_seek: None, outputs, checked: None }, &mut result);
        result
    };
    let invalid = || Ending::Failed(NcError::new("NC-E-SAVEPOINT-INVALID", "made"));
    assert!(judged(invalid(), outputs()).passed());
    for ending in [returned(StopReason::EndOfStream), Ending::Failed(NcError::new("NC-E-SINK-SHORT", "made")), Ending::Panicked("made".into())] {
        let result = judged(ending, outputs());
        assert_eq!(broken(&result), [REFUSED]);
        assert!(!result.passed());
    }
    assert_eq!(broken(&judged(invalid(), Outputs { egress: vec![1; 128], ..outputs() })), [SINKS_KEPT]);
    assert_eq!(broken(&judged(invalid(), Outputs { dlq: vec![], ..outputs() })), [SINKS_KEPT]);
    // In a sink that held no record a refusal that empties it would not show.
    for left in [Outputs { dlq: vec![], ..outputs() }, Outputs { egress: vec![], ..outputs() }, Outputs { dlq: vec![1; 127], ..outputs() }] {
        let mut result = CaseResult::new("made", &[NO_HANG, REFUSED, SINKS_KEPT]);
        judge_refusal(&left, &Observed { ending: invalid(), last_seek: None, outputs: left.clone(), checked: None }, &mut result);
        assert_eq!(broken(&result), [SINKS_KEPT]);
    }
}

// @spec NC-GYM-CARD-PROOF-293, NC-GYM-CARD-PROOF-492
#[test]
fn a_command_that_ends_otherwise_than_its_row_requires_fails() {
    let judged = |row, exit, digest, stderr: &str| {
        let mut result = CaseResult::new("made", &[COMMAND]);
        judge_command(row, &[7; 32], &CommandSeen { exit, digest, stderr: stderr.into() }, &mut result);
        result.passed()
    };
    let invalid = "NC-E-SAVEPOINT-INVALID: no valid savepoint";
    for row in [FlipRow::Older, FlipRow::Newer] {
        assert!(judged(row, Some(0), Some([7; 32]), ""));
        assert!(!judged(row, Some(0), Some([8; 32]), ""));
        assert!(!judged(row, Some(0), None, ""));
        assert!(!judged(row, Some(1), Some([7; 32]), ""));
        assert!(!judged(row, Some(65), None, invalid));
        assert!(!judged(row, None, Some([7; 32]), ""));
    }
    for row in [FlipRow::Both, FlipRow::Only] {
        assert!(judged(row, Some(65), None, invalid));
        assert!(!judged(row, Some(65), None, "CARD-E-IMAGE-FOREIGN: made"));
        assert!(!judged(row, Some(0), Some([7; 32]), ""));
        assert!(!judged(row, None, None, invalid));
    }
}

// @spec NC-GYM-CARD-PROOF-293, NC-GYM-CARD-PROOF-492
#[test]
fn card_year_run_finishes_after_a_flip_in_one_image_and_refuses_when_no_valid_one_is_left() {
    let context = context("run-directory", Scale::Fast);
    for row in FlipRow::ALL {
        let result = run_directory_case(&context, short(), short_reference(), row, HANG_LIMIT);
        assert_eq!(result.failures(), Vec::<String>::new());
        made_checks(&result, &[COMMAND]);
    }
}

// ---- Stalls ---------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-294, NC-GYM-CARD-PROOF-494
#[test]
fn a_stall_begins_at_the_push_that_carries_its_record_and_at_no_other() {
    // The third push carries records 3 to 6; the second is empty.
    for (record, begins_at) in [(0, 1), (2, 1), (3, 3), (5, 3), (6, 3), (7, 4), (8, 0)] {
        let world = SimWorld::new();
        // An exhausted source ends the stall at once.
        let _source = SimSource::new(&world, Arc::from([]));
        let seen = Arc::new(Mutex::new(None));
        let mut sink = StallSink::new(&world, SinkKind::Dlq, Some(StallPlan { sink: SinkKind::Dlq, record, length: 64 }), seen.clone());
        let mut began = 0;
        for (n, records) in [3, 0, 4, 1].into_iter().enumerate() {
            sink.push(&vec![WireRecord::zeroed(); records]).unwrap();
            if began == 0 && seen.lock().unwrap().is_some() {
                began = n + 1;
            }
        }
        assert_eq!(began, begins_at, "record {record}");
        assert_eq!(world.lock().dlq.len(), 8, "every record is still written");
        if began > 0 {
            assert_eq!(*seen.lock().unwrap(), Some(StallSeen { handed_out: 0, end: StallEnd::Exhausted }));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-294
#[test]
fn a_plan_for_the_other_sink_never_stalls_this_one() {
    let world = SimWorld::new();
    let _source = SimSource::new(&world, Arc::from([]));
    let seen = Arc::new(Mutex::new(None));
    let mut sink = StallSink::new(&world, SinkKind::Egress, Some(StallPlan { sink: SinkKind::Dlq, record: 0, length: 1 }), seen.clone());
    sink.push(&[WireRecord::zeroed(); 2]).unwrap();
    assert!(seen.lock().unwrap().is_none());
    assert_eq!(world.lock().egress.len(), 2);
}

// @spec NC-GYM-CARD-PROOF-295
#[test]
fn the_stalls_of_a_partition_are_every_combination_of_sink_length_and_first_middle_and_last_record() {
    assert_eq!([places(1), places(2), places(5), places(200)], [[0, 0, 0], [0, 1, 1], [0, 2, 4], [0, 100, 199]]);
    let mut baseline = short_reference().baseline.clone();
    baseline.outputs.egress = vec![0; 128 * 7];
    baseline.outputs.dlq = vec![0; 128 * 4];
    let cases = stall_cases("made", &baseline, &[2, 1]);
    let mut expected = BTreeSet::new();
    for (sink, records) in [("egress", [0, 3, 6]), ("dlq", [0, 2, 3])] {
        for length in [1, 64, 100_000] {
            expected.extend(records.map(|record| (sink, length, record)));
        }
    }
    let found: Vec<(&str, u64, u64)> = cases
        .iter()
        .map(|c| match c.kind {
            CaseKind::Stall { partition, stall } => {
                assert_eq!(partition, [2, 1]);
                (cases::sink_name(stall.sink), stall.length, stall.record)
            }
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!((found.len(), found.into_iter().collect::<BTreeSet<_>>()), (18, expected));
    assert_eq!(cases.iter().map(|c| &c.id).collect::<BTreeSet<_>>().len(), 18);
}

// @spec NC-GYM-CARD-PROOF-295, NC-GYM-CARD-PROOF-299
#[test]
fn a_sink_without_records_still_has_its_stalls_planned_so_that_they_fail_to_land() {
    let mut baseline = short_reference().baseline.clone();
    baseline.outputs.dlq.clear();
    assert_eq!(stall_cases("made", &baseline, &[3]).len(), 18);
}

// @spec NC-GYM-CARD-PROOF-493
#[test]
fn a_stalled_run_has_batches_of_one_record_and_rings_of_1024() {
    let stall = StallPlan { sink: SinkKind::Dlq, record: 3, length: 64 };
    let setup = RunSetup::stalled(short(), &[1, 1, 1], stall);
    assert_eq!((setup.partition, setup.batch, setup.ring, setup.stall, setup.stop_at), (&[1, 1, 1][..], Some(1), Some(1024), Some(stall), None));
}

// @spec NC-GYM-CARD-PROOF-296, NC-GYM-CARD-PROOF-297, NC-GYM-CARD-PROOF-298, NC-GYM-CARD-PROOF-494
#[test]
fn every_stall_over_a_stream_with_dead_letters_begins_ends_and_leaves_the_outputs_as_they_were() {
    let stream = short_with_dead_letters();
    let reference = cases::reference(&stream, HANG_LIMIT).unwrap();
    assert!(reference.baseline.outputs.dlq.len() >= 128 * 3);
    let results = sweep_stalls(&stream, &reference, &[&[3], &[2, 1]], in_turn);
    assert_eq!(results.len(), 36);
    assert_eq!(failures(&results), Vec::<String>::new());
    for result in &results {
        made_checks(result, &[FINISHES, OUTPUTS, ORDER, INVARIANTS, NO_HANG]);
        assert!(matches!(&result.faults[..], [(kind, true)] if kind.starts_with("stall ")), "{:?}", result.faults);
        assert_eq!(result.notes.len(), 1, "{}", result.id);
        assert!(result.notes[0].contains(&result.id));
        // One stage pulls nothing while its sink is held, so no stall there ends by its length.
        if result.partitions == [&[3][..]] {
            assert!(!result.notes[0].contains("by its length"), "{}", result.notes[0]);
        }
    }
    assert_eq!(results.iter().map(|r| &r.id).collect::<BTreeSet<_>>().len(), 36, "ids differ between partitions too");
}

// @spec NC-GYM-CARD-PROOF-494, NC-GYM-CARD-PROOF-299
#[test]
fn a_stall_at_a_record_the_sink_never_gets_has_not_landed_and_fails_its_case() {
    let stall = StallPlan { sink: SinkKind::Egress, record: 1 << 40, length: 1 };
    let case = Case { id: "short:stall:never".into(), kind: CaseKind::Stall { partition: &[3], stall } };
    let result = run_case(short(), short_reference(), &case, HANG_LIMIT);
    assert_eq!(result.faults, [("stall egress".to_owned(), false)]);
    assert!(!result.passed());
}

// @spec NC-GYM-CARD-PROOF-297
#[test]
fn the_line_of_a_stall_says_which_of_the_three_ways_it_ended() {
    let line = |end| stall_note("dense-hostile:stall:x", &StallSeen { handed_out: 77, end });
    let lines = [StallEnd::Ticks, StallEnd::Exhausted, StallEnd::Saturated].map(line);
    for (line, words) in lines.iter().zip(["by its length", "by the end of the input", "because the source stopped moving"]) {
        assert!(line.contains("dense-hostile:stall:x") && line.contains(words) && line.contains("77"), "{line}");
    }
}

/// A stall of each sink and length during which the source handed out just enough.
fn reaching_stalls(partition: &'static [usize]) -> Vec<(StallPlan, &'static [usize], StallSeen)> {
    let kinds = [SinkKind::Egress, SinkKind::Dlq].into_iter().flat_map(|sink| STALL_LENGTHS.map(|length| StallPlan { sink, record: 0, length }));
    kinds.map(|plan| (plan, partition, StallSeen { handed_out: plan.length.min(64), end: StallEnd::Ticks })).collect()
}

// @spec NC-GYM-CARD-PROOF-298, NC-GYM-CARD-PROOF-777
#[test]
fn each_sink_needs_a_stall_of_64_records_and_each_of_its_lengths_one_that_let_the_source_go_on_in_a_multi_stage_partition() {
    let whole = || reaching_stalls(&[2, 1]);
    assert!(stall_reach_gaps(&whole()).is_empty());
    // A length whose stalls held nothing back is not covered by the others.
    for n in 0..6 {
        let mut stalls = whole();
        stalls[n].2.handed_out = 0;
        let (one, plan) = (stall_reach_gaps(&stalls), stalls[n].0);
        assert!(one.len() == 1 && one[0].contains(cases::sink_name(plan.sink)) && one[0].contains(&format!("for [{}] records", plan.length)), "{one:?}");
        stalls[n].2.handed_out = 1;
        assert!(stall_reach_gaps(&stalls).is_empty());
    }
    // 64 have to be reached once for each sink.
    let mut stalls = whole();
    stalls[3..].iter_mut().for_each(|s| s.2.handed_out = s.2.handed_out.min(63));
    let one = stall_reach_gaps(&stalls);
    assert!(one.len() == 1 && one[0].contains("dlq") && one[0].contains("64 records handed out"), "{one:?}");
    // One stage does not count, however far the source ran.
    assert_eq!(stall_reach_gaps(&reaching_stalls(&[3])).len(), 8);
    assert_eq!(stall_reach_gaps(&[]).len(), 8);
}

// ---- Counting ---------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-299
#[test]
fn the_kinds_that_have_to_land_are_crashes_two_sorts_of_tears_24_flips_and_two_stalls() {
    let kinds: BTreeSet<String> = required_faults().into_iter().collect();
    assert_eq!(kinds.len(), 1 + 2 + 24 + 2);
    let crash = CaseKind::Crash { from: 0, op: 1 }.fault();
    // A crash in a restarted run is a crash; it is planned from `release` on only.
    assert_eq!(CaseKind::Crash { from: 5, op: 1 }.fault(), crash);
    let mut made = BTreeSet::from([crash, CaseKind::TornWrite { op: 1, at: 1 }.fault(), CaseKind::TornHeader { op: 1, at: 1 }.fault()]);
    for row in FlipRow::ALL {
        made.extend(Region::ALL.map(|region| CaseKind::Flip { row, region, pick: 0 }.fault()));
    }
    made.extend([SinkKind::Egress, SinkKind::Dlq].map(|sink| CaseKind::Stall { partition: &[3], stall: StallPlan { sink, record: 0, length: 1 } }.fault()));
    assert_eq!(made, kinds);
}

fn landed(kind: &str, landed: bool) -> CaseResult {
    CaseResult { faults: vec![(kind.to_owned(), landed)], ..CaseResult::default() }
}

// @spec NC-GYM-CARD-PROOF-299, NC-GYM-CARD-PROOF-358
#[test]
fn a_kind_that_was_never_planned_never_landed_or_landed_less_often_than_planned_is_a_gap() {
    let kinds = ["crash".to_owned(), "torn write".to_owned()];
    assert!(landed_gaps(&[landed("crash", true), landed("torn write", true)], &kinds).is_empty());
    for results in [
        vec![landed("crash", true)],
        vec![landed("crash", true), landed("torn write", false)],
        vec![landed("crash", true), landed("torn write", true), landed("torn write", false)],
    ] {
        let gaps = landed_gaps(&results, &kinds);
        assert!(gaps.len() == 1 && gaps[0].contains("torn write"), "{gaps:?}");
    }
    assert_eq!(landed_gaps(&[], &kinds).len(), 2);
}

// The rule of `proof-design.md` §1.3, for each check of both sweeps.
// @spec NC-GYM-CARD-PROOF-271, NC-GYM-CARD-PROOF-272, NC-GYM-CARD-PROOF-273, NC-GYM-CARD-PROOF-274, NC-GYM-CARD-PROOF-291
#[test]
fn a_case_that_leaves_out_one_of_its_checks_fails_though_nothing_it_checked_failed() {
    let all = [FINISHES, NO_HANG, OUTPUTS, RESUME, ORDER, INVARIANTS, REFUSED, SINKS_KEPT, FLIP_REJECTED, COMMAND, nc_gym_card::proof::power::SURVIVOR, nc_gym_card::proof::power::SHORT_OR_RIGHT];
    for skipped in all {
        let mut result = CaseResult::new("made", &all);
        for name in all.into_iter().filter(|n| *n != skipped) {
            result.check(name, true, || unreachable!("the detail of a check that held is not asked for"));
        }
        let failures = result.failures();
        assert!(failures.len() == 1 && failures[0].contains(skipped) && failures[0].contains("made"), "{failures:?}");
        assert!(!result.passed());
        result.check(skipped, true, String::new);
        assert!(result.passed());
    }
}

// @spec NC-GYM-CARD-PROOF-299, NC-GYM-CARD-PROOF-458
#[test]
fn the_report_counts_what_was_planned_what_landed_and_the_cases_that_evaluated_each_check_against_those_that_had_to() {
    let mut whole = CaseResult::new("a", &[OUTPUTS, RESUME]);
    whole.fault("crash", true);
    whole.check(OUTPUTS, true, String::new);
    // Twice in one case is one evaluation.
    whole.check(OUTPUTS, true, String::new);
    whole.check(RESUME, true, String::new);
    whole.check(NO_HANG, true, String::new);
    whole.resumed = 1;
    let mut partial = CaseResult::new("b", &[OUTPUTS, RESUME]);
    partial.fault("crash", false);
    partial.check(RESUME, false, || "wanted 4, found 5".into());
    partial.fresh = 1;
    let report = report(Suite::Sim, Scale::Fast, &[whole, partial], vec!["the sweep".into()]);
    assert_eq!((report.suite, report.scale), (Suite::Sim, Scale::Fast));
    assert_eq!((report.cases_passed, report.cases_failed), (1, 1));
    assert_eq!((report.faults["crash"].planned, report.faults["crash"].landed), (2, 1));
    let of = |name: &str| (report.assertions[name].evaluated, report.assertions[name].failed, report.assertions[name].floor);
    assert_eq!((of(OUTPUTS), of(RESUME)), ((1, 0, 2), (2, 1, 2)));
    // The one assertion without a condition: its floor is the number of cases, whether or not they name it.
    assert_eq!(of(NO_HANG), (1, 0, 2));
    assert_eq!((report.lives_resumed, report.lives_fresh), (1, 1));
    assert!(report.failures.iter().any(|f| f.contains("b") && f.contains("wanted 4, found 5")));
    assert!(report.failures.iter().any(|f| f.contains("the sweep")));
    // The command that repeats the failed case.
    assert!(report.failures.iter().any(|f| f.contains("card-year attack sim --scale fast --case b")), "{:?}", report.failures);
}

/// The cases of a plan as if each had run.
fn as_run(cases: &[Case]) -> Vec<CaseResult> {
    cases.iter().map(|c| CaseResult { id: c.id.clone(), ..landed(&c.kind.fault(), true) }).collect()
}

fn group(result: &CaseResult) -> String {
    fault_group("short", result.faults[0].0.trim_end_matches(NO_TRACE))
}

// @spec NC-GYM-CARD-PROOF-771
#[test]
fn the_counts_the_run_without_faults_fixes_are_those_of_the_planned_cases_at_every_scale() {
    for scale in SCALES {
        let mut plan = planned_faults("short", short_reference(), scale);
        plan.retain(|kind, _| !kind.contains("run directory"));
        assert_eq!(plan_gaps(&as_run(&planned(scale)), &plan, group), Vec::<String>::new(), "{scale:?}");
        let ops = short_reference().baseline.log.len() as u64;
        assert_eq!(plan["short: crash"], if scale == Scale::Fast { ops } else { ops + 15 + 17 });
    }
    for (stream, partitions) in stall_streams(Scale::Long) {
        let mut baseline = short_reference().baseline.clone();
        baseline.outputs.dlq = vec![0; 128 * 4];
        let cases: Vec<Case> = partitions.iter().flat_map(|p| stall_cases(stream, &baseline, p)).collect();
        assert_eq!(plan_gaps(&as_run(&cases), &planned_stalls(stream, partitions.len()), |r| fault_group(stream, &r.faults[0].0)), Vec::<String>::new());
    }
}

// @spec NC-GYM-CARD-PROOF-771
#[test]
fn a_list_of_cases_that_lacks_one_crash_tear_or_flip_or_runs_one_twice_does_not_match_the_run_without_faults() {
    let mut plan = planned_faults("short", short_reference(), Scale::Fast);
    plan.retain(|kind, _| !kind.contains("run directory"));
    let cases = planned(Scale::Fast);
    for kind in ["crash", "torn write", "torn header", "flip leaves both"] {
        let mut short_of = as_run(&cases);
        let at = short_of.iter().position(|r| r.faults[0].0 == kind).unwrap();
        short_of.remove(at);
        let gaps = plan_gaps(&short_of, &plan, group);
        assert!(gaps.len() == 1 && gaps[0].contains(kind), "{gaps:?}");
        // Another case of the kind run twice does not stand in for it.
        if let Some(other) = short_of.iter().find(|r| r.faults[0].0 == kind).cloned() {
            short_of.push(other);
            assert_eq!(plan_gaps(&short_of, &plan, group), gaps);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-773
#[test]
fn a_suite_without_one_of_the_four_flips_in_a_run_directory_fails() {
    let plan: Plan = planned_faults("short", short_reference(), Scale::Fast).into_iter().filter(|(kind, _)| kind.contains("run directory")).collect();
    let made: Vec<CaseResult> = FlipRow::ALL.map(|row| CaseResult { id: format!("short:directory:{}", row.name()), ..landed(&cases::directory_fault(row), true) }).into();
    assert_eq!((plan.len(), plan_gaps(&made, &plan, group)), (4, vec![]));
    for n in 0..4 {
        let mut three = made.clone();
        three.remove(n);
        assert_eq!(plan_gaps(&three, &plan, group).len(), 1);
    }
}

// @spec NC-GYM-CARD-PROOF-851
#[test]
fn the_suite_reports_a_log_that_lacks_the_complete_commit_of_an_epoch() {
    let whole = &short_reference().baseline;
    let gaps = |log: &[OpEntry]| -> Vec<String> {
        let baseline = Baseline { log: log.to_vec(), ..whole.clone() };
        suite_failures(&[], &[("short".to_owned(), baseline)], &Plan::new()).into_iter().filter(|f| f.contains("the log of the run without faults")).collect()
    };
    let log = &whole.log;
    assert_eq!(gaps(log), Vec::<String>::new());
    // Up to the end of the commit before the last: it ends with a sync, and one epoch is missing.
    let last = log.iter().rposition(|o| o.method == Method::Exists).unwrap();
    assert_eq!(log[last - 1].method, Method::SyncData);
    // The last commit has its header, and not the sync that closes it.
    let unclosed = &log[..log.len() - 1];
    assert!(unclosed.last().is_some_and(is_header_in_place));
    for (what, short) in [("a commit less", &log[..last]), ("no closing sync", unclosed)] {
        let found = gaps(short);
        assert!(found.len() == 1 && found[0].starts_with("short: "), "{what}: {found:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-773
#[test]
fn a_flip_in_a_run_directory_has_landed_only_if_the_files_there_are_damaged() {
    let dir = scratch("flipped-files");
    let image = &short_reference().baseline.outputs.export;
    let damaged = {
        let mut bytes = image.clone();
        bytes[5000] ^= 1;
        bytes
    };
    let put = |a: &[u8], b: &[u8]| ["sp.a", "sp.b"].into_iter().zip([a, b]).for_each(|(name, bytes)| std::fs::write(dir.join(name), bytes).unwrap());
    let flipped = |names: &[&str]| names.iter().map(|name| Flipped { path: Path::new("/sim").join(name), epoch_id: 1 }).collect::<Vec<_>>();
    let (one, two) = (flipped(&["sp.a"]), flipped(&["sp.a", "sp.b"]));
    put(image, image);
    assert!(!flip_landed(&dir, FlipRow::Older, &one) && !flip_landed(&dir, FlipRow::Both, &two));
    put(&damaged, image);
    assert!(flip_landed(&dir, FlipRow::Older, &one) && !flip_landed(&dir, FlipRow::Both, &two));
    // The other file than the one named, too few images, and none at all.
    assert!(!flip_landed(&dir, FlipRow::Newer, &flipped(&["sp.b"])) && !flip_landed(&dir, FlipRow::Both, &one) && !flip_landed(&dir, FlipRow::Only, &[]));
    put(&damaged, &damaged);
    assert!(flip_landed(&dir, FlipRow::Both, &two));
    std::fs::remove_file(dir.join("sp.a")).unwrap();
    assert!(!flip_landed(&dir, FlipRow::Only, &one));
}

// @spec NC-GYM-CARD-PROOF-774
#[test]
fn a_write_that_was_made_whole_or_not_at_all_is_not_torn() {
    let before = [1u8; 12];
    let mut whole = before.to_vec();
    whole[4..12].fill(7);
    let torn = |found: &[u8]| is_torn(&before, &whole, found, 4, 3);
    assert!(torn(&[1, 1, 1, 1, 7, 7, 7, 1, 1, 1, 1, 1]));
    assert!(!torn(&whole) && !torn(&before) && !torn(&[1, 1, 1, 1, 7, 7, 1, 1, 1, 1, 1, 1]) && !torn(&[]));
    // Beyond the end, the file ends with the bytes that were written.
    assert!(is_torn(&[1; 2], &[1, 1, 0, 0, 7, 7], &[1, 1, 0, 0, 7], 4, 1));
}

// @spec NC-GYM-CARD-PROOF-774, NC-GYM-CARD-PROOF-847
#[test]
fn a_tear_shows_only_in_a_file_that_is_neither_the_whole_one_nor_the_one_before() {
    let (before, whole) = ([1, 1, 1, 1], [1, 7, 1, 1]);
    let tear = |found: &[u8], at| tear(&before, &whole, found, 0, at);
    // After one byte nothing has changed yet, after two everything has.
    assert_eq!((tear(&before, 1), tear(&whole, 2), tear(&whole, 3)), (Tear::NoTrace, Tear::NoTrace, Tear::NoTrace));
    assert_eq!((tear(&whole, 1), tear(&before, 2)), (Tear::Not, Tear::Not));
    let whole = [7, 7, 1, 1];
    assert_eq!(judge::tear(&before, &whole, &[7, 1, 1, 1], 0, 1), Tear::Shown);
}

// @spec NC-GYM-CARD-PROOF-847
#[test]
fn a_tear_without_a_trace_is_judged_and_counted_apart_and_still_fills_the_plan() {
    let tears: Vec<Case> = planned(Scale::Fast).into_iter().filter(|c| matches!(c.kind, CaseKind::TornHeader { .. })).collect();
    // A header torn after 0 bytes was not written, and one torn after 4,095 is whole, since its page ends with zeros.
    for (at, kind) in [(0, format!("torn header{NO_TRACE}")), (4095, format!("torn header{NO_TRACE}")), (64, "torn header".to_owned())] {
        let of = |c: &&Case| matches!(c.kind, CaseKind::TornHeader { at: cut, .. } if cut == at);
        let case = tears.iter().rfind(of).unwrap();
        let result = run_case(short(), short_reference(), case, HANG_LIMIT);
        assert_eq!(result.failures(), Vec::<String>::new());
        assert_eq!(result.faults, [(kind, true)], "{}", result.id);
        made_checks(&result, &[FINISHES, OUTPUTS, RESUME, ORDER, INVARIANTS, NO_HANG]);
    }
}

// @spec NC-GYM-CARD-PROOF-848
#[test]
fn a_suite_fails_when_fewer_than_an_eighth_of_the_torn_writes_or_a_third_of_the_torn_headers_show() {
    let made = |shown: usize, hidden: usize| -> Vec<CaseResult> {
        let hidden_kind = |kind: &str| format!("{kind}{NO_TRACE}");
        let of = |kind: &str| [vec![landed(kind, true); shown], vec![landed(&hidden_kind(kind), true); hidden]].concat();
        [of("torn write"), of("torn header")].concat()
    };
    let short_of = |shown, hidden| trace_gaps(&made(shown, hidden)).iter().map(|gap| gap.split(':').next().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(short_of(1, 2), Vec::<String>::new());
    assert_eq!(short_of(4, 0), Vec::<String>::new());
    assert_eq!((short_of(1, 3), short_of(1, 7)), (vec!["torn header".to_owned()], vec!["torn header".to_owned()]));
    assert_eq!((short_of(1, 8), short_of(0, 0)), (vec!["torn write".to_owned(), "torn header".to_owned()], vec!["torn write".to_owned(), "torn header".to_owned()]));
}

// @spec NC-GYM-CARD-PROOF-741
#[test]
fn a_case_that_panics_or_ends_with_an_error_is_a_failed_case_with_its_reason_and_its_command() {
    let ended = |why| CaseResult::ended("short:crash:3", "crash".into(), why);
    let result = or_ended(|| panic!("made"), ended);
    let report = report(Suite::Sim, Scale::Fast, &[result], vec![]);
    assert_eq!((report.cases_failed, report.faults["crash"].planned, report.faults["crash"].landed), (1, 1, 0));
    assert!(report.failures.iter().any(|f| f.contains("panicked: made") && f.contains("--case short:crash:3")), "{:?}", report.failures);

    // A run directory that cannot be made: its parent is a file.
    let mut context = context("no-directory", Scale::Fast);
    context.scratch.push("file");
    std::fs::write(&context.scratch, b"").unwrap();
    let result = run_directory_case(&context, short(), short_reference(), FlipRow::Older, HANG_LIMIT);
    assert!(result.error.is_some() && !result.passed(), "{result:?}");
}

// @spec NC-GYM-CARD-PROOF-275
#[test]
fn the_run_before_a_flip_in_a_run_directory_has_the_time_limit_too() {
    let result = run_directory_case(&context("directory-limit", Scale::Fast), short(), short_reference(), FlipRow::Older, Duration::ZERO);
    assert_eq!(broken(&result), [NO_HANG]);
    assert!(result.failures().iter().any(|f| f.contains("hang")), "{:?}", result.failures());
}

// @spec NC-GYM-CARD-PROOF-749, NC-GYM-CARD-PROOF-976
#[test]
fn attack_sim_and_attack_power_are_not_run_while_another_command_holds_their_lock() {
    for suite in ["sim", "power"] {
        let cwd = scratch(&format!("locked-{suite}"));
        let tmp = cwd.join("target/tmp");
        let other = tmp.join(format!("attack-{suite}/of-the-other-command"));
        std::fs::create_dir_all(&other).unwrap();
        let lock = lock_file(&tmp.join(format!("attack-{suite}.lock"))).unwrap().unwrap();
        let attack = || std::process::Command::new(env!("CARGO_BIN_EXE_card-year")).args(["attack", suite, "--scale", "fast", "--case", "none"]).current_dir(&cwd).output().unwrap();
        let refused = attack();
        let stderr = String::from_utf8_lossy(&refused.stderr).into_owned();
        assert!(refused.status.code() == Some(2) && stderr.contains(&format!("attack-{suite}.lock")), "{stderr}");
        assert!(other.exists());
        drop(lock);
        assert_eq!(attack().status.code(), Some(64), "free again, the command gets as far as the unknown case");
        assert!(other.exists(), "a refused case removes nothing");
    }
}

// ---- The sweeps -----------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-271, NC-GYM-CARD-PROOF-272, NC-GYM-CARD-PROOF-273, NC-GYM-CARD-PROOF-274, NC-GYM-CARD-PROOF-276, NC-GYM-CARD-PROOF-282, NC-GYM-CARD-PROOF-284, NC-GYM-CARD-PROOF-285, NC-GYM-CARD-PROOF-287, NC-GYM-CARD-PROOF-299, NC-GYM-CARD-PROOF-487
#[test]
fn short_survives_a_crash_after_every_operation_every_tear_and_every_flip_of_the_fast_scale() {
    let results = sweep_faults(short(), short_reference(), Scale::Fast, in_turn);
    let planned = planned(Scale::Fast);
    assert_eq!(results.iter().map(|r| &r.id).collect::<Vec<_>>(), planned.iter().map(|c| &c.id).collect::<Vec<_>>());
    assert_eq!(failures(&results), Vec::<String>::new());
    for (case, result) in planned.iter().zip(&results) {
        let [(kind, landed)] = &result.faults[..] else { panic!("{}: {:?}", case.id, result.faults) };
        // Only a tear can leave no trace.
        let torn = matches!(case.kind, CaseKind::TornWrite { .. } | CaseKind::TornHeader { .. });
        assert_eq!((if torn { kind.trim_end_matches(NO_TRACE) } else { kind }, *landed), (case.kind.fault().as_str(), true), "{}", case.id);
        if matches!(case.kind, CaseKind::Crash { .. } | CaseKind::TornWrite { .. } | CaseKind::TornHeader { .. }) {
            made_checks(result, &[FINISHES, NO_HANG, OUTPUTS, RESUME, ORDER, INVARIANTS]);
        }
    }
    let stalls = ["stall egress".to_owned(), "stall dlq".to_owned()];
    let kinds: Vec<String> = required_faults().into_iter().filter(|k| !stalls.contains(k)).collect();
    assert_eq!(landed_gaps(&results, &kinds), Vec::<String>::new());
    // Survivors at record 0 and above both occur.
    let (resumed, fresh) = results.iter().fold((0, 0), |n, r| (n.0 + r.resumed, n.1 + r.fresh));
    assert!(resumed > 0 && fresh > 0);
}

// @spec NC-GYM-CARD-PROOF-283
#[test]
fn short_survives_a_crash_after_every_operation_of_the_restore_and_first_commit_of_a_restarted_run() {
    let cases: Vec<Case> = planned(Scale::Release).into_iter().filter(|c| matches!(c.kind, CaseKind::Crash { from: 1.., .. })).collect();
    // 6 + 9 calls from epoch 1 and 8 + 9 from the middle one: the restore, and the first commit after it.
    assert_eq!(cases.len(), 15 + 17);
    for case in &cases {
        let result = run_case(short(), short_reference(), case, HANG_LIMIT);
        assert_eq!(result.failures(), Vec::<String>::new());
        assert_eq!(result.partitions.len(), 3, "{}: stop, crash, finish", case.id);
        made_checks(&result, &[FINISHES, OUTPUTS, RESUME, ORDER]);
    }
}

// A sweep judged against another reference has to fail: the comparison is made.
// @spec NC-GYM-CARD-PROOF-271, NC-GYM-CARD-PROOF-272
#[test]
fn a_crash_judged_against_a_reference_with_one_other_byte_or_another_offset_fails() {
    let case = planned(Scale::Fast).into_iter().find(|c| matches!(c.kind, CaseKind::Crash { from: 0, op: 60 })).unwrap();
    let judged = |alter: fn(&mut Reference)| {
        let mut reference = short_reference().clone();
        alter(&mut reference);
        broken(&run_case(short(), &reference, &case, HANG_LIMIT))
    };
    assert_eq!(judged(|_| {}), Vec::<&str>::new());
    assert_eq!(judged(|r| *r.baseline.outputs.egress.last_mut().unwrap() ^= 1), [OUTPUTS]);
    assert_eq!(judged(|r| r.baseline.timeline.epochs.iter_mut().for_each(|e| e.ingress += 1)), [RESUME]);
}

// @spec NC-GYM-CARD-PROOF-272
#[test]
fn the_offsets_of_the_survivors_are_the_records_after_the_checkpoints() {
    let timeline = &short_reference().baseline.timeline;
    let checkpoints = short().records.iter().enumerate().filter(|(_, r)| r.status_flag == nc_abi::status::CHECKPOINT);
    let expected: Vec<u64> = [0].into_iter().chain(checkpoints.map(|(i, _)| i as u64 + 1)).collect();
    assert_eq!((0..=9).map(|g| offset_of(timeline, g).unwrap()).collect::<Vec<_>>(), expected);
    assert_eq!(offset_of(timeline, 10), None, "there is no tenth barrier");
    assert_eq!(timeline.records, short().records.len() as u64);
}

/// One case of each kind that is judged by its outputs.
fn one_of_each() -> Vec<Case> {
    let all = fault_cases("short", short_reference(), Scale::Release);
    let some = |wanted: fn(&CaseKind) -> bool| all.iter().find(|c| wanted(&c.kind)).unwrap().clone();
    let stall = StallPlan { sink: SinkKind::Egress, record: 0, length: 64 };
    vec![
        some(|k| matches!(k, CaseKind::Crash { from: 5, op: 12 })),
        some(|k| matches!(k, CaseKind::TornWrite { op: 30.., .. })),
        some(|k| matches!(k, CaseKind::TornHeader { .. })),
        some(|k| matches!(k, CaseKind::Flip { row: FlipRow::Older, .. })),
        some(|k| matches!(k, CaseKind::Flip { row: FlipRow::Newer, .. })),
        Case { id: "short:stall:made".into(), kind: CaseKind::Stall { partition: &[2, 1], stall } },
    ]
}

// @spec NC-GYM-CARD-PROOF-271, NC-GYM-CARD-PROOF-288, NC-GYM-CARD-PROOF-289, NC-GYM-CARD-PROOF-296
#[test]
fn every_kind_of_case_is_compared_with_the_reference_and_not_with_itself() {
    let mut reference = short_reference().clone();
    *reference.baseline.outputs.egress.last_mut().unwrap() ^= 1;
    for case in one_of_each() {
        assert_eq!(broken(&run_case(short(), short_reference(), &case, HANG_LIMIT)), Vec::<&str>::new(), "{}", case.id);
        assert_eq!(broken(&run_case(short(), &reference, &case, HANG_LIMIT)), [OUTPUTS], "{}", case.id);
    }
}

// @spec NC-GYM-CARD-PROOF-284, NC-GYM-CARD-PROOF-299
#[test]
fn a_crash_or_a_tear_that_the_simulator_never_made_has_not_landed_and_fails_its_case() {
    let write = short_reference().baseline.log.iter().find(|o| o.method == Method::WriteAt && o.offset > 0).unwrap();
    // No such operation; a cut that leaves the write whole; an operation that is no write.
    for kind in [CaseKind::Crash { from: 0, op: 1 << 40 }, CaseKind::TornWrite { op: write.index, at: write.length }, CaseKind::TornWrite { op: 0, at: 1 }] {
        let result = run_case(short(), short_reference(), &Case { id: "never".into(), kind }, HANG_LIMIT);
        assert_eq!(result.faults, [(kind.fault(), false)], "{kind:?}");
        assert!(!result.passed());
    }
}

// The header of epoch 3 in the place of that of epoch 1 makes the prediction 3 for any tear of the first header in
// place; the disk holds 2.
// @spec NC-GYM-CARD-PROOF-486, NC-GYM-CARD-PROOF-272
#[test]
fn the_survivor_of_a_case_is_predicted_from_the_recorded_headers_and_not_read_from_the_disk() {
    let mut reference = short_reference().clone();
    let op = reference.baseline.log.iter().find(|o| is_header_in_place(o)).unwrap().index;
    reference.baseline.timeline.epochs[0].header = reference.baseline.timeline.epochs[2].header;
    let case = Case { id: "made".into(), kind: CaseKind::TornHeader { op, at: 8 } };
    assert_eq!(broken(&run_case(short(), &reference, &case, HANG_LIMIT)), [RESUME]);
}

// The damaged stream under a manifest that calls it well-formed: its reconciliation breaks are then violations.
// @spec NC-GYM-CARD-PROOF-274
#[test]
fn the_invariants_are_evaluated_on_the_image_the_case_left() {
    let stream = SweepStream::new("mislabelled", short().manifest.clone(), short_with_dead_letters().records.clone()).unwrap();
    let reference = cases::reference(&stream, HANG_LIMIT).unwrap();
    for case in one_of_each() {
        assert_eq!(broken(&run_case(&stream, &reference, &case, HANG_LIMIT)), [INVARIANTS], "{}", case.id);
    }
}

// How far the source gets depends on where it stands when the stall begins. Between the barriers of `short`, which are
// close together, that can be nowhere; the stream the suite stalls leaves it room.
// @spec NC-GYM-CARD-PROOF-270, NC-GYM-CARD-PROOF-294, NC-GYM-CARD-PROOF-493
#[test]
fn a_stall_holds_the_sink_while_the_source_of_a_multi_stage_run_goes_on_and_that_of_one_stage_cannot() {
    let dir = context("stalled-stream", Scale::Fast).scratch.join("dense-hostile");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let stream = Stream::load("dense-hostile", &dir).unwrap();
    let stream = SweepStream::new("dense-hostile", stream.manifest, stream.records).unwrap();
    let egress = runner::baseline(&stream, HANG_LIMIT).unwrap().outputs.egress.len() as u64 / 128;
    let most = |partition: &'static [usize]| {
        let handed = (1..10).map(|tenth| {
            let stall = StallPlan { sink: SinkKind::Egress, record: egress * tenth / 10, length: 64 };
            let run = runner::run(&SimWorld::new(), &RunSetup::stalled(&stream, partition, stall));
            assert_eq!(run.partition, partition);
            run.stall.unwrap().handed_out
        });
        handed.max().unwrap()
    };
    assert_eq!(most(&[3]), 0);
    assert!(most(&[2, 1]) > 0);
}

// With one stage and the batch size `b`, a stall at record 0 begins when a whole batch has been pulled.
// @spec NC-GYM-CARD-PROOF-493
#[test]
fn the_batch_size_and_the_ring_capacity_of_a_setup_reach_the_pipeline() {
    let pushes = |batch| {
        let run = runner::run(&SimWorld::new(), &RunSetup { batch, ..RunSetup::new(short(), &[3]) });
        run.obs.header_writes.iter().map(|h| h.t - h.ingress_record_offset).max().unwrap()
    };
    assert_eq!(pushes(Some(1)), 0, "the clock stands at the barrier");
    assert!(pushes(None) > 0, "a default batch reads past it");
    let run = runner::run(&SimWorld::new(), &RunSetup { ring: Some(3), ..RunSetup::new(short(), &[2, 1]) });
    assert!(matches!(&run.ending, Ending::Failed(e) if e.code == "NC-E-USAGE"), "a ring of 3 is refused by the engine: {:?}", run.ending);
}

// @spec NC-GYM-CARD-PROOF-291
#[test]
fn the_sinks_of_a_refused_restart_are_compared_with_what_the_reference_wrote_up_to_the_stop() {
    let mut reference = short_reference().clone();
    let case = planned(Scale::Fast).into_iter().find(|c| matches!(c.kind, CaseKind::Flip { row: FlipRow::Both, .. })).unwrap();
    assert!(run_case(short(), &reference, &case, HANG_LIMIT).passed());
    reference.baseline.outputs.egress[0] ^= 1;
    assert_eq!(broken(&run_case(short(), &reference, &case, HANG_LIMIT)), [SINKS_KEPT]);
}

// @spec NC-GYM-CARD-PROOF-489
#[test]
fn a_stream_whose_run_has_no_commit_in_place_has_no_reference() {
    let mut seen = 0;
    let mut records = short().records.to_vec();
    records.retain(|r| {
        seen += u32::from(r.status_flag == nc_abi::status::CHECKPOINT);
        r.status_flag != nc_abi::status::CHECKPOINT || seen <= 2
    });
    let error = cases::reference(&edited("two-checkpoints", records.into()), HANG_LIMIT).unwrap_err();
    assert!(error.message.contains("in place") && error.exit == 1, "{error}");
}

// @spec NC-GYM-CARD-PROOF-489, NC-GYM-CARD-PROOF-298, NC-GYM-CARD-PROOF-299
#[test]
fn the_suite_fails_for_a_gap_in_a_baseline_for_a_kind_that_did_not_land_and_for_stalls_that_reached_too_little() {
    let results = || -> Vec<CaseResult> {
        let mut all: Vec<CaseResult> = required_faults().iter().map(|k| CaseResult { id: format!("short:{k}"), ..landed(k, true) }).collect();
        all.iter_mut().zip(reaching_stalls(&[2, 1])).for_each(|(result, stall)| result.stall = Some(stall));
        all
    };
    let plan: Plan = required_faults().iter().map(|k| (fault_group("short", k), 1)).collect();
    let suite_failures = |results: &[CaseResult], baselines: &[(String, Baseline)]| suite_failures(results, baselines, &plan);
    let baseline = &short_reference().baseline;
    let baselines = |b: &Baseline| vec![("short".to_owned(), b.clone())];
    assert_eq!(suite_failures(&results(), &baselines(baseline)), Vec::<String>::new());

    let one = |failures: Vec<String>, what: &str| assert!(failures.len() == 1 && failures[0].contains(what), "{what}: {failures:?}");
    let mut empty = baseline.clone();
    empty.outputs.egress.clear();
    one(suite_failures(&results(), &baselines(&empty)), "egress");
    let mut lost = results();
    lost[4].faults[0].1 = false;
    one(suite_failures(&lost, &baselines(baseline)), &lost[4].faults[0].0.clone());
    let mut cut = baseline.clone();
    cut.log.truncate(cut.log.len() * 6 / 10);
    one(suite_failures(&results(), &baselines(&cut)), "commits");
    cut.log.clone_from(&baseline.log);
    cut.log.pop();
    one(suite_failures(&results(), &baselines(&cut)), "commits");
    let mut short_of = results();
    short_of[4].stall.as_mut().unwrap().2.handed_out = 0;
    one(suite_failures(&short_of, &baselines(baseline)), "dlq");
    assert!(!suite_failures(&results(), &[]).is_empty(), "a suite that ran over no stream fails");
    let mut dropped = results();
    let gone = dropped.pop().unwrap();
    dropped.push(CaseResult { id: "short:made".into(), ..landed(&dropped[0].faults[0].0.clone(), true) });
    let found = suite_failures(&dropped, &baselines(baseline));
    assert!(found.iter().any(|f| f.contains(&gone.faults[0].0) && f.contains("by the run without faults")), "{found:?}");
}

// @spec NC-GYM-CARD-PROOF-277, NC-GYM-CARD-PROOF-278, NC-GYM-CARD-PROOF-297, NC-GYM-CARD-PROOF-298, NC-GYM-CARD-PROOF-299, NC-GYM-CARD-PROOF-458
#[test]
fn attack_sim_finds_nothing_at_scale_fast_and_reports_every_kind_as_landed() {
    let report = fast_report();
    assert_eq!((report.cases_failed, &report.failures), (0, &vec![]));
    for kind in required_faults() {
        let count = report.faults[&kind];
        assert!(count.planned > 0 && count.planned == count.landed, "{kind}: {count:?}");
    }
    assert_eq!(report.notes.iter().filter(|n| n.contains(":stall:")).count(), 3 * 18);
    // Every assertion but the one without a condition is declared as conditional, and each was evaluated.
    let names: BTreeSet<&str> = report.assertions.keys().map(String::as_str).collect();
    assert_eq!(names, CONDITIONAL.iter().copied().chain([NO_HANG]).collect());
    assert_eq!(report.assertions[NO_HANG].floor, report.cases_passed);
    assert!(report.assertions.values().all(|a| a.evaluated >= a.floor && a.floor > 0), "{:?}", report.assertions);
}

// @spec NC-GYM-CARD-PROOF-299
#[test]
fn attack_sim_runs_one_case_alone_by_its_id_and_knows_no_other() {
    let only = |id: &str| sim(&SuiteContext { case: Some(id.to_owned()), ..context(&format!("only-{}", id.len()), Scale::Fast) });
    let report = only("short:crash:17").unwrap();
    assert_eq!((report.cases_passed, report.cases_failed, report.failures.len()), (1, 0, 0));
    assert_eq!(report.assertions[NO_HANG].floor, 0, "a case run alone has no floor");
    assert_eq!(only("short:crash:100000").unwrap_err().exit, 64);
}

// @spec NC-GYM-CARD-PROOF-297
#[test]
fn the_report_of_attack_sim_passes_and_prints_how_each_stall_ended() {
    let report = fast_report();
    assert!(report.passed(), "{}", report.render());
    assert_eq!(report.render().lines().filter(|l| l.contains(":stall:")).count(), 3 * 18);
}

/// Prints what a scale costs and how often each assertion was evaluated.
fn print_scale(scale: Scale) {
    for report in [sim(&context(&format!("scale-{}", scale.name()), scale)), nc_gym_card::proof::power::power(&context(&format!("scale-power-{}", scale.name()), scale))] {
        let report = report.unwrap();
        println!("{} {}: {} passed, {} failed, resumed {}, fresh {}", report.suite.name(), scale.name(), report.cases_passed, report.cases_failed, report.lives_resumed, report.lives_fresh);
        for (name, a) in &report.assertions {
            println!("  {name}: evaluated {}, failed {}, floor {}", a.evaluated, a.failed, a.floor);
        }
        for (kind, f) in &report.faults {
            println!("  {kind}: planned {}, landed {}", f.planned, f.landed);
        }
        report.notes.iter().filter(|n| !n.contains(":stall:")).for_each(|n| println!("  {n}"));
        let ended = |w: &str| report.notes.iter().filter(|n| n.contains(w)).count();
        println!("  stalls ended by length {}, by the end of the input {}, by the source {}", ended("by its length"), ended("by the end of the input"), ended("because the source"));
        assert_eq!(report.failures.iter().take(20).collect::<Vec<_>>(), Vec::<&String>::new());
    }
}

// @spec NC-GYM-CARD-PROOF-277, NC-GYM-CARD-PROOF-279
#[test]
#[ignore = "takes long in a debug build; run with --release"]
fn both_suites_find_nothing_at_scale_release() {
    print_scale(Scale::Release);
}

// @spec NC-GYM-CARD-PROOF-280, NC-GYM-CARD-PROOF-281, NC-GYM-CARD-PROOF-343
#[test]
#[ignore = "takes long; run with --release"]
fn both_suites_find_nothing_at_scale_long() {
    print_scale(Scale::Long);
}
