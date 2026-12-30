// lane: ops
//! Test inputs built by hand. Ids, offsets, codes and bounds are written out here from
//! `rules-design.md` §2 to §4, so that a wrong constant in `wire` cannot hide behind itself. The one item
//! of `wire` used is `RunConstants::new`, which the operators' constructors need.

use nanocrick::{OpCtx, Operator, StateTable, Verdict, WireRecord};
use nc_abi::bytemuck::{self, Zeroable};
use nc_datagen::SplitMix64;
use nc_gym_card::ops::{chain, CardEdge, CardIssuer, CardLimit, CardNetwork};
use nc_gym_card::wire::{RunConstants, RunParams};

pub const PASS: Verdict = 0;
pub const EMIT: Verdict = 1;
pub const DROP: Verdict = 2;
pub const REJECT: Verdict = 3;

/// `category_code` of the four record kinds of rules version 1 (§3.2).
pub const ACCOUNT_OPEN: u16 = 1;
pub const AUTH_DECIDE: u16 = 2;
pub const AUTH_RECORD: u16 = 3;
pub const CLEARING: u16 = 4;
pub const KINDS: [u16; 4] = [ACCOUNT_OPEN, AUTH_DECIDE, AUTH_RECORD, CLEARING];
pub const PAYMENT_KINDS: [u16; 3] = [AUTH_DECIDE, AUTH_RECORD, CLEARING];
/// `category_code` of the kind that rules version 2 adds. The three kinds above it are legs of a card
/// payment; this one is money the cardholder sends.
pub const PAYMENT: u16 = 5;
pub const KINDS_2: [u16; 5] = [ACCOUNT_OPEN, AUTH_DECIDE, AUTH_RECORD, CLEARING, PAYMENT];

/// `category_code` of the kind that rules version 5 adds: an account's request limit.
pub const LIMIT_SET: u16 = 6;
pub const KINDS_5: [u16; 6] = [ACCOUNT_OPEN, AUTH_DECIDE, AUTH_RECORD, CLEARING, PAYMENT, LIMIT_SET];

/// An operator's name and the slot bytes and scratch bytes it owns (`engine-design.md` §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owns {
    pub name: &'static str,
    pub mask: u64,
    pub scratch: u32,
}
const EDGE: Owns = Owns { name: "card.edge", mask: 0, scratch: 0 };
const NETWORK: Owns = Owns { name: "card.network", mask: 0x0000_00FF_0000_0000, scratch: 1 << 1 };
const LIMIT: Owns = Owns { name: "card.limit", mask: 0x0000_FF00_0000_0000, scratch: 1 << 2 };
const ISSUER: Owns = Owns { name: "card.issuer", mask: 0x0000_0000_FFFF_FFFF, scratch: 0 };
/// The chain of a rules version in its order (`engine-design.md` §2).
pub fn chain_of(rules_version: u32) -> &'static [Owns] {
    if rules_version >= 5 {
        &[EDGE, NETWORK, LIMIT, ISSUER]
    } else {
        &[EDGE, NETWORK, ISSUER]
    }
}

/// Seconds from `OPEN_NS` to the timestamp the leg builders use: 09:30 on the first day of the range.
pub const LEG_SECOND: u32 = 120_600;
pub const SECOND: u64 = 1_000_000_000;
pub const DAY: u64 = 86_400 * SECOND;

/// Run parameters with the statement count written down by hand, and the id plan of §2.4.
#[derive(Clone, Copy)]
pub struct World {
    pub a: u32,
    pub c: u32,
    pub n: u32,
    pub i: u32,
    pub start_day: u32,
    pub days: u32,
    /// The rules version, 1 unless [`World::at`] says otherwise.
    pub r: u32,
    pub constants: RunConstants,
}

