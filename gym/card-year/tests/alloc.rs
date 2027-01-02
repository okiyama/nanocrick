// lane: proof-alloc
//! The allocation test (`proof-design.md` §11.4): no operator allocates while it handles a record, and `Settlement`
//! allocates nothing while it handles a TICK. The global allocator of this binary counts, on the thread that asks and
//! only inside a measured call. The harness is here too, because no product code may carry such an allocator.

use nanocrick::forms::dlq_record;
use nanocrick::{NcError, OpCtx, OpInfo, Operator, Pipeline, SlotRef, StateTable, TickHandler, Verdict, WireRecord, PASS};
use nc_abi::{dlq, status};
use nc_dst::scenario::{bytes_of, export, BASE};
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use nc_gym_card::ops::chain;
use nc_gym_card::proof::compare::payments::calendar::calendar;
use nc_gym_card::proof::compare::payments::worked::{fee_cases, overtaken_cases};
use nc_gym_card::proof::digest::sha256;
use nc_gym_card::proof::fixtures::{self, Golden};
use nc_gym_card::proof::image::{export_bytes, Image};
use nc_gym_card::proof::memory::run_in_memory;
use nc_gym_card::proof::pool;
use nc_gym_card::proof::ProofError;
use nc_gym_card::run::{run_constants, Topology};
use nc_gym_card::settle::Settlement;
use nc_gym_card::wire::{record, ApprovalSlot, AuthSlot, RunConstants, RunParams, WorldSlot, LAYOUT_ID, PROFILE_ID};
use nc_gym_card::world::{self, Manifest, WorldParams};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::panic::catch_unwind;
use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::thread::ThreadId;

struct Counting;

thread_local! {
    /// Whether requests of this thread are counted.
    static COUNTS: Cell<bool> = const { Cell::new(false) };
    /// How many were.
    static MADE: Cell<u64> = const { Cell::new(0) };
}

/// Notes a request of this thread if counting is switched on here.
fn count() {
    if COUNTS.get() {
        MADE.set(MADE.get() + 1);
    }
}

/// Does the work with counting on, on this thread, and returns how many requests it made. A panic switches counting off too.
fn counted<R>(work: impl FnOnce() -> R) -> (R, u64) {
    struct Off;
    impl Drop for Off {
        fn drop(&mut self) {
            COUNTS.set(false);
        }
    }
    let before = MADE.get();
    COUNTS.set(true);
    let off = Off;
    let result = work();
    drop(off);
    (result, MADE.get() - before)
}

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

/// The operators of `short` and `hostile` in chain order, over which the 48 cases and most of their defects are.
const OPERATORS: [&str; 3] = ["card.edge", "card.network", "card.issuer"];
/// Those of rules version 5.
const OPERATORS_OF_VERSION_5: [&str; 4] = ["card.edge", "card.network", "card.limit", "card.issuer"];
/// The name of the handler in a finding.
const HANDLER: &str = "Settlement";

/// A way in which the handler deals with a TICK.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// A step that visits every approval of the run.
    Everything,
    /// A step that visits more than the approvals of the windows and fewer than all.
    Noted,
    /// A TICK ignored for a timestamp outside the run.
    IgnoredOutside,
    /// A TICK ignored as not after the last effective one.
    IgnoredRepeat,
}

/// A stream and the ways its cases must show.
#[derive(Clone)]
struct Stream {
    name: &'static str,
    manifest: Manifest,
    records: Arc<[WireRecord]>,
    required: &'static [Way],
}

impl Stream {
    /// The names of its operators in chain order.
    fn operators(&self) -> &'static [&'static str] {
        if self.manifest.rules_version() >= 5 { &OPERATORS_OF_VERSION_5 } else { &OPERATORS }
    }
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
/// The shapes over a stream of version 5: one stage of its four operators, and a stage for each.
const ONE_OF_FOUR: Shape = Shape { partition: &[4], verify: false };
const ONE_OF_FOUR_VERIFIED: Shape = Shape { partition: &[4], verify: true };
const FOUR: Shape = Shape { partition: &[1, 1, 1, 1], verify: false };
const FOUR_VERIFIED: Shape = Shape { partition: &[1, 1, 1, 1], verify: true };

/// One of the three outputs of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Output {
    Egress,
    DeadLetters,
    Export,
}

/// The requests to an allocator that count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Request {
    New,
    Zeroed,
    Resize,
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

/// What the harness is given in the place of the card year or of a part of itself (§11.4, D1 to D36).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Defect {
    /// None: the card year.
    None,
    /// The operator at this index makes requests of this kind: `times` of them at the record it handles with the number
    /// `at`, from 1, and one more at that with the number `again`, if any.
    OperatorAllocates { index: usize, kind: Request, at: u64, times: u64, again: Option<u64> },
    /// The operator at this index allocates once, at the record that has this position in the ingress.
    OperatorAllocatesAtPosition { index: usize, position: usize },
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
    /// The handler reports a step below a full scan as having visited the approvals of the windows alone.
    ReportsWindows,
    /// The run of cases leaves out its last case.
    LeavesOutTheLast,
    /// What the counter shows to the check has this fault; the check is the one every run makes.
    Counter(CounterFault),
    /// `card.issuer` returns a verdict that is not defined, at the record it handles with this number, from 1. When it is
    /// told to, it allocates once at its first record.
    UndefinedVerdict { at: u64, allocates: bool },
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
    /// What each case measured, in one line, for the reader of the output; one that panicked has none.
    measured: Vec<(Case, String)>,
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

/// What the counter showed in the check of a run of cases (PROOF-963).
struct Seen {
    allocation: u64,
    zeroed: u64,
    resize: u64,
    while_off: u64,
    other_thread: u64,
}

