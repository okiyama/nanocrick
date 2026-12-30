// lane: v5-oracle
//! The worked examples of rules version 5 as streams with the values they state, for the tests that go
//! through the public interface and for those that begin a life with a table. A row of `examples.rs` is
//! a row of the text and is read here as the head of `mid-year-rule-examples.md` says. A cell that is
//! not understood is an error of the test.
#![allow(dead_code)]

mod examples;

use super::support::*;
pub use examples::EXAMPLES;

/// What a model says of one record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub egress: bool,
    /// `dlq_reason` and `dlq_op_index`.
    pub dead_letter: Option<(u16, u8)>,
    pub checkpoint: bool,
}

/// A model, or several one after the other, that take one stream.
pub trait Subject {
    fn take(&mut self, record: &Record) -> Said;
    fn table(&self) -> Vec<u8>;
}

pub enum Ticks {
    /// One at each full hour from `START_NS` to `END_NS`.
    Hourly,
    /// Those, but none after the first instant and before the second.
    Without(&'static str, &'static str),
    AtMidnightAndNoon,
}
use Ticks::*;

/// The epoch to which the last life goes.
pub const TO_THE_END: u64 = u64::MAX;

pub struct Example {
    pub name: &'static str,
    pub rules_version: u32,
    pub hold_days: u32,
    pub days: u32,
    pub approvals: u32,
    pub ticks: Ticks,
    /// A request whose two legs carry another timestamp than their place in the stream has.
    pub stamped: Option<(u32, &'static str)>,
    /// The version of each life and the epoch it goes to; empty for one life of `rules_version`.
    pub lives: &'static [(u32, u64)],
    /// The tables "Record at".
    pub records: &'static [&'static str],
    /// Rows left out of the first table of `records`, by their time.
    pub without: &'static [&'static str],
    /// The tables "At".
    pub values: &'static [&'static str],
    /// SHA-256 of the table at an epoch.
    pub digests: &'static [(u64, &'static str)],
    pub egress: usize,
    pub dead_letters: usize,
}

/// The run of every example, unless it says otherwise.
pub const ANY: Example = Example {
    name: "",
    rules_version: 5,
    hold_days: 7,
    days: 60,
    approvals: 32,
    ticks: Hourly,
    stamped: None,
    lives: &[],
    records: &[],
    without: &[],
    values: &[],
    digests: &[],
    egress: 0,
    dead_letters: 0,
};

pub fn example(name: &str) -> &'static Example {
    EXAMPLES
        .iter()
        .find(|example| example.name == name)
        .unwrap_or_else(|| panic!("no example {name}"))
}

// ---- reading the text -----------------------------------------------------------------------------

/// `1,000,000`, `−1`, `0x511`.
fn number(text: &str) -> i64 {
    let plain = text.trim().replace(',', "").replace('−', "-");
    let read = match plain.strip_prefix("0x") {
        Some(digits) => u64::from_str_radix(digits, 16).map(|bits| bits as i64),
        None => plain.parse(),
    };
    read.unwrap_or_else(|_| panic!("not a number: {text:?}"))
}

/// `12 Jan 10:05` or `12 Jan 12:00:01`, of 2028; a day of December is one of 2027.
pub fn instant(text: &str) -> u64 {
    let words: Vec<&str> = text.split(' ').collect();
    let [day, month, clock] = words[..] else {
        panic!("not an instant: {text:?}");
    };
    // The epoch day before the first of the month.
    let before = match month {
        "Dec" => 21_152,
        "Jan" => 21_183,
        "Feb" => 21_214,
        "Mar" => 21_243,
        _ => panic!("not a month: {text:?}"),
    };
    let clock: Vec<u64> = clock.split(':').map(|part| number(part) as u64).collect();
    let second = match clock[..] {
        [hour, minute] => hour * 3_600 + minute * 60,
        [hour, minute, second] => hour * 3_600 + minute * 60 + second,
        _ => panic!("not a time: {text:?}"),
    };
    (before + number(day) as u64) * DAY_NS + second * SECOND_NS
}

