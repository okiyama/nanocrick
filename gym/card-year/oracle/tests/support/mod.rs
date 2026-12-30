// lane: oracle-intake
//! What the oracle's tests share: records and slots built by hand from the tables of
//! `rules-design.md` §3 and §4. Nothing here calls the oracle, its CRC included, so that a mistake in
//! the oracle cannot hide in its own test input.
#![allow(dead_code)]

pub type Record = [u8; 128];

pub const DAY_NS: u64 = 86_400_000_000_000;
pub const SECOND_NS: u64 = 1_000_000_000;
pub const MAX_AMOUNT: i64 = 99_999_999;

pub const OPEN: u16 = 1;
pub const DECIDE: u16 = 2;
pub const RECORD: u16 = 3;
pub const CLEARING: u16 = 4;
pub const PAYMENT: u16 = 5;
/// Rules version 5.
pub const LIMIT_SET: u16 = 6;

pub const TICK: u8 = 0xFC;
pub const END: u8 = 0xFE;
pub const CHECKPOINT: u8 = 0xFF;

/// Merchant and merchant category every leg carries unless a test says otherwise.
pub const MERCHANT: u32 = 0x0102_0304;
pub const MCC: u16 = 0x1523;

/// The parameters of a test run with `statements` (`C`) counted by hand.
#[derive(Clone, Copy, Debug)]
pub struct World {
    pub accounts: u32,
    pub start_day: u32,
    pub days: u32,
    pub statements: u32,
    pub approvals: u32,
    pub issuers: u32,
}

/// January and February 2028: two statements, 40 requests (more than the log holds), two issuers for
/// three accounts. 133 slots: AUTH 1 to 3, LEDGER 4 to 6, STATEMENT 7 to 12, APPROVAL 13 to 132.
pub const SMALL: World = World {
    accounts: 3,
    start_day: 21_184,
    days: 60,
    statements: 2,
    approvals: 40,
    issuers: 2,
};

/// The worked example of `rules-design.md` §10.
pub const EXAMPLE: World = World {
    accounts: 2,
    start_day: 21_184,
    days: 31,
    statements: 1,
    approvals: 4,
    issuers: 4,
};

/// The worked example of a payment, `rules-design.md` §10.2.
pub const PAYMENT_EXAMPLE: World = World {
    days: 60,
    statements: 2,
    ..EXAMPLE
};

/// The parameters of the known-answer record, `rules-design.md` §3.6.
pub const SLICE: World = World {
    accounts: 1_000,
    start_day: 21_184,
    days: 31,
    statements: 1,
    approvals: 256,
    issuers: 4,
};

impl World {
    pub fn auth(&self, a: u32) -> u32 {
        1 + a
    }
    pub fn ledger(&self, a: u32) -> u32 {
        1 + self.accounts + a
    }
    pub fn statement(&self, a: u32, c: u32) -> u32 {
        1 + 2 * self.accounts + a * self.statements + c
    }
    pub fn approval(&self, a: u32, n: u32) -> u32 {
        1 + 2 * self.accounts + self.accounts * self.statements + a * self.approvals + n
    }
    pub fn slot_count(&self) -> u32 {
        1 + self.accounts * (2 + self.statements + self.approvals)
    }
    pub fn start_ns(&self) -> u64 {
        u64::from(self.start_day) * DAY_NS
    }
    pub fn open_ns(&self) -> u64 {
        self.start_ns() - DAY_NS
    }
    pub fn end_ns(&self) -> u64 {
        self.start_ns() + u64::from(self.days) * DAY_NS
    }
    /// The instant `seconds` after the start of the range.
    pub fn at(&self, seconds: u64) -> u64 {
        self.start_ns() + seconds * SECOND_NS
    }
    pub fn issuer(&self, a: u32) -> u16 {
        (1 + a % self.issuers) as u16
    }
}

