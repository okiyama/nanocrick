// lane: v5-oracle
//! Rules version 5 on pseudo-random streams, through the oracle's public interface. Accounts get a
//! limit early, late, twice or never; requests skip numbers, overtake one another, come again windows
//! later, and pour in beyond the decision log. Each request must get the code that a second statement
//! of the rules gives it, written here on the whole history of the account instead of on its slot, and
//! every barrier must hold VL1 to VL5 (`mid-year-rule-design.md` §7). Version 4 runs beside version 5
//! on the streams without a limit (§1).

mod support;

use nc_gym_card_oracle::{Model, Params};
use support::*;

/// 1 January to 15 March 2028; the third statement month is cut short.
const SPRING: World = World {
    accounts: 5,
    start_day: 21_184,
    days: 75,
    statements: 3,
    approvals: 340,
    issuers: 3,
};

fn model(rules_version: u32) -> Model {
    Model::new(&Params {
        accounts: SPRING.accounts,
        start_day: SPRING.start_day,
        days: SPRING.days,
        approvals: SPRING.approvals,
        issuers: SPRING.issuers,
        rules_version,
        run_tag: 0xFEED_0000_0000_0015,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
    })
    .expect("accepted parameters")
}

// ---- the streams ----------------------------------------------------------------------------------

/// Which `LIMIT_SET` records a stream has.
#[derive(Clone, Copy, PartialEq)]
enum Limits {
    /// None that is accepted.
    Malformed,
    /// Of 1 to 40 requests.
    Small,
    /// So great that nobody reaches it.
    Great,
}

/// A `LIMIT_SET` that fails one check.
fn malformed(mix: &mut SplitMix64, a: u32, at: u64) -> Record {
    let good = limit_set_at(&SPRING, a, 3, at);
    match mix.below(7) {
        0 => limit_set_at(&SPRING, a, 0, at),
        1 => limit_set_at(&SPRING, a, 65_536 + mix.below(9) as i64, at),
        2 => with(&good, 64 + mix.below(64) as usize, &[1]),
        3 => with(&good, 32 + mix.below(8) as usize, &[1]),
        4 => without_crc(&good),
        5 => with(&good, 16, &SPRING.ledger(a).to_le_bytes()),
        _ => limit_set_at(&SPRING, a, 3, SPRING.open_ns() - 1),
    }
}