impl World {
    pub fn new(a: u32, start_day: u32, days: u32, n: u32, i: u32, c: u32) -> World {
        let params = RunParams { accounts: a, start_day, days, approvals: n, issuers: i, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 0xCA4D };
        let constants = RunConstants::new(&params).expect("the parameters are in range");
        World { a, c, n, i, start_day, days, r: 1, constants }
    }
    /// The same world under rules version `r`, with late fees of 0.
    pub fn at(self, r: u32) -> World {
        self.with_fees(r, 0, 0)
    }
    pub fn with_fees(self, r: u32, late_fee_first: u32, late_fee_repeat: u32) -> World {
        let params = RunParams {
            accounts: self.a,
            start_day: self.start_day,
            days: self.days,
            approvals: self.n,
            issuers: self.i,
            rules_version: r,
            late_fee_first,
            late_fee_repeat,
            hold_days: 7,
            run_tag: 0xCA4D,
        };
        World { r, constants: RunConstants::new(&params).expect("the parameters are in range"), ..self }
    }
    /// The same run with another term of a hold.
    pub fn with_hold_days(self, hold_days: u32) -> World {
        let params = RunParams { hold_days, ..*self.constants.params() };
        World { constants: RunConstants::new(&params).expect("the parameters are in range"), ..self }
    }
    /// Five accounts, forty requests each, three issuers, January and February 2028 (two statements).
    /// AUTH 1 to 5, LEDGER 6 to 10, STATEMENT 11 to 20, APPROVAL 21 to 220; 221 slots.
    pub fn small() -> World {
        World::new(5, 21_184, 60, 40, 3, 2)
    }
    /// The rules' slice (§2.1): the world of the known-answer record.
    pub fn slice() -> World {
        World::new(1_000, 21_184, 31, 256, 4, 1)
    }
    /// One account with the greatest number of requests.
    pub fn deep() -> World {
        World::new(1, 21_184, 31, 65_535, 1, 1)
    }
    /// Slot ids close to `2^32`: `slot_count` = 1 + 65,536 × 65,535 = 4,294,901,761.
    pub fn wide() -> World {
        World::new(65_536, 21_184, 31, 65_532, 65_535, 1)
    }

    pub fn auth(&self, a: u32) -> u32 {
        1 + a
    }
    pub fn ledger(&self, a: u32) -> u32 {
        1 + self.a + a
    }
    pub fn approval(&self, a: u32, n: u32) -> u32 {
        let (big_a, c, big_n) = (u64::from(self.a), u64::from(self.c), u64::from(self.n));
        (1 + 2 * big_a + big_a * c + u64::from(a) * big_n + u64::from(n)) as u32
    }
    pub fn slot_count(&self) -> u64 {
        1 + u64::from(self.a) * (2 + u64::from(self.c) + u64::from(self.n))
    }
    pub fn issuer(&self, a: u32) -> u16 {
        (1 + a % self.i) as u16
    }
    pub fn open_ns(&self) -> u64 {
        (u64::from(self.start_day) - 1) * DAY
    }
    pub fn end_ns(&self) -> u64 {
        (u64::from(self.start_day) + u64::from(self.days)) * DAY
    }

