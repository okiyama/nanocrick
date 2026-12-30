// lane: limit
//! K1 to K33 of `docs/intent/gym/card-year/rules/mid-year-rule-examples.md`. The page is read here, so a value stands in
//! one place; a phrase, a column or a line that this reader does not know fails the test, and so does a page with another
//! number of rows than the test names.

use crate::host::{the_engine_agrees, Fate, Host};
use crate::invariants::Watched;
use nanocrick::WireRecord;
use nc_gym_card::wire::record::{account_open, checkpoint, end_of_stream, limit_set, reseal, tick};
use nc_gym_card::wire::{Leg, RunConstants, RunParams, DAY_NS, SECOND_NS};
use std::path::Path;

const START_DAY: u32 = 21_184;
const DAYS: u32 = 60;
const HOUR: u64 = 3_600 * SECOND_NS;

/// What the page says of a record at intake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Accepted,
    DeadLetter,
    Code(u8),
    NoCode,
}

struct Example {
    name: String,
    version: u32,
    approvals: u32,
    /// The records of the page, each with the time of its place, in order; a request is two.
    records: Vec<(u64, WireRecord, Outcome)>,
    /// `(after, before)`: no TICK between these.
    no_ticks: Option<(u64, u64)>,
    /// Header and rows of each table of slots.
    tables: Vec<Vec<Vec<String>>>,
    egress: usize,
    dead: usize,
}

fn number(text: &str) -> i64 {
    let digits = text.trim().replace(',', "").replace('−', "-");
    digits.parse().unwrap_or_else(|_| panic!("no number: {text:?}"))
}

/// `12 Jan 10:05`, or with seconds; the year is 2028 but for 31 December.
fn time(text: &str) -> u64 {
    let parts: Vec<&str> = text.split_whitespace().collect();
    let [day, month, clock] = parts[..] else { panic!("no time: {text:?}") };
    // From the first day of the range.
    let month = match month {
        "Dec" => -31,
        "Jan" => 0,
        "Feb" => 31,
        "Mar" => 60,
        _ => panic!("no month of the examples: {text:?}"),
    };
    let day = i64::from(START_DAY) + month + number(day) - 1;
    let mut seconds = 0;
    for (part, unit) in clock.split(':').zip([3_600, 60, 1]) {
        seconds += number(part) * unit;
    }
    day as u64 * DAY_NS + seconds as u64 * SECOND_NS
}

fn constants(version: u32, approvals: u32) -> RunConstants {
    let p = RunParams {
        accounts: 2,
        start_day: START_DAY,
        days: DAYS,
        approvals,
        issuers: 4,
        rules_version: version,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
        run_tag: 77,
    };
    RunConstants::new(&p).expect("the parameters of the examples")
}

/// The records a phrase of the page stands for.
fn records(k: &RunConstants, at: u64, phrase: &str) -> Vec<WireRecord> {
    let mut parts = phrase.split(", ");
    let what = parts.next().unwrap();
    let (mut account, mut issuer, mut limit, mut cycle_day) = (0, None, None, None);
    let (mut domain, mut byte) = (None, None);
    for part in parts {
        let words: Vec<&str> = part.split_whitespace().collect();
        match words[..] {
            ["account", a] => account = number(a) as u32,
            ["issuer", i] => issuer = Some(number(i) as u16),
            ["limit", l] => limit = Some(number(l)),
            ["cycle", "day", d] => cycle_day = Some(number(d) as u8),
            ["`domain_id`", d] => domain = Some(number(d) as u32),
            ["record", "byte", b, "is", v] => byte = Some((number(b) as usize, number(v) as u8)),
            _ => panic!("{phrase:?}: what is {part:?}?"),
        }
    }
    let leg = |n: i64, amount: &str| Leg {
        sequence_id: 0,
        timestamp_ns: at,
        amount: number(amount),
        account_slot: k.auth(account),
        approval_slot: k.approval(account, n as u32),
        merchant: 77,
        mcc: 5_411,
        issuer: issuer.unwrap_or(k.issuer_of(account)),
    };
    let request = |n: i64, amount: &str| [leg(n, amount).auth_decide(), leg(n, amount).auth_record()];
    let words: Vec<&str> = what.split_whitespace().collect();
    let mut out = match words[..] {
        ["`LIMIT_SET`", l] => vec![limit_set(0, at, k.auth(account), number(l))],
        ["`ACCOUNT_OPEN`"] => vec![account_open(0, at, k.auth(account), limit.take().expect("a limit"), cycle_day.take().expect("a cycle day"))],
        ["request", n, "of", x] => request(number(n), x).to_vec(),
        ["requests", first, "to", last, "of", x] => (number(first)..=number(last)).flat_map(|n| request(n, x)).collect(),
        ["leg", n, "of", x] => vec![leg(number(n), x).auth_decide()],
        ["`CLEARING`", n, "of", x] => vec![leg(number(n), x).clearing()],
        _ => panic!("no record: {phrase:?}"),
    };
    assert!(limit.is_none() && cycle_day.is_none(), "{phrase:?}");
    for r in &mut out {
        if let Some(d) = domain {
            r.domain_id = d;
        }
        if let Some((b, v)) = byte {
            let mut bytes = *nc_gym_card::wire::record::to_bytes(r);
            bytes[b] = v;
            *r = nc_gym_card::wire::record::from_bytes(&bytes);
        }
        reseal(r);
    }
    out
}

