//! Stage threads, SPSC stage rings, barriers and the terminal stage (runtime-design §2–4).
use super::{current_record, set_current_record, violation_of, Config, OpInfo, OpenStore, Operator, RunReport, Sink, Source, StopReason, TickHandler, Verdict, DROP, EMIT, PASS, REJECT};
use crate::forms::{dlq_record, egress_record};
use crate::restore::{check_ingress, prepare_sinks};
use crate::savepoint::{CommitHeader, Committer, Expect};
use crate::state::{DirtyBitmap, StateTable};
use crate::validate::{validate, ValidationCtx};
use crate::phases::{self, Phase};
use crate::NcError;
use nc_abi::{bytemuck, dlq, status, OpCtx, WireRecord, NC_ABI_VERSION, NC_DLQ_OP_HOST};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use super::ring;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};

/// Where a record stands in the chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    /// Still flowing through operators.
    Live,
    /// Dead-lettered; `rec` already holds the DLQ form.
    Dead,
    DoneEmit,
    DoneDrop,
    Tick,
    EndOfStream,
}

/// One ring element: the record, its absolute ingress position and its fate.
struct Envelope {
    rec: WireRecord,
    index: u64,
    fate: Fate,
}

enum Msg {
    Rec(Envelope),
    /// A valid CHECKPOINT, carrying the private dirty bitmaps of the stages it passed and the
    /// source's sidecar cursor that stage 0 read for it.
    Barrier(Envelope, Vec<DirtyBitmap>, u64),
    /// A valid TICK in a pipeline with a tick handler: a drain point like a barrier.
    Tick(Envelope),
    /// Clean end of input at a record boundary.
    EndOfInput,
    /// End of input with a partial trailing record.
    Truncated(NcError),
}

impl Msg {
    /// Batch boundary: nothing after it belongs in the same sub-batch.
    fn is_boundary(&self) -> bool {
        match self {
            Msg::Rec(e) => e.fate == Fate::EndOfStream,
            _ => true,
        }
    }
}

/// Completion signal from the terminal stage to stage 0, after a barrier or a handled TICK.
enum Ack {
    Committed(u64),
    Ticked,
    Stop,
}

/// A stage's failure: a fault at a record (or none), or an abort caused by another stage.
enum StageErr {
    Fault(NcError, Option<u64>),
    Aborted,
}

impl From<NcError> for StageErr {
    fn from(e: NcError) -> Self {
        StageErr::Fault(e, None)
    }
}

#[derive(Default, Clone, Copy)]
struct Counters {
    records_in: u64,
    records_out: u64,
    records_dlq: u64,
    records_dropped: u64,
    records_control: u64,
    epochs_committed: u64,
    last_committed: u64,
}

// ---------------------------------------------------------------- operators

struct StageOp {
    op: Box<dyn Operator>,
    info: OpInfo,
    index: u32,
    /// Slot bytes compared around each call under `--verify-ownership`.
    check_slot: u64,
    /// Record bytes (bit i = byte i of 128) compared around each call.
    check_rec: u128,
}

/// The operators of one stage and its private dirty bitmap.
struct Core<'s> {
    ops: Vec<StageOp>,
    op_count: u32,
    last_stage: bool,
    state: &'s StateTable,
    bitmap: DirtyBitmap,
    epoch: u64,
    verify: bool,
    recs: Vec<WireRecord>,
    verdicts: Vec<Verdict>,
    incoming: Vec<Verdict>,
    live: Vec<usize>,
}

fn protocol(k: u32, rec: &WireRecord, index: u64, code: &'static str, violation: &'static str) -> StageErr {
    let mut e = NcError::new(code, format!("operator {k}: {violation} on sequence_id {}", rec.sequence_id));
    e.op_index = Some(k);
    e.sequence_id = Some(rec.sequence_id);
    e.violation = Some(violation);
    StageErr::Fault(e, Some(index))
}

fn rec_mask_outside_scratch(owned_scratch: u32) -> u128 {
    let mut m = u128::MAX;
    for k in 0..16 {
        if owned_scratch >> k & 1 == 1 {
            m &= !(1u128 << (48 + k));
        }
    }
    m
}

fn rec_differs(a: &WireRecord, b: &WireRecord, mask: u128) -> bool {
    let (a, b) = (bytemuck::bytes_of(a), bytemuck::bytes_of(b));
    (0..128).any(|i| mask >> i & 1 == 1 && a[i] != b[i])
}

