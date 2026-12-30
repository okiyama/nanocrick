// lane: v4-oracle
//! Rules version 4 on pseudo-random streams, through the oracle's public interface. Requests lack a leg
//! or get it late, clearings come early, late, twice, too high or never, TICKs are missing or stand at
//! any hour. After every TICK each approval must hold what a second statement of the rules, written
//! here on whole histories instead of steps, says of it, and every barrier must hold the invariants of
//! `approval-life-design.md` §6 with those of `rules-design.md` §7 that speak of approvals. Version 3
//! runs beside version 4 (§1).

mod support;

use nc_gym_card_oracle::{Model, Params};
use support::*;

/// January to June 2028, four accounts: AUTH 1 to 4, LEDGER 5 to 8, STATEMENT 9 to 32, APPROVAL 33 on.
const HALF_YEAR: World = World {
    accounts: 4,
    start_day: 21_184,
    days: 182,
    statements: 6,
    approvals: 60,
    issuers: 1,
};

const PENDING: u8 = 0;
const HELD: u8 = 1;
const CLEARED: u8 = 2;
const DECLINED: u8 = 3;
const EXPIRED: u8 = 4;

const NO_APPROVAL: u8 = 1;
const OVER_CLEARED: u8 = 2;
const AFTER_END: u8 = 4;

fn model(rules_version: u32, hold_days: u32) -> Model {
    Model::new(&Params {
        accounts: HALF_YEAR.accounts,
        start_day: HALF_YEAR.start_day,
        days: HALF_YEAR.days,
        approvals: HALF_YEAR.approvals,
        issuers: HALF_YEAR.issuers,
        rules_version,
        run_tag: 0xFEED_0000_0000_0014,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days,
    })
    .expect("accepted parameters")
}

/// An effective step: its stored second, and whether it closes a day.
#[derive(Clone, Copy)]
struct Step {
    second: i64,
    closes_a_day: bool,
}

/// What the stream has said of one approval. A step is named by its place among the effective ones; a
/// record that stands in the window of step `k` has `k` here.
#[derive(Clone, Copy, Default)]
struct History {
    request_amount: u32,
    clearing_amount: u32,
    decided: Option<usize>,
    approved: bool,
    recorded: Option<usize>,
    cleared: Option<usize>,
}

/// The fields that settlement writes on an approval.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Settled {
    state: u8,
    response: u8,
    flags: u8,
    hold: u32,
    posted: u32,
    settled_s: i64,
}

impl History {
    /// The step that confirms the approval, if no clearing was posted before it.
    fn confirmed(&self) -> Option<usize> {
        let step = self.decided?.max(self.recorded?);
        self.cleared
            .is_none_or(|cleared| cleared >= step)
            .then_some(step)
    }

    /// The first step after the confirming one that closes a day and stands at or after the end of the
    /// term, unless the clearing is posted by then.
    fn expired(&self, steps: &[Step], hold_days: u32) -> Option<usize> {
        let confirmed = self.confirmed().filter(|_| self.approved)?;
        let end = steps.get(confirmed)?.second + i64::from(hold_days) * 86_400;
        let step = (confirmed + 1..steps.len())
            .find(|&k| steps[k].closes_a_day && steps[k].second >= end)?;
        self.cleared.is_none_or(|k| k > step).then_some(step)
    }

