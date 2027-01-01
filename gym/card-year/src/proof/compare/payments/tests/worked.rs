// lane: proof-compare
//! The worked examples of rules version 3 (`rules-design.md` §10.3, §10.4; `proof-design.md` §9.4). The streams are held to
//! a second list of what each example has, the values to the tables of the two texts, read from them here, and both to
//! the raw bytes of a slot at version 3.

use super::super::calendar::{fee_failures, FEES};
use super::super::stated::{self, T8_SAVEPOINT};
use super::super::worked::{fee_cases, line_failures, overtaken_cases, savepoint_failures, total_failures, value_failures, Related, WorkedCase};
use super::*;
use crate::wire::parse_date;
use std::collections::BTreeSet;
use std::sync::OnceLock;

pub(super) const FEE_IDS: [&str; 28] = [
    "F0", "F2", "F3", "F4", "F5", "F6", "F7", "F7-without-payment", "F8", "F9", "F9-at-midnight", "F10-2027", "F10-2028", "F11", "F12", "F13", "F14",
    "F15", "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F22-without-fees", "wide-minimum", "wide-amount",
];
pub(super) const OVERTAKEN_IDS: [&str; 17] = ["T1", "T2", "T3a", "T3b", "T4", "T5", "T6a", "T6b", "T7", "T8", "T9a", "T9b", "T10", "T11", "T12", "T13", "T14"];

fn all() -> Vec<WorkedCase> {
    fee_cases().into_iter().chain(overtaken_cases()).collect()
}

/// The cases, made once: the tests of the tables ask for one of them at every row.
fn made() -> &'static [WorkedCase] {
    static MADE: OnceLock<Vec<WorkedCase>> = OnceLock::new();
    MADE.get_or_init(all)
}

fn worked(id: &str) -> WorkedCase {
    made().iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no case {id}")).clone()
}

/// The CHECKPOINTs in the stream of a worked example.
pub(super) fn savepoints(id: &str) -> Option<usize> {
    let case = made().iter().find(|c| c.id == id)?;
    Some(case.stream.records.iter().filter(|r| r.status_flag == CHECKPOINT).count())
}

fn day(text: &str) -> u64 {
    parse_date(text).unwrap_or_else(|| panic!("{text}")).into()
}

// ---- the module of the stated values names nothing outside itself ----

/// Why a source reaches outside itself: a `use`, `mod` or `extern`, a macro other than `vec!`, or a path that begins with
/// anything but its own type or an integer.
fn reaches_outside(source: &str) -> Vec<String> {
    let mut code = String::new();
    for line in source.lines() {
        // No string of the file holds a quotation mark or two slashes.
        let line = line.split("//").next().unwrap();
        code.extend(line.split('"').step_by(2));
        code.push('\n');
    }
    let mut found = vec![];
    let bytes = code.as_bytes();
    let is_word = |b: u8| b == b'_' || b.is_ascii_alphanumeric();
    let mut at = 0;
    while at < bytes.len() {
        if !is_word(bytes[at]) {
            at += 1;
            continue;
        }
        let end = (at..bytes.len()).find(|&i| !is_word(bytes[i])).unwrap_or(bytes.len());
        let word = &code[at..end];
        let behind = code[end..].trim_start();
        let begins = !code[..at].trim_end().ends_with("::");
        let own = ["Example", "Ticks", "What", "i64", "u32", "u16"].contains(&word);
        if ["use", "mod", "extern", "crate", "super", "nc_gym_card_oracle", "ops", "settle"].contains(&word)
            || behind.starts_with('!') && !behind.starts_with("!=") && word != "vec"
            || behind.starts_with("::") && begins && !own
        {
            found.push(word.to_owned());
        }
        at = end;
    }
    found
}

// @spec NC-GYM-CARD-PROOF-1071, NC-GYM-CARD-PROOF-1209, NC-GYM-CARD-PROOF-1210
#[test]
fn the_module_of_the_stated_values_names_nothing_of_the_oracle_the_operators_or_the_settlement() {
    let source = include_str!("../stated.rs");
    assert!(source.contains("611_200") && source.contains("T8_SAVEPOINT"), "the module that holds the values");
    assert_eq!(reaches_outside(source), Vec::<String>::new());
    let expiries = include_str!("../expiries.rs");
    assert!(expiries.contains("316_310_400") && expiries.contains("820_800"), "the module that holds the values of the expiry cases");
    assert_eq!(reaches_outside(expiries), Vec::<String>::new());
    for named in [
        "use nc_gym_card_oracle::Model;",
        "fn f() { nc_gym_card_oracle::record_crc(&[0; 128]); }",
        "use crate::ops;",
        "fn f() -> u32 { crate::ops::MINIMUM }",
        "use crate::settle::Settlement;",
        "fn f() { settle::late_fee(); }",
        "use super::*;",
        "include!(\"../../../settle/fees.rs\");",
        "const TEXT: &str = include_str!(\"other\");",
        "mod other;",
        "fn f() { ::nanocrick::run(); nanocrick::run(); }",
    ] {
        assert!(!reaches_outside(&format!("{source}\n{named}\n")).is_empty(), "{named}");
    }
}

// ---- the streams ----

