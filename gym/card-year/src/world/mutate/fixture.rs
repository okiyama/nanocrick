// lane: world-mutate
//! Streams built by hand for the tests of `mutate` and `manifest_for_edited`. Every id, offset and constant
//! is written out from the rules leaf (§2.4, §3), so that these tests judge the codecs as well as the edits.

use crate::world::files::{Files, OsFiles, OutFile};
use crate::world::{
    ActivityClass, Behaviour, Category, Derivation, HoldParams, LateFeeParams, LimitBand, LimitParams, Manifest, PayerClass, PaymentParams, RecordCounts,
    Rules, WorldCounts, WorldParams,
};
use nanocrick::WireRecord;
use nc_abi::{bytemuck, record_crc32};
use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub const HOUR: u64 = 3_600_000_000_000;
/// 2028-01-01, an epoch day.
const NEW_YEAR: u32 = 21_184;

/// The targets of a kind number in stream order, each with everything its application touches.
pub type Targets = fn(usize) -> Vec<(usize, Vec<usize>)>;

/// A stream with its parameters and counts.
pub struct Base {
    pub records: Vec<WireRecord>,
    pub manifest: Manifest,
    /// `START_NS` and `END_NS`.
    pub start: u64,
    pub end: u64,
    /// `approval(0, 0)`.
    pub first_approval: u32,
    /// Written out by hand beside the tests.
    pub targets: Targets,
}

pub fn sealed(mut r: WireRecord) -> WireRecord {
    r.record_crc32 = record_crc32(&r);
    r
}

pub fn has_valid_crc(r: &WireRecord) -> bool {
    r.record_flags & 1 == 1 && r.record_crc32 == record_crc32(r)
}

pub fn put_u32(r: &mut WireRecord, payload_offset: usize, v: u32) {
    r.payload[payload_offset..payload_offset + 4].copy_from_slice(&v.to_le_bytes());
}

pub fn put_u16(r: &mut WireRecord, payload_offset: usize, v: u16) {
    r.payload[payload_offset..payload_offset + 2].copy_from_slice(&v.to_le_bytes());
}

pub fn get_u32(r: &WireRecord, payload_offset: usize) -> u32 {
    let mut b = [0; 4];
    b.copy_from_slice(&r.payload[payload_offset..payload_offset + 4]);
    u32::from_le_bytes(b)
}

pub fn get_u16(r: &WireRecord, payload_offset: usize) -> u16 {
    u16::from_le_bytes([r.payload[payload_offset], r.payload[payload_offset + 1]])
}

pub fn file_bytes(records: &[WireRecord]) -> Vec<u8> {
    records.iter().flat_map(|r| bytemuck::bytes_of(r).to_vec()).collect()
}

fn blank(sequence_id: u64, timestamp_ns: u64, status_flag: u8) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = sequence_id;
    r.timestamp_ns = timestamp_ns;
    r.status_flag = status_flag;
    r.record_flags = 1;
    r
}

pub struct Builder {
    records: Vec<WireRecord>,
    params: WorldParams,
    start: u64,
    statements: u32,
    period_h: u64,
    messages: u64,
    ticks: u64,
    checkpoints: u64,
    next_request: Vec<u32>,
    next_payment: Vec<u16>,
}

/// Rules version 2 with payment settings written out; `mutate` reads none of them.
pub fn version_2() -> Rules {
    Rules::V2(PaymentParams {
        payer_classes: vec![PayerClass { behaviour: Behaviour::Full, weight: 1 }],
        payment_lead_weights: vec![2, 1],
        payment_late_max_days: 10,
        payment_stop_max: 6,
        payment_over_max: 20_000,
        payment_split_permille: 100,
        payment_edge_permille: 100,
    })
}

/// The parameters of a base of version 2 at version 3; `mutate` does not read the late fee amounts either. Neither is the
/// default one, so that a manifest that has the defaults instead shows.
pub fn at_3(p: &WorldParams) -> WorldParams {
    let Rules::V2(payments) = &p.rules else { panic!("a base of version 2") };
    let rules = Rules::V3(payments.clone(), LateFeeParams { late_fee_first: 2_345, late_fee_repeat: 1_234 });
    WorldParams { rules, ..p.clone() }
}

