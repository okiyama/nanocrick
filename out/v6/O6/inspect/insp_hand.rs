//! Inspector's hand cases for the oracle at rules version 6 (not part of the lane; kept under
//! NOTES/out/v6/O6/inspect/). Every expected value below was worked out by hand from
//! `stand-in-design.md`, `approval-life-design.md` §5 and `mid-year-rule-design.md` §5 before the
//! first run. The records are built here, with a CRC of this file's own, not the oracle's.
//!
//! Parameters of the main run (M1), the inspector's own: A = 3, START_DAY = 21,200 (2028-01-17),
//! DAYS = 20 (so C = 2), N = 24, I = 2, R = 6, RUN_TAG = 0x5EED_0606, late fees 2,900 / 3,900,
//! HOLD_DAYS = 3, STANDIN_TIMER_MS = 1,500, STANDIN_MAX_AMOUNT = 7,000, STANDIN_DAY_SUM = 16,000,
//! STANDIN_DAY_COUNT = 3.

use nc_gym_card_oracle::{record_crc, DeadLetter, Model, Outcome, Params};

const DAY_NS: u64 = 86_400_000_000_000;
const HOUR: u64 = 3_600_000_000_000;
const SEC: u64 = 1_000_000_000;
const START_DAY: u64 = 21_200;
const START_NS: u64 = START_DAY * DAY_NS;
const NEVER: u32 = u32::MAX;

