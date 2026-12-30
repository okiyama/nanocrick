// lane: proof-errors
//! Storage and sinks that answer a call with an error while the process lives on (`proof-design.md` §6.6).
//!
//! [`files`] is the storage in memory, [`cases`] plans, [`judge`] holds the requirements as functions of plain values,
//! [`real`] reaches the real adapters, [`unsynced`] holds the three cases of B-072.

pub mod cases;
pub mod files;
pub mod judge;
pub mod real;
pub mod unsynced;

use super::args::EpochSelection;
use super::compare::compare_with;
use super::determinism::empty_dir;
use super::fixtures::make;
use super::memory::{run_in_memory, MemoryRun, MemorySubject};
use super::sim::judge::{check_final, judge_ending, judge_finish, Observed, FINISHES, INVARIANTS, NO_HANG, OUTPUTS};
use super::sim::runner::{drive, offset_of, restart_partition, Ending, SweepStream};
use super::sim::tally::{or_ended, report, CaseResult, Plan};
use super::sim::{on_pool, one_case};
use super::{check::io_error, predict, ProofError, Suite, SuiteContext, SuiteReport};
use crate::run::{assemble, check_images, create_sinks, files as run_files, Options, Seams, Topology};
use cases::{error_cases, planned_splits, run_gaps, split_gaps, splits_of, stream_fixture, stream_gaps, streams, ErrorCase, Reference};
use files::{Files, Injection, DIR, DLQ, EGRESS};
use judge::{judge_calls, judge_counted, judge_durable, judge_panic, judge_report, predicted_position, COUNTED, DURABLE, NO_CALL_AFTER, NO_PANIC, ORACLE, REPORTS, RESUMES};
use nanocrick::savepoint::{validate_bytes, FsStorage, Storage};
use nanocrick::{FileSink, Sink, WireRecord};
use nc_abi::bytemuck;
use nc_dst::scenario::{image_paths, Outputs, BASE, HANG_LIMIT};
use nc_dst::{SimSource, SimWorld};
use real::LimitAt;
use std::path::Path;
use std::time::Duration;
use unsynced::{run_unsynced, Way};

/// One run to make.
#[derive(Clone, Copy, Debug)]
pub struct Order {
    pub partition: &'static [usize],
    /// Stop at this epoch id.
    pub stop_at: Option<u64>,
    /// The time limit.
    pub limit: Duration,
}

/// How a run ended and where its source was last positioned.
#[derive(Clone, Debug)]
pub struct Ran {
    pub ending: Ending,
    pub last_seek: Option<u64>,
}

/// A program that runs a stream over files. The suite attacks [`Engine`]; its tests hand it programs with a defect.
pub trait Subject: Sync {
    /// Starts or resumes the stream.
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran;
}

/// The assembled pipeline, with what `start` does through the storage before it.
#[derive(Clone, Copy, Debug)]
pub struct Engine;

impl Subject for Engine {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        launch(stream, order, files.storage(), files.egress(), files.dlq())
    }
}

/// Runs the pipeline over the given seams: the look at the images, the creation of the sinks, then the run.
pub fn launch<St, E, D>(stream: &SweepStream, order: &Order, mut storage: St, egress: E, dlq: D) -> Ran
where
    St: Storage + Send + 'static,
    E: Sink + 'static,
    D: Sink + 'static,
{
    let world = SimWorld::new();
    let topology = Topology { partition: Some(order.partition.to_vec()), ..Topology::default() };
    let options = Options { topology, stop_at_epoch: order.stop_at, ..Options::default() };
    let begun = check_images(&mut storage, Path::new(BASE), &stream.manifest, &mut SimSource::new(&SimWorld::new(), stream.records.clone())).and_then(|images| create_sinks(&mut storage, Path::new(DIR), images));
    let seams = Seams { source: SimSource::new(&world, stream.records.clone()), egress, dlq, storage };
    let pipeline = begun.and_then(|()| assemble(&stream.manifest, &options, Path::new(BASE), seams, Ok));
    let ending = pipeline.map_or_else(Ending::Failed, |p| drive(p, order.limit));
    let last_seek = world.lock().run.last_seek;
    Ran { ending, last_seek }
}

/// What a run left.
fn outputs(files: &Files) -> Outputs {
    let sink = |path| files.read(Path::new(path)).unwrap_or_default();
    let export = image_paths().iter().filter_map(|p| files.read(p)).filter_map(|b| Some((validate_bytes(&b).ok()?.epoch_id, b))).max_by_key(|(id, _)| *id);
    Outputs { egress: sink(EGRESS), dlq: sink(DLQ), export: export.map(|(_, bytes)| bytes).unwrap_or_default() }
}

/// The run that meets the error and the one after it.
#[derive(Clone, Copy)]
pub struct Programs<'a> {
    pub first: &'a dyn Subject,
    pub next: &'a dyn Subject,
}

/// What an error led to.
#[derive(Clone, Debug)]
pub struct ErrorOutcome {
    /// The case; its faults are its two splits.
    pub result: CaseResult,
    /// The valid images the failed run left.
    pub images: u64,
}