/// The base `of` version 2 at version 3: the same records under other parameters.
pub fn at_version_3(mut of: Base) -> Base {
    of.manifest.params = at_3(&of.manifest.params);
    of
}

/// The parameters of a base of version 2 at version 4: those of [`at_3`], a term of two days, a share never cleared that is
/// not the default either, and clearing lags that such a term covers.
pub fn at_4(p: &WorldParams) -> WorldParams {
    let Rules::V3(payments, fees) = at_3(p).rules else { unreachable!() };
    WorldParams { rules: Rules::V4(payments, fees, HoldParams { hold_days: 2, uncleared_permille: 333 }), clearing_lag_weights: vec![1, 1], ..p.clone() }
}

/// The base `of` version 2 at version 4, with approvals never cleared: the same records under another manifest.
pub fn at_version_4(mut of: Base) -> Base {
    of.manifest.params = at_4(&of.manifest.params);
    of.manifest.world.approvals_never_cleared = 5;
    of
}

/// These parameters of version 4 at version 5, with limit settings of which none is the default.
pub fn four_at_5(p: &WorldParams) -> WorldParams {
    let Rules::V4(payments, fees, holds) = &p.rules else { panic!("a base of version 4") };
    let limits = LimitParams {
        request_limit_permille: 321,
        request_limit_min: 9,
        request_limit_max: 41,
        request_limit_first_day: 3,
        request_limit_spread_days: 5,
    };
    WorldParams { rules: Rules::V5(payments.clone(), fees.clone(), holds.clone(), limits), ..p.clone() }
}

/// The parameters of a base of version 2 at version 5: those of [`at_4`] and of [`four_at_5`].
pub fn at_5(p: &WorldParams) -> WorldParams {
    four_at_5(&at_4(p))
}

/// The base `of` version 2 at version 5, with limits beyond the range: the same records under another manifest.
pub fn at_version_5(of: Base) -> Base {
    let mut of = at_version_4(of);
    of.manifest.params = four_at_5(&of.manifest.params);
    of.manifest.world.limits_beyond_range = 4;
    of
}

impl Builder {
    /// Opens the accounts and writes the first TICK and CHECKPOINT. The range is its first day, its number
    /// of days and the number of months these touch, which is that of an account's statement slots.
    pub fn new(accounts: u32, range: (u32, u32, u32), period_h: u64, approvals: u32) -> Builder {
        Builder::at(Rules::V1, accounts, range, period_h, approvals)
    }

    /// As [`Builder::new`], at this rules version.
    pub fn at(rules: Rules, accounts: u32, range: (u32, u32, u32), period_h: u64, approvals: u32) -> Builder {
        let (start_day, days, statements) = range;
        let start = u64::from(start_day) * 24 * HOUR;
        let params = WorldParams {
            rules,
            seed: 7,
            accounts,
            start_date: start_day,
            end_date: start_day + days - 1,
            settlement_period_s: period_h as u32 * 3_600,
            approvals_per_account: approvals,
            issuers: 2,
            merchants: 5,
            limit_bands: vec![LimitBand { weight: 1, low: 50_000, high: 150_000 }],
            limit_step: 10_000,
            cycle_day_min: 1,
            cycle_day_max: 28,
            activity_classes: vec![ActivityClass { weight: 1, rate: 300 }],
            candidates_per_day: 24,
            hour_weights: vec![1; 24],
            burst_permille: 5,
            burst_size_min: 2,
            burst_size_max: 20,
            burst_gap_max_s: 90,
            categories: vec![
                Category { code: 5411, weight: 1, low: 500, high: 20_000 },
                Category { code: 5812, weight: 1, low: 800, high: 12_000 },
            ],
            submission_step_s: 900,
            clearing_lag_weights: vec![55, 30, 10, 3, 2],
            prompt_permille: 20,
            prompt_max_s: 600,
        };
        let mut b = Builder {
            records: Vec::new(),
            params,
            start,
            statements,
            period_h,
            messages: 0,
            ticks: 0,
            checkpoints: 0,
            next_request: vec![0; accounts as usize],
            next_payment: vec![0; accounts as usize],
        };
        for a in 0..accounts {
            b.messages += 1;
            let mut r = blank(b.messages, start - period_h * HOUR, 0x01);
            r.domain_id = 1 + a;
            r.category_code = 1;
            r.layout_id = 0xA0;
            r.primary_value = 50_000 + 10_000 * i64::from(a % 10);
            r.payload[0] = 5 + a as u8;
            b.records.push(sealed(r));
        }
        b.tick();
        b
    }