fn stream(seed: u64, limits: Limits) -> Vec<Record> {
    let mix = &mut SplitMix64(seed);
    let mut records = Vec::new();
    let mut next = [0_u32; 5];
    // Account 1 has request numbers above 255 from the start; account 4 opens late or never.
    next[1] = 250;
    let opens: [u64; 5] = std::array::from_fn(|a| match a {
        4 => 40 + mix.below(80),
        _ => 0,
    });
    let limited_at: [u64; 5] = std::array::from_fn(|_| mix.below(200));
    let mut past: Vec<Record> = Vec::new();
    for step in 0..75 * 4 {
        let at = SPRING.start_ns() + step * 6 * 3_600 * SECOND_NS + 1;
        for a in 0..5_u32 {
            let k = a as usize;
            if step == opens[k] {
                let day = 1 + mix.below(28) as u8;
                records.push(open(
                    &SPRING,
                    a,
                    4_000_000 + mix.below(4_000_000) as i64,
                    day,
                ));
            }
            let mut requests = mix.below(3);
            if mix.one_in(90) {
                requests = 20;
            }
            for _ in 0..requests {
                // A limit can stand between two requests of a window.
                if limits != Limits::Malformed && step >= limited_at[k] && mix.one_in(12) {
                    let value = match limits {
                        Limits::Great => 60_000 + mix.below(5_536),
                        _ => 1 + mix.below(40),
                    };
                    records.push(limit_set_at(&SPRING, a, value as i64, at));
                    if limits == Limits::Small && mix.one_in(2) {
                        // The account's last legs again, most of them from before the limit.
                        let own = |leg: &&Record| leg[16..20] == SPRING.auth(a).to_le_bytes();
                        let last: Vec<Record> =
                            past.iter().rev().filter(own).take(3).copied().collect();
                        records.extend(last.iter().rev());
                    }
                }
                if limits != Limits::Great && mix.one_in(40) {
                    records.push(malformed(mix, a, at));
                }
                if next[k] + 4 >= SPRING.approvals {
                    continue;
                }
                let mut numbers = vec![next[k]];
                next[k] += 1;
                if mix.one_in(12) {
                    // A number that is never offered.
                    next[k] += 1;
                } else if mix.one_in(12) {
                    // One request overtakes another.
                    numbers.insert(0, next[k]);
                    next[k] += 1;
                }
                for n in numbers {
                    let amount = if mix.one_in(15) {
                        9_000_000
                    } else {
                        1 + mix.below(9_000) as i64
                    };
                    let mut decide = leg_at(&SPRING, DECIDE, a, n, amount, at);
                    if mix.one_in(15) {
                        let wrong = (SPRING.issuer(a) + 1) % 3;
                        decide = with(&decide, 78, &wrong.to_le_bytes());
                    }
                    records.push(decide);
                    past.push(decide);
                    if !mix.one_in(10) {
                        records.push(leg_at(&SPRING, RECORD, a, n, amount, at));
                    }
                    // What is far too much is not cleared: it would use up the credit for good.
                    if amount < 9_000_000 && !mix.one_in(4) {
                        records.push(leg_at(&SPRING, CLEARING, a, n, amount, at));
                    }
                }
            }
        }
        // Legs again: of the last requests, and of any.
        for _ in 0..mix.below(3) {
            if !past.is_empty() {
                let all = past.len() as u64;
                let last = if mix.one_in(3) { all } else { all.min(12) };
                let back = 1 + mix.below(last);
                records.push(past[(all - back) as usize]);
            }
        }
        if !mix.one_in(9) {
            records.push(control(TICK, 0, at + 6 * 3_600 * SECOND_NS - 1));
        }
        records.push(control(CHECKPOINT, step + 1, 0));
    }
    records
}

// ---- the rules on whole histories -----------------------------------------------------------------

/// What an account's stream has said, in its order.
#[derive(Clone, Copy, PartialEq)]
enum Event {
    Opened,
    Limit(u16),
    /// The request number, and the code it was given, 0 for none.
    Request(u32, u8),
    /// An effective step, and whether it closed a cycle of the account.
    Step {
        closed: bool,
    },
}
use Event::*;

/// `request_limit`, `cycle_requests` and `limit_next` as VL5 states them.
fn claimed_by(history: &[Event]) -> [u16; 3] {
    let limit = history
        .iter()
        .enumerate()
        .find_map(|(k, event)| match event {
            Limit(value) => Some((k, *value)),
            _ => None,
        });
    let Some((at, limit)) = limit else {
        return [0; 3];
    };
    let since = &history[at + 1..];
    let numbers = |events: &[Event]| -> Vec<u32> {
        let of = |event: &Event| match event {
            Request(n, _) => Some(*n),
            _ => None,
        };
        events.iter().filter_map(of).collect()
    };
    let closed = since.iter().rposition(|e| *e == Step { closed: true });
    let cycle = closed.map_or(0, |k| k + 1);
    let before = numbers(&since[..cycle]);
    let mut greatest = before.iter().max().copied();
    let mut counting = 0;
    for n in numbers(&since[cycle..]) {
        if greatest.is_none_or(|g| n > g) {
            greatest = Some(n);
            counting += 1;
        }
    }
    let next = greatest.map_or(0, |g| g as u16 + 1);
    [limit, counting.min(limit), next]
}

/// Whether request `n` is within the limit, from what precedes it.
fn within(history: &[Event], n: u32) -> bool {
    let [limit, count, next] = claimed_by(history);
    limit == 0 || (n >= next.into() && count < limit)
}

