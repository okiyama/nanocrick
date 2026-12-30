// lane: world-mutate
//! Tests of `mutate`. The per-kind tests compare the whole mutated stream with one made here from hand-listed
//! targets of the small stream, so a byte that moved without need fails them.

use super::fixture::*;
use super::*;
use crate::world::{check, mutation_kinds, Derivation, Rules};
use nc_datagen::{splitmix64_once, SplitMix64};
use std::collections::BTreeSet;
use std::path::PathBuf;

pub mod holds;
pub mod limits;
pub mod payments;

/// The keyed stream of `world-design.md` §3.1, concern 9, written out.
struct Draws(SplitMix64);

impl Draws {
    fn new(mutation_seed: u64, kind: usize, application: u32) -> Draws {
        let mut k = splitmix64_once(mutation_seed);
        for v in [9, kind as u64, u64::from(application)] {
            k = splitmix64_once(k ^ v);
        }
        Draws(SplitMix64::new(k))
    }
    fn below(&mut self, n: u64) -> u64 {
        self.0.next() % n
    }
}

/// The base stream with what stands at each place, and what was inserted before it.
struct Expected<'a> {
    of: &'a Base,
    base: &'a [WireRecord],
    /// The records at each base position, each with the base position whose kind it counts under.
    places: Vec<Vec<(usize, WireRecord)>>,
    /// The records inserted directly before each base position.
    gaps: Vec<Vec<(usize, WireRecord)>>,
    /// Inserted CLEARING legs, which are counted as clearings and not under a base record's kind.
    new_clearings: u64,
}

const NO_BASE_RECORD: usize = usize::MAX;

impl Expected<'_> {
    fn new(of: &Base) -> Expected<'_> {
        let base = &of.records[..];
        Expected {
            of,
            base,
            places: base.iter().enumerate().map(|(i, r)| vec![(i, *r)]).collect(),
            gaps: vec![Vec::new(); base.len()],
            new_clearings: 0,
        }
    }
    fn next(&self, from: usize, status: u8) -> usize {
        (from + 1..self.base.len()).find(|&i| self.base[i].status_flag == status).expect("a later control record")
    }
    fn legs(&self, first: usize) -> usize {
        if self.base[first].category_code == 2 { 2 } else { 1 }
    }
    /// Changes the record at `at` and gives it a valid CRC.
    fn change(&mut self, at: usize, edit: impl Fn(&mut WireRecord)) {
        let r = &mut self.places[at][0].1;
        edit(r);
        *r = sealed(*r);
    }
    fn records(&self) -> Vec<WireRecord> {
        self.flat().iter().map(|e| e.1).collect()
    }
    fn flat(&self) -> Vec<(usize, WireRecord)> {
        self.gaps.iter().zip(&self.places).flat_map(|(g, p)| g.iter().chain(p).copied()).collect()
    }
    fn counts(&self) -> RecordCounts {
        let flat = self.flat();
        let mut c = RecordCounts { total: flat.len() as u64, clearing: self.new_clearings, ..RecordCounts::default() };
        for (of, _) in flat.iter().filter(|e| e.0 != NO_BASE_RECORD) {
            *match (self.base[*of].status_flag, self.base[*of].category_code) {
                (0xFC, _) => &mut c.tick,
                (0xFF, _) => &mut c.checkpoint,
                (0xFE, _) => &mut c.end_of_stream,
                (_, 1) => &mut c.account_open,
                (_, 2) => &mut c.auth_decide,
                (_, 3) => &mut c.auth_record,
                (_, 4) => &mut c.clearing,
                (_, 5) => &mut c.payment,
                _ => &mut c.limit_set,
            } += 1;
        }
        c
    }
}

const OPENINGS: [usize; 3] = [0, 1, 2];
const REQUESTS: [usize; 8] = [5, 7, 9, 11, 16, 21, 24, 29];
const CLEARINGS: [usize; 5] = [15, 18, 23, 27, 31];

/// The targets of kind `k` in the small stream, in stream order, each with everything its application
/// touches (messages by the position of their first leg). Read off the table in `fixture::small`.
pub fn targets_of_small(k: usize) -> Vec<(usize, Vec<usize>)> {
    let alone = |at: &[usize]| at.iter().map(|&t| (t, vec![t])).collect::<Vec<_>>();
    let sorted = |mut at: Vec<usize>| {
        at.sort_unstable();
        at
    };
    let requests_and_clearings = sorted([&REQUESTS[..], &CLEARINGS[..]].concat());
    match k {
        1 | 13 | 14 | 15 => alone(&sorted([&OPENINGS[..], &REQUESTS[..], &CLEARINGS[..]].concat())),
        2 | 12 | 22 => alone(&requests_and_clearings),
        3 | 4 | 16 | 19 | 31 => alone(&REQUESTS),
        // Not 9: account 0's next request has the same timestamp. Not 24, 29's or 31's: nothing later or not own.
        5 => [(5, 9), (7, 16), (11, 15), (15, 23), (16, 18), (18, 31), (21, 27), (23, 24), (27, 29)]
            .iter()
            .map(|&(a, b)| (a, vec![a, b]))
            .collect(),
        6 => alone(&[11, 16, 24, 29]),
        7 => alone(&[16]),
        8 | 11 | 23..=28 => [
            (0, 0), (1, 1), (2, 2), (5, 5), (6, 5), (7, 7), (8, 7), (9, 9), (10, 9), (11, 11), (12, 11), (15, 15),
            (16, 16), (17, 16), (18, 18), (21, 21), (22, 21), (23, 23), (24, 24), (25, 24), (27, 27), (29, 29),
            (30, 29), (31, 31),
        ]
        .iter()
        .map(|&(at, message)| (at, vec![message]))
        .collect(),
        9 => alone(&[13, 14, 19, 26, 28, 32]),
        10 | 29 => alone(&[4, 20]),
        17 => vec![(9, vec![9, 5]), (11, vec![11, 9]), (16, vec![16, 7]), (24, vec![24, 11]), (29, vec![29, 21])],
        // n + 31 < 34, so not account 0's request 3 at 24.
        18 => alone(&[5, 7, 9, 11, 16, 21, 29]),
        // Not 29, in the last window.
        20 => alone(&[11, 24]),
        21 => vec![(15, vec![15, 5]), (18, vec![18, 7]), (23, vec![23, 9]), (27, vec![27, 21]), (31, vec![31, 16])],
        30 => alone(&[4, 13, 14, 19, 20, 26, 28, 32]),
        // Not 27: its amount is MAX_AMOUNT - 99.
        32 => alone(&[15, 18, 23, 31]),
        33 => alone(&OPENINGS),
        _ => unreachable!(),
    }
}

/// The targets in the stream `fixture::month_end`, for the kinds that depend on the slot plan, on the range
/// or on the days, read off its table.
pub fn targets_of_month_end(k: usize) -> Vec<(usize, Vec<usize>)> {
    let alone = |at: &[usize]| at.iter().map(|&t| (t, vec![t])).collect::<Vec<_>>();
    match k {
        // The window before TICK 18 has no request, and 29 is in the last window.
        7 => alone(&[10, 23]),
        14 | 15 => alone(&[0, 1, 2, 5, 8, 10, 14, 17, 20, 23, 25, 29]),
        16 | 18 | 19 => alone(&[5, 8, 10, 14, 20, 23, 29]),
        17 => vec![(10, vec![10, 5]), (20, vec![20, 8]), (23, vec![23, 14]), (29, vec![29, 10])],
        22 => alone(&[5, 8, 10, 14, 17, 20, 23, 25, 29]),
        _ => unreachable!("the targets of kind {k} are not listed"),
    }
}