fn slot_differs(a: &[u8; 64], b: &[u8; 64], mask: u64) -> bool {
    (0..64).any(|i| mask >> i & 1 == 1 && a[i] != b[i])
}

impl<'s> Core<'s> {
    #[allow(clippy::too_many_arguments)]
    /// The per-batch buffers are sized for `batch_size` records up front: a sub-batch never holds
    /// more, so steady-state processing never grows them (NC-CORE-RT-033).
    // @spec NC-CORE-RT-033
    fn new(ops: Vec<(Box<dyn Operator>, OpInfo, u32)>, all_owned: u64, multi_stage: bool, op_count: u32, last_stage: bool, state: &'s StateTable, epoch: u64, verify: bool, batch_size: usize) -> Self {
        let stage_owned: u64 = ops.iter().map(|(_, i, _)| i.owned_slot_bytes).fold(0, |a, b| a | b);
        let ops = ops
            .into_iter()
            .map(|(op, info, index)| {
                let check_slot = if multi_stage { !all_owned | (stage_owned & !info.owned_slot_bytes) } else { !info.owned_slot_bytes };
                StageOp { op, info, index, check_slot, check_rec: rec_mask_outside_scratch(info.owned_scratch_bytes) }
            })
            .collect();
        Core {
            ops,
            op_count,
            last_stage,
            state,
            bitmap: DirtyBitmap::new(state.slot_count()),
            epoch,
            verify,
            recs: Vec::with_capacity(batch_size),
            verdicts: Vec::with_capacity(batch_size),
            incoming: Vec::with_capacity(batch_size),
            live: Vec::with_capacity(batch_size),
        }
    }

    /// Operator-major execution of one sub-batch over its LIVE records.
    // @spec NC-CORE-RT-014, NC-CORE-RT-016, NC-CORE-RT-017, NC-CORE-RT-013, NC-CORE-ABI-053, NC-CORE-ABI-054, NC-CORE-ABI-055, NC-CORE-ABI-059, NC-CORE-ABI-060, NC-CORE-STATE-003
    ///
    /// When an operator faults at live position `r`, the stage's later operators still run over
    /// the records before `r` and an earlier fault among them replaces it (NC-CORE-RT-043,
    /// NC-CORE-ABI-062). On `Err` the batch is cut just before the faulting record and the records
    /// before it carry their final fate, so the caller can still hand them downstream.
    fn process(&mut self, batch: &mut Vec<Msg>) -> Result<(), StageErr> {
        self.live.clear();
        self.recs.clear();
        for (i, m) in batch.iter().enumerate() {
            if let Msg::Rec(e) = m {
                if e.fate == Fate::Live {
                    self.live.push(i);
                    self.recs.push(e.rec);
                    self.bitmap.mark(e.rec.domain_id);
                }
            }
        }
        let total = self.live.len();
        let mut n = total;
        let mut fault: Option<StageErr> = None;
        if n == 0 {
            return Ok(());
        }
        self.verdicts.clear();
        self.verdicts.resize(total, PASS);
        let index_of = |batch: &[Msg], li: usize| match &batch[li] {
            Msg::Rec(e) => e.index,
            _ => unreachable!(),
        };
        for so in self.ops.iter_mut() {
            let k = so.index;
            let ctx = OpCtx { epoch_id: self.epoch, op_index: k, op_count: self.op_count, abi_version: NC_ABI_VERSION, _reserved: 0 };
            self.incoming.clear();
            self.incoming.extend_from_slice(&self.verdicts);
            let mut start = 0;
            let mut found: Option<(StageErr, usize)> = None;
            while start < n {
                let len = if self.verify { 1 } else { n - start };
                if self.verify && self.incoming[start] != PASS {
                    start += 1;
                    continue;
                }
                // Snapshots for --verify-ownership (batch of one record).
                let domain = self.recs[start].domain_id;
                let (rec_before, slot_before) = if self.verify {
                    (self.recs[start], self.state.read_masked(domain, so.check_slot | so.info.owned_slot_bytes))
                } else {
                    (self.recs[start], [0u8; 64])
                };
                set_current_record(usize::MAX);
                let state = self.state;
                let call = catch_unwind(AssertUnwindSafe(|| {
                    so.op.apply_batch(&ctx, &mut self.recs[start..start + len], state, &mut self.verdicts[start..start + len])
                }));
                let m = match call {
                    Ok(m) => m,
                    Err(_) => {
                        let at = current_record();
                        let r = start + if at < len { at } else { 0 };
                        found = Some((protocol(k, &self.recs[r], index_of(batch, self.live[r]), "NC-E-OPERATOR-TRAP", "panic"), r));
                        break;
                    }
                };
                if m == 0 || m > len {
                    let r = start + m.clamp(1, len) - 1;
                    found = Some((protocol(k, &self.recs[r], index_of(batch, self.live[r]), "NC-E-OPERATOR-PROTOCOL", "bad_verdict"), r));
                    break;
                }
                for r in start..start + m {
                    if self.incoming[r] != PASS {
                        // A record the operator had to skip keeps its incoming verdict (NC-CORE-ABI-055).
                        if self.verdicts[r] != self.incoming[r] {
                            found = Some((protocol(k, &self.recs[r], index_of(batch, self.live[r]), "NC-E-OPERATOR-PROTOCOL", "bad_verdict"), r));
                            break;
                        }
                        continue;
                    }
                    if let Some(v) = violation_of(&ctx, self.verdicts[r]) {
                        found = Some((protocol(k, &self.recs[r], index_of(batch, self.live[r]), "NC-E-OPERATOR-PROTOCOL", v), r));
                        break;
                    }
                }
                if found.is_some() {
                    break;
                }
                if self.verify {
                    let slot_after = self.state.read_masked(domain, so.check_slot | so.info.owned_slot_bytes);
                    let rec_after = self.recs[start];
                    let idx = index_of(batch, self.live[start]);
                    if slot_differs(&slot_before, &slot_after, so.check_slot) || rec_differs(&rec_before, &rec_after, so.check_rec) {
                        found = Some((protocol(k, &rec_before, idx, "NC-E-OPERATOR-PROTOCOL", "ownership"), start));
                        break;
                    }
                    if self.verdicts[start] == REJECT && (slot_before != slot_after || rec_before != rec_after) {
                        found = Some((protocol(k, &rec_before, idx, "NC-E-OPERATOR-PROTOCOL", "write_before_reject"), start));
                        break;
                    }
                }
                start += m;
            }
            // `r < n`: the fault is earlier than any fault found so far, so it replaces it.
            if let Some((e, r)) = found {
                n = r;
                fault = Some(e);
            }
        }
        for (li, &bi) in self.live[..n].iter().enumerate() {
            let Msg::Rec(e) = &mut batch[bi] else { unreachable!() };
            match self.verdicts[li] {
                PASS if !self.last_stage => e.rec = self.recs[li],
                PASS | DROP => e.fate = Fate::DoneDrop,
                EMIT => {
                    e.rec = self.recs[li];
                    e.fate = Fate::DoneEmit;
                }
                REJECT => {
                    e.rec = dlq_record(&e.rec, 0, dlq::OPERATOR_REJECT);
                    e.fate = Fate::Dead;
                }
                _ => unreachable!("verdicts are checked above"),
            }
        }
        match fault {
            Some(e) => {
                batch.truncate(self.live[n]);
                Err(e)
            }
            None => Ok(()),
        }
    }
}

