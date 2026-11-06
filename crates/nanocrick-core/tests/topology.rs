//! Entity-indexed savepoints restore under any chain and partition of their profile
//! (state-design §10, runtime-design §4).
mod common;
use common::*;
use nc_core::nc_abi::{layout, profile, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::*;
use nc_core::state::StateTable;
use nc_core::NcError;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Operator `A<k>` of the committing chain: `A0` adds `primary_value` to bytes 0..7 and rejects a
/// negative amount, `A1` counts into bytes 8..15 and drops every fifth record of a domain, `A2`
/// keeps the last timestamp in bytes 16..23. The last operator of the chain emits.
struct A(u32);

impl Operator for A {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "topo.a",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: 0xFFu64 << (8 * self.0),
            owned_scratch_bytes: 1 << self.0,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, ctx: &OpCtx, r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
        let last = ctx.op_index + 1 == ctx.op_count;
        match self.0 {
            0 if r.primary_value < 0 => return REJECT,
            0 => s.set_i64(0, s.get_i64(0).wrapping_add(r.primary_value)),
            1 => {
                let n = s.get_u64(8) + 1;
                s.set_u64(8, n);
                if n % 5 == 0 {
                    return DROP;
                }
            }
            _ => s.set_u64(16, r.timestamp_ns),
        }
        if last {
            EMIT
        } else {
            PASS
        }
    }
}

/// First reads of bytes 40..47 by operator `B`, per domain.
type Reads = Arc<Mutex<BTreeMap<u32, u64>>>;

/// The added operator `B`: owns ACCOUNT bytes 40..47 (profile slack), records what it reads there
/// the first time it sees a domain, then counts into them.
struct B {
    reads: Reads,
}

impl Operator for B {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "topo.b",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: 0xFFu64 << 40,
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, ctx: &OpCtx, r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
        let v = s.get_u64(40);
        self.reads.lock().unwrap().entry(r.domain_id).or_insert(v);
        s.set_u64(40, v + 1);
        if ctx.op_index + 1 == ctx.op_count {
            EMIT
        } else {
            PASS
        }
    }
}

/// Chain A of `n` operators, plus `B` at the end when `reads` is given.
fn chain(n: u32, reads: Option<&Reads>) -> Vec<Box<dyn Operator>> {
    let mut v: Vec<Box<dyn Operator>> = (0..n).map(|k| Box::new(A(k)) as Box<dyn Operator>).collect();
    if let Some(r) = reads {
        v.push(Box::new(B { reads: r.clone() }));
    }
    v
}

#[derive(Clone, Copy, Debug)]
struct Cfg<'a> {
    partition: &'a [usize],
    batch: usize,
    ring: usize,
}

/// Three epochs over 40 domains spread across the table: data, negative amounts (operator REJECT),
/// poison records (host DLQ), then END_OF_STREAM.
fn stream() -> Vec<WireRecord> {
    let mut v = Vec::new();
    let mut seq = 0u64;
    for epoch in 1..=3 {
        for i in 0..60u64 {
            seq += 1;
            let mut r = data(seq, ((seq * 997 + i) % 40 * 73) as u32);
            r.primary_value = (seq as i64 * 13) % 500 - if seq % 11 == 0 { 600 } else { 0 };
            if seq % 17 == 0 {
                r.status_flag = 0xEE;
            }
            v.push(r);
        }
        v.push(checkpoint(epoch));
    }
    v.push(eos());
    v
}

fn run(d: &Path, ops: Vec<Box<dyn Operator>>, c: Cfg, stop_at: Option<u64>, tick: Option<Box<dyn FnMut(u64, u64, &StateTable) + Send>>) -> Result<RunReport, NcError> {
    let mut b = Pipeline::builder()
        .source(FileSource::open(&d.join("in.bin")).unwrap())
        .sink(FileSink::open(&d.join("out.bin")).unwrap())
        .dlq(FileSink::open(&d.join("dlq.bin")).unwrap())
        .savepoint(d.join("sp"))
        .operators(ops)
        .partition(c.partition)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(SLOTS)
        .batch_size(c.batch)
        .ring_capacity(c.ring);
    if let Some(e) = stop_at {
        b = b.stop_at_epoch(e);
    }
    if let Some(t) = tick {
        b = b.tick_handler(t);
    }
    b.build()?.run()
}

fn fresh(name: &str, recs: &[WireRecord]) -> PathBuf {
    let d = tmpdir(name);
    write_records(&d.join("in.bin"), recs);
    d
}

