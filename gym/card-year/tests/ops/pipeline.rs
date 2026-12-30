// lane: ops
//! The chain inside the engine, over sources and sinks in memory: what an operator's verdict makes of a
//! record in egress and in the dead letters (facet WIRE), and ownership verification (OPS-032). Settlement
//! is another module's; where a stream needs windows, a small handler written here closes them.

use crate::support::*;
use nanocrick::{NcError, Pipeline, Sink, Source, StateTable, WireRecord};
use nc_datagen::SplitMix64;
use nc_gym_card::ops::chain;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

struct Input {
    records: Vec<WireRecord>,
    at: usize,
}

impl Source for Input {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let n = buf.len().min(self.records.len() - self.at);
        buf[..n].copy_from_slice(&self.records[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.at = record_index as usize;
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        Some(self.records.len() as u64)
    }
}

#[derive(Clone, Default)]
struct Output(Arc<Mutex<Vec<WireRecord>>>);

impl Output {
    fn records(&self) -> Vec<WireRecord> {
        self.0.lock().unwrap().clone()
    }
}

impl Sink for Output {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.0.lock().unwrap().extend_from_slice(recs);
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.len_records()
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.0.lock().unwrap().truncate(record_count as usize);
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        Ok(self.0.lock().unwrap().len() as u64)
    }
}

/// How the engine splits and batches the work.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub partition: &'static [usize],
    pub batch: usize,
    pub ring: usize,
    pub verify: bool,
}

pub const SHAPES: [Shape; 6] = [
    Shape { partition: &[3], batch: 4096, ring: 1024, verify: false },
    Shape { partition: &[3], batch: 1, ring: 1, verify: true },
    Shape { partition: &[2, 1], batch: 7, ring: 2, verify: true },
    Shape { partition: &[1, 2], batch: 3, ring: 16, verify: false },
    Shape { partition: &[1, 1, 1], batch: 4096, ring: 1024, verify: true },
    Shape { partition: &[1, 1, 1], batch: 2, ring: 1, verify: false },
];

/// The eight ways to split the four operators of rules version 5 (`engine-design.md` §2).
pub const PARTITIONS_5: [&[usize]; 8] = [&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]];

pub struct Ran {
    pub egress: Vec<WireRecord>,
    pub dead: Vec<WireRecord>,
    /// The table at the last TICK.
    pub table: Vec<u8>,
}

/// Runs the chain over the records and a last TICK. `name` is the test's own directory under `target/`.
pub fn run(name: &str, w: &World, records: &[WireRecord], shape: Shape) -> Ran {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ops").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut records = records.to_vec();
    records.push(tick());
    let (egress, dead) = (Output::default(), Output::default());
    let table = Arc::new(Mutex::new(Vec::new()));
    let (seen, accounts) = (table.clone(), w.a);
    Pipeline::builder()
        .source(Input { records, at: 0 })
        .sink(egress.clone())
        .dlq(dead.clone())
        .savepoint(dir.join("sp"))
        .operators(chain(&w.constants))
        .partition(shape.partition)
        .batch_size(shape.batch)
        .ring_capacity(shape.ring)
        .verify_ownership(shape.verify)
        .layout(0xA0)
        .profile(0x8020)
        .slot_count(w.slot_count())
        .tick_handler(move |_: u64, _: u64, state: &StateTable| {
            *seen.lock().unwrap() = state.as_bytes().to_vec();
            for a in 0..accounts {
                let mut slot = state.read_slot(1 + a);
                let auth = Auth::read(&slot);
                let closed = Auth { window_base: auth.window_next, decision_log: 0, holds_window: 0, ..auth };
                slot[..32].copy_from_slice(&closed.bytes()[..32]);
                state.write_slot(1 + a, &slot);
            }
        })
        .build()
        .unwrap()
        .run()
        .unwrap_or_else(|e| panic!("{shape:?}: {e}"));
    let table = table.lock().unwrap().clone();
    Ran { egress: egress.records(), dead: dead.records(), table }
}

fn tick() -> WireRecord {
    let mut r = nc_abi::bytemuck::Zeroable::zeroed();
    let record: &mut WireRecord = &mut r;
    record.status_flag = 0xFC;
    sealed(r)
}

/// The record as egress holds it: status `0x02` and the CRC over the changed record.
pub fn as_egress(r: &WireRecord) -> WireRecord {
    edited(r, |r| r.status_flag = 0x02)
}
/// The record as the dead letters hold it.
pub fn as_dead(r: &WireRecord, op_index: u8, reason: u16) -> WireRecord {
    WireRecord { dlq_op_index: op_index, dlq_reason: reason, ..*r }
}

