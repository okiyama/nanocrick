// lane: proof-compare
//! The worked examples of `mid-year-rule-examples.md` (`proof-design.md` §9.6). Streams and values are held to the page,
//! which the tests read again, and both programs to the values.

use super::super::limit::{count_failures, digest_failures, limit_cases, limit_stream, with_the_tag_of_the_page, LimitCase};
use super::super::worked::value_failures;
use super::worked::Without;
use super::*;
use crate::wire::record::limit_set;
use nanocrick::{OpCtx, Operator, StateTable, PASS};
use std::sync::OnceLock;

pub(super) const LIMIT_IDS: [&str; 42] = [
    "K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "K10", "K11", "K12", "K13", "K14", "K15", "K16", "K17", "K18", "K19", "K20", "K21", "K22", "K23", "K24",
    "K25", "K26", "K27", "K28", "K29", "K30", "K31", "K32", "K33", "Y1", "Y5", "Y6", "Y7", "Y8", "Y9", "Y12", "Y13", "Y16",
];

fn made() -> &'static [LimitCase] {
    static MADE: OnceLock<Vec<LimitCase>> = OnceLock::new();
    MADE.get_or_init(limit_cases)
}

fn example(id: &str) -> &'static LimitCase {
    made().iter().find(|c| c.worked.id == id).unwrap_or_else(|| panic!("no case {id}"))
}

fn checkpoints(stream: &EdgeStream) -> Vec<(u64, u64)> {
    stream.records.iter().filter(|r| r.status_flag == CHECKPOINT).map(|r| (r.sequence_id, r.timestamp_ns)).collect()
}

/// The CHECKPOINTs in the stream of an example.
pub(super) fn savepoints(id: &str) -> Option<usize> {
    made().iter().find(|c| c.worked.id == id).map(|case| checkpoints(&case.worked.stream).len())
}

// ---- the page ----

const PAGE: &str = include_str!("../../../../../../../docs/intent/gym/card-year/rules/mid-year-rule-examples.md");
const MINUTE: u64 = HOUR / 60;

/// An example as the page has it.
struct Told {
    id: &'static str,
    /// The line "Run".
    run: &'static str,
    text: &'static str,
}

type Cells = Vec<&'static str>;

fn told(id: &str) -> Told {
    let (_, text) = PAGE.split_once(&format!("\n## {id}: ")).unwrap_or_else(|| panic!("the page has no {id}"));
    let text = text.split("\n#").next().unwrap();
    let run = text.lines().find_map(|l| l.strip_prefix("Run: ")).unwrap_or_else(|| panic!("{id} has no line \"Run\""));
    Told { id: LIMIT_IDS.into_iter().find(|known| *known == id).unwrap(), run, text }
}

fn figure(text: &str) -> i64 {
    match text.strip_prefix("0x") {
        Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
        None => text.replace(',', "").replace('−', "-").parse().unwrap_or_else(|_| panic!("no number: {text:?}")),
    }
}

/// `9 Feb 00:30` or `10 Jan 23:59:59`, of 2028 but for 31 December.
fn instant(text: &str) -> u64 {
    let words: Vec<&str> = text.split(' ').collect();
    let first = match words[1] {
        "Dec" => "2027-12-01",
        "Jan" => "2028-01-01",
        "Feb" => "2028-02-01",
        "Mar" => "2028-03-01",
        other => panic!("{other}"),
    };
    let day = u64::from(crate::wire::parse_date(first).unwrap()) + figure(words[0]) as u64 - 1;
    let clock: Vec<u64> = words[2].split(':').map(|part| figure(part) as u64).collect();
    day * DAY + clock[0] * HOUR + clock[1] * MINUTE + clock.get(2).map_or(0, |s| s * MINUTE / 60)
}

