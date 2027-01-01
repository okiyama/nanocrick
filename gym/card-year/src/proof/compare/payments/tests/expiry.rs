// lane: proof-compare
//! The worked examples of `approval-life-examples.md` (`proof-design.md` §9.5). Streams and values are held to the page,
//! which the tests read again, and both programs to the values.

use super::super::expiry::{expiry_cases, expiry_stream};
use super::super::worked::{value_failures, WorkedCase};
use super::*;
use crate::wire::{parse_date, RunParams};
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub(super) const EXPIRY_IDS: [&str; 33] = [
    "L1", "L2", "L3", "L4", "L5", "L6", "L7", "L8", "L9", "L10", "L11", "L12", "L13", "L14", "L15", "L16", "L17", "L18", "L19", "L20", "L21", "L22", "L23",
    "L24", "L25", "L26", "L27", "L28", "L29", "L30", "L31", "L32", "X1",
];

fn made() -> &'static [WorkedCase] {
    static MADE: OnceLock<Vec<WorkedCase>> = OnceLock::new();
    MADE.get_or_init(expiry_cases)
}

fn example(id: &str) -> &'static WorkedCase {
    made().iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no case {id}"))
}

fn checkpoints(stream: &EdgeStream) -> Vec<(u64, u64)> {
    stream.records.iter().filter(|r| r.status_flag == CHECKPOINT).map(|r| (r.sequence_id, r.timestamp_ns)).collect()
}

/// The CHECKPOINTs in the stream of an example.
pub(super) fn savepoints(id: &str) -> Option<usize> {
    made().iter().find(|c| c.id == id).map(|case| checkpoints(&case.stream).len())
}

// ---- the page ----

const PAGE: &str = include_str!("../../../../../../../docs/intent/gym/card-year/rules/approval-life-examples.md");

/// An example as the page has it.
struct Told {
    id: &'static str,
    /// The line "Run".
    run: &'static str,
    text: &'static str,
    first_day: u64,
    days: u64,
}

fn told() -> Vec<Told> {
    let sections = PAGE.split("\n## ").skip(1).map(|section| section.split_once(": ").expect("a heading"));
    let of = |(id, text): (&'static str, &'static str)| {
        let run = text.lines().find_map(|l| l.strip_prefix("Run: "))?;
        let value = |name, usual| parameter(run, name).unwrap_or(usual);
        Some(Told { id, run, text, first_day: value("START_DAY", 21_184), days: value("DAYS", 31) })
    };
    sections.filter_map(of).collect()
}

fn on_the_page(id: &str) -> Told {
    told().into_iter().find(|t| t.id == id).unwrap_or_else(|| panic!("the page has no {id}"))
}

fn parameter(run: &str, name: &str) -> Option<u64> {
    let (_, rest) = run.split_once(&format!("`{name} = "))?;
    Some(cents(rest.split('`').next()?) as u64)
}

/// The number a text begins with.
fn cents(text: &str) -> i64 {
    let digits: String = text.chars().take_while(|c| c.is_ascii_digit() || ",−".contains(*c)).filter(|c| *c != ',').map(|c| if c == '−' { '-' } else { c }).collect();
    digits.parse().unwrap_or_else(|_| panic!("no number: {text:?}"))
}

impl Told {
    /// `9 Jan 00:30`, in the year that lies in the range or on the day before it.
    fn instant(&self, text: &str) -> u64 {
        let words: Vec<&str> = text.split_whitespace().collect();
        let (years, clock) = match words[..] {
            [_, _, year, clock] => (vec![year], clock),
            [_, _, clock] => (vec!["2028", "2029"], clock),
            _ => panic!("no time: {text:?}"),
        };
        let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].iter().position(|m| *m == words[1]).expect("a month") + 1;
        let day = years.iter().map(|year| u64::from(parse_date(&format!("{year}-{month:02}-{:02}", cents(words[0]))).expect("a date")));
        let day = day.clone().find(|day| (self.first_day - 1..=self.first_day + self.days).contains(day)).unwrap_or_else(|| panic!("{}: {text:?} lies outside", self.id));
        let (hour, minute) = clock.split_once(':').expect("a clock");
        day * DAY + (cents(hour) * 60 + cents(minute)) as u64 * (HOUR / 60)
    }
    /// The rows of the table whose head begins with these words.
    fn table(&self, head: &str) -> Vec<Vec<&'static str>> {
        let (_, rest) = self.text.split_once(&format!("| {head}")).unwrap_or_else(|| panic!("{} has no table {head:?}", self.id));
        let rows = rest.lines().skip(2).take_while(|l| l.starts_with('|'));
        rows.map(|l| l.trim_matches('|').split('|').map(str::trim).collect()).collect()
    }
    /// The TICKs, each with its stamp, and whether a CHECKPOINT follows.
    fn ticks(&self) -> Vec<(u64, bool)> {
        let between = |a: &str, b: &str| self.run.split_once(a).and_then(|(_, rest)| rest.split_once(b)).map(|(text, _)| text);
        if let Some(only) = between("The only TICKs are those of ", ", each with a CHECKPOINT") {
            return only.replace(" and ", ", ").split(", ").map(|t| (self.instant(t), true)).collect();
        }
        let silent = between("No TICK after ", ".").and_then(|t| t.split_once(" and before ")).map(|(a, b)| (self.instant(a), self.instant(b)));
        let late = between("The TICK of ", " is stamped 0.9 seconds later").map(|t| self.instant(t));
        let noon = between("The TICK of ", " has a CHECKPOINT after it").map(|t| self.instant(t));
        let hours = (0..=self.days * 24).map(|h| self.first_day * DAY + h * HOUR).filter(|at| silent.is_none_or(|(a, b)| *at <= a || *at >= b));
        hours.map(|at| (if late == Some(at) { at + HOUR / 4_000 } else { at }, at % DAY == 0 || noon == Some(at))).collect()
    }
}

