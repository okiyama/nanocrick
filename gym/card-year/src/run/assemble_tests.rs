// lane: run-assemble
//! Tests of the builder calls on a chain of stand-in operators and the simulator's seams. They call
//! `build_with`, which needs no manifest; `tests/run-assemble.rs` checks `assemble` with the real chain.

use super::{build_with, Seams};
use crate::run::{Options, Topology};
use crate::settle::Settlement;
use crate::wire::{RunConstants, RunParams};
use nanocrick::{Algebra, NcError, OpCtx, OpInfo, Operator, Pipeline, RunReport, SlotRef, Source, StateTable, StopReason, Verdict, WireRecord};
use nanocrick::{DROP, EMIT, PASS, REJECT};
use nc_abi::{bytemuck, bytemuck::Zeroable, status, SavepointHeader, NC_ABI_VERSION};
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::ThreadId;
use std::time::Duration;

/// A base in a directory that does not exist: nothing but the simulator's storage can write there. Its name
/// has a dot, which must survive.
const BASE: &str = "/run-assemble/no-such-directory/sp.v1";
const SLOTS: u64 = 13;

/// Kinds of the stand-in records.
const EMITTED: u16 = 1;
const DROPPED: u16 = 2;
const REJECTED: u16 = 3;
/// The operator at index 1 changes a record byte it does not own.
const TRESPASS: u16 = 4;

/// What the operators and the source saw.
#[derive(Default)]
struct Seen {
    /// Thread of each call, by chain index.
    threads: [Mutex<Vec<ThreadId>>; 3],
    /// Buffer length of every pull.
    pulls: Mutex<Vec<usize>>,
    seeks: AtomicU64,
    /// Records the first operator has handled; the condition variable announces each.
    first: Mutex<u64>,
    advanced: Condvar,
    /// Records the last operator has finished.
    last: AtomicU64,
    /// Greatest number of records the first operator was ahead of the last.
    lead: AtomicU64,
}

/// A stand-in for one operator of the chain, with the declarations of `engine-design.md` §3.
struct StandIn {
    index: usize,
    seen: Arc<Seen>,
    /// The last operator holds its first record until the first operator has handled this many.
    hold_until: u64,
}

impl Operator for StandIn {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: ["first", "middle", "last"][self.index],
            abi_version: NC_ABI_VERSION,
            layout_id: 0xA0,
            profile_id: 0x8020,
            owned_slot_bytes: [0, 0x0000_00FF_0000_0000, 0x0000_0000_FFFF_FFFF][self.index],
            owned_scratch_bytes: [0, 1 << 1, 0][self.index],
            algebra: Algebra::default(),
        }
    }

    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        self.seen.threads[self.index].lock().unwrap().push(std::thread::current().id());
        match self.index {
            0 => {
                *self.seen.first.lock().unwrap() += 1;
                self.seen.advanced.notify_all();
                if rec.category_code == REJECTED {
                    REJECT
                } else {
                    PASS
                }
            }
            1 => {
                if rec.category_code == TRESPASS {
                    rec.secondary_value += 1;
                }
                PASS
            }
            _ => {
                let finished = self.seen.last.load(SeqCst);
                let mut first = self.seen.first.lock().unwrap();
                if finished == 0 && self.hold_until > 0 {
                    // The bound ends a run that would otherwise wait for ever; a correct pipeline never reaches it.
                    let wait = self.seen.advanced.wait_timeout_while(first, Duration::from_secs(20), |n| *n < self.hold_until);
                    first = wait.unwrap().0;
                }
                self.seen.lead.fetch_max(*first - finished, SeqCst);
                drop(first);
                self.seen.last.fetch_add(1, SeqCst);
                if rec.category_code == EMITTED {
                    EMIT
                } else {
                    DROP
                }
            }
        }
    }
}