/// Makes one request of this kind. `block` is what a change of size changes; it holds memory already.
fn request(kind: Request, block: &mut Vec<u8>) {
    match kind {
        Request::New => drop(black_box(Box::new(1u8))),
        Request::Zeroed => {
            let layout = Layout::new::<[u8; 64]>();
            // SAFETY: the size is not zero, and the block goes back once, with the layout it was made with.
            unsafe {
                let memory = black_box(std::alloc::alloc_zeroed(layout));
                assert!(!memory.is_null());
                std::alloc::dealloc(memory, layout);
            }
        }
        Request::Resize => {
            assert!(block.capacity() > 0, "a first reservation is an allocation and no change of size");
            block.reserve_exact(block.capacity() + 1);
            black_box(block);
        }
    }
}

/// Makes each kind of request with counting on, all of them with counting off, and one on another thread.
fn observe() -> Seen {
    let mut block = Vec::with_capacity(1);
    let mut on = |kind| counted(|| request(kind, &mut block)).1;
    let (allocation, zeroed, resize) = (on(Request::New), on(Request::Zeroed), on(Request::Resize));
    let before = MADE.get();
    for kind in [Request::New, Request::Zeroed, Request::Resize] {
        request(kind, &mut block);
    }
    let while_off = MADE.get() - before;
    // 0: wait. 1: allocate. 2: done.
    let turn = AtomicU8::new(0);
    let wait_for = |value| {
        while turn.load(Ordering::SeqCst) != value {
            std::thread::yield_now();
        }
    };
    let other_thread = std::thread::scope(|threads| {
        threads.spawn(|| {
            wait_for(1);
            request(Request::New, &mut Vec::new());
            turn.store(2, Ordering::SeqCst);
        });
        counted(|| {
            turn.store(1, Ordering::SeqCst);
            wait_for(2);
        })
        .1
    });
    Seen { allocation, zeroed, resize, while_off, other_thread }
}

/// What is wrong with a counter that showed this.
fn counter_faults(seen: &Seen) -> Vec<Finding> {
    [
        (seen.allocation, 1, "the counter misses an allocation"),
        (seen.zeroed, 1, "the counter misses a zeroed allocation"),
        (seen.resize, 1, "the counter misses a change of size"),
        (seen.while_off, 0, "the counter counts while it is off"),
        (seen.other_thread, 0, "the counter counts another thread"),
    ]
    .into_iter()
    .filter(|(found, expected, _)| found != expected)
    .map(|(found, expected, what)| Finding { case: None, what: what.to_owned(), detail: format!("expected {expected}, counted {found}") })
    .collect()
}

/// What the measured calls of one operator came to.
#[derive(Default)]
struct OperatorLog {
    calls: u64,
    handled: u64,
    /// The most records in one call.
    longest: usize,
    allocations: u64,
    /// The number, from 0, of the first record handled in the first call that allocated.
    first: Option<u64>,
    threads: Vec<ThreadId>,
}

/// Switches counting on for each call of an operator.
struct MeasuredOperator {
    inner: Box<dyn Operator>,
    /// The verdicts at the start of the call.
    incoming: Vec<Verdict>,
    /// D14.
    counts_lengths: bool,
    log: Arc<Mutex<OperatorLog>>,
}

impl Operator for MeasuredOperator {
    fn info(&self) -> OpInfo {
        self.inner.info()
    }
    /// The engine calls `apply_batch` alone.
    fn apply(&mut self, _: &OpCtx, _: &mut WireRecord, _: SlotRef<'_>) -> Verdict {
        unreachable!("a call of `apply` would not be measured")
    }
    fn apply_batch(&mut self, ctx: &OpCtx, recs: &mut [WireRecord], state: &StateTable, verdicts: &mut [Verdict]) -> usize {
        self.incoming.clear();
        self.incoming.extend_from_slice(verdicts);
        let (m, made) = counted(|| self.inner.apply_batch(ctx, recs, state, verdicts));
        let handled = self.incoming.iter().take(m).filter(|v| ctx.op_index == 0 || **v == PASS).count();
        let mut log = self.log.lock().unwrap();
        if made > 0 && log.first.is_none() {
            log.first = Some(log.handled);
        }
        log.calls += 1;
        log.handled += if self.counts_lengths { recs.len() } else { handled } as u64;
        log.longest = log.longest.max(recs.len());
        log.allocations += made;
        let thread = std::thread::current().id();
        if !log.threads.contains(&thread) {
            log.threads.push(thread);
        }
        m
    }
}

/// A handler that says how many approvals its last step visited.
trait Handler: TickHandler {
    fn visited(&self) -> u64;
}

impl Handler for Settlement {
    fn visited(&self) -> u64 {
        Settlement::visited(self)
    }
}

/// What the measured calls of the handler came to.
#[derive(Default)]
struct HandlerLog {
    calls: u64,
    allocations: u64,
    /// The id of the first TICK whose call allocated.
    first: Option<u64>,
    ways: Vec<Way>,
}

/// Switches counting on for each call of the handler.
struct MeasuredHandler {
    inner: Box<dyn Handler>,
    constants: RunConstants,
    log: Arc<Mutex<HandlerLog>>,
}

/// How many approvals the accounts' windows hold.
fn in_windows(constants: &RunConstants, state: &StateTable) -> u64 {
    let window = |account| {
        let auth = AuthSlot(state.slot(constants.auth(account)));
        u64::from(auth.window_next()) - u64::from(auth.window_base())
    };
    (0..constants.accounts()).map(window).sum()
}

fn all_approvals(constants: &RunConstants) -> u64 {
    u64::from(constants.accounts()) * u64::from(constants.approvals())
}

impl TickHandler for MeasuredHandler {
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        let ignored = || WorldSlot(state.slot(0)).ticks_ignored();
        let (windows, ignored_before) = (in_windows(&self.constants, state), ignored());
        let ((), made) = counted(|| self.inner.on_tick(tick_id, timestamp_ns, state));
        let visited = self.inner.visited();
        let way = if ignored() != ignored_before {
            let inside = (self.constants.start_ns()..=self.constants.end_ns()).contains(&timestamp_ns);
            Some(if inside { Way::IgnoredRepeat } else { Way::IgnoredOutside })
        } else if visited == all_approvals(&self.constants) {
            Some(Way::Everything)
        } else {
            (visited > windows).then_some(Way::Noted)
        };
        let mut log = self.log.lock().unwrap();
        if made > 0 && log.first.is_none() {
            log.first = Some(tick_id);
        }
        log.calls += 1;
        log.allocations += made;
        log.ways.extend(way);
    }
}