    /// A well addressed, sealed `ACCOUNT_OPEN`.
    pub fn opening(&self, a: u32, limit: i64, cycle_day: u8) -> WireRecord {
        let mut r = self.blank(ACCOUNT_OPEN, self.auth(a), limit);
        r.payload[0] = cycle_day;
        sealed(r)
    }
    /// A well addressed, sealed payment leg with the account's issuer, merchant 77, category 5411.
    pub fn leg(&self, kind: u16, a: u32, n: u32, amount: i64) -> WireRecord {
        let domain = if kind == AUTH_DECIDE { self.auth(a) } else { self.approval(a, n) };
        let mut r = self.blank(kind, domain, amount);
        r.payload[0..4].copy_from_slice(&self.auth(a).to_le_bytes());
        r.payload[4..8].copy_from_slice(&self.approval(a, n).to_le_bytes());
        r.payload[8..12].copy_from_slice(&77u32.to_le_bytes());
        r.payload[12..14].copy_from_slice(&5411u16.to_le_bytes());
        r.payload[14..16].copy_from_slice(&self.issuer(a).to_le_bytes());
        sealed(r)
    }
    /// A well addressed, sealed `PAYMENT` of `amount` cents to account `a` with payment number `m`.
    pub fn payment(&self, a: u32, m: u16, amount: i64) -> WireRecord {
        let mut r = self.blank(PAYMENT, self.ledger(a), amount);
        r.payload[0..4].copy_from_slice(&self.auth(a).to_le_bytes());
        r.payload[4..6].copy_from_slice(&m.to_le_bytes());
        sealed(r)
    }
    /// A well addressed, sealed `LIMIT_SET` for account `a`.
    pub fn limit(&self, a: u32, limit: i64) -> WireRecord {
        sealed(self.blank(LIMIT_SET, self.auth(a), limit))
    }
    /// A well addressed record of any kind.
    pub fn record(&self, kind: u16, a: u32, n: u32, amount: i64) -> WireRecord {
        if kind == ACCOUNT_OPEN {
            self.opening(a, amount, 15)
        } else if kind == PAYMENT {
            self.payment(a, n as u16, amount)
        } else if kind == LIMIT_SET {
            self.limit(a, amount)
        } else {
            self.leg(kind, a, n, amount)
        }
    }
    fn blank(&self, kind: u16, domain: u32, primary: i64) -> WireRecord {
        let mut r = WireRecord::zeroed();
        r.sequence_id = 1_008;
        r.timestamp_ns = self.open_ns() + u64::from(LEG_SECOND) * SECOND;
        r.domain_id = domain;
        r.category_code = kind;
        r.status_flag = 0x01;
        r.layout_id = 0xA0;
        r.primary_value = primary;
        r
    }

    /// A record that passes the host checks and may break any application check: a well addressed one
    /// with up to three fields replaced, or nothing but noise.
    pub fn any_record(&self, rng: &mut SplitMix64) -> WireRecord {
        let a = below(rng, self.a);
        let n = below(rng, self.n);
        let kinds: &[u16] = match self.r {
            1 => &KINDS,
            2..=4 => &KINDS_2,
            _ => &KINDS_5,
        };
        let kind = pick(rng, kinds);
        let greatest = if kind == LIMIT_SET { 65_535 } else { 99_999_999 };
        let mut r = self.record(kind, a, n, 1 + (rng.next() % greatest) as i64);
        let edits = rng.next() % 4;
        for _ in 0..edits {
            match rng.next() % 12 {
                0 => r.timestamp_ns = pick(rng, &[0, self.open_ns().wrapping_sub(1), self.open_ns(), self.end_ns() - 1, self.end_ns(), u64::MAX]),
                1 => r.domain_id = (rng.next() % self.slot_count()) as u32,
                2 if self.r >= 5 => r.category_code = pick(rng, &[0, 1, 2, 3, 4, 5, 6, 7, 0x0106, 0x0200, u16::MAX]),
                2 => r.category_code = pick(rng, &[0, 1, 2, 3, 4, 5, 257, 0x0200, u16::MAX]),
                3 => r.primary_value = pick(rng, &[i64::MIN, -1, 0, 1, 99_999_999, 100_000_000, i64::MAX]),
                4 => r.secondary_value = rng.next(),
                5 => set_u32(&mut r, 0, pick(rng, &[0, 1, self.a, self.a + 1, u32::MAX])),
                6 => set_u32(&mut r, 4, pick(rng, &[0, 1, self.approval(0, 0), self.approval(0, 0) - 1, u32::MAX])),
                7 => {
                    let approval = self.approval(below(rng, self.a), below(rng, self.n));
                    set_u32(&mut r, 4, approval)
                }
                8 => set_u16(&mut r, 14, rng.next() as u16),
                9 => r.payload[(rng.next() % 64) as usize] = rng.next() as u8,
                10 => r.sequence_id = rng.next(),
                _ => {
                    for word in r.payload.chunks_exact_mut(8) {
                        word.copy_from_slice(&rng.next().to_le_bytes());
                    }
                    r.timestamp_ns = rng.next();
                    r.primary_value = rng.next() as i64;
                }
            }
        }
        r = sealed(r);
        if rng.next() % 16 == 0 {
            r.record_flags = 0;
            r.record_crc32 = rng.next() as u32;
        }
        r
    }
}

