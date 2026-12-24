// lane: proof-alloc
//! The allocation test (`proof-design.md` §11.4): no operator allocates while it handles a record, and `Settlement`
//! allocates nothing while it handles a TICK. The global allocator of this binary counts, on the thread that asks and
//! only inside a measured call. The harness is here too, because no product code may carry such an allocator.

use nc_abi::status;
use nc_gym_card::proof::compare::payments::calendar::calendar;
use nc_gym_card::proof::fixtures;
use nc_gym_card::wire::record;
use nc_gym_card::world::Manifest;
use nanocrick::WireRecord;
use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;
use std::sync::{Arc, LazyLock};

struct Counting;

/// Notes a request of this thread if counting is switched on here.
fn count() {}

// SAFETY: every call goes to the system allocator with the caller's own arguments, whose contract is the same.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: as above.
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: as above.
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count();
        // SAFETY: as above.
        unsafe { System.realloc(block, layout, size) }
    }
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // SAFETY: as above.
        unsafe { System.dealloc(block, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// The operators in chain order.
const OPERATORS: [&str; 3] = ["card.edge", "card.network", "card.issuer"];
/// The name of the handler in a finding.
const HANDLER: &str = "Settlement";

/// A way in which the handler deals with a TICK.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// A step that visits every approval of the run.
    Everything,
    /// A step that visits more than the approvals of the windows and fewer than all.
    Noted,
    /// An ignored TICK.
    Ignored,
}

/// A stream and the ways its cases must show.
#[derive(Clone)]
struct Stream {
    name: &'static str,
    manifest: Manifest,
    records: Arc<[WireRecord]>,
    required: &'static [Way],
}

/// The topology of a case; batch and ring are the engine's defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Shape {
    partition: &'static [usize],
    verify: bool,
}

const ONE: Shape = Shape { partition: &[3], verify: false };
const ONE_VERIFIED: Shape = Shape { partition: &[3], verify: true };
const THREE: Shape = Shape { partition: &[1, 1, 1], verify: false };
const THREE_VERIFIED: Shape = Shape { partition: &[1, 1, 1], verify: true };
const SHAPES: [Shape; 4] = [ONE, ONE_VERIFIED, THREE, THREE_VERIFIED];

/// One of the three outputs of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Output {
    Egress,
    DeadLetters,
    Export,
}

/// What is wrong with the counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CounterFault {
    MissesAllocation,
    MissesZeroed,
    MissesResize,
    CountsWhileOff,
    CountsOtherThreads,
}

/// What the harness is given in the place of the card year or of a part of itself (§11.4, D1 to D29).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Defect {
    /// None: the card year.
    None,
    /// The operator at this index allocates once, at the record it handles with this number, from 1.
    OperatorAllocates { index: usize, at: u64 },
    /// The handler allocates once, at its TICK with this number, from 1.
    HandlerAllocates { at: u64 },
    /// One byte of an output is changed after the run.
    Doctored(Output),
    /// `card.network` runs without its wrapper.
    BareNetwork,
    /// The handler runs without its wrapper.
    BareHandler,
    /// The wrapper takes the length of the batch for the number handled.
    CountsLengths,
    /// The pipeline is built in this shape, whatever the case names.
    Built(Shape),
    /// A handler made by `Settlement::new`.
    AlwaysScans,
    /// The handler reports a full scan as one visit fewer.
    ReportsOneFewer,
    /// The run of cases leaves out its last case.
    LeavesOutTheLast,
    /// The counter has this fault.
    Counter(CounterFault),
    /// `card.issuer` returns a verdict that is not defined.
    UndefinedVerdict,
    /// The making of the pipeline panics in the first case.
    PanicsInTheFirst,
}

/// A stream, by its place in the list, and a topology.
type Case = (usize, Shape);

