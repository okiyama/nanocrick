// lane: a6-oracle
//! The invariants V19 to V25 of `rules-design.md` §7, with V2 to V4 that count the money, on the
//! oracle's own tables at every barrier of pseudo-random years at rules versions 2 to 4. Payments come
//! late, twice, never and out of turn, TICKs are missing, and CHECKPOINTs stand anywhere. Each invariant
//! is written from its line and asks the model for nothing but its table.

mod support;

use nc_gym_card_oracle::{Model, Params};
use support::*;

/// January to December 2028; account `a` closes on day `1 + 5a` of the month and has issuer 1.
/// AUTH 1 to 6, LEDGER 7 to 12, STATEMENT 13 to 84.
const YEAR: World = World {
    accounts: 6,
    start_day: 21_184,
    days: 366,
    statements: 12,
    approvals: 30,
    issuers: 1,
};

/// An accepted `PAYMENT` record: number and cents.
type Sent = Vec<Vec<(u16, i64)>>;

/// A table at a barrier and what it takes to judge it.
struct Barrier<'a> {
    rules_version: u32,
    /// `LATE_FEE_FIRST`, `LATE_FEE_REPEAT`.
    fees: [u32; 2],
    table: &'a [u8],
    /// The table of an earlier barrier of the stream.
    earlier: Option<&'a [u8]>,
    /// No accepted data record stands between the barrier and the last effective TICK before it.
    clean: bool,
    /// The accepted payments of each account before the barrier, in stream order.
    sent: &'a Sent,
}

/// §6.5: 0 for no debt, else the least of the balance, the greatest amount, and the greater of 2,500
/// cents and one percent plus the fee.
fn minimum(balance: i64, late_fee: i64) -> i64 {
    if balance <= 0 {
        0
    } else {
        balance
            .min(MAX_AMOUNT)
            .min(i64::max(2_500, balance / 100 + late_fee))
    }
}