/// What the rules say of one stream, entered from the text a second time.
struct Told {
    /// First day, days, cycle day, limit, the two amounts.
    run: (&'static str, u32, u8, i64, [u32; 2]),
    /// Account, request number, day, amount.
    bought: Vec<(u32, u32, &'static str, i64)>,
    /// Account, number, day, seconds, amount.
    paid: Vec<(u32, u16, &'static str, u64, i64)>,
    /// The hours without a TICK: the last with one before them, the first with one after.
    silent: Vec<[(&'static str, u64); 2]>,
}

fn told(id: &str) -> Told {
    let new_year = "2028-01-01";
    let usual = [3_000, 4_100];
    let noon = 43_200;
    let run = |days, fees| (new_year, days, 1, 1_000_000, fees);
    let of = |days, amount, paid: &[(&'static str, u64, i64)]| Told {
        run: run(days, usual),
        bought: vec![(0, 0, new_year, amount)],
        paid: paid.iter().zip(0..).map(|(&(day, second, amount), number)| (0, number, day, second, amount)).collect(),
        silent: vec![],
    };
    let ten = |days: &[&'static str]| days.iter().map(|&d| (d, noon, 10_000)).collect::<Vec<_>>();
    let january = |amount, paid: &[(&'static str, u64, u16, i64)]| Told {
        paid: paid.iter().map(|&(day, second, number, amount)| (0, number, day, second, amount)).collect(),
        ..of(60, amount, &[])
    };
    // 10 January, so many minutes after noon.
    let tenth = |paid: &[(u64, u16, i64)]| {
        let paid: Vec<_> = paid.iter().map(|&(minute, number, amount)| ("2028-01-10", noon + minute * 60, number, amount)).collect();
        january(600_000, &paid)
    };
    let two = |limit, amounts: [i64; 2], fees| Told {
        run: (new_year, 60, 1, limit, fees),
        bought: vec![(0, 0, new_year, amounts[0]), (1, 0, new_year, amounts[1])],
        ..of(60, 0, &[])
    };
    match id {
        "F0" => of(91, 600_000, &[]),
        "F2" => of(274, 600_000, &ten(&["2028-02-20", "2028-03-20", "2028-04-20", "2028-05-20", "2028-06-20"])),
        "F3" => of(274, 600_000, &ten(&["2028-02-20", "2028-03-20", "2028-04-20", "2028-05-20", "2028-06-20", "2028-07-20"])),
        "F4" => of(60, 30_000, &[]),
        "F5" => of(60, 1_500, &[]),
        "F6" => of(60, 30_000, &[("2028-01-20", noon, 2_499)]),
        "F7" => Told { bought: vec![], ..of(60, 0, &[(new_year, 54_900, 10_000)]) },
        "F7-without-payment" => Told { bought: vec![], ..of(60, 0, &[]) },
        "F8" => of(60, 30_000, &[("2028-01-24", 86_399, 30_000)]),
        "F9" => of(60, 30_000, &[("2028-01-25", 1, 30_000)]),
        "F9-at-midnight" => of(60, 30_000, &[("2028-01-25", 0, 30_000)]),
        "F10-2027" => Told { run: ("2027-02-01", 59, 5, 1_000_000, usual), bought: vec![(0, 0, "2027-02-01", 600_000)], ..of(0, 0, &[]) },
        "F10-2028" => Told { run: ("2028-02-01", 60, 5, 1_000_000, usual), bought: vec![(0, 0, "2028-02-01", 600_000)], ..of(0, 0, &[]) },
        "F11" | "F19" | "F21" => {
            let paid = if id == "F21" { ten(&["2028-11-20", "2028-12-20"]) } else { vec![] };
            let cycle_day = if id == "F19" { 28 } else { 1 };
            Told { run: ("2028-10-01", 123, cycle_day, 1_000_000, usual), bought: vec![(0, 0, "2028-10-01", 600_000)], ..of(0, 0, &paid) }
        }
        "F12" => Told { silent: vec![[("2028-01-24", 23), ("2028-02-02", 0)]], ..of(60, 600_000, &[]) },
        "F13" => Told { silent: vec![[("2028-01-24", 23), ("2028-02-02", 0)]], ..of(60, 600_000, &[("2028-01-26", noon, 6_000)]) },
        "F14" => Told { run: run(60, [0, 4_100]), ..of(60, 600_000, &[]) },
        "F15" => Told { bought: vec![(0, 0, new_year, 30_000), (0, 1, "2028-01-03", 600_000)], ..of(60, 0, &[]) },
        "F16" => Told { paid: vec![(1, 0, "2028-01-20", noon, 10_000)], ..two(1_000_000, [600_000, 600_000], usual) },
        "F17" => Told { silent: vec![[("2028-01-24", 23), ("2028-03-02", 0)]], ..of(61, 600_000, &[]) },
        "F18" => Told { silent: vec![[(new_year, 23), ("2028-01-15", 0)], [("2028-01-31", 23), ("2028-02-26", 0)]], ..of(60, 600_000, &[]) },
        "F20" => Told { run: run(274, [3_000, 0]), ..of(274, 600_000, &[]) },
        "F22" => Told { run: run(60, [4_100, 3_000]), ..of(60, 600_000, &[]) },
        "F22-without-fees" => Told { run: run(60, [0, 0]), ..of(60, 600_000, &[]) },
        "wide-minimum" => two(20_000_000, [9_997_000, 6_553_600], usual),
        "wide-amount" => two(20_000_000, [9_997_000, 6_553_600], [65_535, 65_535]),
        "T1" => tenth(&[(10, 1, 1_000), (20, 0, 6_000)]),
        "T2" => tenth(&[(10, 6, 1_000), (20, 5, 2_000), (30, 1, 4_000), (40, 0, 8_000)]),
        "T3a" => tenth(&[(10, 9, 1_000), (20, 15, 2_000), (30, 10, 4_000)]),
        "T3b" => tenth(&[(10, 9, 1_000), (20, 16, 2_000), (30, 10, 4_000)]),
        "T4" => {
            let days = ["2028-01-10", "2028-01-11", "2028-01-12", "2028-01-13", "2028-01-14", "2028-01-15", "2028-01-16"];
            let numbers = [0, 2, 3, 4, 5, 6, 7];
            january(600_000, &days.into_iter().zip(numbers).map(|(day, n)| (day, noon + 600, n, 1_000)).collect::<Vec<_>>())
        }
        "T5" => tenth(&[(10, 0, 1_000), (11, 2, 2_000), (12, 5, 4_000), (13, 1, 8_000), (14, 4, 16_000), (15, 3, 32_000)]),
        "T6a" => january(600_000, &[("2028-01-10", noon + 600, 1, 1_000), ("2028-01-24", 86_399, 0, 6_000)]),
        "T6b" => january(600_000, &[("2028-01-10", noon + 600, 1, 1_000), ("2028-01-25", 1, 0, 6_000)]),
        "T7" => january(600_000, &[("2028-01-10", noon + 600, 1, 1_000), ("2028-01-11", 9 * 3_600 + 600, 0, 6_000)]),
        "T8" => january(600_000, &[("2028-01-11", 0, 1, 1_000), ("2028-01-11", 1_800, 0, 6_000)]),
        "T9a" => tenth(&[(10, 2, 1_000), (20, 0, 2_000), (30, 1, 3_000)]),
        "T9b" => tenth(&[(10, 2, 1_000), (20, 1, 3_000), (30, 0, 2_000)]),
        "T10" => tenth(&[(10, 1, 1_000), (20, 0, 6_000), (30, 0, 6_000), (40, 0, 9_000), (50, 1, 1_000)]),
        "T11" => tenth(&[(10, 65_534, 1_000), (20, 65_533, 2_000), (30, 65_529, 4_000), (40, 65_528, 8_000)]),
        "T12" => {
            let tenth = tenth(&[(10, 5, 2_500), (20, 3, 1_000), (30, 4, 1_000)]);
            Told { bought: vec![(0, 0, new_year, 30_000)], ..tenth }
        }
        "T13" => tenth(&[(10, 9, 1_000), (20, 2, 2_000), (30, 0, 4_000)]),
        "T14" => tenth(&[(10, 3, 1_000), (20, 0, 6_000)]),
        _ => panic!("{id}"),
    }
}

// @spec NC-GYM-CARD-PROOF-1069, NC-GYM-CARD-PROOF-1180
#[test]
fn every_worked_example_is_the_stream_the_rules_describe() {
    assert_eq!(fee_cases().iter().map(|c| c.id).collect::<Vec<_>>(), FEE_IDS);
    assert_eq!(overtaken_cases().iter().map(|c| c.id).collect::<Vec<_>>(), OVERTAKEN_IDS);
    for WorkedCase { id, stream, .. } in all() {
        let Told { run: (first, days, cycle_day, limit, fees), bought, paid, silent } = told(id);
        assert_eq!((stream.accounts, u64::from(stream.start_day), stream.days, stream.approvals, stream.issuers), (2, day(first), days, 4, 4), "{id}");
        assert_eq!((stream.rules_version, stream.late_fees, stream.period_s), (3, fees, 3_600), "{id}");
        assert!(stream.records.iter().all(is_sealed), "{id}");

        let start = day(first) * DAY;
        let hour = |(text, hour): (&str, u64)| day(text) * DAY + hour * HOUR;
        let told_ticks = (0..=u64::from(days) * 24).map(|h| (h + 1, start + h * HOUR));
        let ticks: Vec<(u64, u64)> = told_ticks.filter(|(_, ns)| silent.iter().all(|&[after, before]| *ns <= hour(after) || *ns >= hour(before))).collect();
        let of = |status: u8| stream.records.iter().filter(|r| r.status_flag == status).map(|r| (r.sequence_id, r.timestamp_ns)).collect::<Vec<_>>();
        assert_eq!(of(TICK), ticks, "{id}");
        let midnights: Vec<(u64, u64)> = ticks.iter().filter(|(_, ns)| ns % DAY == 0).map(|(_, ns)| ((ns - start) / DAY + 1, *ns)).collect();
        assert_eq!(of(CHECKPOINT), midnights, "{id}");
        assert_eq!((of(END).len(), stream.records.last().unwrap().status_flag), (1, END), "{id}");

        // Every other record: time, kind, slot, amount, the first bytes of the payload.
        let cycles = stream.constants(1).unwrap().slot_count() as u32 / 2 - 6;
        let opened = 1 + bought.iter().map(|b| b.0).max().unwrap_or(0);
        let mut required: Vec<(u64, u16, u32, i64, Vec<u8>)> = vec![];
        for account in 0..opened {
            required.push((start - HOUR, 1, 1 + account, limit, vec![cycle_day, 0, 0, 0, 0, 0, 0, 0]));
        }
        for (account, request, on, amount) in bought {
            let (requested, cleared) = (day(on) * DAY + 9 * HOUR + HOUR / 2, day(on) * DAY + 15 * HOUR + HOUR / 4);
            let approval = 1 + 4 + 2 * cycles + 4 * account + request;
            let slots = [(1 + account).to_le_bytes(), approval.to_le_bytes()].concat();
            required.extend([(requested, 2, 1 + account, amount, slots.clone()), (requested, 3, approval, amount, slots.clone())]);
            required.push((cleared, 4, approval, amount, slots));
        }
        for (account, number, on, second, amount) in paid {
            let mut payload = (1 + account).to_le_bytes().to_vec();
            payload.extend(number.to_le_bytes());
            payload.extend([0, 0]);
            required.push((day(on) * DAY + second * (HOUR / 3_600), 5, 3 + account, amount, payload));
        }
        let mut found: Vec<_> = stream.records.iter().filter(|r| !is_control(r)).collect();
        for r in found.iter().filter(|r| r.category_code == 2) {
            // Issuer 1 for account 0 and 2 for account 1.
            assert_eq!(number(&r.payload[14..16]), i64::from(r.domain_id), "{id}");
        }
        let mut last = 0;
        assert!(found.iter().all(|r| std::mem::replace(&mut last, r.timestamp_ns) <= r.timestamp_ns), "{id}: in the order of time");
        found.sort_by_key(|r| (r.timestamp_ns, r.category_code, r.domain_id));
        required.sort_by_key(|r| (r.0, r.1, r.2));
        let found: Vec<_> = found.iter().map(|r| (r.timestamp_ns, r.category_code, r.domain_id, r.primary_value, r.payload[..8].to_vec())).collect();
        assert_eq!(found, required, "{id}");

        // A record stands behind every control record of its time or before; only the first payment of T8 stands between
        // the TICK and the CHECKPOINT of its instant.
        for (i, record) in stream.records.iter().enumerate().filter(|(_, r)| !is_control(r)) {
            let next = stream.records[i..].iter().find(|r| is_control(r)).unwrap();
            let before_its_checkpoint = id == "T8" && record.timestamp_ns == day("2028-01-11") * DAY;
            assert_eq!(next.timestamp_ns <= record.timestamp_ns, before_its_checkpoint, "{id}: the record of {}", record.timestamp_ns);
            assert!(!before_its_checkpoint || next.status_flag == CHECKPOINT && stream.records[i - 1].status_flag == TICK);
        }
    }
}

// ---- the values, read from the tables of the texts ----

const RULES: &str = include_str!("../../../../../../../docs/intent/gym/card-year/rules/rules-design.md");
const PROOF: &str = include_str!("../../../../../../../docs/intent/gym/card-year/proof/proof-design.md");

/// The rows of the first table behind a sentence, without the head: the cells as text.
fn table(text: &str, behind: &str) -> Vec<Vec<String>> {
    let (_, rest) = text.split_once(behind).unwrap_or_else(|| panic!("the text has no {behind:?}"));
    let lines = rest.lines().skip_while(|l| !l.starts_with('|')).take_while(|l| l.starts_with('|'));
    lines.skip(2).map(|l| l.trim_matches('|').split('|').map(|cell| cell.trim().to_owned()).collect()).collect()
}

/// The number a cell begins with.
fn cents(cell: &str) -> i64 {
    let digits: String = cell.chars().take_while(|c| !" (".contains(*c)).filter(|c| *c != ',').map(|c| if c == '−' { '-' } else { c }).collect();
    digits.parse().unwrap_or_else(|_| panic!("no number: {cell:?}"))
}

/// The numbers of a cell separated by a comma and a space.
fn several(cell: &str) -> Vec<i64> {
    cell.split(", ").map(cents).collect()
}

/// Asserts that a case holds a value at the barrier of a day, as the only one for its place.
fn assert_stated(case: &WorkedCase, on: u64, slot: u32, field: &str, value: i64) {
    let epoch = on - u64::from(case.stream.start_day) + 1;
    let held: Vec<i64> = case.stated.iter().filter(|s| (s.epoch_id, s.slot, s.field) == (epoch, slot, field)).map(|s| s.value).collect();
    assert!(!held.is_empty() && held.iter().all(|v| *v == value), "{}, epoch {epoch}, slot {slot}, {field}: the text says {value}, the case holds {held:?}", case.id);
}

/// The places whose value the second list has found in the module: example, epoch, slot, field.
#[derive(Default)]
struct Found(BTreeSet<(&'static str, u64, u32, &'static str)>);

impl Found {
    /// Requires the value at the barrier of a day; of a statement at every barrier from its cut on, because no later record
    /// changes one that is cut.
    fn hold(&mut self, case: &WorkedCase, on: u64, slot: u32, field: &'static str, value: i64) {
        let first = u64::from(case.stream.start_day);
        let mut days = vec![on];
        if slot >= 5 {
            // Both accounts of an example with two are cut in the same step, account 1 in the slots behind.
            let of_account_0 = if case.stated.iter().any(|s| (s.slot, s.field) == (slot, "cut_day")) { slot } else { slot - 2 };
            let cut = case.stated.iter().find(|s| (s.slot, s.field) == (of_account_0, "cut_day")).map(|s| s.value as u64);
            let cut = cut.unwrap_or_else(|| panic!("{}, slot {slot}: no cut", case.id));
            assert!(cut <= on, "{}, slot {slot}: not cut on {on}", case.id);
            days = barriers(case).map(|epoch| first + epoch - 1).filter(|day| *day >= cut).collect();
        }
        for day in days {
            assert_stated(case, day, slot, field, value);
            self.0.insert((case.id, day - first + 1, slot, field));
        }
    }
}

/// The epochs of the barriers of a case.
fn barriers(case: &WorkedCase) -> impl Iterator<Item = u64> + '_ {
    case.stream.records.iter().filter(|r| r.status_flag == CHECKPOINT).map(|r| r.sequence_id)
}

/// The last barrier of a case.
fn last_day(case: &WorkedCase) -> u64 {
    u64::from(case.stream.start_day + case.stream.days)
}

/// The day a time of the tables of §10.4 names, `10 Jan 12:10`, and the day of the first barrier behind it.
fn january(time: &str) -> (u64, u64) {
    let (date, clock) = time.split_once(" Jan ").unwrap_or_else(|| panic!("{time}"));
    let on = day("2028-01-01") + date.parse::<u64>().unwrap() - 1;
    (on, if clock == "00:00" { on } else { on + 1 })
}

// @spec NC-GYM-CARD-PROOF-1070
#[test]
fn the_fee_cases_hold_every_value_of_the_table_of_the_ends() {
    the_table_of_the_ends(&mut Found::default());
}

fn the_table_of_the_ends(found: &mut Found) {
    let rows = table(RULES, "**The end of each run.**");
    assert_eq!(rows.len(), 24);
    let mut cases = BTreeSet::new();
    for row in rows {
        let (ids, ledger): (&[&str], u32) = match row[0].as_str() {
            "F0, F1" => (&["F0"], 3),
            "F9" => (&["F9", "F9-at-midnight"], 3),
            "F10, both ranges" => (&["F10-2027", "F10-2028"], 3),
            "F16, account 0" => (&["F16"], 3),
            "F16, account 1" => (&["F16"], 4),
            "F22, both amounts 0" => (&["F22-without-fees"], 3),
            id => (&[FEE_IDS.into_iter().find(|i| *i == id).unwrap_or_else(|| panic!("{id}"))], 3),
        };
        for id in ids {
            let case = worked(id);
            for (field, cell) in ["past_due", "cycle_late_fee", "posted_balance"].into_iter().zip(&row[1..]) {
                found.hold(&case, last_day(&case), ledger, field, cents(cell));
            }
            for field in ["cycle_purchases", "cycle_payments", "payments_window"] {
                found.hold(&case, last_day(&case), ledger, field, 0);
            }
            cases.insert(*id);
        }
    }
    // The variant without a payment has no row, and the wide cases have a table of their own.
    assert_eq!(cases.len(), 28 - 3);
}

// @spec NC-GYM-CARD-PROOF-1070
#[test]
fn the_fee_cases_hold_every_value_of_the_other_tables_of_the_late_fees() {
    the_other_tables_of_the_late_fees(&mut Found::default());
}

fn the_other_tables_of_the_late_fees(found: &mut Found) {
    // The dates of the cases with other days.
    let mut rows = 0;
    for row in table(RULES, "have other days, which the table below gives") {
        let ids: &[&str] = match row[0].as_str() {
            "F10 from 1 February 2027" => &["F10-2027"],
            "F10 from 1 February 2028" => &["F10-2028"],
            "F11, F21" => &["F11", "F21"],
            "F17" => &["F17"],
            "F18" => &["F18"],
            "F19" => &["F19"],
            other => panic!("{other}"),
        };
        for id in ids {
            for (slot, cell) in [(5, &row[1]), (6, &row[2])] {
                for (field, date) in ["closing_day", "cut_day", "due_day"].into_iter().zip(cell.split(" / ")) {
                    found.hold(&worked(id), last_day(&worked(id)), slot, field, cents(date));
                }
            }
        }
        rows += 1;
    }
    assert_eq!(rows, 6);
    // F2, whose S1 to S6 are those of F3, and F21: `payments`, `late_fee`, `new_balance`, `minimum_due`, `flags`.
    let fields = ["payments", "late_fee", "new_balance", "minimum_due", "flags"];
    let of_statement = |cell: &str| 5 + u32::from(cell.as_bytes()[1] - b'0');
    for (behind, ids, count) in [("**F2, repeat fee six cycles later", &["F2", "F3"][..], 7), ("**F21, a repeat fee", &["F21"], 3)] {
        let rows = table(RULES, behind);
        assert_eq!(rows.len(), count);
        for (row, id) in rows.iter().flat_map(|row| ids.iter().map(move |id| (row, *id))) {
            if id == "F3" && row[0].starts_with("S7") {
                continue;
            }
            for (field, cell) in fields.into_iter().zip(&row[1..]) {
                found.hold(&worked(id), last_day(&worked(id)), of_statement(&row[0]), field, cents(cell));
            }
        }
    }
    // The cases of two cycles.
    let rows = table(RULES, "**The cases of two cycles.**");
    assert_eq!(rows.len(), 6);
    for row in rows {
        let id = row[0].trim_start_matches("**").split("**").next().unwrap().to_owned();
        for id in if id == "F9" { vec!["F9", "F9-at-midnight"] } else { vec![id.as_str()] } {
            let case = worked(id);
            let end = last_day(&case);
            for (field, value) in ["new_balance", "minimum_due"].into_iter().zip(several(&row[2])) {
                found.hold(&case, end, 5, field, value);
            }
            for (field, value) in ["past_due", "cycle_late_fee", "posted_balance"].into_iter().zip(several(&row[3])) {
                found.hold(&case, day("2028-01-25"), 3, field, value);
            }
            for (field, value) in fields.into_iter().zip(several(&row[4])) {
                found.hold(&case, end, 6, field, value);
            }
        }
    }
    // F11.
    let rows = table(RULES, "**F11, the end of the year.**");
    assert_eq!(rows.len(), 4);
    let case = worked("F11");
    for (row, tested) in rows.iter().zip([None, Some("2028-10-25"), Some("2028-11-25"), Some("2028-12-25")]) {
        let slot = of_statement(&row[0]);
        for (field, cell) in [("closing_day", &row[1]), ("late_fee", &row[3]), ("new_balance", &row[4]), ("minimum_due", &row[5])] {
            found.hold(&case, last_day(&case), slot, field, cents(cell));
        }
        if let Some(tested) = tested {
            found.hold(&case, day(tested), 3, "cycle_late_fee", cents(&row[3]));
        }
    }
    // The wide cases.
    let rows = table(PROOF, "**`wide-minimum` and `wide-amount`.**");
    assert_eq!(rows.len(), 4);
    for row in rows {
        let (id, account) = row[0].trim_start_matches('`').split_once("`, ").unwrap();
        let (case, account) = (worked(id), account.parse::<u32>().unwrap());
        let ([ledger, s0, s1], end) = ([3 + account, 5 + 2 * account, 6 + 2 * account], last_day(&case));
        found.hold(&case, end, s0, "minimum_due", cents(&row[1]));
        found.hold(&case, day("2028-01-25"), ledger, "cycle_late_fee", cents(&row[2]));
        let s1_values = row[3].split(", ").map(cents).collect::<Vec<_>>();
        found.hold(&case, end, s1, "new_balance", s1_values[0]);
        found.hold(&case, end, s1, "minimum_due", s1_values[1]);
        found.hold(&case, day("2028-02-25"), ledger, "cycle_late_fee", cents(&row[4]));
        found.hold(&case, end, ledger, "posted_balance", cents(&row[5]));
    }
}

// @spec NC-GYM-CARD-PROOF-1181
#[test]
fn the_cases_of_overtaken_payments_hold_every_value_of_their_three_tables() {
    the_three_tables_of_the_overtaken_payments(&mut Found::default());
}

fn the_three_tables_of_the_overtaken_payments(found: &mut Found) {
    // Directly after each payment. A value is in an image when no record before the next barrier changes it:
    // `payments_owed` and `payment_next` of the last payment before a barrier, and `payments_window` where no TICK stands
    // between, which is so in T8 alone.
    let rows = table(RULES, "the numbers whose bits are 1");
    assert_eq!(rows.len(), 56);
    let mut payments = vec![];
    let mut id = String::new();
    for row in &rows {
        if !row[0].is_empty() {
            id.clone_from(&row[0]);
        }
        payments.push((id.clone(), row.clone()));
    }
    for (i, (id, row)) in payments.iter().enumerate() {
        let (case, (on, mut barrier)) = (worked(id), january(&row[1]));
        let payment = told(id).paid[payments[..i].iter().filter(|p| p.0 == *id).count()];
        let clock = row[1].split_once(" Jan ").unwrap().1.split(':').map(|n| n.parse::<u64>().unwrap());
        let second = clock.zip([3_600, 60, 1]).map(|(n, unit)| n * unit).sum::<u64>();
        let (number, amount) = (cents(&row[2]) as u16, cents(&row[3]));
        assert_eq!((day(payment.2), payment.3, payment.1, payment.4), (on, second, number, amount), "{id}: the payment itself");
        if id == "T8" && row[1].ends_with(" 00:00") {
            found.hold(&case, barrier, 3, "payments_window", cents(&row[5]));
        } else if second < 86_400 {
            barrier = on + 1;
        }
        let next = payments.get(i + 1).filter(|(other, _)| other == id).map(|(_, row)| january(&row[1]).0);
        if id == "T8" || next.is_none_or(|next| next >= barrier) {
            found.hold(&case, barrier, 3, "payments_owed", cents(&row[6]));
            found.hold(&case, barrier, 3, "payment_next", cents(&row[7]));
        }
    }
    let rows = table(RULES, "LEDGER slot 3 after the TICKs that credit these payments");
    assert_eq!(rows.len(), 21);
    for row in rows {
        let case = worked(&row[0]);
        let barrier = january(&row[1]).1;
        for (field, cell) in ["cycle_payments", "posted_balance", "payments_owed", "past_due", "cycle_late_fee"].into_iter().zip(&row[2..]) {
            found.hold(&case, barrier, 3, field, cents(cell));
        }
        found.hold(&case, barrier, 3, "payments_window", 0);
    }
    let rows = table(RULES, "S1 as it is cut on 2 February, and LEDGER slot 3");
    assert_eq!(rows.iter().map(|row| row[0].as_str()).collect::<Vec<_>>(), OVERTAKEN_IDS);
    for row in rows {
        let case = worked(&row[0]);
        for (field, cell) in ["payments", "late_fee", "new_balance", "minimum_due", "flags"].into_iter().zip(&row[1..]) {
            found.hold(&case, day("2028-02-02"), 6, field, cents(cell));
        }
        for (field, cell) in ["payments_owed", "payment_next", "past_due", "cycle_late_fee", "posted_balance"].into_iter().zip(&row[6..]) {
            found.hold(&case, last_day(&case), 3, field, cents(cell));
        }
        for field in ["payments_window", "cycle_payments"] {
            found.hold(&case, last_day(&case), 3, field, 0);
        }
    }
}

/// Values that §10.3 states in its sentences and in the tables of F0 and F1, entered a second time: the day of the
/// barrier, the slot, the field, the value.
// @spec NC-GYM-CARD-PROOF-1070
#[test]
fn the_fee_cases_hold_the_values_of_the_sentences() {
    the_sentences(&mut Found::default());
}

fn the_sentences(found: &mut Found) {
    let list: &[(&str, &[(&str, u32, &str, i64)])] = &[
        ("F0", &[
            ("2028-01-02", 5, "new_balance", 600_000),
            ("2028-01-02", 5, "minimum_due", 6_000),
            ("2028-01-02", 5, "late_fee", 0),
            ("2028-01-02", 5, "flags", 0),
            ("2028-01-02", 5, "due_day", 21_207),
            ("2028-01-02", 5, "purchase_count", 1),
            ("2028-01-25", 3, "past_due", 1),
            ("2028-01-25", 3, "cycle_late_fee", 3_000),
            ("2028-01-25", 3, "posted_balance", 603_000),
            ("2028-01-25", 3, "cycle_purchases", 0),
            ("2028-01-25", 1, "open_to_buy", 397_000),
            ("2028-02-02", 6, "previous_balance", 600_000),
            ("2028-02-02", 6, "purchases", 0),
            ("2028-02-02", 6, "purchase_count", 0),
            ("2028-02-02", 6, "payments", 0),
            ("2028-02-02", 6, "late_fee", 3_000),
            ("2028-02-02", 6, "new_balance", 603_000),
            ("2028-02-02", 6, "minimum_due", 9_030),
            ("2028-02-02", 6, "closing_day", 21_215),
            ("2028-02-02", 6, "due_day", 21_238),
            ("2028-02-02", 6, "flags", 1),
            ("2028-02-02", 3, "past_due", 0),
            ("2028-02-02", 3, "cycle_late_fee", 0),
            ("2028-02-25", 3, "past_due", 1),
            ("2028-02-25", 3, "cycle_late_fee", 4_100),
            ("2028-02-25", 3, "posted_balance", 607_100),
            ("2028-03-02", 7, "previous_balance", 603_000),
            ("2028-03-02", 7, "purchases", 0),
            ("2028-03-02", 7, "payments", 0),
            ("2028-03-02", 7, "late_fee", 4_100),
            ("2028-03-02", 7, "new_balance", 607_100),
            ("2028-03-02", 7, "minimum_due", 10_171),
            ("2028-03-02", 7, "closing_day", 21_244),
            ("2028-03-02", 7, "due_day", 21_267),
            ("2028-03-02", 7, "flags", 1),
            ("2028-03-25", 3, "cycle_late_fee", 4_100),
            ("2028-03-25", 3, "posted_balance", 611_200),
        ]),
        // "The fee for S0 is that of F0", in F3 as in F2.
        ("F2", &[
            ("2028-01-25", 3, "past_due", 1),
            ("2028-01-25", 3, "cycle_late_fee", 3_000),
            ("2028-01-25", 3, "posted_balance", 603_000),
            ("2028-07-25", 3, "cycle_late_fee", 4_100),
            ("2028-08-25", 3, "past_due", 1),
            ("2028-09-02", 13, "late_fee", 4_100),
            ("2028-09-02", 13, "new_balance", 561_200),
            ("2028-09-02", 13, "minimum_due", 9_712),
            ("2028-09-02", 13, "flags", 1),
        ]),
        ("F3", &[
            ("2028-01-25", 3, "past_due", 1),
            ("2028-01-25", 3, "cycle_late_fee", 3_000),
            ("2028-01-25", 3, "posted_balance", 603_000),
            ("2028-08-02", 12, "payments", 10_000),
            ("2028-08-02", 12, "late_fee", 0),
            ("2028-08-02", 12, "new_balance", 543_000),
            ("2028-08-02", 12, "minimum_due", 5_430),
            ("2028-08-02", 12, "flags", 0),
            ("2028-08-25", 3, "cycle_late_fee", 3_000),
            ("2028-09-02", 13, "late_fee", 3_000),
            ("2028-09-02", 13, "new_balance", 546_000),
            ("2028-09-02", 13, "minimum_due", 8_460),
            ("2028-09-02", 13, "flags", 1),
        ]),
        ("F4", &[("2028-02-25", 3, "past_due", 1), ("2028-02-25", 3, "cycle_late_fee", 2_825), ("2028-02-25", 3, "posted_balance", 35_325)]),
        ("F5", &[("2028-02-25", 3, "past_due", 1), ("2028-02-25", 3, "cycle_late_fee", 2_500), ("2028-02-25", 3, "posted_balance", 5_500)]),
        ("F7", &[("2028-01-02", 5, "payments", 10_000), ("2028-01-02", 5, "purchases", 0), ("2028-01-02", 5, "purchase_count", 0)]),
        ("F7-without-payment", &[
            ("2028-01-02", 5, "new_balance", 0),
            ("2028-01-02", 5, "minimum_due", 0),
            ("2028-02-02", 6, "new_balance", 0),
            ("2028-02-02", 6, "minimum_due", 0),
            ("2028-01-25", 3, "cycle_late_fee", 0),
            ("2028-02-02", 6, "late_fee", 0),
            // "0 in every case" at the end.
            ("2028-03-01", 3, "cycle_purchases", 0),
            ("2028-03-01", 3, "cycle_payments", 0),
            ("2028-03-01", 3, "payments_window", 0),
        ]),
        ("F9", &[("2028-01-26", 3, "past_due", 1), ("2028-01-26", 3, "cycle_late_fee", 2_500), ("2028-01-26", 3, "posted_balance", 2_500)]),
        ("F9-at-midnight", &[("2028-01-26", 3, "past_due", 1), ("2028-01-26", 3, "cycle_late_fee", 2_500), ("2028-01-26", 3, "posted_balance", 2_500)]),
        ("F10-2027", &[
            ("2027-02-06", 5, "new_balance", 600_000),
            ("2027-02-06", 5, "minimum_due", 6_000),
            ("2027-03-01", 3, "cycle_late_fee", 3_000),
            ("2027-03-06", 6, "late_fee", 3_000),
            ("2027-03-06", 6, "new_balance", 603_000),
            ("2027-03-06", 6, "minimum_due", 9_030),
            ("2027-03-06", 6, "flags", 1),
        ]),
        ("F10-2028", &[
            ("2028-02-06", 5, "new_balance", 600_000),
            ("2028-02-06", 5, "minimum_due", 6_000),
            ("2028-02-29", 3, "cycle_late_fee", 3_000),
            ("2028-03-06", 6, "late_fee", 3_000),
            ("2028-03-06", 6, "new_balance", 603_000),
            ("2028-03-06", 6, "minimum_due", 9_030),
            ("2028-03-06", 6, "flags", 1),
        ]),
        ("F11", &[("2029-01-25", 3, "cycle_late_fee", 4_100)]),
        // S1 "with the same bytes as in F0".
        ("F12", &[
            ("2028-02-02", 6, "previous_balance", 600_000),
            ("2028-02-02", 6, "payments", 0),
            ("2028-02-02", 6, "late_fee", 3_000),
            ("2028-02-02", 6, "new_balance", 603_000),
            ("2028-02-02", 6, "minimum_due", 9_030),
            ("2028-02-02", 6, "flags", 1),
            ("2028-02-02", 6, "cut_day", 21_216),
            ("2028-02-02", 3, "past_due", 0),
            ("2028-02-02", 3, "cycle_late_fee", 0),
            ("2028-02-02", 3, "posted_balance", 603_000),
        ]),
        ("F13", &[
            ("2028-02-02", 6, "payments", 6_000),
            ("2028-02-02", 6, "late_fee", 0),
            ("2028-02-02", 6, "new_balance", 594_000),
            ("2028-02-02", 6, "minimum_due", 5_940),
            ("2028-02-02", 6, "flags", 0),
        ]),
        ("F14", &[
            ("2028-01-25", 3, "past_due", 1),
            ("2028-01-25", 3, "cycle_late_fee", 0),
            ("2028-02-02", 6, "flags", 1),
            ("2028-02-02", 6, "late_fee", 0),
            ("2028-02-02", 6, "new_balance", 600_000),
            ("2028-02-02", 6, "minimum_due", 6_000),
            ("2028-02-25", 3, "past_due", 1),
            ("2028-02-25", 3, "cycle_late_fee", 0),
            ("2028-02-25", 3, "posted_balance", 600_000),
        ]),
        ("F15", &[
            ("2028-01-25", 3, "cycle_late_fee", 2_500),
            ("2028-02-02", 6, "purchases", 600_000),
            ("2028-02-02", 6, "purchase_count", 1),
            ("2028-02-02", 6, "late_fee", 2_500),
            ("2028-02-02", 6, "new_balance", 632_500),
            ("2028-02-02", 6, "minimum_due", 8_825),
            ("2028-02-25", 3, "cycle_late_fee", 4_100),
            ("2028-02-25", 3, "posted_balance", 636_600),
        ]),
        ("F16", &[
            ("2028-01-25", 3, "cycle_late_fee", 3_000),
            ("2028-02-25", 3, "cycle_late_fee", 4_100),
            ("2028-01-25", 4, "cycle_late_fee", 0),
            ("2028-02-02", 8, "payments", 10_000),
            ("2028-02-02", 8, "late_fee", 0),
            ("2028-02-02", 8, "new_balance", 590_000),
            ("2028-02-02", 8, "minimum_due", 5_900),
            ("2028-02-25", 4, "cycle_late_fee", 3_000),
            ("2028-02-25", 4, "posted_balance", 593_000),
        ]),
        ("F17", &[
            ("2028-03-02", 6, "late_fee", 3_000),
            ("2028-03-02", 6, "new_balance", 603_000),
            ("2028-03-02", 6, "minimum_due", 9_030),
            ("2028-03-02", 6, "flags", 1),
            ("2028-03-02", 7, "late_fee", 0),
            ("2028-03-02", 7, "new_balance", 603_000),
            ("2028-03-02", 7, "minimum_due", 6_030),
            ("2028-03-02", 7, "flags", 0),
            ("2028-03-02", 7, "closing_day", 21_244),
            ("2028-03-02", 7, "cut_day", 21_245),
            ("2028-03-02", 7, "due_day", 21_267),
        ]),
        ("F18", &[
            ("2028-01-15", 5, "cut_day", 21_198),
            ("2028-01-15", 5, "due_day", 21_238),
            ("2028-02-26", 6, "cut_day", 21_240),
            ("2028-02-26", 6, "due_day", 21_267),
            ("2028-02-26", 6, "late_fee", 0),
            ("2028-02-26", 6, "flags", 0),
            ("2028-02-26", 3, "past_due", 0),
            ("2028-02-26", 3, "cycle_late_fee", 0),
            ("2028-02-26", 3, "posted_balance", 600_000),
        ]),
        ("F19", &[
            ("2028-10-29", 5, "closing_day", 21_485),
            ("2028-11-29", 6, "closing_day", 21_516),
            ("2028-12-29", 7, "closing_day", 21_546),
            ("2029-01-29", 8, "closing_day", 21_577),
            ("2028-10-29", 5, "late_fee", 0),
            ("2028-11-29", 6, "late_fee", 3_000),
            ("2028-12-29", 7, "late_fee", 4_100),
            ("2029-01-29", 8, "late_fee", 4_100),
            ("2028-12-29", 7, "due_day", 21_572),
        ]),
        ("F20", &[
            ("2028-02-02", 6, "late_fee", 3_000),
            ("2028-02-02", 6, "new_balance", 603_000),
            ("2028-08-25", 3, "cycle_late_fee", 3_000),
            ("2028-09-02", 13, "late_fee", 3_000),
            ("2028-09-02", 13, "new_balance", 606_000),
            ("2028-09-02", 13, "minimum_due", 9_060),
            ("2028-09-02", 13, "flags", 1),
        ]),
        ("F21", &[("2029-01-02", 8, "due_day", 21_573), ("2029-01-25", 3, "cycle_late_fee", 4_100), ("2029-01-25", 3, "posted_balance", 587_100)]),
        // Of both statements also what their lines give.
        ("F22", &[
            ("2028-01-02", 5, "new_balance", 600_000),
            ("2028-01-02", 5, "minimum_due", 6_000),
            ("2028-02-02", 6, "previous_balance", 600_000),
            ("2028-02-02", 6, "payments", 0),
            ("2028-01-25", 3, "cycle_late_fee", 4_100),
            ("2028-02-02", 6, "late_fee", 4_100),
            ("2028-02-02", 6, "new_balance", 604_100),
            ("2028-02-02", 6, "minimum_due", 10_141),
            ("2028-02-02", 6, "flags", 1),
            ("2028-02-25", 3, "cycle_late_fee", 3_000),
            ("2028-02-25", 3, "posted_balance", 607_100),
        ]),
        ("F22-without-fees", &[
            ("2028-01-02", 5, "new_balance", 600_000),
            ("2028-01-02", 5, "minimum_due", 6_000),
            ("2028-02-02", 6, "previous_balance", 600_000),
            ("2028-02-02", 6, "payments", 0),
            ("2028-02-25", 3, "cycle_late_fee", 0),
            ("2028-01-25", 3, "cycle_late_fee", 0),
            ("2028-02-02", 6, "late_fee", 0),
            ("2028-02-02", 6, "new_balance", 600_000),
            ("2028-02-02", 6, "minimum_due", 6_000),
            ("2028-02-02", 6, "flags", 1),
        ]),
        ("T1", &[("2028-01-02", 5, "minimum_due", 6_000), ("2028-01-02", 5, "due_day", 21_207), ("2028-02-02", 6, "cut_day", 21_216)]),
        ("T12", &[("2028-01-02", 5, "minimum_due", 2_500), ("2028-01-02", 5, "purchases", 30_000)]),
    ];
    for (id, values) in list {
        let case = worked(id);
        for &(on, slot, field, value) in *values {
            found.hold(&case, day(on), slot, field, value);
        }
    }
    // F20: "Every due test fails", and what S2 to S7 have.
    let f20 = worked("F20");
    for month in 1..=9 {
        found.hold(&f20, day(&format!("2028-{month:02}-25")), 3, "past_due", 1);
    }
    for (month, slot) in (3..=8).zip(7..) {
        for (field, value) in [("late_fee", 0), ("new_balance", 603_000), ("minimum_due", 6_030), ("flags", 1)] {
            found.hold(&f20, day(&format!("2028-{month:02}-02")), slot, field, value);
        }
    }
    // "S0 is cut on 2 January with `minimum_due` 6,000 (2,500 in T12)."
    for id in OVERTAKEN_IDS {
        found.hold(&worked(id), day("2028-01-02"), 5, "minimum_due", if id == "T12" { 2_500 } else { 6_000 });
    }
    // T4: seven steps, of which "each credits 1,000", with `payments_window` 0 after each.
    for steps in 1..=7 {
        let barrier = day("2028-01-10") + steps;
        for (field, value) in [("cycle_payments", 1_000 * steps as i64), ("posted_balance", 600_000 - 1_000 * steps as i64), ("payments_window", 0)] {
            found.hold(&worked("T4"), barrier, 3, field, value);
        }
    }
}

// The general sentences at the head of §10.3, which hold for §10.4 and the wide cases too.
// @spec NC-GYM-CARD-PROOF-1070, NC-GYM-CARD-PROOF-1181
#[test]
fn every_worked_case_holds_the_general_sentences_at_every_barrier() {
    the_general_sentences(&mut Found::default());
}

fn the_general_sentences(found: &mut Found) {
    for case in made() {
        let id = case.id;
        let Told { run: (first, days, cycle_day, limit, _), bought, .. } = told(id);
        let (year, month) = (first[..4].parse::<u32>().unwrap(), first[5..7].parse::<u32>().unwrap());
        // The day with this number in the month so many after the first.
        let in_month = |months: u32, number: u32| {
            let months = month - 1 + months;
            day(&format!("{}-{:02}-{number:02}", year + months / 12, months % 12 + 1))
        };
        let end = day(first) + u64::from(days);
        let closings: Vec<u64> = (0..).map(|c| in_month(c, cycle_day.into())).take_while(|closing| *closing < end).collect();
        for ((slot, c), closing) in (5..).zip(0..).zip(closings.iter().copied()) {
            // F17 and F18 cut S0 and S1 in steps that come late. Their days stand in a table.
            let tabled = matches!(id, "F17" | "F18") && c < 2;
            let cut = if tabled { case.stated.iter().find(|s| (s.slot, s.field) == (slot, "cut_day")).unwrap().value as u64 } else { closing + 1 };
            found.hold(case, cut, slot, "closing_day", closing as i64);
            if !tabled {
                let due = if cycle_day <= 5 { in_month(c, u32::from(cycle_day) + 23) } else { in_month(c + 1, u32::from(cycle_day) - 5) };
                found.hold(case, cut, slot, "cut_day", cut as i64);
                found.hold(case, cut, slot, "due_day", due as i64);
            }
            // The purchases of account 0 up to this close, behind the one before.
            let after = if c == 0 { 0 } else { closings[c as usize - 1] + 1 };
            let amounts: Vec<i64> = bought.iter().filter(|b| b.0 == 0 && (after..=closing).contains(&day(b.2))).map(|b| b.3).collect();
            found.hold(case, cut, slot, "purchases", amounts.iter().sum());
            found.hold(case, cut, slot, "purchase_count", amounts.len() as i64);
            if c == 0 {
                for (field, value) in [("previous_balance", 0), ("late_fee", 0), ("flags", 0), ("payments", if id == "F7" { 10_000 } else { 0 })] {
                    found.hold(case, cut, slot, field, value);
                }
            }
        }
        // By way of another field: `previous_balance` of every later statement, and `open_to_buy` of every account opened
        // from the TICK at 16:00 on the first day on.
        let first = day(first);
        let mut related = BTreeSet::new();
        for epoch in barriers(case) {
            let today = first + epoch - 1;
            for slot in 6..5 + closings.len() as u32 {
                if case.stated.iter().any(|s| (s.epoch_id, s.slot, s.field) == (epoch, slot, "cut_day")) {
                    related.insert(Related { epoch_id: epoch, of: (slot, "previous_balance"), base: 0, sign: 1, other: (slot - 1, "new_balance") });
                }
            }
            let accounts = bought.iter().map(|b| b.0).max().unwrap_or(0) + 1;
            for account in (0..accounts).filter(|_| today > first) {
                related.insert(Related { epoch_id: epoch, of: (1 + account, "open_to_buy"), base: limit, sign: -1, other: (3 + account, "posted_balance") });
            }
        }
        assert_eq!(case.related.iter().copied().collect::<BTreeSet<_>>(), related, "{id}");
    }
}

// What the module holds and the second list has not, could go from the module without a failure of the tests above. So the
// two are the same, value by value; the relations are compared as sets above.
// @spec NC-GYM-CARD-PROOF-1070, NC-GYM-CARD-PROOF-1181
#[test]
fn the_module_holds_the_values_of_the_second_list_and_no_other() {
    let mut found = Found::default();
    the_table_of_the_ends(&mut found);
    the_other_tables_of_the_late_fees(&mut found);
    the_three_tables_of_the_overtaken_payments(&mut found);
    the_sentences(&mut found);
    the_general_sentences(&mut found);
    let held: BTreeSet<_> = made().iter().flat_map(|case| case.stated.iter().map(|s| (case.id, s.epoch_id, s.slot, s.field))).collect();
    // Shortened to the first barrier of each.
    let mut unlisted: BTreeMap<(&str, u32, &str), u64> = BTreeMap::new();
    for &(id, epoch, slot, field) in held.difference(&found.0) {
        unlisted.entry((id, slot, field)).or_insert(epoch);
    }
    assert_eq!(unlisted, BTreeMap::new(), "example, slot, field and first epoch of the values that no row and no sentence of the second list has");
    assert_eq!(held, found.0);
    println!("{} values at their barriers", held.len());
}

// ---- the check ----

/// Offset, width, first bit and bits of a field of a slot of the worked examples at rules version 3.
fn bits(case: &WorkedCase, slot: u32, field: &str) -> (usize, usize, u32, u32) {
    let whole = |offset, width: usize| (offset, width, 0, 8 * width as u32);
    let first_approval = 5 + 2 * (case.stream.constants(1).unwrap().slot_count() as u32 / 2 - 6);
    match (slot, field) {
        (1..=2, "open_to_buy") => whole(8, 8),
        (3..=4, "posted_balance") => whole(0, 8),
        (3..=4, "cycle_purchases") => whole(16, 8),
        (3..=4, "payments_window") => (32, 6, 0, 43),
        (3..=4, "payments_owed") => (32, 6, 43, 5),
        (3..=4, "payment_next") => whole(38, 2),
        (3..=4, "cycle_payments") => whole(48, 8),
        (3..=4, "past_due") => whole(56, 1),
        (3..=4, "cycle_late_fee") => whole(58, 2),
        (s, _) if s < 5 || s >= first_approval => panic!("slot {slot}, {field}"),
        (_, "previous_balance") => whole(0, 8),
        (_, "purchases") => whole(8, 8),
        (_, "new_balance") => whole(16, 8),
        (_, "closing_day") => whole(24, 4),
        (_, "cut_day") => whole(28, 4),
        (_, "due_day") => whole(32, 4),
        (_, "purchase_count") => whole(36, 2),
        (_, "flags") => whole(41, 1),
        (_, "late_fee") => whole(42, 2),
        (_, "minimum_due") => whole(44, 4),
        (_, "payments") => whole(48, 8),
        _ => panic!("slot {slot} has no field {field} that a case states"),
    }
}

fn raw(case: &WorkedCase, outputs: &Outputs, epoch: u64, slot: u32, field: &str) -> i64 {
    let (offset, width, shift, wide) = bits(case, slot, field);
    let whole = number(&outputs.tables[&epoch][slot as usize * 64 + offset..][..width]);
    if wide == 64 { whole } else { whole >> shift & ((1 << wide) - 1) }
}

/// Changes a field by one, up or down.
fn by_one(case: &WorkedCase, outputs: &mut Outputs, epoch: u64, slot: u32, field: &str) {
    let (offset, _, shift, _) = bits(case, slot, field);
    outputs.tables.get_mut(&epoch).unwrap()[slot as usize * 64 + offset + shift as usize / 8] ^= 1 << (shift % 8);
}

// The oracle by itself; the pipeline by itself is held to the values by the suite over the program a user runs.
// @spec NC-GYM-CARD-PROOF-1070, NC-GYM-CARD-PROOF-1181
#[test]
fn the_oracle_gives_every_value_stated_for_every_worked_example() {
    let (mut values, mut relations, mut barriers) = (0, 0, 0);
    for case in all() {
        let outputs = oracle(&case.stream);
        for s in &case.stated {
            assert_eq!(raw(&case, &outputs, s.epoch_id, s.slot, s.field), s.value, "{}, epoch {}, slot {}, {}", case.id, s.epoch_id, s.slot, s.field);
        }
        for r in &case.related {
            let other = raw(&case, &outputs, r.epoch_id, r.other.0, r.other.1);
            assert_eq!(raw(&case, &outputs, r.epoch_id, r.of.0, r.of.1), r.base + r.sign * other, "{}: {r:?}", case.id);
        }
        assert_eq!(value_failures(&case, "oracle", &outputs), Vec::<String>::new());
        assert!(outputs.dlq.is_empty() && !case.stated.is_empty(), "{}", case.id);
        values += case.stated.len();
        relations += case.related.len();
        barriers += outputs.tables.len();
    }
    println!("{values} values and {relations} relations at {barriers} barriers");
}

// Each value at every barrier together with the others of its field, and alone where it is seen first and last. Of the
// changes made alone only what the case states of that barrier is judged, because each judgement of a whole case is slow.
// @spec NC-GYM-CARD-PROOF-1072, NC-GYM-CARD-PROOF-1182
#[test]
fn a_program_that_misses_any_stated_value_by_one_fails_the_case_by_name() {
    for (kind, cases) in [("fee", fee_cases()), ("overtaken", overtaken_cases())] {
        let (values, related) = cases.iter().fold((0, 0), |(values, related), c| (values + c.stated.len(), related + c.related.len()));
        println!("{} {kind} streams: {values} values and {related} related ones at their barriers", cases.len());
    }
    for case in all() {
        let sound = oracle(&case.stream);
        // Epoch, slot, field and the value required, of the values and of the relations.
        let related = case.related.iter().map(|r| (r.epoch_id, r.of.0, r.of.1, r.base + r.sign * raw(&case, &sound, r.epoch_id, r.other.0, r.other.1)));
        let places: BTreeSet<(u64, u32, &str, i64)> = case.stated.iter().map(|s| (s.epoch_id, s.slot, s.field, s.value)).chain(related).collect();
        let line = |program: &str, (epoch, slot, field, value): (u64, u32, &str, i64)| {
            format!("{program}: {}, epoch {epoch}, slot {slot}, {field}: required {value}, found {}", case.id, value ^ 1)
        };
        for program in ["pipeline", "oracle"] {
            assert_eq!(value_failures(&case, program, &sound), Vec::<String>::new(), "{}", case.id);
            for field in places.iter().map(|p| p.2).collect::<BTreeSet<_>>() {
                let of_field: Vec<_> = places.iter().copied().filter(|p| p.2 == field).collect();
                let mut outputs = sound.clone();
                let changed: BTreeSet<(u64, u32)> = of_field.iter().map(|p| (p.0, p.1)).collect();
                changed.iter().for_each(|&(epoch, slot)| by_one(&case, &mut outputs, epoch, slot, field));
                let found: BTreeSet<String> = value_failures(&case, program, &outputs).into_iter().collect();
                for place in of_field {
                    assert!(found.contains(&line(program, place)), "{} is not among {} failures", line(program, place), found.len());
                }
            }
            let mut ends: BTreeMap<(u32, &str), [(u64, i64); 2]> = BTreeMap::new();
            for &(epoch, slot, field, value) in &places {
                ends.entry((slot, field)).or_insert([(epoch, value); 2])[1] = (epoch, value);
            }
            let mut outputs = sound.clone();
            let mut one = WorkedCase { id: case.id, stream: case.stream.clone(), stated: vec![], related: vec![], totals: vec![], lines: vec![] };
            for ((slot, field), ends) in ends {
                for (epoch, value) in ends {
                    one.stated = case.stated.iter().filter(|s| s.epoch_id == epoch).copied().collect();
                    one.related = case.related.iter().filter(|r| r.epoch_id == epoch).copied().collect();
                    by_one(&case, &mut outputs, epoch, slot, field);
                    let found = value_failures(&one, program, &outputs);
                    assert!(found.contains(&line(program, (epoch, slot, field, value))), "{}: {found:?}", line(program, (epoch, slot, field, value)));
                    by_one(&case, &mut outputs, epoch, slot, field);
                }
            }
            assert!(outputs == sound);
        }
        // A barrier that is not there holds no value.
        let mut outputs = sound;
        outputs.tables.pop_last();
        assert!(!value_failures(&case, "oracle", &outputs).is_empty(), "{}", case.id);
    }
}

// The defects of the list in `proof-design.md` §9.4: each of the five bits turned over.
// @spec NC-GYM-CARD-PROOF-1182
#[test]
fn each_of_the_five_owed_bits_turned_over_fails_every_case_of_overtaken_payments() {
    for case in overtaken_cases() {
        let sound = oracle(&case.stream);
        for bit in 43..48 {
            let mut outputs = sound.clone();
            outputs.tables.last_entry().unwrap().get_mut()[3 * 64 + 32 + bit / 8] ^= 1 << (bit % 8);
            let found = value_failures(&case, "pipeline", &outputs);
            assert!(found.len() == 1 && found[0].contains("payments_owed"), "{}, bit {bit}: {found:?}", case.id);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1185
#[test]
fn the_savepoint_of_t8_holds_the_sum_and_the_owed_number_in_the_bytes_of_the_rules() {
    let sound = oracle(&worked("T8").stream);
    assert_eq!(sound.tables[&11][3 * 64 + 32..][..8], [0xe8, 0x03, 0, 0, 0, 0x08, 0x02, 0]);
    assert_eq!(T8_SAVEPOINT, (day("2028-01-11") as u32, [0xe8, 0x03, 0, 0, 0, 0x08, 0x02, 0]));
    assert_eq!(savepoint_failures("pipeline", &sound), Vec::<String>::new());
    for byte in 32..40 {
        let mut outputs = sound.clone();
        outputs.tables.get_mut(&11).unwrap()[3 * 64 + byte] ^= 1;
        assert_eq!(savepoint_failures("pipeline", &outputs).len(), 1, "byte {byte}");
    }
    assert_eq!(savepoint_failures("pipeline", &Outputs::default()).len(), 1, "no such savepoint");
}

// ---- the records of the calendar at version 3 ----

fn calendar_with_fees() -> EdgeStream {
    calendar().with_late_fees([3_000, 4_100])
}

// @spec NC-GYM-CARD-PROOF-1078, NC-GYM-CARD-PROOF-1079
#[test]
fn the_oracle_charges_the_accounts_of_the_calendar_exactly_for_the_due_days_they_miss() {
    let outputs = oracle(&calendar_with_fees());
    assert_eq!(FEES, [2_500, 3_500, 4_100, 4_100]);
    assert_eq!(fee_failures("oracle", &outputs), Vec::<String>::new());
    // Marked as at version 2.
    assert_eq!(mark_failures("oracle", &outputs), Vec::<String>::new());
    // Read here without the check, at the last barrier: the fees on the statements, then the one still in the ledger.
    for account in 0..112u32 {
        let statement = |cycle: u32| calendar_field(&outputs, 123, 1 + 2 * 112 + account * 4 + cycle, 42, 2);
        let mut charged: Vec<i64> = (0..4).map(statement).chain([calendar_field(&outputs, 123, 1 + 112 + account, 58, 2)]).collect();
        charged.retain(|fee| *fee != 0);
        let required: &[i64] = if account % 4 < 2 { &[] } else if account / 4 < 5 { &[2_500, 3_500, 4_100, 4_100] } else { &[2_500, 3_500, 4_100] };
        assert_eq!(charged, required, "account {account}");
    }
    // The minimums of the table, which take in the fees.
    let minimum = |cycle: u32| calendar_field(&outputs, 123, 1 + 2 * 112 + 2 * 4 + cycle, 44, 4);
    assert_eq!([0, 1, 2, 3].map(minimum), [2_500, 3_500, 4_510, 5_126]);
}

// @spec NC-GYM-CARD-PROOF-1078, NC-GYM-CARD-PROOF-1079, NC-GYM-CARD-PROOF-1080
#[test]
fn one_cent_more_for_a_late_account_or_for_one_that_pays_in_time_fails_the_calendar_with_fees() {
    let sound = oracle(&calendar_with_fees());
    let ledger = |account: usize| (1 + 112 + account) * 64 + 58;
    let statement = |account: usize, cycle: usize| (1 + 2 * 112 + account * 4 + cycle) * 64 + 42;
    // Cycle day 1; the barrier of 25 January is epoch 56.
    for (what, account, epoch, byte) in [
        ("on a statement of the late account", 2, 123, statement(2, 1)),
        ("in the ledger of the late account", 2, 56, ledger(2)),
        ("on a statement of the short account", 3, 100, statement(3, 2)),
        ("on the last statement of the late account, which shows its third fee", 2, 123, statement(2, 3)),
        ("on a statement of the account on time", 0, 123, statement(0, 1)),
        ("in the ledger of the account on time", 0, 56, ledger(0)),
        ("on the first statement of the account that pays in parts", 1, 70, statement(1, 0)),
        ("in the ledger of the account that pays in parts, cycle day 28", 109, 123, ledger(109)),
    ] {
        for program in ["pipeline", "oracle"] {
            let mut outputs = sound.clone();
            outputs.tables.get_mut(&epoch).unwrap()[byte] += 1;
            let found = fee_failures(program, &outputs);
            assert!(found.len() == 1 && found[0].starts_with(program) && found[0].contains(&format!("account {account},")), "{what}: {found:?}");
        }
    }
    assert!(!fee_failures("pipeline", &Outputs::default()).is_empty(), "nothing judged is no pass");
    // Without the fees the same marks stand, and the check of the fees fails.
    assert!(!fee_failures("oracle", &oracle(&calendar().with_late_fees([0, 0]))).is_empty());
}

// ---- the attack ----

/// Changes `late_fee` of STATEMENT 0 at the last barrier. Every example states it there, and none states the fee of a
/// statement that is not cut yet.
fn miss(o: &mut Outputs) {
    o.tables.last_entry().unwrap().get_mut()[5 * 64 + 42] ^= 1;
}

// @spec NC-GYM-CARD-PROOF-1070, NC-GYM-CARD-PROOF-1072, NC-GYM-CARD-PROOF-1181, NC-GYM-CARD-PROOF-1182
#[test]
fn each_program_is_held_to_the_worked_examples_by_itself() {
    for (ids, pipeline, oracle) in
        [(&FEE_IDS[..], assertion::FEE_PIPELINE, assertion::FEE_ORACLE), (&OVERTAKEN_IDS[..], assertion::OVERTAKEN_PIPELINE, assertion::OVERTAKEN_ORACLE)]
    {
        for id in ids {
            // The run that is resumed agrees with a sound one, so it is changed alike.
            let missed = Twin { pipeline: |_, ran| miss(&mut ran.outputs), resumed: |_, r| miss(&mut r.outputs), ..SOUND };
            assert_eq!(failures(id, &missed), [pipeline], "{id}");
            assert_eq!(failures(id, &Twin { oracle: |_, o| miss(o), ..SOUND }), [oracle], "{id}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1069, NC-GYM-CARD-PROOF-1077, NC-GYM-CARD-PROOF-1180
#[test]
fn a_run_of_version_3_that_differs_from_the_oracle_fails_its_case() {
    let differs = Twin { pipeline: |_, ran| ran.comparison.difference = Some(super::super::super::Difference::StateRoot { epoch_id: 7 }), ..SOUND };
    let fewer = Twin { pipeline: |_, ran| { ran.comparison.compared.pop(); }, ..SOUND };
    for id in ["F0", "F17", "wide-amount", "calendar-fees", "F8-versions-2-3", "T5"] {
        assert_eq!(failures(id, &differs), [super::super::super::AGREES], "{id}");
        assert_eq!(failures(id, &fewer), [super::super::super::AGREES], "{id}");
    }
}

/// Programs that cannot run one stream.
pub(super) struct Without(pub(super) &'static str);

impl Programs for Without {
    fn pipeline(&self, name: &str, stream: &EdgeStream) -> Result<Ran, ProofError> {
        if name == self.0 { Err(ProofError::new(74, "a disk is full")) } else { SOUND.pipeline(name, stream) }
    }
    fn stopped(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Outputs, ProofError> {
        SOUND.stopped(name, stream, epoch_id)
    }
    fn resumed(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Resumed, ProofError> {
        SOUND.resumed(name, stream, epoch_id)
    }
    fn oracle(&self, stream: &EdgeStream) -> Result<Outputs, ProofError> {
        SOUND.oracle(stream)
    }
    fn oracle_with_tag(&self, stream: &EdgeStream, run_tag: u64) -> Result<Outputs, ProofError> {
        SOUND.oracle_with_tag(stream, run_tag)
    }
    fn model(&self, stream: &EdgeStream) -> Result<Box<dyn PaymentModel>, ProofError> {
        SOUND.model(stream)
    }
}

// @spec NC-GYM-CARD-PROOF-1069, NC-GYM-CARD-PROOF-1180
#[test]
fn a_suite_that_ran_another_number_of_worked_examples_fails() {
    for (id, assertion) in [("F13", assertion::FEE_STREAMS), ("T9b", assertion::OVERTAKEN_STREAMS)] {
        let report = attacked(&format!("without-{id}"), None, &Without(id));
        let count = &report.assertions[assertion];
        assert_eq!((count.evaluated, count.failed), (1, 1), "{id}");
        assert!(!report.passed() && report.failures.iter().any(|f| f.contains(assertion) || f.contains("required")), "{:?}", report.failures);
    }
    for (ran, holds) in [(27, false), (28, true), (29, false), (0, false)] {
        let mut report = SuiteReport::new(Suite::Oracle, Scale::Fast);
        streams_ran(&mut report, assertion::FEE_STREAMS, 28, ran);
        assert_eq!(report.assertions[assertion::FEE_STREAMS].failed == 0, holds, "{ran}");
    }
    // One case alone is not a suite with too few of them.
    assert!(attacked("one-worked", Some("F13"), &SOUND).passed());
}

// @spec NC-GYM-CARD-PROOF-1073, NC-GYM-CARD-PROOF-1183
#[test]
fn a_violated_invariant_fails_every_worked_example_by_its_own_assertion() {
    let violated = Twin { pipeline: |_, ran| ran.violations.push("V25: epoch 25".into()), ..SOUND };
    for (ids, assertion) in [(&FEE_IDS[..], assertion::FEE_INVARIANTS), (&OVERTAKEN_IDS[..], assertion::OVERTAKEN_INVARIANTS)] {
        for id in ids {
            assert_eq!(failures(id, &violated), [assertion], "{id}");
        }
    }
}

// ---- what the report prints ----

/// §10.3 of the rules.
fn late_fees() -> &'static str {
    RULES.split_once("\n### 10.3 ").unwrap().1.split_once("\n### 10.4 ").unwrap().0
}

/// The year-to-date totals of §10.3 a second time: example, account, statement, cents. Those of F11 and F21 are read from
/// the last column of their tables.
fn totals() -> Vec<(&'static str, u32, u32, u64)> {
    let mut all = vec![("F0", 0, 1, 3_000), ("F0", 0, 2, 7_100), ("F2", 0, 7, 7_100), ("F3", 0, 8, 6_000), ("F16", 0, 1, 3_000), ("F16", 1, 1, 0)];
    all.extend([("F19", 0, 0, 0), ("F19", 0, 1, 3_000), ("F19", 0, 2, 7_100), ("F19", 0, 3, 4_100)]);
    for (id, behind) in [("F11", "**F11, the end of the year.**"), ("F21", "**F21, a repeat fee for a fee of the year before.**")] {
        for row in table(late_fees(), behind) {
            all.push((id, 0, row[0][1..2].parse().unwrap(), cents(row.last().unwrap()) as u64));
        }
    }
    all.sort_unstable();
    all
}

// @spec NC-GYM-CARD-PROOF-1074
#[test]
fn the_module_holds_the_year_to_date_totals_of_the_rules_and_no_other() {
    let mut held: Vec<_> = fee_cases().iter().flat_map(|c| c.totals.iter().map(|t| (c.id, t.account, t.cycle, t.cents)).collect::<Vec<_>>()).collect();
    held.sort_unstable();
    assert_eq!(held, totals());
    assert!(overtaken_cases().iter().all(|c| c.totals.is_empty() && c.lines.is_empty()));
    // The places of the text that state one, so that a further one is noticed: F0, F1, F2, F3 and F19 in sentences, F11 and
    // F21 in the heads of their tables, and the sentence of F11 on S3. F16 is in the proof text.
    for (sentence, times) in [("ear-to-date total", 7), ("Year-to-date total of S1: 3,000 |", 1), ("Year-to-date total of S2: 7,100 |", 1), ("total of S7 is 7,100", 1), ("total of 6,000", 1)] {
        assert_eq!(late_fees().matches(sentence).count(), times, "{sentence}");
    }
    assert!(late_fees().contains("the year-to-date totals 0, 3,000, 7,100 and 4,100"));
    assert!(PROOF.contains("it must show 3,000 on S1 of account 0 and 0 on S1 of account 1"));
}

// @spec NC-GYM-CARD-PROOF-1179
#[test]
fn the_module_holds_the_lines_of_the_rules_and_no_other() {
    let blocks: Vec<&str> = late_fees().split("```").skip(1).step_by(2).collect();
    let [with, without] = blocks[..] else { panic!("{} blocks of lines in §10.3", blocks.len()) };
    let of = |id: &str| fee_cases().into_iter().find(|c| c.id == id).unwrap().lines;
    for (id, block) in [("F22", with), ("F22-without-fees", without)] {
        let lines = of(id);
        assert!(lines.iter().all(|l| l.whole), "{id}");
        assert_eq!(lines.iter().map(|l| (l.cycle, l.text)).collect::<Vec<_>>(), (0..).zip(block.trim().lines()).collect::<Vec<_>>(), "{id}");
    }
    let (_, sentence) = late_fees().split_once("In F0, where the repeat amount is the greater, the line of S0 ends with `").unwrap();
    let ends: Vec<&str> = sentence.lines().next().unwrap().split('`').step_by(2).collect();
    let lines = of("F0");
    assert!(lines.iter().all(|l| !l.whole));
    assert_eq!(lines.iter().map(|l| (l.cycle, l.text)).collect::<Vec<_>>(), [(0, ends[0]), (1, ends[1])]);
    assert_eq!(fee_cases().iter().filter(|c| !c.lines.is_empty()).map(|c| c.id).collect::<Vec<_>>(), ["F0", "F22", "F22-without-fees"]);
}

/// Puts another number in the place of the first one behind the words, on the line of a statement.
fn renumber(text: &mut String, statement: &str, words: &str, other: impl FnOnce(u64) -> String) {
    let line = text.find(statement).unwrap_or_else(|| panic!("no {statement}: {text}"));
    let at = line + text[line..].find(words).unwrap() + words.len();
    let end = at + text[at..].find(|c: char| !c.is_ascii_digit()).unwrap();
    let number: u64 = text[at..end].parse().unwrap();
    text.replace_range(at..end, &other(number));
}

// @spec NC-GYM-CARD-PROOF-1075, NC-GYM-CARD-PROOF-1074
#[test]
fn a_printed_total_one_cent_above_or_below_the_stated_one_or_a_digit_longer_fails_the_case() {
    for (id, account, cycle, cents) in totals() {
        let case = worked(id);
        let right = printed(&case.stream, &oracle(&case.stream));
        assert_eq!(total_failures(&case, &right), Vec::<String>::new(), "{id}");
        // No total is below 0.
        let below = cents.checked_sub(1).map(|less| less.to_string());
        for other in [Some((cents + 1).to_string()), below, Some(format!("{cents}0")), Some(format!("1{cents}"))].into_iter().flatten() {
            let mut text = right.clone();
            renumber(&mut text, &format!("statement account {account} cycle {cycle} "), "fees this year ", |found| {
                assert_eq!(found, cents);
                other.clone()
            });
            let failures = total_failures(&case, &text);
            let [failure] = &failures[..] else { panic!("{id}, S{cycle} of account {account}, {other}: {failures:?}") };
            for part in [format!("{id}, statement {cycle} of account {account}"), format!("required {cents},"), format!("found {other}")] {
                assert!(failure.contains(&part), "{part}: {failure}");
            }
        }
    }
    // Through the attack, and a report without the line or the words.
    let more = Twin { pipeline: |_, ran| renumber(&mut ran.statements, "account 1 cycle 1 ", "fees this year ", |n| (n + 1).to_string()), ..SOUND };
    assert_eq!(failures("F16", &more), [assertion::YEAR_TOTALS]);
    for id in ["F2", "F3", "F11", "F19", "F21"] {
        assert_eq!(failures(id, &Twin { pipeline: |_, ran| ran.statements.clear(), ..SOUND }), [assertion::YEAR_TOTALS], "{id}");
        assert_eq!(failures(id, &Twin { pipeline: |_, ran| ran.statements = ran.statements.replace("fees this year", "fees"), ..SOUND }), [assertion::YEAR_TOTALS], "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-1179
#[test]
fn a_line_with_the_lesser_amount_or_without_the_possible_late_fee_or_with_another_end_fails_the_case() {
    // The greater amount is the repeat amount in F0 and the first one in F22.
    let lesser = Twin { pipeline: |_, ran| ran.statements = ran.statements.replace("late fee up to 4100", "late fee up to 3000"), ..SOUND };
    for id in ["F0", "F22"] {
        assert_eq!(failures(id, &lesser), [assertion::FEE_LINES], "{id}");
        let case = worked(id);
        let text = printed(&case.stream, &oracle(&case.stream));
        assert_eq!(line_failures(&case, &text), Vec::<String>::new());
        assert_eq!(line_failures(&case, &text.replacen("up to 4100", "up to 3000", 1)).len(), 1, "{id}: on one line alone");
    }
    fn without(ran: &mut Ran) {
        let lines = ran.statements.lines().map(|l| {
            let (before, after) = l.split_once(", late fee up to ").unwrap();
            format!("{before}{}\n", after.trim_start_matches(|c: char| c.is_ascii_digit()))
        });
        ran.statements = lines.collect();
    }
    for id in ["F0", "F22", "F22-without-fees"] {
        assert_eq!(failures(id, &Twin { pipeline: |_, ran| without(ran), ..SOUND }), [assertion::FEE_LINES], "{id}");
        // F0 has totals as well, which an empty report does not show either.
        let none = failures(id, &Twin { pipeline: |_, ran| ran.statements.clear(), ..SOUND });
        assert!(none.iter().any(|f| f == assertion::FEE_LINES), "{id}: {none:?}");
    }
    // The mark behind the words, taken off the lines that end with it and put on those that do not.
    let mark = " PAST_DUE";
    for id in ["F0", "F22", "F22-without-fees"] {
        let unmarked = Twin { pipeline: |_, ran| ran.statements = ran.statements.replace(" PAST_DUE\n", "\n"), ..SOUND };
        assert_eq!(failures(id, &unmarked), [assertion::FEE_LINES], "{id}");
        let case = worked(id);
        let text = printed(&case.stream, &oracle(&case.stream));
        let ends: Vec<bool> = case.lines.iter().map(|l| l.text.ends_with(mark)).collect();
        assert!(ends.contains(&true) && ends.contains(&false), "{id}: lines of both kinds");
        for line in &case.lines {
            let begin = format!("statement account 0 cycle {} ", line.cycle);
            let other = text.lines().map(|l| match l.strip_suffix(mark) {
                _ if !l.starts_with(&begin) => format!("{l}\n"),
                Some(before) => format!("{before}\n"),
                None => format!("{l}{mark}\n"),
            });
            assert_eq!(line_failures(&case, &other.collect::<String>()).len(), 1, "{id}, S{}", line.cycle);
        }
    }
    // A whole line is held whole: another balance before the words.
    let other = Twin { pipeline: |_, ran| ran.statements = ran.statements.replace("new balance 604100", "new balance 604101"), ..SOUND };
    assert_eq!(failures("F22", &other), [assertion::FEE_LINES]);
}

// @spec NC-GYM-CARD-PROOF-1078, NC-GYM-CARD-PROOF-1079, NC-GYM-CARD-PROOF-1080
#[test]
fn each_program_is_held_to_the_fees_of_the_calendar_by_itself() {
    fn overcharge(o: &mut Outputs) {
        o.tables.get_mut(&123).unwrap()[(1 + 2 * 112 + 2 * 4 + 1) * 64 + 42] += 1;
    }
    fn charge_in_time(o: &mut Outputs) {
        o.tables.get_mut(&123).unwrap()[(1 + 2 * 112 + 1) * 64 + 42] += 1;
    }
    for programs in [
        Twin { pipeline: |_, ran| overcharge(&mut ran.outputs), ..SOUND },
        Twin { oracle: |_, o| overcharge(o), ..SOUND },
        Twin { pipeline: |_, ran| charge_in_time(&mut ran.outputs), ..SOUND },
        Twin { oracle: |_, o| charge_in_time(o), ..SOUND },
    ] {
        assert_eq!(failures("calendar-fees", &programs), [assertion::CALENDAR_FEES]);
    }
}

// @spec NC-GYM-CARD-PROOF-1081
#[test]
fn a_program_that_runs_a_stream_otherwise_at_version_3_fails_the_case_of_the_two_versions() {
    for id in ["F8-versions-2-3", "P0-versions-2-3"] {
        // LEDGER cycle_purchases at the barrier of 9 February.
        let pipeline = Twin { pipeline: |name, ran| if name.ends_with("-3-3") { ran.outputs.tables.get_mut(&40).unwrap()[3 * 64 + 16] ^= 1 }, ..SOUND };
        assert_eq!(failures(id, &pipeline), [assertion::VERSIONS_2_AND_3], "{id}");
        let egress = Twin { pipeline: |name, ran| if name.ends_with("-3-2") { ran.outputs.egress.clear() }, ..SOUND };
        assert_eq!(failures(id, &egress), [assertion::VERSIONS_2_AND_3], "{id}");
        let oracle = Twin { oracle: |stream, o| if stream.rules_version == 3 { o.tables.get_mut(&40).unwrap()[3 * 64 + 16] ^= 1 }, ..SOUND };
        assert_eq!(failures(id, &oracle), [assertion::VERSIONS_2_AND_3], "{id}");
        // The tag may differ in the pipeline's tables alone.
        let tag = Twin { pipeline: |name, ran| if name.ends_with("-3-3") { ran.outputs.tables.values_mut().for_each(|t| t[0] ^= 1) }, ..SOUND };
        assert!(attacked(&format!("tag-{id}"), Some(id), &tag).passed(), "{id}");
        let tag = Twin { oracle: |stream, o| if stream.rules_version == 3 { o.tables.values_mut().for_each(|t| t[0] ^= 1) }, ..SOUND };
        assert_eq!(failures(id, &tag), [assertion::VERSIONS_2_AND_3], "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-1082
#[test]
fn a_fee_that_is_charged_fails_the_comparison_of_the_versions_2_and_3() {
    let p0 = case("P0").stream;
    let [two, three, charged] = [p0.at_version(2), p0.with_late_fees([0, 0]), p0.with_late_fees([3_000, 4_100])];
    for program in ["pipeline", "oracle"] {
        assert_eq!(neighbouring_versions(program, &three, &oracle(&two), &oracle(&three)).unwrap(), None);
        let found = neighbouring_versions(program, &charged, &oracle(&two), &oracle(&charged)).unwrap().expect("a difference");
        // Charged by the TICK of 25 January; 2,500 is the lesser amount, 9C4 in hexadecimal digits.
        assert!(found.starts_with(program) && found.contains("epoch 25") && found.contains("slot 1, AUTH"), "{found}");
    }
    // The pipeline by itself, over files in memory.
    let (two, charged_table) = (pipeline_with_tag_1(&two), pipeline_with_tag_1(&charged));
    assert!(neighbouring_versions("pipeline", &charged, &two, &charged_table).unwrap().is_some());
    assert_eq!(neighbouring_versions("pipeline", &three, &two, &pipeline_with_tag_1(&three)).unwrap(), None);
}

// @spec NC-GYM-CARD-PROOF-1184
#[test]
fn a_run_stopped_among_the_overtaken_payments_that_goes_on_otherwise_fails_its_case() {
    let damages: [(&str, fn(&str, &mut Resumed)); 6] = [
        ("the egress", |_, r| r.outputs.egress.clear()),
        ("the dead letters", |_, r| r.outputs.dlq.extend([0; 128])),
        ("the digest", |_, r| r.digest.push('0')),
        ("the owed number at one later barrier", |_, r| r.outputs.tables.get_mut(&30).unwrap()[3 * 64 + 37] ^= 0x08),
        ("a later barrier that is missing", |_, r| drop(r.outputs.tables.remove(&12))),
        ("the image the stopping life left", |_, r| r.outputs.tables.get_mut(&11).unwrap()[3 * 64 + 38] ^= 1),
    ];
    for (what, resumed) in damages {
        assert_eq!(failures("T7", &Twin { resumed, ..SOUND }), [assertion::RESUMED], "{what}");
    }
}

// @spec NC-GYM-CARD-PROOF-1185
#[test]
fn the_savepoint_of_t8_is_judged_in_the_run_in_the_oracle_and_in_the_image_the_stop_leaves() {
    /// `payment_next` one higher, a value that the case states as well.
    fn next(o: &mut Outputs) {
        o.tables.get_mut(&11).unwrap()[3 * 64 + 38] += 1;
    }
    let run = failures("T8", &Twin { pipeline: |_, ran| next(&mut ran.outputs), ..SOUND });
    assert!(run.iter().any(|a| a == assertion::SAVEPOINT), "{run:?}");
    let oracle = failures("T8", &Twin { oracle: |_, o| next(o), ..SOUND });
    assert!(oracle.iter().any(|a| a == assertion::SAVEPOINT), "{oracle:?}");
    let stopped = failures("T8", &Twin { resumed: |_, r| next(&mut r.outputs), ..SOUND });
    assert!(stopped.iter().any(|a| a == assertion::SAVEPOINT), "{stopped:?}");
}

// ---- the files of a stream of version 3 ----

// @spec NC-GYM-CARD-PROOF-1069
#[test]
fn a_stream_of_version_3_is_written_with_the_amounts_of_its_case() {
    for id in ["F22", "F18", "T8"] {
        let case = worked(id);
        let dir = scratch(&format!("version-3-{id}"));
        let manifest = case.stream.write(&dir, &id.to_ascii_lowercase()).unwrap();
        let fees = manifest.params.rules.late_fees().expect("rules version 3");
        assert_eq!([fees.late_fee_first, fees.late_fee_repeat], case.stream.late_fees, "{id}");
        assert_eq!((manifest.kind(), manifest.rules_version()), (Kind::Edited, 3), "{id}");
        assert_eq!(manifest.records.checkpoint, savepoints(id).unwrap() as u64, "{id}");
        assert_eq!(crate::run::check_inputs(&dir, &crate::run::Options::default()).unwrap(), manifest, "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-1068
#[test]
fn the_model_of_a_comparison_has_the_fee_amounts_of_the_manifest() {
    let dir = scratch("amounts-of-the-manifest");
    let stream = worked("F0").stream.with_late_fees([2_000, 2_900]);
    let manifest = stream.write(&dir, "amounts").unwrap();
    let table = |model: &mut dyn PaymentModel| outputs_of(model, &stream.records).tables;
    let fee = |tables: &BTreeMap<u64, Vec<u8>>, epoch: u64| number(&tables[&epoch][3 * 64 + 58..][..2]);
    let of_manifest = table(&mut predict::model(&manifest).unwrap());
    // The first fee of 25 January and the repeat fee of 25 February, neither of them capped.
    assert_eq!((fee(&of_manifest, 25), fee(&of_manifest, 56)), (2_000, 2_900));
}

/// The examples as they stand in the module of the stated values, for the counts.
#[test]
fn the_module_of_the_stated_values_has_45_examples() {
    assert_eq!((stated::fee_examples().len(), stated::overtaken_examples().len()), (28, 17));
}