/// `v` as an account other than `a`.
fn other(v: u64, a: u32) -> u32 {
    let v = v as u32;
    if v < a { v } else { v + 1 }
}

/// Applies kind `k` to the target at `t`, by the table of §8.3. Both listed streams have `A = 3`, `N = 34`.
fn edit(k: usize, x: &mut Expected, t: usize, d: &mut Draws) {
    let account = get_u32(&x.base[t], 0).wrapping_sub(1);
    let first_approval = x.of.first_approval;
    let slot_count = first_approval + 3 * 34;
    let request = |a: u32, n: u32| first_approval + 34 * a + n;
    // The request takes another approval slot: both payloads, and the AUTH_RECORD leg's address.
    let renumber = |x: &mut Expected, slot: u32| {
        x.change(t, |r| put_u32(r, 4, slot));
        x.change(t + 1, |r| {
            put_u32(r, 4, slot);
            r.domain_id = slot;
        });
    };
    match k {
        1 => {
            let leg = t + d.below(x.legs(t) as u64) as usize;
            let copy = x.places[leg][0];
            x.places[leg].push(copy);
        }
        2 => {
            let place = x.next(t, 0xFC) + 1;
            for leg in t..t + x.legs(t) {
                let copy = x.places[leg][0];
                x.gaps[place].push(copy);
            }
        }
        3 => x.places[t + d.below(2) as usize].clear(),
        4 => x.places.swap(t, t + 1),
        5 => {
            let partner = (x.of.targets)(5).iter().find(|c| c.0 == t).expect("a target").1[1];
            let take = |x: &mut Expected, at: usize| {
                (at..at + x.legs(at)).flat_map(|p| std::mem::take(&mut x.places[p])).collect::<Vec<_>>()
            };
            let (first, second) = (take(x, t), take(x, partner));
            x.places[t] = second;
            x.places[partner] = first;
        }
        6 | 7 => {
            let tick = x.next(t, 0xFC);
            let after = if k == 6 { tick } else { x.next(tick, 0xFF) };
            let leg = x.places[t + 1].remove(0);
            x.gaps[after + 1].push(leg);
        }
        8..=10 => {
            let v = d.below(1023) as usize;
            let bit = if v < 352 { v } else { v + 1 };
            let r = &mut x.places[t][0].1;
            nc_abi::bytemuck::bytes_of_mut(r)[bit / 8] ^= 1 << (bit % 8);
        }
        11 => {
            let r = &mut x.places[t][0].1;
            r.record_flags = 0;
            r.record_crc32 = 0;
        }
        12 => {
            let v = [0, -1, 100_000_000, i64::MAX, i64::MIN][d.below(5) as usize];
            for leg in t..t + x.legs(t) {
                x.change(leg, |r| r.primary_value = v);
            }
        }
        13 => {
            let leg = t + d.below(x.legs(t) as u64) as usize;
            let above = match x.of.manifest.rules_version() {
                1 => 5,
                2..=4 => 6,
                5 => 7,
                other => unreachable!("version {other}"),
            };
            let v = [0, above, 65_535][d.below(3) as usize];
            x.change(leg, |r| r.category_code = v);
        }
        14 => {
            let leg = t + d.below(x.legs(t) as u64) as usize;
            let (first, number) = match x.base[leg].category_code {
                1 | 2 | 6 => (1, 3),
                5 => (4, 3),
                _ => (u64::from(first_approval), 102),
            };
            let v = d.below(u64::from(slot_count) - number);
            let slot = if v < first { v } else { v + number };
            x.change(leg, |r| r.domain_id = slot as u32);
        }
        15 => {
            let leg = t + d.below(x.legs(t) as u64) as usize;
            let v = [slot_count, u32::MAX][d.below(2) as usize];
            x.change(leg, |r| r.domain_id = v);
        }
        16 => {
            let b = other(d.below(2), account);
            x.change(t, |r| r.domain_id = 1 + b);
        }
        17 => {
            let slot = get_u32(&x.base[t], 4) - 1;
            renumber(x, slot);
        }
        18 => {
            let slot = get_u32(&x.base[t], 4) + 16 + d.below(16) as u32;
            renumber(x, slot);
        }
        19 => {
            let n = (get_u32(&x.base[t], 4) - first_approval) % 34;
            let b = other(d.below(2), account);
            renumber(x, request(b, n));
        }
        20 => {
            let tick = x.next(t, 0xFC);
            let mut r = x.base[t + 1];
            r.category_code = 4;
            r.timestamp_ns = x.base[tick].timestamp_ns;
            x.gaps[tick + 1].push((NO_BASE_RECORD, sealed(r)));
            x.new_clearings += 1;
        }
        21 => {
            let named = (x.of.targets)(21).iter().find(|c| c.0 == t).expect("a target").1[1];
            let leg = x.places[t].remove(0);
            x.gaps[named].push(leg);
        }
        22 => {
            let v = [0, x.of.start - 24 * HOUR - 1, x.of.end, u64::MAX][d.below(4) as usize];
            for leg in t..t + x.legs(t) {
                x.change(leg, |r| r.timestamp_ns = v);
            }
        }
        23 => x.change(t, |r| r.status_flag = 0x02),
        24 => x.change(t, |r| r.status_flag = 0xEE),
        25 => {
            let v = [0x00, 0x7F, 0xFD][d.below(3) as usize];
            x.change(t, |r| r.status_flag = v);
        }
        26 => match d.below(4) {
            0 => x.change(t, |r| r.record_flags = 0x03),
            1 => x.change(t, |r| r.dlq_op_index = 1),
            2 => x.change(t, |r| r.dlq_reason = 1),
            _ => {
                let byte = d.below(16) as usize;
                x.change(t, |r| r.op_scratch[byte] = 1);
            }
        },
        27 => {
            let v = [0x00, 0x06, 0x7F, 0xA1][d.below(4) as usize];
            x.change(t, |r| r.layout_id = v);
        }
        28 => {
            let v = 1 + d.below(5) as u8;
            x.change(t, |r| r.layout_id = v);
        }
        29 => {
            let place = x.next(t, 0xFC) + 1;
            let copy = x.places[t][0];
            x.gaps[place].push(copy);
        }
        30 => match d.below(6) {
            0 => x.change(t, |r| r.domain_id = 1),
            1 => x.change(t, |r| r.category_code = 1),
            2 => x.change(t, |r| r.primary_value = 1),
            3 => x.change(t, |r| r.secondary_value = 1),
            4 => x.change(t, |r| r.layout_id = 0xA0),
            _ => x.change(t, |r| r.payload[0] = 1),
        },
        31 => {
            let v = [0, get_u16(&x.base[t], 14) + 1][d.below(2) as usize];
            for leg in [t, t + 1] {
                x.change(leg, |r| put_u16(r, 14, v));
            }
        }
        32 => {
            let more = 1 + d.below(100) as i64;
            x.change(t, |r| r.primary_value += more);
        }
        33 => x.places[t].clear(),
        46 if x.of.manifest.rules_version() == 4 => holds::edit(x, t),
        46..=53 => limits::edit(k, x, t, d),
        _ => payments::edit(k, x, t, d),
    }
}