/// An operator that allocates at one or two of the records it handles, by their number or by the record itself.
struct Allocating {
    inner: Box<dyn Operator>,
    kind: Request,
    at: u64,
    times: u64,
    again: Option<u64>,
    record: Option<WireRecord>,
    handled: u64,
    block: Vec<u8>,
}

impl Operator for Allocating {
    fn info(&self) -> OpInfo {
        self.inner.info()
    }
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        self.handled += 1;
        let at_record = self.record.as_ref().is_some_and(|r| record::to_bytes(r) == record::to_bytes(rec));
        let times = if self.handled == self.at { self.times } else { u64::from(at_record || self.again == Some(self.handled)) };
        for _ in 0..times {
            request(self.kind, &mut self.block);
        }
        self.inner.apply(ctx, rec, slot)
    }
}

/// An operator that returns a verdict nobody defines at one of the records it handles.
struct Undefined {
    inner: Box<dyn Operator>,
    at: u64,
    handled: u64,
}

impl Operator for Undefined {
    fn info(&self) -> OpInfo {
        self.inner.info()
    }
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        self.handled += 1;
        let verdict = self.inner.apply(ctx, rec, slot);
        if self.handled == self.at { 9 } else { verdict }
    }
}

/// `Settlement` with one of the defects of a handler.
struct DefectiveHandler {
    inner: Settlement,
    constants: RunConstants,
    defect: Defect,
    ticks: u64,
    /// The approvals of the windows at the start of the last call.
    windows: u64,
}

impl TickHandler for DefectiveHandler {
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        self.ticks += 1;
        self.windows = in_windows(&self.constants, state);
        if self.defect == (Defect::HandlerAllocates { at: self.ticks }) {
            request(Request::New, &mut Vec::new());
        }
        self.inner.on_tick(tick_id, timestamp_ns, state);
    }
}

impl Handler for DefectiveHandler {
    fn visited(&self) -> u64 {
        let (visited, everything) = (self.inner.visited(), all_approvals(&self.constants));
        match self.defect {
            Defect::ReportsOneFewer if visited == everything => visited - 1,
            Defect::ReportsWindows if visited != everything => self.windows,
            _ => visited,
        }
    }
}

/// The operator of the card year at this index, with the defect if it is that operator's.
fn with_defect(inner: Box<dyn Operator>, index: usize, stream: &Stream, defect: Defect) -> Box<dyn Operator> {
    let planted = |inner, kind, at, times, again, record| {
        Box::new(Allocating { inner, kind, at, times, again, record, handled: 0, block: Vec::with_capacity(1) }) as Box<dyn Operator>
    };
    match defect {
        Defect::OperatorAllocates { index: here, kind, at, times, again } if here == index => planted(inner, kind, at, times, again, None),
        Defect::OperatorAllocatesAtPosition { index: here, position } if here == index => {
            planted(inner, Request::New, 0, 0, None, Some(stream.records[position]))
        }
        Defect::UndefinedVerdict { at, allocates } if index == 2 => {
            let inner = if allocates { planted(inner, Request::New, 1, 1, None, None) } else { inner };
            Box::new(Undefined { inner, at, handled: 0 })
        }
        _ => inner,
    }
}

/// What reached the operators and the handler, by the ingress and the dead letters.
#[derive(Default)]
struct Reached {
    /// The ingress positions of the records that the host let through to `card.edge`.
    first: Vec<usize>,
    /// Those that `card.edge` let through to the other two.
    others: Vec<usize>,
    ticks: u64,
}

impl Reached {
    /// The dead letters stand in ingress order, each with its record's bytes but for the operator index and the reason.
    fn of(ingress: &[WireRecord], dead: &[u8]) -> Reached {
        let mut dead = dead.as_chunks::<128>().0.iter().map(record::from_bytes).peekable();
        let mut reached = Reached::default();
        for (position, rec) in ingress.iter().enumerate() {
            let rejected = |d: &WireRecord| record::to_bytes(&dlq_record(rec, d.dlq_op_index, d.dlq_reason)) == record::to_bytes(d);
            let letter = dead.next_if(rejected);
            match (rec.status_flag, letter) {
                (status::TICK, None) => reached.ticks += 1,
                (status::TICK | status::CHECKPOINT, _) => {}
                (status::END_OF_STREAM, None) => break,
                (_, None) => {
                    reached.first.push(position);
                    reached.others.push(position);
                }
                (_, Some(d)) if d.dlq_reason == dlq::OPERATOR_REJECT => reached.first.push(position),
                _ => {}
            }
        }
        reached
    }
    fn of_operator(&self, index: usize) -> &[usize] {
        if index == 0 { &self.first } else { &self.others }
    }
}

/// The logs of a case, one for each operator of its stream.
struct Logs {
    operators: Vec<Arc<Mutex<OperatorLog>>>,
    handler: Arc<Mutex<HandlerLog>>,
}

impl Logs {
    fn of(stream: &Stream) -> Logs {
        Logs { operators: stream.operators().iter().map(|_| Arc::default()).collect(), handler: Arc::default() }
    }
}