fn my_crc(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn seal(mut r: [u8; 128]) -> [u8; 128] {
    r[44] = 1;
    r[40..44].fill(0);
    let c = my_crc(&r);
    r[40..44].copy_from_slice(&c.to_le_bytes());
    r
}

#[allow(clippy::too_many_arguments)]
fn data(seq: u64, ts: u64, domain: u32, cat: u16, amount: i64, payload: &[u8]) -> [u8; 128] {
    let mut r = [0u8; 128];
    r[0..8].copy_from_slice(&seq.to_le_bytes());
    r[8..16].copy_from_slice(&ts.to_le_bytes());
    r[16..20].copy_from_slice(&domain.to_le_bytes());
    r[20..22].copy_from_slice(&cat.to_le_bytes());
    r[22] = 0x01;
    r[23] = 0xA0;
    r[24..32].copy_from_slice(&amount.to_le_bytes());
    r[64..64 + payload.len()].copy_from_slice(payload);
    seal(r)
}

fn control(seq: u64, ts: u64, status: u8) -> [u8; 128] {
    let mut r = [0u8; 128];
    r[0..8].copy_from_slice(&seq.to_le_bytes());
    r[8..16].copy_from_slice(&ts.to_le_bytes());
    r[22] = status;
    seal(r)
}

fn leg_payload(account_slot: u32, approval_slot: u32, merchant: u32, mcc: u16, issuer: u16, answer_ms: u32) -> [u8; 20] {
    let mut p = [0u8; 20];
    p[0..4].copy_from_slice(&account_slot.to_le_bytes());
    p[4..8].copy_from_slice(&approval_slot.to_le_bytes());
    p[8..12].copy_from_slice(&merchant.to_le_bytes());
    p[12..14].copy_from_slice(&mcc.to_le_bytes());
    p[14..16].copy_from_slice(&issuer.to_le_bytes());
    p[16..20].copy_from_slice(&answer_ms.to_le_bytes());
    p
}

const DEAD11: Outcome = Outcome { egress: false, dead_letter: Some(DeadLetter { reason: 11, op_index: 0 }), checkpoint: false };
const EGRESS: Outcome = Outcome { egress: true, dead_letter: None, checkpoint: false };
const NOTHING: Outcome = Outcome { egress: false, dead_letter: None, checkpoint: false };
const BARRIER: Outcome = Outcome { egress: false, dead_letter: None, checkpoint: true };

/// A run: a model, its id plan and a running sequence number.
struct Run {
    m: Model,
    seq: u64,
    a: u32,
    c: u32,
    n: u32,
}

impl Run {
    fn new(p: &Params, c: u32) -> Run {
        Run { m: Model::new(p).expect("accepted"), seq: 0, a: p.accounts, c, n: p.approvals }
    }
    fn next(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }
    fn auth(&self, a: u32) -> u32 {
        1 + a
    }
    fn ledger(&self, a: u32) -> u32 {
        1 + self.a + a
    }
    fn approval(&self, a: u32, n: u32) -> u32 {
        1 + 2 * self.a + self.a * self.c + a * self.n + n
    }
    fn open(&mut self, ts: u64, a: u32, limit: i64, cycle_day: u8) -> Outcome {
        let s = self.next();
        let r = data(s, ts, self.auth(a), 1, limit, &[cycle_day]);
        self.m.push(&r)
    }
    fn limit_set(&mut self, ts: u64, a: u32, requests: i64) -> Outcome {
        let s = self.next();
        let r = data(s, ts, self.auth(a), 6, requests, &[]);
        self.m.push(&r)
    }
    fn decide(&mut self, ts: u64, a: u32, n: u32, x: i64, issuer: u16, answer_ms: u32) -> Outcome {
        let s = self.next();
        let p = leg_payload(self.auth(a), self.approval(a, n), 500 + n, 5_999, issuer, answer_ms);
        let r = data(s, ts, self.auth(a), 2, x, &p);
        self.m.push(&r)
    }
    fn record(&mut self, ts: u64, a: u32, n: u32, x: i64, issuer: u16, answer_ms: u32) -> Outcome {
        let s = self.next();
        let p = leg_payload(self.auth(a), self.approval(a, n), 500 + n, 5_999, issuer, answer_ms);
        let r = data(s, ts, self.approval(a, n), 3, x, &p);
        self.m.push(&r)
    }
    fn clearing(&mut self, ts: u64, a: u32, n: u32, x: i64) -> Outcome {
        let s = self.next();
        let p = leg_payload(self.auth(a), self.approval(a, n), 500 + n, 5_999, 1, 0);
        let r = data(s, ts, self.approval(a, n), 4, x, &p[..16]);
        self.m.push(&r)
    }
    fn advice(&mut self, ts: u64, a: u32, n: u32, x: i64) -> Outcome {
        let s = self.next();
        let p = leg_payload(self.auth(a), self.approval(a, n), 9, 9, 9, 0);
        let r = data(s, ts, self.approval(a, n), 7, x, &p[..16]);
        self.m.push(&r)
    }
    fn tick(&mut self, ts: u64) -> Outcome {
        let s = self.next();
        self.m.push(&control(s, ts, 0xFC))
    }
    fn checkpoint(&mut self) -> Outcome {
        let s = self.next();
        self.m.push(&control(s, 0, 0xFF))
    }
    fn u8(&self, slot: u32, off: usize) -> u8 {
        self.m.slots()[slot as usize * 64 + off]
    }
    fn u16(&self, slot: u32, off: usize) -> u16 {
        let t = self.m.slots();
        let at = slot as usize * 64 + off;
        u16::from_le_bytes([t[at], t[at + 1]])
    }
    fn u32(&self, slot: u32, off: usize) -> u32 {
        let t = self.m.slots();
        let at = slot as usize * 64 + off;
        u32::from_le_bytes(t[at..at + 4].try_into().unwrap())
    }
    fn u64(&self, slot: u32, off: usize) -> u64 {
        let t = self.m.slots();
        let at = slot as usize * 64 + off;
        u64::from_le_bytes(t[at..at + 8].try_into().unwrap())
    }
    fn i64(&self, slot: u32, off: usize) -> i64 {
        self.u64(slot, off) as i64
    }
    /// (standin_sum, standin_count, network_next, window_next, decision_log, holds_window)
    fn net(&self, a: u32) -> (u32, u8, u16, u16, u64, u32) {
        let s = self.auth(a);
        (self.u32(s, 32), self.u8(s, 38), self.u16(s, 36), self.u16(s, 4), self.u64(s, 16), self.u32(s, 28))
    }
    /// (legs, state, response, flags, hold, posted, settled_s)
    fn appr(&self, a: u32, n: u32) -> (u8, u8, u8, u8, u32, u32, u32) {
        let s = self.approval(a, n);
        (self.u8(s, 0), self.u8(s, 48), self.u8(s, 49), self.u8(s, 50), self.u32(s, 52), self.u32(s, 56), self.u32(s, 60))
    }
}

fn p1() -> Params {
    Params {
        accounts: 3,
        start_day: START_DAY as u32,
        days: 20,
        approvals: 24,
        issuers: 2,
        rules_version: 6,
        run_tag: 0x5EED_0606,
        late_fee_first: 2_900,
        late_fee_repeat: 3_900,
        hold_days: 3,
        standin_timer_ms: 1_500,
        standin_max_amount: 7_000,
        standin_day_sum: 16_000,
        standin_day_count: 3,
    }
}

/// Stage 1 of M1: the openings and the requests of the first window, before any TICK.
fn stage1() -> Run {
    let mut r = Run::new(&p1(), 2);
    let t = START_NS + 2 * HOUR;
    assert_eq!(r.open(t, 0, 50_000, 28), NOTHING);
    assert_eq!(r.open(t, 1, 10_000, 28), NOTHING);
    // account 0, issuer 1
    assert_eq!(r.decide(t, 0, 0, 5_000, 1, 1_500), EGRESS, "H1a: an answer after exactly the timer is in time, code 1");
    assert_eq!(r.net(0), (0, 0, 1, 1, 0x1, 5_000), "H1a");
    assert_eq!(r.decide(t, 0, 1, 5_000, 1, 1_501), EGRESS, "H1b: one millisecond late, the network approves");
    assert_eq!(r.net(0), (5_000, 1, 2, 2, 0x61, 5_000), "H1b");
    assert_eq!(r.decide(t, 0, 2, 7_000, 1, NEVER), EGRESS, "H2a: exactly STANDIN_MAX_AMOUNT");
    assert_eq!(r.net(0), (12_000, 2, 3, 3, 0x661, 5_000), "H2a");
    assert_eq!(r.decide(t, 0, 3, 7_001, 1, 2_000), NOTHING, "H2b: one cent over the greatest amount");
    assert_eq!(r.net(0), (12_000, 2, 4, 4, 0x7661, 5_000), "H2b");
    assert_eq!(r.decide(t, 0, 4, 4_001, 1, 1_501), NOTHING, "H3a: the sum one cent over");
    assert_eq!(r.net(0), (12_000, 2, 5, 5, 0x7_7661, 5_000), "H3a");
    assert_eq!(r.decide(t, 0, 5, 4_000, 1, 1_501), EGRESS, "H3b: the sum exactly reached");
    assert_eq!(r.net(0), (16_000, 3, 6, 6, 0x67_7661, 5_000), "H3b");
    assert_eq!(r.decide(t, 0, 6, 1, 1, 1_501), NOTHING, "H3c: one cent more");
    assert_eq!(r.net(0), (16_000, 3, 7, 7, 0x767_7661, 5_000), "H3c");
    // account 2 was never opened; its issuer is 1
    assert_eq!(r.decide(t, 2, 0, 100, 1, 1_501), EGRESS, "H4: the network approves for an account that is not open");
    assert_eq!(r.decide(t, 2, 1, 100, 1, 1_501), EGRESS);
    assert_eq!(r.decide(t, 2, 2, 100, 1, 1_501), EGRESS, "H4: the third approval, the number exactly reached");
    assert_eq!(r.net(2), (300, 3, 3, 3, 0x666, 0), "H4");
    assert_eq!(r.decide(t, 2, 3, 100, 1, 1_501), NOTHING, "H4: the fourth is one too many");
    assert_eq!(r.decide(t, 2, 4, 100, 1, 0), NOTHING, "H4: in time, the issuer declines: not open");
    assert_eq!(r.net(2), (300, 3, 5, 5, 0x3_7666, 0), "H4");
    // account 1, issuer 2
    assert_eq!(r.decide(t, 1, 2, 200, 1, NEVER), NOTHING, "H6: not routed and never answered: code 4");
    assert_eq!(r.net(1), (0, 0, 3, 3, 0x400, 0), "H6");
    assert_eq!(r.decide(t, 1, 5, 200, 2, 1_501), EGRESS, "H7a");
    assert_eq!(r.net(1), (200, 1, 6, 6, 0x60_0400, 0), "H7a");
    assert_eq!(r.decide(t, 1, 3, 200, 2, 1_501), NOTHING, "H7b: a late request that a higher number overtook");
    assert_eq!(r.net(1), (200, 1, 6, 6, 0x60_7400, 0), "H7b");
    assert_eq!(r.decide(t, 1, 4, 200, 2, 0), EGRESS, "H7c: in time, a number below network_next is the issuer's to decide");
    assert_eq!(r.net(1), (200, 1, 6, 6, 0x61_7400, 200), "H7c");
    let before = r.m.slots();
    assert_eq!(r.decide(t, 1, 5, 999, 2, 1_501), NOTHING, "H8: a repeat");
    assert_eq!(r.m.slots(), before, "H8: a repeat changes no byte");
    assert_eq!(r.decide(t, 1, 1, 200, 2, 1_501), NOTHING, "H7d");
    assert_eq!(r.net(1), (200, 1, 6, 6, 0x61_7470, 200), "H7d");
    r
}

/// Stage 2: record legs and advices of the first window, then the TICK at 12:00 of the first day.
fn stage2() -> Run {
    let mut r = stage1();
    let t = START_NS + 3 * HOUR;
    assert_eq!(r.record(t, 0, 0, 5_000, 1, 1_500), NOTHING);
    assert_eq!(r.record(t, 0, 1, 5_000, 1, 0), NOTHING, "H9: the record leg with another answer time");
    assert_eq!(r.record(t, 0, 2, 7_000, 1, NEVER), NOTHING, "H9");
    assert_eq!(r.record(t, 0, 3, 7_001, 1, 77), NOTHING);
    assert_eq!(r.record(t, 1, 4, 200, 2, 0), NOTHING);
    assert_eq!(r.record(t, 1, 5, 200, 2, 0), NOTHING);
    assert_eq!(r.advice(t, 0, 1, 1), NOTHING, "H10: the advised amount is not compared");
    assert_eq!(r.advice(t, 0, 5, 4_000), NOTHING, "H10: an advice for an approval without a record leg");
    assert_eq!(r.advice(t, 0, 3, 7_001), NOTHING, "H10: an advice for a decline");
    assert_eq!(r.advice(t, 2, 7, 99_999_999), NOTHING, "H10: an advice for a request nobody made");
    assert_eq!(r.appr(2, 7), (4, 0, 0, 0, 0, 0, 0));
    assert_eq!(r.tick(START_NS + 12 * HOUR), NOTHING);
    r
}

/// Stage 3: a late request after the TICK at noon, a CHECKPOINT, clearings, then the TICK at midnight.
fn stage3() -> (Run, Vec<u8>, u64) {
    let mut r = stage2();
    let t = START_NS + 13 * HOUR;
    assert_eq!(r.decide(t, 0, 7, 1, 1, 1_501), NOTHING, "H11a: a TICK that closes no day leaves the counters");
    assert_eq!(r.net(0), (16_000, 3, 8, 8, 0x7, 0), "H11a");
    assert_eq!(r.checkpoint(), BARRIER);
    let (image, epoch) = (r.m.slots(), r.seq);
    assert_eq!(r.clearing(t, 1, 5, 150), NOTHING);
    assert_eq!(r.clearing(t, 0, 1, 5_001), NOTHING);
    assert_eq!(r.clearing(t, 0, 2, 6_500), NOTHING);
    assert_eq!(r.advice(t, 0, 2, 7_000), NOTHING);
    assert_eq!(r.tick(START_NS + DAY_NS), NOTHING);
    (r, image, epoch)
}

/// Stage 4: after midnight, then the steps around the end of the three-day term.
fn stage4() -> Run {
    let (mut r, _, _) = stage3();
    let t = START_NS + DAY_NS + HOUR;
    assert_eq!(r.decide(t, 0, 8, 7_000, 1, 1_501), EGRESS, "H11b: after the reset the network approves again");
    assert_eq!(r.net(0), (7_000, 1, 9, 9, 0x6, 0), "H11b");
    assert_eq!(r.advice(t, 1, 5, 150), NOTHING);
    assert_eq!(r.appr(1, 5).0, 7);
    r
}

#[test]
fn h00_my_builder_writes_the_record_of_standin_025() {
    let p = leg_payload(1, 7, 77, 5_411, 1, 0);
    let r = data(1_009, 1_830_332_700_000_000_000, 7, 7, 15_000, &p[..16]);
    let hex: String = r[..80].iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        hex,
        "f103000000000000001848a4e4a5661907000000070001a0983a0000000000000000000000000000a75b72eb01000000\
         0000000000000000000000000000000001000000070000004d00000023150100"
    );
    assert!(r[80..].iter().all(|&b| b == 0));
    assert_eq!(record_crc(&r), 0xEB72_5BA7);
}