/// What the request makes of a stream with listed targets, by §8.2: `None` when it runs out of targets.
fn predict<'a>(base: &'a Base, seed: u64, kinds: &[(usize, u32)]) -> Option<(Expected<'a>, Vec<Applied>)> {
    let mut x = Expected::new(base);
    let mut touched = BTreeSet::new();
    let mut applied = Vec::new();
    for &(k, count) in kinds {
        for application in 0..count {
            let mut eligible = (base.targets)(k);
            eligible.retain(|t| t.1.iter().all(|m| !touched.contains(m)));
            if eligible.is_empty() {
                return None;
            }
            let mut d = Draws::new(seed, k, application);
            let (at, touches) = eligible[d.below(eligible.len() as u64) as usize].clone();
            touched.extend(touches);
            edit(k, &mut x, at, &mut d);
            applied.push(Applied { kind: MUTATION_KINDS[k - 1].to_string(), application, position: at as u64 });
        }
    }
    Some((x, applied))
}

fn request(seed: u64, kinds: &[(usize, u32)]) -> MutationRequest {
    MutationRequest { seed, kinds: kinds.iter().map(|&(k, n)| (MUTATION_KINDS[k - 1].to_string(), n)).collect() }
}

fn all_kinds() -> Vec<(usize, u32)> {
    (1..=33).map(|k| (k, 1)).collect()
}

/// `mutate_records` on the base. A base of version 2 is mutated at versions 3 and 4 as well and one of version 2 or 4 at version 5,
/// with the same outcome, so what a test says of the lower version holds at each. Only `unknown_kind` is another one at 5.
// @spec NC-GYM-CARD-WORLD-363, NC-GYM-CARD-WORLD-393, NC-GYM-CARD-WORLD-446
#[track_caller]
fn mutated(base: &Base, request: &MutationRequest) -> Result<MutatedStream, WorldError> {
    let params = &base.manifest.params;
    let found = mutate_records(&base.records, params, request);
    if params.rules.version() == 2 {
        assert!(mutate_records(&base.records, &at_3(params), request) == found, "version 3 is mutated otherwise: {request:?}");
        assert!(mutate_records(&base.records, &at_4(params), request) == found, "version 4 is mutated otherwise: {request:?}");
    }
    let of_5 = match params.rules.version() {
        2 => Some(at_5(params)),
        4 => Some(four_at_5(params)),
        _ => None,
    };
    let is_alike = request.kinds.iter().all(|(kind, _)| kind != "unknown_kind" && mutation_kinds(4).contains(&kind.as_str()));
    if let Some(of_5) = of_5.filter(|_| is_alike) {
        assert!(mutate_records(&base.records, &of_5, request) == found, "version 5 is mutated otherwise: {request:?}");
    }
    found
}

#[track_caller]
fn apply(base: &Base, request: &MutationRequest) -> MutatedStream {
    mutated(base, request).expect("the request can be met")
}

#[track_caller]
fn assert_same_records(found: &[WireRecord], expected: &[WireRecord], what: &str) {
    if let Some(i) = (0..found.len().min(expected.len())).find(|&i| found[i] != expected[i]) {
        panic!("{what}: record {i} is\n{:?}\ninstead of\n{:?}", found[i], expected[i]);
    }
    assert_eq!(found.len(), expected.len(), "{what}: number of records");
}

/// Compares `mutate_records` with the prediction; false when both run out of targets.
#[track_caller]
fn agrees(base: &Base, seed: u64, kinds: &[(usize, u32)]) -> bool {
    let what = format!("seed {seed}, kinds {kinds:?}");
    let found = mutated(base, &request(seed, kinds));
    let Some((x, applied)) = predict(base, seed, kinds) else {
        assert_eq!(found.expect_err(&what).exit, 64, "{what}");
        return false;
    };
    let found = found.expect(&what);
    assert_eq!(found.applied, applied, "{what}");
    assert_same_records(&found.records, &x.records(), &what);
    assert_eq!(found.counts, x.counts(), "{what}");
    true
}

/// One application of kind `k` under enough seeds to reach every target and every offer: the bytes, the
/// `applied` line, the counts, and that nothing else moved.
#[track_caller]
fn one_application(k: usize) {
    one_application_on(&small(), k);
}

/// As [`one_application`], on another stream. The last seeds tell a mutation seed cut to 32 bits.
#[track_caller]
fn one_application_on(base: &Base, k: usize) {
    let mut reached = BTreeSet::new();
    for seed in (0..300).chain([u64::MAX, 1 << 63, 0xDEAD_BEEF_0000_0001]) {
        assert!(agrees(base, seed, &[(k, 1)]));
        let (x, applied) = predict(base, seed, &[(k, 1)]).expect("a target");
        assert_ne!(x.records(), base.records, "seed {seed}: the edit has an effect");
        reached.insert(applied[0].position as usize);
    }
    assert_eq!(reached.into_iter().collect::<Vec<_>>(), (base.targets)(k).iter().map(|t| t.0).collect::<Vec<_>>());
}

// @spec NC-GYM-CARD-WORLD-152
#[test]
fn duplicate_leg_writes_the_drawn_leg_a_second_time_directly_after_itself() {
    one_application(1);
}

// @spec NC-GYM-CARD-WORLD-153
#[test]
fn duplicate_message_inserts_a_copy_of_all_legs_directly_after_the_next_tick() {
    one_application(2);
}

// @spec NC-GYM-CARD-WORLD-154
#[test]
fn drop_leg_removes_the_drawn_leg_of_a_request() {
    one_application(3);
}

// @spec NC-GYM-CARD-WORLD-155
#[test]
fn swap_legs_writes_the_auth_record_leg_before_the_auth_decide_leg() {
    one_application(4);
}

// @spec NC-GYM-CARD-WORLD-156
#[test]
fn swap_messages_exchanges_a_message_with_its_accounts_next_later_one_and_skips_equal_timestamps() {
    one_application(5);
}

// @spec NC-GYM-CARD-WORLD-157
#[test]
fn split_by_tick_moves_the_auth_record_leg_of_a_windows_last_request_to_directly_after_the_next_tick() {
    one_application(6);
}

// @spec NC-GYM-CARD-WORLD-158
#[test]
fn split_by_checkpoint_moves_the_auth_record_leg_of_a_days_last_request_behind_the_checkpoint() {
    one_application(7);
    one_application_on(&month_end(), 7);
}

// @spec NC-GYM-CARD-WORLD-159
#[test]
fn corrupt_record_flips_one_bit_of_a_data_record_and_leaves_its_crc() {
    one_application(8);
}

// @spec NC-GYM-CARD-WORLD-160
#[test]
fn corrupt_tick_flips_one_bit_of_a_tick_other_than_the_first() {
    one_application(9);
}

// @spec NC-GYM-CARD-WORLD-161
#[test]
fn corrupt_checkpoint_flips_one_bit_of_a_checkpoint_other_than_the_last() {
    one_application(10);
}

// @spec NC-GYM-CARD-WORLD-159, NC-GYM-CARD-WORLD-160, NC-GYM-CARD-WORLD-161
#[test]
fn the_corrupting_kinds_flip_any_bit_but_the_crc_present_flag() {
    let base = small();
    let mut flipped = BTreeSet::new();
    for seed in 0..12_000 {
        for k in [8, 9, 10] {
            let found = apply(&base, &request(seed, &[(k, 1)]));
            let (before, after) = (file_bytes(&base.records), file_bytes(&found.records));
            let at: Vec<usize> = (0..before.len()).filter(|&i| before[i] != after[i]).collect();
            assert_eq!(at.len(), 1, "seed {seed}, kind {k}");
            let bits = before[at[0]] ^ after[at[0]];
            assert_eq!(bits.count_ones(), 1, "seed {seed}, kind {k}");
            flipped.insert((at[0] % 128) * 8 + bits.trailing_zeros() as usize);
        }
    }
    let expected: BTreeSet<usize> = (0..1_024).filter(|&bit| bit != 352).collect();
    assert_eq!(flipped, expected);
}