    /// The approval after the last of `steps`.
    fn settled(&self, steps: &[Step], hold_days: u32) -> Settled {
        let done = |step: Option<usize>| step.filter(|&k| k < steps.len());
        let code = if self.approved { 1 } else { 2 };
        let response = done(self.decided).map_or(0, |_| code);
        let confirmed = done(self.confirmed());
        let expired = self.expired(steps, hold_days);
        let posted = done(self.cleared);
        let state = match (confirmed, posted) {
            (None, None) => PENDING,
            (None, Some(_)) => CLEARED,
            (Some(_), _) if !self.approved => DECLINED,
            _ if expired.is_some() => EXPIRED,
            (Some(_), Some(_)) => CLEARED,
            (Some(_), None) => HELD,
        };
        let had_a_hold = confirmed.is_some() && self.approved;
        let mut flags = 0;
        if posted.is_some() {
            let above = self.clearing_amount > self.request_amount;
            flags |= if had_a_hold { 0 } else { NO_APPROVAL };
            flags |= if had_a_hold && above { OVER_CLEARED } else { 0 };
            flags |= if expired.is_some() { AFTER_END } else { 0 };
        }
        let last = [confirmed, expired, posted].into_iter().flatten().max();
        Settled {
            state,
            response,
            flags,
            hold: if state == HELD {
                self.request_amount
            } else {
                0
            },
            posted: posted.map_or(0, |_| self.clearing_amount),
            settled_s: last.map_or(0, |k| steps[k].second),
        }
    }
}

fn settled_fields(approval: &[u8; 64]) -> Settled {
    assert_eq!(approval[51], 0, "a reserved byte");
    Settled {
        state: approval[48],
        response: approval[49],
        flags: approval[50],
        hold: u32_at(approval, 52),
        posted: u32_at(approval, 56),
        settled_s: i64::from(u32_at(approval, 60)),
    }
}

fn approvals(table: &[u8]) -> impl Iterator<Item = [u8; 64]> + '_ {
    let first = HALF_YEAR.approval(0, 0);
    (first..HALF_YEAR.slot_count()).map(|id| slot(table, id))
}

/// The ids of the invariants that `table`, at a barrier of a run with `R = 4`, violates. `earlier` is
/// the table of a barrier before it.
fn violations(table: &[u8], earlier: Option<&[u8]>, hold_days: u32) -> Vec<&'static str> {
    let mut found = Vec::new();
    let mut hold = |id: &'static str, holds: bool| {
        if !holds && !found.contains(&id) {
            found.push(id);
        }
    };
    let term = i64::from(hold_days) * 86_400;
    let last_settle_ns = match u64_at(&slot(table, 0), 8) {
        0 => HALF_YEAR.start_ns(),
        ns => ns,
    };
    let last_day_ended =
        ((last_settle_ns / DAY_NS * DAY_NS - HALF_YEAR.open_ns()) / SECOND_NS) as i64;

    for a in 0..HALF_YEAR.accounts {
        let of_account = |byte| {
            (0..HALF_YEAR.approvals)
                .map(|n| i64::from(u32_at(&slot(table, HALF_YEAR.approval(a, n)), byte)))
                .sum::<i64>()
        };
        let ledger = slot(table, HALF_YEAR.ledger(a));
        hold("V1", i64_at(&ledger, 8) == of_account(52));
        // No payment and so, with a late fee, V2 of the base has these two terms.
        let fees: i64 = (0..HALF_YEAR.statements)
            .map(|c| i64::from(u16_at(&slot(table, HALF_YEAR.statement(a, c)), 42)))
            .sum();
        let posted = of_account(56) + fees + i64::from(u16_at(&ledger, 58));
        hold("V2", i64_at(&ledger, 0) == posted);
    }
    for (k, approval) in approvals(table).enumerate() {
        let legs = approval[0];
        let [request_amount, clearing_amount] = [4, 16].map(|byte| u32_at(&approval, byte));
        let now = settled_fields(&approval);
        let Settled {
            state,
            response,
            flags,
            posted,
            ..
        } = now;
        let marked = |flag: u8| flags & flag != 0;
        hold("LIFE-007", state <= EXPIRED);
        hold("LIFE-008", flags < 8);
        hold("V8", (now.hold != 0) == (state == HELD));
        let whole = legs & 1 == 1 && response == 1 && now.hold == request_amount;
        hold("V8", state != HELD || whole);
        hold("V9", posted == 0 || posted == clearing_amount);
        hold("V9", state != CLEARED || posted != 0);
        hold("V9", ![PENDING, HELD].contains(&state) || posted == 0);
        let refused = legs & 1 == 1 && response > 1 && (posted != 0) == marked(NO_APPROVAL);
        hold("V10", state != DECLINED || refused);
        let above = [CLEARED, EXPIRED].contains(&state)
            && response == 1
            && posted > request_amount
            && !marked(NO_APPROVAL);
        hold("V11", !marked(OVER_CLEARED) || above);
        hold(
            "V26",
            state != HELD || last_day_ended - now.settled_s < term,
        );
        hold(
            "V27",
            marked(AFTER_END) == (state == EXPIRED && posted != 0),
        );
        let ended = legs & 1 == 1 && response == 1 && now.hold == 0 && !marked(NO_APPROVAL);
        hold("V28", state != EXPIRED || ended);

        let Some(earlier) = earlier else { continue };
        let id = HALF_YEAR.approval(0, 0) + k as u32;
        let then = settled_fields(&slot(earlier, id));
        let moved = then.state == state
            || then.state == PENDING
            || (then.state == HELD && [CLEARED, EXPIRED].contains(&state));
        hold("V18", moved);
        if then.state == HELD {
            hold(
                "V29",
                state != EXPIRED || now.settled_s - then.settled_s >= term,
            );
            hold("V30", state != HELD || now.settled_s == then.settled_s);
        }
    }
    found
}

