// lane: proof-compare
//! The worked examples of `rules-design.md` §10.3 (late fees) and §10.4 (overtaken payments) and the two wide cases of
//! `proof-design.md` §9.4: what each stream has, and every slot value the text states of it, under the barrier where an
//! image shows it.
//!
//! The file imports nothing and names nothing outside itself, so no value in it can come from a program that is held to
//! it. Days are epoch days, the barrier of a day is the CHECKPOINT at its 00:00, and amounts are cents.

/// A worked example.
#[derive(Clone, Debug, PartialEq)]
pub struct Example {
    /// The name in the rules, with the variant behind it.
    pub id: &'static str,
    /// `START_DAY`.
    pub start_day: u32,
    /// `DAYS`.
    pub days: u32,
    /// `C`, the statement slots of an account.
    pub cycles: u32,
    /// The cycle day of every account opened.
    pub cycle_day: u8,
    /// The credit limit of every account opened.
    pub limit: i64,
    /// `LATE_FEE_FIRST` and `LATE_FEE_REPEAT`.
    pub late_fees: [u32; 2],
    /// Accounts opened, from 0 on.
    pub opened: u32,
    /// The requests, each with its clearing.
    pub requests: Vec<Request>,
    /// The payments in stream order.
    pub payments: Vec<Payment>,
    /// The spans without a TICK and without a CHECKPOINT.
    pub silences: Vec<Silence>,
    /// The values stated.
    pub values: Vec<Value>,
    /// The values stated by way of another one.
    pub relations: Vec<Relation>,
    /// The year-to-date totals stated.
    pub totals: Vec<Total>,
    /// The lines of `report statements` written out, whole or by their ends.
    pub lines: Vec<Line>,
    /// `closing_day`, `cut_day`, `due_day` of each statement cut.
    dates: Vec<[u32; 3]>,
}

/// A request at 09:30 and its clearing at 15:15 of one day, for one amount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    /// The account, which also gives the issuer: 1 for account 0, 2 for account 1.
    pub account: u32,
    /// The request number.
    pub number: u32,
    /// The day.
    pub day: u32,
    /// The purchase.
    pub amount: i64,
}

/// A payment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Payment {
    /// The account.
    pub account: u32,
    /// The payment number.
    pub number: u16,
    /// The day.
    pub day: u32,
    /// The second of the day.
    pub second: u32,
    /// Whether it stands before the CHECKPOINT of its own instant. Every other payment stands behind it.
    pub before_checkpoint: bool,
    /// The amount.
    pub amount: i64,
}

/// The late fees of a calendar year up to a statement, which stand in no slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Total {
    /// The account.
    pub account: u32,
    /// The statement.
    pub cycle: u32,
    /// The cents.
    pub cents: u64,
}

/// What `report statements` prints for a statement of account 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    /// The statement.
    pub cycle: u32,
    /// Whether `text` is the whole line. Otherwise the line ends with it.
    pub whole: bool,
    /// The text.
    pub text: &'static str,
}

/// No TICK and no CHECKPOINT after the TICK of one hour and before that of another, each a day and an hour of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Silence {
    /// The last TICK before the silence.
    pub after: (u32, u32),
    /// The first TICK behind it.
    pub before: (u32, u32),
}

/// A field of a slot with one value at every barrier of a span of days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Value {
    /// The day of the first barrier.
    pub from: u32,
    /// The day of the last barrier.
    pub to: u32,
    /// The slot.
    pub slot: u32,
    /// The field, as the slot layouts name it.
    pub field: &'static str,
    /// Its value.
    pub value: i64,
}