impl Barrier<'_> {
    fn statements(&self, a: u32) -> Vec<[u8; 64]> {
        let closed = u32::from(u16_at(&slot(self.table, YEAR.ledger(a)), 24));
        (0..closed.min(YEAR.statements))
            .map(|c| slot(self.table, YEAR.statement(a, c)))
            .collect()
    }

    /// The late fee for missing the minimum of the last of `cut` (V24, V25).
    fn fee(&self, cut: &[[u8; 64]]) -> i64 {
        let Some(missed) = cut.last() else {
            return 0;
        };
        let six_before = &cut[cut.len().saturating_sub(6)..];
        let repeat = six_before.iter().any(|z| u16_at(z, 42) != 0);
        let amount = i64::from(self.fees[usize::from(repeat)]);
        amount.min(i64::from(u32_at(missed, 44)))
    }

    /// The ids of the invariants this table violates, account by account.
    fn violations(&self) -> Vec<&'static str> {
        let mut found = Vec::new();
        let mut hold = |id: &'static str, holds: bool| {
            if !holds {
                found.push(id);
            }
        };
        let three = self.rules_version >= 3;
        let world = slot(self.table, 0);
        let (last_settle_ns, days_closed) = (u64_at(&world, 8), u32_at(&world, 20));
        let today = YEAR.start_day + days_closed;
        for a in 0..YEAR.accounts {
            let ledger = slot(self.table, YEAR.ledger(a));
            let cut = self.statements(a);
            let six = u64_at(&ledger, 32) & 0xFFFF_FFFF_FFFF;
            let (window, owed) = if three {
                (six % (1 << 43), six >> 43)
            } else {
                (six, 0)
            };
            let window = window as i64;
            let cycle_payments = i64_at(&ledger, 48);
            let past_due = ledger[56];
            let on_statement = |z: &[u8; 64]| if three { i64::from(u16_at(z, 42)) } else { 0 };
            let current_fee = if three {
                i64::from(u16_at(&ledger, 58))
            } else {
                0
            };
            let paid: i64 = cut.iter().map(|z| i64_at(z, 48)).sum();
            let charged: i64 = cut.iter().map(on_statement).sum();

            // V2, V3, V4: the money.
            let posted: i64 = (0..YEAR.approvals)
                .map(|n| i64::from(u32_at(&slot(self.table, YEAR.approval(a, n)), 56)))
                .sum();
            let balance = i64_at(&ledger, 0);
            hold(
                "V2",
                balance == posted - cycle_payments + current_fee - paid + charged,
            );
            let mut previous = 0;
            for z in &cut {
                let new_balance = i64_at(z, 16);
                let sum = previous + i64_at(z, 8) - i64_at(z, 48) + on_statement(z);
                hold("V3", i64_at(z, 0) == previous && new_balance == sum);
                previous = new_balance;
            }
            hold(
                "V4",
                balance == previous + i64_at(&ledger, 16) - cycle_payments + current_fee,
            );

            for z in &cut {
                let wanted = minimum(i64_at(z, 16), on_statement(z));
                hold("V19", i64::from(u32_at(z, 44)) == wanted);
            }

            // V20. `mark` and `credits` belong to the statement or the ledger that follows `z`.
            hold("V20", past_due <= 1 && cut.iter().all(|z| z[41] <= 1));
            hold("V20", cut.first().is_none_or(|z| z[41] == 0));
            hold("V20", !cut.is_empty() || past_due == 0);
            for (c, z) in cut.iter().enumerate() {
                let (due_day, minimum_due) = (u32_at(z, 32), i64::from(u32_at(z, 44)));
                let (mark, credits, tested) = match cut.get(c + 1) {
                    Some(next) => (next[41], i64_at(next, 48), due_day < u32_at(next, 24)),
                    None => (past_due, cycle_payments, due_day < today),
                };
                hold("V20", mark == 0 || (tested && minimum_due > 0));
                hold("V20", mark == 1 || !tested || credits >= minimum_due);
                if c + 1 == cut.len() && last_settle_ns == u64::from(due_day + 1) * DAY_NS {
                    hold("V20", (mark == 1) == (credits < minimum_due));
                }
            }

            if self.clean {
                hold("V21", window == 0);
            }

            // V22. A payment is judged by those that stand before it.
            let sent = &self.sent[a as usize];
            let mut taken = 0;
            for (k, &(number, amount)) in sent.iter().enumerate() {
                let before = &sent[..k];
                let above = |&&(other, _): &&(u16, i64)| other >= number;
                let in_turn = before.iter().filter(above).count() == 0;
                let highest = before.iter().map(|&(other, _)| other).max().unwrap_or(0);
                let new = before.iter().all(|&(other, _)| other != number);
                let out_of_turn = three && new && highest.saturating_sub(number) <= 5;
                if in_turn || out_of_turn {
                    taken += amount;
                }
            }
            let next = sent.iter().map(|&(number, _)| i64::from(number) + 1).max();
            let next = next.unwrap_or(0);
            hold("V22", i64::from(u16_at(&ledger, 38)) == next);
            hold("V22", window + cycle_payments + paid == taken);
            for k in (0..5).filter(|_| three) {
                let number = next - 2 - k;
                let came = sent.iter().any(|&(other, _)| i64::from(other) == number);
                hold("V22", (owed >> k & 1 == 1) == (number >= 0 && !came));
            }

            if let Some(earlier) = self.earlier {
                let then = slot(earlier, YEAR.ledger(a));
                let same_cycle = then[24..26] == ledger[24..26];
                hold("V23", !(same_cycle && then[56] == 1 && past_due == 0));
            }

            if three {
                for (c, z) in cut.iter().enumerate() {
                    let wanted = if z[41] & 1 == 1 {
                        self.fee(&cut[..c])
                    } else {
                        0
                    };
                    hold("V24", on_statement(z) == wanted);
                }
                let wanted = if past_due == 1 { self.fee(&cut) } else { 0 };
                hold("V25", current_fee == wanted);
            }
        }
        found.dedup();
        found
    }
}

/// How often the streams reached what the invariants are about.
#[derive(Clone, Copy, Debug, Default)]
struct Reached {
    barriers: u32,
    clean: u32,
    in_turn: u32,
    out_of_turn: u32,
    lost: u32,
    repeated: u32,
    marks: u32,
    fees: u32,
}