/// Sets `CRC_PRESENT` and the matching CRC.
pub fn sealed(mut r: WireRecord) -> WireRecord {
    r.record_flags = 0x01;
    r.record_crc32 = nc_abi::record_crc32(&r);
    r
}
/// The record with one change, sealed again.
pub fn edited(r: &WireRecord, change: impl FnOnce(&mut WireRecord)) -> WireRecord {
    let mut r = *r;
    change(&mut r);
    sealed(r)
}
pub fn set_u32(r: &mut WireRecord, at: usize, v: u32) {
    r.payload[at..at + 4].copy_from_slice(&v.to_le_bytes());
}
pub fn set_u16(r: &mut WireRecord, at: usize, v: u16) {
    r.payload[at..at + 2].copy_from_slice(&v.to_le_bytes());
}
pub fn bytes(r: &WireRecord) -> [u8; 128] {
    bytemuck::cast(*r)
}
pub fn from_hex(hex: &str) -> WireRecord {
    let digits: Vec<u8> = hex.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    assert_eq!(digits.len(), 256, "a record is 256 hex digits");
    let mut out = [0u8; 128];
    for (o, pair) in out.iter_mut().zip(digits.chunks_exact(2)) {
        *o = u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap();
    }
    bytemuck::pod_read_unaligned(&out)
}

pub fn below(rng: &mut SplitMix64, bound: u32) -> u32 {
    (rng.next() % u64::from(bound)) as u32
}
pub fn pick<T: Copy>(rng: &mut SplitMix64, from: &[T]) -> T {
    from[(rng.next() % from.len() as u64) as usize]
}
/// 64 bytes of noise, of zeros, of ones, or noise with a plausible `status` or `legs` in front.
pub fn any_slot(rng: &mut SplitMix64) -> [u8; 64] {
    let mut s = [0u8; 64];
    let shape = rng.next() % 8;
    if shape == 0 {
        return s;
    }
    if shape == 1 {
        return [0xFF; 64];
    }
    for word in s.chunks_exact_mut(8) {
        word.copy_from_slice(&rng.next().to_le_bytes());
    }
    if shape < 6 {
        s[0] = (rng.next() % 4) as u8;
    }
    if shape < 4 {
        // A window that the small world's request numbers can fall into, with a sparse log.
        s[2..4].copy_from_slice(&((rng.next() % 40) as u16).to_le_bytes());
        let sparse = rng.next() & rng.next() & rng.next();
        s[16..24].copy_from_slice(&sparse.to_le_bytes());
    }
    s
}

/// An AUTH slot (§4.3; WIRE-103).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Auth {
    pub status: u8,
    pub cycle_day: u8,
    pub window_base: u16,
    pub window_next: u16,
    pub open_to_buy: i64,
    pub decision_log: u64,
    pub credit_limit: u32,
    pub holds_window: u32,
}