/// The builder calls of `engine-design.md` §2 around the measured operators and the measured handler. Batch size and ring
/// capacity are not set, so they are the engine's defaults.
fn pipeline(stream: &Stream, shape: Shape, defect: Defect, world: &SimWorld, logs: &Logs) -> Result<Pipeline, NcError> {
    let constants = run_constants(&stream.manifest)?;
    let (source, settlement) = Settlement::with_source(constants, SimSource::new(world, stream.records.clone()));
    let settlement = if defect == Defect::AlwaysScans { Settlement::new(constants) } else { settlement };
    let handler: Box<dyn Handler> = match defect {
        Defect::HandlerAllocates { .. } | Defect::ReportsOneFewer | Defect::ReportsWindows => {
            Box::new(DefectiveHandler { inner: settlement, constants, defect, ticks: 0, windows: 0 })
        }
        _ => Box::new(settlement),
    };
    let mut operators: Vec<Box<dyn Operator>> = vec![];
    for (index, operator) in chain(&constants).into_iter().enumerate() {
        let inner = with_defect(operator, index, stream, defect);
        operators.push(if defect == Defect::BareNetwork && index == 1 {
            inner
        } else {
            Box::new(MeasuredOperator { inner, incoming: vec![], counts_lengths: defect == Defect::CountsLengths, log: logs.operators[index].clone() })
        });
    }
    let built = if let Defect::Built(other) = defect { other } else { shape };
    let builder = Pipeline::builder()
        .layout(LAYOUT_ID)
        .profile(PROFILE_ID)
        .slot_count(constants.slot_count())
        .operators(operators)
        .verify_ownership(built.verify)
        .partition(built.partition)
        .source(source)
        .sink(SimSink::new(world, SinkKind::Egress))
        .dlq(SimSink::new(world, SinkKind::Dlq))
        .storage(SimStorage::new(world))
        .savepoint(BASE);
    if defect == Defect::BareHandler {
        let mut handler = handler;
        builder.tick_handler(move |tick: u64, timestamp: u64, state: &StateTable| handler.on_tick(tick, timestamp, state)).build()
    } else {
        builder.tick_handler(MeasuredHandler { inner: handler, constants, log: logs.handler.clone() }).build()
    }
}

/// Runs one case and judges it. The second value says in one line what was measured.
// @spec NC-GYM-CARD-PROOF-955, NC-GYM-CARD-PROOF-959, NC-GYM-CARD-PROOF-960, NC-GYM-CARD-PROOF-961, NC-GYM-CARD-PROOF-962, NC-GYM-CARD-PROOF-1040, NC-GYM-CARD-PROOF-1041, NC-GYM-CARD-PROOF-1042, NC-GYM-CARD-PROOF-1044, NC-GYM-CARD-PROOF-1315
fn run_case(stream: &Stream, shape: Shape, defect: Defect) -> Result<(Vec<(String, String)>, String), ProofError> {
    let topology = Topology { partition: Some(shape.partition.to_vec()), verify_ownership: shape.verify, ..Topology::default() };
    let reference = run_in_memory(&stream.manifest, stream.records.clone(), &topology, false)?;
    let reached = Reached::of(&stream.records, &reference.dlq);
    let (world, logs) = (SimWorld::new(), Logs::of(stream));
    let ended = pipeline(stream, shape, defect, &world, &logs)?.run();

    let mut findings: Vec<(String, String)> = vec![];
    let allocations = |n: u64| format!("{n} allocation{}", if n == 1 { "" } else { "s" });
    let names = stream.operators();
    let operators: Vec<_> = logs.operators.iter().map(|log| log.lock().unwrap()).collect();
    let handler = logs.handler.lock().unwrap();
    for (index, log) in operators.iter().enumerate() {
        if let Some(first) = log.first {
            let position = reached.of_operator(index).get(first as usize).map_or("unknown".to_owned(), |p| p.to_string());
            findings.push((format!("{} made {}, the first at ingress position {position}", names[index], allocations(log.allocations)), String::new()));
        }
    }
    if let Some(first) = handler.first {
        findings.push((format!("{HANDLER} made {}, the first at TICK {first}", allocations(handler.allocations)), String::new()));
    }
    let each = |f: &dyn Fn(&OperatorLog) -> u64| operators.iter().map(|log| f(log)).collect::<Vec<u64>>();
    let measured = format!(
        "calls {:?} records {:?} longest call {:?} allocations {:?}; TICKs {} allocations {}; threads {}",
        each(&|l| l.calls),
        each(&|l| l.handled),
        each(&|l| l.longest as u64),
        each(&|l| l.allocations),
        handler.calls,
        handler.allocations,
        thread_count(&operators)
    );
    if let Err(error) = ended {
        findings.push(("ended with an error".to_owned(), error.to_string()));
        return Ok((findings, measured));
    }

    let (mut egress, mut dead) = {
        let files = world.lock();
        (bytes_of(&files.egress), bytes_of(&files.dlq))
    };
    let newest = export(&world).map(|(bytes, _)| Image::from_bytes(&bytes));
    let mut exported = match newest {
        Some(Ok(image)) => export_bytes(&image),
        _ => vec![],
    };
    if let Defect::Doctored(output) = defect {
        let bytes = match output {
            Output::Egress => &mut egress,
            Output::DeadLetters => &mut dead,
            Output::Export => &mut exported,
        };
        bytes[0] ^= 1;
    }
    let mut differs = |what: &str, same: bool| {
        if !same {
            findings.push((what.to_owned(), String::new()));
        }
    };
    differs("egress differs", egress == reference.egress);
    differs("dead letters differ", dead == reference.dlq);
    differs("export differs", exported == reference.export);
    if ["golden", "hostile"].contains(&stream.name) {
        let golden = Golden::read(stream.name)?;
        differs("egress differs from the golden", sha256(&egress) == golden.egress);
        differs("dead letters differ from the golden", sha256(&dead) == golden.dlq);
        differs("export differs from the golden", sha256(&exported) == golden.export);
    }

    for (index, log) in operators.iter().enumerate() {
        let expected = reached.of_operator(index).len() as u64;
        if log.handled != expected {
            findings.push((format!("records handled by {}", names[index]), format!("expected {expected}, found {}", log.handled)));
        }
    }
    if handler.calls != reached.ticks {
        findings.push((format!("TICKs handled by {HANDLER}"), format!("expected {}, found {}", reached.ticks, handler.calls)));
    }
    let (threads, stages) = (thread_count(&operators), shape.partition.len());
    if threads != stages {
        findings.push(("threads".to_owned(), format!("expected {stages}, found {threads}")));
    }
    // An operator without a measured call has its finding already.
    for (index, log) in operators.iter().enumerate().filter(|(_, log)| log.calls > 0) {
        if shape.verify && log.longest > 1 {
            findings.push((format!("more than one record in a call of {}", names[index]), format!("{} records", log.longest)));
        }
        if !shape.verify && log.longest <= 1 {
            findings.push((format!("never more than one record in a call of {}", names[index]), format!("{} calls", log.calls)));
        }
    }
    for way in stream.required {
        if !handler.ways.contains(way) {
            findings.push((format!("no TICK dealt with as {way:?}"), format!("{} TICKs", handler.calls)));
        }
    }
    Ok((findings, measured))
}