#[test]
fn h01_to_h08_who_answers_in_the_first_window() {
    stage1();
}

#[test]
fn h09_a_record_leg_with_a_non_zero_byte_after_the_answer_time_is_dead() {
    let mut r = stage1();
    let t = START_NS + 3 * HOUR;
    let s = r.next();
    let mut p = [0u8; 64];
    p[..20].copy_from_slice(&leg_payload(1, r.approval(0, 1), 1, 1, 1, 5));
    p[20] = 1; // record byte 84
    assert_eq!(r.m.push(&data(s, t, r.approval(0, 1), 3, 5_000, &p)), DEAD11);
    let s = r.next();
    p[20] = 0;
    p[63] = 0x80; // record byte 127
    assert_eq!(r.m.push(&data(s, t, 1, 2, 5_000, &p)), DEAD11);
    assert_eq!(r.appr(0, 1), (0, 0, 0, 0, 0, 0, 0));
}

#[test]
fn h10_the_step_at_noon_confirms_what_is_advised_and_no_more() {
    let r = stage2();
    const NOON: u32 = 129_600; // (START_NS + 12 h - OPEN_NS) / 1e9
    assert_eq!(r.appr(0, 0), (1, 1, 1, 0, 5_000, 0, NOON), "the issuer's own approval");
    assert_eq!(r.appr(0, 1), (5, 1, 6, 0, 5_000, 0, NOON), "advised: OPEN, hold of the record leg, not of the advice");
    assert_eq!(r.appr(0, 2), (1, 0, 6, 0, 0, 0, 0), "not advised: PENDING");
    assert_eq!(r.appr(0, 3), (5, 3, 7, 0, 0, 0, NOON), "a decline of the network, advised or not: DECLINED");
    assert_eq!(r.appr(0, 4), (0, 0, 7, 0, 0, 0, 0), "no record leg");
    assert_eq!(r.appr(0, 5), (4, 0, 6, 0, 0, 0, 0), "advised without a record leg: PENDING");
    assert_eq!(r.appr(0, 6), (0, 0, 7, 0, 0, 0, 0));
    assert_eq!(r.i64(r.ledger(0), 8), 10_000, "confirmed_holds of account 0");
    assert_eq!(r.i64(r.auth(0), 8), 40_000, "open_to_buy of account 0");
    assert_eq!(r.net(0), (16_000, 3, 7, 7, 0, 0), "no day closed: the counters stay; the window is closed");
    assert_eq!(r.u16(r.auth(0), 2), 7, "window_base");
    // account 1: request 0 was never sent and is below window_next
    assert_eq!(r.appr(1, 0), (0, 0, 15, 0, 0, 0, 0));
    assert_eq!(r.appr(1, 1), (0, 0, 7, 0, 0, 0, 0));
    assert_eq!(r.appr(1, 2), (0, 0, 4, 0, 0, 0, 0));
    assert_eq!(r.appr(1, 4), (1, 1, 1, 0, 200, 0, NOON));
    assert_eq!(r.appr(1, 5), (1, 0, 6, 0, 0, 0, 0));
    assert_eq!(r.i64(r.auth(1), 8), 9_800);
    assert_eq!(r.net(1), (200, 1, 6, 6, 0, 0));
    // account 2, not open
    assert_eq!(r.appr(2, 0), (0, 0, 6, 0, 0, 0, 0));
    assert_eq!(r.appr(2, 3), (0, 0, 7, 0, 0, 0, 0));
    assert_eq!(r.appr(2, 4), (0, 0, 3, 0, 0, 0, 0));
    assert_eq!(r.i64(r.auth(2), 8), 0);
    assert_eq!(r.net(2), (300, 3, 5, 5, 0, 0));
    // WORLD: last_settle_ns, windows_settled, days_closed, ticks_ignored, recon_breaks
    assert_eq!(r.u64(0, 0), 0x5EED_0606);
    assert_eq!(r.u64(0, 8), START_NS + 12 * HOUR);
    assert_eq!((r.u32(0, 16), r.u32(0, 20), r.u32(0, 24), r.u32(0, 28)), (1, 0, 0, 0));
}