/// The cells of each row, with neither the backticks nor the lines around them.
fn rows(table: &'static str) -> Vec<Vec<String>> {
    table
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let inner = line.strip_prefix('|').and_then(|l| l.strip_suffix('|'));
            let inner = inner.unwrap_or_else(|| panic!("not a row: {line:?}"));
            let cells = inner.split('|');
            cells.map(|cell| cell.trim().replace('`', "")).collect()
        })
        .collect()
}

/// The column "Outcome at intake".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    Accepted,
    /// Reason 11, operator index 0.
    DeadLettered,
    /// The response code that the decision writes into the log.
    Code(u64),
    /// No decision: the log and the holds of the window stay.
    NoCode,
}

#[derive(Clone, Copy, Debug)]
struct Item {
    /// The place in the stream.
    at: u64,
    record: Record,
    fate: Fate,
}

/// Merchant and merchant category of every request and clearing.
fn of_the_examples(record: &Record) -> Record {
    let record = with(record, 72, &77_u32.to_le_bytes());
    with(&record, 76, &5_411_u16.to_le_bytes())
}

impl Example {
    pub fn world(&self) -> World {
        World {
            accounts: 2,
            start_day: 21_184,
            days: self.days,
            statements: match self.days {
                60 => 2,
                91 => 3,
                days => panic!("count the months of {days} days"),
            },
            approvals: self.approvals,
            issuers: 4,
        }
    }

    /// The records of one row at `at`.
    fn read(&self, at: u64, what: &str, fate: Fate) -> Vec<Item> {
        let world = self.world();
        let mut parts = what.split(", ");
        let main = parts.next().expect("a record");
        let words: Vec<&str> = main.split(' ').collect();
        let (mut a, mut issuer, mut slot) = (0, None, None);
        let (mut credit, mut cycle_day) = (None, None);
        let mut ones = Vec::new();
        for part in parts {
            let part: Vec<&str> = part.split(' ').collect();
            match part[..] {
                ["account", value] => a = number(value) as u32,
                ["issuer", value] => issuer = Some(number(value) as u16),
                ["domain_id", value] => slot = Some(number(value) as u32),
                ["limit", value] => credit = Some(number(value)),
                ["cycle", "day", value] => cycle_day = Some(number(value) as u8),
                ["record", "byte", byte, "is", "1"] => ones.push(number(byte) as usize),
                _ => panic!("{}: not understood: {what:?}", self.name),
            }
        }
        let leg = |kind, n: u32, amount| {
            let stamp = match self.stamped {
                Some((request, stamp)) if request == n => instant(stamp),
                _ => at,
            };
            let record = of_the_examples(&leg_at(&world, kind, a, n, amount, stamp));
            match issuer {
                Some(issuer) => with(&record, 78, &issuer.to_le_bytes()),
                None => record,
            }
        };
        let decide = |n, amount| (leg(DECIDE, n, amount), fate);
        let request = |n, amount| {
            let record = (leg(RECORD, n, amount), Fate::Accepted);
            [decide(n, amount), record]
        };
        let n = |text: &str| number(text) as u32;
        let mut records: Vec<(Record, Fate)> = match words[..] {
            ["LIMIT_SET", value] => {
                vec![(limit_set_at(&world, a, number(value), at), fate)]
            }
            ["request", k, "of", amount] => request(n(k), number(amount)).to_vec(),
            ["requests", first, "to", last, "of", amount] => (n(first)..=n(last))
                .flat_map(|k| request(k, number(amount)))
                .collect(),
            ["leg", k, "of", amount] => vec![decide(n(k), number(amount))],
            ["CLEARING", k, "of", amount] => {
                vec![(leg(CLEARING, n(k), number(amount)), fate)]
            }
            ["PAYMENT", k, "of", amount] => {
                let record = payment_at(&world, a, n(k) as u16, number(amount), at);
                vec![(record, fate)]
            }
            ["ACCOUNT_OPEN"] => {
                let limit = credit.expect("a credit limit");
                let record = open(&world, a, limit, cycle_day.expect("a cycle day"));
                vec![(with(&record, 8, &at.to_le_bytes()), fate)]
            }
            ["CHECKPOINT"] => vec![(control(CHECKPOINT, 0, at), fate)],
            _ => panic!("{}: not understood: {what:?}", self.name),
        };
        for (record, _) in &mut records {
            if let Some(slot) = slot {
                *record = with(record, 16, &slot.to_le_bytes());
            }
            for &byte in &ones {
                *record = with(record, byte, &[1]);
            }
        }
        let item = |(record, fate)| Item { at, record, fate };
        records.into_iter().map(item).collect()
    }