    /// The next TICK, and the CHECKPOINT after it at 00:00 UTC.
    pub fn tick(&mut self) {
        let at = self.ticks * self.period_h;
        self.ticks += 1;
        self.records.push(sealed(blank(self.ticks, self.start + at * HOUR, 0xFC)));
        if at % 24 == 0 {
            self.checkpoints += 1;
            self.records.push(sealed(blank(self.checkpoints, self.start + at * HOUR, 0xFF)));
        }
    }

    fn approval(&self, a: u32, n: u32) -> u32 {
        1 + (2 + self.statements) * self.params.accounts + a * self.params.approvals_per_account + n
    }

    /// Account `a`'s next request, `at` nanoseconds after the start.
    pub fn request(&mut self, a: u32, at: u64, amount: i64) {
        let n = self.next_request[a as usize];
        self.next_request[a as usize] += 1;
        self.messages += 1;
        let slot = self.approval(a, n);
        let mut r = blank(self.messages, self.start + at, 0x01);
        r.domain_id = 1 + a;
        r.category_code = 2;
        r.layout_id = 0xA0;
        r.primary_value = amount;
        let merchant = (a * 7 + n) % 5;
        put_u32(&mut r, 0, 1 + a);
        put_u32(&mut r, 4, slot);
        put_u32(&mut r, 8, merchant);
        put_u16(&mut r, 12, if merchant % 2 == 0 { 5411 } else { 5812 });
        put_u16(&mut r, 14, (1 + a % 2) as u16);
        self.records.push(sealed(r));
        r.domain_id = slot;
        r.category_code = 3;
        self.records.push(sealed(r));
    }

    /// The clearing of request `n` of account `a`.
    pub fn clearing(&mut self, a: u32, n: u32, at: u64) {
        let slot = self.approval(a, n);
        let of = self.records.iter().find(|r| r.category_code == 3 && r.domain_id == slot);
        let mut r = *of.expect("the request stands earlier");
        self.messages += 1;
        r.sequence_id = self.messages;
        r.timestamp_ns = self.start + at;
        r.category_code = 4;
        self.records.push(sealed(r));
    }

    /// Account `a`'s next payment: category 5, addressed to `ledger(a)`, with `auth(a)` and the number as payload.
    pub fn payment(&mut self, a: u32, at: u64, amount: i64) {
        let m = self.next_payment[a as usize];
        self.next_payment[a as usize] += 1;
        self.messages += 1;
        let mut r = blank(self.messages, self.start + at, 0x01);
        r.domain_id = 1 + self.params.accounts + a;
        r.category_code = 5;
        r.layout_id = 0xA0;
        r.primary_value = amount;
        put_u32(&mut r, 0, 1 + a);
        put_u16(&mut r, 4, m);
        self.records.push(sealed(r));
    }

    /// Account `a`'s request limit: category 6, addressed to `auth(a)`, with the limit as its amount and no payload.
    pub fn limit(&mut self, a: u32, at: u64, limit: i64) {
        self.messages += 1;
        let mut r = blank(self.messages, self.start + at, 0x01);
        r.domain_id = 1 + a;
        r.category_code = 6;
        r.layout_id = 0xA0;
        r.primary_value = limit;
        self.records.push(sealed(r));
    }