/// A short stream in which each fate occurs, with what belongs in the two outputs written by hand.
fn hand_made(w: &World) -> (Vec<WireRecord>, Vec<WireRecord>, Vec<WireRecord>) {
    let number = |r: WireRecord, k: u64| edited(&r, |r| r.sequence_id = k);
    let opening = number(w.opening(0, 50_000, 15), 1);
    let approved = number(w.leg(AUTH_DECIDE, 0, 0, 30_000), 2);
    let recorded = number(w.leg(AUTH_RECORD, 0, 0, 30_000), 3);
    let too_much = number(w.leg(AUTH_DECIDE, 0, 1, 25_000), 4);
    let secondary = edited(&approved, |r| (r.sequence_id, r.secondary_value) = (5, 1));
    let mut damaged = number(w.leg(AUTH_DECIDE, 0, 2, 1), 6);
    damaged.record_crc32 ^= 1;
    let repeated = number(w.leg(AUTH_DECIDE, 0, 1, 1), 7);
    let exact = number(w.leg(AUTH_DECIDE, 0, 2, 20_000), 8);
    let misaddressed = edited(&w.leg(CLEARING, 0, 0, 30_000), |r| (r.sequence_id, r.domain_id) = (9, w.approval(0, 1)));
    let mut unsealed = number(w.opening(1, 50_000, 15), 10);
    unsealed.record_flags = 0;
    let cleared = number(w.leg(CLEARING, 0, 0, 30_000), 11);
    let closed = number(w.leg(AUTH_DECIDE, 1, 0, 1), 12);
    let stream = vec![
        opening, approved, recorded, too_much, secondary, damaged, repeated, exact, misaddressed, unsealed, cleared, closed,
    ];
    let egress = vec![as_egress(&approved), as_egress(&exact)];
    let dead = vec![as_dead(&secondary, 0, 11), as_dead(&damaged, 0xFF, 4), as_dead(&misaddressed, 0, 11), as_dead(&unsealed, 0, 11)];
    (stream, egress, dead)
}

