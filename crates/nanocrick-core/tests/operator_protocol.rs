mod common;
use common::*;
use nc_core::nc_abi::{dlq, layout, profile, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::*;
use nc_core::state::StateTable;
use nc_core::NcError;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// What a test operator does with each record.
#[derive(Clone)]
enum Behavior {
    /// Counts into `tx_count` and returns `default`, except `special` on its sequence_id.
    Count { default: Verdict, special: Option<(u64, Verdict)> },
    /// Returns REJECT, without writing, for records with `timestamp_ns == 0`.
    RejectZeroTs { default: Verdict },
    Panic { on_seq: u64, default: Verdict },
}

struct TestOp {
    abi_version: u32,
    layout_id: u8,
    profile_id: u16,
    scratch_mask: u32,
    behavior: Behavior,
}

fn op(index: u32, behavior: Behavior) -> Box<dyn Operator> {
    Box::new(TestOp {
        abi_version: NC_ABI_VERSION,
        layout_id: layout::FRAUD_AUTH,
        profile_id: profile::ACCOUNT,
        scratch_mask: 1 << index,
        behavior,
    })
}

impl Operator for TestOp {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "test.op",
            abi_version: self.abi_version,
            layout_id: self.layout_id,
            profile_id: self.profile_id,
            // Each test chain gives operator k a disjoint 8-byte field: k=0 tx_count bytes 8..15.
            owned_slot_bytes: 0xFFu64 << (8 * (1 + self.scratch_mask.trailing_zeros())),
            owned_scratch_bytes: self.scratch_mask,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        match self.behavior.clone() {
            Behavior::Count { default, special } => {
                if self.scratch_mask == 1 {
                    let a = slot.account();
                    a.set_tx_count(a.tx_count().wrapping_add(1));
                }
                match special {
                    Some((seq, v)) if seq == rec.sequence_id => v,
                    _ => default,
                }
            }
            Behavior::RejectZeroTs { default } => {
                if rec.timestamp_ns == 0 {
                    return REJECT;
                }
                let a = slot.account();
                a.set_tx_count(a.tx_count().wrapping_add(1));
                default
            }
            Behavior::Panic { on_seq, default } => {
                if rec.sequence_id == on_seq {
                    panic!("test operator panic");
                }
                default
            }
        }
    }
}

struct Run {
    result: Result<RunReport, NcError>,
    egress: Vec<WireRecord>,
    dlq: Vec<WireRecord>,
    base: PathBuf,
}