    fn items(&self) -> Vec<Item> {
        let world = self.world();
        let opened = world.start_ns() - 3_600 * SECOND_NS;
        let accepted = |at, record| Item {
            at,
            record,
            fate: Fate::Accepted,
        };
        let mut items = vec![accepted(opened, open(&world, 0, 1_000_000, 10))];
        for hour in 0..=u64::from(self.days) * 24 {
            let at = world.at(hour * 3_600);
            let stands = match self.ticks {
                Hourly => true,
                Without(after, before) => at <= instant(after) || at >= instant(before),
                AtMidnightAndNoon => hour % 12 == 0,
            };
            if !stands {
                continue;
            }
            items.push(accepted(at, control(TICK, hour, at)));
            if hour % 24 == 0 {
                items.push(accepted(at, control(CHECKPOINT, 0, at)));
            }
        }
        let mut left_out = 0;
        for (k, table) in self.records.iter().enumerate() {
            for row in rows(table) {
                let [at, what, outcome] = &row[..] else {
                    panic!("{}: not three cells: {row:?}", self.name);
                };
                if k == 0 && self.without.contains(&at.as_str()) {
                    left_out += 1;
                    continue;
                }
                let fate = match outcome.as_str() {
                    "accepted" => Fate::Accepted,
                    "dead letter" => Fate::DeadLettered,
                    "no code" => Fate::NoCode,
                    other => match other.strip_prefix("code ") {
                        Some(code) => Fate::Code(number(code) as u64),
                        None => panic!("{}: not understood: {other:?}", self.name),
                    },
                };
                items.extend(self.read(instant(at), what, fate));
            }
        }
        assert_eq!(left_out, self.without.len(), "{}: rows left out", self.name);
        // Stable: at one instant the TICK, its CHECKPOINT, then the records as listed.
        items.sort_by_key(|item| item.at);
        // The CHECKPOINTs are numbered in the order of the stream.
        let mut epoch = 0_u64;
        for item in &mut items {
            if item.record[22] == CHECKPOINT {
                epoch += 1;
                item.record = with(&item.record, 0, &epoch.to_le_bytes());
            }
        }
        let end = items.last().expect("a record").at;
        items.push(accepted(end, control(END, 0, end)));
        items
    }

    /// The stream, its END_OF_STREAM included.
    pub fn stream(&self) -> Vec<Record> {
        self.items().iter().map(|item| item.record).collect()
    }

    fn stated(&self) -> Vec<Stated> {
        let tables = self.values.iter();
        tables.flat_map(|table| self.stated_in(table)).collect()
    }

    fn stated_in(&self, table: &'static str) -> Vec<Stated> {
        let mut rows = rows(table).into_iter();
        let head = rows.next().expect("a head");
        assert_eq!(head[..2], ["At", "Slot"], "{}", self.name);
        let mut stated = Vec::new();
        for row in rows {
            assert_eq!(row.len(), head.len(), "{}: {row:?}", self.name);
            let (at, slot) = (instant(&row[0]), number(&row[1]) as u32);
            for (column, cell) in head.iter().zip(&row).skip(2) {
                let value = match column.as_str() {
                    _ if cell == "—" => continue,
                    "Responses" => Value::Responses(responses(cell)),
                    "Bytes 40 to 47" => Value::Bytes40To47(
                        cell.split(' ')
                            .map(|byte| u8::from_str_radix(byte, 16).expect("a byte"))
                            .collect(),
                    ),
                    name => Value::Field(self.field(slot, name), number(cell)),
                };
                stated.push(Stated { at, slot, value });
            }
        }
        stated
    }