impl Told {
    fn setting(&self, name: &str) -> Option<u32> {
        let (_, rest) = self.run.split_once(&format!("`{name} = "))?;
        Some(figure(rest.split('`').next()?) as u32)
    }
    fn days(&self) -> u32 {
        self.setting("DAYS").unwrap_or(60)
    }
    fn approvals(&self) -> u32 {
        self.setting("N").unwrap_or(32)
    }
    /// The tables, each with its head.
    fn tables(&self) -> Vec<Vec<Cells>> {
        let row = |l: &'static str| l.trim_matches('|').split('|').map(|cell| cell.trim().trim_matches('`')).collect::<Cells>();
        let blocks = self.text.split("\n\n").filter(|block| block.starts_with('|'));
        blocks.map(|block| block.lines().filter(|l| l.starts_with('|') && !l.starts_with("|---")).map(row).collect()).collect()
    }
    /// The rows of the first table: time and record. An example that has the records of Y1 has them with its own.
    fn records(&self) -> Vec<(&'static str, String)> {
        let cell = |l: &'static str| l.trim_matches('|').split('|').map(str::trim).collect::<Cells>();
        let (_, rest) = self.text.split_once("| Record at | Record | Outcome at intake |").unwrap();
        let mut own: Vec<(&str, String)> = rest.lines().skip(2).take_while(|l| l.starts_with('|')).map(cell).map(|c| (c[0], c[1].to_owned())).collect();
        if self.run.contains("The records of Y1") {
            let replaces = self.run.contains("in place of its own");
            assert!(replaces == (self.id == "Y13"));
            let of_y1 = told("Y1").records().into_iter().filter(|(at, _)| !(replaces && own.iter().any(|(time, _)| time == at))).collect::<Vec<_>>();
            own.extend(of_y1);
            own.sort_by_key(|(at, _)| instant(at));
        }
        own
    }
    /// The barriers: one at each 00:00 that has a TICK, and the CHECKPOINT the example names.
    fn barriers(&self) -> Vec<u64> {
        let mut barriers: Vec<u64> = self.ticks().into_iter().filter(|at| at % DAY == 0).collect();
        barriers.extend(self.records().iter().filter(|(_, what)| what == "`CHECKPOINT`").map(|(at, _)| instant(at)));
        barriers.sort_unstable();
        barriers
    }
    fn ticks(&self) -> Vec<u64> {
        let every = if self.run.contains("TICKs at 00:00 and 12:00 only") { 12 } else { 1 };
        let silent = self.run.split_once("No TICK after ").map(|(_, rest)| rest.trim_end_matches('.').split_once(" and before ").unwrap());
        let silent = silent.map(|(after, before)| (instant(after), instant(before)));
        let hours = (0..=u64::from(self.days()) * 24).step_by(every).map(|hour| FIRST * DAY + hour * HOUR);
        hours.filter(|at| silent.is_none_or(|(after, before)| *at <= after || *at >= before)).collect()
    }
    /// The numbers of egress records and dead letters.
    fn ends_with(&self) -> (u64, u64) {
        let line = self.text.lines().find_map(|l| l.strip_prefix("At the end: ")).unwrap();
        let counts: Vec<u64> = line.split(", ").map(|part| figure(part.split(' ').next().unwrap()) as u64).collect();
        assert!(counts.len() == 2 && line.contains(" egress record") && line.contains(" dead letter"), "{line}");
        (counts[0], counts[1])
    }
}

// ---- the streams ----

// @spec NC-GYM-CARD-PROOF-1281
#[test]
fn the_limit_cases_are_the_42_examples_of_the_page_with_records_of_their_own() {
    assert_eq!(made().iter().map(|c| c.worked.id).collect::<Vec<_>>(), LIMIT_IDS);
    // An example about a change that only says "The records of Y1." runs the stream of Y1; Y14, Y15 and Y17 are tables of runs.
    let of_the_page: Vec<&str> = PAGE.split("\n## ").skip(1).filter(|s| s.contains("| Record at |")).map(|s| s.split(':').next().unwrap()).collect();
    assert_eq!(of_the_page, LIMIT_IDS);
    assert_eq!(PAGE.matches("\n## ").count(), 33 + 17);
}

/// What a record of an example is, read from its bytes: time, kind, `domain_id`, amount, and the payload with the account
/// slot, the approval slot, merchant, category and issuer.
type Read = (u64, u16, u32, i64, i64, [i64; 5]);

fn read(record: &WireRecord) -> Read {
    let b = to_bytes(record);
    let p = &b[64..];
    let leg = [number(&p[0..4]), number(&p[4..8]), number(&p[8..12]), number(&p[12..14]), number(&p[14..16])];
    (record.timestamp_ns, record.category_code, record.domain_id, record.primary_value, record.secondary_value as i64, leg)
}

/// The records a phrase of the page stands for, by the slots the page gives for 2 accounts.
fn meant(t: &Told, at: u64, what: &str) -> Vec<Read> {
    let (what, account) = what.strip_suffix(", account 1").map_or((what, 0), |what| (what, 1u32));
    let cycles = if t.days() == 91 { 3 } else { 2 };
    let first_approval = 5 + 2 * cycles;
    let (auth, ledger) = (1 + account, 3 + account);
    let approval = |n: i64| first_approval + account * t.approvals() + n as u32;
    let leg = |kind, domain, n, amount, issuer: i64| (at, kind, domain, amount, 0, [i64::from(auth), i64::from(approval(n)), 77, 5_411, issuer]);
    let own_issuer = i64::from(1 + account);
    let both = |n, amount, issuer| vec![leg(2, auth, n, amount, issuer), leg(3, approval(n), n, amount, issuer)];
    let words: Vec<&str> = what.split(' ').map(|word| word.trim_end_matches(',')).collect();
    match words[..] {
        ["request", n, "of", x] => both(figure(n), figure(x), own_issuer),
        ["request", n, "of", x, "issuer", issuer] => both(figure(n), figure(x), figure(issuer)),
        ["requests", first, "to", last, "of", x] => (figure(first)..=figure(last)).flat_map(|n| both(n, figure(x), own_issuer)).collect(),
        ["leg", n, "of", x] => vec![leg(2, auth, figure(n), figure(x), own_issuer)],
        ["`CLEARING`", n, "of", x] => vec![leg(4, approval(figure(n)), figure(n), figure(x), own_issuer)],
        // Account slot and payment number.
        ["`PAYMENT`", n, "of", x] => vec![(at, 5, ledger, figure(x), 0, [i64::from(auth), figure(n), 0, 0, 0])],
        ["`LIMIT_SET`", x] => vec![(at, 6, auth, figure(x), 0, [0; 5])],
        ["`LIMIT_SET`", "2", "`domain_id`", slot] => vec![(at, 6, figure(slot) as u32, 2, 0, [0; 5])],
        ["`LIMIT_SET`", "2", "record", "byte", "64", "is", "1"] => vec![(at, 6, auth, 2, 0, [1, 0, 0, 0, 0])],
        ["`LIMIT_SET`", "2", "record", "byte", "127", "is", "1"] => vec![(at, 6, auth, 2, 0, [0; 5])],
        ["`LIMIT_SET`", "2", "record", "byte", "32", "is", "1"] => vec![(at, 6, auth, 2, 1, [0; 5])],
        ["`ACCOUNT_OPEN`", "account", "1", "limit", limit, "cycle", "day", day] => vec![(at, 1, 2, figure(limit), 0, [figure(day), 0, 0, 0, 0])],
        ["`CHECKPOINT`"] => vec![],
        _ => panic!("{}: {what}", t.id),
    }
}

// @spec NC-GYM-CARD-PROOF-1281
#[test]
fn every_limit_case_is_the_stream_the_page_describes() {
    for id in LIMIT_IDS {
        let (t, stream) = (told(id), &example(id).worked.stream);
        assert_eq!(limit_stream(id).as_ref(), Some(stream), "{id}");
        assert_eq!((stream.rules_version, stream.hold_days), (t.setting("R").unwrap(), t.setting("HOLD_DAYS").unwrap_or(7)), "{id}");
        assert_eq!(stream.rules_version == 4, id == "K29", "{id}");
        assert_eq!((u64::from(stream.start_day), stream.days, stream.approvals), (FIRST, t.days(), t.approvals()), "{id}");
        assert_eq!((stream.accounts, stream.issuers, stream.late_fees), (2, 4, [3_000, 4_100]), "{id}");
        assert!(stream.records.iter().all(|r| is_sealed(r) && (is_control(r) || r.sequence_id == 0)), "{id}");

        let ticks: Vec<u64> = stream.records.iter().filter(|r| r.status_flag == TICK).map(|r| r.timestamp_ns).collect();
        assert_eq!(ticks, t.ticks(), "{id}");
        assert_eq!(u64::from(stream.period_s) * (HOUR / 3_600), ticks[1] - ticks[0], "{id}");
        let barriers: Vec<(u64, u64)> = (1..).zip(t.barriers()).collect();
        assert_eq!(checkpoints(stream), barriers, "{id}");

        // The place of a record is the time the page gives; one request is stamped otherwise.
        let stamped = t.run.split_once("Request 0 is stamped ").map(|(_, at)| instant(at.trim_end_matches('.')));
        assert_eq!(stamped.is_some(), id == "K23");
        let rows = t.records();
        let opened = FIRST * DAY - HOUR;
        let mut required: Vec<(u64, Read)> = vec![(opened, (opened, 1, 1, 1_000_000, 0, [10, 0, 0, 0, 0]))];
        for (at, what) in &rows {
            let place = instant(at);
            let stamp = stamped.filter(|_| what.starts_with("request 0 ")).unwrap_or(place);
            required.extend(meant(&t, stamp, what).into_iter().map(|record| (place, record)));
        }
        required.sort_by_key(|(place, _)| *place);
        let data: Vec<Read> = stream.records.iter().filter(|r| !is_control(r)).map(read).collect();
        assert_eq!(data, required.iter().map(|(_, record)| *record).collect::<Vec<_>>(), "{id}");

        // Each behind every control record of the time of its place or before, and before the next.
        let mut places = required.iter();
        let mut latest = 0;
        let mut records = stream.records.iter().peekable();
        while let Some(record) = records.next() {
            if is_control(record) {
                latest = record.timestamp_ns;
                continue;
            }
            let (place, _) = places.next().unwrap();
            assert!(latest <= *place, "{id}: a record of {place} stands behind {latest}");
            let next = records.clone().find(|r| is_control(r)).unwrap();
            assert!(next.timestamp_ns > *place || next.status_flag == END, "{id}: a record of {place} stands before {}", next.timestamp_ns);
        }
        assert_eq!(stream.records.last().map(|r| (r.status_flag, r.timestamp_ns)), Some((END, (FIRST + u64::from(t.days())) * DAY)), "{id}");
        assert_eq!(stream.records.iter().filter(|r| r.status_flag == END).count(), 1, "{id}");
    }
    // "It has 308 records and 93 epochs."
    let z = &example("Y16").worked.stream;
    assert!(PAGE.contains("It has 308 records and 93 epochs."));
    assert_eq!((z.records.len(), checkpoints(z).len()), (308, 93));
}

// @spec NC-GYM-CARD-PROOF-1281
#[test]
fn the_malformed_limit_sets_of_k28_differ_from_a_good_one_in_the_one_byte_the_page_names() {
    let stream = &example("K28").worked.stream;
    let of_kind_6: Vec<[u8; 128]> = stream.records.iter().filter(|r| r.category_code == 6 && !is_control(r)).map(|r| *to_bytes(r)).collect();
    for (row, byte) in [(3, 64), (4, 127), (5, 32)] {
        assert_eq!(of_kind_6[row][byte], 1, "byte {byte}");
        let good = limit_set(0, instant(&format!("12 Jan 09:0{row}")), AUTH, 2);
        // Bytes 40 to 43 are the CRC.
        let differ: Vec<usize> = (0..128).filter(|i| !(40..44).contains(i) && to_bytes(&good)[*i] != of_kind_6[row][*i]).collect();
        assert_eq!(differ, [byte]);
    }
}

// ---- the manifest ----

/// F0 with fee amounts and a term that no default has.
fn at_version_5() -> EdgeStream {
    EdgeStream { late_fees: [2_000, 2_900], ..stream_of_f0() }.at_version(5).with_hold_days(9)
}

// @spec NC-GYM-CARD-PROOF-1208, NC-GYM-CARD-PROOF-1281
#[test]
fn a_stream_of_version_5_is_written_with_its_amounts_its_term_no_uncleared_purchases_and_the_default_limit_settings() {
    let stream = at_version_5();
    assert_eq!((stream.rules_version, stream.late_fees, stream.hold_days), (5, [2_000, 2_900], 9));
    let dir = scratch("version-5");
    let manifest = stream.write(&dir, "version-5").unwrap();
    assert_eq!((manifest.kind(), manifest.rules_version()), (Kind::Edited, 5));
    let text = std::fs::read_to_string(dir.join(files::MANIFEST)).unwrap();
    for (name, value) in [("late_fee_first", "2000"), ("late_fee_repeat", "2900"), ("hold_days", "9"), ("uncleared_permille", "0")] {
        let line = text.lines().find(|line| line.split_whitespace().next() == Some(name)).unwrap_or_else(|| panic!("no line {name}: {text}"));
        assert_eq!(line.split_whitespace().last(), Some(value), "{line}");
    }
    assert_eq!(manifest.params.rules.limits(), Some(&crate::world::LimitParams::default()));
    assert_eq!(crate::run::check_inputs(&dir, &crate::run::Options::default()).unwrap(), manifest);
}

// @spec NC-GYM-CARD-PROOF-1281
#[test]
fn every_limit_stream_is_written_with_the_term_of_its_example_and_the_start_checks_accept_it() {
    for id in LIMIT_IDS {
        let (t, dir) = (told(id), scratch(&format!("limit-{id}")));
        let manifest = example(id).worked.stream.write(&dir, &id.to_ascii_lowercase()).unwrap();
        let rules = &manifest.params.rules;
        assert_eq!((manifest.kind(), rules.version()), (Kind::Edited, t.setting("R").unwrap()), "{id}");
        assert_eq!(rules.holds().map(|h| (h.hold_days, h.uncleared_permille)), Some((t.setting("HOLD_DAYS").unwrap_or(7), 0)), "{id}");
        assert_eq!(rules.late_fees().map(|f| [f.late_fee_first, f.late_fee_repeat]), Some([3_000, 4_100]), "{id}");
        assert_eq!(rules.limits().is_some(), id != "K29", "{id}");
        assert!(rules.limits().is_none_or(|limits| *limits == crate::world::LimitParams::default()), "{id}");
        assert_eq!(manifest.records.checkpoint, t.barriers().len() as u64, "{id}");
        assert_eq!(crate::run::check_inputs(&dir, &crate::run::Options::default()).unwrap(), manifest, "{id}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

// ---- the values ----

/// What the page states of an example.
#[derive(Default)]
struct Page {
    /// The values an image shows, by epoch, slot and field; "Responses" as one value of each approval.
    shown: BTreeMap<(u64, u32, &'static str), i64>,
    /// The cells of the tables of slots; a cell of "Responses" is one.
    cells: usize,
    /// The cells another row before the same barrier takes the place of.
    replaced: usize,
    /// The cells whose value is gone at the barrier, as the sentence beside them in [`GONE`] says.
    gone: usize,
}

/// The values of a row that no image shows and no later row replaces, with what the page has behind it.
const GONE: [(&str, &str, &[&str]); 2] = [
    // Three requests later that morning.
    ("K19", "12 Jan 09:30", &["cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"]),
    // The payment waits in the window and is credited at 13:00: 7 February has `cycle_payments` 1,000.
    ("Y12", "3 Feb 12:05", &["payments_window", "cycle_payments", "posted_balance"]),
];

fn page(t: &Told) -> Page {
    let mut page = Page::default();
    let barriers = t.barriers();
    let epoch_of = |at: u64| barriers.iter().position(|barrier| *barrier >= at).expect("a barrier") as u64 + 1;
    let statements = 5..if t.days() == 91 { 11 } else { 9 };
    let mut cells: Vec<(u64, u64, u32, &'static str, &'static str, &'static str)> = vec![];
    for table in t.tables().into_iter().filter(|table| table[0][0] == "At") {
        for row in &table[1..] {
            let (at, slot) = (instant(row[0]), figure(row[1]) as u32);
            cells.extend(table[0].iter().zip(row).skip(2).filter(|(_, cell)| **cell != "—").map(|(field, cell)| (epoch_of(at), at, slot, *field, *cell, row[0])));
        }
    }
    page.cells = cells.len();
    for &(epoch, at, slot, field, cell, time) in &cells {
        if cells.iter().any(|c| (c.0, c.2, c.3) == (epoch, slot, field) && c.1 > at) {
            page.replaced += 1;
        } else if GONE.iter().any(|(id, row, fields)| (*id, *row) == (t.id, time) && fields.contains(&field)) {
            page.gone += 1;
        } else if field == "Responses" {
            let listed = cell.split(", ").flat_map(|part| {
                let (response, times) = part.split_once(" × ").unwrap_or((part, "1"));
                vec![figure(response); figure(times) as usize]
            });
            let first = statements.end + (slot - 1) * t.approvals();
            let all = listed.chain(std::iter::repeat(0)).take(t.approvals() as usize);
            for (approval, response) in (first..).zip(all) {
                // Another table may state the response of one request as well.
                let before = page.shown.insert((epoch, approval, "response"), response);
                assert!(before.is_none_or(|before| before == response), "{}, {time}: the response of slot {approval} twice", t.id);
            }
        } else {
            // A cut statement stays as it is.
            let last = if statements.contains(&slot) { barriers.len() as u64 } else { epoch };
            for epoch in epoch..=last {
                let before = page.shown.insert((epoch, slot, field), figure(cell));
                assert!(before.is_none_or(|before| before == figure(cell)), "{}, {time}: {field} of slot {slot} twice", t.id);
            }
        }
    }
    if t.id == "K24" {
        assert!(t.text.contains("Both statements have `cut_day` 21,226."));
        let from = epoch_of(instant("12 Feb 00:00"))..=barriers.len() as u64;
        page.shown.extend(from.flat_map(|epoch| [5, 6].map(|slot| ((epoch, slot, "cut_day"), 21_226))));
    }
    page
}

// @spec NC-GYM-CARD-PROOF-1284, NC-GYM-CARD-PROOF-1285
#[test]
fn the_limit_cases_hold_every_value_the_page_states_of_a_barrier_and_no_other() {
    for id in LIMIT_IDS {
        let (t, case) = (told(id), example(id));
        let held: BTreeMap<_, _> = case.worked.stated.iter().map(|s| ((s.epoch_id, s.slot, s.field), s.value)).collect();
        assert_eq!(held.len(), case.worked.stated.len(), "{id}: a value held twice");
        assert_eq!(held, page(&t).shown, "{id}");
        assert_eq!((case.egress, case.dead_letters), t.ends_with(), "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-1286
#[test]
fn the_limit_cases_y1_and_y16_hold_every_digest_of_the_page_and_no_other_case_has_one() {
    let hex = |hash: [u8; 32]| hash.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for id in LIMIT_IDS {
        let tables = told(id).tables();
        let rows = tables.iter().filter(|table| table[0] == ["Epoch", "SHA-256"]).flat_map(|table| &table[1..]);
        let required: Vec<(u64, String)> = rows.map(|row| (figure(row[0]) as u64, row[1].to_owned())).collect();
        assert_eq!(example(id).digests.iter().map(|(epoch, hash)| (*epoch, hex(*hash))).collect::<Vec<_>>(), required, "{id}");
        assert_eq!(required.len(), match id { "Y1" => 6, "Y16" => 7, _ => 0 }, "{id}");
    }
}

/// Of each example: the cells in its tables of slots; those another row before the same barrier takes the place of; those
/// whose value is gone at the barrier; and the values asked for, each approval and each barrier counted.
const COUNTS: [(&str, [usize; 4]); 42] = [
    ("K1", [39, 21, 0, 47]),
    ("K2", [15, 7, 0, 39]),
    ("K3", [22, 14, 0, 39]),
    ("K4", [15, 7, 0, 39]),
    ("K5", [29, 21, 0, 39]),
    ("K6", [22, 14, 0, 39]),
    ("K7", [15, 7, 0, 39]),
    ("K8", [15, 7, 0, 39]),
    ("K9", [15, 7, 0, 39]),
    ("K10", [15, 7, 0, 39]),
    ("K11", [25, 7, 0, 47]),
    ("K12", [15, 7, 0, 39]),
    ("K13", [8, 0, 0, 39]),
    ("K14", [16, 8, 0, 39]),
    ("K15", [16, 8, 0, 39]),
    ("K16", [8, 0, 0, 39]),
    ("K17", [23, 15, 0, 39]),
    ("K18", [16, 0, 0, 78]),
    ("K19", [15, 0, 6, 40]),
    ("K20", [18, 0, 0, 48]),
    ("K21", [24, 8, 0, 78]),
    ("K22", [16, 0, 0, 78]),
    ("K23", [16, 0, 0, 78]),
    ("K24", [23, 7, 0, 116]),
    ("K25", [32, 0, 0, 156]),
    ("K26", [32, 0, 0, 156]),
    ("K27", [8, 0, 0, 39]),
    ("K28", [14, 0, 0, 14]),
    ("K29", [15, 7, 0, 39]),
    ("K30", [30, 0, 0, 122]),
    ("K31", [24, 8, 0, 78]),
    ("K32", [22, 7, 0, 46]),
    ("K33", [47, 28, 0, 19]),
    ("Y1", [96, 0, 0, 972]),
    ("Y5", [20, 0, 0, 20]),
    ("Y6", [15, 5, 0, 10]),
    ("Y7", [8, 0, 0, 8]),
    ("Y8", [0, 0, 0, 0]),
    ("Y9", [34, 0, 0, 34]),
    ("Y12", [25, 10, 3, 12]),
    ("Y13", [12, 0, 0, 74]),
    ("Y16", [120, 0, 0, 368]),
];

// @spec NC-GYM-CARD-PROOF-1284, NC-GYM-CARD-PROOF-1285
#[test]
fn each_limit_example_has_as_many_stated_values_as_the_page() {
    let found = LIMIT_IDS.map(|id| {
        let page = page(&told(id));
        (id, [page.cells, page.replaced, page.gone, example(id).worked.stated.len()])
    });
    let sum = |n: usize| found.iter().map(|(_, counts)| counts[n]).sum::<usize>();
    println!("{found:?}\n{} cells, {} replaced, {} gone, {} asked for", sum(0), sum(1), sum(2), sum(3));
    assert_eq!(found, COUNTS);
}

/// Offset and width of a field of a slot of the examples, from the layouts of the rules.
fn bytes_of(stream: &EdgeStream, slot: u32, field: &str) -> (usize, usize) {
    let statements = 5..5 + 2 * if stream.days == 91 { 3 } else { 2 };
    let (offset, width) = match (slot, field) {
        (1 | 2, "window_next") => (4, 2),
        (1 | 2, "open_to_buy") => (8, 8),
        (1 | 2, "decision_log") => (16, 8),
        (1 | 2, "holds_window") => (28, 4),
        (1 | 2, "window_base") => (2, 2),
        (1 | 2, "request_limit") => (40, 2),
        (1 | 2, "cycle_requests") => (42, 2),
        (1 | 2, "limit_next") => (44, 2),
        (3 | 4, "posted_balance") => (0, 8),
        (3 | 4, "confirmed_holds") => (8, 8),
        (3 | 4, "cycle_purchases") => (16, 8),
        (3 | 4, "cycles_closed") => (24, 2),
        (3 | 4, "cycle_purchase_count") => (26, 2),
        (3 | 4, "payments_window") => (32, 6),
        (3 | 4, "payments_owed") => (37, 1),
        (3 | 4, "payment_next") => (38, 2),
        (3 | 4, "cycle_payments") => (48, 8),
        (3 | 4, "past_due") => (56, 1),
        (3 | 4, "cycle_late_fee") => (58, 2),
        (s, _) if s < 5 => panic!("slot {slot}, {field}"),
        (s, "previous_balance") if statements.contains(&s) => (0, 8),
        (s, "purchases") if statements.contains(&s) => (8, 8),
        (s, "new_balance") if statements.contains(&s) => (16, 8),
        (s, "closing_day") if statements.contains(&s) => (24, 4),
        (s, "cut_day") if statements.contains(&s) => (28, 4),
        (s, "due_day") if statements.contains(&s) => (32, 4),
        (s, "flags") if statements.contains(&s) => (41, 1),
        (s, "late_fee") if statements.contains(&s) => (42, 2),
        (s, "minimum_due") if statements.contains(&s) => (44, 4),
        (s, "payments") if statements.contains(&s) => (48, 8),
        (s, _) if statements.contains(&s) => panic!("slot {slot}, {field}"),
        (_, "legs") => (0, 1),
        (_, "state") => (48, 1),
        (_, "response") => (49, 1),
        (_, "flags") => (50, 1),
        (_, "hold") => (52, 4),
        (_, "posted") => (56, 4),
        (_, "settled_s") => (60, 4),
        _ => panic!("slot {slot} has no field {field} that an example states"),
    };
    (slot as usize * 64 + offset, width)
}

/// The value of a field in a table. The six bytes of the open window of LEDGER hold its payments in the bits 0 to 42 and
/// the owed numbers above them.
fn seen(table: &[u8], stream: &EdgeStream, s: &Stated) -> i64 {
    let (at, width) = bytes_of(stream, s.slot, s.field);
    let raw = number(&table[at..][..width]);
    match s.field {
        "payments_window" => raw & ((1 << 43) - 1),
        "payments_owed" => raw >> 3,
        _ => raw,
    }
}

/// The lowest bit of a field turned over in the outputs, which makes its value one more or one less.
fn turn(outputs: &mut Outputs, stream: &EdgeStream, s: &Stated) {
    let (at, _) = bytes_of(stream, s.slot, s.field);
    outputs.tables.get_mut(&s.epoch_id).unwrap()[at] ^= if s.field == "payments_owed" { 8 } else { 1 };
}

// The oracle by itself; the pipeline by itself is held to the values by the suite over the program a user runs.
// @spec NC-GYM-CARD-PROOF-1285, NC-GYM-CARD-PROOF-1286
#[test]
fn the_oracle_gives_every_value_number_and_digest_stated_for_every_limit_case() {
    assert_eq!(made().len(), 42);
    for case in made() {
        let (id, stream) = (case.worked.id, &case.worked.stream);
        let outputs = oracle(stream);
        for s in &case.worked.stated {
            assert_eq!(seen(&outputs.tables[&s.epoch_id], stream, s), s.value, "{id}, epoch {}, slot {}, {}", s.epoch_id, s.slot, s.field);
        }
        assert_eq!(value_failures(&case.worked, "oracle", &outputs), Vec::<String>::new());
        assert_eq!((outputs.egress.len() as u64 / 128, outputs.dlq.len() as u64 / 128), (case.egress, case.dead_letters), "{id}");
        assert_eq!(count_failures(case, "oracle", &outputs), Vec::<String>::new());
        assert_eq!(digest_failures(case, "oracle", &SOUND.oracle_with_tag(stream, 77).unwrap()), Vec::<String>::new());
        // The tag 1 is not the one of the page, and put in its place the tables are the same.
        assert_eq!(digest_failures(case, "oracle", &outputs).len(), case.digests.len(), "{id}");
        assert_eq!(digest_failures(case, "oracle", &with_the_tag_of_the_page(&outputs)), Vec::<String>::new());
    }
}

// @spec NC-GYM-CARD-PROOF-1294
#[test]
fn each_stated_value_of_a_limit_case_changed_by_one_in_either_program_is_a_failure_that_names_it() {
    let mut changed = 0;
    for case in made() {
        let (worked, stream) = (&case.worked, &case.worked.stream);
        for program in ["pipeline", "oracle"] {
            let mut outputs = oracle(stream);
            assert_eq!(value_failures(worked, program, &outputs), Vec::<String>::new());
            for s in &worked.stated {
                turn(&mut outputs, stream, s);
                let found = seen(&outputs.tables[&s.epoch_id], stream, s);
                assert_eq!((found - s.value).abs(), 1);
                let required = format!("{program}: {}, epoch {}, slot {}, {}: required {}, found {found}", worked.id, s.epoch_id, s.slot, s.field, s.value);
                assert_eq!(value_failures(worked, program, &outputs), [required]);
                turn(&mut outputs, stream, s);
                changed += 1;
            }
            // One record more or fewer in either sink.
            let sinks: [fn(&mut Outputs) -> &mut Vec<u8>; 2] = [|o| &mut o.egress, |o| &mut o.dlq];
            for sink in sinks {
                let sound = sink(&mut outputs).clone();
                for length in [Some(sound.len() + 128), sound.len().checked_sub(128)].into_iter().flatten() {
                    sink(&mut outputs).resize(length, 0);
                    let found = count_failures(case, program, &outputs);
                    assert!(found.len() == 1 && found[0].starts_with(&format!("{program}: {}: required ", worked.id)), "{found:?}");
                }
                *sink(&mut outputs) = sound;
            }
            outputs.tables.clear();
            assert_eq!(value_failures(worked, program, &outputs).len(), worked.stated.len(), "{}: a barrier that is not there holds no value", worked.id);
        }
    }
    assert_eq!(changed, 2 * COUNTS.iter().map(|(_, counts)| counts[3]).sum::<usize>());
}

// @spec NC-GYM-CARD-PROOF-1286
#[test]
fn a_digest_of_the_page_fails_on_one_other_byte_of_its_table_and_on_no_table() {
    for id in ["Y1", "Y16"] {
        let case = example(id);
        let sound = with_the_tag_of_the_page(&oracle(&case.worked.stream));
        for &(epoch, _) in &case.digests {
            let mut other = sound.clone();
            *other.tables.get_mut(&epoch).unwrap().last_mut().unwrap() ^= 1;
            let found = digest_failures(case, "pipeline", &other);
            assert!(found.len() == 1 && found[0].starts_with(&format!("pipeline: {id}, epoch {epoch}: required SHA-256 ")), "{found:?}");
            other.tables.remove(&epoch);
            let found = digest_failures(case, "pipeline", &other);
            assert!(found.len() == 1 && found[0].ends_with("no table of this barrier"), "{found:?}");
        }
    }
}

// ---- the cases in the suite ----

// @spec NC-GYM-CARD-PROOF-1284, NC-GYM-CARD-PROOF-1285
#[test]
fn each_program_is_held_to_the_limit_cases_by_itself() {
    // One egress record fewer or, where there is none, one more.
    fn miss(o: &mut Outputs) {
        let length = o.egress.len().checked_sub(128).unwrap_or(128);
        o.egress.resize(length, 0);
    }
    // `limit_next` of AUTH 1 at the barrier of 13 January, which K1 states.
    fn next(o: &mut Outputs) {
        o.tables.get_mut(&13).unwrap()[64 + 44] ^= 1;
    }
    for id in LIMIT_IDS {
        assert_eq!(failures(id, &Twin { pipeline: |_, ran| miss(&mut ran.outputs), ..SOUND }), [assertion::LIMIT_PIPELINE], "{id}");
        assert_eq!(failures(id, &Twin { oracle: |_, o| miss(o), ..SOUND }), [assertion::LIMIT_ORACLE], "{id}");
    }
    assert_eq!(failures("K1", &Twin { pipeline: |_, ran| next(&mut ran.outputs), ..SOUND }), [assertion::LIMIT_PIPELINE]);
    assert_eq!(failures("K1", &Twin { oracle: |_, o| next(o), ..SOUND }), [assertion::LIMIT_ORACLE]);
    // Both wrong in the same way, which no comparison of the two can show.
    let both = Twin { pipeline: |_, ran| next(&mut ran.outputs), oracle: |_, o| next(o), ..SOUND };
    assert_eq!(failures("K1", &both).len(), 2);
}

// @spec NC-GYM-CARD-PROOF-1286
#[test]
fn each_program_is_held_to_the_digests_of_y1_and_y16_by_itself() {
    // `merchant` of the last approval of account 1 at epoch 38: no example states it, and the digest of epoch 38 covers it.
    fn elsewhere(o: &mut Outputs) {
        *o.tables.get_mut(&38).unwrap().last_mut().unwrap() ^= 1;
    }
    for id in ["Y1", "Y16"] {
        assert_eq!(failures(id, &Twin { pipeline: |_, ran| elsewhere(&mut ran.outputs), ..SOUND }), [assertion::TABLES_PIPELINE], "{id}");
        assert_eq!(failures(id, &Twin { oracle: |_, o| elsewhere(o), ..SOUND }), [assertion::TABLES_ORACLE], "{id}");
        // The tag of the pipeline's tables is that of its manifest.
        let tag = Twin { pipeline: |_, ran| ran.outputs.tables.values_mut().for_each(|t| t[3] ^= 0x5A), ..SOUND };
        assert!(attacked(&format!("tag-{id}"), Some(id), &tag).passed(), "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-1282
#[test]
fn a_run_that_differs_from_the_oracle_fails_its_limit_case() {
    let differs = Twin { pipeline: |_, ran| ran.comparison.difference = Some(super::super::super::Difference::StateRoot { epoch_id: 2 }), ..SOUND };
    let fewer = Twin { pipeline: |_, ran| ran.comparison.compared.retain(|epoch_id| *epoch_id != 2), ..SOUND };
    let sinks = Twin { pipeline: |_, ran| ran.comparison.sinks_whole = Some(false), ..SOUND };
    for id in LIMIT_IDS.into_iter().chain(VERSIONS) {
        for damaged in [&differs, &fewer, &sinks] {
            assert_eq!(failures(id, damaged), [super::super::super::AGREES], "{id}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1283
#[test]
fn a_violated_invariant_or_a_barrier_that_was_not_judged_fails_a_limit_case() {
    let violated = Twin { pipeline: |_, ran| ran.violations.push("VL5: epoch 13".into()), ..SOUND };
    let one_less = Twin { pipeline: |_, ran| ran.checked -= 1, ..SOUND };
    let none = Twin { pipeline: |_, ran| ran.checked = 0, ..SOUND };
    for id in LIMIT_IDS {
        for damaged in [&violated, &one_less, &none] {
            assert_eq!(failures(id, damaged), [assertion::LIMIT_INVARIANTS], "{id}");
        }
    }
}

/// What the run prints of a violated invariant is a finding of the case and not a run that ended wrong.
// @spec NC-GYM-CARD-PROOF-1283
#[test]
fn the_violations_of_a_run_are_read_from_its_output_with_those_of_a_limit() {
    use super::super::violation;
    for line in ["V3: epoch 9, slot 1", "V30: epoch 9", "VL1: epoch 9", "VL5: epoch 40, slot 1, field cycle_requests: expected 2, found 1"] {
        assert_eq!(violation(&format!("failed: {line}")), Some(line));
    }
    for line in ["failed: EgressRecords: required 6, found 5", "failed: VL: epoch 9", "failed: V: epoch 9", "failed: VLX: epoch 9", "failed: VL5", "VL5: epoch 9"] {
        assert_eq!(violation(line), None, "{line}");
    }
}

/// The oracle beside a pipeline whose run ends wrong, as one does that has an egress record more than the oracle.
struct Stopping(Twin);
impl Programs for Stopping {
    fn pipeline(&self, _: &str, _: &EdgeStream) -> Result<Ran, ProofError> {
        Err(ProofError::new(1, "card-year run ended with 1: failed: EgressRecords: required 2, found 3"))
    }
    fn stopped(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Outputs, ProofError> {
        self.0.stopped(name, stream, epoch_id)
    }
    fn resumed(&self, name: &str, stream: &EdgeStream, epoch_id: u64) -> Result<Resumed, ProofError> {
        self.0.resumed(name, stream, epoch_id)
    }
    fn oracle(&self, stream: &EdgeStream) -> Result<Outputs, ProofError> {
        self.0.oracle(stream)
    }
    fn oracle_with_tag(&self, stream: &EdgeStream, run_tag: u64) -> Result<Outputs, ProofError> {
        self.0.oracle_with_tag(stream, run_tag)
    }
    fn model(&self, stream: &EdgeStream) -> Result<Box<dyn PaymentModel>, ProofError> {
        self.0.model(stream)
    }
}

/// The run is held to the counts of the oracle, so either of the two can be why they differ.
// @spec NC-GYM-CARD-PROOF-686
#[test]
fn a_limit_case_whose_run_ends_wrong_says_whether_the_oracle_gives_what_is_stated() {
    fn one_less(o: &mut Outputs) {
        o.egress.truncate(o.egress.len() - 128);
    }
    let said = |name: &str, oracle: fn(&EdgeStream, &mut Outputs)| {
        let report = attacked(name, Some("K1"), &Stopping(Twin { oracle, ..SOUND }));
        assert_eq!((report.cases_passed, report.cases_failed, report.failures.len()), (0, 1, 1), "{:?}", report.failures);
        assert!(report.failures[0].contains("EgressRecords: required 2, found 3"), "{:?}", report.failures);
        report.failures[0].clone()
    };
    let found = said("stopped-pipeline", |_, _| {});
    assert!(found.contains("the oracle gives the values and the numbers of records stated, so the run is wrong"), "{found}");
    let found = said("stopped-by-the-oracle", |_, o| one_less(o));
    let fewer = "oracle: K1: required 2 egress records, found 128 bytes";
    assert!(found.contains(&format!("the oracle does not give what is stated: {fewer}")), "{found}");
    // `limit_next` of AUTH 1, stated as 3. A wrong slot value alone is a miss, and each of two misses is named.
    fn next(o: &mut Outputs) {
        o.tables.get_mut(&13).unwrap()[64 + 44] ^= 1;
    }
    let value = "oracle: K1, epoch 13, slot 1, limit_next: required 3, found 2";
    let found = said("stopped-by-a-value-of-the-oracle", |_, o| next(o));
    assert!(found.contains(&format!("the oracle does not give what is stated: {value}")) && !found.contains(fewer), "{found}");
    let found = said("stopped-by-two-misses-of-the-oracle", |_, o| {
        next(o);
        one_less(o);
    });
    assert!(found.contains(value) && found.contains(fewer), "{found}");
}

// @spec NC-GYM-CARD-PROOF-1281
#[test]
fn a_suite_that_ran_another_number_of_limit_streams_fails() {
    let sound = attacked("all-limit-streams", None, &SOUND);
    let count = &sound.assertions[assertion::LIMIT_STREAMS];
    assert_eq!((count.evaluated, count.floor, count.failed), (1, 1, 0));
    let report = attacked("without-a-limit-stream", None, &Without("K29"));
    let count = &report.assertions[assertion::LIMIT_STREAMS];
    assert_eq!((count.evaluated, count.failed), (1, 1));
    assert!(!report.passed() && report.failures.iter().any(|f| f.contains("required 42, found 41")), "{:?}", report.failures);
}

// ---- the rules versions 4 and 5 ----

const VERSIONS: [&str; 2] = ["expiry-versions-4-5", "L1-versions-4-5"];

// @spec NC-GYM-CARD-PROOF-1289
#[test]
fn a_program_that_runs_a_stream_without_a_limit_otherwise_at_version_5_fails_the_case_of_the_two_versions() {
    for id in VERSIONS {
        // `limit_next` of AUTH 1 at the seventh barrier, which version 4 has as reserved bytes.
        fn change(o: &mut Outputs) {
            o.tables.get_mut(&7).unwrap()[64 + 44] ^= 1;
        }
        let pipeline = Twin { pipeline: |name, ran| if name.ends_with("-4-5-5") { change(&mut ran.outputs) }, ..SOUND };
        assert_eq!(failures(id, &pipeline), [assertion::VERSIONS_4_AND_5], "{id}");
        let egress = Twin { pipeline: |name, ran| if name.ends_with("-4-5-4") { ran.outputs.egress.clear() }, ..SOUND };
        assert_eq!(failures(id, &egress), [assertion::VERSIONS_4_AND_5], "{id}");
        let oracle = Twin { oracle: |stream, o| if stream.rules_version == 5 { change(o) }, ..SOUND };
        assert_eq!(failures(id, &oracle), [assertion::VERSIONS_4_AND_5], "{id}");
        // The tag may differ in the pipeline's tables alone.
        let tag = Twin { pipeline: |name, ran| if name.ends_with("-4-5-5") { ran.outputs.tables.values_mut().for_each(|t| t[0] ^= 1) }, ..SOUND };
        assert!(attacked(&format!("tag-{id}"), Some(id), &tag).passed(), "{id}");
        let tag = Twin { oracle: |stream, o| if stream.rules_version == 5 { o.tables.values_mut().for_each(|t| t[0] ^= 1) }, ..SOUND };
        assert_eq!(failures(id, &tag), [assertion::VERSIONS_4_AND_5], "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-1289
#[test]
fn the_cases_of_the_two_versions_run_the_records_of_expiry_and_of_l1_with_one_term() {
    let expiry = fixtures::Stream::load("expiry", &scratch("expiry-of-two-versions")).unwrap();
    let l1 = super::super::expiry::expiry_stream("L1").unwrap();
    for (id, records, term) in [(VERSIONS[0], expiry.records.to_vec(), 3), (VERSIONS[1], l1.records, 7)] {
        let seen = super::expiry::Seen(Mutex::default());
        assert!(attacked(&format!("seen-{id}"), Some(id), &seen).passed(), "{id}");
        let seen = seen.0.into_inner().unwrap();
        assert!(seen.iter().all(|(_, s)| s.records == records && s.hold_days == term && s.late_fees == [3_000, 4_100]), "{id}");
        let versions = |oracle: bool| seen.iter().filter(|(name, _)| (name == "oracle") == oracle).map(|(_, s)| s.rules_version).collect::<Vec<_>>();
        assert_eq!((versions(true), versions(false)), (vec![4, 5], vec![4, 5]), "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-1290
#[test]
fn a_limit_that_is_accepted_fails_the_comparison_of_the_versions_4_and_5() {
    let k1 = &example("K1").worked.stream;
    let l1 = super::super::expiry::expiry_stream("L1").unwrap();
    let programs: [(&str, fn(&EdgeStream) -> Outputs); 2] = [("pipeline", pipeline_with_tag_1), ("oracle", oracle)];
    for (program, run) in programs {
        let compared = |stream: &EdgeStream| {
            let [four, five] = [4, 5].map(|version| stream.at_version(version));
            neighbouring_versions(program, &five, &run(&four), &run(&five)).unwrap()
        };
        assert_eq!(compared(&l1), None, "{program}");
        // On 12 January version 4 approves three requests and version 5 two: 997,000 is 0xF3688, 998,000 is 0xF3A70.
        let found = compared(k1).expect("a difference");
        assert_eq!(found, format!("{program}: rules version 4 against 5: epoch 13, slot 1, AUTH, byte 8 (open_to_buy): 136 and 112"));
    }
}

// ---- numbers of 16 bits above 32,767 ----

/// By hand. `LIMIT_SET` 40,000 is 0x9C40. Request 32,999 is the first new one: it is counted, and `limit_next` is 33,000, 0x80E8.
/// Request 32,000 is overtaken and not counted, which a comparison of signed numbers of 16 bits would do. Request 33,000
/// is counted: `cycle_requests` 2, `limit_next` 33,001, 0x80E9. None lies in the decision log, so each ends with 15.
// @spec NC-GYM-CARD-PROOF-1284, NC-GYM-CARD-PROOF-1285
#[test]
fn a_limit_and_request_numbers_above_32_767_are_counted_by_both_programs() {
    let base = EdgeStream { days: 2, approvals: 33_001, records: vec![], ..example("K1").worked.stream.clone() };
    // One cycle and two accounts: 1 + 2 + 2 + 2 slots stand before the approvals.
    let first_approval = 7;
    let stamp = |minute: u64| FIRST * DAY + 10 * HOUR + minute * MINUTE;
    let leg = |n: u32, minute| Leg { sequence_id: 0, timestamp_ns: stamp(minute), amount: 1_000, account_slot: AUTH, approval_slot: first_approval + n, merchant: 77, mcc: 5_411, issuer: 1 };
    let opened = FIRST * DAY - HOUR;
    let mut records = vec![account_open(0, opened, AUTH, 1_000_000, 10), tick(1, FIRST * DAY), checkpoint(1, FIRST * DAY), limit_set(0, stamp(1), AUTH, 40_000)];
    for (n, minute) in [(32_999, 2), (32_000, 3)] {
        records.extend([leg(n, minute).auth_decide(), leg(n, minute).auth_record()]);
    }
    let mut more = records.clone();
    more.extend([leg(33_000, 4).auth_decide(), leg(33_000, 4).auth_record()]);
    for (mut records, bytes, numbers) in [(records, [0x40, 0x9C, 1, 0, 0xE8, 0x80], [32_999, 32_000]), (more, [0x40, 0x9C, 2, 0, 0xE9, 0x80], [32_999, 33_000])] {
        for day in [1, 2] {
            records.extend([tick(1 + day, (FIRST + day) * DAY), checkpoint(1 + day, (FIRST + day) * DAY)]);
        }
        records.push(end_of_stream((FIRST + 2) * DAY));
        let stream = EdgeStream { records, period_s: 86_400, ..base.clone() };
        assert_eq!(stream.constants(1).unwrap().approval(0, 0), first_approval);
        for (program, outputs) in [("pipeline", pipeline_with_tag_1(&stream)), ("oracle", oracle(&stream))] {
            let table = &outputs.tables[&2];
            assert_eq!(table[64 + 40..][..8], [&bytes[..], &[0, 0]].concat(), "{program}");
            for n in numbers {
                assert_eq!(table[(first_approval + n) as usize * 64 + 49], 15, "{program}: the response of request {n}");
            }
            assert_eq!((outputs.egress.len(), outputs.dlq.len()), (0, 0), "{program}");
        }
    }
}

// ---- `card.limit` alone ----

/// What `card.limit` does with a record, over a whole table.
type Step = fn(&RunConstants, &OpCtx, &mut WireRecord, &StateTable);

fn card_limit(constants: &RunConstants, ctx: &OpCtx, record: &mut WireRecord, table: &StateTable) {
    let mut operator = crate::ops::CardLimit::new(*constants);
    let slot = table.slot(record.domain_id).with_owned(operator.info().owned_slot_bytes);
    assert_eq!(operator.apply(ctx, record, slot), PASS);
}

/// What [`step_by_step`] saw.
#[derive(Debug, Default, PartialEq)]
struct Steps {
    /// Records that reached the operator.
    reached: usize,
    /// Those of them with which it changed the table.
    changed: usize,
    /// The first byte it changed that is none of the bytes 40 to 45 of the AUTH slot the record addresses.
    elsewhere: Option<String>,
}

/// Hands each record that reaches `card.limit` to `step` alone, over the table the oracle has before the record. Those
/// before it in the chain decide on a table of their own what reaches it.
// @spec NC-GYM-CARD-PROOF-1287, NC-GYM-CARD-PROOF-1288
fn step_by_step(stream: &EdgeStream, step: Step) -> Steps {
    let constants = stream.constants(1).unwrap();
    let mut model = model(stream);
    let (before, alone) = (StateTable::new(constants.slot_count()), StateTable::new(constants.slot_count()));
    let set = |table: &StateTable, held: &[u8]| {
        // The live table is padded to whole pages.
        let theirs = table.as_bytes().as_chunks::<64>().0;
        let differ: Vec<usize> = (0..held.len() / 64).filter(|slot| theirs[*slot] != held.as_chunks::<64>().0[*slot]).collect();
        differ.into_iter().for_each(|slot| table.write_slot(slot as u32, &held.as_chunks::<64>().0[slot]));
    };
    let mut steps = Steps::default();
    for (i, record) in stream.records.iter().enumerate() {
        let held = if is_control(record) { vec![] } else { model.slots() };
        let outcome = model.push(to_bytes(record));
        if is_control(record) {
            // Nothing is read behind an accepted END_OF_STREAM.
            if record.status_flag == END && outcome.dead_letter.is_none() { break } else { continue }
        }
        // A record the engine itself rejects reaches no operator.
        if outcome.dead_letter.is_some_and(|letter| letter.op_index == 0xFF) {
            continue;
        }
        set(&before, &held);
        let mut record = *record;
        let ctx = |op_index| OpCtx { epoch_id: 0, op_index, op_count: 4, abi_version: 1, _reserved: 0 };
        let passes = crate::ops::chain(&constants).iter_mut().take(2).enumerate().all(|(k, operator)| {
            let slot = before.slot(record.domain_id).with_owned(operator.info().owned_slot_bytes);
            operator.apply(&ctx(k as u32), &mut record, slot) == PASS
        });
        if !passes {
            continue;
        }
        steps.reached += 1;
        set(&alone, &held);
        step(&constants, &ctx(2), &mut record, &alone);
        let now = &alone.as_bytes()[..held.len()];
        if now == held {
            continue;
        }
        steps.changed += 1;
        let auth = record.domain_id as usize * 64;
        let may_change = if constants.account_of_auth(record.domain_id).is_some() { auth + 40..auth + 46 } else { 0..0 };
        let slots = now.as_chunks::<64>().0.iter().zip(held.as_chunks::<64>().0).enumerate().filter(|(_, (a, b))| a != b);
        let mut bytes = slots.flat_map(|(slot, (a, b))| (0..64).filter(|k| a[*k] != b[*k]).map(move |k| slot * 64 + k));
        if let Some(byte) = bytes.find(|byte| !may_change.contains(byte)) {
            steps.elsewhere = Some(format!("record {i}: slot {}, byte {}", byte / 64, byte % 64));
            break;
        }
    }
    steps
}

// @spec NC-GYM-CARD-PROOF-1287
#[test]
fn card_limit_alone_changes_the_bytes_40_to_45_of_the_auth_slot_it_is_given_and_no_other() {
    let hostile = of_fixture("hostile-limits", &scratch("steps-of-hostile-limits")).unwrap();
    for (id, stream) in made().iter().map(|c| (c.worked.id, &c.worked.stream)).chain([("hostile-limits", &hostile)]) {
        if stream.rules_version < 5 {
            assert_eq!(id, "K29", "the chain of version 4 has no such operator");
            continue;
        }
        let steps = step_by_step(stream, card_limit);
        assert_eq!(steps.elsewhere, None, "{id}");
        // `LIMIT_SET` once or more, and a request after it; K2 has no limit and the ones of K28 are refused.
        assert!(steps.changed <= steps.reached && (steps.changed >= 2) != ["K2", "K28"].contains(&id), "{id}: {steps:?}");
    }
    // By hand: the limit is set, two requests are counted, the third raises `limit_next`.
    assert_eq!(step_by_step(&example("K1").worked.stream, card_limit).changed, 4);
}

// @spec NC-GYM-CARD-PROOF-1288
#[test]
fn an_operator_that_notes_the_count_in_the_ledger_as_well_fails_the_look_at_each_step() {
    /// `cycle_requests` of the account in the reserved bytes 40 and 41 of its LEDGER slot too.
    fn notes_twice(constants: &RunConstants, ctx: &OpCtx, record: &mut WireRecord, table: &StateTable) {
        card_limit(constants, ctx, record, table);
        if let Some(account) = constants.account_of_auth(record.domain_id) {
            let count: [u8; 2] = table.read_slot(record.domain_id)[42..44].try_into().unwrap();
            let mut ledger = table.read_slot(constants.ledger(account));
            ledger[40..42].copy_from_slice(&count);
            table.write_slot(constants.ledger(account), &ledger);
        }
    }
    for id in ["K1", "Y1"] {
        let found = step_by_step(&example(id).worked.stream, notes_twice).elsewhere.unwrap_or_else(|| panic!("{id} passes"));
        assert!(found.ends_with(": slot 3, byte 40"), "{id}: {found}");
    }
}