fn build(dir: &Path, ingress: &[WireRecord], ops: Vec<Box<dyn Operator>>, partition: &[usize]) -> Result<Pipeline, NcError> {
    write_records(&dir.join("in.bin"), ingress);
    Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("out.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(ops)
        .partition(partition)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .build()
}

fn run(name: &str, ingress: &[WireRecord], ops: Vec<Box<dyn Operator>>, partition: &[usize]) -> Run {
    let dir = tmpdir(name);
    let result = build(&dir, ingress, ops, partition).and_then(Pipeline::run);
    Run {
        result,
        egress: read_records(&dir.join("out.bin")),
        dlq: read_records(&dir.join("dlq.bin")),
        base: dir.join("sp"),
    }
}

fn expect_fatal(r: &Run, code: &str, violation: &str, op_index: u32, seq: u64) {
    let e = r.result.as_ref().expect_err("run must halt");
    assert_eq!((e.code, e.exit_code), (code, 70));
    assert_eq!(e.violation, Some(violation));
    assert_eq!(e.op_index, Some(op_index));
    assert_eq!(e.sequence_id, Some(seq));
    assert!(r.dlq.iter().all(|d| d.sequence_id != seq), "a Tier-1 violation writes no DLQ record");
    assert!(!file_b(&r.base).exists(), "no savepoint commit after the violation");
}

/// Ingress: data 1..=3, CHECKPOINT 1, data 4..=6, CHECKPOINT 2, EOS.
fn ingress() -> Vec<WireRecord> {
    vec![data(1, 1), data(2, 2), data(3, 3), checkpoint(1), data(4, 4), data(5, 5), data(6, 6), checkpoint(2), eos()]
}

fn chain2(first: Behavior, last: Behavior) -> Vec<Box<dyn Operator>> {
    vec![op(0, first), op(1, last)]
}

const PASSING: Behavior = Behavior::Count { default: PASS, special: None };
const EMITTING: Behavior = Behavior::Count { default: EMIT, special: None };

// @spec NC-CORE-ABI-051
#[test]
fn abi_version_mismatch_fails_construction() {
    let dir = tmpdir("abi-version");
    let bad = Box::new(TestOp { abi_version: 2, layout_id: layout::FRAUD_AUTH, profile_id: profile::ACCOUNT, scratch_mask: 1, behavior: EMITTING });
    let e = build(&dir, &ingress(), vec![bad], &[1]).err().expect("must fail");
    assert_eq!((e.code, e.exit_code), ("NC-E-ABI-MISMATCH", 78));
}

// @spec NC-CORE-ABI-052
#[test]
fn profile_or_layout_mismatch_fails_construction() {
    for (l, p) in [(layout::LOB_ORDER, profile::ACCOUNT), (layout::FRAUD_AUTH, profile::ENTITY)] {
        let dir = tmpdir("profile");
        let bad = Box::new(TestOp { abi_version: NC_ABI_VERSION, layout_id: l, profile_id: p, scratch_mask: 1, behavior: EMITTING });
        let e = build(&dir, &ingress(), vec![bad], &[1]).err().expect("must fail");
        assert_eq!((e.code, e.exit_code), ("NC-E-PROFILE-MISMATCH", 78));
    }
}

// @spec NC-CORE-ABI-053
#[test]
fn first_operator_reject_dead_letters_without_restore() {
    let mut recs = ingress();
    recs[1].timestamp_ns = 0; // seq 2
    let r = run("reject", &recs, chain2(Behavior::RejectZeroTs { default: PASS }, EMITTING), &[2]);
    let rep = r.result.expect("REJECT is not fatal");
    assert_eq!(r.dlq.len(), 1);
    let d = r.dlq[0];
    assert_eq!((d.dlq_op_index, d.dlq_reason), (0, dlq::OPERATOR_REJECT));
    let mut expect = recs[1];
    expect.dlq_op_index = 0;
    expect.dlq_reason = dlq::OPERATOR_REJECT;
    assert_eq!(d, expect, "DLQ record is the byte-exact ingress record plus bytes 45..47");
    assert_eq!(r.egress.len(), 5, "every other data record still flows");
    assert_eq!(rep.records_dlq, 1);
}

// @spec NC-CORE-ABI-054
#[test]
fn misplaced_or_unknown_verdicts_are_fatal_protocol_violations() {
    for partition in [&[2usize][..], &[1, 1][..]] {
        let r = run("bad-verdict", &ingress(), chain2(PASSING, Behavior::Count { default: EMIT, special: Some((5, 7)) }), partition);
        expect_fatal(&r, "NC-E-OPERATOR-PROTOCOL", "bad_verdict", 1, 5);

        let r = run("misplaced-emit", &ingress(), chain2(Behavior::Count { default: PASS, special: Some((5, EMIT)) }, EMITTING), partition);
        expect_fatal(&r, "NC-E-OPERATOR-PROTOCOL", "misplaced_emit", 0, 5);

        let r = run("misplaced-reject", &ingress(), chain2(PASSING, Behavior::Count { default: EMIT, special: Some((5, REJECT)) }), partition);
        expect_fatal(&r, "NC-E-OPERATOR-PROTOCOL", "misplaced_reject", 1, 5);
    }
}

/// Operator 1 of a two-operator chain: runs the records with a PASS incoming verdict as EMIT and
/// writes `rewrite` over the verdict of every record it had to skip (`None`: leaves it unchanged).
struct SkipRewriter {
    rewrite: Option<Verdict>,
}

impl Operator for SkipRewriter {
    fn info(&self) -> OpInfo {
        // The fields `op(1, ..)` would own: slot bytes 16..23 and op_scratch byte 1.
        OpInfo { name: "skip.rewriter", abi_version: NC_ABI_VERSION, layout_id: layout::FRAUD_AUTH, profile_id: profile::ACCOUNT, owned_slot_bytes: 0xFFu64 << 16, owned_scratch_bytes: 1 << 1, algebra: Algebra::default() }
    }
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        EMIT
    }
    fn apply_batch(&mut self, _ctx: &OpCtx, recs: &mut [WireRecord], _state: &StateTable, verdicts: &mut [Verdict]) -> usize {
        for v in verdicts.iter_mut() {
            *v = match (*v, self.rewrite) {
                (PASS, _) => EMIT,
                (skipped, None) => skipped,
                (_, Some(rewritten)) => rewritten,
            };
        }
        recs.len()
    }
}