    /// Where the field `name` of slot `slot` lies: its first bit, its width in bits, and whether it is
    /// signed (`rules-design.md` §4.3 to §4.6, `mid-year-rule-design.md` §3).
    fn field(&self, slot: u32, name: &str) -> Field {
        let world = self.world();
        let kind = if (world.auth(0)..world.ledger(0)).contains(&slot) {
            "AUTH"
        } else if (world.ledger(0)..world.statement(0, 0)).contains(&slot) {
            "LEDGER"
        } else if (world.statement(0, 0)..world.approval(0, 0)).contains(&slot) {
            "STATEMENT"
        } else {
            assert!((world.approval(0, 0)..world.slot_count()).contains(&slot));
            "APPROVAL"
        };
        let (byte, bits, signed) = match (kind, name) {
            ("AUTH", "window_base") => (2, 16, false),
            ("AUTH", "window_next") => (4, 16, false),
            ("AUTH", "open_to_buy") => (8, 64, true),
            ("AUTH", "decision_log") => (16, 64, true),
            ("AUTH", "credit_limit") => (24, 32, false),
            ("AUTH", "holds_window") => (28, 32, false),
            ("AUTH", "request_limit") => (40, 16, false),
            ("AUTH", "cycle_requests") => (42, 16, false),
            ("AUTH", "limit_next") => (44, 16, false),
            ("LEDGER", "posted_balance") => (0, 64, true),
            ("LEDGER", "confirmed_holds") => (8, 64, true),
            ("LEDGER", "cycle_purchases") => (16, 64, true),
            ("LEDGER", "cycles_closed") => (24, 16, false),
            ("LEDGER", "cycle_purchase_count") => (26, 16, false),
            ("LEDGER", "payments_window") => (32, 43, false),
            ("LEDGER", "payment_next") => (38, 16, false),
            ("LEDGER", "cycle_payments") => (48, 64, true),
            ("LEDGER", "past_due") => (56, 8, false),
            ("LEDGER", "cycle_late_fee") => (58, 16, false),
            ("LEDGER", "payments_owed") => {
                return Field {
                    bit: 32 * 8 + 43,
                    bits: 5,
                    signed: false,
                }
            }
            ("STATEMENT", "previous_balance") => (0, 64, true),
            ("STATEMENT", "purchases") => (8, 64, true),
            ("STATEMENT", "new_balance") => (16, 64, true),
            ("STATEMENT", "closing_day") => (24, 32, false),
            ("STATEMENT", "cut_day") => (28, 32, false),
            ("STATEMENT", "due_day") => (32, 32, false),
            ("STATEMENT", "flags") => (41, 8, false),
            ("STATEMENT", "late_fee") => (42, 16, false),
            ("STATEMENT", "minimum_due") => (44, 32, false),
            ("STATEMENT", "payments") => (48, 64, true),
            ("APPROVAL", "legs") => (0, 8, false),
            ("APPROVAL", "state") => (48, 8, false),
            ("APPROVAL", "response") => (49, 8, false),
            ("APPROVAL", "flags") => (50, 8, false),
            ("APPROVAL", "hold") => (52, 32, false),
            ("APPROVAL", "posted") => (56, 32, false),
            ("APPROVAL", "settled_s") => (60, 32, false),
            _ => panic!("{}: no field {name} in slot {slot}, {kind}", self.name),
        };
        Field {
            bit: byte * 8,
            bits,
            signed,
        }
    }
}