/// How often the streams reached what the rules are about.
#[derive(Clone, Copy, Debug, Default)]
struct Reached {
    steps: u32,
    barriers: u32,
    expired: u32,
    /// Accounts of which one step ended more than one hold.
    several: u32,
    /// Holds ended by a step whose midnight lies before the end of their term.
    after_midnight: u32,
    /// Holds that were past their term at a step that closed no day.
    waiting: u32,
    /// Clearings posted in time by a step that would have ended the hold.
    in_time: u32,
    late: u32,
    late_and_above: u32,
    without_a_hold: u32,
}

/// The kinds of stream.
#[derive(Clone, Copy, PartialEq)]
enum Style {
    /// Every irregularity.
    Any,
    /// Each clearing stands after both legs of an approved request, for no more than its amount, and
    /// before any TICK that expires the approval (LIFE-037).
    Orderly,
}

/// One pseudo-random half year. `each` gets every record with the model, which has taken it.
fn half_year(
    seed: u64,
    hold_days: u32,
    style: Style,
    reached: &mut Reached,
    mut each: impl FnMut(&Record, &Model),
) {
    let world = &HALF_YEAR;
    let mix = &mut SplitMix64(seed);
    let mut model = model(4, hold_days);
    let mut push = |model: &mut Model, record: &Record| {
        let outcome = model.push(record);
        assert_eq!(outcome.dead_letter, None);
        each(record, model);
        outcome
    };
    let mut steps: Vec<Step> = Vec::new();
    let mut histories = vec![[History::default(); 60]; 4];
    let mut requests = [0; 4];
    let mut last_ns = world.start_ns();
    let mut earlier: Vec<Vec<u8>> = Vec::new();
    for a in 0..world.accounts {
        // Credit for a few requests or for all of them.
        let limit = if a % 2 == 0 { 300_000 } else { 60_000_000 };
        push(&mut model, &open(world, a, limit, 1 + 9 * a as u8));
    }
    let mut now = world.start_ns();
    while now < world.end_ns() {
        let window = steps.len();
        for a in 0..world.accounts {
            let mine = &mut histories[a as usize];
            let legs = |kind, n: usize, amount: u32| {
                leg_at(world, kind, a, n as u32, i64::from(amount), now)
            };
            // Now and then two requests in one window, whose terms then end together.
            for _ in 0..mix.below(4).saturating_sub(1) {
                let n = requests[a as usize];
                if !mix.one_in(4) || n == mine.len() {
                    continue;
                }
                requests[a as usize] += 1;
                let history = &mut mine[n];
                history.request_amount = 1 + mix.below(90_000) as u32;
                let outcome = push(&mut model, &legs(DECIDE, n, history.request_amount));
                history.decided = Some(window);
                history.approved = outcome.egress;
                if style == Style::Orderly || !mix.one_in(5) {
                    push(&mut model, &legs(RECORD, n, history.request_amount));
                    history.recorded = Some(window);
                }
            }
            for (n, history) in mine.iter_mut().enumerate().take(requests[a as usize]) {
                if history.recorded.is_none() && mix.one_in(12) {
                    push(&mut model, &legs(RECORD, n, history.request_amount));
                    history.recorded = Some(window);
                }
                let may_clear = style == Style::Any
                    || (history.approved && history.expired(&steps, hold_days).is_none());
                if !mix.one_in(14) || !may_clear {
                    continue;
                }
                let amount = match mix.below(3) {
                    0 if style == Style::Any => history.request_amount + 1 + mix.below(500) as u32,
                    1 => 1 + mix.below(history.request_amount.into()) as u32,
                    _ => history.request_amount,
                };
                push(&mut model, &legs(CLEARING, n, amount));
                if history.cleared.is_none() {
                    history.cleared = Some(window);
                    history.clearing_amount = amount;
                }
            }
        }
        // The next TICK: some hours later, at midnight, at midnight and a part of a second, or days
        // later. A step at the second at which a term ends is common, because the hours are full.
        now = match mix.below(8) {
            0..=3 => now + (1 + mix.below(30)) * 3_600 * SECOND_NS,
            4 | 5 => (now / DAY_NS + 1) * DAY_NS,
            6 => (now / DAY_NS + 1) * DAY_NS + mix.below(SECOND_NS),
            _ => now + (1 + mix.below(9 * 24)) * 3_600 * SECOND_NS,
        }
        .min(world.end_ns());
        let before = model.slots();
        push(&mut model, &control(TICK, 1, now));
        steps.push(Step {
            second: ((now - world.open_ns()) / SECOND_NS) as i64,
            closes_a_day: now / DAY_NS > last_ns / DAY_NS,
        });
        last_ns = now;

        let table = model.slots();
        let step = steps[window];
        let term = i64::from(hold_days) * 86_400;
        reached.steps += 1;
        for a in 0..world.accounts {
            let mut ended = 0;
            for (n, history) in histories[a as usize].iter().enumerate() {
                let id = world.approval(a, n as u32);
                let found = settled_fields(&slot(&table, id));
                let wanted = history.settled(&steps, hold_days);
                assert_eq!(found, wanted, "seed {seed}, slot {id}, step {window}");
                let then = settled_fields(&slot(&before, id));
                let over = then.state == HELD && step.second - then.settled_s >= term;
                if then.state == HELD && found.state == EXPIRED {
                    ended += 1;
                    let midnight = step.second / 86_400 * 86_400;
                    reached.after_midnight += u32::from(midnight - then.settled_s < term);
                }
                reached.waiting += u32::from(over && found.state == HELD);
                let in_time = over && step.closes_a_day && found.state == CLEARED;
                reached.in_time += u32::from(in_time);
                if then.posted == 0 && found.posted != 0 {
                    reached.late += u32::from(found.flags & AFTER_END != 0);
                    reached.late_and_above += u32::from(found.flags == 6);
                    reached.without_a_hold += u32::from(found.flags == NO_APPROVAL);
                }
            }
            reached.expired += ended;
            reached.several += u32::from(ended > 1);
            let books = slot(&table, world.ledger(a));
            let gate = slot(&table, world.auth(a));
            let left = i64::from(u32_at(&gate, 24)) - i64_at(&books, 0) - i64_at(&books, 8);
            assert_eq!(i64_at(&gate, 8), left, "V14");
        }
        if !mix.one_in(3) {
            let epoch = earlier.len() as u64 + 1;
            push(&mut model, &control(CHECKPOINT, epoch, now));
            reached.barriers += 1;
            // The barrier before it, and any other one.
            let any = mix.below(epoch) as usize;
            for other in [earlier.last(), earlier.get(any)] {
                let found = violations(&table, other.map(Vec::as_slice), hold_days);
                assert_eq!(found, Vec::<&str>::new(), "seed {seed}, step {window}");
            }
            earlier.push(table);
        }
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-007, NC-GYM-CARD-RULES-LIFE-008, NC-GYM-CARD-RULES-LIFE-009
// @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-013
// @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-016, NC-GYM-CARD-RULES-LIFE-017
// @spec NC-GYM-CARD-RULES-LIFE-018, NC-GYM-CARD-RULES-LIFE-019, NC-GYM-CARD-RULES-LIFE-020
// @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-022, NC-GYM-CARD-RULES-LIFE-023
// @spec NC-GYM-CARD-RULES-LIFE-024, NC-GYM-CARD-RULES-LIFE-027, NC-GYM-CARD-RULES-LIFE-028
// @spec NC-GYM-CARD-RULES-LIFE-029, NC-GYM-CARD-RULES-LIFE-030, NC-GYM-CARD-RULES-LIFE-031
// @spec NC-GYM-CARD-RULES-LIFE-032, NC-GYM-CARD-RULES-LIFE-033
#[test]
fn every_approval_of_pseudo_random_streams_ends_as_its_history_says_and_every_barrier_holds_v26_to_v30(
) {
    let mut reached = Reached::default();
    for seed in 0..80 {
        let hold_days = [1, 2, 3, 7, 7, 7, 10, 30][seed as usize % 8];
        half_year(seed, hold_days, Style::Any, &mut reached, |_, _| {});
    }
    println!("version 4: {reached:?}");
    assert!(reached.steps >= 5_000 && reached.barriers >= 3_000);
    assert!(reached.expired >= 3_000 && reached.several >= 200);
    assert!(reached.after_midnight >= 200 && reached.waiting >= 200 && reached.in_time >= 100);
    assert!(reached.late >= 500 && reached.late_and_above >= 100);
    assert!(reached.without_a_hold >= 100);
}

// @spec NC-GYM-CARD-RULES-LIFE-037
#[test]
fn no_approval_has_a_flag_while_every_clearing_comes_after_both_legs_and_before_the_expiry() {
    let mut reached = Reached::default();
    for seed in 100..120 {
        half_year(seed, 7, Style::Orderly, &mut reached, |record, model| {
            if record[22] == CHECKPOINT {
                let table = model.slots();
                assert!(approvals(&table).all(|approval| approval[50] == 0));
            }
        });
    }
    println!("orderly: {reached:?}");
    assert!(
        reached.expired >= 500 && reached.in_time >= 10,
        "{reached:?}"
    );
    assert_eq!(reached.late, 0);
}

// @spec NC-GYM-CARD-RULES-LIFE-006
#[test]
fn until_the_first_expiry_version_4_gives_the_outcomes_and_the_bytes_of_version_3() {
    let (mut alike, mut apart) = (0, 0);
    for seed in 200..232 {
        // With the longest term nothing expires in half a year.
        let hold_days = if seed % 2 == 0 { 3_660 } else { 7 };
        let mut three = model(3, 7);
        let mut four = model(4, hold_days);
        let mut expired = false;
        half_year(
            seed,
            hold_days,
            Style::Any,
            &mut Reached::default(),
            |record, _| {
                let outcomes = [three.push(record), four.push(record)];
                let tables = [three.slots(), four.slots()];
                expired |= approvals(&tables[1]).any(|approval| approval[48] == EXPIRED);
                if expired {
                    apart += u32::from(tables[0] != tables[1]);
                } else {
                    assert_eq!(outcomes[0], outcomes[1], "seed {seed}");
                    assert!(tables[0] == tables[1], "seed {seed}");
                    alike += 1;
                }
            },
        );
        assert_eq!(expired, hold_days == 7, "seed {seed}");
    }
    println!("LIFE-006: {alike} records alike, {apart} tables apart after an expiry");
    assert!(alike >= 5_000 && apart >= 5_000);
}

/// These streams have no limit, so what the other tests here say of version 4 holds at version 5.
// @spec NC-GYM-CARD-RULES-LIMIT-002
#[test]
fn version_5_gives_the_outcomes_and_the_bytes_of_version_4_through_expiries() {
    let mut reached = Reached::default();
    let mut owed = 0;
    for seed in 300..312 {
        let hold_days = if seed % 2 == 0 { 7 } else { 1 };
        let mut four = model(4, hold_days);
        let mut five = model(5, hold_days);
        half_year(seed, hold_days, Style::Any, &mut reached, |record, _| {
            assert_eq!(four.push(record), five.push(record), "seed {seed}");
            assert!(four.slots() == five.slots(), "seed {seed}");
            for account in 0..=HALF_YEAR.accounts {
                let last = four.last_statement(account);
                assert_eq!(last, five.last_statement(account), "seed {seed}");
                owed += u32::from(last.is_some_and(|last| last.minimum_due > 0));
            }
        });
    }
    println!("versions 4 and 5: {reached:?}");
    assert!(owed >= 1_000, "{owed} minimums owed");
    assert!(reached.expired >= 100 && reached.late >= 20, "{reached:?}");
}

/// The checker has to be able to fail: each kind of damage is seen by the invariant that speaks of it.
#[test]
fn a_damaged_table_violates_the_invariant_that_speaks_of_the_damage() {
    // Slot 33 is the first approval; the step stands at 00:00 of 9 January, second 777,600.
    let table = |state: u8, flags: u8, posted: u32, settled_s: u32| {
        let mut table = vec![0; 64 * HALF_YEAR.slot_count() as usize];
        let at = HALF_YEAR.start_ns() + 8 * DAY_NS;
        table[8..16].copy_from_slice(&at.to_le_bytes());
        let hold = if state == HELD { 500 } else { 0 };
        let approval = ApprovalSlot {
            legs: if posted == 0 { 1 } else { 3 },
            request_amount: 500,
            clearing_amount: posted,
            state,
            response: 1,
            flags,
            hold,
            posted,
            settled_s,
            ..ApprovalSlot::default()
        };
        table[64 * 33..64 * 34].copy_from_slice(&approval.bytes());
        let ledger = LedgerSlot {
            posted_balance: posted.into(),
            confirmed_holds: hold.into(),
            ..LedgerSlot::default()
        };
        table[64 * 5..64 * 6].copy_from_slice(&ledger.bytes());
        table
    };
    let none = Vec::<&str>::new();
    let judge = |now: &[u8], then: Option<&[u8]>| violations(now, then, 7);
    let held = table(HELD, 0, 0, 172_801);
    let ended = table(EXPIRED, 0, 0, 777_600);
    assert_eq!(judge(&held, None), none);
    assert_eq!(judge(&ended, None), none);
    assert_eq!(judge(&table(HELD, 0, 0, 172_800), None), ["V26"]);
    assert_eq!(judge(&table(EXPIRED, 4, 500, 777_600), None), none);
    assert_eq!(judge(&table(EXPIRED, 0, 500, 777_600), None), ["V27"]);
    assert_eq!(judge(&table(EXPIRED, 4, 0, 777_600), None), ["V27"]);
    assert_eq!(judge(&table(CLEARED, 4, 500, 777_600), None), ["V27"]);
    assert_eq!(judge(&table(EXPIRED, 5, 500, 777_600), None), ["V28"]);
    assert_eq!(judge(&table(EXPIRED, 6, 501, 777_600), None), none);
    assert_eq!(judge(&table(EXPIRED, 6, 500, 777_600), None), ["V11"]);
    // Held since second 172,801 at an earlier barrier; ended 604,799 seconds later at this one.
    assert_eq!(judge(&ended, Some(&held)), ["V29"]);
    let before = table(HELD, 0, 0, 172_800);
    assert_eq!(judge(&ended, Some(&before)), none);
    assert_eq!(judge(&held, Some(&before)), ["V30"]);
    assert_eq!(judge(&before, Some(&ended)), ["V26", "V18"]);
    let cleared = table(CLEARED, 0, 500, 700_000);
    assert_eq!(judge(&cleared, Some(&ended)), ["V18"]);
}