// @spec NC-CORE-ABI-054, NC-CORE-ABI-055
#[test]
fn a_changed_verdict_on_a_skipped_record_is_a_fatal_protocol_violation() {
    let mut rejected = ingress();
    rejected[1].timestamp_ns = 0; // seq 2: operator 0 rejects it
    // (what operator 0 does to a record, ingress, the record's sequence_id, verdicts operator 1 writes over it)
    let scenarios = [
        ("DROP", ingress(), Behavior::Count { default: PASS, special: Some((5, DROP)) }, 5u64, [PASS, EMIT, REJECT]),
        ("REJECT", rejected, Behavior::RejectZeroTs { default: PASS }, 2, [PASS, DROP, EMIT]),
    ];
    for (what, recs, first, seq, rewrites) in scenarios {
        // Both operators share one stage (`&[2]`): a record dropped or rejected in an earlier stage never reaches a later one.
        // Control: leaving the skipped verdict unchanged is no violation; the record leaves as operator 0 decided.
        let r = run("skipped-control", &recs, vec![op(0, first.clone()), Box::new(SkipRewriter { rewrite: None })], &[2]);
        let rep = r.result.as_ref().unwrap_or_else(|e| panic!("{what}: unchanged verdict must not halt: {e}"));
        assert!(r.egress.iter().all(|e| e.sequence_id != seq), "{what}: the skipped record is not emitted");
        assert_eq!((rep.records_dropped, rep.records_dlq), if what == "DROP" { (1, 0) } else { (0, 1) }, "{what}");
        assert_eq!(r.dlq.iter().any(|d| d.sequence_id == seq), what == "REJECT", "{what}");

        for rewrite in rewrites {
            let r = run("skipped-rewrite", &recs, vec![op(0, first.clone()), Box::new(SkipRewriter { rewrite: Some(rewrite) })], &[2]);
            expect_fatal(&r, "NC-E-OPERATOR-PROTOCOL", "bad_verdict", 1, seq);
            assert!(r.egress.iter().all(|e| e.sequence_id != seq), "{what} rewritten to {rewrite}: the skipped record reaches egress");
        }
    }
}

/// Records which sequence_ids `apply` saw.
struct Probe {
    seen: Arc<Mutex<Vec<u64>>>,
    verdicts: Vec<(u64, Verdict)>,
}

impl Operator for Probe {
    fn info(&self) -> OpInfo {
        OpInfo { name: "probe", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF00, owned_scratch_bytes: 0, algebra: Algebra::default() }
    }
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        self.seen.lock().unwrap().push(rec.sequence_id);
        self.verdicts.iter().find(|(s, _)| *s == rec.sequence_id).map(|(_, v)| *v).unwrap_or(PASS)
    }
}

fn ctx(op_index: u32) -> OpCtx {
    OpCtx { epoch_id: 0, op_index, op_count: 3, abi_version: 1, _reserved: 0 }
}

// @spec NC-CORE-ABI-055
#[test]
fn default_apply_batch_skips_non_pass_and_stops_at_reject() {
    let state = StateTable::new(SLOTS);
    let mut recs = vec![data(1, 1), data(2, 2), data(3, 3), data(4, 4)];

    // Operator j > 0: records whose incoming verdict is not PASS are skipped and keep it.
    let seen = Arc::new(Mutex::new(vec![]));
    let mut p = Probe { seen: seen.clone(), verdicts: vec![] };
    let mut v = vec![PASS, DROP, PASS, PASS];
    assert_eq!(p.apply_batch(&ctx(1), &mut recs, &state, &mut v), 4, "skipped records count toward m");
    assert_eq!(*seen.lock().unwrap(), vec![1, 3, 4]);
    assert_eq!(v[1], DROP);

    // All records skipped: returns n.
    let mut v = vec![DROP; 4];
    assert_eq!(p.apply_batch(&ctx(2), &mut recs, &state, &mut v), 4);

    // Operator 0: stops at the first REJECT; m includes it.
    let seen = Arc::new(Mutex::new(vec![]));
    let mut p = Probe { seen: seen.clone(), verdicts: vec![(2, REJECT)] };
    let mut v = vec![PASS; 4];
    assert_eq!(p.apply_batch(&ctx(0), &mut recs, &state, &mut v), 2);
    assert_eq!(v[1], REJECT);
    assert_eq!(*seen.lock().unwrap(), vec![1, 2]);
}

/// An operator whose batch call processes one record and returns m = 1.
struct OnePerCall;
impl Operator for OnePerCall {
    fn info(&self) -> OpInfo {
        OpInfo { name: "one", abi_version: 1, layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF00, owned_scratch_bytes: 1, algebra: Algebra::default() }
    }
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        EMIT
    }
    fn apply_batch(&mut self, _ctx: &OpCtx, _recs: &mut [WireRecord], _state: &StateTable, verdicts: &mut [Verdict]) -> usize {
        verdicts[0] = EMIT;
        1
    }
}

