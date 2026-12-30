// lane: settle
//! Which approvals a settlement step visits (`engine-design.md` §4.1): the noted slots, the cases of a full scan,
//! and equality with the handler that always scans. `Settlement::new` is that reference; the tests of `settle.rs`
//! pin it to the rules. In a build with debug assertions every step below also runs the handler's own check.
//!
//! Ids `SETTLE-07x` without a leaf are `NC-GYM-CARD-ENGINE-SETTLE-07x`.

use super::payments::assert_holds;
use super::*;
use nanocrick::{NcError, Source, StopReason};
use nc_abi::bytemuck::Zeroable;
use nc_gym_card::proof::fixtures::fixture;
use nc_gym_card::run::assemble::addressed::{Noting, CAPACITY};
use nc_gym_card::run::{assemble, Options, Seams, Topology};
use nc_gym_card::wire::record::{account_open, checkpoint, end_of_stream, reseal, tick};
use nc_gym_card::world;
use std::collections::VecDeque;
use std::path::Path;

/// A source whose next pulls a test decides.
#[derive(Clone, Default)]
pub(super) struct Pulls(Arc<Mutex<VecDeque<Vec<WireRecord>>>>);

impl Source for Pulls {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let records = self.0.lock().unwrap().pop_front().expect("the test gave a pull");
        buf[..records.len()].copy_from_slice(&records);
        Ok(records.len())
    }
    fn seek(&mut self, _: u64) -> Result<(), NcError> {
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        None
    }
}

/// One table settled by a handler with a source, and its twin settled by a new `Settlement::new` at each TICK.
pub(super) struct Pair {
    pub(super) r: Run,
    twin: Run,
    pulls: Pulls,
    source: Noting<Pulls>,
    handler: Settlement,
}

impl Pair {
    pub(super) fn new(r: Run) -> Pair {
        let pulls = Pulls::default();
        let (source, handler) = Settlement::with_source(r.constants, pulls.clone());
        Pair { twin: r.copy(), r, pulls, source, handler }
    }
    /// The engine pulls these records.
    fn pull(&mut self, records: Vec<WireRecord>) {
        let mut buf = vec![WireRecord::zeroed(); records.len()];
        self.pulls.0.lock().unwrap().push_back(records);
        self.source.pull(&mut buf).unwrap();
    }
    /// What intake does with records, on both tables.
    fn apply(&self, change: impl Fn(&Run)) {
        change(&self.r);
        change(&self.twin);
    }
    /// One TICK on both tables, which must stay equal. Returns the approvals the handler with the source visited.
    pub(super) fn tick(&mut self, ts: u64) -> u64 {
        self.handler.on_tick(1, ts, &self.r.table);
        let mut all = Settlement::new(self.twin.constants);
        all.on_tick(1, ts, &self.twin.table);
        if self.r.bytes() != self.twin.bytes() {
            self.r.assert_changed(&self.twin.bytes(), &[]);
        }
        self.handler.visited()
    }
}

pub(super) fn leg(r: &Run, a: u32, n: u32, amount: u32) -> Leg {
    Leg {
        sequence_id: 1,
        timestamp_ns: at(r.start_day, 0),
        amount: amount.into(),
        account_slot: r.auth(a),
        approval_slot: r.approval(a, n),
        merchant: 77,
        mcc: 5_411,
        issuer: 1 + (a % 4) as u16,
    }
}