#[test]
fn h11_h13_the_step_at_midnight_resets_posts_and_flags() {
    let (r, _, _) = stage3();
    const NOON: u32 = 129_600;
    const MIDNIGHT: u32 = 172_800;
    assert_eq!(r.net(0), (0, 0, 8, 8, 0, 0), "H11: the reset; network_next stays");
    assert_eq!(r.net(1), (0, 0, 6, 6, 0, 0));
    assert_eq!(r.net(2), (0, 0, 5, 5, 0, 0), "H11: also for an account that is not open");
    assert_eq!(r.appr(0, 0), (1, 1, 1, 0, 5_000, 0, NOON), "half a day of a three-day term");
    assert_eq!(r.appr(0, 1), (7, 2, 6, 2, 0, 5_001, MIDNIGHT), "H13a: advised hold cleared for one cent more: OVER_CLEARED");
    assert_eq!(r.appr(0, 2), (7, 2, 6, 0, 0, 6_500, MIDNIGHT), "H13b: advice after the clearing, same window: no flag");
    assert_eq!(r.appr(1, 5), (3, 2, 6, 1, 0, 150, MIDNIGHT), "H13c: cleared before it was advised: NO_APPROVAL");
    assert_eq!(r.appr(0, 7), (0, 0, 7, 0, 0, 0, 0));
    assert_eq!(r.i64(r.ledger(0), 0), 11_501, "posted_balance");
    assert_eq!(r.i64(r.ledger(0), 8), 5_000, "confirmed_holds");
    assert_eq!(r.i64(r.ledger(0), 16), 11_501, "cycle_purchases");
    assert_eq!(r.u16(r.ledger(0), 26), 2, "cycle_purchase_count");
    assert_eq!(r.i64(r.auth(0), 8), 33_499, "open_to_buy");
    assert_eq!(r.i64(r.ledger(1), 0), 150);
    assert_eq!(r.i64(r.auth(1), 8), 9_650);
    assert_eq!((r.u32(0, 16), r.u32(0, 20), r.u32(0, 24), r.u32(0, 28)), (2, 1, 0, 0));
}