// @spec NC-GYM-CARD-RULES-WIRE-092, NC-GYM-CARD-RULES-WIRE-093, NC-GYM-CARD-RULES-WIRE-094, NC-GYM-CARD-RULES-WIRE-095, NC-GYM-CARD-RULES-WIRE-096, NC-GYM-CARD-RULES-WIRE-087
#[test]
fn egress_holds_each_approved_decision_leg_once_in_stream_order_and_nothing_else() {
    let w = World::small();
    let (stream, egress, _) = hand_made(&w);
    for (i, shape) in SHAPES.into_iter().enumerate() {
        assert_eq!(run(&format!("egress-{i}"), &w, &stream, shape).egress, egress, "{shape:?}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-088, NC-GYM-CARD-RULES-WIRE-089, NC-GYM-CARD-RULES-WIRE-090, NC-GYM-CARD-RULES-WIRE-091, NC-GYM-CARD-RULES-WIRE-097
#[test]
fn the_dead_letters_hold_each_rejected_record_with_reason_11_and_index_0_and_no_accepted_one() {
    let w = World::small();
    let (stream, _, dead) = hand_made(&w);
    for (i, shape) in SHAPES.into_iter().enumerate() {
        assert_eq!(run(&format!("dead-{i}"), &w, &stream, shape).dead, dead, "{shape:?}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-086, NC-GYM-CARD-RULES-AUTH-048
#[test]
fn the_table_after_the_stream_holds_the_accepted_legs_and_no_trace_of_the_rejected_ones() {
    let w = World::small();
    let (stream, _, _) = hand_made(&w);
    let mut expected = vec![0u8; w.slot_count() as usize * 64];
    let mut put = |slot: u32, bytes: [u8; 64]| expected[slot as usize * 64..][..64].copy_from_slice(&bytes);
    // Requests 0 to 2: approved, declined for funds, approved with exactly what was left.
    put(w.auth(0), Auth { window_next: 3, decision_log: 0x121, holds_window: 50_000, ..Auth::open(50_000) }.bytes());
    put(w.auth(1), Auth { window_next: 1, decision_log: 3, ..Auth::default() }.bytes());
    let approval = Approval {
        legs: 3,
        mcc: 5411,
        request_amount: 30_000,
        request_s: LEG_SECOND,
        merchant: 77,
        clearing_amount: 30_000,
        clearing_s: LEG_SECOND,
        ..Approval::default()
    };
    put(w.approval(0, 0), approval.bytes());
    for (i, shape) in SHAPES.into_iter().enumerate() {
        let table = run(&format!("table-{i}"), &w, &stream, shape).table;
        // The engine's allocation is padded with zeros to a whole page.
        assert!(table[..expected.len()] == expected[..], "{shape:?}: the table differs");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-100, NC-GYM-CARD-RULES-WIRE-092, NC-GYM-CARD-RULES-WIRE-094
#[test]
fn the_approved_known_answer_record_reaches_egress_with_the_known_status_and_crc() {
    let w = World::slice();
    let input = from_hex(
        "f00300000000000000f0191813a56619 2a000000020001a03930000000000000 000000000000000068c01b9801000000 00000000000000000000000000000000
         2a000000c03400004d00000023150200 00000000000000000000000000000000 00000000000000000000000000000000 00000000000000000000000000000000",
    );
    let output = from_hex(
        "f00300000000000000f0191813a56619 2a000000020002a03930000000000000 00000000000000009904c70901000000 00000000000000000000000000000000
         2a000000c03400004d00000023150200 00000000000000000000000000000000 00000000000000000000000000000000 00000000000000000000000000000000",
    );
    let ran = run("known-answer", &w, &[w.opening(41, 12_345, 15), input], SHAPES[0]);
    assert_eq!(ran.egress, [output]);
    assert_eq!(ran.dead, []);
}

/// A long stream of legs, good and bad, repeated and out of order, with TICKs that close windows.
pub fn mixed(w: &World, seed: u64, count: usize) -> Vec<WireRecord> {
    let mut rng = SplitMix64::new(seed);
    let mut stream: Vec<WireRecord> = (0..w.a - 1).map(|a| w.opening(a, 100_000_000 - 1, 15)).collect();
    let mut high = vec![0u32; w.a as usize];
    while stream.len() < count {
        let a = below(&mut rng, w.a);
        let n = if rng.next() % 3 == 0 { below(&mut rng, w.n) } else { high[a as usize] };
        match rng.next() % 16 {
            0..=8 => {
                high[a as usize] = (high[a as usize] + 1).min(w.n - 1);
                let r = w.leg(AUTH_DECIDE, a, n, 1 + i64::from(below(&mut rng, 5_000_000)));
                stream.push(r);
                if rng.next() % 4 == 0 {
                    stream.push(r);
                }
            }
            9 | 10 => stream.push(w.leg(AUTH_RECORD, a, n, 100)),
            11 => stream.push(w.leg(CLEARING, a, n, 100)),
            12 if rng.next() % 4 == 0 => stream.push(tick()),
            13 | 14 if w.r >= 5 && rng.next() % 4 == 0 => stream.push(w.limit(a, 1 + i64::from(below(&mut rng, 40)))),
            13 | 14 if w.r >= 2 => stream.push(w.payment(a, n as u16, 100)),
            _ => stream.push(w.any_record(&mut rng)),
        }
    }
    stream
}

// @spec NC-GYM-CARD-ENGINE-OPS-032
#[test]
fn ownership_verification_reports_nothing_over_any_stream_in_any_partition() {
    let w = World::small();
    for (i, partition) in [&[3][..], &[2, 1], &[1, 2], &[1, 1, 1]].into_iter().enumerate() {
        for seed in 0..4 {
            // `run` fails on any error of the engine, an ownership violation among them.
            let shape = Shape { partition, batch: 64, ring: 16, verify: true };
            let ran = run(&format!("verify-{i}-{seed}"), &w, &mixed(&w, seed, 5_000), shape);
            assert!(!ran.egress.is_empty() && !ran.dead.is_empty(), "the stream reaches both outputs");
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-024, NC-GYM-CARD-RULES-WIRE-096
#[test]
fn no_approval_slot_is_named_by_two_egress_records_over_a_stream_with_repeats_and_windows() {
    // Fifty accounts, so that many of them have a request approved before a high number ends their window.
    let w = World::new(50, 21_184, 60, 40, 3, 2);
    for seed in 10..20 {
        let stream = mixed(&w, seed, 4_000);
        let ran = run(&format!("once-{seed}"), &w, &stream, SHAPES[0]);
        let mut named: Vec<u32> = ran.egress.iter().map(|r| r.payload_u32(4)).collect();
        assert!(ran.egress.iter().all(|r| r.category_code == AUTH_DECIDE));
        assert!(named.len() > 50, "enough approvals to repeat one: {}", named.len());
        named.sort_unstable();
        let offered = stream.iter().filter(|r| r.category_code == AUTH_DECIDE && named.binary_search(&r.payload_u32(4)).is_ok()).count();
        assert!(offered > named.len() + 50, "approved requests are offered again: {offered} legs for {}", named.len());
        assert!(named.windows(2).all(|p| p[0] != p[1]), "an approval was emitted twice, seed {seed}");
    }
}