// ---- the streams ----

// @spec NC-GYM-CARD-PROOF-1207
#[test]
fn the_expiry_cases_are_those_of_the_page_and_x2_has_no_stream() {
    assert_eq!(made().iter().map(|c| c.id).collect::<Vec<_>>(), EXPIRY_IDS);
    assert_eq!(told().iter().map(|t| t.id).collect::<Vec<_>>(), EXPIRY_IDS);
    assert!(PAGE.contains("\n## X2: "));
}

// @spec NC-GYM-CARD-PROOF-1207, NC-GYM-CARD-PROOF-1208
#[test]
fn every_expiry_case_is_the_stream_the_page_describes() {
    for t in told() {
        let (id, stream) = (t.id, &example(t.id).stream);
        assert_eq!(expiry_stream(id).as_ref(), Some(stream), "{id}");
        let version = parameter(t.run, "R").unwrap();
        let term = if version == 4 { parameter(t.run, "HOLD_DAYS").unwrap_or(7) } else { 0 };
        assert_eq!((u64::from(stream.start_day), u64::from(stream.days)), (t.first_day, t.days), "{id}");
        assert_eq!((u64::from(stream.rules_version), u64::from(stream.hold_days)), (version, term), "{id}");
        assert_eq!((version == 3, id == "L21"), (id == "L21", id == "L21"));
        assert_eq!((stream.accounts, stream.approvals, stream.issuers, stream.late_fees, stream.period_s), (2, 4, 4, [3_000, 4_100], 3_600), "{id}");
        assert!(stream.records.iter().all(is_sealed), "{id}");

        // The control records, by time; a CHECKPOINT directly behind its TICK, numbered from 1.
        let ticks = t.ticks();
        let mut required: Vec<(u8, u64, u64)> = vec![];
        let mut barriers = 0;
        for (n, (at, barrier)) in (1..).zip(ticks) {
            required.push((TICK, n, at));
            if barrier {
                barriers += 1;
                required.push((CHECKPOINT, barriers, at));
            }
        }
        let control: Vec<_> = stream.records.iter().filter(|r| r.status_flag != END && is_control(r)).map(|r| (r.status_flag, r.sequence_id, r.timestamp_ns)).collect();
        assert_eq!(control, required, "{id}");
        assert_eq!(stream.records.iter().filter(|r| r.status_flag == END).count(), 1, "{id}");
        assert_eq!(stream.records.last().map(|r| r.status_flag), Some(END), "{id}");

        // Every other record in the order of the stream: time, kind, slot, amount, the first eight bytes of the payload, byte 16.
        let cycle_day = t.run.split_once("cycle day ").map_or(28, |(_, d)| cents(d) as u8);
        let opened = t.first_day * DAY - HOUR;
        let mut required: Vec<(u64, u16, u32, i64, Vec<u8>, u8)> = vec![(opened, 1, 1, 50_000, vec![cycle_day, 0, 0, 0, 0, 0, 0, 0], 0)];
        let first_approval = 5 + 2 * (stream.constants(1).unwrap().slot_count() as u32 / 2 - 6);
        for row in t.table("Record at |") {
            let (at, what) = (t.instant(row[0]), row[1]);
            let (kinds, rest) = what.split_once(": slot ").unwrap();
            let (slot, amount) = rest.split_once(", ").unwrap();
            let (slot, amount) = (cents(slot) as u32, cents(amount));
            assert!((first_approval..first_approval + 4).contains(&slot), "{id}: {what}");
            let slots = [1u32.to_le_bytes(), slot.to_le_bytes()].concat();
            let mut add = |kind, domain, byte| required.push((at, kind, domain, amount, slots.clone(), byte));
            match kinds {
                "`AUTH_DECIDE`, then `AUTH_RECORD`" => {
                    add(2, 1, 0);
                    add(3, slot, 0);
                }
                "`AUTH_DECIDE` alone" => add(2, 1, 0),
                "`AUTH_RECORD` alone" => add(3, slot, 0),
                "`CLEARING`" => add(4, slot, 0),
                "`CLEARING` with `category_code` 6" => add(6, slot, 0),
                "`CLEARING` with payload byte 16 set to 1" => add(4, slot, 1),
                other => panic!("{id}: {other}"),
            }
        }
        let data = stream.records.iter().filter(|r| !is_control(r));
        let found: Vec<_> = data
            .map(|r| {
                let decide = r.category_code == 2;
                assert!(!decide || number(&r.payload[14..16]) == 1, "{id}: every request goes to issuer 1");
                let byte = if decide { 0 } else { r.payload[16] };
                (r.timestamp_ns, r.category_code, r.domain_id, r.primary_value, r.payload[..8].to_vec(), byte)
            })
            .collect();
        assert_eq!(found, required, "{id}");

        // Behind every control record of its time or before, and before the next.
        let mut latest = 0;
        for record in &stream.records {
            assert!(record.timestamp_ns >= latest || record.status_flag == END, "{id}: the record of {} stands behind {latest}", record.timestamp_ns);
            latest = record.timestamp_ns;
        }
        for pair in stream.records.windows(2).filter(|p| !is_control(&p[0]) && is_control(&p[1])) {
            assert!(pair[1].timestamp_ns > pair[0].timestamp_ns, "{id}: a record before the control record of its instant");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1208
#[test]
fn an_expiry_stream_is_written_with_its_term_and_the_start_checks_accept_it() {
    for (id, version, term) in [("L1", 4, Some(7)), ("L20", 4, Some(1)), ("L21", 3, None), ("L22", 4, Some(7)), ("L30", 4, Some(3_660)), ("L31", 4, Some(7)), ("X1", 4, Some(7))] {
        let dir = scratch(&format!("expiry-{id}"));
        let manifest = example(id).stream.write(&dir, &id.to_ascii_lowercase()).unwrap();
        assert_eq!((manifest.kind(), manifest.rules_version()), (Kind::Edited, version), "{id}");
        let holds = manifest.params.rules.holds();
        assert_eq!(holds.map(|h| (h.hold_days, h.uncleared_permille)), term.map(|t| (t, 0)), "{id}");
        // A manifest is refused whose clearings can come later than the end of the term.
        assert!(term.is_none_or(|t| manifest.params.clearing_lag_weights.len() <= t as usize), "{id}");
        assert_eq!(manifest.records.checkpoint, savepoints(id).unwrap() as u64, "{id}");
        assert_eq!(crate::run::check_inputs(&dir, &crate::run::Options::default()).unwrap(), manifest, "{id}");
    }
}

// ---- the values ----

const COLUMNS: [&str; 11] =
    ["state", "response", "hold", "posted", "flags", "settled_s", "posted_balance", "confirmed_holds", "cycle_purchases", "cycle_purchase_count", "open_to_buy"];

/// What the page states of an example.
#[derive(Default)]
struct Page {
    /// The values an image shows, by epoch, slot and field.
    shown: BTreeMap<(u64, u32, &'static str), i64>,
    /// The values in the tables and lines of the page: cells of rows, fields of statements, `recon_breaks`.
    cells: usize,
    /// The cells no image shows: the TICK's slot and field with the value that stood there before the barrier.
    overtaken: Vec<(&'static str, u32, &'static str, i64)>,
    /// The cells of rows that another row of the same barrier states as well.
    repeated: usize,
}

fn page(t: &Told) -> Page {
    let barriers = checkpoints(&example(t.id).stream);
    let mut page = Page::default();
    let mut cells: Vec<(u64, u64, u32, &'static str, i64, &'static str)> = vec![];
    for row in t.table("After the TICK |") {
        let at = t.instant(row[0]);
        let barrier = barriers.iter().find(|(_, stamp)| *stamp >= at).expect("a barrier").0;
        assert_eq!(row.len(), 2 + COLUMNS.len(), "{}", t.id);
        for (column, (field, cell)) in COLUMNS.into_iter().zip(&row[2..]).enumerate() {
            let slot = if column < 6 { cents(row[1]) as u32 } else if column < 10 { 3 } else { 1 };
            cells.push((barrier, at, slot, field, cents(cell), row[0]));
        }
    }
    page.cells = cells.len();
    // Of the rows before one barrier the one of the latest TICK says what the image has.
    for &(barrier, at, slot, field, value, tick) in &cells {
        let latest = cells.iter().filter(|c| (c.0, c.2, c.3) == (barrier, slot, field)).max_by_key(|c| c.1).unwrap();
        if latest.1 == at {
            assert_eq!(latest.4, value, "{}: two rows of one TICK disagree on {field}", t.id);
            page.shown.insert((barrier, slot, field), value);
        } else if latest.4 != value {
            page.overtaken.push((tick, slot, field, value));
        }
    }
    page.repeated = page.cells - page.overtaken.len() - page.shown.len();
    for line in t.text.lines().filter(|l| l.starts_with("`statement(0, ")) {
        let (slot, fields) = line.split_once(", slot ").and_then(|(_, rest)| rest.split_once(": ")).expect("a statement");
        let fields: Vec<(&str, i64)> = fields.split("`, `").flat_map(|f| f.split(", `")).map(|f| f.trim_matches('`').split_once("` ").expect("a field")).map(|(name, value)| (name, cents(value))).collect();
        assert_eq!(fields.len(), 11, "{}", t.id);
        let cut = fields.iter().find(|f| f.0 == "cut_day").unwrap().1 as u64;
        page.cells += fields.len();
        for (field, value) in fields {
            let from_the_cut = barriers.iter().filter(|(_, stamp)| stamp / DAY >= cut);
            page.shown.extend(from_the_cut.map(|(epoch, _)| ((*epoch, slot.parse().unwrap(), field), value)));
        }
    }
    let breaks = t.text.split_once("`WORLD.recon_breaks` is ").map_or(0, |(_, rest)| cents(rest));
    page.cells += 1;
    page.shown.insert((barriers.last().unwrap().0, 0, "recon_breaks"), breaks);
    page
}

/// What the sentences state beyond the tables: example, the words, slot, field, the days of the barriers, value.
fn sentences() -> Vec<(&'static str, &'static str, u32, &'static str, [&'static str; 2], i64)> {
    let kept = "the hold is kept to the end of the run";
    let first = "charges a first fee, 3,000 capped at 2,500";
    let repeat = "the repeat fee of 28 February, 4,100, is capped at it";
    vec![
        ("L21", kept, 7, "state", ["2 Jan 00:00", "1 Feb 00:00"], 1),
        ("L21", kept, 7, "hold", ["2 Jan 00:00", "1 Feb 00:00"], 30_000),
        ("L28", "finds the minimum of 28 January missed", 3, "past_due", ["29 Jan 00:00", "29 Jan 00:00"], 1),
        ("L28", first, 3, "cycle_late_fee", ["29 Jan 00:00", "29 Jan 00:00"], 2_500),
        ("L28", "That is missed too", 3, "past_due", ["29 Feb 00:00", "29 Feb 00:00"], 1),
        ("L28", repeat, 3, "cycle_late_fee", ["29 Feb 00:00", "29 Feb 00:00"], 2_825),
    ]
}

// @spec NC-GYM-CARD-PROOF-1209
#[test]
fn the_expiry_cases_hold_every_value_the_page_states_of_a_barrier_and_no_other() {
    for t in told() {
        let mut required = page(&t).shown;
        for (_, words, slot, field, [from, to], value) in sentences().into_iter().filter(|s| s.0 == t.id) {
            assert!(t.text.contains(words), "{}: {words}", t.id);
            let days = t.instant(from)..=t.instant(to);
            for (epoch, _) in checkpoints(&example(t.id).stream).into_iter().filter(|(_, stamp)| days.contains(stamp)) {
                let before = required.insert((epoch, slot, field), value);
                assert!(before.is_none_or(|before| before == value), "{}, epoch {epoch}: {field}", t.id);
            }
        }
        let held: BTreeMap<_, _> = example(t.id).stated.iter().map(|s| ((s.epoch_id, s.slot, s.field), s.value)).collect();
        assert_eq!(held.len(), example(t.id).stated.len(), "{}: a value held twice", t.id);
        assert_eq!(held, required, "{}", t.id);
    }
}

/// Of each example: the values in its tables and lines; those of them that no barrier shows; those that another row of the
/// same barrier states as well; and the values asked for, each counted at every barrier.
const COUNTS: [(&str, [usize; 4]); 33] = [
    ("L1", [34, 0, 0, 34]),
    ("L2", [45, 5, 6, 34]),
    ("L3", [34, 0, 0, 34]),
    ("L4", [23, 8, 3, 12]),
    ("L5", [23, 0, 0, 23]),
    ("L6", [23, 0, 0, 23]),
    ("L7", [12, 0, 0, 12]),
    ("L8", [12, 0, 0, 12]),
    ("L9", [23, 8, 3, 12]),
    ("L10", [23, 5, 6, 12]),
    ("L11", [67, 0, 20, 47]),
    ("L12", [45, 0, 10, 35]),
    ("L13", [45, 0, 0, 45]),
    ("L14", [34, 0, 0, 34]),
    ("L15", [34, 0, 0, 34]),
    ("L16", [23, 0, 0, 276]),
    ("L17", [23, 0, 0, 56]),
    ("L18", [34, 0, 0, 34]),
    ("L19", [34, 0, 0, 34]),
    ("L20", [23, 0, 0, 23]),
    ("L21", [23, 0, 0, 81]),
    ("L22", [23, 0, 0, 23]),
    ("L23", [45, 0, 0, 45]),
    ("L24", [23, 0, 0, 23]),
    ("L25", [67, 24, 14, 29]),
    ("L26", [78, 0, 15, 63]),
    ("L27", [34, 0, 16, 18]),
    ("L28", [78, 0, 0, 951]),
    ("L29", [23, 0, 0, 23]),
    ("L30", [34, 0, 0, 34]),
    ("L31", [67, 10, 22, 35]),
    ("L32", [78, 0, 10, 68]),
    ("X1", [12, 0, 0, 12]),
];

// @spec NC-GYM-CARD-PROOF-1209
#[test]
fn each_example_has_as_many_stated_values_as_the_page() {
    let mut found = vec![];
    for t in told() {
        let page = page(&t);
        found.push((t.id, [page.cells, page.overtaken.len(), page.repeated, example(t.id).stated.len()]));
        page.overtaken.iter().for_each(|(tick, slot, field, value)| println!("{}, after the TICK of {tick}, slot {slot}, {field} {value}: changed before the barrier", t.id));
    }
    let sum = |n: usize| found.iter().map(|(_, counts)| counts[n]).sum::<usize>();
    println!("{found:?}");
    println!("{} values, {} between barriers, {} repeated, {} asked for at their barriers", sum(0), sum(1), sum(2), sum(3));
    assert_eq!(found, COUNTS);
}

/// Offset and width of a field of a slot of the examples, from the layouts of the rules.
fn bytes_of(stream: &EdgeStream, slot: u32, field: &str) -> (usize, usize) {
    let first_approval = 5 + 2 * (stream.constants(1).unwrap().slot_count() as u32 / 2 - 6);
    let (offset, width) = match (slot, field) {
        (0, "recon_breaks") => (28, 4),
        (1, "open_to_buy") => (8, 8),
        (3, "posted_balance") => (0, 8),
        (3, "confirmed_holds") => (8, 8),
        (3, "cycle_purchases") => (16, 8),
        (3, "cycle_purchase_count") => (26, 2),
        (3, "past_due") => (56, 1),
        (3, "cycle_late_fee") => (58, 2),
        (s, _) if s < 5 => panic!("slot {slot}, {field}"),
        (s, "state") if s >= first_approval => (48, 1),
        (s, "response") if s >= first_approval => (49, 1),
        (s, "flags") if s >= first_approval => (50, 1),
        (s, "hold") if s >= first_approval => (52, 4),
        (s, "posted") if s >= first_approval => (56, 4),
        (s, "settled_s") if s >= first_approval => (60, 4),
        (s, _) if s >= first_approval => panic!("slot {slot}, {field}"),
        (_, "previous_balance") => (0, 8),
        (_, "purchases") => (8, 8),
        (_, "new_balance") => (16, 8),
        (_, "closing_day") => (24, 4),
        (_, "cut_day") => (28, 4),
        (_, "due_day") => (32, 4),
        (_, "purchase_count") => (36, 2),
        (_, "flags") => (41, 1),
        (_, "late_fee") => (42, 2),
        (_, "minimum_due") => (44, 4),
        (_, "payments") => (48, 8),
        _ => panic!("slot {slot} has no field {field} that an example states"),
    };
    (slot as usize * 64 + offset, width)
}

// The oracle by itself; the pipeline by itself is held to the values by the suite over the program a user runs.
// @spec NC-GYM-CARD-PROOF-1210
#[test]
fn the_oracle_gives_every_value_stated_for_every_expiry_case() {
    assert_eq!(made().len(), 33);
    for case in made() {
        let outputs = oracle(&case.stream);
        for s in &case.stated {
            let (at, width) = bytes_of(&case.stream, s.slot, s.field);
            assert_eq!(number(&outputs.tables[&s.epoch_id][at..][..width]), s.value, "{}, epoch {}, slot {}, {}", case.id, s.epoch_id, s.slot, s.field);
        }
        assert_eq!(value_failures(case, "oracle", &outputs), Vec::<String>::new());
        assert_eq!(outputs.dlq.len(), if case.id == "X1" { 256 } else { 0 }, "{}", case.id);
    }
}

// @spec NC-GYM-CARD-PROOF-1211
#[test]
fn each_stated_value_changed_by_one_in_either_program_is_a_failure_that_names_it() {
    let mut changed = 0;
    for case in made() {
        for program in ["pipeline", "oracle"] {
            let mut outputs = oracle(&case.stream);
            assert_eq!(value_failures(case, program, &outputs), Vec::<String>::new());
            for s in &case.stated {
                let (at, _) = bytes_of(&case.stream, s.slot, s.field);
                let turn = |outputs: &mut Outputs| outputs.tables.get_mut(&s.epoch_id).unwrap()[at] ^= 1;
                turn(&mut outputs);
                let required = format!("{program}: {}, epoch {}, slot {}, {}: required {}, found {}", case.id, s.epoch_id, s.slot, s.field, s.value, s.value ^ 1);
                assert_eq!(value_failures(case, program, &outputs), [required]);
                turn(&mut outputs);
                changed += 1;
            }
            outputs.tables.pop_last();
            assert!(!value_failures(case, program, &outputs).is_empty(), "{}: a barrier that is not there holds no value", case.id);
        }
    }
    assert_eq!(changed, 2 * COUNTS.iter().map(|(_, counts)| counts[3]).sum::<usize>());
}

/// The step of noon closes 8 January, whose end is second 777,600, and is itself second 820,800.
// @spec NC-GYM-CARD-PROOF-1236
#[test]
fn l31_requires_of_each_program_both_holds_ended_with_the_second_of_the_step_at_noon() {
    let case = example("L31");
    let noon = u64::from(parse_date("2028-01-09").unwrap()) * DAY + 12 * HOUR;
    let epoch = checkpoints(&case.stream).into_iter().find(|c| c.1 == noon).expect("a barrier at noon").0;
    for program in ["pipeline", "oracle"] {
        for slot in [7, 8] {
            for (field, value, wrong) in [("state", 4, 1), ("settled_s", 820_800, 777_600)] {
                let mut outputs = oracle(&case.stream);
                let (at, width) = bytes_of(&case.stream, slot, field);
                outputs.tables.get_mut(&epoch).unwrap()[at..][..width].copy_from_slice(&i64::to_le_bytes(wrong)[..width]);
                let required = format!("{program}: L31, epoch {epoch}, slot {slot}, {field}: required {value}, found {wrong}");
                assert_eq!(value_failures(case, program, &outputs), [required]);
            }
        }
    }
}

// ---- the run parameters of X2 ----

// @spec NC-GYM-CARD-PROOF-1212
#[test]
fn both_programs_accept_and_refuse_the_run_parameters_of_x2() {
    let (_, x2) = PAGE.split_once("\n## X2: ").unwrap();
    let rows: Vec<Vec<&str>> = x2.lines().filter(|l| l.starts_with('|')).skip(2).map(|l| l.trim_matches('|').split('|').map(str::trim).collect()).collect();
    let listed: Vec<(u32, u32, bool)> = rows.iter().map(|row| (cents(row[0]) as u32, cents(row[1]) as u32, row[2].starts_with("accepted"))).collect();
    assert!(rows.iter().all(|row| row[2].starts_with("accepted") || row[2] == "refused"));
    assert_eq!(listed, [(4, 0, false), (4, 1, true), (4, 3_660, true), (4, 3_661, false), (3, 0, true), (1, 3_661, true), (6, 7, false)]);
    for (rules_version, hold_days, accepted) in listed {
        let (accounts, start_day, days, approvals, issuers, run_tag, late_fee_first, late_fee_repeat) = (2, 21_184, 31, 4, 4, 1, 3_000, 4_100);
        let pipeline = RunConstants::new(&RunParams { accounts, start_day, days, approvals, issuers, rules_version, run_tag, late_fee_first, late_fee_repeat, hold_days });
        let oracle = Model::new(&Params { accounts, start_day, days, approvals, issuers, rules_version, run_tag, late_fee_first, late_fee_repeat, hold_days });
        assert_eq!((pipeline.is_ok(), oracle.is_ok()), (accepted, accepted), "R {rules_version}, HOLD_DAYS {hold_days}");
    }
}

// ---- the cases in the suite ----

/// `recon_breaks` at the last barrier, which every example states.
fn miss(o: &mut Outputs) {
    o.tables.last_entry().unwrap().get_mut()[28] ^= 1;
}

// @spec NC-GYM-CARD-PROOF-1209, NC-GYM-CARD-PROOF-1210
#[test]
fn each_program_is_held_to_the_expiry_cases_by_itself() {
    for id in EXPIRY_IDS {
        // The run that is resumed agrees with the damaged one.
        let missed = Twin { pipeline: |_, ran| miss(&mut ran.outputs), resumed: |_, r| miss(&mut r.outputs), ..SOUND };
        assert_eq!(failures(id, &missed), [assertion::EXPIRY_PIPELINE], "{id}");
        assert_eq!(failures(id, &Twin { oracle: |_, o| miss(o), ..SOUND }), [assertion::EXPIRY_ORACLE], "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-1208
#[test]
fn a_run_that_differs_from_the_oracle_fails_its_expiry_case() {
    let differs = Twin { pipeline: |_, ran| ran.comparison.difference = Some(super::super::super::Difference::StateRoot { epoch_id: 2 }), ..SOUND };
    let fewer = Twin { pipeline: |_, ran| ran.comparison.compared.retain(|epoch_id| *epoch_id != 2), ..SOUND };
    let sinks = Twin { pipeline: |_, ran| ran.comparison.sinks_whole = Some(false), ..SOUND };
    for id in EXPIRY_IDS.into_iter().chain(["L1-versions-3-4", "F0-versions-3-4"]) {
        for damaged in [&differs, &fewer, &sinks] {
            assert_eq!(failures(id, damaged), [super::super::super::AGREES], "{id}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1204
#[test]
fn a_violated_invariant_or_a_barrier_that_was_not_judged_fails_an_expiry_case() {
    let violated = Twin { pipeline: |_, ran| ran.violations.push("V18: epoch 9".into()), ..SOUND };
    let unjudged = Twin { pipeline: |_, ran| ran.checked -= 1, ..SOUND };
    for id in EXPIRY_IDS {
        assert_eq!(failures(id, &violated), [assertion::EXPIRY_INVARIANTS], "{id}");
        assert_eq!(failures(id, &unjudged), [assertion::EXPIRY_INVARIANTS], "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-1207
#[test]
fn a_suite_that_ran_another_number_of_expiry_streams_fails() {
    let sound = attacked("all-expiry-streams", None, &SOUND);
    let count = &sound.assertions[assertion::EXPIRY_STREAMS];
    assert_eq!((count.evaluated, count.floor, count.failed), (1, 1, 0));
    let report = attacked("without-an-expiry-stream", None, &super::worked::Without("L21"));
    let count = &report.assertions[assertion::EXPIRY_STREAMS];
    assert_eq!((count.evaluated, count.failed), (1, 1));
    assert!(!report.passed() && report.failures.iter().any(|f| f.contains("required 33, found 32")), "{:?}", report.failures);
}

// @spec NC-GYM-CARD-PROOF-1213
#[test]
fn an_expiry_case_is_stopped_at_its_fifth_barrier_or_l30_at_its_second_and_must_go_on_as_the_uninterrupted_run() {
    // `Twin` requires the barrier of the stop.
    for id in EXPIRY_IDS {
        assert!(savepoints(id).unwrap() > if id == "L30" { 2 } else { 5 }, "{id}: something follows the stop");
        let damages: [(&str, fn(&str, &mut Resumed)); 6] = [
            ("the egress", |_, r| r.outputs.egress.extend([0; 128])),
            ("the dead letters", |_, r| r.outputs.dlq.extend([0; 128])),
            ("the digest", |_, r| r.digest.push('0')),
            ("the last barrier", |_, r| r.outputs.tables.last_entry().unwrap().get_mut()[64 + 8] ^= 1),
            ("a later barrier that is missing", |_, r| drop(r.outputs.tables.pop_last())),
            ("the image the stopping life left", |_, r| r.outputs.tables.first_entry().unwrap().get_mut()[64 + 8] ^= 1),
        ];
        for (what, resumed) in damages {
            assert_eq!(failures(id, &Twin { resumed, ..SOUND }), [assertion::EXPIRY_RESUMED], "{id}: {what}");
        }
    }
}

/// `card-year` stops L26 between the approval and the expiry.
// @spec NC-GYM-CARD-PROOF-1213
#[test]
fn the_stop_of_l26_is_the_one_the_page_describes() {
    let t = on_the_page("L26");
    assert!(t.run.contains("The process ends after the CHECKPOINT of 5 Jan 00:00"), "{}", t.run);
    assert_eq!(checkpoints(&example("L26").stream)[4], (5, t.instant("5 Jan 00:00")));
}

// ---- the rules versions 3 and 4 ----

const VERSIONS: [&str; 2] = ["L1-versions-3-4", "F0-versions-3-4"];

// @spec NC-GYM-CARD-PROOF-1214
#[test]
fn a_program_that_runs_a_stream_without_an_expiry_otherwise_at_version_4_fails_the_case_of_the_two_versions() {
    for id in VERSIONS {
        // `cycle_purchases` of LEDGER at the seventh barrier.
        fn change(o: &mut Outputs) {
            o.tables.get_mut(&7).unwrap()[3 * 64 + 16] ^= 1;
        }
        let of_4 = |name: &str| name.ends_with("-3-4-4");
        assert!(of_4(&format!("{id}-4")) && !of_4(&format!("{id}-3")));
        let pipeline = Twin { pipeline: |name, ran| if name.ends_with("-3-4-4") { change(&mut ran.outputs) }, ..SOUND };
        assert_eq!(failures(id, &pipeline), [assertion::VERSIONS_3_AND_4], "{id}");
        let egress = Twin { pipeline: |name, ran| if name.ends_with("-3-4-3") { ran.outputs.egress.clear() }, ..SOUND };
        assert_eq!(failures(id, &egress), [assertion::VERSIONS_3_AND_4], "{id}");
        let oracle = Twin { oracle: |stream, o| if stream.rules_version == 4 { change(o) }, ..SOUND };
        assert_eq!(failures(id, &oracle), [assertion::VERSIONS_3_AND_4], "{id}");
        // The tag may differ in the pipeline's tables alone.
        let tag = Twin { pipeline: |name, ran| if name.ends_with("-3-4-4") { ran.outputs.tables.values_mut().for_each(|t| t[0] ^= 1) }, ..SOUND };
        assert!(attacked(&format!("tag-{id}"), Some(id), &tag).passed(), "{id}");
        let tag = Twin { oracle: |stream, o| if stream.rules_version == 4 { o.tables.values_mut().for_each(|t| t[0] ^= 1) }, ..SOUND };
        assert_eq!(failures(id, &tag), [assertion::VERSIONS_3_AND_4], "{id}");
    }
}

/// The streams the two cases run, as the programs are given them.
pub(super) struct Seen(pub(super) Mutex<Vec<(String, EdgeStream)>>);

impl Programs for Seen {
    fn pipeline(&self, name: &str, stream: &EdgeStream) -> Result<Ran, ProofError> {
        self.0.lock().unwrap().push((name.to_owned(), stream.clone()));
        SOUND.pipeline(name, stream)
    }
    fn stopped(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Outputs, ProofError> {
        SOUND.stopped(name, stream, epoch_id)
    }
    fn resumed(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Resumed, ProofError> {
        SOUND.resumed(name, stream, epoch_id)
    }
    fn oracle(&self, stream: &EdgeStream) -> Result<Outputs, ProofError> {
        self.0.lock().unwrap().push(("oracle".to_owned(), stream.clone()));
        SOUND.oracle(stream)
    }
    fn oracle_with_tag(&self, stream: &EdgeStream, run_tag: u64) -> Result<Outputs, ProofError> {
        SOUND.oracle_with_tag(stream, run_tag)
    }
    fn model(&self, stream: &EdgeStream) -> Result<Box<dyn PaymentModel>, ProofError> {
        SOUND.model(stream)
    }
}

// @spec NC-GYM-CARD-PROOF-1214
#[test]
fn the_cases_of_the_two_versions_run_the_records_of_l1_and_of_f0_with_the_longest_term() {
    let records = [example("L1").stream.records.clone(), stream_of_f0().records];
    for (id, records) in VERSIONS.into_iter().zip(records) {
        let seen = Seen(Mutex::default());
        assert!(attacked(&format!("seen-{id}"), Some(id), &seen).passed(), "{id}");
        let seen = seen.0.into_inner().unwrap();
        assert!(seen.iter().all(|(_, stream)| stream.records == records), "{id}");
        let versions = |oracle: bool| seen.iter().filter(|(name, _)| (name == "oracle") == oracle).map(|(_, s)| s.rules_version).collect::<Vec<_>>();
        assert_eq!((versions(true), versions(false)), (vec![3, 4], vec![3, 4]), "{id}");
        assert!(seen.iter().filter(|(_, s)| s.rules_version == 4).all(|(_, s)| s.hold_days == 3_660), "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-1215
#[test]
fn a_hold_that_ends_fails_the_comparison_of_the_versions_3_and_4() {
    let l1 = &example("L1").stream;
    let [three, seven, longest] = [l1.at_version(3), l1.with_hold_days(7), l1.with_hold_days(3_660)];
    let programs: [(&str, fn(&EdgeStream) -> Outputs); 2] = [("pipeline", pipeline_with_tag_1), ("oracle", oracle)];
    for (program, run) in programs {
        assert_eq!(neighbouring_versions(program, &longest, &run(&three), &run(&longest)).unwrap(), None, "{program}");
        let found = neighbouring_versions(program, &seven, &run(&three), &run(&seven)).unwrap().expect("a difference");
        // The step of 9 January ends the hold.
        assert!(found.starts_with(&format!("{program}: rules version 3 against 4: epoch 9, slot 1, AUTH, ")), "{found}");
    }
}