/// The section of an example: its run line, its tables and its last line.
fn read(name: &str) -> Example {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/intent/gym/card-year/rules/mid-year-rule-examples.md");
    let page = std::fs::read_to_string(page).expect("the page of the examples");
    let start = page.find(&format!("\n## {name}: ")).unwrap_or_else(|| panic!("the page has no {name}")) + 1;
    let section = &page[start..];
    let section = &section[..section[1..].find("\n#").map_or(section.len(), |end| end + 1)];

    let run = section.lines().find_map(|l| l.strip_prefix("Run: ")).expect("a line \"Run\"");
    let mut sentences = run.trim_end_matches('.').split(". ");
    let mut e = Example {
        name: name.to_string(),
        version: 0,
        approvals: 32,
        records: Vec::new(),
        no_ticks: None,
        tables: Vec::new(),
        egress: usize::MAX,
        dead: usize::MAX,
    };
    for setting in sentences.next().unwrap().split(", ") {
        match setting.trim_matches('`').split_once(" = ").expect("a parameter") {
            ("R", v) => e.version = number(v) as u32,
            ("N", v) => e.approvals = number(v) as u32,
            _ => panic!("{name}: {setting}"),
        }
    }
    let k = constants(e.version, e.approvals);
    // `(request, time)` of a request that is stamped otherwise than its place says.
    let mut stamped = None;
    for s in sentences {
        if let Some((request, at)) = s.strip_prefix("Request ").and_then(|s| s.split_once(" is stamped ")) {
            stamped = Some((format!("request {request} "), time(at)));
        } else if let Some((after, before)) = s.strip_prefix("No TICK after ").and_then(|s| s.split_once(" and before ")) {
            e.no_ticks = Some((time(after), time(before)));
        } else {
            panic!("{name}: {s}");
        }
    }

    for block in section.split("\n\n").filter(|b| b.starts_with('|')) {
        let row = |l: &str| l.trim_matches('|').split(" | ").map(|c| c.trim().to_string()).collect::<Vec<_>>();
        let mut rows: Vec<Vec<String>> = block.lines().filter(|l| !l.starts_with("|---")).map(row).collect();
        assert!(rows.iter().all(|r| r.len() == rows[0].len()), "{name}: a row with another number of cells");
        if rows[0] == ["Record at", "Record", "Outcome at intake"] {
            for r in rows.drain(1..) {
                let place = time(&r[0]);
                let at = match &stamped {
                    Some((request, at)) if r[1].starts_with(request.as_str()) => *at,
                    _ => place,
                };
                let outcome = match r[2].as_str() {
                    "accepted" => Outcome::Accepted,
                    "dead letter" => Outcome::DeadLetter,
                    "no code" => Outcome::NoCode,
                    code => Outcome::Code(number(code.strip_prefix("code ").unwrap_or_else(|| panic!("{name}: {code}"))) as u8),
                };
                for x in records(&k, at, &r[1]) {
                    let of_the_leg = if x.category_code == 3 { Outcome::Accepted } else { outcome };
                    e.records.push((place, x, of_the_leg));
                }
            }
        } else {
            assert_eq!(rows[0][..2], ["At", "Slot"], "{name}");
            e.tables.push(rows);
        }
    }
    let end = section.lines().find_map(|l| l.strip_prefix("At the end: ")).expect("a line \"At the end\"");
    let counts: Vec<&str> = end.trim_end_matches('.').split(", ").collect();
    let count = |text: &str, what: &str| number(text.split_once(what).unwrap_or_else(|| panic!("{name}: {text}")).0) as usize;
    assert_eq!(counts.len(), 2, "{name}");
    (e.egress, e.dead) = (count(counts[0], " egress record"), count(counts[1], " dead letter"));
    e
}