/// `1 × 5, 5` is 1, 1, 1, 1, 1, 5.
fn responses(cell: &str) -> Vec<u8> {
    cell.split(", ")
        .flat_map(|part| {
            let (code, times) = part.split_once(" × ").unwrap_or((part, "1"));
            vec![number(code) as u8; number(times) as usize]
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Field {
    bit: usize,
    bits: u32,
    signed: bool,
}

impl Field {
    fn of(&self, slot: &[u8; 64]) -> i64 {
        let mut wide = [0; 16];
        let first = self.bit / 8;
        let bytes = &slot[first..64.min(first + 16)];
        wide[..bytes.len()].copy_from_slice(bytes);
        let value = u128::from_le_bytes(wide) >> (self.bit % 8);
        let value = (value & ((1 << self.bits) - 1)) as u64;
        assert!(self.signed || value <= i64::MAX as u64);
        value as i64
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Value {
    Field(Field, i64),
    /// `APPROVAL.response` of the account's requests from 0 on; the others have 0.
    Responses(Vec<u8>),
    Bytes40To47(Vec<u8>),
}

/// A value that a row states.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stated {
    at: u64,
    slot: u32,
    value: Value,
}

impl Stated {
    /// This statement with each of its numbers one higher.
    fn raised(&self) -> Vec<Stated> {
        let one_higher = |codes: &Vec<u8>, k: usize| {
            let mut codes = codes.clone();
            codes[k] = codes[k].wrapping_add(1);
            codes
        };
        let values: Vec<Value> = match &self.value {
            &Value::Field(field, value) => vec![Value::Field(field, value.wrapping_add(1))],
            Value::Responses(codes) => (0..codes.len())
                .map(|k| Value::Responses(one_higher(codes, k)))
                .collect(),
            Value::Bytes40To47(bytes) => (0..bytes.len())
                .map(|k| Value::Bytes40To47(one_higher(bytes, k)))
                .collect(),
        };
        let with = |value| Stated {
            value,
            ..self.clone()
        };
        values.into_iter().map(with).collect()
    }
}

// ---- running and comparing ------------------------------------------------------------------------

/// What a run left: the tables that the example speaks of, every table at a barrier, and the counts.
pub struct Ran {
    example: &'static Example,
    /// The instant of a row and the table it is about.
    seen: Vec<(u64, Vec<u8>)>,
    /// The epoch of each accepted CHECKPOINT and its table.
    pub barriers: Vec<(u64, Vec<u8>)>,
    pub last: Vec<u8>,
    pub said: Vec<Said>,
}

/// Runs the stream of `example` on `subject`. The outcome at intake of every record has to be the
/// stated one.
pub fn run(example: &'static Example, subject: &mut impl Subject) -> Ran {
    let name = example.name;
    let world = example.world();
    let items = example.items();
    let mut wanted: Vec<u64> = example.stated().iter().map(|stated| stated.at).collect();
    wanted.sort_unstable();
    wanted.dedup();
    let (mut seen, mut barriers, mut all) = (Vec::new(), Vec::new(), Vec::new());
    for (k, item) in items.iter().enumerate() {
        let (status, kind) = (item.record[22], item.record[20]);
        let decides = status == 0x01 && u16::from(kind) == DECIDE;
        let slot_of = |table: &[u8]| slot(table, u32_at_record(&item.record, 16));
        let before = decides.then(|| slot_of(&subject.table()));
        let said = subject.take(&item.record);
        all.push(said);
        let label = format!("{name}, record {k}: {:?}", item.fate);
        let expected = Said {
            egress: item.fate == Fate::Code(1),
            dead_letter: (item.fate == Fate::DeadLettered).then_some((11, 0)),
            checkpoint: status == CHECKPOINT,
        };
        assert_eq!(said, expected, "{label}");
        if let Some(before) = before {
            let after = slot_of(&subject.table());
            let a = u32_at_record(&item.record, 64) - world.auth(0);
            let n = u32_at_record(&item.record, 68) - world.approval(a, 0);
            let log = u64_at(&after, 16);
            match item.fate {
                Fate::Code(code) => {
                    let entry = n - u32::from(u16_at(&before, 2));
                    assert_eq!(log >> (4 * entry) & 0xF, code, "{label}: the code");
                }
                Fate::NoCode => assert_eq!(before[16..32], after[16..32], "{label}: no decision"),
                _ => panic!("{label}: an AUTH_DECIDE has a code or none"),
            }
        }
        if said.checkpoint {
            barriers.push((u64_at_record(&item.record, 0), subject.table()));
        }
        // At a full hour the TICK, else the last record up to that time.
        let next = items.get(k + 1).map_or(u64::MAX, |next| next.at);
        for &at in &wanted {
            let on_the_hour = at % (3_600 * SECOND_NS) == 0;
            let reached = if on_the_hour {
                status == TICK && item.at == at
            } else {
                item.at <= at && at < next && status != END
            };
            if reached {
                seen.push((at, subject.table()));
            }
        }
    }
    let reached: Vec<u64> = seen.iter().map(|&(at, _)| at).collect();
    assert_eq!(reached, wanted, "{name}: each instant is reached once");
    Ran {
        example,
        seen,
        barriers,
        last: subject.table(),
        said: all,
    }
}

fn u32_at_record(record: &Record, offset: usize) -> u32 {
    u64_at_record(record, offset) as u32
}
fn u64_at_record(record: &Record, offset: usize) -> u64 {
    let mut bytes = [0; 8];
    bytes.copy_from_slice(&record[offset..offset + 8]);
    u64::from_le_bytes(bytes)
}

impl Ran {
    fn table_at(&self, at: u64) -> &[u8] {
        let found = self.seen.iter().find(|&&(seen, _)| seen == at);
        &found.expect("an instant that was reached").1
    }

    /// The table at the barrier `epoch`.
    pub fn at_epoch(&self, epoch: u64) -> &[u8] {
        let found = self.barriers.iter().find(|&&(at, _)| at == epoch);
        &found.unwrap_or_else(|| panic!("no epoch {epoch}")).1
    }

    /// What `stated` asks that the run does not have.
    fn fault(&self, stated: &Stated) -> Option<String> {
        let table = self.table_at(stated.at);
        let world = self.example.world();
        let found = slot(table, stated.slot);
        let found = match &stated.value {
            Value::Field(field, _) => Value::Field(*field, field.of(&found)),
            Value::Bytes40To47(_) => Value::Bytes40To47(found[40..48].to_vec()),
            Value::Responses(codes) => {
                let a = stated.slot - world.auth(0);
                assert!(a < world.accounts, "responses stand beside an AUTH slot");
                let of = |n| slot(table, world.approval(a, n))[49];
                let mut found: Vec<u8> = (0..world.approvals).map(of).collect();
                while found.len() > codes.len() && found.last() == Some(&0) {
                    found.pop();
                }
                Value::Responses(found)
            }
        };
        (found != stated.value).then(|| format!("{stated:?}: found {found:?}"))
    }

    /// Every stated value that the run does not have.
    pub fn faults(&self) -> Vec<String> {
        let example = self.example;
        let mut faults: Vec<String> = example
            .stated()
            .iter()
            .filter_map(|stated| self.fault(stated))
            .collect();
        for &(epoch, digest) in example.digests {
            let found = sha256(self.at_epoch(epoch));
            if found != digest {
                faults.push(format!("epoch {epoch}: SHA-256 {found}"));
            }
        }
        let emitted = self.said.iter().filter(|said| said.egress).count();
        let dead = self.said.iter().filter(|said| said.dead_letter.is_some());
        let counts = (emitted, dead.count());
        if counts != (example.egress, example.dead_letters) {
            faults.push(format!("egress records and dead letters: {counts:?}"));
        }
        faults
    }

    /// Raises every stated number by one, one at a time: how many there are, and those that pass.
    pub fn raised_unnoticed(&self) -> (usize, Vec<String>) {
        let raised: Vec<Stated> = self
            .example
            .stated()
            .iter()
            .flat_map(Stated::raised)
            .collect();
        let unnoticed = raised.iter().filter(|stated| self.fault(stated).is_none());
        (
            raised.len(),
            unnoticed.map(|stated| format!("{stated:?}")).collect(),
        )
    }
}