    pub fn finish(mut self, targets: Targets) -> Base {
        let end = self.start + (self.ticks - 1) * self.period_h * HOUR;
        self.records.push(sealed(blank(0, end, 0xFE)));
        let mut c = RecordCounts { total: self.records.len() as u64, ..RecordCounts::default() };
        for r in &self.records {
            *match (r.status_flag, r.category_code) {
                (0xFC, _) => &mut c.tick,
                (0xFF, _) => &mut c.checkpoint,
                (0xFE, _) => &mut c.end_of_stream,
                (_, 1) => &mut c.account_open,
                (_, 2) => &mut c.auth_decide,
                (_, 3) => &mut c.auth_record,
                (_, 4) => &mut c.clearing,
                (_, 5) => &mut c.payment,
                _ => &mut c.limit_set,
            } += 1;
        }
        let world = WorldCounts {
            requests: c.auth_decide,
            requests_expected_approved: c.auth_decide - 1,
            requests_expected_declined: 1,
            clearings: c.clearing,
            clearings_beyond_range: 3,
            payments: c.payment,
            payments_beyond_range: if self.params.rules == Rules::V1 { 0 } else { 2 },
            approvals_never_cleared: 0,
            limits_beyond_range: 0,
        };
        let bytes = file_bytes(&self.records);
        let p = &self.params;
        let slot_count = 1 + u64::from(p.accounts) * u64::from(2 + self.statements + p.approvals_per_account);
        let manifest = Manifest {
            generator_version: 1,
            params: self.params.clone(),
            statements_per_account: self.statements,
            slot_count,
            records: c,
            world,
            ingress_bytes: bytes.len() as u64,
            ingress_sha256: sha256(&bytes),
            derivation: Derivation::None,
        };
        let first_approval = self.approval(0, 0);
        Base { records: self.records, manifest, start: self.start, end, first_approval, targets }
    }
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).into()
}

/// The small stream. `A = 3`, two days, `P` = 8 h, `N = 34`, so `slot_count = 112`,
/// `auth(a) = 1 + a` and `approval(a, n) = 10 + 34a + n`. Hours count from the start:
///
/// ```text
///  0.. 2  openings of accounts 0, 1, 2          19 TICK 24 h   20 CHECKPOINT 2
///  3 TICK 0 h    4 CHECKPOINT 1                 21,22  request a2 n0  25 h  MAX_AMOUNT - 99
///  5, 6  request a0 n0  1 h                     23     clearing a0 n1 26 h
///  7, 8  request a1 n0  2 h  MAX_AMOUNT - 100   24,25  request a0 n3  27 h
///  9,10  request a0 n1  3 h                     26 TICK 32 h
/// 11,12  request a0 n2  3 h                     27     clearing a2 n0 33 h
/// 13 TICK 8 h                                   28 TICK 40 h
/// 14 TICK 16 h                                  29,30  request a2 n1  41 h
/// 15     clearing a0 n0 16 h                    31     clearing a1 n1 42 h
/// 16,17  request a1 n1 18 h                     32 TICK 48 h   33 CHECKPOINT 3   34 END_OF_STREAM
/// 18     clearing a1 n0 19 h
/// ```
pub fn small() -> Base {
    let mut b = Builder::new(3, (NEW_YEAR, 2, 1), 8, 34);
    b.request(0, HOUR, 1_000);
    b.request(1, 2 * HOUR, 99_999_899);
    b.request(0, 3 * HOUR, 3_000);
    b.request(0, 3 * HOUR, 4_000);
    b.tick();
    b.tick();
    b.clearing(0, 0, 16 * HOUR);
    b.request(1, 18 * HOUR, 5_000);
    b.clearing(1, 0, 19 * HOUR);
    b.tick();
    b.request(2, 25 * HOUR, 99_999_900);
    b.clearing(0, 1, 26 * HOUR);
    b.request(0, 27 * HOUR, 7_000);
    b.tick();
    b.clearing(2, 0, 33 * HOUR);
    b.tick();
    b.request(2, 41 * HOUR, 8_000);
    b.clearing(1, 1, 42 * HOUR);
    b.tick();
    b.finish(super::tests::targets_of_small)
}