// @spec NC-GYM-CARD-WORLD-162
#[test]
fn clear_crc_flag_zeroes_the_flags_and_the_crc_of_a_data_record() {
    one_application(11);
}

// @spec NC-GYM-CARD-WORLD-163
#[test]
fn amount_out_of_range_sets_the_drawn_amount_on_every_leg() {
    one_application(12);
}

// @spec NC-GYM-CARD-WORLD-164
#[test]
fn unknown_kind_sets_a_category_code_the_rules_do_not_define() {
    one_application(13);
}

// @spec NC-GYM-CARD-WORLD-165
#[test]
fn wrong_slot_kind_addresses_the_drawn_leg_to_a_slot_of_another_kind() {
    one_application(14);
    one_application_on(&month_end(), 14);
}

// @spec NC-GYM-CARD-WORLD-166
#[test]
fn slot_out_of_plan_addresses_the_drawn_leg_past_the_table() {
    one_application(15);
    one_application_on(&month_end(), 15);
}

// @spec NC-GYM-CARD-WORLD-167
#[test]
fn wrong_account_addresses_the_auth_decide_leg_to_another_account_and_keeps_the_payload() {
    one_application(16);
    one_application_on(&month_end(), 16);
}

// @spec NC-GYM-CARD-WORLD-168
#[test]
fn request_number_repeated_gives_a_request_the_number_of_the_accounts_previous_one() {
    one_application(17);
    one_application_on(&month_end(), 17);
}

// @spec NC-GYM-CARD-WORLD-169
#[test]
fn request_number_beyond_log_moves_a_request_16_to_31_numbers_on_within_its_block() {
    one_application(18);
    one_application_on(&month_end(), 18);
}

// @spec NC-GYM-CARD-WORLD-170
#[test]
fn request_number_foreign_gives_a_request_the_approval_slot_of_another_account() {
    one_application(19);
    one_application_on(&month_end(), 19);
}

// @spec NC-GYM-CARD-WORLD-171
#[test]
fn orphan_clearing_inserts_a_clearing_of_a_never_cleared_request_after_the_next_tick() {
    one_application(20);
}

// @spec NC-GYM-CARD-WORLD-172
#[test]
fn early_clearing_moves_a_clearing_to_directly_before_the_request_it_names() {
    one_application(21);
}

// @spec NC-GYM-CARD-WORLD-173
#[test]
fn bad_timestamp_stamps_every_leg_outside_the_accepted_range() {
    one_application(22);
    one_application_on(&month_end(), 22);
}

// @spec NC-GYM-CARD-WORLD-174
#[test]
fn status_alert_sets_status_02_on_a_data_record() {
    one_application(23);
}

// @spec NC-GYM-CARD-WORLD-175
#[test]
fn status_poison_sets_status_ee_on_a_data_record() {
    one_application(24);
}

// @spec NC-GYM-CARD-WORLD-176
#[test]
fn status_unknown_sets_a_status_the_engine_does_not_define() {
    one_application(25);
}

// @spec NC-GYM-CARD-WORLD-177
#[test]
fn reserved_nonzero_sets_one_reserved_field_and_draws_a_scratch_byte_only_for_that_offer() {
    one_application(26);
}

// @spec NC-GYM-CARD-WORLD-178
#[test]
fn layout_unknown_sets_a_layout_nobody_defines() {
    one_application(27);
}

// @spec NC-GYM-CARD-WORLD-179
#[test]
fn layout_catalogue_sets_a_layout_of_the_engines_catalogue() {
    one_application(28);
}

// @spec NC-GYM-CARD-WORLD-180
#[test]
fn checkpoint_repeated_inserts_a_copy_of_a_checkpoint_directly_after_the_next_tick() {
    one_application(29);
}

// @spec NC-GYM-CARD-WORLD-181
#[test]
fn control_nonzero_sets_one_zero_field_of_a_control_record() {
    one_application(30);
}

// @spec NC-GYM-CARD-WORLD-182
#[test]
fn wrong_issuer_sets_the_drawn_issuer_on_both_legs() {
    one_application(31);
}

// @spec NC-GYM-CARD-WORLD-182
#[test]
fn wrong_issuer_wraps_the_greatest_issuer_to_1() {
    let mut base = small();
    base.manifest.params.issuers = 65_535;
    for r in base.records.iter_mut().filter(|r| r.category_code >= 2) {
        put_u16(r, 14, 65_535);
        *r = sealed(*r);
    }
    let mut seen = BTreeSet::new();
    for seed in 0..50 {
        let found = apply(&base, &request(seed, &[(31, 1)]));
        let at = found.applied[0].position as usize;
        assert_eq!(get_u16(&found.records[at], 14), get_u16(&found.records[at + 1], 14));
        seen.insert(get_u16(&found.records[at], 14));
    }
    assert_eq!(seen, BTreeSet::from([0, 1]));
}

// @spec NC-GYM-CARD-WORLD-183
#[test]
fn clearing_above_approval_raises_a_clearing_that_stays_within_the_greatest_amount() {
    one_application(32);
}

// @spec NC-GYM-CARD-WORLD-184
#[test]
fn drop_opening_removes_an_account_open_leg() {
    one_application(33);
}

// @spec NC-GYM-CARD-WORLD-185
#[test]
fn with_one_account_no_request_can_go_to_another_account() {
    let base = wide(1);
    for k in [16, 19] {
        let refused = mutate_records(&base.records, &base.manifest.params, &request(1, &[(k, 1)]));
        assert_eq!(refused.expect_err("no other account").exit, 64);
    }
    apply(&base, &request(1, &[(31, 1)]));
}

// @spec NC-GYM-CARD-WORLD-137, NC-GYM-CARD-WORLD-138, NC-GYM-CARD-WORLD-139, NC-GYM-CARD-WORLD-140, NC-GYM-CARD-WORLD-231
#[test]
fn requests_of_several_kinds_and_counts_give_exactly_the_stream_the_design_prescribes() {
    let base = small();
    let (mut met, mut refused) = (0, 0);
    for seed in 0..3_000u64 {
        // One to six kinds in table order, one to three applications of each.
        let mut pick = SplitMix64::new(seed);
        let kinds: BTreeSet<usize> = (0..1 + pick.next() % 6).map(|_| 1 + (pick.next() % 33) as usize).collect();
        let kinds: Vec<(usize, u32)> = kinds.into_iter().map(|k| (k, 1 + (pick.next() % 3) as u32)).collect();
        if agrees(&base, seed, &kinds) {
            met += 1;
        } else {
            refused += 1;
        }
    }
    assert!(met > 300 && refused > 300, "{met} requests met, {refused} refused: both sides must be exercised");
}

// @spec NC-GYM-CARD-WORLD-140
#[test]
fn a_kind_that_touches_two_messages_takes_both_from_every_later_application() {
    let base = small();
    for seed in 0..100 {
        // Five early clearings touch all clearings and the five requests they name; 11, 24 and 29 are left.
        assert!(agrees(&base, seed, &[(21, 5), (31, 3)]));
        assert!(!agrees(&base, seed, &[(21, 5), (31, 4)]));
        assert!(!agrees(&base, seed, &[(21, 5), (32, 1)]));
    }
}