/// Injects the error of a case, judges the run that met it and the next one. A case that panics has failed.
// @spec NC-GYM-CARD-PROOF-942, NC-GYM-CARD-PROOF-943, NC-GYM-CARD-PROOF-944, NC-GYM-CARD-PROOF-945, NC-GYM-CARD-PROOF-946, NC-GYM-CARD-PROOF-947, NC-GYM-CARD-PROOF-1115
pub fn run_case(stream: &SweepStream, reference: &Reference, case: &ErrorCase, programs: Programs<'_>, limit: Duration) -> ErrorOutcome {
    let ended = |why| {
        let faults = splits_of(case).map(|split| (split, false)).to_vec();
        ErrorOutcome { result: CaseResult { id: case.id.clone(), faults, error: Some(why), ..CaseResult::default() }, images: 0 }
    };
    or_ended(|| judged_case(stream, reference, case, programs, limit), ended)
}

fn judged_case(stream: &SweepStream, reference: &Reference, case: &ErrorCase, programs: Programs<'_>, limit: Duration) -> ErrorOutcome {
    let mut result = CaseResult::new(case.id.as_str(), &[NO_HANG, REPORTS, NO_PANIC, NO_CALL_AFTER, COUNTED, RESUMES, FINISHES, OUTPUTS, DURABLE, INVARIANTS]);
    let Some(run) = reference.runs.iter().find(|r| r.from == case.from) else {
        result.error = Some(format!("no run without errors starts from position {}", case.from));
        return ErrorOutcome { result, images: 0 };
    };
    let files = run.left.next_process();
    files.inject(Some(Injection { call: case.call, fault: case.fault, after: case.after }));
    let first = programs.first.run(&files, stream, &Order { partition: case.partition, stop_at: None, limit });
    let injected = files.returned();
    splits_of(case).into_iter().for_each(|split| result.fault(split, injected.is_some()));
    result.partitions.push(case.partition);
    judge_ending(&first.ending, &mut result);
    judge_report(&first.ending, injected.as_deref(), &mut result);
    judge_panic(&first.ending, &mut result);
    let calls = files.calls();
    judge_calls(&calls, case.call, &mut result);
    let images = judge_counted(&files, &reference.baseline, &mut result);
    if injected.is_none() || matches!(first.ending, Ending::Hung) {
        return ErrorOutcome { result, images };
    }

    let next_files = files.next_process();
    let partition = restart_partition(case.partition, case.call);
    let next = programs.next.run(&next_files, stream, &Order { partition, stop_at: None, limit });
    result.partitions.push(partition);
    match next.last_seek {
        Some(0) | None => result.fresh += 1,
        Some(_) => result.resumed += 1,
    }
    judge_panic(&next.ending, &mut result);
    let position = predicted_position(&calls, case.call, case.fault, case.from);
    let offset = offset_of(&reference.baseline.timeline, position);
    result.check(RESUMES, offset.is_some() && next.last_seek == offset, || format!("required the source at record {offset:?}, that of position {position}, found it at {:?}", next.last_seek));
    if cases::finished(&next) {
        judge_durable(&next_files, &reference.baseline, &mut result);
    }
    let outputs = outputs(&next_files);
    let checked = check_final(stream, image_paths().map(|path| next_files.read(&path)), &outputs.egress);
    judge_finish(&reference.baseline.outputs, &Observed { ending: next.ending, last_seek: next.last_seek, outputs, checked }, &mut result);
    ErrorOutcome { result, images }
}

/// Compares the run without errors of a stream with the oracle, and with the reference its cases are compared with.
/// `run` must have kept its images.
// @spec NC-GYM-CARD-PROOF-948
pub fn run_oracle_case(stream: &SweepStream, reference: &Reference, run: MemoryRun) -> CaseResult {
    let mut result = CaseResult::new(oracle_id(&stream.name), &[ORACLE]);
    let expected = &reference.baseline.outputs;
    let same = (&run.egress, &run.dlq, &run.export) == (&expected.egress, &expected.dlq, &expected.export);
    result.check(ORACLE, same, || "the run compared with the oracle is not the one the cases are compared with".to_owned());
    let mut subject = MemorySubject { ingress: stream.records.clone(), run };
    match predict::model(&stream.manifest).and_then(|mut model| compare_with(&mut model, &stream.constants, &mut subject, &EpochSelection::All)) {
        Ok(comparison) => result.check(ORACLE, comparison.passed(), || comparison.difference.as_ref().map_or_else(|| format!("not everything was compared: {comparison:?}"), |d| d.summary())),
        Err(e) => result.error = Some(e.to_string()),
    }
    result
}

fn oracle_id(stream: &str) -> String {
    format!("{stream}:oracle")
}