// @spec NC-CORE-ABI-055
#[test]
fn host_resumes_at_recs_plus_m() {
    let r = run("resume", &ingress(), vec![Box::new(OnePerCall)], &[1]);
    r.result.expect("run");
    let seqs: Vec<u64> = r.egress.iter().map(|e| e.sequence_id).collect();
    assert_eq!(seqs, vec![1, 2, 3, 4, 5, 6], "every record processed exactly once, in order");
}

// @spec NC-CORE-ABI-059
#[test]
fn operator_panic_is_fatal_trap() {
    for partition in [&[2usize][..], &[1, 1][..]] {
        let r = run("panic", &ingress(), chain2(PASSING, Behavior::Panic { on_seq: 5, default: EMIT }), partition);
        expect_fatal(&r, "NC-E-OPERATOR-TRAP", "panic", 1, 5);
    }
}

// @spec NC-CORE-ABI-060
#[test]
fn out_of_range_verdicts_are_never_narrowed() {
    for bad in [4u8, 0x81, 255] {
        let r = run("narrow", &ingress(), vec![op(0, Behavior::Count { default: EMIT, special: Some((2, bad)) })], &[1]);
        expect_fatal(&r, "NC-E-OPERATOR-PROTOCOL", "bad_verdict", 0, 2);
    }
}

/// A batch-native operator (the shape of a Tier-1 C library's `nc_op_apply_batch`): it writes
/// `bad` as the verdict of `sequence_id == seq` and EMIT for every other record it runs, without
/// stopping, and reports the whole batch as processed.
struct BatchVerdicts {
    index: u32,
    seq: u64,
    bad: Verdict,
}
impl Operator for BatchVerdicts {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "batch.verdicts",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: 0xFFu64 << (8 * (1 + self.index)),
            owned_scratch_bytes: 1 << self.index,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        unreachable!("the host calls apply_batch")
    }
    fn apply_batch(&mut self, ctx: &OpCtx, recs: &mut [WireRecord], _state: &StateTable, verdicts: &mut [Verdict]) -> usize {
        for (r, v) in recs.iter().zip(verdicts.iter_mut()) {
            if ctx.op_index > 0 && *v != PASS {
                continue;
            }
            *v = if r.sequence_id == self.seq { self.bad } else { EMIT };
        }
        recs.len()
    }
}

/// Out-of-range `u8` verdicts written into `verdicts[i]` by a batch call, anywhere in the batch and
/// at any chain index, halt the run; none is read as the in-range verdict a narrowing, masking
/// (`v & 3`) or clamping (`min(v, 3)`) host would see.
// @spec NC-CORE-ABI-060
#[test]
fn out_of_range_batch_verdicts_are_never_narrowed() {
    for bad in [4u8, 0x81, 0xFE, 0xFF] {
        let r = run("narrow-batch", &ingress(), vec![Box::new(BatchVerdicts { index: 0, seq: 5, bad })], &[1]);
        expect_fatal(&r, "NC-E-OPERATOR-PROTOCOL", "bad_verdict", 0, 5);
        for partition in [&[2usize][..], &[1, 1][..]] {
            let ops: Vec<Box<dyn Operator>> = vec![op(0, PASSING), Box::new(BatchVerdicts { index: 1, seq: 5, bad })];
            let r = run("narrow-batch-chain", &ingress(), ops, partition);
            expect_fatal(&r, "NC-E-OPERATOR-PROTOCOL", "bad_verdict", 1, 5);
        }
    }
}

// @spec NC-CORE-ABI-062
#[test]
fn halt_writes_nothing_further_and_reports_counters() {
    let r = run("halt", &ingress(), vec![op(0, Behavior::Count { default: EMIT, special: Some((5, 9)) })], &[1]);
    let e = r.result.as_ref().unwrap_err();
    assert_eq!(e.violation, Some("bad_verdict"));
    let seqs: Vec<u64> = r.egress.iter().map(|x| x.sequence_id).collect();
    assert!(seqs.iter().all(|&s| s < 5), "nothing at or after the offending record reaches egress: {seqs:?}");
    assert!(seqs.starts_with(&[1, 2, 3]), "records before the last synced barrier stay durable");
    assert!(r.dlq.is_empty());
    let rep = e.report.as_ref().expect("this run's counters up to the halt");
    assert_eq!(rep.stop, StopReason::Error);
    assert_eq!(rep.epochs_committed, 1);
    assert!(rep.records_in >= 5 && rep.records_in <= 6, "records_in counts up to the halt: {}", rep.records_in);
    let h = read_header(&file_a(&r.base));
    assert_eq!(h.epoch_id, 1, "the epoch-1 savepoint is untouched");
}