/// A stream over a month end: `A = 3`, four days from 2028-01-31, `P` = 12 h, `N = 34`. Each account has two
/// statement slots, so `slot_count = 115` and `approval(a, n) = 13 + 34a + n`. Hours count from the start:
///
/// ```text
///  0.. 2  openings                       16 TICK 36 h
///  3 TICK 0 h    4 CHECKPOINT 1          17     clearing a0 n0 37 h
///  5, 6  request a0 n0  1 h              18 TICK 48 h   19 CHECKPOINT 3
///  7 TICK 12 h                           20,21  request a1 n1 49 h
///  8, 9  request a1 n0 13 h              22 TICK 60 h
/// 10,11  request a0 n1 14 h              23,24  request a2 n1 61 h
/// 12 TICK 24 h  13 CHECKPOINT 2          25     clearing a1 n0 62 h
/// 14,15  request a2 n0 25 h              26 TICK 72 h   27 CHECKPOINT 4   28 TICK 84 h
///                                        29,30  request a0 n2 85 h
///                                        31 TICK 96 h   32 CHECKPOINT 5   33 END_OF_STREAM
/// ```
pub fn month_end() -> Base {
    let mut b = Builder::new(3, (NEW_YEAR + 30, 4, 2), 12, 34);
    b.request(0, HOUR, 1_000);
    b.tick();
    b.request(1, 13 * HOUR, 2_000);
    b.request(0, 14 * HOUR, 3_000);
    b.tick();
    b.request(2, 25 * HOUR, 4_000);
    b.tick();
    b.clearing(0, 0, 37 * HOUR);
    b.tick();
    b.request(1, 49 * HOUR, 5_000);
    b.tick();
    b.request(2, 61 * HOUR, 6_000);
    b.clearing(1, 0, 62 * HOUR);
    b.tick();
    b.tick();
    b.request(0, 85 * HOUR, 7_000);
    b.tick();
    b.finish(super::tests::targets_of_month_end)
}

/// A stream of rules version 2: `A = 3`, four days from 2028-01-05, `P` = 12 h, `N = 34`, so `slot_count = 112`,
/// `auth(a) = 1 + a`, `ledger(a) = 4 + a` and `approval(a, n) = 10 + 34a + n`. The accounts close on the first,
/// second and third day. Hours count from the start:
///
/// ```text
///  0.. 2  openings                       21 CHECKPOINT 3
///  3 TICK 0 h    4 CHECKPOINT 1          22     payment a1 m0 49 h
///  5, 6  request a0 n0  1 h              23     payment a0 m3 50 h
///  7, 8  request a1 n0  2 h              24,25  request a0 n1 51 h
///  9 TICK 12 h                           26 TICK 60 h
/// 10     clearing a0 n0 13 h             27,28  request a1 n1 61 h
/// 11 TICK 24 h  12 CHECKPOINT 2          29     payment a1 m1 62 h
/// 13     payment a0 m0 24 h              30 TICK 72 h  31 CHECKPOINT 4
/// 14,15  request a2 n0 25 h              32     payment a2 m0 73 h
/// 16     payment a0 m1 26 h              33     clearing a0 n1 74 h
/// 17     payment a0 m2 26 h              34 TICK 84 h
/// 18 TICK 36 h                           35     payment a1 m2 85 h
/// 19     clearing a1 n0 37 h             36,37  request a2 n1 86 h
/// 20 TICK 48 h                           38     payment a0 m4 87 h
///                                        39 TICK 96 h  40 CHECKPOINT 5  41 END_OF_STREAM
/// ```
pub fn paid() -> Base {
    let mut b = Builder::at(version_2(), 3, (NEW_YEAR + 4, 4, 1), 12, 34);
    b.request(0, HOUR, 1_000);
    b.request(1, 2 * HOUR, 2_000);
    b.tick();
    b.clearing(0, 0, 13 * HOUR);
    b.tick();
    b.payment(0, 24 * HOUR, 300);
    b.request(2, 25 * HOUR, 3_000);
    b.payment(0, 26 * HOUR, 400);
    b.payment(0, 26 * HOUR, 401);
    b.tick();
    b.clearing(1, 0, 37 * HOUR);
    b.tick();
    b.payment(1, 49 * HOUR, 500);
    b.payment(0, 50 * HOUR, 600);
    b.request(0, 51 * HOUR, 4_000);
    b.tick();
    b.request(1, 61 * HOUR, 5_000);
    b.payment(1, 62 * HOUR, 700);
    b.tick();
    b.payment(2, 73 * HOUR, 99_999_999);
    b.clearing(0, 1, 74 * HOUR);
    b.tick();
    b.payment(1, 85 * HOUR, 800);
    b.request(2, 86 * HOUR, 6_000);
    b.payment(0, 87 * HOUR, 900);
    b.tick();
    b.finish(super::tests::payments::targets_of_paid)
}