// ---------------------------------------------------------------- inputs

/// Stage 0's source reader and host validation.
struct Ingress {
    source: Box<dyn Source>,
    buf: Vec<WireRecord>,
    pos: usize,
    len: usize,
    next_index: u64,
    vctx: ValidationCtx,
    done: bool,
    /// A tick handler is registered: a valid TICK ends the sub-batch as `Msg::Tick`.
    tick_drain: bool,
}

impl Ingress {
    /// The next sub-batch: validated records up to a barrier, END_OF_STREAM, end of input or
    /// the end of the read buffer. The source is pulled again only once every record of the
    /// previous pull has been validated and handed on.
    // @spec NC-CORE-RT-020, NC-CORE-RT-024, NC-CORE-RT-025, NC-CORE-RT-026, NC-CORE-RT-064, NC-CORE-RT-084
    fn next(&mut self, out: &mut Vec<Msg>) -> Result<(), StageErr> {
        if self.done {
            return Ok(());
        }
        if self.pos == self.len {
            self.pos = 0;
            self.len = 0;
            match phases::time(Phase::Read, || self.source.pull(&mut self.buf)) {
                Ok(0) => {
                    self.done = true;
                    out.push(Msg::EndOfInput);
                    return Ok(());
                }
                Ok(n) => self.len = n,
                Err(e) if e.code == "NC-E-INPUT-TRUNCATED" => {
                    self.done = true;
                    out.push(Msg::Truncated(e));
                    return Ok(());
                }
                Err(e) => return Err(e.into()),
            }
        }
        let span = phases::start(Phase::Validate);
        let r = self.validate_buffered(out);
        span.stop();
        r
    }