impl Example {
    /// The whole stream: each record with the time of its place and, for one of the page, its outcome.
    fn stream(&self) -> Vec<(u64, WireRecord, Option<Outcome>)> {
        let start = u64::from(START_DAY) * DAY_NS;
        let end = start + u64::from(DAYS) * DAY_NS;
        let opening = start - HOUR;
        let mut out = vec![(opening, account_open(0, opening, 1, 1_000_000, 10), None)];
        let mut own = self.records.iter().peekable();
        let mut before = |out: &mut Vec<_>, until: u64| {
            while let Some((place, r, outcome)) = own.next_if(|(place, ..)| *place < until) {
                out.push((*place, *r, Some(*outcome)));
            }
        };
        for hour in 0..=u64::from(DAYS) * 24 {
            let ts = start + hour * HOUR;
            before(&mut out, ts);
            if self.no_ticks.is_some_and(|(after, until)| after < ts && ts < until) {
                continue;
            }
            out.push((ts, tick(0, ts), None));
            if hour % 24 == 0 {
                out.push((ts, checkpoint(hour / 24 + 1, ts), None));
            }
        }
        before(&mut out, u64::MAX);
        out.push((end, end_of_stream(end), None));
        assert!(out.windows(2).all(|p| p[0].0 <= p[1].0), "{}: the page gives the records in their order", self.name);
        out
    }

    /// The record after which each row of the page shows its slot: at a full hour the TICK, else the last up to the time.
    fn shown_after(stream: &[(u64, WireRecord, Option<Outcome>)], at: u64) -> usize {
        if at.is_multiple_of(HOUR) {
            stream.iter().position(|(place, r, _)| *place == at && r.status_flag == 0xFC).expect("a TICK at the full hour")
        } else {
            stream.iter().rposition(|(place, ..)| *place <= at).expect("a record before the time")
        }
    }

    /// Runs the example and holds every value of the page against the table. Returns the number of values compared.
    fn holds(&self) -> usize {
        let k = constants(self.version, self.approvals);
        let stream = self.stream();
        let mut rows = Vec::new();
        for table in &self.tables {
            for row in &table[1..] {
                rows.push((Self::shown_after(&stream, time(&row[0])), &table[0], row));
            }
        }
        let mut host = Host::new(k);
        let mut watched = Watched::new(k);
        let mut compared = 0;
        for (i, (_, r, outcome)) in stream.iter().enumerate() {
            let before = host.slots().to_vec();
            let fate = host.apply(r);
            watched.after(&host, r, fate);
            if let Some(outcome) = outcome {
                self.came_out(&host, r, fate, *outcome, &before);
            }
            for (_, header, row) in rows.iter().filter(|(after, ..)| *after == i) {
                compared += self.shows(&host, header, row);
            }
        }
        assert_eq!((host.egress.len(), host.dead.len()), (self.egress, self.dead), "{}: egress and dead letters at the end", self.name);
        let records: Vec<_> = stream.iter().map(|(_, r, _)| *r).collect();
        let partitions: [&[usize]; 2] = if self.version >= 5 { [&[4], &[1, 1, 1, 1]] } else { [&[3], &[1, 1, 1]] };
        for partition in partitions {
            the_engine_agrees(&self.name, &k, &records, partition);
        }
        compared
    }

