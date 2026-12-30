// lane: v5-oracle
//! Rules version 5 where the public interface does not reach: the limit test and `LIMIT_SET` on
//! hand-built AUTH slots (`mid-year-rule-design.md` §3 to §5), and runs in lives, of which each begins
//! with the table and the epoch that the one before it committed (§9, examples Y2 to Y14).

use super::support;
use super::*;

#[path = "../../tests/limit_cases/mod.rs"]
mod limit_cases;
#[path = "../../tests/limit_vectors/mod.rs"]
mod limit_vectors;

use limit_cases::{example, run, Example, Said, Subject, EXAMPLES, TO_THE_END};
use limit_vectors::vectors;

// ---- the limit test on hand-built slots -----------------------------------------------------------

/// A run at version 5 whose slot 2, AUTH of account 1, holds `bytes` and whose every other byte is
/// 0xA5.
fn limited(world: &World, bytes: [u8; 64]) -> Model {
    let run = Params {
        rules_version: 5,
        ..params(world)
    };
    let mut model = Model::new(&run).expect("accepted parameters");
    model.table.fill(0xA5);
    model.table[128..192].copy_from_slice(&bytes);
    model
}

/// `slot` with every reserved byte of an AUTH slot of version 5 set to 0x6B.
fn with_marks(slot: AuthSlot) -> [u8; 64] {
    let mut bytes = slot.bytes();
    for at in (6..8).chain(32..40).chain(46..64) {
        bytes[at] = 0x6B;
    }
    bytes
}

/// The slot after an `AUTH_DECIDE` and the code it is given, 0 for none: the lines LIMIT-020 to -024
/// and -028 to -037 one after the other, with the lines of AUTH they leave as they are.
fn after_decide(before: AuthSlot, n: u16, amount: u32, routed: bool) -> (AuthSlot, u64) {
    let mut after = before;
    let mut within = true;
    if before.request_limit != 0 {
        within = n >= before.limit_next && before.cycle_requests < before.request_limit;
        if n >= before.limit_next {
            after.limit_next = n + 1;
        }
        if within {
            after.cycle_requests += 1;
        }
    }
    if n < before.window_base {
        return (after, 0);
    }
    let i = n - before.window_base;
    if i < 16 && before.decision_log >> (4 * i) & 0xF != 0 {
        return (after, 0);
    }
    after.window_next = before.window_next.max(n + 1);
    if i >= 16 {
        return (after, 0);
    }
    let left = before.open_to_buy - i64::from(before.holds_window);
    let code = match (routed, before.status, within) {
        (false, ..) => 4,
        (_, 0, _) => 3,
        (.., false) => 5,
        _ if i64::from(amount) > left => 2,
        _ => 1,
    };
    after.decision_log |= code << (4 * i);
    if code == 1 {
        after.holds_window += amount;
    }
    (after, code)
}