/// One pseudo-random year at `rules_version`. Every barrier must hold every invariant. Returns the last
/// one, for a test that damages it.
fn pseudo_random_year(
    seed: u64,
    rules_version: u32,
    fees: [u32; 2],
    reached: &mut Reached,
) -> (Vec<u8>, Sent) {
    let mix = &mut SplitMix64(seed);
    let mut model = Model::new(&Params {
        accounts: YEAR.accounts,
        start_day: YEAR.start_day,
        days: YEAR.days,
        approvals: YEAR.approvals,
        issuers: YEAR.issuers,
        rules_version,
        run_tag: 9,
        late_fee_first: fees[0],
        late_fee_repeat: fees[1],
        hold_days: 7,
    })
    .expect("accepted parameters");
    let accounts = YEAR.accounts as usize;
    let mut sent: Sent = vec![vec![]; accounts];
    let mut requests = vec![0; accounts];
    let mut earlier: Option<Vec<u8>> = None;
    let (mut clean, mut epoch) = (true, 0);
    let mut barrier = |model: &mut Model, clean: bool, sent: &Sent, reached: &mut Reached| {
        epoch += 1;
        assert!(model.push(&control(CHECKPOINT, epoch, 0)).checkpoint);
        let table = model.slots();
        let judged = Barrier {
            rules_version,
            fees,
            table: &table,
            earlier: earlier.as_deref(),
            clean,
            sent,
        };
        let found = judged.violations();
        assert_eq!(
            found,
            Vec::<&str>::new(),
            "seed {seed}, version {rules_version}, epoch {epoch}"
        );
        reached.barriers += 1;
        reached.clean += u32::from(clean);
        earlier = Some(table);
    };
    for a in (0..YEAR.accounts).filter(|a| a % 6 != 5) {
        model.push(&open(&YEAR, a, 3_000_000, 1 + 5 * a as u8));
        clean = false;
    }
    for day in 0..u64::from(YEAR.days) {
        for _ in 0..2 {
            for a in 0..YEAR.accounts {
                let at = YEAR.at(day * 86_400 + mix.below(86_400));
                let k = a as usize;
                if a == 5 && day == 90 {
                    model.push(&open(&YEAR, a, 3_000_000, 26));
                    clean = false;
                }
                if mix.one_in(30) && requests[k] < YEAR.approvals {
                    let amount = 1 + mix.below(400_000) as i64;
                    model.push(&leg_at(&YEAR, CLEARING, a, requests[k], amount, at));
                    requests[k] += 1;
                    clean = false;
                }
                if !mix.one_in(12) {
                    continue;
                }
                let highest = sent[k].iter().map(|&(number, _)| number).max();
                let number = match (highest, mix.below(10)) {
                    (None, _) => mix.below(4) as u16,
                    (Some(highest), 0..=3) => highest + 1,
                    (Some(highest), 4 | 5) => highest + 1 + mix.below(9) as u16,
                    (Some(highest), _) => highest.saturating_sub(mix.below(9) as u16),
                };
                // Often exactly what the last statement asks for, or a cent less.
                let asked = model.last_statement(a).map_or(0, |last| last.minimum_due);
                let amount = match mix.below(4) {
                    0 if asked > 0 => i64::from(asked),
                    1 if asked > 1 => i64::from(asked) - 1,
                    _ => 1 + mix.below(30_000) as i64,
                };
                let outcome = model.push(&payment_at(&YEAR, a, number, amount, at));
                assert_eq!(outcome.dead_letter, None);
                let far = highest.is_some_and(|highest| highest >= number + 6);
                if highest.is_none_or(|highest| number > highest) {
                    reached.in_turn += 1;
                } else if sent[k].iter().any(|&(other, _)| other == number) {
                    reached.repeated += 1;
                } else if far {
                    reached.lost += 1;
                } else {
                    reached.out_of_turn += 1;
                }
                sent[k].push((number, amount));
                clean = false;
                if mix.one_in(8) {
                    barrier(&mut model, clean, &sent, reached);
                }
            }
            let second = if mix.one_in(4) { 43_200 } else { 86_400 };
            if !mix.one_in(12) {
                let table = model.slots();
                // Bytes 16 to 19 of the WORLD slot count the effective TICKs.
                model.push(&control(TICK, 1, YEAR.at(day * 86_400 + second)));
                let now = model.slots();
                // An ignored TICK, the second of one instant, leaves the window open.
                clean |= u32_at(&slot(&now, 0), 16) != u32_at(&slot(&table, 0), 16);
                for a in 0..YEAR.accounts {
                    let [then, now] = [&table, &now].map(|t| slot(t, YEAR.ledger(a)));
                    reached.marks += u32::from(then[56] == 0 && now[56] == 1);
                    reached.fees += u32::from(then[58..60] == [0; 2] && now[58..60] != [0; 2]);
                }
                if !mix.one_in(3) {
                    barrier(&mut model, clean, &sent, reached);
                }
            }
        }
    }
    // Ignored when a TICK of the last day has settled up to the end of the year already.
    let steps = |model: &Model| u32_at(&slot(&model.slots(), 0), 16);
    let before = steps(&model);
    model.push(&control(TICK, 1, YEAR.end_ns()));
    clean |= steps(&model) != before;
    let settled = u64_at(&slot(&model.slots(), 0), 8) == YEAR.end_ns();
    assert!(settled, "the last step");
    barrier(&mut model, clean, &sent, reached);
    (model.slots(), sent)
}