    /// The outcome of a record at intake.
    fn came_out(&self, host: &Host, r: &WireRecord, fate: Fate, outcome: Outcome, before: &[u8]) {
        let what = format!("{}, {}", self.name, nc_gym_card::wire::record::describe(r, 5));
        let log_and_base = |bytes: &[u8]| {
            let slot: &[u8; 64] = bytes[r.domain_id as usize * 64..][..64].try_into().unwrap();
            [16..24, 2..4].map(|at: std::ops::Range<usize>| slot[at].iter().rev().fold(0u64, |v, &b| v << 8 | u64::from(b)))
        };
        match outcome {
            Outcome::Accepted => assert_eq!(fate, Fate::Dropped, "{what}"),
            Outcome::DeadLetter => {
                assert_eq!(fate, Fate::Dead(0, 11), "{what}");
                assert!(before == host.slots(), "{what}: a dead letter changed the table");
            }
            Outcome::NoCode => {
                assert_eq!(fate, Fate::Dropped, "{what}");
                assert_eq!(log_and_base(before), log_and_base(host.slots()), "{what}");
            }
            Outcome::Code(code) => {
                assert_eq!(fate, if code == 1 { Fate::Emitted } else { Fate::Dropped }, "{what}");
                let ([old, _], [log, base]) = (log_and_base(before), log_and_base(host.slots()));
                let n = u64::from(Leg::read(r).approval_slot - host.constants.approval(r.domain_id - 1, 0));
                assert_eq!(log ^ old, u64::from(code) << (4 * (n - base)), "{what}: the entry in the decision log");
            }
        }
    }

    /// One row of a table of slots.
    fn shows(&self, host: &Host, header: &[String], row: &[String]) -> usize {
        let slot = number(&row[1]) as u32;
        let mut compared = 0;
        for (name, cell) in header.iter().zip(row).skip(2).filter(|(_, cell)| *cell != "—") {
            let what = format!("{}, {}, slot {slot}, {name}", self.name, row[0]);
            if name == "Responses" {
                let mut want = Vec::new();
                for part in cell.split(", ") {
                    let (response, times) = part.split_once(" × ").unwrap_or((part, "1"));
                    want.extend(vec![number(response); number(times) as usize]);
                }
                want.resize(self.approvals as usize, 0);
                let got: Vec<i64> = (0..self.approvals).map(|n| host.get(host.constants.approval(slot - 1, n), "response")).collect();
                assert_eq!(got, want, "{what}");
            } else {
                let want = match cell.strip_prefix("0x") {
                    Some(hex) => u64::from_str_radix(hex, 16).unwrap() as i64,
                    None => number(cell),
                };
                assert_eq!(host.get(slot, name.trim_matches('`')), want, "{what}");
            }
            compared += 1;
        }
        compared
    }
}