/// The stream [`paid`] with payment numbers on both sides of the bounds of kinds 36 and 45.
pub fn paid_with_high_numbers() -> Base {
    let mut base = paid();
    let numbers = [
        (13, 65_490), (16, 65_491), (17, 65_492), (22, 65_519), (23, 65_517), (29, 65_534), (32, 7), (35, 0), (38, 65_518),
    ];
    for (at, m) in numbers {
        put_u16(&mut base.records[at], 4, m);
        base.records[at] = sealed(base.records[at]);
    }
    base.targets = super::tests::payments::targets_of_paid_with_high_numbers;
    base
}

/// A stream of rules version 4 with a term of two days: `A = 3`, six days from 2028-01-05, `P` = 12 h, `N = 34`, so
/// `slot_count = 112`. Hours count from the start; behind a clearing stands the TICK at which its request's hold would expire:
///
/// ```text
///  0.. 2  openings                       21     clearing a2 n0 62 h  TICK 120 h, from TICK 60 h
///  3 TICK 0 h    4 CHECKPOINT 1          22     clearing a1 n0 71 h  TICK 72 h, from TICK 24 h
///  5, 6  request a0 n0  1 h              23 TICK 72 h   24 CHECKPOINT 4
///  7 TICK 12 h                           25,26  request a1 n1 73 h
///  8, 9  request a1 n0 13 h              27 TICK 84 h
/// 10 TICK 24 h  11 CHECKPOINT 2          28 TICK 96 h   29 CHECKPOINT 5
/// 12     clearing a0 n0 26 h  TICK 72 h  30,31  request a2 n1 97 h
/// 13 TICK 36 h       from TICK 12 h      32     clearing a1 n1 100 h TICK 144 h, the last
/// 14 TICK 48 h  15 CHECKPOINT 3          33 TICK 108 h
/// 16,17  request a2 n0 49 h              34     clearing a0 n1 110 h TICK 120 h, from TICK 72 h
/// 18 TICK 60 h                           35 TICK 120 h  36 CHECKPOINT 6
/// 19,20  request a0 n1 61 h              37     clearing a2 n1 122 h beyond the range
///                                        38 TICK 132 h  39 TICK 144 h  40 CHECKPOINT 7  41 END_OF_STREAM
/// ```
pub fn expiring() -> Base {
    let mut b = Builder::at(version_2(), 3, (NEW_YEAR + 4, 6, 1), 12, 34);
    b.request(0, HOUR, 1_000);
    b.tick();
    b.request(1, 13 * HOUR, 2_000);
    b.tick();
    b.clearing(0, 0, 26 * HOUR);
    b.tick();
    b.tick();
    b.request(2, 49 * HOUR, 3_000);
    b.tick();
    b.request(0, 61 * HOUR, 4_000);
    b.clearing(2, 0, 62 * HOUR);
    b.clearing(1, 0, 71 * HOUR);
    b.tick();
    b.request(1, 73 * HOUR, 5_000);
    b.tick();
    b.tick();
    b.request(2, 97 * HOUR, 6_000);
    b.clearing(1, 1, 100 * HOUR);
    b.tick();
    b.clearing(0, 1, 110 * HOUR);
    b.tick();
    b.clearing(2, 1, 122 * HOUR);
    b.tick();
    b.tick();
    at_version_4(b.finish(super::tests::holds::targets_of_expiring))
}

/// A stream of rules version 5: `A = 3`, four days from 2028-01-05, `P` = 12 h, `N = 34`, so `slot_count = 112` and
/// `auth(a) = 1 + a`. The accounts close on the first, second and third day. Hours count from the start:
///
/// ```text
///  0.. 2  openings                       20 TICK 36 h
///  3 TICK 0 h    4 CHECKPOINT 1          21     clearing a1 n0 37 h
///  5, 6  request a0 n0  1 h              22 TICK 48 h   23 CHECKPOINT 3
///  7     limit   a1     2 h   9          24,25  request a2 n1 49 h
///  8, 9  request a1 n0  3 h              26 TICK 60 h
/// 10     limit   a0     4 h  12          27     clearing a2 n0 61 h
/// 11 TICK 12 h                           28 TICK 72 h   29 CHECKPOINT 4
/// 12     clearing a0 n0 13 h             30     clearing a0 n1 73 h
/// 13,14  request a2 n0 14 h              31 TICK 84 h
/// 15 TICK 24 h  16 CHECKPOINT 2          32     limit   a2    85 h  41
/// 17     payment a0 m0 25 h              33 TICK 96 h   34 CHECKPOINT 5   35 END_OF_STREAM
/// 18,19  request a0 n1 26 h
/// ```
pub fn limited() -> Base {
    limited_to([9, 12, 41])
}