/// On how many threads the operators ran.
fn thread_count(operators: &[MutexGuard<'_, OperatorLog>]) -> usize {
    let mut threads: Vec<ThreadId> = vec![];
    for thread in operators.iter().flat_map(|log| &log.threads) {
        if !threads.contains(thread) {
            threads.push(*thread);
        }
    }
    threads.len()
}

/// Checks the counter, then runs the cases over the streams, or over what `defect` puts in the place of a part.
// @spec NC-GYM-CARD-PROOF-956, NC-GYM-CARD-PROOF-963, NC-GYM-CARD-PROOF-964
fn run_cases(streams: &[Stream], cases: &[Case], defect: Defect) -> Report {
    let mut seen = observe();
    if let Defect::Counter(fault) = defect {
        match fault {
            CounterFault::MissesAllocation => seen.allocation = 0,
            CounterFault::MissesZeroed => seen.zeroed = 0,
            CounterFault::MissesResize => seen.resize = 0,
            CounterFault::CountsWhileOff => seen.while_off = 1,
            CounterFault::CountsOtherThreads => seen.other_thread = 1,
        }
    }
    let mut report = Report { findings: counter_faults(&seen), ..Report::default() };
    if !report.findings.is_empty() {
        return report;
    }
    let planned = if defect == Defect::LeavesOutTheLast { &cases[..cases.len() - 1] } else { cases };
    let run = |(number, (stream, shape)): (usize, Case)| {
        let ran = catch_unwind(|| {
            assert!(defect != Defect::PanicsInTheFirst || number > 0, "planted");
            run_case(&streams[stream], shape, defect)
        });
        ((stream, shape), ran)
    };
    for (case, ran) in pool::run_cases(planned.iter().copied().enumerate().collect(), run) {
        let findings = match ran {
            Ok(Ok((findings, measured))) => {
                report.measured.push((case, measured));
                findings
            }
            Ok(Err(error)) => vec![("ended with an error".to_owned(), error.to_string())],
            Err(panic) => {
                let text = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()));
                vec![("panicked".to_owned(), text.unwrap_or_default())]
            }
        };
        report.ran.push(case);
        report.findings.extend(findings.into_iter().map(|(what, detail)| Finding { case: Some(case), what, detail }));
    }
    for case in cases.iter().filter(|case| !report.ran.contains(case)) {
        report.findings.push(Finding { case: Some(*case), what: "was not run".to_owned(), detail: String::new() });
    }
    report
}

/// The streams of §11.4 and those of rules version 3, made once for all tests.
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
    Stream { name: "ignored-ticks", manifest: short.manifest.clone(), records: records.into(), required: &[Way::Everything, Way::Noted, Way::IgnoredOutside, Way::IgnoredRepeat] }
}

fn streams(dir: &Path) -> Vec<Stream> {
    let mut streams: Vec<Stream> = ["short", "golden", "hostile", "payments", "hostile-payments"].map(|name| fixture(name, dir)).into();
    streams.push(ignored_ticks(&streams[0]));
    let edge = calendar();
    let manifest = edge.write(&dir.join("calendar"), "calendar").unwrap();
    streams.push(Stream { name: "calendar", manifest, records: edge.records.into(), required: &[Way::Everything] });
    streams.extend(["fees", "hostile-fees"].map(|name| fixture(name, dir)));
    // Every cycle day charged, a payment that comes for each of the five owed numbers, and a step over many days that charges.
    let overtaken = |id: &str| overtaken_cases().into_iter().find(|c| c.id == id).unwrap().stream;
    let silent = fee_cases().into_iter().find(|c| c.id == "F17").unwrap().stream;
    for (name, stream) in [("calendar-fees", calendar().with_late_fees([3_000, 4_100])), ("T5", overtaken("T5")), ("F17", silent)] {
        let manifest = stream.write(&dir.join(name), &name.to_ascii_lowercase()).unwrap();
        streams.push(Stream { name, manifest, records: stream.records.into(), required: &[Way::Everything] });
    }
    streams
}

fn every_case(streams: &[Stream]) -> Vec<Case> {
    (0..streams.len()).flat_map(|stream| SHAPES.map(|shape| (stream, shape))).collect()
}

fn nothing_allocates() {
    let streams = &*STREAMS;
    let versions: Vec<(&str, u32)> = streams.iter().map(|s| (s.name, s.manifest.params.rules.version())).collect();
    let expected = [("short", 1), ("golden", 1), ("hostile", 1), ("payments", 2), ("hostile-payments", 2), ("ignored-ticks", 1), ("calendar", 2)];
    assert_eq!(versions[..7], expected);
    assert_eq!(versions[7..], [("fees", 3), ("hostile-fees", 3), ("calendar-fees", 3), ("T5", 3), ("F17", 3)]);
    let cases = every_case(streams);
    assert_eq!(cases.len(), 48);
    let report = run_cases(streams, &cases, Defect::None);
    let name = |f: &Finding| f.case.map_or("run of cases".to_owned(), |(s, shape)| format!("{} {shape:?}", streams[s].name));
    for ((stream, shape), measured) in &report.measured {
        println!("{} {shape:?}: {measured}", streams[*stream].name);
    }
    let lines: Vec<String> = report.findings.iter().map(|f| format!("{}: {} ({})", name(f), f.what, f.detail)).collect();
    assert!(lines.is_empty(), "\n{}", lines.join("\n"));
    assert_eq!(report.ran, cases);
}