fn chain(seen: &Arc<Seen>, hold_until: u64) -> Vec<Box<dyn Operator>> {
    (0..3).map(|index| Box::new(StandIn { index, seen: seen.clone(), hold_until }) as Box<dyn Operator>).collect()
}

/// The simulator's source, noting how it is used.
struct Watched {
    inner: SimSource,
    seen: Arc<Seen>,
}

impl Source for Watched {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.seen.pulls.lock().unwrap().push(buf.len());
        self.inner.pull(buf)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.seen.seeks.fetch_add(1, SeqCst);
        self.inner.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.inner.len_records()
    }
}

fn data(sequence_id: u64, category_code: u16) -> WireRecord {
    let mut r = WireRecord::zeroed();
    r.sequence_id = sequence_id;
    r.timestamp_ns = sequence_id;
    r.domain_id = 1;
    r.category_code = category_code;
    r.status_flag = status::NORMAL;
    r.layout_id = 0xA0;
    r
}

fn control(status_flag: u8, sequence_id: u64, timestamp_ns: u64) -> WireRecord {
    let mut r = WireRecord::zeroed();
    r.sequence_id = sequence_id;
    r.timestamp_ns = timestamp_ns;
    r.status_flag = status_flag;
    r
}

/// Five data records, a TICK, two epochs and the end.
fn stream() -> Vec<WireRecord> {
    vec![
        data(1, EMITTED),
        data(2, DROPPED),
        data(3, REJECTED),
        control(status::TICK, 7, 700),
        control(status::CHECKPOINT, 1, 701),
        data(4, EMITTED),
        data(5, EMITTED),
        control(status::CHECKPOINT, 3, 801),
        control(status::END_OF_STREAM, 0, 802),
    ]
}

type SimSeams = Seams<Watched, SimSink, SimSink, SimStorage>;

struct Bench {
    world: SimWorld,
    seen: Arc<Seen>,
    ticks: Arc<Mutex<Vec<(u64, u64)>>>,
}

impl Bench {
    fn new() -> Bench {
        Bench { world: SimWorld::new(), seen: Arc::default(), ticks: Arc::default() }
    }

    fn seams(&self, records: Vec<WireRecord>) -> SimSeams {
        Seams {
            source: Watched { inner: SimSource::new(&self.world, records.into()), seen: self.seen.clone() },
            egress: SimSink::new(&self.world, SinkKind::Egress),
            dlq: SimSink::new(&self.world, SinkKind::Dlq),
            storage: SimStorage::new(&self.world),
        }
    }

    fn build(&self, options: &Options, records: Vec<WireRecord>, hold_until: u64) -> Result<Pipeline, NcError> {
        self.witnessed(options, records, hold_until).map(|(pipeline, _)| pipeline)
    }

    fn witnessed(&self, options: &Options, records: Vec<WireRecord>, hold_until: u64) -> Result<(Pipeline, Topology), NcError> {
        let ticks = self.ticks.clone();
        let handler = move |tick: u64, timestamp_ns: u64, _: &StateTable| ticks.lock().unwrap().push((tick, timestamp_ns));
        build_with(SLOTS, chain(&self.seen, hold_until), options, Path::new(BASE), self.seams(records), handler)
    }

    fn run(&self, options: &Options, records: Vec<WireRecord>) -> Result<RunReport, NcError> {
        self.build(options, records, 0)?.run()
    }

    /// The engine alone with the same chain and seams: what its own defaults do.
    fn bare(&self, records: Vec<WireRecord>, batch_size: Option<usize>, hold_until: u64) -> Pipeline {
        let s = self.seams(records);
        let builder = Pipeline::builder()
            .layout(0xA0)
            .profile(0x8020)
            .slot_count(SLOTS)
            .operators(chain(&self.seen, hold_until))
            .partition(&[2, 1])
            .source(s.source)
            .sink(s.egress)
            .dlq(s.dlq)
            .savepoint(BASE)
            .storage(s.storage);
        match batch_size {
            Some(n) => builder.batch_size(n).build(),
            None => builder.build(),
        }
        .unwrap()
    }