impl Auth {
    /// An open account with nothing asked yet.
    pub fn open(limit: u32) -> Auth {
        Auth { status: 1, cycle_day: 15, open_to_buy: i64::from(limit), credit_limit: limit, ..Auth::default() }
    }
    pub fn bytes(&self) -> [u8; 64] {
        let mut s = [0u8; 64];
        s[0] = self.status;
        s[1] = self.cycle_day;
        s[2..4].copy_from_slice(&self.window_base.to_le_bytes());
        s[4..6].copy_from_slice(&self.window_next.to_le_bytes());
        s[8..16].copy_from_slice(&self.open_to_buy.to_le_bytes());
        s[16..24].copy_from_slice(&self.decision_log.to_le_bytes());
        s[24..28].copy_from_slice(&self.credit_limit.to_le_bytes());
        s[28..32].copy_from_slice(&self.holds_window.to_le_bytes());
        s
    }
    pub fn read(s: &[u8; 64]) -> Auth {
        Auth {
            status: s[0],
            cycle_day: s[1],
            window_base: u16_at(s, 2),
            window_next: u16_at(s, 4),
            open_to_buy: u64_at(s, 8) as i64,
            decision_log: u64_at(s, 16),
            credit_limit: u32_at(s, 24),
            holds_window: u32_at(s, 28),
        }
    }
}

/// The two fields intake writes on a LEDGER slot at rules version 2 (§4.4): `payments_window`, six
/// bytes from 32, and `payment_next`, two bytes from 38.
pub fn payments_of(s: &[u8; 64]) -> (u64, u16) {
    (u64::from(u32_at(s, 32)) | u64::from(u16_at(s, 36)) << 32, u16_at(s, 38))
}
/// The slot with these two fields replaced and every other byte as it was.
pub fn with_payments(slot: &[u8; 64], payments_window: u64, payment_next: u16) -> [u8; 64] {
    assert!(payments_window < 1 << 48, "payments_window has 48 bits");
    let mut s = *slot;
    s[32..38].copy_from_slice(&payments_window.to_le_bytes()[..6]);
    s[38..40].copy_from_slice(&payment_next.to_le_bytes());
    s
}

/// The three fields of the request limit on an AUTH slot of rules version 5 (`mid-year-rule-design.md` §3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Limited {
    pub request_limit: u16,
    pub cycle_requests: u16,
    pub limit_next: u16,
}
impl Limited {
    pub fn read(s: &[u8; 64]) -> Limited {
        Limited { request_limit: u16_at(s, 40), cycle_requests: u16_at(s, 42), limit_next: u16_at(s, 44) }
    }
    /// The slot with these fields and every other byte as it was.
    pub fn on(self, slot: &[u8; 64]) -> [u8; 64] {
        let mut s = *slot;
        s[40..42].copy_from_slice(&self.request_limit.to_le_bytes());
        s[42..44].copy_from_slice(&self.cycle_requests.to_le_bytes());
        s[44..46].copy_from_slice(&self.limit_next.to_le_bytes());
        s
    }
}

/// An APPROVAL slot (§4.6; WIRE-106).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Approval {
    pub legs: u8,
    pub mcc: u16,
    pub request_amount: u32,
    pub request_s: u32,
    pub merchant: u32,
    pub clearing_amount: u32,
    pub clearing_s: u32,
    pub state: u8,
    pub response: u8,
    pub flags: u8,
    pub hold: u32,
    pub posted: u32,
    pub settled_s: u32,
}

impl Approval {
    pub fn bytes(&self) -> [u8; 64] {
        let mut s = [0u8; 64];
        s[0] = self.legs;
        s[2..4].copy_from_slice(&self.mcc.to_le_bytes());
        s[4..8].copy_from_slice(&self.request_amount.to_le_bytes());
        s[8..12].copy_from_slice(&self.request_s.to_le_bytes());
        s[12..16].copy_from_slice(&self.merchant.to_le_bytes());
        s[16..20].copy_from_slice(&self.clearing_amount.to_le_bytes());
        s[20..24].copy_from_slice(&self.clearing_s.to_le_bytes());
        s[48] = self.state;
        s[49] = self.response;
        s[50] = self.flags;
        s[52..56].copy_from_slice(&self.hold.to_le_bytes());
        s[56..60].copy_from_slice(&self.posted.to_le_bytes());
        s[60..64].copy_from_slice(&self.settled_s.to_le_bytes());
        s
    }
    /// Every combination of `state`, `response` and one flag that a slot might hold, with settled figures.
    pub fn settled_shapes() -> Vec<Approval> {
        let mut all = Vec::new();
        for state in 0..=3 {
            for response in [0, 1, 2, 3, 4, 15] {
                for flags in 0..=3 {
                    all.push(Approval { state, response, flags, hold: 11, posted: 22, settled_s: 33, ..Approval::default() });
                }
            }
        }
        all
    }
}