/// (egress, DLQ, export) bytes of the run in `d`.
fn outputs(d: &Path) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let ex = d.join("export.bin");
    nc_core::savepoint::export(&d.join("sp"), &ex).unwrap();
    (std::fs::read(d.join("out.bin")).unwrap(), std::fs::read(d.join("dlq.bin")).unwrap(), std::fs::read(ex).unwrap())
}

fn slot_of(export: &[u8], d: u32) -> &[u8] {
    &export[4096 + d as usize * 64..4096 + d as usize * 64 + 64]
}

const ONE_STAGE: Cfg = Cfg { partition: &[3], batch: 4096, ring: 1024 };

/// A savepoint restores whatever chain, owned-byte masks, partition, batch size and ring capacity
/// the restoring pipeline is configured with (same profile and slot count).
// @spec NC-CORE-STATE-069
#[test]
fn restore_succeeds_under_any_chain_partition_batch_and_ring() {
    let recs = stream();
    let restorers: Vec<(&str, u32, bool, &[usize])> = vec![
        ("A", 3, false, &[3]),
        ("A", 3, false, &[1, 2]),
        ("A", 3, false, &[1, 1, 1]),
        ("A+B", 3, true, &[4]),
        ("A+B", 3, true, &[1, 1, 1, 1]),
        ("first two of A", 2, false, &[1, 1]),
        ("B alone", 0, true, &[1]),
    ];
    for (what, n, b, partition) in restorers {
        for (batch, ring) in [(1, 2), (7, 1024), (4096, 2)] {
            let d = fresh("any-chain", &recs);
            run(&d, chain(3, None), ONE_STAGE, Some(1), None).unwrap();
            let reads = Reads::default();
            let rep = run(&d, chain(n, b.then_some(&reads)), Cfg { partition, batch, ring }, None, None).unwrap_or_else(|e| panic!("{what} {partition:?} batch {batch} ring {ring}: {e}"));
            assert_eq!((rep.epochs_committed, rep.last_epoch), (2, 3), "{what} {partition:?} batch {batch} ring {ring}");
        }
    }
}

/// Restore requires no slot byte to hold any particular value: bytes that no operator of the
/// restoring chain owns, written non-zero by the committing pipeline's tick handler, restore and
/// stay exactly as written, and an added operator owning some of them reads what was written.
// @spec NC-CORE-STATE-070
#[test]
fn restore_requires_no_slot_byte_to_hold_a_particular_value() {
    let mut recs = stream();
    let mut t = control(nc_core::nc_abi::status::TICK, 1);
    t.timestamp_ns = 5;
    recs.insert(10, t);
    let d = fresh("any-bytes", &recs);
    let scribble = |_t: u64, _ts: u64, s: &StateTable| {
        for dom in 0..SLOTS as u32 {
            let mut b = s.read_slot(dom);
            for (i, x) in b.iter_mut().enumerate().skip(35) {
                *x = (dom as u8).wrapping_mul(7) ^ i as u8 | 1;
            }
            s.write_slot(dom, &b);
        }
    };
    run(&d, chain(3, None), ONE_STAGE, Some(1), Some(Box::new(scribble))).unwrap();
    let committed = std::fs::read(file_a(&d.join("sp"))).unwrap();
    let reads = Reads::default();
    run(&d, chain(3, Some(&reads)), Cfg { partition: &[1, 1, 2], batch: 7, ring: 2 }, None, None).unwrap();
    let ex = outputs(&d).2;
    for dom in 0..SLOTS as u32 {
        let (before, after) = (slot_of(&committed, dom), slot_of(&ex, dom));
        assert_eq!(&after[35..40], &before[35..40], "domain {dom}: unowned reserved bytes kept");
        assert_eq!(&after[48..64], &before[48..64], "domain {dom}: unowned slack kept");
        if !reads.lock().unwrap().contains_key(&dom) {
            assert_eq!(&after[40..48], &before[40..48], "domain {dom}");
        }
    }
    for (dom, v) in reads.lock().unwrap().iter() {
        assert_eq!(*v, u64::from_le_bytes(slot_of(&committed, *dom)[40..48].try_into().unwrap()), "domain {dom}: B reads the committed bytes");
    }
}