    fn sequence_ids(&self) -> (Vec<u64>, Vec<u64>) {
        let w = self.world.lock();
        (w.egress.iter().map(|r| r.sequence_id).collect(), w.dlq.iter().map(|r| r.sequence_id).collect())
    }

    fn paths(&self) -> Vec<PathBuf> {
        self.world.lock().files.paths.keys().cloned().collect()
    }
}

fn topology(topology: Topology) -> Options {
    Options { topology, ..Options::default() }
}

fn refused(result: Result<Pipeline, NcError>) -> (&'static str, i32) {
    match result {
        Ok(_) => panic!("a pipeline was built"),
        Err(e) => (e.code, e.exit_code),
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-001
#[test]
fn the_pipeline_has_the_layout_and_the_profile_of_the_card_year() {
    let bench = Bench::new();
    let mut other_layout = data(9, EMITTED);
    other_layout.layout_id = 0xA1;
    let mut records = stream();
    records.insert(0, other_layout);
    bench.run(&Options::default(), records).unwrap();
    assert_eq!(bench.sequence_ids(), (vec![1, 4, 5], vec![9, 3]));
    assert_eq!(bench.world.lock().dlq[0].dlq_reason, nc_abi::dlq::UNKNOWN_LAYOUT);
    for path in bench.paths() {
        let bytes = bench.world.file(&path).unwrap();
        let header: SavepointHeader = bytemuck::pod_read_unaligned(&bytes[..128]);
        assert_eq!((header.profile_id, header.slot_count), (0x8020, SLOTS), "{}", path.display());
    }
}

// That the builder obeys each value is what the tests around this one show.
// @spec NC-GYM-CARD-PROOF-810
#[test]
fn the_witnessed_topology_is_what_the_builder_was_given_and_leaves_the_engines_defaults_open() {
    let whole = Topology { partition: Some(vec![2, 1]), batch_size: Some(7), ring_capacity: Some(2), verify_ownership: true };
    let default = Topology::default;
    for asked in [
        whole.clone(),
        default(),
        Topology { partition: whole.partition.clone(), ..default() },
        Topology { batch_size: Some(7), ..default() },
        Topology { ring_capacity: Some(2), ..default() },
        Topology { verify_ownership: true, ..default() },
    ] {
        let (_, witnessed) = Bench::new().witnessed(&topology(asked.clone()), stream(), 0).unwrap();
        assert_eq!(witnessed, asked);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-007
#[test]
fn every_composition_of_three_is_accepted_and_splits_the_chain_as_it_says() {
    let cases: [(&[usize], [usize; 3]); 4] = [(&[3], [0, 0, 0]), (&[2, 1], [0, 0, 1]), (&[1, 2], [0, 1, 1]), (&[1, 1, 1], [0, 1, 2])];
    for (partition, stage_of) in cases {
        let bench = Bench::new();
        let options = topology(Topology { partition: Some(partition.to_vec()), ..Topology::default() });
        bench.run(&options, stream()).unwrap();
        assert_eq!(bench.sequence_ids(), (vec![1, 4, 5], vec![3]), "{partition:?}");
        assert_stages(&bench, stage_of);
    }
}

/// Operators of one stage share a thread; operators of different stages do not.
fn assert_stages(bench: &Bench, stage_of: [usize; 3]) {
    let threads: Vec<ThreadId> = (0..3)
        .map(|i| {
            let calls = bench.seen.threads[i].lock().unwrap();
            assert!(calls.iter().all(|t| *t == calls[0]), "operator {i} stays on one thread");
            calls[0]
        })
        .collect();
    for (i, j) in [(0, 1), (0, 2), (1, 2)] {
        assert_eq!(threads[i] == threads[j], stage_of[i] == stage_of[j], "operators {i} and {j}, stages {stage_of:?}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-008
#[test]
fn without_a_partition_the_whole_chain_is_one_stage() {
    let bench = Bench::new();
    bench.run(&Options::default(), stream()).unwrap();
    assert_stages(&bench, [0, 0, 0]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-009, NC-GYM-CARD-ENGINE-RUN-010
#[test]
fn the_batch_size_is_the_given_one_and_the_engines_own_without_one() {
    let (engine, ours) = (Bench::new(), Bench::new());
    engine.bare(stream(), None, 0).run().unwrap();
    ours.run(&Options::default(), stream()).unwrap();
    let default = engine.seen.pulls.lock().unwrap()[0];
    assert_eq!(ours.seen.pulls.lock().unwrap()[0], default);
    for n in [1, 7, 1 << 20] {
        assert_ne!(n, default);
        let bench = Bench::new();
        bench.run(&topology(Topology { batch_size: Some(n), ..Topology::default() }), stream()).unwrap();
        assert_eq!(bench.seen.pulls.lock().unwrap()[0], n);
    }
}

/// Runs a pipeline of two stages with batches of one record whose last operator holds its first record
/// until the first is as far ahead as a ring of `ring` records allows: the ring, the record held and the
/// record the first stage could not send. Fails when it gets less far or farther.
fn assert_ring(bench: &Bench, pipeline: Pipeline, ring: u64) {
    pipeline.run().unwrap();
    assert_eq!(bench.seen.lead.load(SeqCst), ring + 2);
}

// @spec NC-GYM-CARD-ENGINE-RUN-009, NC-GYM-CARD-ENGINE-RUN-010
#[test]
fn the_ring_capacity_is_the_given_one_and_the_engines_own_without_one() {
    let records = || (1..=3_000).map(|i| data(i, DROPPED)).collect::<Vec<_>>();
    let options = |ring_capacity| topology(Topology { partition: Some(vec![2, 1]), batch_size: Some(1), ring_capacity, ..Topology::default() });
    let default = 1_024;
    let engine = Bench::new();
    assert_ring(&engine, engine.bare(records(), Some(1), default + 2), default);
    for (given, ring) in [(None, default), (Some(4), 4), (Some(2_048), 2_048)] {
        let bench = Bench::new();
        assert_ring(&bench, bench.build(&options(given), records(), ring + 2).unwrap(), ring);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-010, NC-GYM-CARD-ENGINE-RUN-099
#[test]
fn ownership_is_verified_when_asked_for_and_only_then() {
    let records = || vec![data(1, TRESPASS), control(status::CHECKPOINT, 1, 2), control(status::END_OF_STREAM, 0, 3)];
    assert!(!Topology::default().verify_ownership);
    Bench::new().run(&Options::default(), records()).unwrap();
    let verified = Bench::new().run(&topology(Topology { verify_ownership: true, ..Topology::default() }), records());
    let e = verified.unwrap_err();
    assert_eq!((e.code, e.violation), ("NC-E-OPERATOR-PROTOCOL", Some("ownership")));
}

// @spec NC-GYM-CARD-ENGINE-RUN-011
#[test]
fn a_partition_that_does_not_split_three_operators_is_the_engines_partition_error() {
    let partitions: [&[usize]; 8] = [&[], &[2], &[4], &[0, 3], &[3, 0], &[1, 1], &[1, 1, 2], &[usize::MAX, 4]];
    for partition in partitions {
        let options = topology(Topology { partition: Some(partition.to_vec()), ..Topology::default() });
        assert_eq!(refused(Bench::new().build(&options, stream(), 0)), ("NC-E-PARTITION", 78), "{partition:?}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-012, NC-GYM-CARD-ENGINE-RUN-013
#[test]
fn records_and_savepoints_go_through_the_given_seams_and_the_given_base() {
    let bench = Bench::new();
    let report = bench.run(&Options::default(), stream()).unwrap();
    assert_eq!((report.records_in, report.epochs_committed, report.last_epoch), (9, 2, 3));
    assert_eq!(bench.sequence_ids(), (vec![1, 4, 5], vec![3]));
    // The directory does not exist, so a file operation past the storage would have failed the run.
    assert_eq!(bench.paths(), [PathBuf::from(format!("{BASE}.a")), PathBuf::from(format!("{BASE}.b"))]);
    assert!(!Path::new(BASE).parent().unwrap().exists());
}

// @spec NC-GYM-CARD-ENGINE-RUN-014
#[test]
fn the_run_stops_at_the_first_committed_epoch_not_below_the_given_one() {
    for (at, stop, records_in) in [
        (None, StopReason::EndOfStream, 9),
        (Some(1), StopReason::StopAtEpoch(1), 5),
        (Some(2), StopReason::StopAtEpoch(3), 8),
        (Some(3), StopReason::StopAtEpoch(3), 8),
        (Some(4), StopReason::EndOfStream, 9),
    ] {
        let options = Options { stop_at_epoch: at, ..Options::default() };
        let report = Bench::new().run(&options, stream()).unwrap();
        assert_eq!((report.stop, report.records_in), (stop, records_in), "{at:?}");
    }
    let options = Options { stop_at_epoch: Some(0), ..Options::default() };
    assert_eq!(refused(Bench::new().build(&options, stream(), 0)), ("NC-E-USAGE", 64));
}

// @spec NC-GYM-CARD-ENGINE-RUN-016
#[test]
fn the_handler_handed_in_is_the_one_the_engine_calls_at_a_tick() {
    let bench = Bench::new();
    bench.run(&Options::default(), stream()).unwrap();
    assert_eq!(*bench.ticks.lock().unwrap(), [(7, 700)]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-018
#[test]
fn building_touches_neither_the_storage_nor_the_source() {
    let bench = Bench::new();
    let pipeline = bench.build(&Options::default(), stream(), 0).unwrap();
    assert!(bench.world.lock().run.log.is_empty());
    assert!(bench.seen.pulls.lock().unwrap().is_empty());
    assert_eq!(bench.seen.seeks.load(SeqCst), 0);
    drop(pipeline);
    assert!(bench.world.lock().run.log.is_empty());
}

/// The chain of version 5 at the builder, with constants made directly.
// @spec NC-GYM-CARD-ENGINE-RUN-210, NC-GYM-CARD-ENGINE-RUN-226
#[test]
fn the_chain_of_version_5_is_built_in_each_partition_of_four_and_in_no_other() {
    let p = RunParams { accounts: 1, start_day: 21_184, days: 1, approvals: 1, issuers: 1, rules_version: 5, late_fee_first: 0, late_fee_repeat: 0, hold_days: 7, run_tag: 1 };
    let k = RunConstants::new(&p).unwrap();
    let build = |partition: Option<&[usize]>| {
        let options = Options { topology: Topology { partition: partition.map(<[usize]>::to_vec), ..Topology::default() }, ..Options::default() };
        let world = SimWorld::new();
        let seams = Seams {
            source: SimSource::new(&world, Vec::new().into()),
            egress: SimSink::new(&world, SinkKind::Egress),
            dlq: SimSink::new(&world, SinkKind::Dlq),
            storage: SimStorage::new(&world),
        };
        build_with(k.slot_count(), crate::ops::chain(&k), &options, Path::new(BASE), seams, Settlement::new(k)).map(|(_, given)| given.partition)
    };
    let good: [&[usize]; 8] = [&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]];
    for partition in good {
        assert_eq!(build(Some(partition)).unwrap(), Some(partition.to_vec()));
    }
    assert_eq!(build(None).unwrap(), None);
    let bad: [&[usize]; 8] = [&[], &[3], &[2, 1], &[1, 2], &[1, 1, 1], &[5], &[0, 4], &[1, 1, 1, 1, 1]];
    for partition in bad {
        let e = build(Some(partition)).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("NC-E-PARTITION", 78), "{partition:?}");
    }
}