// @spec NC-GYM-CARD-WORLD-138
#[test]
fn the_draws_of_one_application_do_not_shift_those_of_the_next() {
    let base = small();
    for seed in 0..200 {
        // Kind 26 makes one or two draws after the target; its second application must not notice.
        let found = apply(&base, &request(seed, &[(26, 2)]));
        let all = targets_of_small(26);
        let first = all[Draws::new(seed, 26, 0).below(24) as usize].clone();
        let left: Vec<_> = all.iter().filter(|t| t.1 != first.1).collect();
        let second = left[Draws::new(seed, 26, 1).below(left.len() as u64) as usize];
        assert_eq!([found.applied[0].position, found.applied[1].position], [first.0 as u64, second.0 as u64]);
    }
}

// @spec NC-GYM-CARD-WORLD-141
#[test]
fn a_control_record_that_marks_a_place_can_still_be_a_target() {
    let base = small();
    for seed in 0..50 {
        // All thirteen copies stand after TICKs, and every TICK but the first is then corrupted.
        assert!(agrees(&base, seed, &[(2, 13), (9, 6)]));
        // The split marks CHECKPOINT 2, which is then corrupted with CHECKPOINT 1.
        assert!(agrees(&base, seed, &[(7, 1), (10, 2)]));
    }
}

// @spec NC-GYM-CARD-WORLD-171
#[test]
fn an_orphan_clearing_carries_the_ticks_base_timestamp_even_when_that_tick_is_corrupted() {
    let base = small();
    for seed in 0..300 {
        assert!(agrees(&base, seed, &[(9, 6), (20, 2)]));
    }
}

// @spec NC-GYM-CARD-WORLD-142
#[test]
fn records_that_land_in_one_gap_stand_in_table_order_and_then_by_application() {
    let base = small();
    let mut most = 0;
    for seed in 0..500 {
        let kinds = [(2, 3), (6, 1), (20, 1), (29, 1)];
        if agrees(&base, seed, &kinds) {
            let (x, _) = predict(&base, seed, &kinds).expect("met");
            most = most.max(x.gaps.iter().map(Vec::len).max().unwrap_or(0));
        }
    }
    assert!(most >= 4, "at most {most} records shared a gap: the order was not exercised");
}

// @spec NC-GYM-CARD-WORLD-136
#[test]
fn the_same_request_gives_the_same_bytes_in_any_order_of_its_kinds() {
    let base = wide(8);
    let mut kinds = all_kinds();
    kinds[1].1 = 3;
    kinds[19].1 = 2;
    let first = apply(&base, &request(5, &kinds));
    assert_eq!(apply(&base, &request(5, &kinds)), first);
    for turn in [1, 7, 20] {
        kinds.rotate_left(turn);
        assert_eq!(apply(&base, &request(5, &kinds)), first);
    }
    kinds.reverse();
    assert_eq!(apply(&base, &request(5, &kinds)), first);
}

/// The first legs of the messages, and the control records, that an application at `at` touches (§8.3).
fn touches(base: &[WireRecord], kind: &str, at: usize) -> Vec<usize> {
    let head = |i: usize| if base[i].category_code == 3 { i - 1 } else { i };
    let slot = |i: usize| (get_u32(&base[i], 0), get_u32(&base[i], 4));
    let is_leg = |i: &usize| matches!(base[*i].category_code, 2 | 4);
    let decide = |approval: u32| {
        (0..base.len()).find(|&i| base[i].category_code == 2 && slot(i).1 == approval).expect("a request")
    };
    let mut touched = vec![head(at)];
    match kind {
        "swap_messages" => {
            touched.extend((at + 1..base.len()).filter(is_leg).find(|&i| slot(i).0 == slot(at).0));
        }
        "request_number_repeated" => touched.push(decide(slot(at).1 - 1)),
        "early_clearing" => touched.push(decide(slot(at).1)),
        _ => {}
    }
    touched
}