/// `test name, "example", number of values`.
macro_rules! examples {
    ($( $(#[$meta:meta])* $test:ident, $name:literal, $values:literal; )*) => {
        const NAMES: &[&str] = &[$($name),*];
        $( $(#[$meta])* #[test] fn $test() { assert_eq!(read($name).holds(), $values, "values of {}", $name); } )*
    };
}

examples! {
    // @spec NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024, NC-GYM-CARD-RULES-LIMIT-028, NC-GYM-CARD-RULES-LIMIT-032, NC-GYM-CARD-RULES-LIMIT-034, NC-GYM-CARD-RULES-LIMIT-038, NC-GYM-CARD-RULES-LIMIT-013
    k1_a_limit_is_used_up_and_the_next_request_refused, "K1", 39;
    // @spec NC-GYM-CARD-RULES-LIMIT-021
    k2_an_account_without_a_limit_is_as_before, "K2", 15;
    // @spec NC-GYM-CARD-RULES-LIMIT-026
    k3_a_request_declined_for_another_reason_is_counted, "K3", 22;
    // @spec NC-GYM-CARD-RULES-LIMIT-028, NC-GYM-CARD-RULES-LIMIT-029
    k4_the_limit_is_tested_after_the_route_and_before_the_amount, "K4", 15;
    // @spec NC-GYM-CARD-RULES-LIMIT-016, NC-GYM-CARD-RULES-LIMIT-017
    k5_a_limit_holds_from_the_next_record_on, "K5", 29;
    // @spec NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-RULES-LIMIT-029
    k6_an_account_is_opened_after_its_limit_was_set, "K6", 22;
    // @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-035
    k7_a_leg_repeated_in_its_window_counts_once, "K7", 15;
    // @spec NC-GYM-CARD-RULES-LIMIT-022
    k8_an_overtaken_request_is_refused, "K8", 15;
    // @spec NC-GYM-CARD-RULES-LIMIT-023
    k9_numbers_left_out_are_not_counted, "K9", 15;
    // @spec NC-GYM-CARD-RULES-LIMIT-027
    k10_a_leg_repeated_after_the_limit_was_set_counts, "K10", 15;
    // @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-036
    k11_a_request_beyond_the_log_counts, "K11", 25;
    // @spec NC-GYM-CARD-RULES-LIMIT-024, NC-GYM-CARD-RULES-LIMIT-036
    k12_limit_and_log_are_full_at_once, "K12", 15;
    // @spec NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-RULES-LIMIT-031
    k13_the_greatest_limit, "K13", 8;
    // @spec NC-GYM-CARD-RULES-LIMIT-027, NC-GYM-CARD-RULES-LIMIT-035
    k14_a_leg_repeated_after_its_window_closed_and_the_limit_was_set_counts, "K14", 16;
    // @spec NC-GYM-CARD-RULES-LIMIT-027
    k15_repeated_legs_use_a_limit_up, "K15", 16;
    // @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-035
    k16_a_request_overtaken_after_the_window_closed_gets_no_code, "K16", 8;
    // @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-024, NC-GYM-CARD-RULES-LIMIT-036
    k17_a_leg_beyond_the_log_is_counted_for_the_next_window, "K17", 23;
    // @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-035
    k18_a_leg_repeated_in_later_windows_is_not_counted_again, "K18", 16;
    // @spec NC-GYM-CARD-RULES-LIMIT-018, NC-GYM-CARD-RULES-LIMIT-019
    k19_a_limit_is_set_once, "K19", 15;
    // @spec NC-GYM-CARD-RULES-LIMIT-038
    k20_a_clearing_for_a_refused_request_is_posted_in_full, "K20", 18;
    // @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-040
    k21_the_limit_is_free_again_after_the_cycle_close, "K21", 24;
    // @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-041
    k22_one_second_before_and_after_the_close, "K22", 16;
    // @spec NC-GYM-CARD-RULES-LIMIT-041
    k23_the_place_in_the_stream_and_not_the_timestamp_decides_the_cycle, "K23", 16;
    // @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-041
    k24_two_cycle_closes_in_one_step, "K24", 23;
    // @spec NC-GYM-CARD-RULES-LIMIT-039
    k25_each_account_has_its_own_cycle, "K25", 32;
    // @spec NC-GYM-CARD-RULES-LIMIT-039
    k26_an_account_that_is_not_open_is_not_reset, "K26", 32;
    // @spec NC-GYM-CARD-RULES-LIMIT-039
    k27_after_the_last_close_the_count_runs_to_the_end_of_the_range, "K27", 8;
    // @spec NC-GYM-CARD-RULES-LIMIT-007, NC-GYM-CARD-RULES-LIMIT-008, NC-GYM-CARD-RULES-LIMIT-009, NC-GYM-CARD-RULES-LIMIT-010
    k28_records_that_are_refused, "K28", 14;
    // @spec NC-GYM-CARD-RULES-LIMIT-004, NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-ENGINE-OPS-075
    k29_at_version_4_the_kind_is_unknown, "K29", 15;
    // @spec NC-GYM-CARD-RULES-LIMIT-042
    k30_an_expiry_gives_no_place_back, "K30", 30;
    // @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-040
    k31_a_request_is_overtaken_across_the_cycle_close, "K31", 24;
    // @spec NC-GYM-CARD-RULES-LIMIT-010
    k32_a_limit_may_be_set_on_the_day_before_the_range, "K32", 22;
    // @spec NC-GYM-CARD-RULES-LIMIT-012, NC-GYM-CARD-RULES-LIMIT-023
    k33_request_numbers_above_255, "K33", 47;
}

#[test]
fn every_example_of_the_page_with_a_limit_is_run() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/intent/gym/card-year/rules/mid-year-rule-examples.md");
    let page = std::fs::read_to_string(page).unwrap();
    let on_the_page: Vec<&str> = page.lines().filter_map(|l| l.strip_prefix("## K")?.split_once(':').map(|(n, _)| n)).collect();
    assert_eq!(on_the_page, NAMES.iter().map(|n| &n[1..]).collect::<Vec<_>>());
}