// @spec NC-GYM-CARD-RULES-LIMIT-012, NC-GYM-CARD-RULES-LIMIT-014, NC-GYM-CARD-RULES-LIMIT-015
// @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-021, NC-GYM-CARD-RULES-LIMIT-022
// @spec NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024, NC-GYM-CARD-RULES-LIMIT-025
// @spec NC-GYM-CARD-RULES-LIMIT-026, NC-GYM-CARD-RULES-LIMIT-027, NC-GYM-CARD-RULES-LIMIT-028
// @spec NC-GYM-CARD-RULES-LIMIT-029, NC-GYM-CARD-RULES-LIMIT-030, NC-GYM-CARD-RULES-LIMIT-031
// @spec NC-GYM-CARD-RULES-LIMIT-032, NC-GYM-CARD-RULES-LIMIT-033, NC-GYM-CARD-RULES-LIMIT-034
// @spec NC-GYM-CARD-RULES-LIMIT-035, NC-GYM-CARD-RULES-LIMIT-036, NC-GYM-CARD-RULES-LIMIT-037
#[test]
fn a_request_meets_every_case_of_the_limit_test_with_every_case_of_the_decision() {
    // The window begins at 10 and entries 0 and 2 are taken; 40 is the greatest number plus one.
    let base = AuthSlot {
        cycle_day: 9,
        window_base: 10,
        window_next: 13,
        open_to_buy: 50_000,
        decision_log: 0x201,
        credit_limit: 60_000,
        holds_window: 30_000,
        ..AuthSlot::default()
    };
    // `request_limit`, `cycle_requests`, `limit_next`; with a limit the count is at most the limit.
    let claimed = [
        (0, 0, 0),
        (1, 0, 0),
        (1, 1, 1),
        (3, 0, 12),
        (3, 2, 13),
        (3, 3, 13),
        (3, 3, 27),
        (3, 1, 40),
        (256, 255, 11),
        (256, 256, 11),
        (0x0102, 0x0101, 12),
        (65_535, 13, 13),
    ];
    let mut codes = [0; 6];
    for (request_limit, cycle_requests, limit_next) in claimed {
        for n in [0, 9, 10, 11, 12, 13, 25, 26, 27, 39] {
            let mut left_behind = Vec::new();
            for status in [0, 1] {
                for (amount, issuer) in [(1, 2), (20_000, 2), (20_001, 2), (1, 1), (20_001, 3)] {
                    let before = AuthSlot {
                        status,
                        request_limit,
                        cycle_requests,
                        limit_next,
                        ..base
                    };
                    let (after, code) = after_decide(before, n, amount, issuer == 2);
                    let mut model = limited(&SMALL, with_marks(before));
                    let record = leg(&SMALL, DECIDE, 1, n.into(), amount.into());
                    let record = with(&record, 78, &u16::to_le_bytes(issuer));
                    let name = format!("request {n} of {amount}, issuer {issuer}, on {before:?}");
                    let outcome = if code == 1 { EMITTED } else { DROPPED };
                    assert_eq!(model.push(&record), outcome, "{name}");
                    assert_holds(&model, 2, with_marks(after), &name);
                    codes[code as usize] += 1;
                    left_behind.push(slot(&model.table, 2)[40..48].to_vec());
                }
            }
            // The test reads neither the amount, nor the issuer, nor whether the account is open.
            assert!(left_behind.iter().all(|bytes| *bytes == left_behind[0]));
        }
    }
    println!("codes 0 to 5: {codes:?}");
    assert!(codes.iter().all(|&count| count >= 15), "{codes:?}");
}

// @spec NC-GYM-CARD-RULES-LIMIT-025
#[test]
fn the_limit_test_reads_only_the_request_number_and_the_three_claimed_fields() {
    let mix = &mut SplitMix64(25);
    let mut left = [0; 3];
    for _ in 0..300 {
        let n = mix.below(40) as u16;
        let limit = mix.below(4) as u16;
        let before = AuthSlot {
            request_limit: limit,
            cycle_requests: mix.below(u64::from(limit) + 1) as u16,
            limit_next: if limit == 0 { 0 } else { mix.below(40) as u16 },
            ..AuthSlot::default()
        };
        let after = after_decide(before, n, 1, true).0.bytes();
        let wrote = after[40..46] != before.bytes()[40..46];
        // No limit; a limit and nothing written; a limit and something written.
        left[if limit == 0 {
            0
        } else {
            1 + usize::from(wrote)
        }] += 1;
        for _ in 0..10 {
            let mut slot: [u8; 64] = std::array::from_fn(|_| mix.next() as u8);
            slot[40..46].copy_from_slice(&before.bytes()[40..46]);
            let mut model = limited(&SMALL, slot);
            let amount = 1 + mix.below(MAX_AMOUNT as u64) as i64;
            let mut record = leg(&SMALL, DECIDE, 1, n.into(), amount);
            // Merchant, category of the merchant and issuer.
            put(&mut record, 72, &mix.next().to_le_bytes());
            assert_eq!(model.push(&sealed(record)).dead_letter, None);
            let found = super::support::slot(&model.table, 2);
            assert_eq!(found[40..46], after[40..46], "request {n} on {before:?}");
        }
    }
    assert!(left.iter().all(|&count| count >= 40), "{left:?}");
}