#[test]
fn h12_the_last_second_of_a_term_and_the_step_after() {
    let mut r = stage4();
    const NOON: u32 = 129_600;
    // one second before three days after the confirming step; it closes two days
    assert_eq!(r.tick(START_NS + 3 * DAY_NS + 12 * HOUR - SEC), NOTHING);
    assert_eq!(r.appr(0, 0), (1, 1, 1, 0, 5_000, 0, NOON), "259,199 s: one short");
    assert_eq!(r.appr(1, 4), (1, 1, 1, 0, 200, 0, NOON));
    assert_eq!(r.appr(1, 5), (7, 2, 6, 1, 0, 150, 172_800), "H13d: an advice a window after the clearing heals nothing");
    assert_eq!(r.appr(0, 8), (0, 0, 6, 0, 0, 0, 0));
    assert_eq!(r.net(0), (0, 0, 9, 9, 0, 0));
    assert_eq!(r.u32(0, 20), 3, "days_closed");
    // the term is reached, but this step closes no day
    assert_eq!(r.tick(START_NS + 3 * DAY_NS + 12 * HOUR), NOTHING);
    assert_eq!(r.appr(0, 0), (1, 1, 1, 0, 5_000, 0, NOON), "a step that closes no day expires nothing");
    assert_eq!(r.u32(0, 16), 4, "windows_settled");
    // the next midnight
    assert_eq!(r.tick(START_NS + 4 * DAY_NS), NOTHING);
    assert_eq!(r.appr(0, 0), (1, 4, 1, 0, 0, 0, 432_000), "EXPIRED");
    assert_eq!(r.appr(1, 4), (1, 4, 1, 0, 0, 0, 432_000));
    assert_eq!(r.i64(r.ledger(0), 8), 0);
    assert_eq!(r.i64(r.auth(0), 8), 38_499);
    assert_eq!(r.i64(r.auth(1), 8), 9_850);
    assert_eq!(r.appr(0, 5), (4, 0, 6, 0, 0, 0, 0), "advised, never recorded: PENDING past the term");
    assert_eq!(r.appr(0, 8), (0, 0, 6, 0, 0, 0, 0), "never advised: PENDING past the term");
}

fn p2(timer: u32, max: u32, sum: u32, count: u32) -> Params {
    Params { accounts: 1, days: 1, approvals: 4, issuers: 1, standin_timer_ms: timer, standin_max_amount: max, standin_day_sum: sum, standin_day_count: count, ..p1() }
}

#[test]
fn h05_zero() {
    // every limit 0, timer 0
    let mut r = Run::new(&p2(0, 0, 0, 0), 1);
    let t = START_NS;
    r.open(t, 0, 1_000, 5);
    assert_eq!(r.decide(t, 0, 0, 1, 1, 0), EGRESS, "timer 0, answer after 0 ms: in time");
    assert_eq!(r.decide(t, 0, 1, 1, 1, 1), NOTHING, "timer 0, 1 ms: late; a limit of 0 never approves");
    assert_eq!(r.net(0), (0, 0, 2, 2, 0x71, 1));
    // the number alone is 0
    let mut r = Run::new(&p2(0, 5, 5, 0), 1);
    assert_eq!(r.decide(t, 0, 0, 1, 1, 1), NOTHING, "count 0");
    assert_eq!(r.net(0), (0, 0, 1, 1, 0x7, 0));
    // the sum alone is 0
    let mut r = Run::new(&p2(0, 5, 0, 5), 1);
    assert_eq!(r.decide(t, 0, 0, 1, 1, 1), NOTHING, "sum 0");
    // the amount alone is 0
    let mut r = Run::new(&p2(0, 0, 5, 5), 1);
    assert_eq!(r.decide(t, 0, 0, 1, 1, 1), NOTHING, "max 0");
    // all three exactly reached by one request
    let mut r = Run::new(&p2(0, 5, 5, 1), 1);
    assert_eq!(r.decide(t, 0, 0, 5, 1, 1), EGRESS, "5 = max = sum, 1 = count");
    assert_eq!(r.net(0), (5, 1, 1, 1, 0x6, 0));
    assert_eq!(r.decide(t, 0, 1, 1, 1, 1), NOTHING);
    assert_eq!(r.net(0), (5, 1, 2, 2, 0x76, 0));
}

fn p3() -> Params {
    Params { accounts: 1, days: 1, approvals: 40, issuers: 1, standin_timer_ms: 2_000, standin_max_amount: 20_000, standin_day_sum: 50_000, standin_day_count: 5, ..p1() }
}