/// As [`limited`], with limits at both ends of the accepted ones and one between, and the range that holds them.
pub fn limited_from_1_to_65_535() -> Base {
    let mut base = limited_to([1, 30_000, 65_535]);
    let Rules::V5(.., limits) = &mut base.manifest.params.rules else { unreachable!() };
    (limits.request_limit_min, limits.request_limit_max) = (1, 65_535);
    base
}

fn limited_to(limits: [i64; 3]) -> Base {
    let mut b = Builder::at(version_2(), 3, (NEW_YEAR + 4, 4, 1), 12, 34);
    b.request(0, HOUR, 1_000);
    b.limit(1, 2 * HOUR, limits[0]);
    b.request(1, 3 * HOUR, 2_000);
    b.limit(0, 4 * HOUR, limits[1]);
    b.tick();
    b.clearing(0, 0, 13 * HOUR);
    b.request(2, 14 * HOUR, 3_000);
    b.tick();
    b.payment(0, 25 * HOUR, 1_000);
    b.request(0, 26 * HOUR, 4_000);
    b.tick();
    b.clearing(1, 0, 37 * HOUR);
    b.tick();
    b.request(2, 49 * HOUR, 5_000);
    b.tick();
    b.clearing(2, 0, 61 * HOUR);
    b.tick();
    b.clearing(0, 1, 73 * HOUR);
    b.tick();
    b.limit(2, 85 * HOUR, limits[2]);
    b.tick();
    at_version_5(b.finish(super::tests::limits::targets_of_limited))
}

/// Many targets of every kind: ten days of four windows; in each window every account makes one request,
/// and every second request is cleared in the next window.
pub fn wide(accounts: u32) -> Base {
    wide_from(Builder::new(accounts, (NEW_YEAR, 10, 1), 6, 64), accounts, |_, _| false, false)
}

/// As [`wide`], at rules version 2 and from 5 January, the closing day of account 0: from the end of its
/// closing day on, every account pays once in each window.
pub fn wide_paid(accounts: u32) -> Base {
    let b = Builder::at(version_2(), accounts, (NEW_YEAR + 4, 10, 1), 6, 64);
    wide_from(b, accounts, |w, a| w >= 4 * (a + 1), false)
}

/// As [`wide_paid`], at rules version 5: every account is given a limit in its window from the sixth on, more than it asks
/// for in a cycle.
pub fn wide_limited(accounts: u32) -> Base {
    let b = Builder::at(version_2(), accounts, (NEW_YEAR + 4, 10, 1), 6, 64);
    let mut base = at_version_5(wide_from(b, accounts, |w, a| w >= 4 * (a + 1), true));
    let Rules::V5(.., limits) = &mut base.manifest.params.rules else { unreachable!() };
    limits.request_limit_max = 1_000;
    base
}

fn wide_from(mut b: Builder, accounts: u32, pays: fn(u32, u32) -> bool, limited: bool) -> Base {
    const MINUTE: u64 = HOUR / 60;
    for w in 0..40u32 {
        let open = u64::from(w) * 6 * HOUR;
        for a in (0..accounts).filter(|a| w > 0 && (w - 1 + a) % 2 == 0) {
            b.clearing(a, w - 1, open + MINUTE * u64::from(1 + a));
        }
        for a in 0..accounts {
            b.request(a, open + HOUR + MINUTE * u64::from(a), 1_000 + i64::from(100 * w + a));
        }
        for a in (0..accounts).filter(|&a| pays(w, a)) {
            b.payment(a, open + 3 * HOUR + MINUTE * u64::from(a), 2_500 + i64::from(w));
        }
        if limited && (6..6 + accounts).contains(&w) {
            b.limit(w - 6, open + 4 * HOUR, 100 + i64::from(w));
        }
        b.tick();
    }
    b.finish(|k| unreachable!("the targets of kind {k} are not listed"))
}