/// Why the suite fails apart from its cases. `payments` are the accepted payments of each stream of `references`.
// @spec NC-GYM-CARD-PROOF-949, NC-GYM-CARD-PROOF-950, NC-GYM-CARD-PROOF-1113, NC-GYM-CARD-PROOF-1114
pub fn suite_failures(results: &[CaseResult], references: &[(String, Reference)], payments: &[usize], plan: &Plan) -> Vec<String> {
    let mut failures = Vec::new();
    for ((name, reference), &payments) in references.iter().zip(payments) {
        failures.extend(stream_gaps(name, payments, reference.baseline.outputs.dlq.len() / 128));
        failures.extend(run_gaps(reference).into_iter().map(|gap| format!("{name}: {gap}")));
    }
    failures.extend(split_gaps(results, plan));
    failures
}

/// A stream of the suite, made in its scratch.
fn load(context: &SuiteContext, name: &str) -> Result<SweepStream, ProofError> {
    let fixture = stream_fixture(name).ok_or_else(|| ProofError::usage(format!("no stream {name}")))?;
    let dir = empty_dir(&context.scratch, &format!("stream-{name}"))?;
    let manifest = make(&fixture, &dir)?;
    let path = dir.join(run_files::INGRESS);
    let bytes = std::fs::read(&path).map_err(|e| io_error(&path, &e))?;
    let records: Vec<WireRecord> = bytes.chunks_exact(128).map(bytemuck::pod_read_unaligned).collect();
    SweepStream::new(name, manifest, records.into())
}

/// The stream whose files the cases of B-072 use.
const UNSYNCED: &str = "hostile-short";
/// The streams of the file size limit.
const LIMITED: [&str; 2] = ["hostile-short", "hostile-short-v2"];

/// `attack errors` (PROOF-935 to PROOF-954, PROOF-1110 to PROOF-1119, PROOF-1160, PROOF-1161).
// @spec NC-GYM-CARD-PROOF-935, NC-GYM-CARD-PROOF-936, NC-GYM-CARD-PROOF-951, NC-GYM-CARD-PROOF-953, NC-GYM-CARD-PROOF-954, NC-GYM-CARD-PROOF-1111
pub fn errors(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let scale = context.scale;
    let wanted = |id: &str| context.case.as_ref().is_none_or(|case| case == id);
    let needed = |name: &str| context.case.as_ref().is_none_or(|case| case.split(':').next() == Some(name));
    let engine = Programs { first: &Engine, next: &Engine };
    let (mut results, mut references, mut payments, mut plan, mut notes, mut images) = (Vec::new(), Vec::new(), Vec::new(), Plan::new(), Vec::new(), 0);
    for name in streams(scale).into_iter().filter(|name| needed(name)) {
        let stream = load(context, name)?;
        let reference = cases::reference(&stream, &Engine, HANG_LIMIT)?;
        let cases: Vec<ErrorCase> = error_cases(name, &reference, scale).into_iter().filter(|c| wanted(&c.id)).collect();
        notes.push(format!("{name}: {} cases of an injected error", cases.len()));
        for outcome in on_pool(cases, &|case| run_case(&stream, &reference, &case, engine, HANG_LIMIT)) {
            images += u64::from(outcome.images > 0);
            results.push(outcome.result);
        }
        if wanted(&oracle_id(name)) {
            let run = run_in_memory(&stream.manifest, stream.records.clone(), &Topology::default(), true)?;
            results.push(or_ended(|| run_oracle_case(&stream, &reference, run), |why| CaseResult { id: oracle_id(name), error: Some(why), ..CaseResult::default() }));
        }
        if LIMITED.contains(&name) {
            let limits = LimitAt::ALL.into_iter().filter(|at| wanted(&at.id(name))).collect();
            results.extend(on_pool(limits, &|at| real::run_limit_case(context, &stream, &reference, at, HANG_LIMIT)));
        }
        if name == UNSYNCED {
            let programs = unsynced::Programs { first: &Engine, second: &Engine, restart: &Engine };
            let ways = Way::ALL.into_iter().filter(|way| wanted(&way.id(name))).collect();
            results.extend(on_pool(ways, &|way| run_unsynced(&stream, &reference, way, programs, HANG_LIMIT)));
        }
        planned_splits(&reference, scale).into_iter().for_each(|(split, count)| *plan.entry(split).or_default() += count);
        payments.push(stream.notes.payments.len());
        references.push((name.to_owned(), reference));
    }
    if needed(real::DEV_FULL) {
        let open = |path: &Path| FileSink::open(path).map(|sink| Box::new(sink) as Box<dyn Sink>);
        results.extend(real::run_full_sink(&open).into_iter().chain(real::run_full_storage(FsStorage)).filter(|r| wanted(&r.id)));
    }
    if let Some(case) = &context.case {
        return one_case(Suite::Errors, scale, &results, case);
    }
    let mut report = report(Suite::Errors, scale, &results, suite_failures(&results, &references, &payments, &plan));
    // The cases that run no pipeline cannot hang.
    report.count(NO_HANG).floor = results.iter().filter(|r| r.required.contains(&NO_HANG)).count() as u64;
    notes.push(format!("{images} cases left a valid image whose counted records were looked for"));
    report.notes.extend(notes);
    Ok(report)
}