/// What a run of cases found.
#[derive(Debug, Default)]
struct Report {
    /// The cases that were run, with or without a finding.
    ran: Vec<Case>,
    /// One line per finding: the case, or `run of cases`; what is wrong; and the numbers, if any.
    findings: Vec<Finding>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Finding {
    /// The case; `None` for a finding on the run of cases.
    case: Option<Case>,
    /// What is wrong, in fixed words.
    what: String,
    /// Expected and found numbers, or the reason of an error.
    detail: String,
}

/// Runs the cases over the streams, or over what `defect` puts in the place of a part.
// @spec NC-GYM-CARD-PROOF-955, NC-GYM-CARD-PROOF-956, NC-GYM-CARD-PROOF-963, NC-GYM-CARD-PROOF-964
fn run_cases(_streams: &[Stream], _cases: &[Case], _defect: Defect) -> Report {
    let _ = (OPERATORS, HANDLER);
    todo!("the harness")
}

/// The seven streams of §11.4, made once for all tests.
static STREAMS: LazyLock<Vec<Stream>> = LazyLock::new(|| {
    // A debug and a release run may go on at the same time.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(if cfg!(debug_assertions) { "alloc-debug" } else { "alloc-release" });
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    streams(&dir)
});

fn fixture(name: &'static str, dir: &Path) -> Stream {
    let stream = fixtures::Stream::load(name, &dir.join(name)).unwrap();
    Stream { name, manifest: stream.manifest, records: stream.records, required: &[Way::Everything, Way::Noted] }
}

/// The records of `short`, with a TICK of timestamp 0 before the first and its tenth TICK given twice.
fn ignored_ticks(short: &Stream) -> Stream {
    let tenth = short.records.iter().enumerate().filter(|(_, r)| r.status_flag == status::TICK).nth(9).unwrap().0;
    let mut records = short.records.to_vec();
    records.insert(tenth, records[tenth]);
    records.insert(0, record::tick(0, 0));
    Stream { name: "ignored-ticks", manifest: short.manifest.clone(), records: records.into(), required: &[Way::Everything, Way::Noted, Way::Ignored] }
}

fn streams(dir: &Path) -> Vec<Stream> {
    let mut streams: Vec<Stream> = ["short", "golden", "hostile", "payments", "hostile-payments"].map(|name| fixture(name, dir)).into();
    streams.push(ignored_ticks(&streams[0]));
    let edge = calendar();
    let manifest = edge.write(&dir.join("calendar"), "calendar").unwrap();
    streams.push(Stream { name: "calendar", manifest, records: edge.records.into(), required: &[Way::Everything] });
    streams
}

fn every_case(streams: &[Stream]) -> Vec<Case> {
    (0..streams.len()).flat_map(|stream| SHAPES.map(|shape| (stream, shape))).collect()
}

fn nothing_allocates() {
    let streams = &*STREAMS;
    let versions: Vec<(&str, u32)> = streams.iter().map(|s| (s.name, s.manifest.params.rules.version())).collect();
    let expected = [("short", 1), ("golden", 1), ("hostile", 1), ("payments", 2), ("hostile-payments", 2), ("ignored-ticks", 1), ("calendar", 2)];
    assert_eq!(versions, expected);
    let cases = every_case(streams);
    assert_eq!(cases.len(), 28);
    let report = run_cases(streams, &cases, Defect::None);
    let name = |f: &Finding| f.case.map_or("run of cases".to_owned(), |(s, shape)| format!("{} {shape:?}", streams[s].name));
    let lines: Vec<String> = report.findings.iter().map(|f| format!("{}: {} ({})", name(f), f.what, f.detail)).collect();
    assert!(lines.is_empty(), "\n{}", lines.join("\n"));
    assert_eq!(report.ran, cases);
}

// @spec NC-GYM-CARD-PROOF-955, NC-GYM-CARD-PROOF-956, NC-GYM-CARD-PROOF-958, NC-GYM-CARD-PROOF-959, NC-GYM-CARD-PROOF-960, NC-GYM-CARD-PROOF-961, NC-GYM-CARD-PROOF-962, NC-GYM-CARD-PROOF-963
// @spec NC-GYM-CARD-ENGINE-OPS-031, NC-GYM-CARD-ENGINE-TICK-013
#[test]
fn no_operator_and_no_tick_of_the_handler_allocates_in_any_case_from_the_first_call_on() {
    nothing_allocates();
}

// @spec NC-GYM-CARD-PROOF-958, NC-GYM-CARD-PROOF-963
#[test]
#[ignore = "scale release"]
fn scale_release_no_operator_and_no_tick_of_the_handler_allocates_in_any_case() {
    assert!(!cfg!(debug_assertions), "this test is for a release build");
    // The tests of the defective subjects are not selected with this one, and a build of its own can blind the counter.
    each_row_gives_its_findings();
    a_run_with_a_case_left_out_fails();
    a_faulty_counter_fails_the_run();
    a_panic_is_one_failed_case();
    nothing_allocates();
}

/// The findings the table of §11.4 names for a defective subject.
struct Row {
    ids: &'static str,
    defect: Defect,
    stream: usize,
    shape: Shape,
    findings: Vec<String>,
}

const SHORT: usize = 0;
const HOSTILE: usize = 1;
/// The records of `short` under the name and with the requirements of `ignored-ticks`.
const MISNAMED: usize = 2;

fn defective_subjects(short: &[WireRecord]) -> Vec<Row> {
    let row = |ids, defect, stream, shape, findings: &[&str]| Row { ids, defect, stream, shape, findings: findings.iter().map(|f| f.to_string()).collect() };
    let of_each = |what: &str| OPERATORS.map(|o| what.replace('*', o));
    // `short` is well formed: every data record reaches every operator, and every TICK the handler.
    let position = |at: u64| short.iter().enumerate().filter(|(_, r)| r.status_flag == status::NORMAL).nth(at as usize - 1).unwrap().0;
    let tick_id = |at: u64| short.iter().filter(|r| r.status_flag == status::TICK).nth(at as usize - 1).unwrap().sequence_id;
    let mut rows = vec![];
    for (ids, handler, record, tick) in [(["D1", "D2", "D3"], "D4", 1, 1), (["D5", "D6", "D7"], "D8", 100, 10)] {
        for shape in [ONE_VERIFIED, THREE_VERIFIED] {
            for (index, id) in ids.into_iter().enumerate() {
                let what = format!("{} made 1 allocation, the first at ingress position {}", OPERATORS[index], position(record));
                rows.push(row(id, Defect::OperatorAllocates { index, at: record }, SHORT, shape, &[&what]));
            }
            let what = format!("Settlement made 1 allocation, the first at TICK {}", tick_id(tick));
            rows.push(row(handler, Defect::HandlerAllocates { at: tick }, SHORT, shape, &[&what]));
        }
    }
    let lengths = of_each("records handled by *");
    let long = of_each("more than one record in a call of *");
    let single = of_each("never more than one record in a call of *");
    rows.extend([
        row("D9", Defect::Doctored(Output::Egress), SHORT, ONE, &["egress differs"]),
        row("D10", Defect::Doctored(Output::DeadLetters), HOSTILE, ONE, &["dead letters differ"]),
        row("D11", Defect::Doctored(Output::Export), SHORT, ONE, &["export differs"]),
        row("D12", Defect::BareNetwork, SHORT, ONE, &["records handled by card.network"]),
        row("D13", Defect::BareHandler, SHORT, ONE, &["TICKs handled by Settlement", "no TICK dealt with as Everything", "no TICK dealt with as Noted"]),
        row("D14", Defect::CountsLengths, HOSTILE, ONE, &lengths.each_ref().map(|s| s.as_str())),
        row("D15", Defect::Built(ONE), SHORT, THREE, &["threads"]),
        row("D16", Defect::Built(THREE), SHORT, ONE, &["threads"]),
        row("D17", Defect::Built(ONE), SHORT, ONE_VERIFIED, &long.each_ref().map(|s| s.as_str())),
        row("D18", Defect::Built(ONE_VERIFIED), SHORT, ONE, &single.each_ref().map(|s| s.as_str())),
        row("D19", Defect::AlwaysScans, SHORT, ONE, &["no TICK dealt with as Noted"]),
        row("D20", Defect::ReportsOneFewer, SHORT, ONE, &["no TICK dealt with as Everything"]),
        row("D21", Defect::None, MISNAMED, ONE, &["no TICK dealt with as Ignored"]),
        row("D28", Defect::UndefinedVerdict, SHORT, ONE, &["ended with an error"]),
    ]);
    rows
}

fn subjects() -> Vec<Stream> {
    let named = |name| STREAMS.iter().find(|s| s.name == name).unwrap().clone();
    let short = named("short");
    let misnamed = Stream { name: "ignored-ticks", required: &[Way::Everything, Way::Noted, Way::Ignored], ..short.clone() };
    vec![short, named("hostile"), misnamed]
}

// @spec NC-GYM-CARD-PROOF-957, NC-GYM-CARD-PROOF-955, NC-GYM-CARD-PROOF-959, NC-GYM-CARD-PROOF-960, NC-GYM-CARD-PROOF-961, NC-GYM-CARD-PROOF-962, NC-GYM-CARD-PROOF-964
#[test]
fn each_defective_subject_of_a_case_gives_exactly_the_findings_of_its_row() {
    each_row_gives_its_findings();
}

fn each_row_gives_its_findings() {
    let streams = subjects();
    let rows = defective_subjects(&streams[SHORT].records);
    let mut wrong = vec![];
    for Row { ids, defect, stream, shape, findings } in &rows {
        let case = (*stream, *shape);
        let report = run_cases(&streams, &[case], *defect);
        assert_eq!(report.ran, [case], "{ids}");
        assert!(report.findings.iter().all(|f| f.case == Some(case)), "{ids}");
        let found: Vec<&str> = report.findings.iter().map(|f| f.what.as_str()).collect();
        if found != *findings {
            wrong.push(format!("{ids} {shape:?}: expected {findings:?}, found {:?}", report.findings));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    // D22 to D27 and D29 are defects of a run of cases and have tests of their own.
    let mut ids: Vec<u32> = rows.iter().map(|r| r.ids[1..].parse().unwrap()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids, (1..=21).chain([28]).collect::<Vec<u32>>());
}

// @spec NC-GYM-CARD-PROOF-957, NC-GYM-CARD-PROOF-956
#[test]
fn d22_a_run_that_leaves_a_case_out_fails_and_names_the_case() {
    a_run_with_a_case_left_out_fails();
}

fn a_run_with_a_case_left_out_fails() {
    let streams = subjects();
    let cases = [(SHORT, ONE), (SHORT, THREE_VERIFIED)];
    let report = run_cases(&streams, &cases, Defect::LeavesOutTheLast);
    assert_eq!(report.ran, cases[..1]);
    let found: Vec<_> = report.findings.iter().map(|f| (f.case, f.what.as_str())).collect();
    assert_eq!(found, [(Some(cases[1]), "was not run")]);
}

// @spec NC-GYM-CARD-PROOF-957, NC-GYM-CARD-PROOF-963
#[test]
fn d23_to_d27_a_faulty_counter_fails_the_run_before_its_first_case() {
    a_faulty_counter_fails_the_run();
}

fn a_faulty_counter_fails_the_run() {
    let streams = subjects();
    for (fault, what) in [
        (CounterFault::MissesAllocation, "the counter misses an allocation"),
        (CounterFault::MissesZeroed, "the counter misses a zeroed allocation"),
        (CounterFault::MissesResize, "the counter misses a change of size"),
        (CounterFault::CountsWhileOff, "the counter counts while it is off"),
        (CounterFault::CountsOtherThreads, "the counter counts another thread"),
    ] {
        let report = run_cases(&streams, &[(SHORT, ONE)], Defect::Counter(fault));
        assert_eq!(report.ran, [], "{fault:?}");
        let found: Vec<_> = report.findings.iter().map(|f| (f.case, f.what.as_str())).collect();
        assert_eq!(found, [(None, what)]);
    }
}

// @spec NC-GYM-CARD-PROOF-957, NC-GYM-CARD-PROOF-964
#[test]
fn d29_a_case_that_panics_is_a_failed_case_and_the_next_one_runs() {
    a_panic_is_one_failed_case();
}

fn a_panic_is_one_failed_case() {
    let streams = subjects();
    let cases = [(SHORT, ONE), (SHORT, THREE)];
    let report = run_cases(&streams, &cases, Defect::PanicsInTheFirst);
    assert_eq!(report.ran, cases);
    let found: Vec<_> = report.findings.iter().map(|f| (f.case, f.what.as_str(), f.detail.as_str())).collect();
    assert_eq!(found, [(Some(cases[0]), "panicked", "planted")]);
}