#[test]
fn h14_h15_the_request_limit_and_the_end_of_the_log() {
    let mut r = Run::new(&p3(), 1);
    let t = START_NS;
    let a = r.auth(0);
    r.open(t, 0, 100_000, 5);
    assert_eq!(r.limit_set(t, 0, 3), NOTHING);
    assert_eq!(r.decide(t, 0, 0, 100, 1, 2_001), EGRESS, "H15: late, counted by the limit, approved by the network");
    assert_eq!((r.u16(a, 40), r.u16(a, 42), r.u16(a, 44)), (3, 1, 1));
    assert_eq!(r.decide(t, 0, 1, 100, 1, 2_000), EGRESS);
    assert_eq!(r.decide(t, 0, 2, 100, 1, 0), EGRESS);
    assert_eq!(r.decide(t, 0, 3, 100, 1, 0), NOTHING, "H15: the limit is used up: 5");
    assert_eq!((r.u16(a, 42), r.u16(a, 44)), (3, 4));
    assert_eq!(r.decide(t, 0, 4, 100, 1, 2_001), EGRESS, "H15: the limit refuses, the network's approval stands");
    assert_eq!(r.decide(t, 0, 5, 30_000, 1, 2_001), NOTHING, "H15: the limit refuses, the network's decline stands as 7");
    assert_eq!((r.u16(a, 42), r.u16(a, 44)), (3, 6));
    assert_eq!(r.net(0), (200, 2, 6, 6, 0x76_5116, 200));
    for n in 6..16 {
        assert_eq!(r.decide(t, 0, n, 1, 1, 0), NOTHING);
    }
    assert_eq!(r.net(0), (200, 2, 16, 16, 0x5555_5555_5576_5116, 200));
    assert_eq!(r.decide(t, 0, 16, 100, 1, 2_001), NOTHING, "H14: beyond the log the network approves and nothing is emitted");
    assert_eq!(r.net(0), (300, 3, 17, 17, 0x5555_5555_5576_5116, 200), "H14: the counters rise");
    assert_eq!(r.decide(t, 0, 17, 100, 1, 0), NOTHING);
    assert_eq!(r.net(0), (300, 3, 18, 18, 0x5555_5555_5576_5116, 200));
    assert_eq!((r.u16(a, 42), r.u16(a, 44)), (3, 18));
    assert_eq!(r.record(t, 0, 16, 100, 1, 2_001), NOTHING);
    assert_eq!(r.tick(START_NS), NOTHING, "the TICK at START_NS is effective and closes no day");
    assert_eq!(r.appr(0, 16), (1, 3, 15, 0, 0, 0, 86_400), "H14: settlement gives it 15 and declines");
    assert_eq!(r.appr(0, 17), (0, 0, 15, 0, 0, 0, 0));
    assert_eq!(r.appr(0, 5), (0, 0, 7, 0, 0, 0, 0));
    assert_eq!(r.appr(0, 3), (0, 0, 5, 0, 0, 0, 0));
    assert_eq!(r.net(0), (300, 3, 18, 18, 0, 0), "the step at START_NS is no reset");
    assert_eq!(r.u32(0, 28), 1, "recon_breaks: two approvals of the issuer without a record leg, one account");
    assert_eq!(r.tick(START_NS + DAY_NS), NOTHING, "a TICK at END_NS is effective");
    assert_eq!(r.net(0), (0, 0, 18, 18, 0, 0), "and it is a reset");
    assert_eq!(r.u16(a, 42), 3, "the count of the limit outlives the reset");
}

#[test]
fn h16_versions_5_and_6_over_a_stream_without_answer_times() {
    let mut five = Run::new(&Params { rules_version: 5, standin_timer_ms: NEVER, standin_max_amount: NEVER, standin_day_sum: NEVER, standin_day_count: NEVER, ..p1() }, 2);
    let mut six = Run::new(&p1(), 2);
    let mut step = |f: &dyn Fn(&mut Run) -> Outcome, what: &str| {
        let (o5, o6) = (f(&mut five), f(&mut six));
        assert_eq!(o5, o6, "{what}");
        let (mut s5, mut s6) = (five.m.slots(), six.m.slots());
        for a in 0..3usize {
            let at = (1 + a) * 64 + 36;
            assert_eq!(&s5[at..at + 2], &[0, 0], "{what}: network_next at version 5");
            let wn = [s6[(1 + a) * 64 + 4], s6[(1 + a) * 64 + 5]];
            assert_eq!(&s6[at..at + 2], &wn, "{what}: network_next is window_next at version 6");
            s5[at..at + 2].fill(0);
            s6[at..at + 2].fill(0);
        }
        assert_eq!(s5, s6, "{what}: slots");
    };
    let t = START_NS + HOUR;
    step(&|r| r.open(t, 0, 9_000, 28), "open 0");
    step(&|r| r.open(t, 1, 300, 28), "open 1");
    step(&|r| r.limit_set(t, 1, 2), "limit 1");
    step(&|r| r.decide(t, 0, 0, 4_000, 1, 0), "d00");
    step(&|r| r.decide(t, 0, 1, 5_001, 1, 0), "d01 funds");
    step(&|r| r.decide(t, 0, 3, 5_000, 1, 0), "d03");
    step(&|r| r.decide(t, 0, 2, 1, 2, 0), "d02 no route");
    step(&|r| r.decide(t, 1, 0, 100, 2, 0), "d10");
    step(&|r| r.decide(t, 1, 1, 100, 2, 0), "d11");
    step(&|r| r.decide(t, 1, 2, 100, 2, 0), "d12 limit");
    step(&|r| r.decide(t, 2, 0, 100, 1, 0), "d20 not open");
    step(&|r| r.record(t, 0, 0, 4_000, 1, 0), "r00");
    step(&|r| r.record(t, 0, 3, 5_000, 1, 0), "r03");
    step(&|r| r.record(t, 1, 0, 100, 2, 0), "r10");
    step(&|r| r.tick(START_NS), "tick0");
    step(&|r| r.checkpoint(), "cp");
    step(&|r| r.clearing(t, 0, 0, 4_100), "c00");
    step(&|r| r.decide(t, 0, 4, 10, 1, 0), "d04");
    step(&|r| r.tick(START_NS + DAY_NS), "tick1");
    step(&|r| r.tick(START_NS + 5 * DAY_NS), "tick5");
    step(&|r| r.checkpoint(), "cp");
    // what version 5 does not know
    assert_eq!(five.decide(t, 0, 9, 10, 1, 1), DEAD11, "version 5: an answer time is a non-zero reserved byte");
    assert_eq!(five.advice(t, 0, 0, 10), DEAD11, "version 5: kind 7 is unknown");
    assert_eq!(six.decide(t, 0, 9, 10, 1, 1), EGRESS);
    assert_eq!(six.advice(t, 0, 0, 10), NOTHING);
}