// @spec NC-GYM-CARD-PROOF-955, NC-GYM-CARD-PROOF-956, NC-GYM-CARD-PROOF-958, NC-GYM-CARD-PROOF-959, NC-GYM-CARD-PROOF-960, NC-GYM-CARD-PROOF-961, NC-GYM-CARD-PROOF-962, NC-GYM-CARD-PROOF-963, NC-GYM-CARD-PROOF-1041, NC-GYM-CARD-PROOF-1042, NC-GYM-CARD-PROOF-1044
// @spec NC-GYM-CARD-ENGINE-OPS-031, NC-GYM-CARD-ENGINE-TICK-013
#[test]
fn no_operator_and_no_tick_of_the_handler_allocates_in_any_case_from_the_first_call_on() {
    nothing_allocates();
}

/// A month at rules version 4 in which every approval of the table is held, expires and is cleared after that, by calls of the handler.
// @spec NC-GYM-CARD-ENGINE-TICK-013
#[test]
fn a_step_that_ends_holds_or_posts_a_clearing_after_the_end_allocates_nothing() {
    let params = RunParams { accounts: 20, days: 31, approvals: 50, rules_version: 4, hold_days: 7, ..RunParams::slice(1) };
    let k = RunConstants::new(&params).unwrap();
    let table = StateTable::new(k.slot_count());
    let approvals: Vec<u32> = (0..20).flat_map(|a| (0..50).map(move |n| (a, n))).map(|(a, n)| k.approval(a, n)).collect();
    for &slot in &approvals {
        let mut approval = ApprovalSlot(table.slot(slot));
        approval.set_legs(1);
        approval.set_response(1);
        approval.set_request_amount(100);
    }
    let mut handler = Settlement::new(k);
    let mut hours = (0..=31 * 24).map(|hour| k.start_ns() + hour * 3_600_000_000_000);
    let states = |state: u8| approvals.iter().filter(|&&slot| ApprovalSlot(table.slot(slot)).state() == state).count();
    let mut steps = |handler: &mut Settlement, count: usize| counted(|| hours.by_ref().take(count).for_each(|ts| handler.on_tick(1, ts, &table))).1;
    assert_eq!((steps(&mut handler, 7 * 24), states(1)), (0, 1_000), "held");
    assert_eq!((steps(&mut handler, 1), states(4)), (0, 1_000), "expired");
    for &slot in &approvals {
        let mut approval = ApprovalSlot(table.slot(slot));
        approval.set_legs(3);
        approval.set_clearing_amount(101);
    }
    assert_eq!((steps(&mut handler, usize::MAX), states(4)), (0, 1_000));
    assert!(approvals.iter().all(|&slot| ApprovalSlot(table.slot(slot)).flags() == 6), "posted after the end and above the approval");
}

// @spec NC-GYM-CARD-PROOF-958, NC-GYM-CARD-PROOF-963, NC-GYM-CARD-PROOF-1043, NC-GYM-CARD-PROOF-1315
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
const LIMITS: usize = 3;
/// The ingress position of a leg of `hostile` that reaches every operator. `card.edge` rejects the two records before it.
const BEHIND_A_REJECTION: usize = 1151;

fn defective_subjects(short: &[WireRecord], limits: &[WireRecord]) -> Vec<Row> {
    let row = |ids, defect, stream, shape, findings: &[&str]| Row { ids, defect, stream, shape, findings: findings.iter().map(|f| f.to_string()).collect() };
    let of_each = |what: &str| OPERATORS.map(|o| what.replace('*', o));
    // `short` is well formed: every data record reaches every operator, and every TICK the handler.
    let position = |at: u64| short.iter().enumerate().filter(|(_, r)| r.status_flag == status::NORMAL).nth(at as usize - 1).unwrap().0;
    let tick_id = |at: u64| short.iter().filter(|r| r.status_flag == status::TICK).nth(at as usize - 1).unwrap().sequence_id;
    let kinds = [Request::New, Request::Zeroed, Request::Resize];
    let one = |index: usize, position: usize| format!("{} made 1 allocation, the first at ingress position {position}", OPERATORS[index]);
    let mut rows = vec![];
    for (ids, handler, record, tick) in [(["D1", "D2", "D3"], "D4", 1, 1), (["D5", "D6", "D7"], "D8", 100, 10)] {
        for shape in [ONE_VERIFIED, THREE_VERIFIED] {
            for (index, id) in ids.into_iter().enumerate() {
                let defect = Defect::OperatorAllocates { index, kind: kinds[index], at: record, times: 1, again: None };
                rows.push(row(id, defect, SHORT, shape, &[&one(index, position(record))]));
            }
            let what = format!("Settlement made 1 allocation, the first at TICK {}", tick_id(tick));
            rows.push(row(handler, Defect::HandlerAllocates { at: tick }, SHORT, shape, &[&what]));
        }
    }
    // Without verification a call has every record since the last TICK or CHECKPOINT.
    let hundredth = position(100);
    let call = short[..hundredth].iter().rposition(|r| r.status_flag != status::NORMAL).map_or(0, |control| control + 1);
    assert!(call < hundredth, "the hundredth record is the first of its call");
    let edge = |kind, at, times, again| Defect::OperatorAllocates { index: 0, kind, at, times, again };
    let three = format!("card.edge made 3 allocations, the first at ingress position {}", position(1));
    rows.extend([
        row("D30", edge(Request::New, 1, 2, Some(100)), SHORT, ONE_VERIFIED, &[&three]),
        row("D31", Defect::OperatorAllocatesAtPosition { index: 1, position: BEHIND_A_REJECTION }, HOSTILE, ONE_VERIFIED, &[&one(1, BEHIND_A_REJECTION)]),
        row("D32", edge(Request::New, 100, 1, None), SHORT, ONE, &[&one(0, call)]),
        row("D34", Defect::UndefinedVerdict { at: 100, allocates: true }, SHORT, ONE_VERIFIED, &[&one(2, position(1)), "ended with an error"]),
    ]);
    let lengths = of_each("records handled by *");
    let long = of_each("more than one record in a call of *");
    let single = of_each("never more than one record in a call of *");
    rows.extend([
        row("D9", Defect::Doctored(Output::Egress), SHORT, ONE, &["egress differs"]),
        row("D10", Defect::Doctored(Output::DeadLetters), HOSTILE, ONE, &["dead letters differ", "dead letters differ from the golden"]),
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
        row("D21", Defect::None, MISNAMED, ONE, &["no TICK dealt with as IgnoredOutside", "no TICK dealt with as IgnoredRepeat"]),
        row("D33", Defect::ReportsWindows, SHORT, ONE, &["no TICK dealt with as Noted"]),
        row("D28", Defect::UndefinedVerdict { at: 1, allocates: false }, SHORT, ONE, &["ended with an error"]),
    ]);
    // `limits` is well formed, so its first data record reaches `card.limit`.
    let first = limits.iter().position(|r| r.status_flag == status::NORMAL).unwrap();
    let limit = format!("card.limit made 1 allocation, the first at ingress position {first}");
    for shape in [ONE_OF_FOUR_VERIFIED, FOUR_VERIFIED] {
        rows.push(row("D35", Defect::OperatorAllocates { index: 2, kind: Request::New, at: 1, times: 1, again: None }, LIMITS, shape, &[&limit]));
    }
    rows.extend([
        row("D36", Defect::Built(ONE_OF_FOUR), LIMITS, FOUR, &["threads"]),
        row("D36", Defect::Built(FOUR), LIMITS, ONE_OF_FOUR, &["threads"]),
    ]);
    rows
}