/// Whether request `n` gets an entry of the decision log.
fn logged(history: &[Event], n: u32) -> bool {
    let window = history
        .iter()
        .rposition(|event| matches!(event, Step { .. }))
        .map_or(0, |k| k + 1);
    let base = history[..window]
        .iter()
        .filter_map(|event| match event {
            Request(n, _) => Some(n + 1),
            _ => None,
        })
        .max()
        .unwrap_or(0);
    let again = |event: &Event| matches!(event, Request(m, _) if *m == n);
    (base..base + 16).contains(&n) && !history[window..].iter().any(again)
}

// ---- the invariants -------------------------------------------------------------------------------

fn claimed(table: &[u8], a: u32) -> [u16; 3] {
    let auth = slot(table, SPRING.auth(a));
    [40, 42, 44].map(|byte| u16_at(&auth, byte))
}

/// The names of VL1 to VL4 that `table` violates; `earlier` is the table of a barrier before it.
fn violations(table: &[u8], earlier: &[u8]) -> Vec<&'static str> {
    let mut found = Vec::new();
    let mut hold = |name: &'static str, holds: bool| {
        if !holds && !found.contains(&name) {
            found.push(name);
        }
    };
    for a in 0..SPRING.accounts {
        let auth = slot(table, SPRING.auth(a));
        let [limit, count, next] = claimed(table, a);
        hold("VL1", limit != 0 || (count, next) == (0, 0));
        let [base, window_next] = [2, 4].map(|byte| u16_at(&auth, byte));
        hold(
            "VL2",
            count <= limit && count <= next && next <= window_next,
        );
        let refused = |n: u32| limit != 0 && auth[0] == 1 && n < next.into();
        for n in 0..SPRING.approvals {
            let response = slot(table, SPRING.approval(a, n))[49];
            hold("VL3", response != 5 || refused(n));
        }
        for j in 0..16 {
            let entry = u64_at(&auth, 16) >> (4 * j) & 0xF;
            hold("VL3", entry != 5 || refused(u32::from(base) + j));
        }
        let [limit_then, count_then, next_then] = claimed(earlier, a);
        let closed = |table| u16_at(&slot(table, SPRING.ledger(a)), 24);
        hold("VL4", limit_then == 0 || limit == limit_then);
        hold("VL4", next >= next_then);
        hold(
            "VL4",
            closed(table) != closed(earlier) || count >= count_then,
        );
    }
    found
}

// ---- the comparison -------------------------------------------------------------------------------

/// How often a stream met what it is there for.
#[derive(Debug, Default)]
struct Met {
    codes: [u32; 6],
    refused_unlogged: u32,
    overtaken: u32,
    again_counted: u32,
    closes_with_a_count: u32,
    second_limits: u32,
    rejected: u32,
    refused_above_255: u32,
}

/// The bytes that a data record of `kind` may change in the slot it addresses (LIMIT-037).
fn may_change(kind: u16, byte: usize) -> bool {
    match kind {
        OPEN => matches!(byte, 0 | 1 | 8..=15 | 24..=27),
        DECIDE => matches!(byte, 4 | 5 | 16..=23 | 28..=31 | 42..=45),
        RECORD => matches!(byte, 0 | 2..=15),
        CLEARING => matches!(byte, 0 | 16..=23),
        LIMIT_SET => matches!(byte, 40 | 41),
        _ => false,
    }
}

/// The bytes that differ, by slot. Compares slots before bytes, for the many records of a stream.
fn changes(before: &[u8], after: &[u8]) -> Vec<(u32, usize)> {
    let slots = before.chunks(64).zip(after.chunks(64)).enumerate();
    slots
        .filter(|(_, (then, now))| then != now)
        .flat_map(|(id, (then, now))| {
            let bytes = (0..64).filter(|&byte| then[byte] != now[byte]);
            bytes.map(move |byte| (id as u32, byte)).collect::<Vec<_>>()
        })
        .collect()
}