    /// Validates the buffered records into `out` up to a sub-batch boundary.
    fn validate_buffered(&mut self, out: &mut Vec<Msg>) -> Result<(), StageErr> {
        while self.pos < self.len {
            let rec = self.buf[self.pos];
            self.pos += 1;
            let index = self.next_index;
            self.next_index += 1;
            let env = |rec, fate| Envelope { rec, index, fate };
            match validate(&rec, &self.vctx) {
                Err(reason) => out.push(Msg::Rec(env(dlq_record(&rec, NC_DLQ_OP_HOST, reason), Fate::Dead))),
                Ok(()) => match rec.status_flag {
                    status::NORMAL => out.push(Msg::Rec(env(rec, Fate::Live))),
                    status::TICK if self.tick_drain => {
                        out.push(Msg::Tick(env(rec, Fate::Tick)));
                        return Ok(());
                    }
                    status::TICK => out.push(Msg::Rec(env(rec, Fate::Tick))),
                    status::END_OF_STREAM => {
                        self.done = true;
                        out.push(Msg::Rec(env(rec, Fate::EndOfStream)));
                        return Ok(());
                    }
                    status::CHECKPOINT => {
                        // The sidecar cursor, once per valid barrier and before the next pull
                        // (NC-CORE-RT-064). A barrier envelope's fate is unused: `Msg::Barrier`
                        // itself marks it.
                        let sidecar = self.source.sidecar_offset();
                        out.push(Msg::Barrier(env(rec, Fate::Tick), Vec::new(), sidecar));
                        return Ok(());
                    }
                    _ => unreachable!("validated status"),
                },
            }
        }
        Ok(())
    }
}

enum Input {
    Ingress(Box<Ingress>),
    Ring(ring::Receiver<Msg>),
}

impl Input {
    fn next(&mut self, out: &mut Vec<Msg>, batch_size: usize) -> Result<(), StageErr> {
        match self {
            Input::Ingress(i) => i.next(out),
            Input::Ring(rx) => {
                // Up to a sub-batch of what is ready, ending after a batch boundary (§2, §4).
                let span = phases::start(Phase::RingRecv);
                let got = rx.recv_batch(out, batch_size, Msg::is_boundary).map_err(|_| StageErr::Aborted);
                span.stop();
                got
            }
        }
    }
    fn committed(&mut self, epoch: u64) {
        if let Input::Ingress(i) = self {
            i.vctx.last_committed_epoch = epoch;
        }
    }
}

// ---------------------------------------------------------------- terminal stage

enum Flow {
    Continue,
    Committed(u64),
    Stop(StopReason),
}

/// The terminal stage's sinks and committer.
struct Terminal<'s> {
    sink: Box<dyn Sink>,
    dlq: Box<dyn Sink>,
    store: Box<dyn Committer>,
    state: &'s StateTable,
    out_buf: Vec<WireRecord>,
    dlq_buf: Vec<WireRecord>,
    c: Counters,
    stop_at: Option<u64>,
    ack: Option<SyncSender<Ack>>,
    halted: &'s AtomicBool,
    tick: Option<Box<dyn TickHandler>>,
}

/// SPIKE: monotonic time and counts around the tick handler and the commits, printed under `NC_SPIKE`.
mod spike {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    pub static TICK: AtomicU64 = AtomicU64::new(0);
    pub static TICKS: AtomicU64 = AtomicU64::new(0);
    pub static COMMIT: AtomicU64 = AtomicU64::new(0);
    pub static COMMITS: AtomicU64 = AtomicU64::new(0);
    pub static SINKS: AtomicU64 = AtomicU64::new(0);
    pub static PAGES: AtomicU64 = AtomicU64::new(0);
    pub fn on() -> bool {
        std::env::var_os("NC_SPIKE").is_some()
    }
    pub fn add(c: &AtomicU64, t: std::time::Instant) {
        c.fetch_add(t.elapsed().as_nanos() as u64, Relaxed);
    }
    pub fn print(run: std::time::Instant) {
        let s = |c: &AtomicU64| c.load(Relaxed) as f64 / 1e9;
        eprintln!(
            "SPIKE run {:.3} tick {:.3} ({}) commit {:.3} ({}) barrier_sinks {:.3} pages {}",
            run.elapsed().as_secs_f64(), s(&TICK), TICKS.load(Relaxed), s(&COMMIT), COMMITS.load(Relaxed), s(&SINKS), PAGES.load(Relaxed)
        );
        let phases: Vec<String> = crate::phases::snapshot().iter().map(|(p, n)| format!("{} {:.3}", p.name(), *n as f64 / 1e9)).collect();
        eprintln!("SPIKE phases {}", phases.join(" "));
    }
}