#[test]
fn h17_parameters_at_their_edges() {
    let ok = |p: Params| Model::new(&p).is_ok();
    let named = |p: Params, name: &str| Model::new(&p).err().is_some_and(|e| e.contains(name));
    assert!(ok(Params { standin_timer_ms: 4_294_967_294, standin_max_amount: 99_999_999, standin_day_sum: 99_999_999, standin_day_count: 255, ..p1() }));
    assert!(ok(Params { standin_timer_ms: 0, standin_max_amount: 0, standin_day_sum: 0, standin_day_count: 0, ..p1() }));
    assert!(ok(Params { standin_max_amount: 1, standin_day_sum: 0, standin_day_count: 200, ..p1() }), "no order among the limits");
    assert!(named(Params { standin_timer_ms: 4_294_967_295, ..p1() }, "STANDIN_TIMER_MS"));
    assert!(named(Params { standin_max_amount: 100_000_000, ..p1() }, "STANDIN_MAX_AMOUNT"));
    assert!(named(Params { standin_day_sum: 100_000_000, ..p1() }, "STANDIN_DAY_SUM"));
    assert!(named(Params { standin_day_count: 256, ..p1() }, "STANDIN_DAY_COUNT"));
    assert!(named(Params { rules_version: 7, ..p1() }, "rules_version"));
    assert!(named(Params { rules_version: 0, ..p1() }, "rules_version"));
    assert!(ok(Params { rules_version: 5, standin_timer_ms: NEVER, standin_max_amount: NEVER, standin_day_sum: NEVER, standin_day_count: NEVER, ..p1() }));
    assert!(named(Params { hold_days: 0, ..p1() }, "HOLD_DAYS"));
    assert!(named(Params { late_fee_first: 65_536, late_fee_repeat: 65_536, ..p1() }, "LATE_FEE_FIRST"));
}

#[test]
fn h18_advices_that_are_refused() {
    let mut r = stage1();
    let t = START_NS + 3 * HOUR;
    let good = leg_payload(1, r.approval(0, 1), 0, 0, 0, 0);
    let mut push = |r: &mut Run, domain: u32, cat: u16, amount: i64, payload: &[u8]| {
        let s = r.next();
        r.m.push(&data(s, t, domain, cat, amount, payload))
    };
    let d = r.approval(0, 1);
    assert_eq!(push(&mut r, d, 7, 1, &good[..16]), NOTHING, "the good one");
    assert_eq!(push(&mut r, d + 1, 7, 1, &good[..16]), DEAD11, "domain_id differs from approval_slot");
    assert_eq!(push(&mut r, 1, 7, 1, &good[..16]), DEAD11, "addressed to an AUTH slot");
    assert_eq!(push(&mut r, d, 7, 1, &leg_payload(2, d, 0, 0, 0, 0)[..16]), DEAD11, "account_slot of another account");
    assert_eq!(push(&mut r, d, 7, 1, &leg_payload(0, d, 0, 0, 0, 0)[..16]), DEAD11, "account_slot 0");
    assert_eq!(push(&mut r, d, 7, 1, &leg_payload(1, d, 0, 0, 0, 1)), DEAD11, "record byte 80 is not zero");
    assert_eq!(push(&mut r, d, 7, 0, &good[..16]), DEAD11, "amount 0");
    assert_eq!(push(&mut r, d, 7, 100_000_000, &good[..16]), DEAD11, "amount above 99,999,999");
    assert_eq!(push(&mut r, d, 7, 99_999_999, &good[..16]), NOTHING, "amount 99,999,999");
    assert_eq!(push(&mut r, d, 8, 1, &good[..16]), DEAD11, "kind 8 is unknown at 6");
    assert_eq!(push(&mut r, d, 4, 1, &leg_payload(1, d, 0, 0, 0, 1)), DEAD11, "a clearing with an answer time");
    let s = r.next();
    let late = data(s, (START_DAY + 20) * DAY_NS, d, 7, 1, &good[..16]);
    assert_eq!(r.m.push(&late), DEAD11, "stamped at END_NS");
    assert_eq!(r.appr(0, 1).0, 4, "only the bit of the advice is set");
}

#[test]
fn h19_a_model_from_the_table_at_noon_goes_on_with_the_counters() {
    let (full, image, epoch) = stage3();
    let mut again = Run { m: Model::from_table(&p1(), &image, epoch).expect("a table"), seq: epoch, a: 3, c: 2, n: 24 };
    assert_eq!(again.net(0), (16_000, 3, 8, 8, 0x7, 0), "the image holds counters above 0");
    let t = START_NS + 13 * HOUR;
    assert_eq!(again.clearing(t, 1, 5, 150), NOTHING);
    assert_eq!(again.clearing(t, 0, 1, 5_001), NOTHING);
    assert_eq!(again.clearing(t, 0, 2, 6_500), NOTHING);
    assert_eq!(again.advice(t, 0, 2, 7_000), NOTHING);
    assert_eq!(again.tick(START_NS + DAY_NS), NOTHING);
    assert_eq!(again.m.slots(), full.m.slots());
    // a CHECKPOINT at or below the epoch is a dead letter with host reason 9
    let stale = control(epoch, 0, 0xFF);
    let mut m = Model::from_table(&p1(), &image, epoch).unwrap();
    assert_eq!(m.push(&stale).dead_letter, Some(DeadLetter { reason: 9, op_index: 0xFF }));
    assert!(Model::from_table(&p1(), &image[1..], epoch).is_err());
}