// @spec NC-GYM-CARD-RULES-INV-030, NC-GYM-CARD-RULES-INV-031, NC-GYM-CARD-RULES-INV-032
// @spec NC-GYM-CARD-RULES-INV-033, NC-GYM-CARD-RULES-INV-034, NC-GYM-CARD-RULES-INV-036
// @spec NC-GYM-CARD-RULES-INV-037, NC-GYM-CARD-RULES-INV-002, NC-GYM-CARD-RULES-INV-003
// @spec NC-GYM-CARD-RULES-INV-004
#[test]
fn every_barrier_of_pseudo_random_years_at_version_3_holds_v19_to_v25() {
    let mut reached = Reached::default();
    for (seed, fees) in [
        [3_000, 4_100],
        [4_100, 3_000],
        [0, 4_100],
        [3_000, 0],
        [0, 0],
        [65_535, 1],
    ]
    .into_iter()
    .enumerate()
    {
        for round in 0..6 {
            pseudo_random_year(10 * round + seed as u64, 3, fees, &mut reached);
        }
    }
    println!("version 3: {reached:?}");
    assert!(reached.barriers >= 5_000 && reached.barriers - reached.clean >= 1_000);
    assert!(reached.out_of_turn >= 1_000 && reached.lost >= 300 && reached.repeated >= 300);
    assert!(reached.in_turn >= 1_000 && reached.marks >= 200 && reached.fees >= 100);
}

// @spec NC-GYM-CARD-RULES-INV-030, NC-GYM-CARD-RULES-INV-031, NC-GYM-CARD-RULES-INV-032
// @spec NC-GYM-CARD-RULES-INV-033, NC-GYM-CARD-RULES-INV-034, NC-GYM-CARD-RULES-INV-036
// @spec NC-GYM-CARD-RULES-INV-037
#[test]
fn every_barrier_of_pseudo_random_years_at_versions_4_and_5_holds_v19_to_v25() {
    for rules_version in [4, 5] {
        let mut reached = Reached::default();
        for seed in 0..6 {
            let seed = u64::from(rules_version) * 50 + seed;
            pseudo_random_year(seed, rules_version, [3_000, 4_100], &mut reached);
        }
        println!("version {rules_version}: {reached:?}");
        assert!(reached.barriers >= 750 && reached.marks >= 25 && reached.fees >= 10);
        assert!(reached.out_of_turn >= 150);
    }
}

// @spec NC-GYM-CARD-RULES-INV-030, NC-GYM-CARD-RULES-INV-031, NC-GYM-CARD-RULES-INV-032
// @spec NC-GYM-CARD-RULES-INV-033, NC-GYM-CARD-RULES-INV-034, NC-GYM-CARD-RULES-AUTH-051
#[test]
fn every_barrier_of_pseudo_random_years_at_version_2_holds_v19_to_v23() {
    let mut reached = Reached::default();
    for seed in 0..12 {
        pseudo_random_year(100 + seed, 2, [3_000, 4_100], &mut reached);
    }
    println!("version 2: {reached:?}");
    assert!(reached.barriers >= 1_500 && reached.marks >= 50 && reached.fees == 0);
    assert!(reached.out_of_turn + reached.lost >= 500);
}

#[test]
fn a_damaged_table_violates_the_invariant_that_speaks_of_the_damage() {
    let fees = [3_000, 4_100];
    let (table, sent) = pseudo_random_year(1, 3, fees, &mut Reached::default());
    let judge = |table: &[u8]| {
        Barrier {
            rules_version: 3,
            fees,
            table,
            earlier: None,
            clean: true,
            sent: &sent,
        }
        .violations()
    };
    assert_eq!(judge(&table), Vec::<&str>::new());
    // Ledger 7 is that of account 0; byte 40 of slot 13 on is its first statement.
    let damage = |id: u32, byte: usize, change: fn(u8) -> u8| {
        let mut damaged = table.clone();
        let at = id as usize * 64 + byte;
        damaged[at] = change(damaged[at]);
        judge(&damaged)
    };
    for flip in [|b| b ^ 8, |b| b ^ 16, |b| b ^ 32, |b| b ^ 64, |b| b ^ 128] {
        assert_eq!(damage(7, 37, flip), ["V22"], "an owed number");
    }
    assert_eq!(damage(7, 32, |b| b ^ 1), ["V21", "V22"], "a cent waiting");
    assert_eq!(damage(7, 38, |b| b ^ 1), ["V22"], "the next number");
    assert!(damage(7, 48, |b| b ^ 1).contains(&"V22"), "a cent credited");
    assert!(damage(7, 58, |b| b ^ 1).contains(&"V25"), "a cent of a fee");
    assert!(damage(14, 42, |b| b ^ 1).contains(&"V24"), "on a statement");
    assert!(damage(14, 44, |b| b ^ 1).contains(&"V19"), "a minimum");
    assert!(damage(14, 41, |b| b ^ 2).contains(&"V20"), "a second flag");
    // V23 looks at two tables: the mark of the ledger that was set and is not any more.
    let mut marked = table.clone();
    marked[7 * 64 + 56] = 1;
    let mut clear = table.clone();
    clear[7 * 64 + 56] = 0;
    let found = Barrier {
        rules_version: 3,
        fees,
        table: &clear,
        earlier: Some(&marked),
        clean: true,
        sent: &sent,
    }
    .violations();
    assert!(found.contains(&"V23"), "{found:?}");
}