impl Terminal<'_> {
    /// Writes the buffered egress and DLQ records. Once another stage has halted the run nothing
    /// further is written, but the stage keeps running its operators over the records handed to it
    /// (runtime-design §3), so a halt that lands while this batch was being handled discards the
    /// batch's output instead of stopping the stage.
    fn flush(&mut self) -> Result<(), StageErr> {
        if self.halted.load(Ordering::SeqCst) {
            self.out_buf.clear();
            self.dlq_buf.clear();
            return Ok(());
        }
        let span = phases::start(Phase::SinkWrite);
        let pushed = self.sink.push(&self.out_buf).and_then(|()| self.dlq.push(&self.dlq_buf));
        span.stop();
        pushed?;
        self.out_buf.clear();
        self.dlq_buf.clear();
        Ok(())
    }
    /// Flushes and syncs both sinks before a commit or a stop; after a halt the stage stops here
    /// instead, with no sync and no commit.
    fn flush_sync(&mut self) -> Result<(u64, u64), StageErr> {
        if self.halted.load(Ordering::SeqCst) {
            return Err(StageErr::Aborted);
        }
        self.flush()?;
        let span = phases::start(Phase::SinkSync);
        let synced = self.sink.sync().and_then(|e| Ok((e, self.dlq.sync()?)));
        span.stop();
        Ok(synced?)
    }

    /// Writes egress and DLQ in ingress order, counts, commits at barriers, and runs the tick
    /// handler at a drained TICK.
    // @spec NC-CORE-RT-012, NC-CORE-RT-022, NC-CORE-RT-065, NC-CORE-STATE-022, NC-CORE-STATE-024, NC-CORE-RT-027, NC-CORE-RT-028, NC-CORE-RT-083
    fn handle(&mut self, batch: &mut Vec<Msg>, own: &mut DirtyBitmap) -> Result<Flow, StageErr> {
        for m in batch.drain(..) {
            match m {
                Msg::Rec(e) => {
                    self.c.records_in += 1;
                    match e.fate {
                        Fate::DoneEmit => {
                            self.out_buf.push(egress_record(&e.rec));
                            self.c.records_out += 1;
                        }
                        Fate::Dead => {
                            self.dlq_buf.push(e.rec);
                            self.c.records_dlq += 1;
                        }
                        Fate::DoneDrop => self.c.records_dropped += 1,
                        Fate::Tick => self.c.records_control += 1,
                        Fate::EndOfStream => {
                            self.c.records_control += 1;
                            self.flush_sync()?;
                            return Ok(Flow::Stop(StopReason::EndOfStream));
                        }
                        Fate::Live => return Err(NcError::new("NC-E-INVARIANT", "a LIVE record reached the end of the chain").into()),
                    }
                }
                Msg::Barrier(e, mut bitmaps, sidecar) => {
                    self.c.records_in += 1;
                    self.c.records_control += 1;
                    let t0 = std::time::Instant::now();
                    let (egress_off, dlq_off) = self.flush_sync()?;
                    spike::add(&spike::SINKS, t0);
                    let t0 = std::time::Instant::now();
                    bitmaps.push(std::mem::replace(own, DirtyBitmap::new(self.state.slot_count())));
                    phases::time(Phase::CommitMerge, || self.store.merge_barrier(&mut bitmaps));
                    let epoch = e.rec.sequence_id;
                    let h = CommitHeader {
                        epoch_id: epoch,
                        ingress_record_offset: e.index + 1,
                        egress_record_offset: egress_off,
                        dlq_record_offset: dlq_off,
                        barrier_timestamp_ns: e.rec.timestamp_ns,
                        slab_write_offset: sidecar,
                    };
                    let stats = self.store.commit(self.state, &h)?;
                    spike::add(&spike::COMMIT, t0);
                    spike::COMMITS.fetch_add(1, Ordering::Relaxed);
                    spike::PAGES.fetch_add(stats.slot_pages_written, Ordering::Relaxed);
                    self.c.epochs_committed += 1;
                    self.c.last_committed = epoch;
                    if self.stop_at.is_some_and(|e| epoch >= e) {
                        if let Some(a) = &self.ack {
                            let _ = a.send(Ack::Stop);
                        }
                        return Ok(Flow::Stop(StopReason::StopAtEpoch(epoch)));
                    }
                    if let Some(a) = &self.ack {
                        a.send(Ack::Committed(epoch)).map_err(|_| StageErr::Aborted)?;
                    }
                    return Ok(Flow::Committed(epoch));
                }
                Msg::Tick(e) => {
                    self.c.records_in += 1;
                    self.c.records_control += 1;
                    if let Some(h) = self.tick.as_mut() {
                        let state = self.state;
                        let (t, ts) = (e.rec.sequence_id, e.rec.timestamp_ns);
                        let t0 = std::time::Instant::now();
                        state.track_writes();
                        if catch_unwind(AssertUnwindSafe(|| h.on_tick(t, ts, state))).is_err() {
                            let err = NcError::new("NC-E-INVARIANT", format!("tick handler panicked on tick {t}"));
                            return Err(StageErr::Fault(err, Some(e.index)));
                        }
                        spike::add(&spike::TICK, t0);
                        spike::TICKS.fetch_add(1, Ordering::Relaxed);
                        // The pages the handler changed join this stage's private dirty bitmap.
                        state.take_tracked(own);
                    }
                    if let Some(a) = &self.ack {
                        a.send(Ack::Ticked).map_err(|_| StageErr::Aborted)?;
                    }
                }
                Msg::EndOfInput => {
                    self.flush_sync()?;
                    return Ok(Flow::Stop(StopReason::EndOfInput));
                }
                Msg::Truncated(err) => {
                    self.flush_sync()?;
                    return Err(StageErr::Fault(err, None));
                }
            }
        }
        self.flush()?;
        Ok(Flow::Continue)
    }
}