/// The stream of rules version 5 that the defective subjects get.
static OF_VERSION_5: LazyLock<Stream> = LazyLock::new(|| {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(if cfg!(debug_assertions) { "alloc-five-debug" } else { "alloc-five-release" });
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    fixture("limits", &dir)
});

fn subjects() -> Vec<Stream> {
    let named = |name| STREAMS.iter().find(|s| s.name == name).unwrap().clone();
    let short = named("short");
    let misnamed = Stream { name: "ignored-ticks", required: &[Way::Everything, Way::Noted, Way::IgnoredOutside, Way::IgnoredRepeat], ..short.clone() };
    vec![short, named("hostile"), misnamed, OF_VERSION_5.clone()]
}

// @spec NC-GYM-CARD-PROOF-957, NC-GYM-CARD-PROOF-955, NC-GYM-CARD-PROOF-959, NC-GYM-CARD-PROOF-960, NC-GYM-CARD-PROOF-961, NC-GYM-CARD-PROOF-962, NC-GYM-CARD-PROOF-964, NC-GYM-CARD-PROOF-1040, NC-GYM-CARD-PROOF-1041, NC-GYM-CARD-PROOF-1042, NC-GYM-CARD-PROOF-1315
#[test]
fn each_defective_subject_of_a_case_gives_exactly_the_findings_of_its_row() {
    each_row_gives_its_findings();
}