pub fn put(record: &mut Record, offset: usize, bytes: &[u8]) {
    record[offset..offset + bytes.len()].copy_from_slice(bytes);
}

/// CRC-32/ISO-HDLC, one bit at a time.
pub fn bitwise_crc(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// `record` with a CRC that matches its other bytes. Does not touch `record_flags`.
pub fn sealed(mut record: Record) -> Record {
    put(&mut record, 40, &[0; 4]);
    let crc = bitwise_crc(&record);
    put(&mut record, 40, &crc.to_le_bytes());
    record
}

/// `record` with `bytes` at `offset` and a matching CRC.
pub fn with(record: &Record, offset: usize, bytes: &[u8]) -> Record {
    let mut changed = *record;
    put(&mut changed, offset, bytes);
    sealed(changed)
}

/// `record` with `CRC_PRESENT` clear and a `record_crc32` that matches nothing.
pub fn without_crc(record: &Record) -> Record {
    let mut changed = sealed(*record);
    changed[44] &= 0xFE;
    changed[40] ^= 0x5A;
    changed
}

fn data(kind: u16, slot: u32, amount: i64, timestamp_ns: u64) -> Record {
    let mut record = [0; 128];
    put(&mut record, 0, &7_u64.to_le_bytes());
    put(&mut record, 8, &timestamp_ns.to_le_bytes());
    put(&mut record, 16, &slot.to_le_bytes());
    put(&mut record, 20, &kind.to_le_bytes());
    record[22] = 0x01;
    record[23] = 0xA0;
    put(&mut record, 24, &amount.to_le_bytes());
    record[44] = 0x01;
    record
}

/// An `ACCOUNT_OPEN` stamped an hour before the range starts.
pub fn open(world: &World, a: u32, limit: i64, cycle_day: u8) -> Record {
    let mut record = data(
        OPEN,
        world.auth(a),
        limit,
        world.start_ns() - 3_600 * SECOND_NS,
    );
    record[64] = cycle_day;
    sealed(record)
}

/// A well-addressed `AUTH_DECIDE`, `AUTH_RECORD` or `CLEARING`, routed to the account's issuer.
pub fn leg_at(world: &World, kind: u16, a: u32, n: u32, amount: i64, timestamp_ns: u64) -> Record {
    let slot = if kind == DECIDE {
        world.auth(a)
    } else {
        world.approval(a, n)
    };
    let mut record = data(kind, slot, amount, timestamp_ns);
    put(&mut record, 64, &world.auth(a).to_le_bytes());
    put(&mut record, 68, &world.approval(a, n).to_le_bytes());
    put(&mut record, 72, &MERCHANT.to_le_bytes());
    put(&mut record, 76, &MCC.to_le_bytes());
    put(&mut record, 78, &world.issuer(a).to_le_bytes());
    sealed(record)
}

/// The same, stamped 34,200 seconds (09:30) into the range.
pub fn leg(world: &World, kind: u16, a: u32, n: u32, amount: i64) -> Record {
    leg_at(world, kind, a, n, amount, world.at(34_200))
}

/// A well-addressed `PAYMENT` of rules version 2.
pub fn payment_at(world: &World, a: u32, number: u16, amount: i64, timestamp_ns: u64) -> Record {
    let mut record = data(PAYMENT, world.ledger(a), amount, timestamp_ns);
    put(&mut record, 64, &world.auth(a).to_le_bytes());
    put(&mut record, 68, &number.to_le_bytes());
    sealed(record)
}

/// The same, stamped 34,200 seconds (09:30) into the range.
pub fn payment(world: &World, a: u32, number: u16, amount: i64) -> Record {
    payment_at(world, a, number, amount, world.at(34_200))
}

/// A well-addressed `LIMIT_SET` of rules version 5, `mid-year-rule-design.md` §3.
pub fn limit_set_at(world: &World, a: u32, limit: i64, timestamp_ns: u64) -> Record {
    sealed(data(LIMIT_SET, world.auth(a), limit, timestamp_ns))
}

/// The same, stamped 34,200 seconds (09:30) into the range.
pub fn limit_set(world: &World, a: u32, limit: i64) -> Record {
    limit_set_at(world, a, limit, world.at(34_200))
}

pub fn control(status: u8, sequence_id: u64, timestamp_ns: u64) -> Record {
    let mut record = [0; 128];
    put(&mut record, 0, &sequence_id.to_le_bytes());
    put(&mut record, 8, &timestamp_ns.to_le_bytes());
    record[22] = status;
    record[44] = 0x01;
    sealed(record)
}

/// The known-answer record of `rules-design.md` §3.6, from its printed bytes.
pub fn known_answer() -> Record {
    printed([
        0xf00300000000000000f0191813a56619,
        0x2a000000020001a03930000000000000,
        0x000000000000000068c01b9801000000,
        0x00000000000000000000000000000000,
        0x2a000000c03400004d00000023150200,
    ])
}

/// The known-answer payment of the same section, for `PAYMENT_EXAMPLE`.
pub fn known_payment() -> Record {
    printed([
        0x09000000000000000090b0dce3d16d19,
        0x03000000050001a01027000000000000,
        0x0000000000000000efcdb29701000000,
        0x00000000000000000000000000000000,
        0x01000000000000000000000000000000,
    ])
}

/// The record whose first 80 bytes are printed as `rows` and whose others are zero.
fn printed(rows: [u128; 5]) -> Record {
    let mut record = [0; 128];
    for (row, bytes) in rows.iter().enumerate() {
        put(&mut record, row * 16, &bytes.to_be_bytes());
    }
    record
}

pub fn slot(table: &[u8], id: u32) -> [u8; 64] {
    let start = id as usize * 64;
    let mut bytes = [0; 64];
    bytes.copy_from_slice(&table[start..start + 64]);
    bytes
}

pub fn u16_at(slot: &[u8; 64], offset: usize) -> u16 {
    u16::from_le_bytes([slot[offset], slot[offset + 1]])
}
pub fn u32_at(slot: &[u8; 64], offset: usize) -> u32 {
    u32::from(u16_at(slot, offset)) | u32::from(u16_at(slot, offset + 2)) << 16
}
pub fn u64_at(slot: &[u8; 64], offset: usize) -> u64 {
    u64::from(u32_at(slot, offset)) | u64::from(u32_at(slot, offset + 4)) << 32
}
pub fn i64_at(slot: &[u8; 64], offset: usize) -> i64 {
    u64_at(slot, offset) as i64
}

fn fill(slot: &mut [u8; 64], offset: usize, bytes: &[u8]) {
    slot[offset..offset + bytes.len()].copy_from_slice(bytes);
}

/// An AUTH slot, `rules-design.md` §4.3; the last three fields are those of rules version 5. `bytes` leaves every reserved byte zero.
#[derive(Clone, Copy, Debug, Default)]
pub struct AuthSlot {
    pub status: u8,
    pub cycle_day: u8,
    pub window_base: u16,
    pub window_next: u16,
    pub open_to_buy: i64,
    pub decision_log: u64,
    pub credit_limit: u32,
    pub holds_window: u32,
    pub request_limit: u16,
    pub cycle_requests: u16,
    pub limit_next: u16,
}

impl AuthSlot {
    pub fn bytes(&self) -> [u8; 64] {
        let mut slot = [0; 64];
        slot[0] = self.status;
        slot[1] = self.cycle_day;
        fill(&mut slot, 2, &self.window_base.to_le_bytes());
        fill(&mut slot, 4, &self.window_next.to_le_bytes());
        fill(&mut slot, 8, &self.open_to_buy.to_le_bytes());
        fill(&mut slot, 16, &self.decision_log.to_le_bytes());
        fill(&mut slot, 24, &self.credit_limit.to_le_bytes());
        fill(&mut slot, 28, &self.holds_window.to_le_bytes());
        fill(&mut slot, 40, &self.request_limit.to_le_bytes());
        fill(&mut slot, 42, &self.cycle_requests.to_le_bytes());
        fill(&mut slot, 44, &self.limit_next.to_le_bytes());
        slot
    }
}

/// An APPROVAL slot, `rules-design.md` §4.6. `bytes` leaves every reserved byte zero.
#[derive(Clone, Copy, Debug, Default)]
pub struct ApprovalSlot {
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

impl ApprovalSlot {
    pub fn bytes(&self) -> [u8; 64] {
        let mut slot = [0; 64];
        slot[0] = self.legs;
        fill(&mut slot, 2, &self.mcc.to_le_bytes());
        fill(&mut slot, 4, &self.request_amount.to_le_bytes());
        fill(&mut slot, 8, &self.request_s.to_le_bytes());
        fill(&mut slot, 12, &self.merchant.to_le_bytes());
        fill(&mut slot, 16, &self.clearing_amount.to_le_bytes());
        fill(&mut slot, 20, &self.clearing_s.to_le_bytes());
        slot[48] = self.state;
        slot[49] = self.response;
        slot[50] = self.flags;
        fill(&mut slot, 52, &self.hold.to_le_bytes());
        fill(&mut slot, 56, &self.posted.to_le_bytes());
        fill(&mut slot, 60, &self.settled_s.to_le_bytes());
        slot
    }
}

/// A LEDGER slot, `rules-design.md` §4.4. `bytes` leaves every reserved byte zero.
#[derive(Clone, Copy, Debug, Default)]
pub struct LedgerSlot {
    pub posted_balance: i64,
    pub confirmed_holds: i64,
    pub cycle_purchases: i64,
    pub cycles_closed: u16,
    pub cycle_purchase_count: u16,
    /// Stored in six bytes.
    pub payments_window: u64,
    pub payment_next: u16,
    pub cycle_payments: i64,
    pub past_due: u8,
}

impl LedgerSlot {
    pub fn bytes(&self) -> [u8; 64] {
        let mut slot = [0; 64];
        fill(&mut slot, 0, &self.posted_balance.to_le_bytes());
        fill(&mut slot, 8, &self.confirmed_holds.to_le_bytes());
        fill(&mut slot, 16, &self.cycle_purchases.to_le_bytes());
        fill(&mut slot, 24, &self.cycles_closed.to_le_bytes());
        fill(&mut slot, 26, &self.cycle_purchase_count.to_le_bytes());
        fill(&mut slot, 32, &self.payments_window.to_le_bytes()[..6]);
        fill(&mut slot, 38, &self.payment_next.to_le_bytes());
        fill(&mut slot, 48, &self.cycle_payments.to_le_bytes());
        slot[56] = self.past_due;
        slot
    }
}

/// Bytes 32 to 37 of a LEDGER slot at version 3 (§4.4): the sum of the window in the 43 lower bits,
/// `payments_owed` in the five above them.
pub fn six_bytes(payments_window: u64, payments_owed: u64) -> [u8; 6] {
    assert!(payments_window < 1 << 43 && payments_owed < 32);
    let [a, b, c, d, e, f, _, _] = (payments_window + payments_owed * (1 << 43)).to_le_bytes();
    [a, b, c, d, e, f]
}

/// A STATEMENT slot, `rules-design.md` §4.5. `bytes` leaves every reserved byte zero.
#[derive(Clone, Copy, Debug, Default)]
pub struct StatementSlot {
    pub previous_balance: i64,
    pub purchases: i64,
    pub new_balance: i64,
    pub closing_day: u32,
    pub cut_day: u32,
    pub due_day: u32,
    pub purchase_count: u16,
    pub cycle_index: u16,
    pub status: u8,
    pub flags: u8,
    /// Version 3.
    pub late_fee: u16,
    pub minimum_due: u32,
    pub payments: i64,
}

impl StatementSlot {
    pub fn bytes(&self) -> [u8; 64] {
        let mut slot = [0; 64];
        fill(&mut slot, 0, &self.previous_balance.to_le_bytes());
        fill(&mut slot, 8, &self.purchases.to_le_bytes());
        fill(&mut slot, 16, &self.new_balance.to_le_bytes());
        fill(&mut slot, 24, &self.closing_day.to_le_bytes());
        fill(&mut slot, 28, &self.cut_day.to_le_bytes());
        fill(&mut slot, 32, &self.due_day.to_le_bytes());
        fill(&mut slot, 36, &self.purchase_count.to_le_bytes());
        fill(&mut slot, 38, &self.cycle_index.to_le_bytes());
        slot[40] = self.status;
        slot[41] = self.flags;
        fill(&mut slot, 42, &self.late_fee.to_le_bytes());
        fill(&mut slot, 44, &self.minimum_due.to_le_bytes());
        fill(&mut slot, 48, &self.payments.to_le_bytes());
        slot
    }
}

/// The SplitMix64 generator, for pseudo-random tables and streams that are the same on every run.
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// A value in `0 .. bound`. The small bias does not matter here.
    pub fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
    /// True once in `n` times on average.
    pub fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
}

/// SHA-256 (FIPS 180-4) in lower-case hexadecimal.
pub fn sha256(bytes: &[u8]) -> String {
    const PRIMES: [u64; 64] = {
        let mut primes = [0; 64];
        let (mut count, mut candidate) = (0, 2);
        while count < 64 {
            let mut divisor = 2;
            while candidate % divisor != 0 {
                divisor += 1;
            }
            if divisor == candidate {
                primes[count] = candidate;
                count += 1;
            }
            candidate += 1;
        }
        primes
    };
    /// The first 32 bits of the fraction of the root of `n`, the square root or the cube root.
    fn fraction(n: u64, cube: bool) -> u32 {
        let n = u128::from(n);
        let power = |x: u128| if cube { x * x * x } else { x * x };
        let scaled = if cube { n << 96 } else { n << 64 };
        let mut root = 0_u128;
        for bit in (0..40).rev() {
            let next = root | 1 << bit;
            if power(next) <= scaled {
                root = next;
            }
        }
        root as u32
    }
    let k = PRIMES.map(|p| fraction(p, true));
    let mut h: [u32; 8] = std::array::from_fn(|i| fraction(PRIMES[i], false));
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend((bytes.len() as u64 * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0_u32; 64];
        for (word, bytes) in w.iter_mut().zip(block.chunks(4)) {
            *word = bytes
                .iter()
                .fold(0, |word, &byte| word << 8 | u32::from(byte));
        }
        for t in 16..64 {
            let (x, y) = (w[t - 15], w[t - 2]);
            let s0 = x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
            let s1 = y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10);
            w[t] = w[t - 16]
                .wrapping_add(s0)
                .wrapping_add(w[t - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for t in 0..64 {
            let [a, b, c, d, e, f, g, last] = v;
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t1 = last
                .wrapping_add(s1)
                .wrapping_add((e & f) ^ (!e & g))
                .wrapping_add(k[t])
                .wrapping_add(w[t]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            v = [t1.wrapping_add(t2), a, b, c, d.wrapping_add(t1), e, f, g];
        }
        for (sum, word) in h.iter_mut().zip(v) {
            *sum = sum.wrapping_add(word);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}

/// The table positions at which `before` and `after` differ, as (slot, byte of the slot).
pub fn differences(before: &[u8], after: &[u8]) -> Vec<(u32, usize)> {
    assert_eq!(before.len(), after.len(), "the table keeps its size");
    (0..before.len())
        .filter(|&at| before[at] != after[at])
        .map(|at| ((at / 64) as u32, at % 64))
        .collect()
}