enum Output<'s> {
    Ring { tx: ring::Sender<Msg>, ack: Option<Receiver<Ack>> },
    Terminal(Box<Terminal<'s>>),
}

/// Phases the terminal stage times inside `Terminal::handle`.
const TERMINAL_NESTED: [Phase; 6] = [Phase::SinkWrite, Phase::SinkSync, Phase::CommitMerge, Phase::CommitHash, Phase::CommitWrite, Phase::CommitSync];

/// `Terminal::handle`, timed as `Phase::Terminal` less the phases nested in it.
fn handle_timed(t: &mut Terminal<'_>, batch: &mut Vec<Msg>, own: &mut DirtyBitmap) -> Result<Flow, StageErr> {
    let inner = phases::total(&TERMINAL_NESTED);
    let span = phases::start(Phase::Terminal);
    let r = t.handle(batch, own);
    span.stop_excluding(phases::total(&TERMINAL_NESTED) - inner);
    r
}

/// One stage's loop: next sub-batch, operators, then forward or finalize.
fn run_stage(input: &mut Input, core: &mut Core<'_>, output: &mut Output<'_>, batch_size: usize) -> Result<Option<StopReason>, StageErr> {
    let mut batch: Vec<Msg> = Vec::with_capacity(batch_size + 1);
    loop {
        batch.clear();
        input.next(&mut batch, batch_size)?;
        if batch.is_empty() {
            return Ok(None);
        }
        if let Err(e) = phases::time(Phase::Operators, || core.process(&mut batch)) {
            // Records before the fault are complete for this stage: the next stage still owes them its operators.
            if let Output::Ring { tx, .. } = output {
                let _ = tx.send_all(&mut batch);
            }
            return Err(e);
        }
        let barrier = match batch.last() {
            Some(Msg::Barrier(e, _, _)) => Some(e.rec.sequence_id),
            _ => None,
        };
        let ticked = matches!(batch.last(), Some(Msg::Tick(_)));
        let end = batch.last().is_some_and(|m| m.is_boundary()) && barrier.is_none() && !ticked;
        match output {
            Output::Ring { tx, ack } => {
                if let Some(Msg::Barrier(_, bms, _)) = batch.last_mut() {
                    bms.push(std::mem::replace(&mut core.bitmap, DirtyBitmap::new(core.state.slot_count())));
                }
                let span = phases::start(Phase::RingSend);
                let sent = tx.send_all(&mut batch).map_err(|_| StageErr::Aborted);
                span.stop();
                sent?;
                if let Some(epoch) = barrier {
                    match ack {
                        Some(rx) => match phases::time(Phase::AckWait, || rx.recv()) {
                            Ok(Ack::Committed(e)) => {
                                input.committed(e);
                                core.epoch = e;
                            }
                            Ok(Ack::Ticked) => return Err(NcError::new("NC-E-INVARIANT", "TICK acknowledgement for a barrier").into()),
                            Ok(Ack::Stop) | Err(_) => return Ok(None),
                        },
                        None => core.epoch = epoch,
                    }
                }
                if ticked {
                    if let Some(rx) = ack {
                        match phases::time(Phase::AckWait, || rx.recv()) {
                            Ok(Ack::Ticked) => {}
                            Ok(Ack::Committed(_)) => return Err(NcError::new("NC-E-INVARIANT", "barrier acknowledgement for a TICK").into()),
                            Ok(Ack::Stop) | Err(_) => return Ok(None),
                        }
                    }
                }
                if end {
                    return Ok(None);
                }
            }
            Output::Terminal(t) if t.halted.load(Ordering::SeqCst) => {
                // Another stage faulted: the operators above still ran over this batch, but nothing
                // is written, synced or committed. A stage waiting for an acknowledgement is released.
                if ticked || barrier.is_some() {
                    if let Some(a) = &t.ack {
                        let _ = a.send(Ack::Stop);
                    }
                }
                batch.clear();
            }
            Output::Terminal(t) => match handle_timed(t, &mut batch, &mut core.bitmap)? {
                Flow::Continue => {}
                Flow::Committed(e) => {
                    input.committed(e);
                    core.epoch = e;
                }
                Flow::Stop(reason) => return Ok(Some(reason)),
            },
        }
    }
}