// ---------------------------------------------------------------------------------------------------------
// The visits
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-ENGINE-SETTLE-070, NC-GYM-CARD-ENGINE-SETTLE-072
#[test]
fn a_step_visits_the_windows_and_the_addressed_approvals_each_once_and_no_others() {
    let mut p = Pair::new(Run::new(3, JAN_1, 31, 50));
    assert_eq!(p.tick(at(JAN_1, 1)), 150, "the first step scans");
    assert_eq!(p.tick(at(JAN_1, 2)), 0);
    // Requests 0 to 2 of account 1 are the window; the record of request 1 lies in it. The clearing of account 2 is
    // offered twice and lies outside every window, as does the last approval of the table.
    let of = |a, n| leg(&p.r, a, n, 700);
    // The clearing of account 0 is refused by the host. It is noted like any other and changes nothing.
    let mut refused = of(0, 7).clearing();
    refused.record_crc32 ^= 1;
    let records = vec![
        refused,
        of(1, 0).auth_decide(),
        of(1, 1).auth_record(),
        of(2, 40).clearing(),
        of(1, 2).auth_decide(),
        of(2, 40).clearing(),
        of(2, 49).auth_record(),
        account_open(1, at(JAN_1, 2), 1, 500, 3),
    ];
    p.pull(records);
    p.apply(|r| {
        r.decide(1, 0, response::APPROVED, 700);
        r.record(1, 1, 700);
        r.clear(2, 40, 700);
        r.decide(1, 2, response::DECLINED_FUNDS, 700);
        r.record(2, 49, 700);
    });
    assert_eq!(p.tick(at(JAN_1, 3)), 6);
    assert_eq!(p.r.get(p.r.approval(2, 40), "state"), state::CLEARED.into());
    // The pull may hold legs that stand after the TICK, so its four slots are read again until a later pull.
    assert_eq!(p.tick(at(JAN_1, 4)), 4);
    p.pull(vec![]);
    assert_eq!(p.tick(at(JAN_1, 5)), 4);
    assert_eq!(p.tick(at(JAN_1, 6)), 0);
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-070, NC-GYM-CARD-ENGINE-SETTLE-071
#[test]
fn windows_of_no_one_and_all_requests_are_visited_as_wide_as_they_are() {
    // Requests of account 1 in a block of 20: the window's two ends, then the visits.
    for (base, next) in [(0, 0), (0, 1), (0, 20), (19, 20), (20, 20), (3, 19), (7, 7)] {
        let mut p = Pair::new(Run::new(3, JAN_1, 31, 20));
        p.tick(at(JAN_1, 1));
        p.apply(|r| {
            for (name, value) in [("window_base", base), ("window_next", next), ("decision_log", 0x1111_1111_1111_1111)] {
                r.set(r.auth(1), name, value);
            }
        });
        assert_eq!(i128::from(p.tick(at(JAN_1, 2))), next - base, "window {base}..{next}");
    }
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-072, NC-GYM-CARD-ENGINE-SETTLE-073, NC-GYM-CARD-ENGINE-SETTLE-077
#[test]
fn the_first_effective_tick_scans_and_a_handler_without_a_source_always_does() {
    // Due work that no source has announced, and an ignored TICK before the first effective one.
    let mut p = Pair::new(busy());
    assert_eq!(p.tick(at(JAN_1, 0) - 1), 0, "an ignored TICK visits nothing");
    assert_eq!(p.tick(at(JAN_1, 1)), 8);
    assert_eq!(p.r.get(p.r.approval(1, 2), "posted"), 700);
    assert_eq!(p.tick(at(JAN_1, 2)), 0);
    let r = busy();
    let mut all = Settlement::new(r.constants);
    for hour in 1..4 {
        all.on_tick(1, at(JAN_1, hour), &r.table);
        assert_eq!(all.visited(), 8);
    }
}

// ---------------------------------------------------------------------------------------------------------
// Read-ahead, ignored TICKs, a full queue, approvals that stay due
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-ENGINE-SETTLE-070, NC-GYM-CARD-ENGINE-SETTLE-071
#[test]
fn legs_pulled_together_with_several_ticks_are_settled_by_the_tick_that_follows_each() {
    let mut p = Pair::new(Run::new(2, JAN_1, 31, 30));
    p.tick(at(JAN_1, 0));
    let records = (0..12).map(|n| leg(&p.r, n % 2, n, 100 + n).clearing()).collect();
    p.pull(records);
    for hour in 1..=6 {
        // Two legs an hour; those of the later hours are noted already and not yet applied.
        for n in [2 * hour - 2, 2 * hour - 1] {
            p.apply(|r| r.clear(n % 2, n, 100 + n));
        }
        assert_eq!(p.tick(at(JAN_1, hour.into())), 12);
        for n in 0..12 {
            assert_eq!(p.r.get(p.r.approval(n % 2, n), "posted") != 0, n < 2 * hour, "request {n} after hour {hour}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-077
#[test]
fn slots_noted_before_ignored_ticks_wait_for_the_next_effective_one() {
    let mut p = Pair::new(Run::new(2, JAN_1, 31, 30));
    p.tick(at(JAN_1, 5));
    for n in 0..4 {
        p.pull(vec![leg(&p.r, 1, n, 50).clearing()]);
        p.apply(|r| r.clear(1, n, 50));
        // At and before the last effective TICK, and after the range.
        for ts in [at(JAN_1, 5), at(JAN_1, 3), at(JAN_1 + 31, 0) + 1] {
            p.tick(ts);
        }
    }
    p.pull(vec![]);
    assert_eq!(p.tick(at(JAN_1, 6)), 4);
    assert_eq!(p.r.get(p.r.ledger(1), "posted_balance"), 200);
    assert_eq!(p.tick(at(JAN_1, 7)), 0);
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-074
#[test]
fn a_slot_that_finds_no_room_makes_the_steps_scan_until_its_pull_is_past() {
    let mut p = Pair::new(Run::new(2, JAN_1, 31, 30));
    p.tick(at(JAN_1, 0));
    let (full, one) = (vec![leg(&p.r, 0, 0, 5).clearing(); CAPACITY], leg(&p.r, 1, 29, 5).clearing());
    // As many as there is room for: no scan.
    p.pull(full.clone());
    p.apply(|r| r.clear(0, 0, 5));
    assert_eq!(p.tick(at(JAN_1, 1)), 1);
    p.pull(vec![]);
    p.tick(at(JAN_1, 2));
    // One more, whose leg stands after two TICKs of its pull.
    let mut records = full.clone();
    records.push(one);
    p.pull(records);
    assert_eq!(p.tick(at(JAN_1, 3)), 60);
    assert_eq!(p.tick(at(JAN_1, 4)), 60);
    p.apply(|r| r.clear(1, 29, 5));
    p.pull(vec![]);
    assert_eq!(p.tick(at(JAN_1, 5)), 60);
    assert_eq!(p.r.get(p.r.approval(1, 29), "posted"), 5);
    assert_eq!(p.tick(at(JAN_1, 6)), 0);
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-074
#[test]
fn a_stream_without_ticks_costs_one_scan_and_no_more_room() {
    let mut p = Pair::new(Run::new(2, JAN_1, 31, 30));
    p.tick(at(JAN_1, 0));
    for i in 0..40 {
        p.pull(vec![leg(&p.r, 0, i % 10, 5).clearing(); 4_096]);
    }
    p.pull(vec![leg(&p.r, 1, 7, 5).clearing()]);
    p.apply(|r| {
        (0..10).for_each(|n| r.clear(0, n, 5));
        r.clear(1, 7, 5);
    });
    p.pull(vec![]);
    assert_eq!(p.tick(at(JAN_1, 1)), 60);
    assert_eq!(p.tick(at(JAN_1, 2)), 0);
}

/// No accepted clearing has 0 cents; an image made by hand can hold one, and it is posted at every step.
// @spec NC-GYM-CARD-ENGINE-SETTLE-075
#[test]
fn an_approval_that_stays_due_keeps_the_steps_scanning() {
    let mut p = Pair::new(Run::new(2, JAN_1, 31, 30));
    p.apply(|r| r.clear(1, 3, 0));
    for hour in 1..4 {
        assert_eq!(p.tick(at(JAN_1, hour)), 60);
        assert_eq!(p.r.get(p.r.ledger(1), "cycle_purchase_count"), hour.into());
    }
    p.apply(|r| r.set(r.approval(1, 3), "clearing_amount", 9));
    assert_eq!(p.tick(at(JAN_1, 4)), 60);
    assert_eq!(p.tick(at(JAN_1, 5)), 0);
}

// ---------------------------------------------------------------------------------------------------------
// The check on the index
// ---------------------------------------------------------------------------------------------------------

/// A change nobody announced: with debug assertions the handler stops at it, without them it misses it.
// @spec NC-GYM-CARD-ENGINE-SETTLE-076
#[test]
fn a_due_approval_that_was_not_handed_over_panics_with_its_slot_and_the_tick_before_any_byte_changes() {
    let due: [(&str, fn(&Run)); 3] = [
        ("a clearing", |r| r.clear(1, 3, 40)),
        ("a record whose decision is older", |r| r.record(1, 3, 40)),
        ("a declined request", |r| r.record(1, 4, 40)),
    ];
    for (what, change) in due {
        let r = busy_window();
        let (_source, mut handler) = Settlement::with_source(r.constants, Pulls::default());
        handler.on_tick(1, at(JAN_1, 1), &r.table);
        change(&r);
        // Work the step would do first, for account 0.
        r.decide(0, 0, response::APPROVED, 10);
        let (before, ts) = (r.bytes(), at(JAN_1, 2));
        let call = catch_unwind(AssertUnwindSafe(|| handler.on_tick(2, ts, &r.table)));
        if !cfg!(debug_assertions) {
            assert!(call.is_ok(), "{what}");
            continue;
        }
        let message = *call.expect_err(what).downcast::<String>().expect("a message with values");
        let slot = r.approval(1, if what == "a declined request" { 4 } else { 3 });
        assert!(message.contains(&format!("slot {slot} ")) && message.contains(&ts.to_string()), "{what}: {message}");
        assert!(r.bytes() == before, "{what}: the panic must leave the table as it was");
    }
}

/// Account 1 with the responses 1 and 2 on its requests 3 and 4, whose records are missing.
fn busy_window() -> Run {
    let r = Run::new(2, JAN_1, 31, 30);
    r.respond(1, 3, response::APPROVED);
    r.respond(1, 4, response::DECLINED_FUNDS);
    r
}

// ---------------------------------------------------------------------------------------------------------
// Equality with the scan
// ---------------------------------------------------------------------------------------------------------

/// Each table is of random bytes, then lives through eight steps with random legs and windows. The legs of all steps
/// come in pulls that do not follow the TICKs. Some TICKs are ignored.
// @spec NC-GYM-CARD-ENGINE-SETTLE-071, NC-GYM-CARD-ENGINE-SETTLE-072
#[test]
fn on_random_tables_a_handler_with_a_source_leaves_the_table_of_the_one_that_scans() {
    let mut rng = SplitMix64::new(0x1D_E70);
    let (mut few, mut steps, mut expiries) = (0, 0, 0);
    // Eighty tables at each version.
    for case in 0..400 {
        let version = if case < 320 { 1 + case % 4 } else { 5 };
        let r = random_table(&mut rng).at_version(version);
        r.set(WORLD, "last_settle_ns", 0);
        for a in 0..3 {
            let base = rng.next() % 6;
            r.set_all(&[(r.auth(a), "window_base", base.into()), (r.auth(a), "window_next", (base + rng.next() % (6 - base)).into())]);
            r.set(r.ledger(a), "cycles_closed", rng.next() % 3);
            for n in 0..5 {
                // Amounts as accepted records have them, or a table like that of SETTLE-075.
                r.set(r.approval(a, n), "clearing_amount", if case % 10 == 9 { 0 } else { 1 + rng.next() % 99_999_999 });
                if version >= 4 {
                    // Holds of the first days, whose terms of seven days end in some of the steps.
                    r.set(r.approval(a, n), "settled_s", (n + 1) * 50_000);
                }
            }
        }
        let mut p = Pair::new(r);
        let expired = |r: &Run| (0..3).flat_map(|a| (0..5).map(move |n| (a, n))).filter(|&(a, n)| r.get(r.approval(a, n), "state") == 4).count();
        let legs: Vec<(u32, u32, bool, u32)> =
            (0..40).map(|_| ((rng.next() % 3) as u32, (rng.next() % 5) as u32, rng.next() % 2 == 0, 1 + (rng.next() % 5_000) as u32)).collect();
        let record = |r: &Run, &(a, n, clearing, amount): &(u32, u32, bool, u32)| {
            let l = leg(r, a, n, amount);
            if clearing { l.clearing() } else { l.auth_record() }
        };
        let (mut pulled, mut applied, mut ts) = (0, 0, at(JAN_1, 1));
        for _ in 0..8 {
            let until = applied + (rng.next() % 5) as usize;
            while pulled < until {
                let n = (1 + rng.next() % 12) as usize;
                let records = legs[pulled..(pulled + n).min(40)].iter().map(|l| record(&p.r, l)).collect();
                p.pull(records);
                pulled = (pulled + n).min(40);
            }
            for &(a, n, clearing, amount) in &legs[applied..until] {
                p.apply(|r| {
                    // A leg that finds its bit set changes nothing (§5.4, §5.5).
                    let bit = if clearing { legs::CLEARING } else { legs::AUTH_RECORD };
                    match r.get(r.approval(a, n), "legs") & i128::from(bit) != 0 {
                        true => {}
                        false if clearing => r.clear(a, n, amount),
                        false => r.record(a, n, amount),
                    }
                });
            }
            applied = until;
            let (a, log) = ((rng.next() % 3) as u32, rng.next());
            let next = p.r.get(p.r.auth(a), "window_next");
            let next = next + i128::from(rng.next() % 6) % (6 - next);
            p.apply(|r| r.set_all(&[(r.auth(a), "decision_log", log.into()), (r.auth(a), "window_next", next)]));
            if rng.next() % 5 == 0 {
                p.tick(ts - HOUR);
            }
            few += (p.tick(ts) < 15) as u32;
            steps += 1;
            ts += rng.next() % (5 * DAY_NS) + 1;
        }
        expiries += expired(&p.r);
    }
    assert!(few > steps / 2, "{few} of {steps} steps visit less than the whole table");
    assert!(expiries > 80, "{expiries} holds expired from version 4 on");
}

/// Seventy hours of three accounts with twelve approvals: legs to any approval at any time, some dead-lettered by the
/// host or by `card.edge`; TICKs of which some are damaged, some are followed by a copy and some come again.
fn wild_stream(r: &Run, seed: u64) -> (Vec<WireRecord>, Vec<u64>) {
    let mut rng = SplitMix64::new(seed);
    let mut v: Vec<_> = (0..3).map(|a| account_open(1, at(JAN_1, 0) - 1, r.auth(a), 90_000, 1 + a as u8)).collect();
    if r.constants.rules_version() >= 5 {
        v.extend((0..3).map(|a| wire::record::limit_set(1, at(JAN_1, 0) - 1, r.auth(a), 2 + i64::from(a))));
    }
    // Decisions go to the next request of the account, so that some are approved.
    let (mut epochs, mut next) = (Vec::new(), [0; 3]);
    for hour in 0..70 {
        for _ in 0..rng.next() % 9 {
            let mut l = leg(r, (rng.next() % 3) as u32, (rng.next() % 12) as u32, 1 + (rng.next() % 9_000) as u32);
            l.timestamp_ns = at(JAN_1, hour);
            let mut x = match rng.next() % 5 {
                0 | 1 => {
                    let a = l.account_slot - 1;
                    l.approval_slot = r.approval(a, next[a as usize]);
                    next[a as usize] = (next[a as usize] + 1).min(11);
                    l.auth_decide()
                }
                2 => l.auth_record(),
                _ => l.clearing(),
            };
            match rng.next() % 12 {
                0 => x.record_crc32 ^= 1,
                1 => x.primary_value = 0,
                2 => x.domain_id = r.approval(2, 11) + 1,
                3 => x.domain_id = r.approval(0, 0),
                _ => {}
            }
            if x.primary_value == 0 || x.domain_id != l.auth_decide().domain_id && x.domain_id != l.approval_slot {
                reseal(&mut x);
            }
            v.push(x);
        }
        let good = tick(hour + 1, at(JAN_1, hour));
        let mut damaged = good;
        damaged.record_crc32 ^= 1;
        match rng.next() % 10 {
            0 => v.push(damaged),
            1 => v.extend([damaged, good]),
            2 => v.extend([good, damaged]),
            3 => v.extend([good, good]),
            _ => v.push(good),
        }
        if hour % 12 == 11 {
            epochs.push(epochs.len() as u64 + 1);
            v.push(checkpoint(epochs.len() as u64, at(JAN_1, hour)));
        }
    }
    v.push(end_of_stream(at(JAN_1, 70)));
    (v, epochs)
}

/// What a run shows: the table after each TICK, both sinks, and the visits of each step.
pub(super) struct Seen {
    pub(super) tables: Vec<(u64, Vec<u8>)>,
    pub(super) sinks: [Vec<Vec<u8>>; 2],
    visited: Vec<u64>,
    pub(super) stop: StopReason,
}

/// Runs records with the handler that has the source, or with the one that scans.
pub(super) fn run_with(r: &Run, sim: &SimWorld, records: &[WireRecord], epochs: Vec<u64>, noting: bool, shape: (&[usize], usize, usize), stop: Option<u64>) -> Seen {
    sim.begin_run(epochs, r.table.slot_count());
    let source = SimSource::new(sim, records.to_vec().into());
    let (noted, plain, mut settlement) = if noting {
        let (source, settlement) = Settlement::with_source(r.constants, source);
        (Some(source), None, settlement)
    } else {
        (None, Some(source), Settlement::new(r.constants))
    };
    let log = Arc::new(Mutex::new((Vec::new(), Vec::new())));
    let seen = log.clone();
    let mut b = Pipeline::builder()
        .sink(SimSink::new(sim, SinkKind::Egress))
        .dlq(SimSink::new(sim, SinkKind::Dlq))
        .savepoint("index")
        .storage(SimStorage::new(sim))
        .operators(nc_gym_card::ops::chain(&r.constants))
        .profile(wire::PROFILE_ID)
        .layout(wire::LAYOUT_ID)
        .slot_count(r.table.slot_count())
        .partition(shape.0)
        .batch_size(shape.1)
        .ring_capacity(shape.2)
        .tick_handler(move |id: u64, ts: u64, table: &StateTable| {
            settlement.on_tick(id, ts, table);
            let mut log = seen.lock().unwrap();
            log.0.push((ts, table.as_bytes().to_vec()));
            log.1.push(settlement.visited());
        });
    b = match (noted, plain) {
        (Some(s), _) => b.source(s),
        (_, Some(s)) => b.source(s),
        _ => unreachable!("one source is made"),
    };
    if let Some(epoch) = stop {
        b = b.stop_at_epoch(epoch);
    }
    let report = b.build().expect("the pipeline builds").run().expect("the pipeline runs");
    let (tables, visited) = std::mem::take(&mut *log.lock().unwrap());
    let w = sim.lock();
    let bytes = |v: &[WireRecord]| v.iter().map(|x| wire::record::to_bytes(x).to_vec()).collect();
    Seen { tables, sinks: [bytes(&w.egress), bytes(&w.dlq)], visited, stop: report.stop }
}

pub(super) const SHAPES: [(&[usize], usize, usize); 7] =
    [(&[3], 4_096, 1_024), (&[3], 1, 1), (&[2, 1], 7, 1), (&[2, 1], 4_096, 1_024), (&[1, 1, 1], 1, 1), (&[1, 1, 1], 7, 1_024), (&[1, 1, 1], 4_096, 1)];

/// The partition with `card.limit` in the stage of `card.issuer`, or in one of its own when every operator has one.
fn with_card_limit(partition: &[usize]) -> &'static [usize] {
    match partition {
        [3] => &[4],
        [2, 1] => &[2, 2],
        _ => &[1, 1, 1, 1],
    }
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-071, NC-GYM-CARD-ENGINE-SETTLE-077, NC-GYM-CARD-ENGINE-TICK-035, NC-GYM-CARD-ENGINE-TICK-005, NC-GYM-CARD-ENGINE-TICK-007
#[test]
fn over_wild_streams_every_partition_batch_and_ring_leaves_the_tables_and_sinks_of_the_scan() {
    for version in [1, 2, 3, 4, 5] {
        let shapes = SHAPES.map(|(partition, batch, ring)| (if version >= 5 { with_card_limit(partition) } else { partition }, batch, ring));
        let (mut ended, mut refused) = (0, 0);
        for seed in 0..6 {
            // A term of one day ends within the seventy hours.
            let r = Run::new(3, JAN_1, 31, 12);
            let r = if version >= 4 { r.with_hold_days(1).at_version(version) } else { r.at_version(version) };
            let (records, epochs) = wild_stream(&r, seed);
            let want = run_with(&r, &SimWorld::new(), &records, epochs.clone(), false, shapes[0], None);
            assert!(want.sinks.iter().all(|s| s.len() > 5) && want.tables.len() > 60, "seed {seed}: emitted, dead-lettered and settled");
            let state = |n: u32| read(&want.tables.last().unwrap().1[r.approval(n / 12, n % 12) as usize * 64..][..64], field_of(SlotKind::Approval, "state", 1));
            ended += (0..36).filter(|&n| state(n) == 4).count();
            let response = |n: u32| read(&want.tables.last().unwrap().1[r.approval(n / 12, n % 12) as usize * 64..][..64], field_of(SlotKind::Approval, "response", 1));
            refused += (0..36).filter(|&n| response(n) == 5).count();
            for shape in shapes {
                let got = run_with(&r, &SimWorld::new(), &records, epochs.clone(), true, shape, None);
                assert_eq!(got.tables.len(), want.tables.len());
                for (i, (g, w)) in got.tables.iter().zip(&want.tables).enumerate() {
                    assert!(g == w, "version {version}, seed {seed}, {shape:?}: the table after handler call {i} at {}", w.0);
                }
                assert!(got.sinks == want.sinks, "version {version}, seed {seed}, {shape:?}: egress or dead letters");
                // One pull of 4,096 brings the whole stream, and with it every approval.
                let least = got.visited.iter().min();
                assert!(shape.1 == 4_096 || least < Some(&36), "version {version}, seed {seed}, {shape:?}: every step scanned");
            }
        }
        // At version 5 fewer requests are approved, so fewer holds can end.
        assert!(if version >= 4 { ended >= if version == 4 { 6 } else { 4 } } else { ended == 0 }, "{ended} holds end at version {version}");
        assert!(if version == 5 { refused >= 6 } else { refused == 0 }, "{refused} requests refused by the limit at version {version}");
    }
}

/// With payments and missed minimums in the stream: the late fee and the owed numbers list no approval.
// @spec NC-GYM-CARD-ENGINE-SETTLE-086
#[test]
fn a_step_visits_the_same_approvals_at_versions_2_and_3() {
    for seed in 0..6 {
        let r = Run::new(3, JAN_1, 60, 12).at_version(2);
        let (mut records, epochs) = wild_stream(&r, seed);
        let end = records.pop().expect("the END_OF_STREAM");
        for (k, day) in (JAN_1 + 3..=JAN_1 + 60).enumerate() {
            let paid = |number, a| wire::record::payment(k as u64, at(day - 1, 12), r.ledger(a), r.auth(a), number, 40);
            // Every third number is overtaken by the next.
            records.extend((0..2).flat_map(|a| [paid(2 * k as u16 + 1, a), paid(2 * k as u16, a)].into_iter().skip(k % 3 / 2)));
            records.push(tick(100 + k as u64, at(day, 0)));
        }
        records.push(end);
        let [second, third] = [r.copy(), r.copy().with_fees(3_000, 4_100)].map(|r| run_with(&r, &SimWorld::new(), &records, epochs.clone(), true, SHAPES[1], None));
        assert_eq!(second.visited, third.visited, "seed {seed}");
        assert!(second.visited.iter().max() > second.visited.iter().min(), "seed {seed}: the steps differ");
        let fee = |a| read(&third.tables.last().unwrap().1[r.statement(a, 1) as usize * 64..][..64], field_of(SlotKind::Statement, "late_fee", 3));
        assert!((0..3).any(|a| fee(a) > 0), "seed {seed}: a fee was charged");
    }
}

/// A damaged copy of a TICK, or a damaged TICK alone, between the legs and the TICK that settles them.
// @spec NC-GYM-CARD-ENGINE-SETTLE-071
#[test]
fn a_dead_lettered_tick_between_a_leg_and_the_next_tick_loses_no_slot() {
    let r = Run::new(3, JAN_1, 31, 12);
    let clearing = |n| leg(&r, 1, n, 70).clearing();
    let good = |hour| tick(hour, at(JAN_1, hour));
    let damaged = |hour| {
        let mut t = good(hour);
        t.record_crc32 ^= 1;
        t
    };
    let records =
        [good(1), clearing(0), damaged(2), clearing(1), good(2), clearing(2), damaged(2), clearing(3), damaged(3), good(4), end_of_stream(at(JAN_1, 5))];
    for shape in SHAPES {
        let got = run_with(&r, &SimWorld::new(), &records, vec![], true, shape, None);
        assert_eq!(got.sinks[1].len(), 3);
        let posted = |i: usize| (0..4).filter(|&n| read(&got.tables[i].1[r.approval(1, n) as usize * 64..][..64], field_of(SlotKind::Approval, "posted", 1)) == 70).count();
        assert_eq!([posted(0), posted(1), posted(2)], [0, 2, 4], "{shape:?}");
    }
}

// ---------------------------------------------------------------------------------------------------------
// Restart
// ---------------------------------------------------------------------------------------------------------

/// The CHECKPOINT stands after the legs and before the TICK that settles them, so the image holds due approvals and the
/// resumed process never reads their records.
// @spec NC-GYM-CARD-ENGINE-SETTLE-072
#[test]
fn a_run_resumed_from_an_image_with_due_approvals_settles_them_at_its_first_tick() {
    let r = Run::new(3, JAN_1, 31, 12);
    let l = |n| Leg { timestamp_ns: at(JAN_1, 1), ..leg(&r, 1, n, 700) };
    let records = [
        account_open(1, at(JAN_1, 0) - 1, r.auth(1), 90_000, 5),
        tick(1, at(JAN_1, 1)),
        l(0).auth_decide(),
        l(0).auth_record(),
        l(9).clearing(),
        checkpoint(1, at(JAN_1, 1)),
        // An ignored TICK first; then the one that settles, then a later leg.
        tick(2, at(JAN_1, 1)),
        tick(3, at(JAN_1, 2)),
        l(0).clearing(),
        tick(4, at(JAN_1, 3)),
        checkpoint(2, at(JAN_1, 3)),
        end_of_stream(at(JAN_1, 3)),
    ];
    for shape in SHAPES {
        let sim = SimWorld::new();
        let first = run_with(&r, &sim, &records, vec![1, 2], true, shape, Some(1));
        assert_eq!((first.stop, first.tables.len()), (StopReason::StopAtEpoch(1), 1));
        let resumed = run_with(&r, &sim, &records, vec![2], true, shape, None);
        assert_eq!(resumed.stop, StopReason::EndOfStream);
        assert_eq!(resumed.visited[1], 36, "the first effective TICK of the process scans");
        assert!(resumed.visited[2] < 36);
        let whole = run_with(&r, &SimWorld::new(), &records, vec![1, 2], false, shape, None);
        assert!(resumed.tables[..] == whole.tables[1..], "{shape:?}: the tables of the run that was never stopped");
        assert!(resumed.sinks == whole.sinks);
        let after = &resumed.tables[1].1;
        assert_holds(&r, after, &[(r.approval(1, 0), "state", 1), (r.approval(1, 9), "posted", 700), (r.ledger(1), "posted_balance", 700)]);
    }
}

// ---------------------------------------------------------------------------------------------------------
// The pipeline of `assemble`
// ---------------------------------------------------------------------------------------------------------

/// The generated month of 24 accounts with 256 approvals each.
// @spec NC-GYM-CARD-ENGINE-SETTLE-070, NC-GYM-CARD-ENGINE-SETTLE-072
#[test]
fn in_the_pipeline_of_assemble_no_step_but_the_first_visits_more_than_its_windows_and_its_pulls() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("settle-index");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let manifest = world::generate(&fixture("golden").expect("a fixture").params, &dir).expect("the stream is generated");
    let ingress = std::fs::read(dir.join("ingress.bin")).expect("the stream's file");
    let records: Vec<_> = ingress.chunks(128).map(|b| wire::record::from_bytes(b.try_into().unwrap())).collect();
    let (sim, visits) = (SimWorld::new(), Arc::new(Mutex::new(Vec::new())));
    let seams = Seams {
        source: SimSource::new(&sim, records.into()),
        egress: SimSink::new(&sim, SinkKind::Egress),
        dlq: SimSink::new(&sim, SinkKind::Dlq),
        storage: SimStorage::new(&sim),
    };
    let batch = 64;
    let options = Options { topology: Topology { batch_size: Some(batch), ..Topology::default() }, ..Options::default() };
    let log = visits.clone();
    let wrap = |mut settlement: Settlement| {
        Ok(move |id: u64, ts: u64, table: &StateTable| {
            // Requests of all windows, before the step closes them.
            let window: u16 = (1..=24).map(|s| table.read_slot(s)).map(|b| u16::from_le_bytes([b[4], b[5]]) - u16::from_le_bytes([b[2], b[3]])).sum();
            settlement.on_tick(id, ts, table);
            log.lock().unwrap().push((settlement.visited(), u64::from(window)));
        })
    };
    assemble(&manifest, &options, Path::new("/settle-index/sp"), seams, wrap).unwrap().run().unwrap();
    let visits = visits.lock().unwrap();
    assert_eq!((visits.len(), visits[0].0), (745, 24 * 256));
    // Noted slots: of the current pull, and of those since the TICK before, which hold the legs of one hour.
    let hour = manifest.records.auth_record + manifest.records.clearing;
    for (i, &(visited, window)) in visits.iter().enumerate().skip(1) {
        assert!(visited <= window + 4 * batch as u64, "step {i} visits {visited} approvals with {window} in the windows");
    }
    let sum: u64 = visits.iter().skip(1).map(|v| v.0).sum();
    assert!(sum < 744 * 2 * batch as u64 && sum > hour / 2, "{sum} visits in 744 steps for {hour} legs");
}

// ---------------------------------------------------------------------------------------------------------
// The wrapper around the source
// ---------------------------------------------------------------------------------------------------------

/// Answers with values no default gives and remembers what it was asked.
struct Scripted(Arc<Mutex<Vec<String>>>, u32);

impl Source for Scripted {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.0.lock().unwrap().push(format!("pull {}", buf.len()));
        self.1 += 1;
        if self.1 == 2 {
            return Err(NcError::new("NC-E-INPUT-TRUNCATED", "the source's own words"));
        }
        buf[0] = tick(9, 9);
        buf[1] = checkpoint(8, 8);
        Ok(2)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.0.lock().unwrap().push(format!("seek {record_index}"));
        if record_index == 5 { Err(NcError::new("NC-E-IO", "no")) } else { Ok(()) }
    }
    fn len_records(&self) -> Option<u64> {
        Some(77)
    }
    fn sidecar_offset(&self) -> u64 {
        1_234
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.0.lock().unwrap().push(format!("sidecar {committed}"));
        Err(NcError::new("NC-E-IO", "no sidecar"))
    }
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-078
#[test]
fn the_noting_source_answers_as_the_source_it_wraps() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (mut s, _handler) = Settlement::with_source(Run::example().constants, Scripted(asked.clone(), 0));
    let mut buf = vec![WireRecord::zeroed(); 3];
    assert_eq!(s.pull(&mut buf).unwrap(), 2);
    let want = [tick(9, 9), checkpoint(8, 8), WireRecord::zeroed()];
    assert!(buf.iter().map(wire::record::to_bytes).eq(want.iter().map(wire::record::to_bytes)));
    let e = s.pull(&mut buf[..1]).unwrap_err();
    assert_eq!((e.code, e.to_string().contains("the source's own words")), ("NC-E-INPUT-TRUNCATED", true));
    assert!(s.seek(4).is_ok());
    assert_eq!(s.seek(5).unwrap_err().code, "NC-E-IO");
    assert_eq!((s.len_records(), s.sidecar_offset()), (Some(77), 1_234));
    assert_eq!(s.restore_sidecar(6).unwrap_err().code, "NC-E-IO");
    assert_eq!(*asked.lock().unwrap(), ["pull 3", "pull 1", "seek 4", "seek 5", "sidecar 6"]);
}