pub fn u16_at(s: &[u8; 64], at: usize) -> u16 {
    u16::from_le_bytes([s[at], s[at + 1]])
}
pub fn u32_at(s: &[u8; 64], at: usize) -> u32 {
    u32::from_le_bytes([s[at], s[at + 1], s[at + 2], s[at + 3]])
}
pub fn u64_at(s: &[u8; 64], at: usize) -> u64 {
    u64::from(u32_at(s, at)) | u64::from(u32_at(s, at + 4)) << 32
}

fn context(index: usize, count: usize, epoch_id: u64) -> OpCtx {
    OpCtx { epoch_id, op_index: index as u32, op_count: count as u32, abi_version: 1, _reserved: 0 }
}

/// What one operator did with one record and one slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Did {
    pub verdict: Verdict,
    pub record: WireRecord,
    pub slot: [u8; 64],
}

/// One operator alone, called on slots made up by the test. Every call checks that nothing outside the
/// bytes the design gives the operator has changed.
pub struct Bench {
    op: Box<dyn Operator>,
    owns: Owns,
    index: usize,
    count: usize,
    table: StateTable,
}

impl Bench {
    pub fn edge(w: &World) -> Bench {
        Bench::of(w, Box::new(CardEdge::new(w.constants)), EDGE)
    }
    pub fn network(w: &World) -> Bench {
        Bench::of(w, Box::new(CardNetwork::new(w.constants)), NETWORK)
    }
    pub fn limit(w: &World) -> Bench {
        Bench::of(w, Box::new(CardLimit::new(w.constants)), LIMIT)
    }
    pub fn issuer(w: &World) -> Bench {
        Bench::of(w, Box::new(CardIssuer::new(w.constants)), ISSUER)
    }
    /// Every operator of the chain of `w`, in its order.
    pub fn all(w: &World) -> Vec<Bench> {
        let mut all = vec![Bench::edge(w), Bench::network(w), Bench::issuer(w)];
        if w.r >= 5 {
            all.insert(2, Bench::limit(w));
        }
        all
    }
    fn of(w: &World, op: Box<dyn Operator>, owns: Owns) -> Bench {
        let chain = chain_of(w.r);
        let index = chain.iter().position(|o| *o == owns).expect("an operator of the chain");
        // Three slots: the call uses the middle one, so a write beside it shows.
        Bench { op, owns, index, count: chain.len(), table: StateTable::new(3) }
    }
    pub fn name(&self) -> &'static str {
        self.owns.name
    }

    pub fn call(&mut self, record: &WireRecord, slot: &[u8; 64]) -> Did {
        self.call_at(record, slot, 0)
    }
    pub fn call_at(&mut self, record: &WireRecord, slot: &[u8; 64], epoch_id: u64) -> Did {
        for beside in [0, 2] {
            self.table.write_slot(beside, &[0x5A; 64]);
        }
        self.table.write_slot(1, slot);
        let mut after = *record;
        let verdict = self.op.apply(&context(self.index, self.count, epoch_id), &mut after, self.table.slot(1).with_owned(self.owns.mask));
        let did = Did { verdict, record: after, slot: self.table.read_slot(1) };
        assert_untouched(&self.owns, record, &did.record, slot, &did.slot);
        assert!(self.table.read_slot(0) == [0x5A; 64] && self.table.read_slot(2) == [0x5A; 64], "{} wrote into another slot", self.name());
        did
    }
    /// The verdict on a record with an empty slot.
    pub fn verdict(&mut self, record: &WireRecord) -> Verdict {
        self.call(record, &[0; 64]).verdict
    }
}