// @spec NC-GYM-CARD-WORLD-137, NC-GYM-CARD-WORLD-140
#[test]
fn all_kinds_together_on_one_base_touch_no_message_twice() {
    let base = wide(8);
    for seed in 0..100 {
        let found = apply(&base, &request(seed, &all_kinds()));
        let kinds: Vec<&str> = found.applied.iter().map(|a| a.kind.as_str()).collect();
        assert_eq!(kinds, mutation_kinds(1), "one application each, in table order");
        let mut touched = BTreeSet::new();
        for a in &found.applied {
            for message in touches(&base.records, &a.kind, a.position as usize) {
                assert!(touched.insert(message), "seed {seed}: {a:?} touches {message} again");
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-143
#[test]
fn every_record_has_a_valid_crc_unless_a_kind_is_aimed_at_the_crc() {
    let base = wide(8);
    let kinds: Vec<_> = all_kinds().into_iter().filter(|k| !(8..=11).contains(&k.0)).collect();
    for seed in 0..50 {
        let found = apply(&base, &request(seed, &kinds));
        assert_eq!(found.records.iter().position(|r| !has_valid_crc(r)), None, "seed {seed}");
    }
    for k in 8..=11 {
        let found = apply(&base, &request(1, &[(k, 1)]));
        assert_eq!(found.records.iter().filter(|r| !has_valid_crc(r)).count(), 1, "kind {k}");
    }
}

// @spec NC-GYM-CARD-WORLD-144, NC-GYM-CARD-WORLD-145
#[test]
fn the_first_tick_and_the_last_checkpoint_survive_every_kind_even_when_all_others_are_hit() {
    let base = wide(8);
    // 40 TICKs besides the first and 10 CHECKPOINTs besides the last.
    let mut exhausted = all_kinds();
    exhausted[8].1 = 38;
    exhausted[9].1 = 5;
    exhausted[28].1 = 4;
    exhausted[29].1 = 3;
    for seed in 0..20 {
        for kinds in [all_kinds(), exhausted.clone()] {
            let found = apply(&base, &request(seed, &kinds)).records;
            let first_tick = base.records[8];
            let at = found.iter().position(|r| *r == first_tick).expect("the first TICK is unchanged");
            assert!(found[..at].iter().all(|r| !matches!(r.status_flag, 0xFC | 0xFE | 0xFF)), "seed {seed}");
            assert_eq!(found[found.len() - 2..], base.records[base.records.len() - 2..], "seed {seed}");
        }
    }
    for (k, all_but_one) in [(9, 40), (10, 10), (29, 10), (30, 50)] {
        apply(&base, &request(1, &[(k, all_but_one)]));
        let refused = mutate_records(&base.records, &base.manifest.params, &request(1, &[(k, all_but_one + 1)]));
        assert_eq!(refused.expect_err("the protected record is no target").exit, 64, "kind {k}");
    }
}

// @spec NC-GYM-CARD-WORLD-133
#[test]
fn a_request_with_more_applications_than_targets_is_refused_with_64() {
    let base = small();
    for (k, enough) in [(33, 3), (10, 2), (7, 1), (20, 2), (3, 8)] {
        apply(&base, &request(1, &[(k, enough)]));
        for count in [enough + 1, u32::MAX] {
            let refused = mutate_records(&base.records, &base.manifest.params, &request(1, &[(k, count)]));
            assert_eq!(refused.expect_err("too few targets").exit, 64, "kind {k}, count {count}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-148
#[test]
fn a_position_is_the_messages_first_leg_or_the_single_record_itself() {
    let base = small();
    for k in 1..=33 {
        let mut second_legs = 0;
        for seed in 0..300 {
            let at = apply(&base, &request(seed, &[(k, 1)])).applied[0].position as usize;
            second_legs += u32::from(base.records[at].category_code == 3);
        }
        let single_record = matches!(k, 8..=11 | 23..=30);
        assert_eq!(second_legs > 0, single_record && !matches!(k, 9 | 10 | 29 | 30), "kind {k}");
    }
}

// @spec NC-GYM-CARD-WORLD-149
#[test]
fn records_are_counted_under_their_base_kind_and_copies_under_the_kind_they_copy() {
    let base = small();
    let of = |k: usize| apply(&base, &request(1, &[(k, 1)])).counts;
    let whole = base.manifest.records.clone();
    for damaging in [8, 9, 10, 13, 23, 25, 30] {
        assert_eq!(of(damaging), whole, "kind {damaging} changes no count");
    }
    assert_eq!(of(20), RecordCounts { total: 36, clearing: 6, ..whole.clone() });
    assert_eq!(of(29), RecordCounts { total: 36, checkpoint: 4, ..whole.clone() });
    assert_eq!(of(33), RecordCounts { total: 34, account_open: 2, ..whole });
}

fn facts() -> FileFacts {
    FileFacts { bytes: 4_608, sha256: [0xAB; 32] }
}

fn small_mutated() -> (Base, MutationRequest, Manifest) {
    let base = small();
    let request = request(0x8000_0000_0000_FEED, &[(20, 2), (29, 1)]);
    let applied = |kind: &str, application, position| Applied { kind: kind.to_string(), application, position };
    let stream = MutatedStream {
        records: base.records.clone(),
        applied: vec![
            applied("orphan_clearing", 0, 24),
            applied("orphan_clearing", 1, 11),
            applied("checkpoint_repeated", 0, 4),
        ],
        counts: RecordCounts { total: 36, ..base.manifest.records.clone() },
    };
    let manifest = mutated_manifest(&base.manifest, &request, &stream, facts());
    assert_eq!(
        manifest.derivation,
        Derivation::Mutated {
            base_ingress_sha256: base.manifest.ingress_sha256,
            request: request.clone(),
            applied: stream.applied,
        }
    );
    assert_eq!(manifest.records, stream.counts);
    (base, request, manifest)
}

// @spec NC-GYM-CARD-WORLD-146, NC-GYM-CARD-WORLD-150
#[test]
fn a_mutated_manifest_keeps_versions_parameters_slot_plan_and_world_counts_of_its_base() {
    let (base, _, manifest) = small_mutated();
    let expected = Manifest {
        records: manifest.records.clone(),
        ingress_bytes: 4_608,
        ingress_sha256: [0xAB; 32],
        derivation: manifest.derivation.clone(),
        ..base.manifest
    };
    assert_eq!(manifest, expected);
}

// @spec NC-GYM-CARD-WORLD-147
#[test]
fn a_mutated_manifest_ends_with_its_base_its_request_one_line_per_application_and_its_identity() {
    let (base, _, manifest) = small_mutated();
    let hex: String = base.manifest.ingress_sha256.iter().map(|b| format!("{b:02x}")).collect();
    let text = String::from_utf8(manifest.to_bytes()).expect("ASCII");
    assert!(text.contains("\nkind = mutated\n"));
    let tail = format!(
        "\ningress_sha256 = {}\nbase_ingress_sha256 = {hex}\nmutation_seed = 800000000000feed\n\
         mutation = orphan_clearing:2\nmutation = checkpoint_repeated:1\napplied = orphan_clearing:0:24\n\
         applied = orphan_clearing:1:11\napplied = checkpoint_repeated:0:4\n",
        "ab".repeat(32)
    );
    let (lines, last) = text.split_at(text.rfind("identity = ").expect("a line identity"));
    assert!(lines.ends_with(&tail) && last.lines().count() == 1, "{text}");
}

// @spec NC-GYM-CARD-WORLD-131, NC-GYM-CARD-WORLD-229
#[test]
fn a_manifest_is_the_requested_one_by_kind_base_versions_parameters_seed_kinds_and_counts_alone() {
    let (base, asked, manifest) = small_mutated();
    let requested = |m: &Manifest| is_requested(&base.manifest, &asked, m);
    assert!(requested(&manifest));
    let mut other_lines = manifest.clone();
    other_lines.records.tick += 1;
    other_lines.world.clearings += 1;
    other_lines.ingress_sha256 = [1; 32];
    assert!(requested(&other_lines), "the other lines follow from these and are not compared");

    assert!(!requested(&base.manifest), "kind");
    let change = |edit: &dyn Fn(&mut Manifest)| {
        let mut m = manifest.clone();
        edit(&mut m);
        requested(&m)
    };
    assert!(!change(&|m| m.generator_version = 2));
    assert!(!change(&|m| m.params.rules = Rules::of(6)));
    assert!(!change(&|m| m.params.prompt_max_s += 1));
    let derived = |edit: &dyn Fn(&mut [u8; 32], &mut MutationRequest)| {
        change(&|m| match &mut m.derivation {
            Derivation::Mutated { base_ingress_sha256, request, .. } => edit(base_ingress_sha256, request),
            _ => unreachable!(),
        })
    };
    assert!(!derived(&|sha, _| sha[31] ^= 1));
    assert!(!derived(&|_, r| r.seed += 1));
    assert!(!derived(&|_, r| r.kinds[0].1 += 1));
    assert!(!derived(&|_, r| r.kinds[1].0 = "drop_opening".to_string()));
    assert!(!derived(&|_, r| r.kinds.truncate(1)));
}

/// The requests that §8.1, step 1 refuses.
fn bad_requests() -> Vec<MutationRequest> {
    let of = |kinds: &[(&str, u32)]| MutationRequest {
        seed: 1,
        kinds: kinds.iter().map(|k| (k.0.to_string(), k.1)).collect(),
    };
    vec![
        of(&[]),
        of(&[("drop_leg", 1), ("drop_legs", 1)]),
        of(&[("Drop_leg", 1)]),
        of(&[("", 1)]),
        of(&[("drop_leg", 0)]),
        of(&[("drop_leg", 1), ("swap_legs", 0)]),
        of(&[("drop_leg", 1), ("swap_legs", 1), ("drop_leg", 2)]),
    ]
}

// @spec NC-GYM-CARD-WORLD-130
#[test]
fn a_request_that_is_empty_or_names_an_unknown_kind_a_kind_twice_or_a_count_of_0_is_refused_with_64() {
    let base = small();
    for bad in bad_requests() {
        let refused = mutate_records(&base.records, &base.manifest.params, &bad);
        assert_eq!(refused.expect_err("a bad request").exit, 64, "{bad:?}");
    }
    for (i, name) in MUTATION_KINDS.iter().enumerate() {
        let kind = MutationKind::from_name(name).expect("a kind of the table");
        assert_eq!((kind, usize::from(kind.number()), kind.name()), (MutationKind::ALL[i], i + 1, *name));
    }
    assert_eq!(MutationKind::from_name("drop_legs"), None);
}

// @spec NC-GYM-CARD-WORLD-226, NC-GYM-CARD-WORLD-134
#[test]
fn a_bad_request_is_refused_before_base_and_target_are_looked_at() {
    let dir = scratch("bad-request");
    std::fs::create_dir(dir.join("target")).expect("target directory");
    std::fs::write(dir.join("target/ingress.manifest"), "no manifest").expect("a damaged manifest");
    let before = snapshot(&dir);
    for bad in bad_requests() {
        for target in ["target", "missing"] {
            let refused = mutate(&dir.join("no-base"), &dir.join(target), &bad);
            assert_eq!(refused.expect_err("a bad request").exit, 64, "{bad:?}");
        }
    }
    assert_eq!(snapshot(&dir), before);
}

/// A directory with the small stream in `base`.
fn with_base(test: &str) -> (PathBuf, Base) {
    let dir = scratch(test);
    let base = small();
    write_stream(&dir.join("base"), &file_bytes(&base.records), &base.manifest);
    (dir, base)
}

/// Calls `mutate` from `base` to `target`, and requires this refusal and an untouched directory tree.
#[track_caller]
fn refused(dir: &Path, base: &str, target: &str, request: &MutationRequest, exit: i32) -> WorldError {
    let before = snapshot(dir);
    let e = mutate(&dir.join(base), &dir.join(target), request).expect_err("a refusal");
    assert_eq!(e.exit, exit, "{e}");
    assert_eq!(snapshot(dir), before, "a refusal changes nothing: {e}");
    e
}

// @spec NC-GYM-CARD-WORLD-135, NC-GYM-CARD-WORLD-136, NC-GYM-CARD-WORLD-146
#[test]
fn mutate_writes_stream_and_manifest_and_leaves_the_base_alone() {
    let (dir, base) = with_base("writes");
    let before = snapshot(&dir.join("base"));
    let kinds = [(1, 2), (20, 1), (30, 1)];
    let manifest = mutate(&dir.join("base"), &dir.join("deep/target"), &request(3, &kinds)).expect("mutate");
    assert_eq!(snapshot(&dir.join("base")), before);

    let (x, applied) = predict(&base, 3, &kinds).expect("met");
    let bytes = std::fs::read(dir.join("deep/target/ingress.bin")).expect("the stream");
    assert_eq!(bytes, file_bytes(&x.records()));
    assert_eq!(
        manifest,
        Manifest {
            records: x.counts(),
            ingress_bytes: bytes.len() as u64,
            ingress_sha256: sha256(&bytes),
            derivation: Derivation::Mutated {
                base_ingress_sha256: base.manifest.ingress_sha256,
                request: request(3, &kinds),
                applied,
            },
            ..base.manifest
        }
    );
    assert_eq!(Manifest::read(&dir.join("deep/target/ingress.manifest")), Ok(manifest));

    let turned = [(30, 1), (1, 2), (20, 1)];
    mutate(&dir.join("base"), &dir.join("again"), &request(3, &turned)).expect("mutate");
    for file in ["ingress.bin", "ingress.manifest"] {
        let read = |d: &str| std::fs::read(dir.join(d).join(file)).expect("a finished stream");
        assert_eq!(read("again"), read("deep/target"), "{file}");
    }
}

// @spec NC-GYM-CARD-WORLD-229, NC-GYM-CARD-WORLD-230
#[test]
fn a_finished_target_is_left_alone_and_a_damaged_one_is_refused_with_65() {
    let (dir, _) = with_base("finished");
    let asked = request(3, &[(4, 2), (12, 1)]);
    let first = mutate(&dir.join("base"), &dir.join("target"), &asked).expect("mutate");
    let before = snapshot(&dir);
    assert_eq!(mutate(&dir.join("base"), &dir.join("target"), &asked), Ok(first.clone()));
    let turned = request(3, &[(12, 1), (4, 2)]);
    assert_eq!(mutate(&dir.join("base"), &dir.join("target"), &turned), Ok(first));
    assert_eq!(snapshot(&dir), before);

    let stream = dir.join("target/ingress.bin");
    let whole = std::fs::read(&stream).expect("the stream");
    let mut flipped = whole.clone();
    flipped[700] ^= 1;
    for damaged in [flipped, whole[..whole.len() - 1].to_vec(), Vec::new()] {
        std::fs::write(&stream, damaged).expect("damage");
        refused(&dir, "base", "target", &asked, 65);
    }
    std::fs::remove_file(&stream).expect("remove");
    refused(&dir, "base", "target", &asked, 65);
}

// @spec NC-GYM-CARD-WORLD-131, NC-GYM-CARD-WORLD-134, NC-GYM-CARD-WORLD-086
#[test]
fn a_target_that_holds_another_manifest_is_refused_with_64() {
    let (dir, _) = with_base("other-target");
    let asked = [(4, 2), (12, 1)];
    mutate(&dir.join("base"), &dir.join("target"), &request(3, &asked)).expect("mutate");
    let refused_by_name = |target: &str, asked: &MutationRequest| {
        let e = refused(&dir, "base", target, asked, 64);
        assert!(e.message.contains(dir.join(target).to_str().expect("UTF-8")), "{e}");
    };
    refused_by_name("target", &request(4, &asked));
    refused_by_name("target", &request(3, &[(4, 1), (12, 1)]));
    refused_by_name("target", &request(3, &[(4, 2)]));
    refused_by_name("target", &request(3, &[(4, 2), (13, 1)]));
    refused_by_name("base", &request(3, &asked));
}

// @spec NC-GYM-CARD-WORLD-132, NC-GYM-CARD-WORLD-134
#[test]
fn a_base_that_is_not_an_intact_well_formed_stream_of_this_program_is_refused_with_65() {
    for base in [small(), paid(), at_version_3(paid()), at_version_4(paid()), limited()] {
        refuses_what_is_not_this_base(&base);
    }
}

fn refuses_what_is_not_this_base(base: &Base) {
    let dir = scratch(&format!("bad-base-{}", base.manifest.rules_version()));
    write_stream(&dir.join("base"), &file_bytes(&base.records), &base.manifest);
    let asked = request(3, &[(4, 1)]);
    let bytes = file_bytes(&base.records);
    let with = |edit: &dyn Fn(&mut Manifest)| {
        let mut m = base.manifest.clone();
        edit(&mut m);
        m
    };
    let mut flipped = bytes.clone();
    flipped[700] ^= 1;
    let edited = Derivation::Edited {
        base_ingress_sha256: [1; 32],
        base_kind: crate::world::Kind::WellFormed,
        label: "cut".to_string(),
    };
    let bases = [
        ("generator", bytes.clone(), with(&|m| m.generator_version = 2)),
        ("rules", bytes.clone(), with(&|m| m.params.rules = Rules::of(6))),
        ("edited", bytes.clone(), with(&|m| m.derivation = edited.clone())),
        ("flipped", flipped, base.manifest.clone()),
        ("cut", bytes[..bytes.len() - 128].to_vec(), base.manifest.clone()),
    ];
    for (name, stream, manifest) in bases {
        write_stream(&dir.join(name), &stream, &manifest);
        refused(&dir, name, "target", &asked, 65);
    }
    std::fs::create_dir(dir.join("text")).expect("directory");
    std::fs::write(dir.join("text/ingress.bin"), &bytes).expect("stream");
    std::fs::write(dir.join("text/ingress.manifest"), "format = 1\n").expect("manifest");
    refused(&dir, "text", "target", &asked, 65);
    mutate(&dir.join("base"), &dir.join("mutated"), &asked).expect("mutate");
    refused(&dir, "mutated", "target", &asked, 65);
}

// @spec NC-GYM-CARD-WORLD-133, NC-GYM-CARD-WORLD-134
#[test]
fn too_few_targets_leave_no_target_directory_behind() {
    let (dir, _) = with_base("too-few");
    refused(&dir, "base", "target", &request(3, &[(33, 4)]), 64);
    assert!(!dir.join("target").exists());
}

// @spec NC-GYM-CARD-WORLD-227, NC-GYM-CARD-WORLD-228
#[test]
fn the_base_is_judged_before_the_target_and_the_target_before_the_number_of_targets() {
    let (dir, base) = with_base("order");
    let mut foreign = base.manifest.clone();
    foreign.generator_version = 2;
    write_stream(&dir.join("foreign"), &file_bytes(&base.records), &foreign);
    let asked = request(3, &[(4, 1)]);
    let too_many = request(3, &[(33, 4)]);
    // A target that alone would give 64; the base gives 65 and the same message as without that target.
    write_stream(&dir.join("other"), &file_bytes(&base.records), &base.manifest);
    let alone = refused(&dir, "foreign", "missing", &asked, 65);
    assert_eq!(refused(&dir, "foreign", "other", &asked, 65), alone);
    // A target that does not parse gives 65, although too few targets would give 64.
    std::fs::create_dir(dir.join("damaged")).expect("directory");
    std::fs::write(dir.join("damaged/ingress.manifest"), "format = 1\n").expect("manifest");
    let alone = refused(&dir, "base", "damaged", &asked, 65);
    assert_eq!(refused(&dir, "base", "damaged", &too_many, 65), alone);
    // Both give 64: the message is the target's.
    let alone = refused(&dir, "base", "other", &asked, 64);
    assert_eq!(refused(&dir, "base", "other", &too_many, 64), alone);
}

// @spec NC-GYM-CARD-WORLD-151
#[test]
fn check_reports_the_property_each_kind_is_said_to_break() {
    // The column "Breaks" of world-design.md §8.3, by kind number.
    const BREAKS: [&[u8]; 33] = [
        &[9], &[4, 10], &[9], &[9], &[4], &[9], &[9], &[2], &[2], &[2], &[2], &[12], &[3], &[11], &[11], &[11], &[10],
        &[10], &[11], &[10], &[4], &[5], &[3], &[3], &[3], &[3], &[3], &[3], &[4, 6], &[3], &[11], &[14], &[8],
    ];
    let dir = scratch("breaks");
    let base = small();
    let file = dir.join("ingress.bin");
    std::fs::write(&file, file_bytes(&base.records)).expect("stream");
    assert_eq!(check(&file, &base.manifest), Ok(Vec::new()), "the hand-built base is well formed");
    for k in 1..=33 {
        for seed in 0..40 {
            for count in 1..=2 {
                let asked = request(seed, &[(k, count)]);
                let Ok(stream) = mutate_records(&base.records, &base.manifest.params, &asked) else {
                    assert!(count > 1, "kind {k}");
                    continue;
                };
                let bytes = file_bytes(&stream.records);
                std::fs::write(&file, &bytes).expect("stream");
                let facts = FileFacts { bytes: bytes.len() as u64, sha256: sha256(&bytes) };
                let manifest = mutated_manifest(&base.manifest, &asked, &stream, facts);
                let broken: Vec<u8> = check(&file, &manifest).expect("check").iter().map(|b| b.property).collect();
                for property in BREAKS[k - 1] {
                    assert!(broken.contains(property), "kind {k}, seed {seed}: W{property} not in {broken:?}");
                }
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-232
#[test]
fn a_stream_with_every_kind_applied_holds_a_dead_letter_of_each_reason_from_1_to_11() {
    let base = wide(8);
    let p = &base.manifest.params;
    for seed in 0..20 {
        let mut model = nc_gym_card_oracle::Model::new(&nc_gym_card_oracle::Params {
            accounts: p.accounts,
            start_day: p.start_date,
            days: p.end_date - p.start_date + 1,
            approvals: p.approvals_per_account,
            issuers: p.issuers,
            rules_version: 1,
            run_tag: 1,
            late_fee_first: 0,
            late_fee_repeat: 0,
            hold_days: 0,
        })
        .expect("accepted parameters");
        let mut reasons = BTreeSet::new();
        for r in apply(&base, &request(seed, &all_kinds())).records {
            let mut bytes = [0; 128];
            bytes.copy_from_slice(nc_abi::bytemuck::bytes_of(&r));
            reasons.extend(model.push(&bytes).dead_letter.map(|d| d.reason));
        }
        assert_eq!(reasons, (1..=11).collect::<BTreeSet<u16>>(), "seed {seed}");
    }
}

// @spec NC-GYM-CARD-WORLD-079, NC-GYM-CARD-WORLD-080, NC-GYM-CARD-WORLD-081
#[test]
fn mutate_writes_syncs_and_renames_the_stream_and_then_the_manifest() {
    let (dir, _) = with_base("write-order");
    let mut files = SeamFiles::failing_at(u32::MAX);
    mutate_with(&mut files, &dir.join("base"), &dir.join("target"), &request(3, &[(4, 2)])).expect("mutate");
    let expected = [
        "create directory",
        "create ingress.bin.tmp",
        "write ingress.bin.tmp",
        "sync ingress.bin.tmp",
        "rename ingress.bin.tmp to ingress.bin",
        "sync directory",
        "create ingress.manifest.tmp",
        "write ingress.manifest.tmp",
        "sync ingress.manifest.tmp",
        "rename ingress.manifest.tmp to ingress.manifest",
        "sync directory",
    ];
    assert_eq!(files.log(), expected);
}

// @spec NC-GYM-CARD-WORLD-082, NC-GYM-CARD-WORLD-208
#[test]
fn a_mutate_whose_write_fails_anywhere_gives_74_and_leaves_no_manifest_and_no_temporary_file() {
    let (dir, _) = with_base("write-fails");
    // The wide stream takes several writes, so that one between two records fails too.
    let wide = wide(8);
    write_stream(&dir.join("wide"), &file_bytes(&wide.records), &wide.manifest);
    for (from, least) in [("base", 11), ("wide", 12)] {
        let mut failures = 0;
        for fail_at in 0..1_000 {
            let target = dir.join(format!("{from}-{fail_at}"));
            let mut files = SeamFiles::failing_at(fail_at);
            let Err(e) = mutate_with(&mut files, &dir.join(from), &target, &request(3, &[(4, 2)])) else { break };
            assert_eq!(e.exit, 74, "operation {fail_at}: {e}");
            for left in ["ingress.bin.tmp", "ingress.manifest.tmp", "ingress.manifest"] {
                assert!(!target.join(left).exists(), "operation {fail_at} leaves {left}");
            }
            failures += 1;
        }
        assert!((least..1_000).contains(&failures), "{from}: {failures} operations failed, one at a time");
    }
}

#[test]
fn a_base_whose_manifest_vouches_for_a_stream_of_another_structure_is_refused_with_65() {
    let base = small();
    let cut = |from: usize, to: usize| base.records[from..to].to_vec();
    let without = |at: usize| [cut(0, at), cut(at + 1, 35)].concat();
    // No record, no end, no last CHECKPOINT, a CHECKPOINT before the first TICK, half a request.
    for records in [cut(0, 0), cut(0, 34), without(33), without(3), without(6), without(5)] {
        let refused = mutate_records(&records, &base.manifest.params, &request(1, &[(4, 1)]));
        assert_eq!(refused.expect_err("no well-formed stream").exit, 65);
    }
}