/// Not a line of version 6 (the year change is not built): what the oracle does when a table of a
/// version 5 run is handed to a model of version 6. Printed, not judged.
#[test]
fn h20_observation_a_version_5_table_under_version_6() {
    let mut five = Run::new(&Params { rules_version: 5, ..p1() }, 2);
    let t = START_NS + HOUR;
    five.open(t, 0, 9_000, 28);
    five.decide(t, 0, 0, 100, 1, 0);
    five.decide(t, 0, 1, 100, 1, 0);
    five.checkpoint();
    let mut six = Run { m: Model::from_table(&p1(), &five.m.slots(), five.seq).unwrap(), seq: five.seq, a: 3, c: 2, n: 24 };
    println!("after the change: (sum, count, network_next, window_next, log, holds) = {:?}", six.net(0));
    let o = six.decide(t, 0, 2, 100, 1, 1_501);
    println!("a late request 2: {o:?}, then {:?}", six.net(0));
}

/// The author's break "O-1": example S64 of `stand-in-examples.md`, whose sentence says that after
/// the resumption request 1 needs `standin_sum`. By hand: request 1 is for 30,001 cents, above
/// STANDIN_MAX_AMOUNT 20,000, so the network declines it whatever the sum holds; an image that lost
/// the two counters gives the same outcomes, and differs at 11:00 in the counters alone. An image
/// that lost the count of the request limit gives request 2 another answer.
#[test]
fn h21_s64_request_1_does_not_need_the_sum() {
    let p = Params {
        accounts: 2, start_day: 21_184, days: 31, approvals: 20, issuers: 4, rules_version: 6, run_tag: 1,
        late_fee_first: 3_000, late_fee_repeat: 4_100, hold_days: 7,
        standin_timer_ms: 2_000, standin_max_amount: 20_000, standin_day_sum: 50_000, standin_day_count: 5,
    };
    let jan1 = 21_184 * DAY_NS;
    let min = 60 * SEC;
    let mut r = Run::new(&p, 1);
    assert_eq!(r.open(jan1 - HOUR, 0, 100_000, 15), NOTHING);
    assert_eq!(r.limit_set(jan1 - 50 * min, 0, 2), NOTHING);
    for h in 0..=9 {
        r.tick(jan1 + h * HOUR);
    }
    assert_eq!(r.decide(jan1 + 9 * HOUR + 30 * min, 0, 0, 20_000, 1, NEVER), EGRESS);
    assert_eq!(r.record(jan1 + 9 * HOUR + 30 * min, 0, 0, 20_000, 1, NEVER), NOTHING);
    r.tick(jan1 + 10 * HOUR);
    let payment = |r: &mut Run, ts: u64, number: u16, x: i64| {
        let s = r.next();
        let mut pl = [0u8; 6];
        pl[0..4].copy_from_slice(&1u32.to_le_bytes());
        pl[4..6].copy_from_slice(&number.to_le_bytes());
        let rec = data(s, ts, 3, 5, x, &pl);
        r.m.push(&rec)
    };
    assert_eq!(payment(&mut r, jan1 + 10 * HOUR + 20 * min, 1, 4_000), NOTHING);
    assert_eq!(r.checkpoint(), BARRIER);
    assert_eq!(r.net(0), (20_000, 1, 1, 1, 0, 0), "the state row of 10:40");
    assert_eq!((r.u16(1, 40), r.u16(1, 42), r.u16(1, 44)), (2, 1, 1));
    assert_eq!(r.appr(0, 0), (1, 0, 6, 0, 0, 0, 0));
    let image = r.m.slots();
    let mut lost_sum = image.clone();
    lost_sum[64 + 32..64 + 36].fill(0);
    lost_sum[64 + 38] = 0;
    let mut lost_limit = image.clone();
    lost_limit[64 + 42..64 + 44].fill(0);
    let go_on = |table: &[u8]| {
        let mut m = Run { m: Model::from_table(&p, table, r.seq).unwrap(), seq: r.seq, a: 2, c: 1, n: 20 };
        let t = jan1 + 10 * HOUR;
        let o = vec![
            payment(&mut m, t + 45 * min, 0, 3_000),
            m.advice(t + 50 * min, 0, 0, 20_000),
            m.decide(t + 51 * min, 0, 1, 30_001, 1, NEVER),
            m.record(t + 51 * min, 0, 1, 30_001, 1, NEVER),
            m.decide(t + 52 * min, 0, 2, 100, 1, 0),
            m.record(t + 52 * min, 0, 2, 100, 1, 0),
            m.tick(jan1 + 11 * HOUR),
        ];
        (o, m)
    };
    let (kept_o, kept) = go_on(&image);
    let (lost_o, lost) = go_on(&lost_sum);
    let (limit_o, _) = go_on(&lost_limit);
    assert_eq!(kept_o, vec![NOTHING; 7], "the page: every record after the resumption is dropped");
    // the state row of 11:00
    assert_eq!(kept.i64(3, 0), -7_000);
    assert_eq!(kept.i64(3, 8), 20_000);
    assert_eq!(kept.i64(1, 8), 87_000);
    assert_eq!((kept.u16(1, 42), kept.u16(1, 44)), (2, 3));
    assert_eq!(kept.net(0), (20_000, 1, 3, 3, 0, 0));
    assert_eq!(kept.appr(0, 0), (5, 1, 6, 0, 20_000, 0, 86_400 + 11 * 3_600));
    assert_eq!((kept.appr(0, 1).2, kept.appr(0, 2).2), (7, 5));
    // the image without the counters
    assert_eq!(lost_o, kept_o, "O-1: no outcome after the resumption needs standin_sum");
    let (a, b) = (kept.m.slots(), lost.m.slots());
    let differing: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
    assert_eq!(differing, vec![64 + 32, 64 + 33, 64 + 38], "only the counters of the last state row differ (20,000 = 0x4E20)");
    // the image without the count of the limit: request 2 is approved and emitted
    assert_ne!(limit_o, kept_o, "request 2 does need the request limit");
    assert_eq!(limit_o[4], EGRESS);
}