/// Runs a stream at version 5 beside the histories of its accounts.
fn compare(records: &[Record], met: &mut Met) {
    let mut model = model(5);
    let mut histories: Vec<Vec<Event>> = vec![Vec::new(); 5];
    let mut holds_window = [0_i64; 5];
    let mut table = model.slots();
    let mut barrier = table.clone();
    for (k, record) in records.iter().enumerate() {
        let outcome = model.push(record);
        let before = std::mem::replace(&mut table, model.slots());
        let changed = changes(&before, &table);
        let kind = u16::from_le_bytes([record[20], record[21]]);
        let id = u32::from_le_bytes(std::array::from_fn(|b| record[16 + b]));
        if record[22] == TICK {
            let settled = |table| u64_at(&slot(table, 0), 8);
            if settled(&before) == settled(&table) {
                assert_eq!(changed, []);
                continue;
            }
            for a in 0..5_u32 {
                let cycles = |table| u16_at(&slot(table, SPRING.ledger(a)), 24);
                let closed = cycles(&before) != cycles(&table);
                met.closes_with_a_count += u32::from(closed && claimed(&before, a)[1] > 0);
                histories[a as usize].push(Step { closed });
                holds_window[a as usize] = 0;
            }
            // LIMIT-042: of the bytes 32 to 63 of an AUTH slot a step writes only the count.
            let auth = |id: u32| (1..=5).contains(&id);
            let claimed = changed.iter().filter(|(id, byte)| auth(*id) && *byte >= 32);
            assert!(claimed.into_iter().all(|(_, byte)| [42, 43].contains(byte)));
        } else if record[22] == CHECKPOINT {
            assert_eq!(violations(&table, &barrier), Vec::<&str>::new(), "{k}");
            for a in 0..5 {
                let history = &histories[a as usize];
                assert_eq!(claimed(&table, a), claimed_by(history), "VL5 at {k}");
                let auth = slot(&table, SPRING.auth(a));
                let base = u32::from(u16_at(&auth, 2));
                // The code of a request is the only one that is not 0 among its legs'.
                let mut codes = vec![None; SPRING.approvals as usize];
                for event in history {
                    if let Request(n, code) = event {
                        let given = codes[*n as usize].get_or_insert(0);
                        *given = (*given).max(*code);
                    }
                }
                for n in 0..SPRING.approvals {
                    let code = codes[n as usize].unwrap_or(0);
                    let response = slot(&table, SPRING.approval(a, n))[49];
                    if n < base {
                        let wanted = if code == 0 { 15 } else { code };
                        assert_eq!(response, wanted, "request {n} of {a} at {k}");
                    } else {
                        assert_eq!(response, 0);
                        if n < base + 16 {
                            let entry = u64_at(&auth, 16) >> (4 * (n - base)) & 0xF;
                            assert_eq!(entry, u64::from(code), "entry of {n} at {k}");
                        }
                    }
                }
            }
            barrier = table.clone();
        } else if outcome.dead_letter.is_some() {
            assert_eq!((kind, changed.len()), (LIMIT_SET, 0));
            met.rejected += 1;
        } else {
            let stays = |(slot, byte): &(u32, usize)| *slot == id && may_change(kind, *byte);
            assert!(changed.iter().all(stays), "record {k}: {changed:?}");
            let a = (id - 1) as usize;
            match kind {
                OPEN => histories[a].push(Opened),
                LIMIT_SET => {
                    let limited = claimed_by(&histories[a])[0] != 0;
                    met.second_limits += u32::from(limited);
                    let value = u16::from_le_bytes([record[24], record[25]]);
                    histories[a].push(Limit(value));
                }
                DECIDE => {
                    let approval = u32::from_le_bytes(std::array::from_fn(|b| record[68 + b]));
                    let n = approval - SPRING.approval(id - 1, 0);
                    let amount = i64::from_le_bytes(std::array::from_fn(|b| record[24 + b]));
                    let issuer = u16::from_le_bytes([record[78], record[79]]);
                    let history = &histories[a];
                    let within = within(history, n);
                    let logged = logged(history, n);
                    let left = i64_at(&slot(&before, id), 8) - holds_window[a];
                    let code = if !logged {
                        0
                    } else if issuer != SPRING.issuer(id - 1) {
                        4
                    } else if !history.contains(&Opened) {
                        3
                    } else if !within {
                        5
                    } else if amount > left {
                        2
                    } else {
                        1
                    };
                    holds_window[a] += if code == 1 { amount } else { 0 };
                    assert_eq!(outcome.egress, code == 1, "record {k}: code {code}");
                    met.codes[usize::from(code)] += 1;
                    met.refused_unlogged += u32::from(!within && !logged);
                    met.refused_above_255 += u32::from(code == 5 && n > 255);
                    let [limit, _, next] = claimed_by(history);
                    let again = |e: &Event| matches!(e, Request(m, _) if *m == n);
                    let seen = history.iter().any(again);
                    met.overtaken += u32::from(limit != 0 && !seen && n < next.into());
                    met.again_counted += u32::from(limit != 0 && seen && n >= next.into());
                    histories[a].push(Request(n, code));
                }
                _ => {}
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-013, NC-GYM-CARD-RULES-LIMIT-014, NC-GYM-CARD-RULES-LIMIT-015
// @spec NC-GYM-CARD-RULES-LIMIT-018, NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-022
// @spec NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024, NC-GYM-CARD-RULES-LIMIT-027
// @spec NC-GYM-CARD-RULES-LIMIT-028, NC-GYM-CARD-RULES-LIMIT-034, NC-GYM-CARD-RULES-LIMIT-037
// @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-040, NC-GYM-CARD-RULES-LIMIT-042
// @spec NC-GYM-CARD-RULES-LIMIT-043, NC-GYM-CARD-RULES-LIMIT-044, NC-GYM-CARD-RULES-LIMIT-045
// @spec NC-GYM-CARD-RULES-LIMIT-046, NC-GYM-CARD-RULES-LIMIT-047, NC-GYM-CARD-PROOF-1280
#[test]
fn every_request_gets_the_code_its_history_gives_and_every_barrier_holds_vl1_to_vl5() {
    let mut met = Met::default();
    for seed in 0..10 {
        compare(&stream(0x5_0000 + seed, Limits::Small), &mut met);
    }
    println!("{met:?}");
    assert!(met.codes.iter().all(|&count| count >= 100), "{met:?}");
    let rare = [
        met.refused_unlogged,
        met.overtaken,
        met.again_counted,
        met.closes_with_a_count,
        met.second_limits,
        met.rejected,
        met.refused_above_255,
    ];
    assert!(rare.iter().all(|&count| count >= 20), "{met:?}");
}

/// Runs two streams at two versions; every outcome of a record they share and every barrier are equal,
/// apart from bytes 40 to 45 of AUTH slots where `claimed` says so.
fn assert_equal_runs(old: (u32, &[Record]), new: (u32, &[Record]), claimed: bool) -> [u32; 2] {
    let run = |(version, records): (u32, &[Record])| {
        let mut model = model(version);
        let (mut outcomes, mut tables) = (Vec::new(), Vec::new());
        for record in records {
            let outcome = model.push(record);
            let limit = record[20..23] == [6, 0, 1];
            if !limit || !claimed {
                outcomes.push(outcome);
            }
            assert!(!limit || claimed == outcome.dead_letter.is_none());
            if outcome.checkpoint {
                let mut table = model.slots();
                if claimed {
                    for id in 1..=SPRING.accounts as usize {
                        table[64 * id + 40..64 * id + 46].fill(0);
                    }
                }
                tables.push(table);
            }
        }
        (outcomes, tables)
    };
    let ((one, tables), (other, others)) = (run(old), run(new));
    assert!(one == other, "outcomes");
    assert!(tables == others, "tables");
    let count = |matches: fn(&nc_gym_card_oracle::Outcome) -> bool| {
        one.iter().filter(|outcome| matches(outcome)).count() as u32
    };
    [count(|o| o.egress), count(|o| o.dead_letter.is_some())]
}

// @spec NC-GYM-CARD-RULES-LIMIT-002, NC-GYM-CARD-RULES-LIMIT-006, NC-GYM-CARD-RULES-LIMIT-021
#[test]
fn a_stream_without_an_accepted_limit_gives_equal_bytes_at_versions_4_and_5() {
    for seed in 0..6 {
        let records = stream(0x5_1000 + seed, Limits::Malformed);
        let [emitted, dead] = assert_equal_runs((4, &records), (5, &records), false);
        assert!(emitted > 500 && dead > 10, "{emitted}, {dead}");
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-003, NC-GYM-CARD-RULES-LIMIT-019
#[test]
fn limits_that_refuse_nobody_change_only_the_claimed_bytes() {
    for seed in 0..6 {
        let limited = stream(0x5_2000 + seed, Limits::Great);
        let without: Vec<Record> = limited
            .iter()
            .filter(|record| record[20..22] != LIMIT_SET.to_le_bytes())
            .copied()
            .collect();
        assert!(limited.len() > without.len() + 5);
        // An overtaken request is refused whatever the limit, so the streams have none on a limited
        // account: those that hold one are cut before it.
        let cut = first_refusal(&limited);
        let kept = |records: &[Record], limits: usize| records[..cut - limits].to_vec();
        let limits = limited[..cut]
            .iter()
            .filter(|record| record[20..22] == LIMIT_SET.to_le_bytes())
            .count();
        let [emitted, _] =
            assert_equal_runs((5, &kept(&without, limits)), (5, &kept(&limited, 0)), true);
        println!("seed {seed}: {cut} records, {limits} limits, {emitted} emitted");
        assert!(limits > 0 && emitted > 20);
    }
}

/// The place of the first record after which an account has code 5 in its log, or the length.
fn first_refusal(records: &[Record]) -> usize {
    let mut model = model(5);
    let refused = |table: &[u8]| {
        (1..=SPRING.accounts).any(|id| {
            let log = u64_at(&slot(table, id), 16);
            (0..16).any(|j| log >> (4 * j) & 0xF == 5)
        })
    };
    let at = records.iter().position(|record| {
        model.push(record);
        refused(&model.slots())
    });
    at.unwrap_or(records.len())
}

// @spec NC-GYM-CARD-RULES-LIMIT-043, NC-GYM-CARD-RULES-LIMIT-044, NC-GYM-CARD-RULES-LIMIT-045
// @spec NC-GYM-CARD-RULES-LIMIT-046
#[test]
fn the_check_of_the_invariants_names_what_is_wrong_in_a_damaged_table() {
    let mut good = vec![0; 64 * SPRING.slot_count() as usize];
    // Account 0: window 20 to 22, entry 1 refused, limit 3 used up. Account 1 has no limit.
    let auth = AuthSlot {
        status: 1,
        window_base: 20,
        window_next: 23,
        decision_log: 0x151,
        request_limit: 3,
        cycle_requests: 3,
        limit_next: 23,
        ..AuthSlot::default()
    };
    good[64..128].copy_from_slice(&auth.bytes());
    assert_eq!(violations(&good, &good), Vec::<&str>::new());
    let damaged = |at: usize, value: u16| {
        let mut table = good.clone();
        table[at..at + 2].copy_from_slice(&value.to_le_bytes());
        table
    };
    let approval = |a, n| 64 * SPRING.approval(a, n) as usize + 48;
    for (at, value, expected) in [
        (128 + 42, 1, &["VL1", "VL2"][..]),
        (128 + 44, 1, &["VL1", "VL2"]),
        (64 + 42, 4, &["VL2"]),
        (64 + 44, 24, &["VL2"]),
        (64 + 44, 21, &["VL3", "VL4"]),
        (64, 0, &["VL3"]),
        (approval(1, 7), 0x0500, &["VL3"]),
        (approval(0, 23), 0x0500, &["VL3"]),
        (approval(0, 22), 0x0500, &[]),
        (64 + 40, 4, &["VL4"]),
        (64 + 42, 2, &["VL4"]),
    ] {
        assert_eq!(violations(&damaged(at, value), &good), expected, "{at}");
    }
    // The count may fall with a cycle close.
    let mut closed = damaged(64 + 42, 0);
    closed[64 * SPRING.ledger(0) as usize + 24] = 1;
    assert_eq!(violations(&closed, &good), Vec::<&str>::new());
}