/// A field that is `base` plus or minus another field of the same table, at every barrier of a span of days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Relation {
    /// The day of the first barrier; the last one is the end of the run.
    pub from: u32,
    /// Slot and field.
    pub of: (u32, &'static str),
    /// The constant.
    pub base: i64,
    /// 1 or −1.
    pub sign: i64,
    /// Slot and field of the other one.
    pub other: (u32, &'static str),
}

// The first days of the months.
const FEB_2027: u32 = 20_850;
const MAR_2027: u32 = 20_878;
const JAN: u32 = 21_184;
const FEB: u32 = 21_215;
const MAR: u32 = 21_244;
const APR: u32 = 21_275;
const MAY: u32 = 21_305;
const JUN: u32 = 21_336;
const JUL: u32 = 21_366;
const AUG: u32 = 21_397;
const SEP: u32 = 21_428;
const OCT: u32 = 21_458;
const NOV: u32 = 21_489;
const DEC: u32 = 21_519;
const JAN_2029: u32 = 21_550;

/// A day of a month by its number.
const fn on(month: u32, number: u32) -> u32 {
    month + number - 1
}

const NOON: u32 = 12 * 3_600;

/// Slots of account 0, and those of account 1 in the examples of two statements.
const AUTH: u32 = 1;
const LEDGER: u32 = 3;
const LEDGER_OF_1: u32 = 4;
const FIRST_STATEMENT: u32 = 5;
const S0_OF_1: u32 = 7;
const S1_OF_1: u32 = 8;

/// `closing_day`, `cut_day`, `due_day` of S0 to S8 with the cycle day 1 from January 2028 on.
const FROM_JANUARY: [[u32; 3]; 9] = [
    [21_184, 21_185, 21_207],
    [21_215, 21_216, 21_238],
    [21_244, 21_245, 21_267],
    [21_275, 21_276, 21_298],
    [21_305, 21_306, 21_328],
    [21_336, 21_337, 21_359],
    [21_366, 21_367, 21_389],
    [21_397, 21_398, 21_420],
    [21_428, 21_429, 21_451],
];
/// The same from October 2028 on.
const FROM_OCTOBER: [[u32; 3]; 4] = [[21_458, 21_459, 21_481], [21_489, 21_490, 21_512], [21_519, 21_520, 21_542], [21_550, 21_551, 21_573]];
/// The same with the cycle day 28: due on the 23rd of the month after.
const ON_THE_28TH: [[u32; 3]; 4] = [[21_485, 21_486, 21_511], [21_516, 21_517, 21_541], [21_546, 21_547, 21_572], [21_577, 21_578, 21_603]];

/// `past_due`, `cycle_late_fee`, `posted_balance`.
type Charged = [i64; 3];
/// `payments`, `late_fee`, `new_balance`, `minimum_due`, `flags`.
type Statement = [i64; 5];

impl Example {
    /// What §10.3 says of all its cases, for one with these days, statement slots and purchase of account 0.
    fn new(id: &'static str, start_day: u32, days: u32, cycles: u32, purchase: i64) -> Example {
        Example {
            id,
            start_day,
            days,
            cycles,
            cycle_day: 1,
            limit: 1_000_000,
            late_fees: [3_000, 4_100],
            opened: 1,
            requests: vec![Request { account: 0, number: 0, day: start_day, amount: purchase }],
            payments: vec![],
            silences: vec![],
            values: vec![],
            relations: vec![],
            totals: vec![],
            lines: vec![],
            dates: vec![],
        }
    }
    /// The day of the last barrier.
    fn end(&self) -> u32 {
        self.start_day + self.days
    }
    /// Fields at one barrier.
    fn at(mut self, day: u32, slot: u32, fields: &[(&'static str, i64)]) -> Example {
        self.values.extend(fields.iter().map(|&(field, value)| Value { from: day, to: day, slot, field, value }));
        self
    }
    /// Fields at every barrier from a day on.
    fn since(mut self, day: u32, slot: u32, fields: &[(&'static str, i64)]) -> Example {
        let to = self.end();
        self.values.extend(fields.iter().map(|&(field, value)| Value { from: day, to, slot, field, value }));
        self
    }
    /// The general sentences on the statements of account 0 and on `open_to_buy`: the dates; one purchase on S0 and none
    /// later; S0 without a balance before it, a fee, a payment or a mark; `previous_balance` of every later one.
    fn dated(self, dates: &[[u32; 3]]) -> Example {
        let (purchase, count) = self.requests.iter().filter(|r| r.day == self.start_day && r.account == 0).fold((0, 0), |(sum, n), r| (sum + r.amount, n + 1));
        self.dated_with(dates, [purchase, count, 0], [0, 0])
    }
    /// [`Example::dated`] with `purchases`, `purchase_count` and `payments` of S0 and the first two of S1.
    fn dated_with(mut self, dates: &[[u32; 3]], [purchases, count, payments]: [i64; 3], of_s1: [i64; 2]) -> Example {
        self.dates = dates.to_vec();
        for (c, &[closing, cut, due]) in dates.iter().enumerate() {
            let slot = FIRST_STATEMENT + c as u32;
            self = self.since(cut, slot, &[("closing_day", closing.into()), ("cut_day", cut.into()), ("due_day", due.into())]);
            if c == 0 {
                let first = [("previous_balance", 0), ("purchases", purchases), ("purchase_count", count), ("payments", payments), ("late_fee", 0), ("flags", 0)];
                self = self.since(cut, slot, &first);
            } else {
                let [bought, times] = if c == 1 { of_s1 } else { [0, 0] };
                self = self.since(cut, slot, &[("purchases", bought), ("purchase_count", times)]);
                self.relations.push(Relation { from: cut, of: (slot, "previous_balance"), base: 0, sign: 1, other: (slot - 1, "new_balance") });
            }
        }
        // From the TICK at 16:00 of the first day on.
        self.relations.push(Relation { from: self.start_day + 1, of: (AUTH, "open_to_buy"), base: self.limit, sign: -1, other: (LEDGER, "posted_balance") });
        self
    }
    /// `new_balance` and `minimum_due` of S0.
    fn first(self, new_balance: i64, minimum_due: i64) -> Example {
        let cut = self.dates[0][1];
        self.since(cut, FIRST_STATEMENT, &[("new_balance", new_balance), ("minimum_due", minimum_due)])
    }
    /// A later statement of account 0.
    fn statement(self, c: usize, [payments, late_fee, new_balance, minimum_due, flags]: Statement) -> Example {
        let cut = self.dates[c][1];
        let fields = [("payments", payments), ("late_fee", late_fee), ("new_balance", new_balance), ("minimum_due", minimum_due), ("flags", flags)];
        self.since(cut, FIRST_STATEMENT + c as u32, &fields)
    }
    /// What a due test leaves in LEDGER slot 3, at the barrier of the day that follows the due day.
    fn tested(self, day: u32, [past_due, cycle_late_fee, posted_balance]: Charged) -> Example {
        self.at(day, LEDGER, &[("past_due", past_due), ("cycle_late_fee", cycle_late_fee), ("posted_balance", posted_balance)])
    }
    /// A row of the table "The end of each run", for account 0.
    fn ends(self, charged: Charged) -> Example {
        self.ends_for(LEDGER, charged)
    }
    fn ends_for(self, ledger: u32, [past_due, cycle_late_fee, posted_balance]: Charged) -> Example {
        let day = self.end();
        self.at(day, ledger, &[
            ("past_due", past_due),
            ("cycle_late_fee", cycle_late_fee),
            ("posted_balance", posted_balance),
            ("cycle_purchases", 0),
            ("cycle_payments", 0),
            ("payments_window", 0),
        ])
    }
    /// Payments of account 0 with the numbers from 0 on: day, second of the day, amount.
    fn paid(mut self, payments: &[(u32, u32, i64)]) -> Example {
        let numbered = payments.iter().zip(0..);
        self.payments = numbered.map(|(&(day, second, amount), number)| Payment { account: 0, number, day, second, before_checkpoint: false, amount }).collect();
        self
    }
    fn silent(mut self, after: (u32, u32), before: (u32, u32)) -> Example {
        self.silences.push(Silence { after, before });
        self
    }
    /// Year-to-date totals of an account: statement, cents.
    fn totals(mut self, account: u32, totals: &[(u32, u64)]) -> Example {
        self.totals.extend(totals.iter().map(|&(cycle, cents)| Total { account, cycle, cents }));
        self
    }
    /// The line of a statement of account 0, whole or its end.
    fn prints(mut self, cycle: u32, whole: bool, text: &'static str) -> Example {
        self.lines.push(Line { cycle, whole, text });
        self
    }
    fn fees(self, first: u32, repeat: u32) -> Example {
        Example { late_fees: [first, repeat], ..self }
    }
}

/// The 28 fee streams in the order of the rules, then the two wide ones.
pub fn fee_examples() -> Vec<Example> {
    let two_months = |id, purchase| Example::new(id, JAN, 60, 2, purchase).dated(&FROM_JANUARY[..2]);
    let jan_25 = on(JAN, 25);
    let feb_25 = on(FEB, 25);
    vec![
        f0_and_f1(),
        f2(),
        f3(),
        // The cases of two cycles.
        two_months("F4", 30_000)
            .first(30_000, 2_500)
            .tested(jan_25, [1, 2_500, 32_500])
            .statement(1, [0, 2_500, 32_500, 2_825, 1])
            .tested(feb_25, [1, 2_825, 35_325])
            .ends([1, 2_825, 35_325]),
        two_months("F5", 1_500)
            .first(1_500, 1_500)
            .tested(jan_25, [1, 1_500, 3_000])
            .statement(1, [0, 1_500, 3_000, 2_500, 1])
            .tested(feb_25, [1, 2_500, 5_500])
            .ends([1, 2_500, 5_500]),
        two_months("F6", 30_000)
            .paid(&[(on(JAN, 20), NOON, 2_499)])
            .first(30_000, 2_500)
            .tested(jan_25, [1, 2_500, 30_001])
            .statement(1, [2_499, 2_500, 30_001, 2_800, 1])
            .ends([1, 2_800, 32_801]),
        f7("F7", true),
        f7("F7-without-payment", false),
        f8(),
        f9("F9", 1),
        f9("F9-at-midnight", 0),
        f10("F10-2027", FEB_2027, 59, [[20_854, 20_855, 20_877], [20_882, 20_883, 20_905]], MAR_2027),
        f10("F10-2028", FEB, 60, [[21_219, 21_220, 21_242], [21_248, 21_249, 21_271]], on(FEB, 29)),
        f11(),
        // F12: the TICK at 2 February closes the due day and the cycle.
        two_months("F12", 600_000)
            .silent((on(JAN, 24), 23), (on(FEB, 2), 0))
            .statement(1, [0, 3_000, 603_000, 9_030, 1])
            .since(on(FEB, 2), FIRST_STATEMENT + 1, &[("previous_balance", 600_000)])
            .tested(on(FEB, 2), [0, 0, 603_000])
            .ends([1, 4_100, 607_100]),
        two_months("F13", 600_000)
            .paid(&[(on(JAN, 26), NOON, 6_000)])
            .silent((on(JAN, 24), 23), (on(FEB, 2), 0))
            .statement(1, [6_000, 0, 594_000, 5_940, 0])
            .ends([1, 3_000, 597_000]),
        two_months("F14", 600_000)
            .fees(0, 4_100)
            .at(jan_25, LEDGER, &[("past_due", 1), ("cycle_late_fee", 0)])
            .since(on(FEB, 2), FIRST_STATEMENT + 1, &[("flags", 1), ("late_fee", 0), ("new_balance", 600_000), ("minimum_due", 6_000)])
            .tested(feb_25, [1, 0, 600_000])
            .ends([1, 0, 600_000]),
        f15(),
        f16(),
        f17(),
        f18(),
        f19(),
        f20(),
        f21(),
        // F22, whose first amount is the greater one.
        two_months("F22", 600_000)
            .fees(4_100, 3_000)
            .first(600_000, 6_000)
            .at(jan_25, LEDGER, &[("cycle_late_fee", 4_100)])
            .statement(1, [0, 4_100, 604_100, 10_141, 1])
            .since(on(FEB, 2), FIRST_STATEMENT + 1, &[("previous_balance", 600_000)])
            .at(feb_25, LEDGER, &[("cycle_late_fee", 3_000), ("posted_balance", 607_100)])
            .prints(0, true, "statement account 0 cycle 0 closed 2028-01-01 due 2028-01-24 previous 0 purchases 600000 in 1 postings, new balance 600000, payments 0, minimum due 6000, late fee 0, fees this year 0, late fee up to 4100")
            .prints(1, true, "statement account 0 cycle 1 closed 2028-02-01 due 2028-02-24 previous 600000 purchases 0 in 0 postings, new balance 604100, payments 0, minimum due 10141, late fee 4100, fees this year 4100, late fee up to 4100 PAST_DUE")
            .ends([1, 3_000, 607_100]),
        two_months("F22-without-fees", 600_000)
            .fees(0, 0)
            .first(600_000, 6_000)
            .at(jan_25, LEDGER, &[("cycle_late_fee", 0)])
            .statement(1, [0, 0, 600_000, 6_000, 1])
            .since(on(FEB, 2), FIRST_STATEMENT + 1, &[("previous_balance", 600_000)])
            .at(feb_25, LEDGER, &[("cycle_late_fee", 0)])
            .prints(0, true, "statement account 0 cycle 0 closed 2028-01-01 due 2028-01-24 previous 0 purchases 600000 in 1 postings, new balance 600000, payments 0, minimum due 6000, late fee 0, fees this year 0, late fee up to 0")
            .prints(1, true, "statement account 0 cycle 1 closed 2028-02-01 due 2028-02-24 previous 600000 purchases 0 in 0 postings, new balance 600000, payments 0, minimum due 6000, late fee 0, fees this year 0, late fee up to 0 PAST_DUE")
            .ends([1, 0, 600_000]),
        // `proof-design.md` §9.4, the table of the wide cases: a row for account 0 and one for account 1.
        wide("wide-minimum", [3_000, 4_100], [
            [99_970, 3_000, 10_000_000, 103_000, 4_100, 10_004_100],
            [65_536, 3_000, 6_556_600, 68_566, 4_100, 6_560_700],
        ]),
        wide("wide-amount", [65_535, 65_535], [
            [99_970, 65_535, 10_062_535, 166_160, 65_535, 10_128_070],
            [65_536, 65_535, 6_619_135, 131_726, 65_535, 6_684_670],
        ]),
    ]
}

/// F0, the first fee, and F1, the run continued.
fn f0_and_f1() -> Example {
    Example::new("F0", JAN, 91, 3, 600_000)
        .dated(&FROM_JANUARY[..3])
        .first(600_000, 6_000)
        .tested(on(JAN, 25), [1, 3_000, 603_000])
        .at(on(JAN, 25), LEDGER, &[("cycle_purchases", 0)])
        .at(on(JAN, 25), AUTH, &[("open_to_buy", 397_000)])
        .statement(1, [0, 3_000, 603_000, 9_030, 1])
        .since(on(FEB, 2), FIRST_STATEMENT + 1, &[("previous_balance", 600_000)])
        .at(on(FEB, 2), LEDGER, &[("past_due", 0), ("cycle_late_fee", 0)])
        // F1.
        .tested(on(FEB, 25), [1, 4_100, 607_100])
        .statement(2, [0, 4_100, 607_100, 10_171, 1])
        .since(on(MAR, 2), FIRST_STATEMENT + 2, &[("previous_balance", 603_000)])
        .at(on(MAR, 25), LEDGER, &[("cycle_late_fee", 4_100), ("posted_balance", 611_200)])
        .totals(0, &[(1, 3_000), (2, 7_100)])
        .prints(0, false, "late fee 0, fees this year 0, late fee up to 4100")
        .prints(1, false, "late fee 3000, fees this year 3000, late fee up to 4100 PAST_DUE")
        .ends([1, 4_100, 611_200])
}

/// What F2 and F3 have in common: five payments, S1 to S6, and the fee for S0, which is that of F0.
fn nine_months(id: &'static str, further: &[(u32, u32, i64)]) -> Example {
    let five = [FEB, MAR, APR, MAY, JUN].map(|month| (on(month, 20), NOON, 10_000));
    Example::new(id, JAN, 274, 9, 600_000)
        .dated(&FROM_JANUARY)
        .paid(&[&five[..], further].concat())
        .tested(on(JAN, 25), [1, 3_000, 603_000])
        .statement(1, [0, 3_000, 603_000, 9_030, 1])
        .statement(2, [10_000, 0, 593_000, 5_930, 0])
        .statement(3, [10_000, 0, 583_000, 5_830, 0])
        .statement(4, [10_000, 0, 573_000, 5_730, 0])
        .statement(5, [10_000, 0, 563_000, 5_630, 0])
        .statement(6, [10_000, 0, 553_000, 5_530, 0])
}

fn f2() -> Example {
    let last = FIRST_STATEMENT + 8;
    nine_months("F2", &[])
        .at(on(JUL, 25), LEDGER, &[("cycle_late_fee", 4_100)])
        .statement(7, [0, 4_100, 557_100, 9_671, 1])
        .totals(0, &[(7, 7_100)])
        // Below the table of the ends: the due test of S7 fails too.
        .at(on(AUG, 25), LEDGER, &[("past_due", 1)])
        .since(on(SEP, 2), last, &[("late_fee", 4_100), ("new_balance", 561_200), ("minimum_due", 9_712), ("flags", 1)])
        .ends([1, 4_100, 565_300])
}

fn f3() -> Example {
    let last = FIRST_STATEMENT + 8;
    nine_months("F3", &[(on(JUL, 20), NOON, 10_000)])
        .statement(7, [10_000, 0, 543_000, 5_430, 0])
        .totals(0, &[(8, 6_000)])
        .at(on(AUG, 25), LEDGER, &[("cycle_late_fee", 3_000)])
        .since(on(SEP, 2), last, &[("late_fee", 3_000), ("new_balance", 546_000), ("minimum_due", 8_460), ("flags", 1)])
        .ends([1, 4_100, 550_100])
}

fn f7(id: &'static str, pays: bool) -> Example {
    let mut example = Example::new(id, JAN, 60, 2, 0);
    example.requests.clear();
    if pays {
        return example
            .paid(&[(JAN, 15 * 3_600 + 15 * 60, 10_000)])
            .dated_with(&FROM_JANUARY[..2], [0, 0, 10_000], [0, 0])
            .first(-10_000, 0)
            .tested(on(JAN, 25), [0, 0, -10_000])
            .statement(1, [0, 0, -10_000, 0, 0])
            .ends([0, 0, -10_000]);
    }
    // No row of a table: "`new_balance` 0 and `minimum_due` 0 on both statements, and no fee either".
    let end = example.end();
    example
        .dated_with(&FROM_JANUARY[..2], [0, 0, 0], [0, 0])
        .first(0, 0)
        .at(on(JAN, 25), LEDGER, &[("cycle_late_fee", 0)])
        .since(on(FEB, 2), FIRST_STATEMENT + 1, &[("late_fee", 0), ("new_balance", 0), ("minimum_due", 0)])
        .at(end, LEDGER, &[("cycle_purchases", 0), ("cycle_payments", 0), ("payments_window", 0)])
}

/// F8, the payment one second before the cut-off. The suite also runs its records at rules version 2.
pub fn f8() -> Example {
    Example::new("F8", JAN, 60, 2, 30_000)
        .dated(&FROM_JANUARY[..2])
        .paid(&[(on(JAN, 24), 86_399, 30_000)])
        .first(30_000, 2_500)
        .tested(on(JAN, 25), [0, 0, 0])
        .statement(1, [30_000, 0, 0, 0, 0])
        .ends([0, 0, 0])
}

/// F9: the payment this many seconds after 00:00 of 25 January.
fn f9(id: &'static str, second: u32) -> Example {
    Example::new(id, JAN, 60, 2, 30_000)
        .dated(&FROM_JANUARY[..2])
        .paid(&[(on(JAN, 25), second, 30_000)])
        .first(30_000, 2_500)
        .tested(on(JAN, 25), [1, 2_500, 32_500])
        // Credited by the TICK at 01:00.
        .tested(on(JAN, 26), [1, 2_500, 2_500])
        .statement(1, [30_000, 2_500, 2_500, 2_500, 1])
        .ends([1, 2_500, 5_000])
}

/// F10 in one of its two ranges; `charged` is the day whose TICK at 00:00 charges the fee.
fn f10(id: &'static str, start_day: u32, days: u32, dates: [[u32; 3]; 2], charged: u32) -> Example {
    let example = Example { cycle_day: 5, ..Example::new(id, start_day, days, 2, 600_000) };
    example
        .dated(&dates)
        .first(600_000, 6_000)
        .at(charged, LEDGER, &[("cycle_late_fee", 3_000)])
        .since(dates[1][1], FIRST_STATEMENT + 1, &[("late_fee", 3_000), ("new_balance", 603_000), ("minimum_due", 9_030), ("flags", 1)])
        .ends([1, 4_100, 607_100])
}

fn f11() -> Example {
    let row = |late_fee, new_balance, minimum_due| [("late_fee", late_fee), ("new_balance", new_balance), ("minimum_due", minimum_due)];
    Example::new("F11", OCT, 123, 4, 600_000)
        .dated(&FROM_OCTOBER)
        .first(600_000, 6_000)
        .at(on(OCT, 25), LEDGER, &[("cycle_late_fee", 3_000)])
        .since(on(NOV, 2), FIRST_STATEMENT + 1, &row(3_000, 603_000, 9_030))
        .at(on(NOV, 25), LEDGER, &[("cycle_late_fee", 4_100)])
        .since(on(DEC, 2), FIRST_STATEMENT + 2, &row(4_100, 607_100, 10_171))
        .at(on(DEC, 25), LEDGER, &[("cycle_late_fee", 4_100)])
        .since(on(JAN_2029, 2), FIRST_STATEMENT + 3, &row(4_100, 611_200, 10_212))
        .at(on(JAN_2029, 25), LEDGER, &[("cycle_late_fee", 4_100)])
        .totals(0, &[(0, 0), (1, 3_000), (2, 7_100), (3, 4_100)])
        .ends([1, 4_100, 615_300])
}

fn f15() -> Example {
    let mut example = Example::new("F15", JAN, 60, 2, 30_000);
    example.requests.push(Request { account: 0, number: 1, day: on(JAN, 3), amount: 600_000 });
    example
        .dated_with(&FROM_JANUARY[..2], [30_000, 1, 0], [600_000, 1])
        .at(on(JAN, 25), LEDGER, &[("cycle_late_fee", 2_500)])
        .since(on(FEB, 2), FIRST_STATEMENT + 1, &[("late_fee", 2_500), ("new_balance", 632_500), ("minimum_due", 8_825)])
        .at(on(FEB, 25), LEDGER, &[("cycle_late_fee", 4_100), ("posted_balance", 636_600)])
        .ends([1, 4_100, 636_600])
}

/// The records of F16 but for its payment: both accounts make one request at the same time.
fn two_accounts(id: &'static str, limit: i64, purchases: [i64; 2]) -> Example {
    let mut example = Example { limit, opened: 2, ..Example::new(id, JAN, 60, 2, purchases[0]) };
    example.requests.push(Request { account: 1, number: 0, day: JAN, amount: purchases[1] });
    // The sentence on `open_to_buy` for account 1, whose limit is the same.
    example.relations.push(Relation { from: on(JAN, 2), of: (AUTH + 1, "open_to_buy"), base: limit, sign: -1, other: (LEDGER_OF_1, "posted_balance") });
    example.dated(&FROM_JANUARY[..2])
}

fn f16() -> Example {
    let mut example = two_accounts("F16", 1_000_000, [600_000; 2]);
    example.payments = vec![Payment { account: 1, number: 0, day: on(JAN, 20), second: NOON, before_checkpoint: false, amount: 10_000 }];
    example
        .at(on(JAN, 25), LEDGER, &[("cycle_late_fee", 3_000)])
        .at(on(FEB, 25), LEDGER, &[("cycle_late_fee", 4_100)])
        .at(on(JAN, 25), LEDGER_OF_1, &[("cycle_late_fee", 0)])
        .since(on(FEB, 2), S1_OF_1, &[("payments", 10_000), ("late_fee", 0), ("new_balance", 590_000), ("minimum_due", 5_900)])
        .at(on(FEB, 25), LEDGER_OF_1, &[("cycle_late_fee", 3_000), ("posted_balance", 593_000)])
        // `proof-design.md` §9.4: a total belongs to one account.
        .totals(0, &[(1, 3_000)])
        .totals(1, &[(1, 0)])
        .ends([1, 4_100, 607_100])
        .ends_for(LEDGER_OF_1, [1, 3_000, 593_000])
}

fn f17() -> Example {
    Example::new("F17", JAN, 61, 3, 600_000)
        .silent((on(JAN, 24), 23), (on(MAR, 2), 0))
        .dated(&[[21_184, 21_185, 21_207], [21_215, 21_245, 21_267], [21_244, 21_245, 21_267]])
        .since(on(MAR, 2), FIRST_STATEMENT + 1, &[("late_fee", 3_000), ("new_balance", 603_000), ("minimum_due", 9_030), ("flags", 1)])
        .since(on(MAR, 2), FIRST_STATEMENT + 2, &[("late_fee", 0), ("new_balance", 603_000), ("minimum_due", 6_030), ("flags", 0)])
        .ends([0, 0, 603_000])
}

fn f18() -> Example {
    Example::new("F18", JAN, 60, 2, 600_000)
        .silent((JAN, 23), (on(JAN, 15), 0))
        .silent((on(JAN, 31), 23), (on(FEB, 26), 0))
        .dated(&[[21_184, 21_198, 21_238], [21_215, 21_240, 21_267]])
        // "No mark, no fee", neither in the ledger nor on the statement that would show them.
        .tested(on(FEB, 26), [0, 0, 600_000])
        .since(on(FEB, 26), FIRST_STATEMENT + 1, &[("late_fee", 0), ("flags", 0)])
        .ends([0, 0, 600_000])
}

fn f19() -> Example {
    let example = Example { cycle_day: 28, ..Example::new("F19", OCT, 123, 4, 600_000) };
    example
        .dated(&ON_THE_28TH)
        .since(21_517, FIRST_STATEMENT + 1, &[("late_fee", 3_000)])
        .since(21_547, FIRST_STATEMENT + 2, &[("late_fee", 4_100)])
        .since(21_578, FIRST_STATEMENT + 3, &[("late_fee", 4_100)])
        .totals(0, &[(0, 0), (1, 3_000), (2, 7_100), (3, 4_100)])
        .ends([0, 0, 611_200])
}

fn f20() -> Example {
    let mut example = Example::new("F20", JAN, 274, 9, 600_000)
        .fees(3_000, 0)
        .dated(&FROM_JANUARY)
        .since(on(FEB, 2), FIRST_STATEMENT + 1, &[("late_fee", 3_000), ("new_balance", 603_000)]);
    // "Every due test fails."
    for month in [JAN, FEB, MAR, APR, MAY, JUN, JUL, AUG, SEP] {
        example = example.at(on(month, 25), LEDGER, &[("past_due", 1)]);
    }
    for (c, [_, cut, _]) in FROM_JANUARY.into_iter().enumerate().take(8).skip(2) {
        example = example.since(cut, FIRST_STATEMENT + c as u32, &[("late_fee", 0), ("new_balance", 603_000), ("minimum_due", 6_030), ("flags", 1)]);
    }
    example
        .at(on(AUG, 25), LEDGER, &[("cycle_late_fee", 3_000)])
        .since(on(SEP, 2), FIRST_STATEMENT + 8, &[("late_fee", 3_000), ("new_balance", 606_000), ("minimum_due", 9_060), ("flags", 1)])
        .ends([1, 0, 606_000])
}

fn f21() -> Example {
    Example::new("F21", OCT, 123, 4, 600_000)
        .dated(&FROM_OCTOBER)
        .paid(&[(on(NOV, 20), NOON, 10_000), (on(DEC, 20), NOON, 10_000)])
        .statement(1, [0, 3_000, 603_000, 9_030, 1])
        .statement(2, [10_000, 0, 593_000, 5_930, 0])
        .statement(3, [10_000, 0, 583_000, 5_830, 0])
        .at(on(JAN_2029, 25), LEDGER, &[("cycle_late_fee", 4_100), ("posted_balance", 587_100)])
        .totals(0, &[(1, 3_000), (2, 3_000), (3, 0)])
        .ends([1, 4_100, 587_100])
}

/// A wide case. A row: `minimum_due` of S0, the fee of 25 January, `new_balance` and `minimum_due` of S1, the fee of
/// 25 February, `posted_balance` at the end.
fn wide(id: &'static str, late_fees: [u32; 2], rows: [[i64; 6]; 2]) -> Example {
    let mut example = two_accounts(id, 20_000_000, [9_997_000, 6_553_600]).fees(late_fees[0], late_fees[1]);
    let end = example.end();
    for ([minimum, first, balance, next_minimum, repeat, posted], [ledger, s0, s1]) in
        rows.into_iter().zip([[LEDGER, FIRST_STATEMENT, FIRST_STATEMENT + 1], [LEDGER_OF_1, S0_OF_1, S1_OF_1]])
    {
        example = example
            .since(on(JAN, 2), s0, &[("minimum_due", minimum)])
            .at(on(JAN, 25), ledger, &[("cycle_late_fee", first)])
            .since(on(FEB, 2), s1, &[("new_balance", balance), ("minimum_due", next_minimum)])
            .at(on(FEB, 25), ledger, &[("cycle_late_fee", repeat)])
            .at(end, ledger, &[("posted_balance", posted)]);
    }
    example
}

/// A payment of a case of §10.4: day of January, hour, minute, second, number, amount.
type Listed = (u32, u32, u32, u32, u16, i64);

/// What the tables of §10.4 give for a barrier in LEDGER slot 3.
impl Example {
    /// Parameters and records of §10.4: those of §10.3 over 60 days with a purchase of 600,000 and these payments.
    fn overtaken(id: &'static str, payments: &[Listed]) -> Example {
        Example::overtaken_with(id, 600_000, 6_000, payments)
    }
    fn overtaken_with(id: &'static str, purchase: i64, minimum: i64, payments: &[Listed]) -> Example {
        let mut example = Example::new(id, JAN, 60, 2, purchase).dated(&FROM_JANUARY[..2]);
        example.payments = payments
            .iter()
            .map(|&(day, hour, minute, second, number, amount)| {
                Payment { account: 0, number, day: on(JAN, day), second: hour * 3_600 + minute * 60 + second, before_checkpoint: false, amount }
            })
            .collect();
        example.since(on(JAN, 2), FIRST_STATEMENT, &[("minimum_due", minimum)])
    }
    /// First table: `payments_owed` and `payment_next` directly after a payment, at the barrier of this day of January.
    /// No record between the two changes them. `payments_window` is emptied by the TICK that ends the hour.
    fn owes(self, day: u32, payments_owed: i64, payment_next: i64) -> Example {
        self.at(on(JAN, day), LEDGER, &[("payments_owed", payments_owed), ("payment_next", payment_next)])
    }
    /// Second table: `cycle_payments`, `posted_balance`, `payments_owed`, `past_due`, `cycle_late_fee`.
    fn credits(self, day: u32, [cycle_payments, posted_balance, payments_owed, past_due, cycle_late_fee]: [i64; 5]) -> Example {
        self.at(on(JAN, day), LEDGER, &[
            ("cycle_payments", cycle_payments),
            ("posted_balance", posted_balance),
            ("payments_owed", payments_owed),
            ("past_due", past_due),
            ("cycle_late_fee", cycle_late_fee),
            ("payments_window", 0),
        ])
    }
    /// Third table: S1, then `payments_owed`, `payment_next`, `past_due`, `cycle_late_fee`, `posted_balance` at the end.
    fn closes(self, s1: Statement, [payments_owed, payment_next, past_due, cycle_late_fee, posted_balance]: [i64; 5]) -> Example {
        let end = self.end();
        self.statement(1, s1).at(end, LEDGER, &[
            ("payments_owed", payments_owed),
            ("payment_next", payment_next),
            ("past_due", past_due),
            ("cycle_late_fee", cycle_late_fee),
            ("posted_balance", posted_balance),
            ("payments_window", 0),
            ("cycle_payments", 0),
        ])
    }
}

/// The 17 streams of the cases of overtaken payments, in the order of the rules.
pub fn overtaken_examples() -> Vec<Example> {
    // S1 and the end of the run where 7,000 were credited in January.
    let s1 = [7_000, 0, 593_000, 5_930, 0];
    let mut t8 = Example::overtaken("T8", &[(11, 0, 0, 0, 1, 1_000), (11, 0, 30, 0, 0, 6_000)]);
    // Directly after the TICK at 00:00 and before its CHECKPOINT.
    t8.payments[0].before_checkpoint = true;
    let mut t4 = Example::overtaken("T4", &[
        (10, 12, 10, 0, 0, 1_000),
        (11, 12, 10, 0, 2, 1_000),
        (12, 12, 10, 0, 3, 1_000),
        (13, 12, 10, 0, 4, 1_000),
        (14, 12, 10, 0, 5, 1_000),
        (15, 12, 10, 0, 6, 1_000),
        (16, 12, 10, 0, 7, 1_000),
    ]);
    for (day, owed, next) in [(11, 0, 1), (12, 1, 3), (13, 2, 4), (14, 4, 5), (15, 8, 6), (16, 16, 7), (17, 0, 8)] {
        // "Each credits 1,000."
        let credited = 1_000 * (i64::from(day) - 10);
        t4 = t4.owes(day, owed, next).at(on(JAN, day), LEDGER, &[("cycle_payments", credited), ("posted_balance", 600_000 - credited), ("payments_window", 0)]);
    }
    vec![
        Example::overtaken("T1", &[(10, 12, 10, 0, 1, 1_000), (10, 12, 20, 0, 0, 6_000)])
            .owes(11, 0, 2)
            .credits(11, [7_000, 593_000, 0, 0, 0])
            .closes(s1, [0, 2, 1, 3_000, 596_000]),
        Example::overtaken("T2", &[(10, 12, 10, 0, 6, 1_000), (10, 12, 20, 0, 5, 2_000), (10, 12, 30, 0, 1, 4_000), (10, 12, 40, 0, 0, 8_000)])
            .owes(11, 14, 7)
            .credits(11, [7_000, 593_000, 14, 0, 0])
            .closes(s1, [14, 7, 1, 3_000, 596_000]),
        Example::overtaken("T3a", &[(10, 12, 10, 0, 9, 1_000), (10, 12, 20, 0, 15, 2_000), (10, 12, 30, 0, 10, 4_000)])
            .owes(11, 15, 16)
            .credits(11, [7_000, 593_000, 15, 0, 0])
            .closes(s1, [15, 16, 1, 3_000, 596_000]),
        Example::overtaken("T3b", &[(10, 12, 10, 0, 9, 1_000), (10, 12, 20, 0, 16, 2_000), (10, 12, 30, 0, 10, 4_000)])
            .owes(11, 31, 17)
            .credits(11, [3_000, 597_000, 31, 0, 0])
            .closes([3_000, 3_000, 600_000, 9_000, 1], [31, 17, 1, 4_100, 604_100]),
        t4.credits(17, [7_000, 593_000, 0, 0, 0]).closes(s1, [0, 8, 1, 3_000, 596_000]),
        Example::overtaken("T5", &[
            (10, 12, 10, 0, 0, 1_000),
            (10, 12, 11, 0, 2, 2_000),
            (10, 12, 12, 0, 5, 4_000),
            (10, 12, 13, 0, 1, 8_000),
            (10, 12, 14, 0, 4, 16_000),
            (10, 12, 15, 0, 3, 32_000),
        ])
        .owes(11, 0, 6)
        .credits(11, [63_000, 537_000, 0, 0, 0])
        .closes([63_000, 0, 537_000, 5_370, 0], [0, 6, 1, 3_000, 540_000]),
        Example::overtaken("T6a", &[(10, 12, 10, 0, 1, 1_000), (24, 23, 59, 59, 0, 6_000)])
            .owes(11, 1, 2)
            .credits(11, [1_000, 599_000, 1, 0, 0])
            .owes(25, 0, 2)
            .credits(25, [7_000, 593_000, 0, 0, 0])
            .closes(s1, [0, 2, 1, 3_000, 596_000]),
        Example::overtaken("T6b", &[(10, 12, 10, 0, 1, 1_000), (25, 0, 0, 1, 0, 6_000)])
            .owes(11, 1, 2)
            .credits(11, [1_000, 599_000, 1, 0, 0])
            .credits(25, [1_000, 602_000, 1, 1, 3_000])
            .owes(26, 0, 2)
            .credits(26, [7_000, 596_000, 0, 1, 3_000])
            .closes([7_000, 3_000, 596_000, 8_960, 1], [0, 2, 1, 4_100, 600_100]),
        Example::overtaken("T7", &[(10, 12, 10, 0, 1, 1_000), (11, 9, 10, 0, 0, 6_000)])
            .owes(11, 1, 2)
            .credits(11, [1_000, 599_000, 1, 0, 0])
            .owes(12, 0, 2)
            .credits(12, [7_000, 593_000, 0, 0, 0])
            .closes(s1, [0, 2, 1, 3_000, 596_000]),
        // The savepoint between the two payments holds the sum and the owed number together.
        t8.owes(11, 1, 2)
            .at(on(JAN, 11), LEDGER, &[("payments_window", 1_000)])
            .owes(12, 0, 2)
            .credits(12, [7_000, 593_000, 0, 0, 0])
            .closes(s1, [0, 2, 1, 3_000, 596_000]),
        Example::overtaken("T9a", &[(10, 12, 10, 0, 2, 1_000), (10, 12, 20, 0, 0, 2_000), (10, 12, 30, 0, 1, 3_000)])
            .owes(11, 0, 3)
            .credits(11, [6_000, 594_000, 0, 0, 0])
            .closes([6_000, 0, 594_000, 5_940, 0], [0, 3, 1, 3_000, 597_000]),
        Example::overtaken("T9b", &[(10, 12, 10, 0, 2, 1_000), (10, 12, 20, 0, 1, 3_000), (10, 12, 30, 0, 0, 2_000)])
            .owes(11, 0, 3)
            .credits(11, [6_000, 594_000, 0, 0, 0])
            .closes([6_000, 0, 594_000, 5_940, 0], [0, 3, 1, 3_000, 597_000]),
        Example::overtaken("T10", &[
            (10, 12, 10, 0, 1, 1_000),
            (10, 12, 20, 0, 0, 6_000),
            (10, 12, 30, 0, 0, 6_000),
            (10, 12, 40, 0, 0, 9_000),
            (10, 12, 50, 0, 1, 1_000),
        ])
        .owes(11, 0, 2)
        .credits(11, [7_000, 593_000, 0, 0, 0])
        .closes(s1, [0, 2, 1, 3_000, 596_000]),
        Example::overtaken("T11", &[
            (10, 12, 10, 0, 65_534, 1_000),
            (10, 12, 20, 0, 65_533, 2_000),
            (10, 12, 30, 0, 65_529, 4_000),
            (10, 12, 40, 0, 65_528, 8_000),
        ])
        .owes(11, 14, 65_535)
        .credits(11, [7_000, 593_000, 14, 0, 0])
        .closes(s1, [14, 65_535, 1, 3_000, 596_000]),
        Example::overtaken_with("T12", 30_000, 2_500, &[(10, 12, 10, 0, 5, 2_500), (10, 12, 20, 0, 3, 1_000), (10, 12, 30, 0, 4, 1_000)])
            .owes(11, 28, 6)
            .credits(11, [4_500, 25_500, 28, 0, 0])
            .closes([4_500, 0, 25_500, 2_500, 0], [28, 6, 1, 2_500, 28_000]),
        Example::overtaken("T13", &[(10, 12, 10, 0, 9, 1_000), (10, 12, 20, 0, 2, 2_000), (10, 12, 30, 0, 0, 4_000)])
            .owes(11, 31, 10)
            .credits(11, [1_000, 599_000, 31, 0, 0])
            .closes([1_000, 3_000, 602_000, 9_020, 1], [31, 10, 1, 4_100, 606_100]),
        Example::overtaken("T14", &[(10, 12, 10, 0, 3, 1_000), (10, 12, 20, 0, 0, 6_000)])
            .owes(11, 3, 4)
            .credits(11, [7_000, 593_000, 3, 0, 0])
            .closes(s1, [3, 4, 1, 3_000, 596_000]),
    ]
}

/// T8: the day of the barrier between its two payments, and the bytes 32 to 39 of LEDGER slot 3 there.
pub const T8_SAVEPOINT: (u32, [u8; 8]) = (on(JAN, 11), [0xe8, 0x03, 0x00, 0x00, 0x00, 0x08, 0x02, 0x00]);