// ---------------------------------------------------------------- run

fn report(c: &Counters, restored_epoch: u64, stop: StopReason) -> RunReport {
    RunReport {
        records_in: c.records_in,
        records_out: c.records_out,
        records_dlq: c.records_dlq,
        records_dropped: c.records_dropped,
        records_control: c.records_control,
        epochs_committed: c.epochs_committed,
        last_epoch: if c.epochs_committed > 0 { c.last_committed } else { restored_epoch },
        stop,
    }
}

/// Restores the savepoint pair, then runs the stages. The restore follows state-design §6: the
/// store's restore (stale `.tmp` removal, validation, selection, config compare, load), the
/// ingress check, the sink truncation, then `Source::restore_sidecar`, all timed as the `restore`
/// phase, and only then the `--stop-at-epoch E <= restored epoch` check.
// @spec NC-CORE-RT-066, NC-CORE-RT-067, NC-CORE-RT-068, NC-CORE-RT-073, NC-CORE-RT-075, NC-CORE-RT-043, NC-CORE-STATE-076
#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    cfg: Config,
    open_store: OpenStore,
    mut source: Box<dyn Source>,
    mut sink: Box<dyn Sink>,
    mut dlq: Box<dyn Sink>,
    ops: Vec<Box<dyn Operator>>,
    infos: Vec<OpInfo>,
    tick: Option<Box<dyn TickHandler>>,
) -> Result<RunReport, NcError> {
    let run_start = std::time::Instant::now();
    if spike::on() {
        phases::enable();
    }
    let state = StateTable::new(cfg.slot_count);
    let restore = phases::start(Phase::Restore);
    // Selection touches nothing but the savepoint files: the sinks and the sidecar are touched
    // only after an image is selected or a fresh start is decided.
    let (store, restored) = open_store(&cfg.savepoint, &Expect { slot_count: cfg.slot_count, profile_id: cfg.profile_id }, &state)?;
    let rh = restored.as_ref().map(|r| r.header);
    let restored_epoch = rh.map_or(0, |h| h.epoch_id);
    // After the selection every error exit reports `last_epoch` = the restored epoch.
    let selected = |mut e: NcError| {
        e.report = Some(Box::new(report(&Counters::default(), restored_epoch, StopReason::Error)));
        e
    };
    let start = check_ingress(source.as_mut(), rh.as_ref()).map_err(selected)?;
    prepare_sinks(sink.as_mut(), dlq.as_mut(), rh.as_ref()).map_err(selected)?;
    source.restore_sidecar(rh.map_or(0, |h| h.slab_write_offset)).map_err(selected)?;
    restore.stop();
    // From here on the restore has completed (runtime-design §5.1: the phases line is written).
    let restored_ok = |mut e: NcError| {
        e.after_restore = true;
        e
    };
    // Checked after the whole restore (runtime-design §7 error precedence step 5).
    if let Some(e) = cfg.stop_at_epoch {
        if e <= restored_epoch {
            return Err(restored_ok(selected(NcError::new("NC-E-USAGE", format!("--stop-at-epoch {e} is not after the restored epoch {restored_epoch}")))));
        }
    }

    // Split the chain into stages.
    let op_count = ops.len() as u32;
    let all_owned = infos.iter().fold(0u64, |a, i| a | i.owned_slot_bytes);
    let s_count = cfg.partition.len();
    let mut chain = ops.into_iter().zip(infos).enumerate().map(|(k, (op, info))| (op, info, k as u32));
    let mut cores: Vec<Core<'_>> = cfg
        .partition
        .iter()
        .enumerate()
        .map(|(si, &size)| Core::new(chain.by_ref().take(size).collect(), all_owned, s_count > 1, op_count, si + 1 == s_count, &state, restored_epoch, cfg.verify_ownership, cfg.batch_size))
        .collect();

    let halted = AtomicBool::new(false);
    let ingress = Box::new(Ingress {
        source,
        buf: vec![<WireRecord as bytemuck::Zeroable>::zeroed(); cfg.batch_size],
        pos: 0,
        len: 0,
        next_index: start,
        vctx: ValidationCtx { layout_id: cfg.layout_id, slot_count: cfg.slot_count, last_committed_epoch: restored_epoch },
        done: false,
        tick_drain: tick.is_some(),
    });

    // Rings between adjacent stages and the committer's ack channel to stage 0.
    let mut inputs: Vec<Input> = vec![Input::Ingress(ingress)];
    let mut ring_txs: Vec<ring::Sender<Msg>> = Vec::new();
    for _ in 1..s_count {
        let (tx, rx) = ring::channel::<Msg>(cfg.ring_capacity);
        ring_txs.push(tx);
        inputs.push(Input::Ring(rx));
    }
    let (ack_tx, ack_rx) = if s_count > 1 {
        let (t, r) = sync_channel::<Ack>(1);
        (Some(t), Some(r))
    } else {
        (None, None)
    };
    let terminal = Box::new(Terminal {
        sink,
        dlq,
        store,
        state: &state,
        out_buf: Vec::with_capacity(cfg.batch_size),
        dlq_buf: Vec::with_capacity(cfg.batch_size),
        c: Counters { last_committed: restored_epoch, ..Counters::default() },
        stop_at: cfg.stop_at_epoch,
        ack: ack_tx,
        halted: &halted,
        tick,
    });
    let mut outputs: Vec<Output<'_>> = Vec::new();
    let mut ack_rx = ack_rx;
    for tx in ring_txs {
        outputs.push(Output::Ring { tx, ack: ack_rx.take() });
    }
    outputs.push(Output::Terminal(terminal));

    type StageResult = (Result<Option<StopReason>, StageErr>, Option<Counters>);
    let batch_size = cfg.batch_size;
    let halted_ref = &halted;
    let results: Vec<StageResult> = std::thread::scope(|s| {
        let handles: Vec<_> = inputs
            .into_iter()
            .zip(cores.drain(..))
            .zip(outputs)
            .map(|((mut input, mut core), mut output)| {
                s.spawn(move || {
                    let r = run_stage(&mut input, &mut core, &mut output, batch_size);
                    if matches!(r, Err(StageErr::Fault(..))) {
                        halted_ref.store(true, Ordering::SeqCst);
                    }
                    let counters = match &output {
                        Output::Terminal(t) => Some(t.c),
                        Output::Ring { .. } => None,
                    };
                    (r, counters)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap_or_else(|_| (Err(StageErr::Fault(NcError::new("NC-E-INVARIANT", "stage thread panicked"), None)), None))).collect()
    });

    if spike::on() {
        spike::print(run_start);
    }
    let counters = results.iter().find_map(|(_, c)| *c).unwrap_or_default();
    // The fault at the earliest ingress position decides the error.
    let mut primary: Option<(NcError, Option<u64>)> = None;
    let mut stop = None;
    for (r, _) in results {
        match r {
            Ok(Some(reason)) => stop = Some(reason),
            Ok(None) | Err(StageErr::Aborted) => {}
            Err(StageErr::Fault(e, idx)) => {
                let better = match &primary {
                    None => true,
                    Some((_, p)) => idx.unwrap_or(u64::MAX) < p.unwrap_or(u64::MAX),
                };
                if better {
                    primary = Some((e, idx));
                }
            }
        }
    }
    if let Some((mut e, idx)) = primary {
        let mut rep = report(&counters, restored_epoch, StopReason::Error);
        if let Some(i) = idx {
            rep.records_in = i - start + 1;
        }
        e.report = Some(Box::new(rep));
        return Err(restored_ok(e));
    }
    match stop {
        Some(reason) => Ok(report(&counters, restored_epoch, reason)),
        None => Err(restored_ok(selected(NcError::new("NC-E-INVARIANT", "pipeline stages stopped without a stop reason")))),
    }
}