// @spec NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024
#[test]
fn the_greatest_request_number_fills_limit_next_without_wrapping() {
    let world = World {
        accounts: 2,
        approvals: 65_535,
        ..SMALL
    };
    for (cycle_requests, code) in [(1, 1), (2, 5)] {
        let before = AuthSlot {
            status: 1,
            window_base: 65_530,
            window_next: 65_530,
            open_to_buy: 100,
            request_limit: 2,
            cycle_requests,
            limit_next: 65_534,
            ..AuthSlot::default()
        };
        let after = AuthSlot {
            window_next: 65_535,
            decision_log: code << 16,
            holds_window: if code == 1 { 7 } else { 0 },
            cycle_requests: 2,
            limit_next: 65_535,
            ..before
        };
        let mut model = limited(&world, before.bytes());
        let record = leg(&world, DECIDE, 1, 65_534, 7);
        assert_eq!(model.push(&record).egress, code == 1);
        assert_eq!(slot(&model.table, 2), after.bytes());
        // Its leg again.
        assert_eq!(model.push(&record), DROPPED);
        assert_eq!(slot(&model.table, 2), after.bytes());
    }
}

/// 32,768 is the first number that is negative in sixteen bits with a sign.
// @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-023
// @spec NC-GYM-CARD-RULES-LIMIT-024
#[test]
fn a_request_and_limit_next_on_different_sides_of_32_768_compare_as_numbers_without_a_sign() {
    let world = World {
        accounts: 2,
        approvals: 65_535,
        ..SMALL
    };
    for (limit_next, n, counted) in [
        (101, 40_000, true),
        (40_001, 100, false),
        (32_767, 32_768, true),
        (32_768, 32_767, false),
        (0, 32_768, true),
        (65_535, 0, false),
    ] {
        let before = AuthSlot {
            status: 1,
            window_base: n,
            window_next: n.max(limit_next),
            open_to_buy: 100,
            request_limit: 9,
            cycle_requests: 3,
            limit_next,
            ..AuthSlot::default()
        };
        let (after, code) = after_decide(before, n, 7, true);
        let fields = if counted { (4, n + 1, 1) } else { (3, limit_next, 5) };
        assert_eq!((after.cycle_requests, after.limit_next, code), fields);
        let mut model = limited(&world, before.bytes());
        let approved = model.push(&leg(&world, DECIDE, 1, n.into(), 7)).egress;
        assert_eq!(approved, counted, "request {n}, limit_next {limit_next}");
        assert_eq!(slot(&model.table, 2), after.bytes(), "request {n}");
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-RULES-LIMIT-014, NC-GYM-CARD-RULES-LIMIT-016
// @spec NC-GYM-CARD-RULES-LIMIT-017, NC-GYM-CARD-RULES-LIMIT-018, NC-GYM-CARD-RULES-LIMIT-019
// @spec NC-GYM-CARD-RULES-LIMIT-037
#[test]
fn a_limit_set_writes_two_bytes_of_an_account_without_a_limit_and_none_of_one_with_it() {
    let mix = &mut SplitMix64(5);
    for round in 0..400 {
        let mut before: [u8; 64] = std::array::from_fn(|_| mix.next() as u8);
        let limit = match round % 4 {
            0 | 1 => 0,
            2 => 1 + mix.below(255) as u16,
            _ => (1 + mix.below(255) as u16) << 8,
        };
        before[40..42].copy_from_slice(&limit.to_le_bytes());
        let value = 1 + mix.below(65_535) as u16;
        let mut after = before;
        if limit == 0 {
            after[40..42].copy_from_slice(&value.to_le_bytes());
        }
        let mut model = limited(&SMALL, before);
        assert_eq!(model.push(&limit_set(&SMALL, 1, value.into())), DROPPED);
        assert_holds(&model, 2, after, &format!("{value} on {before:?}"));
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-037, NC-GYM-CARD-RULES-LIMIT-014
#[test]
fn an_opening_leaves_the_claimed_bytes() {
    let before = AuthSlot {
        window_next: 2,
        decision_log: 0x33,
        request_limit: 0x0301,
        cycle_requests: 0x0201,
        limit_next: 0x0302,
        ..AuthSlot::default()
    };
    let after = AuthSlot {
        status: 1,
        cycle_day: 20,
        open_to_buy: 1_000_000,
        credit_limit: 1_000_000,
        ..before
    };
    let mut model = limited(&SMALL, with_marks(before));
    assert_eq!(model.push(&open(&SMALL, 1, 1_000_000, 20)), DROPPED);
    assert_holds(&model, 2, with_marks(after), "opened after its limit");
}

// @spec NC-GYM-CARD-RULES-WIRE-113, NC-GYM-CARD-RULES-AUTH-048, NC-GYM-CARD-RULES-AUTH-028
#[test]
fn at_version_4_a_request_reads_and_writes_none_of_the_claimed_bytes() {
    // No run of version 4 alone has such a table; the second part of the run N5 does.
    let before = AuthSlot {
        status: 1,
        open_to_buy: 1_000,
        request_limit: 1,
        cycle_requests: 1,
        limit_next: 9,
        ..AuthSlot::default()
    };
    let mut model = limited(&SMALL, with_marks(before));
    model.plan = Plan::derive(&Params {
        rules_version: 4,
        ..params(&SMALL)
    })
    .expect("accepted parameters");
    assert_eq!(model.push(&leg(&SMALL, DECIDE, 1, 3, 1_000)), EMITTED);
    let after = AuthSlot {
        window_next: 4,
        decision_log: 0x1000,
        holds_window: 1_000,
        ..before
    };
    assert_holds(&model, 2, with_marks(after), "a used-up limit");
}

// ---- runs in lives --------------------------------------------------------------------------------

/// What is done to a table before a life begins with it: gets the number of the life, from 0.
type Tamper = fn(usize, &mut [u8]);

/// A run in lives. Each applies one version up to and including the CHECKPOINT of an epoch; the next
/// one knows the run parameters, the table and that epoch, and nothing else.
struct Lives {
    params: Params,
    plan: Vec<(u32, u64)>,
    life: usize,
    model: Model,
    /// The table of the last barrier, as the life that ended there left it.
    committed: Vec<u8>,
    tamper: Tamper,
}

impl Lives {
    fn new(params: Params, plan: &[(u32, u64)], tamper: Tamper) -> Lives {
        let first = Params {
            rules_version: plan[0].0,
            ..params
        };
        Lives {
            params,
            plan: plan.to_vec(),
            life: 0,
            model: Model::new(&first).expect("accepted parameters"),
            committed: Vec::new(),
            tamper,
        }
    }

    fn push(&mut self, record: &Record) -> Outcome {
        let outcome = self.model.push(record);
        let epoch = self.model.last_checkpoint;
        if outcome.checkpoint {
            self.committed = self.model.slots();
        }
        if outcome.checkpoint && self.plan[self.life].1 == epoch {
            self.life += 1;
            let mut table = self.committed.clone();
            (self.tamper)(self.life, &mut table);
            let mut next = Model::new(&Params {
                rules_version: self.plan[self.life].0,
                ..self.params
            })
            .expect("accepted parameters");
            next.table = table;
            next.last_checkpoint = epoch;
            self.model = next;
        }
        outcome
    }
}

impl Subject for Lives {
    fn take(&mut self, record: &Record) -> Said {
        let outcome = self.push(record);
        Said {
            egress: outcome.egress,
            dead_letter: outcome.dead_letter.map(|d| (d.reason, d.op_index)),
            checkpoint: outcome.checkpoint,
        }
    }
    fn table(&self) -> Vec<u8> {
        self.model.slots()
    }
}

fn as_left(_: usize, _: &mut [u8]) {}

fn params_of(example: &Example) -> Params {
    Params {
        rules_version: example.rules_version,
        run_tag: 77,
        hold_days: example.hold_days,
        ..params(&example.world())
    }
}

/// Runs `example` once throughout and once in `plan`: every stated value, every barrier and every
/// outcome have to be the same.
fn assert_lives_change_nothing(example: &'static Example, plan: &[(u32, u64)]) {
    let run_as = |plan: &[(u32, u64)]| {
        let mut lives = Lives::new(params_of(example), plan, as_left);
        let ran = run(example, &mut lives);
        assert_eq!(lives.life + 1, plan.len(), "every life began");
        assert_eq!(ran.faults(), Vec::<String>::new(), "{}", example.name);
        ran
    };
    let name = format!("{} in {plan:?}", example.name);
    let (throughout, changed) = (run_as(&[(5, TO_THE_END)]), run_as(plan));
    assert_eq!(throughout.said, changed.said, "{name}");
    assert_eq!(throughout.barriers.len(), changed.barriers.len());
    for ((epoch, one), (_, other)) in throughout.barriers.iter().zip(&changed.barriers) {
        assert!(one == other, "{name}: epoch {epoch}");
    }
    assert!(throughout.last == changed.last, "{name}: the last table");
}

// @spec NC-GYM-CARD-RULES-SWITCH-001, NC-GYM-CARD-RULES-SWITCH-003, NC-GYM-CARD-RULES-SWITCH-004
// @spec NC-GYM-CARD-RULES-SWITCH-005, NC-GYM-CARD-RULES-SWITCH-006, NC-GYM-CARD-RULES-SWITCH-007
#[test]
fn y2_to_y12_a_year_that_changes_from_version_4_to_5_ends_as_the_throughout_run() {
    let in_lives: Vec<&'static Example> = EXAMPLES
        .iter()
        .filter(|example| !example.lives.is_empty())
        .collect();
    let names: Vec<&str> = in_lives.iter().map(|example| example.name).collect();
    assert_eq!(
        names,
        ["Y2", "Y3", "Y4", "Y5", "Y6", "Y7", "Y8", "Y9", "Y10", "Y11", "Y12"]
    );
    for example in in_lives {
        assert_lives_change_nothing(example, example.lives);
    }
}

// @spec NC-GYM-CARD-RULES-SWITCH-002, NC-GYM-CARD-RULES-SWITCH-003, NC-GYM-CARD-RULES-SWITCH-004
// @spec NC-GYM-CARD-RULES-LIMIT-002
#[test]
fn y3_and_y16_the_change_may_stand_at_every_early_barrier() {
    for (name, last) in [("Y1", 38), ("Y16", 53)] {
        for epoch in 1..=last {
            assert_lives_change_nothing(example(name), &[(4, epoch), (5, TO_THE_END)]);
        }
    }
    // A restart at every barrier after the change.
    for epoch in 39..=61 {
        let plan = [(4, 38), (5, epoch), (5, TO_THE_END)];
        assert_lives_change_nothing(example("Y1"), &plan);
    }
}

/// A run of Y1 that must differ from it: the lives; what is done to the tables; the first epoch that
/// differs; the response to request 5; egress records and dead letters; SHA-256 at epoch 61.
type MustDiffer = (
    &'static str,
    &'static [(u32, u64)],
    Tamper,
    u64,
    u8,
    [usize; 2],
    &'static str,
);

fn no_count(life: usize, table: &mut [u8]) {
    if life == 2 {
        for id in [1, 2] {
            table[64 * id + 42..64 * id + 44].fill(0);
        }
    }
}

fn no_table(_: usize, table: &mut [u8]) {
    table.fill(0);
}

const MUST_DIFFER: [MustDiffer; 5] = [
    (
        "N1",
        &[(4, TO_THE_END)],
        as_left,
        39,
        1,
        [7, 1],
        "5963ecb4b2327fa4b4146dfe0c6e8d610f36f87f47c750f4be70b9aedb76cc0c",
    ),
    (
        "N2",
        &[(4, 38), (5, 40), (5, TO_THE_END)],
        no_count,
        41,
        1,
        [7, 0],
        "c999b418bb2c0f6ad8875c5ae496722a3289fb485a44e60911967b708447bf8b",
    ),
    (
        "N3",
        &[(4, 38), (5, TO_THE_END)],
        no_table,
        39,
        3,
        [3, 0],
        "3ea43dc51aff43d24c47c89a57b0837865e307a7537676044892264482412d92",
    ),
    (
        "N4",
        &[(4, 39), (5, TO_THE_END)],
        as_left,
        39,
        1,
        [7, 1],
        "5963ecb4b2327fa4b4146dfe0c6e8d610f36f87f47c750f4be70b9aedb76cc0c",
    ),
    (
        "N5",
        &[(5, 40), (4, TO_THE_END)],
        as_left,
        41,
        1,
        [7, 0],
        "a197c7bf504b94ad9d5e55cece69cc6ef095d9ee99dba25be6963430690021ff",
    ),
];

/// The tables at the barriers, and how many records were emitted and dead-lettered.
fn barriers_of_y1(plan: &[(u32, u64)], tamper: Tamper) -> (Vec<Vec<u8>>, [usize; 2]) {
    let y1 = example("Y1");
    let mut lives = Lives::new(params_of(y1), plan, tamper);
    let (mut tables, mut counts) = (Vec::new(), [0; 2]);
    for record in y1.stream() {
        let outcome = lives.push(&record);
        counts[0] += usize::from(outcome.egress);
        counts[1] += usize::from(outcome.dead_letter.is_some());
        if outcome.checkpoint {
            tables.push(lives.committed.clone());
        }
    }
    (tables, counts)
}

// @spec NC-GYM-CARD-RULES-SWITCH-030, NC-GYM-CARD-RULES-SWITCH-031, NC-GYM-CARD-RULES-SWITCH-032
// @spec NC-GYM-CARD-RULES-SWITCH-033, NC-GYM-CARD-RULES-SWITCH-034
#[test]
fn y14_the_five_runs_that_must_differ_do_so_where_the_text_says() {
    let (right, _) = barriers_of_y1(&[(5, TO_THE_END)], as_left);
    let first_difference = |tables: &[Vec<u8>]| {
        let at = right
            .iter()
            .zip(tables)
            .position(|(one, other)| one != other);
        at.map(|k| k as u64 + 1)
    };
    let mut last = Vec::new();
    for (name, plan, tamper, epoch, response, counts, digest) in MUST_DIFFER {
        let (tables, found) = barriers_of_y1(plan, tamper);
        assert_eq!(first_difference(&tables), Some(epoch), "{name}");
        assert_eq!(found, counts, "{name}: egress records and dead letters");
        // APPROVAL `9 + n`.
        assert_eq!(slot(&tables[60], 14)[49], response, "{name}: request 5");
        assert_eq!(sha256(&tables[60]), digest, "{name}");
        last.push(tables);
    }
    let auth = |run: usize, epoch: usize| slot(&last[run][epoch - 1], 1);
    assert!(last[0] == last[3], "N1 and N4 are equal");
    let n2 = auth(1, 41);
    assert_eq!((u16_at(&n2, 42), i64_at(&n2, 8)), (1, 347_000));
    assert_eq!(auth(2, 39)[0], 0, "N3 has no open account");
    let n5 = auth(4, 41);
    assert_eq!((u16_at(&n5, 44), u16_at(&n5, 4)), (5, 6));
    // A kill directly after a cycle close, or none after the limit, shows nothing.
    for plan in [[(4, 38), (5, 42)], [(4, 30), (4, 38)]] {
        let plan = [plan[0], plan[1], (5, TO_THE_END)];
        let (tables, _) = barriers_of_y1(&plan, no_count);
        assert_eq!(first_difference(&tables), None, "{plan:?}");
    }
}

// @spec NC-GYM-CARD-RULES-SWITCH-003, NC-GYM-CARD-RULES-SWITCH-004, NC-GYM-CARD-RULES-SWITCH-007
#[test]
fn the_vectors_end_alike_when_their_version_changes_before_the_first_limit() {
    let mut changes = 0;
    for vector in vectors() {
        let Some((epoch, _)) = vector.change else {
            continue;
        };
        let p = vector.params;
        let run = Params {
            accounts: p.accounts,
            start_day: p.start_day,
            days: p.days,
            approvals: p.approvals,
            issuers: p.issuers,
            rules_version: p.rules_version,
            run_tag: p.run_tag,
            late_fee_first: p.late_fee_first,
            late_fee_repeat: p.late_fee_repeat,
            hold_days: p.hold_days,
        };
        let mut lives = Lives::new(run, &[(4, epoch), (5, TO_THE_END)], as_left);
        let mut letters = Vec::new();
        let mut emitted = 0;
        for record in &vector.records {
            let outcome = lives.push(record);
            emitted += usize::from(outcome.egress);
            letters.extend(outcome.dead_letter.map(|d| (d.op_index, d.reason)));
        }
        let name = &vector.name;
        assert_eq!(lives.life, 1, "{name}: the version changed");
        assert_eq!(emitted, vector.egress.len(), "{name}");
        // Among them the CHECKPOINT that repeats the epoch of the change.
        assert_eq!(letters, vector.dead_letters, "{name}");
        assert_eq!(sha256(&lives.model.table), vector.table_sha256, "{name}");
        changes += 1;
    }
    println!("{changes} vectors change their version");
    assert!(changes >= 100);
}