/// Every slot byte and every record byte the operator does not own is as before.
fn assert_untouched(op: &Owns, record: &WireRecord, record_after: &WireRecord, slot: &[u8; 64], slot_after: &[u8; 64]) {
    for b in 0..64 {
        assert!(op.mask >> b & 1 == 1 || slot[b] == slot_after[b], "{} changed slot byte {b}, which it does not own", op.name);
    }
    let (before, after) = (bytes(record), bytes(record_after));
    for b in 0..128 {
        let owned = (48..64).contains(&b) && op.scratch >> (b - 48) & 1 == 1;
        assert!(owned || before[b] == after[b], "{} changed record byte {b}, which it does not own", op.name);
    }
}

/// What became of a record that passed the host checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// `card.edge` rejected it: a dead letter with reason 11 and index 0.
    Rejected,
    /// Nothing is written.
    Dropped,
    /// It goes to egress.
    Emitted,
}

/// The chain over a whole table, one record at a time, as the engine drives it.
pub struct Rig {
    pub world: World,
    pub table: StateTable,
    chain: Vec<Box<dyn Operator>>,
}

impl Rig {
    pub fn new(world: World) -> Rig {
        let chain = chain(&world.constants);
        assert_eq!(chain.len(), chain_of(world.r).len(), "the operators of the chain");
        Rig { world, table: StateTable::new(world.slot_count()), chain }
    }
    pub fn small() -> Rig {
        Rig::new(World::small())
    }
    /// The small world with account `a` in the given state.
    pub fn with_auth(a: u32, auth: Auth) -> Rig {
        let rig = Rig::small();
        rig.put_auth(a, auth);
        rig
    }
    pub fn put_auth(&self, a: u32, auth: Auth) {
        self.table.write_slot(self.world.auth(a), &auth.bytes());
    }
    pub fn auth(&self, a: u32) -> Auth {
        Auth::read(&self.table.read_slot(self.world.auth(a)))
    }

    /// Runs the record through the chain. Checks the protocol on the way: who may return what, that a
    /// rejection precedes every write, ownership, and that no slot but the addressed one changes.
    pub fn apply(&mut self, record: &WireRecord) -> Fate {
        let before = self.table.as_bytes().to_vec();
        let id = record.domain_id;
        let mut r = *record;
        let mut fate = None;
        let owners = chain_of(self.world.r);
        let last = owners.len() - 1;
        for (k, (op, owns)) in self.chain.iter_mut().zip(owners).enumerate() {
            let (record_before, slot_before) = (r, self.table.read_slot(id));
            let verdict = op.apply(&context(k, last + 1, 0), &mut r, self.table.slot(id).with_owned(owns.mask));
            assert_untouched(owns, &record_before, &r, &slot_before, &self.table.read_slot(id));
            match (k, verdict) {
                (0, REJECT) => fate = Some(Fate::Rejected),
                (k, PASS) if k < last => continue,
                (k, EMIT) if k == last => fate = Some(Fate::Emitted),
                (k, DROP) if k == last => fate = Some(Fate::Dropped),
                _ => panic!("{} returned verdict {verdict}", owns.name),
            }
            break;
        }
        let own = id as usize * 64..id as usize * 64 + 64;
        let after = self.table.as_bytes();
        assert!(before[..own.start] == after[..own.start] && before[own.end..] == after[own.end..], "a slot other than {id} changed");
        if fate == Some(Fate::Rejected) {
            assert!(before[own.clone()] == after[own], "a rejected record changed slot {id}");
        }
        fate.expect("the last operator ends the chain")
    }
    /// Applies the record and gives the addressed slot before and after.
    pub fn slots_around(&mut self, record: &WireRecord) -> (Fate, [u8; 64], [u8; 64]) {
        let before = self.table.read_slot(record.domain_id);
        let fate = self.apply(record);
        (fate, before, self.table.read_slot(record.domain_id))
    }
}