/// An ACCOUNT chain that adds an operator owning reserved bytes restores a savepoint of a chain
/// in which no operator owned them, and the added operator reads zero there in every slot it
/// visits, the slots the committing chain touched included, until it writes them.
// @spec NC-CORE-STATE-072
#[test]
fn an_added_operator_claims_slack_bytes_and_reads_zero_in_them() {
    let recs = stream();
    // (committing chain length and partition, restoring A+B partitions)
    let cases: [(u32, &[usize], &[&[usize]]); 2] = [(2, &[2], &[&[1, 1, 1], &[3]]), (3, &[3], &[&[1, 1, 1, 1], &[1, 1, 2], &[4]])];
    for (n, commit_part, restore_parts) in cases {
        for restore_part in restore_parts {
            for stop in [1, 2] {
                let what = format!("A of {n} under {commit_part:?}, A+B under {restore_part:?}, restored after epoch {stop}");
                let d = fresh("slack-claim", &recs);
                run(&d, chain(n, None), Cfg { partition: commit_part, batch: 4096, ring: 1024 }, Some(stop), None).unwrap();
                let committed = std::fs::read(if stop == 1 { file_a(&d.join("sp")) } else { file_b(&d.join("sp")) }).unwrap();
                let touched: Vec<u32> = (0..SLOTS as u32).filter(|&dom| slot_of(&committed, dom)[..24].iter().any(|&b| b != 0)).collect();
                assert!(touched.len() >= 10, "{what}: the committing chain touched {} slots", touched.len());
                let reads = Reads::default();
                run(&d, chain(n, Some(&reads)), Cfg { partition: restore_part, batch: 7, ring: 2 }, None, None).unwrap();
                let reads = reads.lock().unwrap();
                assert!(touched.iter().filter(|d| reads.contains_key(d)).count() >= 10, "{what}: B visited slots the committing chain touched");
                assert!(reads.values().all(|&v| v == 0), "{what}: B read non-zero slack: {reads:?}");
            }
        }
    }
}

/// A restored run under another partition, batch size or ring capacity of the same chain ends with
/// the egress, DLQ and export of an uninterrupted run under the committing configuration.
// @spec NC-CORE-RT-070
#[test]
fn a_run_restored_under_another_partition_ends_with_the_uninterrupted_outputs() {
    let recs = stream();
    let commits = [ONE_STAGE, Cfg { partition: &[1, 1, 1], batch: 7, ring: 2 }];
    let restores = [Cfg { partition: &[3], batch: 1, ring: 2 }, Cfg { partition: &[2, 1], batch: 7, ring: 1024 }, Cfg { partition: &[1, 2], batch: 4096, ring: 2 }, Cfg { partition: &[1, 1, 1], batch: 1, ring: 2 }];
    for c in commits {
        let base = fresh("identity-base", &recs);
        run(&base, chain(3, None), c, None, None).unwrap();
        let want = outputs(&base);
        assert!(!want.1.is_empty() && !want.0.is_empty(), "the stream emits and dead-letters");
        for r in restores {
            for stop in [1, 2] {
                let d = fresh("identity", &recs);
                run(&d, chain(3, None), c, Some(stop), None).unwrap();
                run(&d, chain(3, None), r, None, None).unwrap();
                assert!(outputs(&d) == want, "committed under {c:?} at epoch {stop}, restored under {r:?}");
            }
        }
    }
}

/// Construction applies to a profile's reserved bytes the ownership checks of every other byte,
/// and no other check.
// @spec NC-CORE-RT-071
#[test]
fn reserved_slot_bytes_are_owned_like_any_other() {
    struct Own(u64, u32);
    impl Operator for Own {
        fn info(&self) -> OpInfo {
            OpInfo { name: "own", abi_version: NC_ABI_VERSION, layout_id: layout::FRAUD_AUTH, profile_id: profile::ACCOUNT, owned_slot_bytes: self.0, owned_scratch_bytes: 1 << self.1, algebra: Algebra::default() }
        }
        fn apply(&mut self, _c: &OpCtx, _r: &mut WireRecord, _s: SlotRef<'_>) -> Verdict {
            EMIT
        }
    }
    let d = fresh("own", &[eos()]);
    let build = |ops: Vec<Box<dyn Operator>>| run(&d, ops, Cfg { partition: &[2], batch: 1, ring: 2 }, None, None).map(|_| ()).map_err(|e| e.code);
    assert_eq!(build(vec![Box::new(Own(0xFF, 0)), Box::new(Own(0x1F << 35, 1))]), Ok(()), "bytes 35..39");
    assert_eq!(build(vec![Box::new(Own(0xFF, 0)), Box::new(Own(0x00FF_FFFF << 40, 1))]), Ok(()), "bytes 40..63");
    assert_eq!(build(vec![Box::new(Own(0xFF << 40, 0)), Box::new(Own(0xFF << 44, 1))]), Err("NC-E-OWNERSHIP-OVERLAP"), "two owners of slack bytes");
    assert_eq!(build(vec![Box::new(Own(0xFF, 0)), Box::new(Own(0x1FF, 1))]), Err("NC-E-OWNERSHIP-OVERLAP"), "two owners of a catalogue byte");
}