fn each_row_gives_its_findings() {
    let streams = subjects();
    let rows = defective_subjects(&streams[SHORT].records, &streams[LIMITS].records);
    let mut wrong = vec![];
    for Row { ids, defect, stream, shape, findings } in &rows {
        let case = (*stream, *shape);
        let report = run_cases(&streams, &[case], *defect);
        assert_eq!(report.ran, [case], "{ids}");
        assert!(report.findings.iter().all(|f| f.case == Some(case)), "{ids}");
        let found: Vec<&str> = report.findings.iter().map(|f| f.what.as_str()).collect();
        let errors = report.findings.iter().filter(|f| f.what == "ended with an error");
        for error in errors {
            assert!(error.detail.contains("NC-E-OPERATOR-PROTOCOL"), "{ids}: {error:?}");
        }
        if found != *findings {
            wrong.push(format!("{ids} {shape:?}: expected {findings:?}, found {:?}", report.findings));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    // D22 to D27 and D29 are defects of a run of cases and have tests of their own.
    let mut ids: Vec<u32> = rows.iter().map(|r| r.ids[1..].parse().unwrap()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids, (1..=21).chain([28]).chain(30..=36).collect::<Vec<u32>>());
    // Where the table names both partitions, or a case and its reverse, each is there once.
    let shapes = |id: &str| rows.iter().filter(|r| r.ids == id).map(|r| r.shape).collect::<Vec<_>>();
    for id in ["D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8"] {
        assert_eq!(shapes(id), [ONE_VERIFIED, THREE_VERIFIED], "{id}");
    }
    assert_eq!(shapes("D35"), [ONE_OF_FOUR_VERIFIED, FOUR_VERIFIED]);
    assert_eq!(shapes("D36"), [FOUR, ONE_OF_FOUR]);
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

/// Every operator of the chain of version 5 on every row of the limit test, on limits, and on the records the others
/// count, called as the engine calls it; then a TICK that closes a cycle of a limited account.
// @spec NC-GYM-CARD-ENGINE-OPS-078, NC-GYM-CARD-ENGINE-OPS-031, NC-GYM-CARD-ENGINE-OPS-067
#[test]
fn no_operator_of_version_5_and_no_cycle_close_of_a_limited_account_allocates() {
    let params = RunParams { accounts: 2, start_day: 21_184, days: 31, approvals: 64, issuers: 4, rules_version: 5, late_fee_first: 3_000, late_fee_repeat: 4_100, hold_days: 7, run_tag: 5 };
    let k = RunConstants::new(&params).expect("accepted parameters");
    let ts = k.start_ns();
    let leg = |n: u32, issuer: u16| record::Leg { sequence_id: 1, timestamp_ns: ts, amount: 100, account_slot: k.auth(0), approval_slot: k.approval(0, n), merchant: 7, mcc: 5_411, issuer };
    let mut records = vec![record::account_open(1, ts - 1, k.auth(0), 10_000, 1), leg(0, 1).auth_decide()];
    // Set, set again, refused; within, repeated, of another issuer, used up; and the kinds without a part in the limit.
    records.extend([3, 9, 0].map(|limit| record::limit_set(2, ts, k.auth(0), limit)));
    records.extend([leg(0, 1), leg(0, 1), leg(1, 9), leg(3, 1), leg(2, 1), leg(4, 1), leg(40, 1)].map(|l| l.auth_decide()));
    records.extend([leg(3, 1).auth_record(), leg(3, 1).clearing(), record::payment(3, ts, k.ledger(0), k.auth(0), 0, 50)]);
    let table = StateTable::new(k.slot_count());
    let mut verdicts = vec![PASS; records.len()];
    let mut operators = chain(&k);
    assert_eq!(operators.len(), 4);
    for (index, op) in operators.iter_mut().enumerate() {
        let ctx = OpCtx { epoch_id: 0, op_index: index as u32, op_count: 4, abi_version: 1, _reserved: 0 };
        let name = op.info().name;
        // A call ends behind the first record that is refused.
        let ((), made) = counted(|| {
            let mut at = 0;
            while at < records.len() {
                at += op.apply_batch(&ctx, &mut records[at..], &table, &mut verdicts[at..]);
            }
        });
        assert_eq!(made, 0, "{name}");
    }
    let auth = || AuthSlot(table.slot(k.auth(0)));
    assert_eq!((auth().request_limit(), auth().cycle_requests(), auth().limit_next()), (3, 3, 41));
    let mut settlement = Settlement::new(k);
    // The first step of a handler that scans, and the one that closes the cycle.
    let ((), made) = counted(|| (0..=24).for_each(|hour| settlement.on_tick(hour, ts + hour * 3_600_000_000_000, &table)));
    assert_eq!((made, auth().cycle_requests(), auth().limit_next()), (0, 0, 41));
}

/// The set `limits` through the engine from its first record to its last: every call of an operator and of the handler is
/// measured, the limits, the requests they refuse, the expiries and the closes of limited accounts among them.
// @spec NC-GYM-CARD-PROOF-1314, NC-GYM-CARD-ENGINE-OPS-031, NC-GYM-CARD-ENGINE-TICK-013
#[test]
fn nothing_allocates_in_a_run_of_version_5_through_the_engine() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(if cfg!(debug_assertions) { "alloc-limits-debug" } else { "alloc-limits-release" });
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let manifest = world::generate(&WorldParams::limits(), &dir).unwrap();
    let records: Arc<[WireRecord]> = std::fs::read(dir.join("ingress.bin")).unwrap().chunks_exact(128).map(|c| record::from_bytes(c.try_into().unwrap())).collect();
    let constants = run_constants(&manifest).unwrap();
    let reference = run_in_memory(&manifest, records.clone(), &Topology::default(), false).unwrap();
    let table = Image::from_bytes(&reference.export).unwrap();
    let response = |slot: u32| table.slots[64 * slot as usize + 49];
    let requests = (0..constants.accounts()).flat_map(|a| (0..constants.approvals()).map(move |n| (a, n)));
    let refused = requests.filter(|&(a, n)| response(constants.approval(a, n)) == 5).count();
    assert!(refused > 0 && manifest.records.limit_set > 5, "{refused} refused at {} limits", manifest.records.limit_set);
    let control = |r: &&WireRecord| matches!(r.status_flag, status::TICK | status::CHECKPOINT | status::END_OF_STREAM);
    let data = (records.len() - records.iter().filter(control).count()) as u64;
    let run = |(partition, verify): (&'static [usize], bool)| {
        let (world, handled) = (SimWorld::new(), Arc::new(Mutex::new(HandlerLog::default())));
        let logs: [Arc<Mutex<OperatorLog>>; 4] = Default::default();
        let (source, settlement) = Settlement::with_source(constants, SimSource::new(&world, records.clone()));
        let measured = chain(&constants).into_iter().zip(&logs).map(|(inner, log)| -> Box<dyn Operator> {
            Box::new(MeasuredOperator { inner, incoming: vec![], counts_lengths: false, log: log.clone() })
        });
        Pipeline::builder()
            .layout(LAYOUT_ID)
            .profile(PROFILE_ID)
            .slot_count(constants.slot_count())
            .operators(measured.collect::<Vec<_>>())
            .verify_ownership(verify)
            .partition(partition)
            .source(source)
            .sink(SimSink::new(&world, SinkKind::Egress))
            .dlq(SimSink::new(&world, SinkKind::Dlq))
            .storage(SimStorage::new(&world))
            .savepoint(BASE)
            .tick_handler(MeasuredHandler { inner: Box::new(settlement), constants, log: handled.clone() })
            .build()
            .unwrap()
            .run()
            .unwrap();
        let case = format!("{partition:?}, verification {verify}");
        assert!(bytes_of(&world.lock().egress) == reference.egress, "{case}");
        let exported = export_bytes(&Image::from_bytes(&export(&world).unwrap().0).unwrap());
        assert!(exported == reference.export, "{case}");
        let mut threads: Vec<ThreadId> = vec![];
        for (index, log) in logs.iter().enumerate() {
            let log = log.lock().unwrap();
            assert_eq!((log.handled, log.allocations), (data, 0), "operator {index} of {case}");
            assert_eq!(log.longest > 1, !verify, "the longest call of operator {index} of {case} has {} records", log.longest);
            threads.extend(&log.threads);
        }
        threads.sort_by_key(|t| format!("{t:?}"));
        threads.dedup();
        assert_eq!(threads.len(), partition.len(), "{case}");
        let handler = handled.lock().unwrap();
        assert_eq!((handler.calls, handler.allocations), (manifest.records.tick, 0), "{case}");
        (partition, verify)
    };
    let cases: [(&'static [usize], bool); 4] = [(&[4], false), (&[4], true), (&[1, 1, 1, 1], false), (&[1, 1, 1, 1], true)];
    assert_eq!(cases.map(run), cases);
}