/// Where [`scratch`] makes the directory of this test.
pub fn scratch_path(test: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/world-mutate-tests").join(test)
}

/// An empty directory of this test under the worktree's `target/`.
pub fn scratch(test: &str) -> PathBuf {
    let dir = scratch_path(test);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("old scratch directory");
    }
    std::fs::create_dir_all(&dir).expect("scratch directory");
    dir
}

/// Writes a stream directory.
pub fn write_stream(dir: &Path, stream: &[u8], manifest: &Manifest) {
    std::fs::create_dir_all(dir).expect("stream directory");
    std::fs::write(dir.join("ingress.bin"), stream).expect("ingress.bin");
    std::fs::write(dir.join("ingress.manifest"), manifest.to_bytes()).expect("ingress.manifest");
}

/// Every file and directory below `dir`, with inode and content: equal before and after means nothing was
/// created, replaced, changed or removed.
pub fn snapshot(dir: &Path) -> Vec<(PathBuf, u64, Vec<u8>)> {
    use std::os::unix::fs::MetadataExt;
    let mut found = Vec::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(d) = open.pop() {
        for entry in std::fs::read_dir(&d).expect("directory") {
            let path = entry.expect("entry").path();
            let meta = std::fs::metadata(&path).expect("metadata");
            if meta.is_dir() {
                found.push((path.clone(), meta.ino(), Vec::new()));
                open.push(path);
            } else {
                let content = std::fs::read(&path).expect("content");
                found.push((path, meta.ino(), content));
            }
        }
    }
    found.sort();
    found
}

/// The file system behind the module's seam: it records every operation by file name, and its `fail_at`-th
/// (from 0; removals not counted) fails.
pub struct SeamFiles {
    inner: OsFiles,
    step: Steps,
}

/// The state the seam shares with the files it opened.
#[derive(Clone)]
struct Steps {
    left: Rc<Cell<u32>>,
    log: Rc<RefCell<Vec<String>>>,
}

struct SeamOut {
    inner: Box<dyn OutFile>,
    name: String,
    step: Steps,
}

fn name(path: &Path) -> String {
    path.file_name().expect("a name").to_string_lossy().into_owned()
}

impl Steps {
    fn take(&self, what: String) -> io::Result<()> {
        if self.left.get() == 0 {
            // Only this one operation fails, so the clean-up after it can work.
            self.left.set(u32::MAX);
            return Err(io::Error::other("an injected failure"));
        }
        self.left.set(self.left.get() - 1);
        let mut log = self.log.borrow_mut();
        // How many writes a file takes is the writer's affair.
        if log.last() != Some(&what) {
            log.push(what);
        }
        Ok(())
    }
}

impl SeamFiles {
    pub fn failing_at(fail_at: u32) -> SeamFiles {
        let step = Steps { left: Rc::new(Cell::new(fail_at)), log: Rc::default() };
        SeamFiles { inner: OsFiles, step }
    }
    pub fn log(&self) -> Vec<String> {
        self.step.log.borrow().clone()
    }
}

impl io::Write for SeamOut {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.step.take(format!("write {}", self.name))?;
        self.inner.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

impl OutFile for SeamOut {
    fn sync(&mut self) -> io::Result<()> {
        self.step.take(format!("sync {}", self.name))?;
        self.inner.sync()
    }
}

impl Files for SeamFiles {
    fn create_dir(&mut self, dir: &Path) -> io::Result<()> {
        self.step.take("create directory".to_string())?;
        self.inner.create_dir(dir)
    }
    fn create(&mut self, path: &Path) -> io::Result<Box<dyn OutFile>> {
        self.step.take(format!("create {}", name(path)))?;
        Ok(Box::new(SeamOut { inner: self.inner.create(path)?, name: name(path), step: self.step.clone() }))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.step.take(format!("rename {} to {}", name(from), name(to)))?;
        self.inner.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        self.step.take("sync directory".to_string())?;
        self.inner.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.inner.remove(path)
    }
}
