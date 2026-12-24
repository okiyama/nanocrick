//! Inspector's test: a model of rules-design.md §3.4 to §6.5 written from the text alone, against the pipeline
//! (chain + Settlement in the engine, several partitions), at both rules versions, over random streams.
use nanocrick::{Pipeline, StateTable, TickHandler, WireRecord};
use nc_abi::bytemuck::Zeroable;
use nc_datagen::SplitMix64;
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use nc_gym_card::settle::Settlement;
use nc_gym_card::wire::{RunConstants, RunParams};
use std::sync::{Arc, Mutex};

const DAY: u64 = 86_400_000_000_000;
const HOUR: u64 = DAY / 24;
const JAN_1: u64 = 21_184;
const DAYS: u64 = 100;
const A: u32 = 3;
const C: u32 = 4;
const N: u32 = 8;
const I: u32 = 2;
const TAG: u64 = 0x0123_4567_89AB_CDEF;
const OPEN: u64 = (JAN_1 - 1) * DAY;
const START: u64 = JAN_1 * DAY;
const END: u64 = (JAN_1 + DAYS) * DAY;
const MAX: i64 = 99_999_999;
const F_AP: u32 = 1 + 2 * A + A * C;
const SLOTS: u32 = F_AP + A * N;
/// First days of the months from January 2028, as epoch days.
const MONTHS: [u64; 7] = [21_184, 21_215, 21_244, 21_275, 21_305, 21_336, 21_366];

fn dom(d: u64) -> u64 {
    if d < JAN_1 { return d - (JAN_1 - 31) + 1; }
    d - MONTHS.iter().rev().find(|m| **m <= d).unwrap() + 1
}

#[derive(Clone, Default)]
struct Stmt { prev: i64, purch: i64, newb: i64, closing: u32, cut: u32, due: u32, count: u16, idx: u16, status: u8, flags: u8, min: u32, pays: i64 }
#[derive(Clone, Default)]
struct Appr { legs: u8, mcc: u16, req: u32, req_s: u32, merch: u32, clr: u32, clr_s: u32, state: u8, resp: u8, flags: u8, hold: u32, posted: u32, settled: u32 }
#[derive(Clone, Default)]
struct Acct {
    status: u8, cday: u8, base: u32, next: u32, otb: i64, log: [u8; 16], limit: u32, hw: u32,
    bal: i64, holds: i64, purch: i64, cycles: u16, pcount: u16, pw: u64, pnext: u32, cpay: i64, late: u8,
    st: Vec<Stmt>, ap: Vec<Appr>,
}
#[derive(Clone)]
struct Model { r: u32, tag: u64, last: u64, wins: u32, days: u32, ign: u32, breaks: u32, ac: Vec<Acct>, egress: Vec<[u8; 128]>, dead: Vec<[u8; 128]>, seen: [u32; 8] }

fn b(r: &WireRecord) -> [u8; 128] { *nc_abi::bytemuck::cast_ref(r) }
fn u16_at(s: &[u8], i: usize) -> u16 { u16::from_le_bytes([s[i], s[i + 1]]) }
fn u32_at(s: &[u8], i: usize) -> u32 { u32::from_le_bytes(s[i..i + 4].try_into().unwrap()) }
fn sec(ts: u64) -> u32 { ((ts - OPEN) / 1_000_000_000) as u32 }

impl Model {
    fn new(r: u32) -> Model {
        let a = Acct { st: vec![Stmt::default(); C as usize], ap: vec![Appr::default(); N as usize], ..Acct::default() };
        Model { r, tag: 0, last: 0, wins: 0, days: 0, ign: 0, breaks: 0, ac: vec![a; A as usize], egress: vec![], dead: vec![], seen: [0; 8] }
    }
    fn accepts(&self, r: &WireRecord) -> bool {
        let p = &r.payload;
        let (k, d, v) = (r.category_code, r.domain_id, r.primary_value);
        if r.record_flags & 1 == 0 || r.timestamp_ns < OPEN || r.timestamp_ns >= END || v < 1 || v > MAX || r.secondary_value != 0 { return false; }
        let zero = |from: usize| p[from..].iter().all(|x| *x == 0);
        let (s, h) = (u32_at(p, 0), u32_at(p, 4));
        match k {
            1 => (1..=A).contains(&d) && (1..=28).contains(&p[0]) && zero(1),
            2..=4 => {
                (1..=A).contains(&s) && (F_AP..SLOTS).contains(&h) && (h - F_AP) / N == s - 1 && d == (if k == 2 { s } else { h }) && zero(16)
            }
            5 => self.r == 2 && (1 + A..=2 * A).contains(&d) && u64::from(s) + u64::from(A) == u64::from(d) && u16_at(p, 4) != 65_535 && zero(6),
            _ => false,
        }
    }
    fn data(&mut self, r: &WireRecord) {
        if r.domain_id >= SLOTS || !self.accepts(r) {
            let mut x = b(r);
            let (op, why) = if r.domain_id >= SLOTS { (0xFF, 8) } else { (0, 11) };
            x[45] = op;
            x[46] = why;
            self.dead.push(x);
            return;
        }
        let (p, v) = (&r.payload, r.primary_value);
        if r.category_code == 1 {
            let c = &mut self.ac[r.domain_id as usize - 1];
            if c.status == 0 { (c.status, c.cday, c.limit) = (1, p[0], v as u32); c.otb += v; }
            return;
        }
        if r.category_code == 5 {
            let m = u32::from(u16_at(p, 4));
            let c = &mut self.ac[(r.domain_id - 1 - A) as usize];
            if m >= c.pnext { c.pw += v as u64; c.pnext = m + 1; self.seen[0] += 1; } else { self.seen[1] += 1; }
            return;
        }
        let k = u32_at(p, 4) - F_AP;
        let (a, n) = (k / N, k % N);
        let c = &mut self.ac[a as usize];
        if r.category_code == 2 {
            if n < c.base { return; }
            let i = (n - c.base) as usize;
            if i >= 16 { c.next = c.next.max(n + 1); return; }
            if c.log[i] != 0 { return; }
            let code = if u32::from(u16_at(p, 14)) != 1 + a % I { 4 } else if c.status != 1 { 3 } else if v > c.otb - i64::from(c.hw) { 2 } else { 1 };
            c.log[i] = code;
            c.next = c.next.max(n + 1);
            if code == 1 {
                c.hw += v as u32;
                let mut e = *r;
                e.status_flag = 2;
                e.record_crc32 = nc_abi::record_crc32(&e);
                self.egress.push(b(&e));
            }
            return;
        }
        let x = &mut c.ap[n as usize];
        if r.category_code == 3 {
            if x.legs & 1 == 0 { x.legs |= 1; (x.mcc, x.req, x.req_s, x.merch) = (u16_at(p, 12), v as u32, sec(r.timestamp_ns), u32_at(p, 8)); }
        } else if x.legs & 2 == 0 { x.legs |= 2; (x.clr, x.clr_s) = (v as u32, sec(r.timestamp_ns)); }
    }
    fn tick(&mut self, s: u64) {
        self.tag = TAG;
        if s < START || s > END || s <= self.last { self.ign += 1; return; }
        let v2 = self.r == 2;
        for c in &mut self.ac {
            for n in c.base..c.next { let i = (n - c.base) as usize; c.ap[n as usize].resp = if i < 16 && c.log[i] != 0 { c.log[i] } else { 15 }; }
            let mut t = 0u64;
            for i in 0..16 { let n = c.base as usize + i; if n < N as usize && c.log[i] == 1 && c.ap[n].legs & 1 == 1 { t += u64::from(c.ap[n].req); } }
            if t != u64::from(c.hw) { self.breaks += 1; }
            (c.log, c.hw, c.base) = ([0; 16], 0, c.next);
            for x in &mut c.ap {
                let mut hit = false;
                if x.state == 0 && x.legs & 1 == 1 && x.resp != 0 {
                    hit = true;
                    if x.resp == 1 { x.state = 1; x.hold = x.req; c.holds += i64::from(x.hold); } else { x.state = 3; }
                }
                if x.legs & 2 == 2 && x.posted == 0 {
                    hit = true;
                    match x.state { 1 => { c.holds -= i64::from(x.hold); x.hold = 0; if x.clr > x.req { x.flags = 2; } x.state = 2; } 0 => { x.flags = 1; x.state = 2; } _ => x.flags = 1 }
                    x.posted = x.clr;
                    c.bal += i64::from(x.clr); c.purch += i64::from(x.clr); c.pcount += 1;
                }
                if hit { x.settled = sec(s); }
            }
            if v2 { c.bal -= c.pw as i64; c.cpay += c.pw as i64; c.pw = 0; }
        }
        let p = if self.last == 0 { START } else { self.last };
        for d in p / DAY..s / DAY {
            self.days += 1;
            for c in &mut self.ac {
                if v2 && c.cycles >= 1 {
                    let z = &c.st[c.cycles as usize - 1];
                    if u64::from(z.due) == d {
                        if c.cpay < i64::from(z.min) { c.late = 1; self.seen[2] += 1; } else { self.seen[3] += 1; }
                        if c.cpay == i64::from(z.min) && z.min > 0 { self.seen[4] += 1; }
                    }
                }
            }
            for c in &mut self.ac {
                if c.status != 1 || u64::from(c.cday) != dom(d) || u32::from(c.cycles) >= C { continue; }
                let k = c.cycles as usize;
                let e = if c.cday <= 5 { c.cday + 23 } else { c.cday - 5 };
                let mut due = s / DAY + 21;
                while dom(due) != u64::from(e) { due += 1; }
                let prev = if k == 0 { 0 } else { c.st[k - 1].newb };
                let mut z = Stmt { prev, purch: c.purch, newb: c.bal, closing: d as u32, cut: (s / DAY) as u32, due: due as u32, count: c.pcount, idx: k as u16, status: 1, ..Stmt::default() };
                if v2 {
                    z.pays = c.cpay;
                    z.flags = c.late;
                    z.min = if c.bal <= 0 { 0 } else { let one = c.bal / 100; let g = if one > 2_500 { one } else { 2_500 }; c.bal.min(MAX).min(g) as u32 };
                    self.seen[5] += u32::from(c.late);
                    self.seen[6] += u32::from(c.bal < 0);
                    self.seen[7] += u32::from(z.min > 0 && z.min < 2_500);
                    (c.cpay, c.late) = (0, 0);
                }
                c.st[k] = z;
                (c.purch, c.pcount, c.cycles) = (0, 0, c.cycles + 1);
            }
        }
        for c in &mut self.ac { c.otb = i64::from(c.limit) - c.bal - c.holds; }
        self.last = s;
        self.wins += 1;
    }
    fn image(&self) -> Vec<u8> {
        let mut t = vec![0u8; SLOTS as usize * 64];
        let mut put = |slot: u32, at: usize, x: &[u8]| t[slot as usize * 64 + at..][..x.len()].copy_from_slice(x);
        macro_rules! w { ($s:expr, $($at:expr => $v:expr),*) => { $( put($s, $at, &$v.to_le_bytes()); )* } }
        w!(0, 0 => self.tag, 8 => self.last, 16 => self.wins, 20 => self.days, 24 => self.ign, 28 => self.breaks);
        for (a, c) in (0u32..).zip(&self.ac) {
            let log = c.log.iter().rev().fold(0u64, |l, x| l << 4 | u64::from(*x));
            w!(1 + a, 0 => c.status, 1 => c.cday, 2 => (c.base as u16), 4 => (c.next as u16), 8 => c.otb, 16 => log, 24 => c.limit, 28 => c.hw);
            w!(1 + A + a, 0 => c.bal, 8 => c.holds, 16 => c.purch, 24 => c.cycles, 26 => c.pcount, 32 => (c.pw | u64::from(c.pnext) << 48), 48 => c.cpay, 56 => c.late);
            for (k, z) in (0u32..).zip(&c.st) {
                w!(1 + 2 * A + a * C + k, 0 => z.prev, 8 => z.purch, 16 => z.newb, 24 => z.closing, 28 => z.cut, 32 => z.due, 36 => z.count, 38 => z.idx, 40 => z.status, 41 => z.flags, 44 => z.min, 48 => z.pays);
            }
            for (n, x) in (0u32..).zip(&c.ap) {
                w!(F_AP + a * N + n, 0 => x.legs, 2 => x.mcc, 4 => x.req, 8 => x.req_s, 12 => x.merch, 16 => x.clr, 20 => x.clr_s, 48 => x.state, 49 => x.resp, 50 => x.flags, 52 => x.hold, 56 => x.posted, 60 => x.settled);
            }
        }
        t
    }
}

fn blank(status: u8, ts: u64) -> WireRecord { WireRecord { status_flag: status, timestamp_ns: ts, ..WireRecord::zeroed() } }
fn seal(mut r: WireRecord) -> WireRecord { r.record_flags |= 1; r.record_crc32 = nc_abi::record_crc32(&r); r }
fn data(kind: u16, ts: u64, domain: u32, v: i64) -> WireRecord { WireRecord { category_code: kind, layout_id: 0xA0, domain_id: domain, primary_value: v, ..blank(1, ts) } }
fn put32(r: &mut WireRecord, at: usize, v: u32) { r.payload[at..at + 4].copy_from_slice(&v.to_le_bytes()); }
fn put16(r: &mut WireRecord, at: usize, v: u16) { r.payload[at..at + 2].copy_from_slice(&v.to_le_bytes()); }
fn pay(ts: u64, a: u32, m: u16, v: i64) -> WireRecord { let mut r = data(5, ts, 1 + A + a, v); put32(&mut r, 0, 1 + a); put16(&mut r, 4, m); seal(r) }

type Seen = (Vec<Vec<u8>>, Vec<[u8; 128]>, Vec<[u8; 128]>);
fn pipeline(rv: u32, stream: &[WireRecord], partition: &'static [usize], batch: usize) -> Seen {
    let k = RunConstants::new(&RunParams { accounts: A, start_day: JAN_1 as u32, days: DAYS as u32, approvals: N, issuers: I, rules_version: rv, run_tag: TAG }).unwrap();
    assert_eq!((k.statements(), k.slot_count()), (C, u64::from(SLOTS)));
    let (world, images) = (SimWorld::new(), Arc::new(Mutex::new(Vec::new())));
    world.begin_run(vec![], k.slot_count());
    let (log, mut h) = (images.clone(), Settlement::new(k));
    Pipeline::builder()
        .source(SimSource::new(&world, stream.to_vec().into()))
        .sink(SimSink::new(&world, SinkKind::Egress))
        .dlq(SimSink::new(&world, SinkKind::Dlq))
        .savepoint("inspect")
        .storage(SimStorage::new(&world))
        .operators(nc_gym_card::ops::chain(&k))
        .partition(partition)
        .batch_size(batch)
        .profile(0x8020)
        .layout(0xA0)
        .slot_count(k.slot_count())
        .tick_handler(move |id: u64, ts: u64, t: &StateTable| {
            let mut l = log.lock().unwrap();
            l.push(t.as_bytes()[..SLOTS as usize * 64].to_vec());
            h.on_tick(id, ts, t);
            l.push(t.as_bytes()[..SLOTS as usize * 64].to_vec());
        })
        .build().unwrap().run().unwrap();
    let images = std::mem::take(&mut *images.lock().unwrap());
    let w = world.lock();
    (images, w.egress.iter().map(b).collect(), w.dlq.iter().map(b).collect())
}

fn check(rv: u32, stream: &[WireRecord], partition: &'static [usize], batch: usize, what: &str) -> Model {
    let mut m = Model::new(rv);
    let mut want = Vec::new();
    for r in stream {
        match r.status_flag { 0xFC => { want.push(m.image()); m.tick(r.timestamp_ns); want.push(m.image()); } 1 => m.data(r), _ => {} }
    }
    let (images, egress, dead) = pipeline(rv, stream, partition, batch);
    assert_eq!(images.len(), want.len(), "{what}: ticks");
    for (i, (g, w)) in images.iter().zip(&want).enumerate() {
        if let Some(j) = (0..g.len()).find(|&j| g[j] != w[j]) {
            panic!("{what}: tick {} {}: slot {} byte {}: pipeline {} model {}", i / 2, ["before", "after"][i % 2], j / 64, j % 64, g[j], w[j]);
        }
    }
    assert!(egress == m.egress, "{what}: egress");
    assert!(dead == m.dead, "{what}: dead letters");
    m
}

fn random_stream(rng: &mut SplitMix64, payments: bool) -> Vec<WireRecord> {
    let mut v = Vec::new();
    let mut pick = |n: u64| rng.next() % n;
    let mut now = START;
    let (mut next_pay, mut next_req) = ([0u16; A as usize], [0u32; A as usize]);
    // Hours to step: hourly around some midnights, days at others.
    let coarse = pick(3);
    // Half of the streams have few and small payments, so that minimums are missed and met to the cent.
    let scarce = pick(2) == 0;
    while now <= END + DAY {
        for _ in 0..pick(5) {
            let a = pick(A.into()) as u32;
            let ts = if pick(8) == 0 { OPEN + pick(END - OPEN) } else { now.min(END - 1) };
            let amount = match pick(9) { 0 => 1, 1 => 2_499, 2 => 2_500, 3 => 2_501, 4 => MAX, 5 => 250_100, _ => 1 + pick(60_000) as i64 };
            let choice = if scarce && pick(3) > 0 { pick(6) } else { pick(10) };
            let amount = if scarce { [1, 1_249, 1_250, 2_499, 2_500, 2_500][pick(6) as usize] } else { amount };
            let mut r = match choice {
                0 | 1 => { let mut r = data(1, ts, 1 + a, 40_000 + pick(400_000) as i64); r.payload[0] = 1 + pick(28) as u8; r }
                2..=5 => {
                    let i = &mut next_req[a as usize];
                    let n = if pick(4) == 0 { pick(N.into()) as u32 } else { *i };
                    let kind = 2 + pick(3) as u16;
                    if kind == 4 { *i = (*i + 1).min(N - 1); }
                    let h = F_AP + a * N + n;
                    let mut r = data(kind, ts, if kind == 2 { 1 + a } else { h }, if pick(3) == 0 { amount } else { 90_000 });
                    put32(&mut r, 0, 1 + a); put32(&mut r, 4, h); put32(&mut r, 8, 7); put16(&mut r, 12, 9);
                    put16(&mut r, 14, (1 + a % I) as u16 + u16::from(pick(12) == 0));
                    r
                }
                _ => {
                    let q = &mut next_pay[a as usize];
                    let m = match pick(8) { 0 => q.saturating_sub(1 + pick(3) as u16), 1 => q.saturating_add(3), _ => *q };
                    *q = (*q).max(m.saturating_add(1));
                    let mut r = data(5, ts, 1 + A + a, amount);
                    put32(&mut r, 0, 1 + a); put16(&mut r, 4, m);
                    r
                }
            };
            if pick(10) == 0 {
                match pick(8) {
                    0 => r.domain_id = pick(u64::from(SLOTS) + 2) as u32,
                    1 => put32(&mut r, 0, [0, 1, 2, A, A + 1, u32::MAX, u32::MAX - A][pick(7) as usize]),
                    2 => r.primary_value = [0, -1, i64::MIN, MAX + 1, i64::MAX, 1 << 32][pick(6) as usize],
                    3 => r.payload[pick(64) as usize] ^= 1 << pick(8),
                    4 => r.secondary_value = 1 << pick(64),
                    5 => r.timestamp_ns = [0, OPEN - 1, OPEN, END - 1, END, u64::MAX][pick(6) as usize],
                    6 => put16(&mut r, 4, [65_534, 65_535][pick(2) as usize]),
                    _ => r.category_code = [0, 1, 2, 3, 4, 5, 6, 0x0500, 0x0105][pick(9) as usize],
                }
            }
            if payments || r.category_code != 5 { v.push(seal(r)); }
        }
        v.push(seal(WireRecord { sequence_id: pick(9), ..blank(0xFC, now) }));
        if pick(12) == 0 { v.push(seal(blank(0xFC, [0, now, now - 1, START, END + 1, u64::MAX][pick(6) as usize]))); }
        now += match (coarse, pick(20)) { (_, 0) => DAY * (1 + pick(40)), (0, _) => DAY, (1, _) => HOUR * (1 + pick(30)), _ => HOUR * 12 };
        if pick(4) == 0 && coarse == 1 { now = now / DAY * DAY; }
    }
    v
}

#[test]
fn random_streams_agree_with_the_model_at_both_versions_and_in_every_partition() {
    let mut rng = SplitMix64::new(20_281_224);
    let mut seen = [0u32; 8];
    for case in 0..800 {
        let s = random_stream(&mut rng, true);
        let (p, n): (&[usize], usize) = [(&[3][..], 4096), (&[1, 1, 1], 1), (&[2, 1], 7), (&[1, 1, 1], 64)][case % 4];
        let m = check(2, &s, p, n, &format!("case {case} at 2"));
        for (t, x) in seen.iter_mut().zip(m.seen) { *t += x; }
        check(1, &s, p, n, &format!("case {case} at 1"));
    }
    println!("taken, not taken, missed, met, met exactly, marks moved, credit balances, minimum = balance: {seen:?}");
    assert!(seen.iter().all(|x| *x > 50), "{seen:?}");
}

/// WIRE-125 on the pipeline: only flags, minimum_due and past_due may differ.
#[test]
fn a_stream_without_payments_differs_between_the_versions_in_three_fields_only() {
    let mut rng = SplitMix64::new(125);
    let mut differ = 0;
    for _ in 0..150 {
        let s = random_stream(&mut rng, false);
        let (one, two) = (pipeline(1, &s, &[3], 512), pipeline(2, &s, &[3], 512));
        assert!(one.1 == two.1 && one.2 == two.2);
        for (x, y) in one.0.iter().zip(&two.0) {
            for i in (0..x.len()).filter(|&i| x[i] != y[i]) {
                let (slot, at) = (i as u32 / 64, i % 64);
                let ok = ((1 + A..=2 * A).contains(&slot) && at == 56) || ((1 + 2 * A..F_AP).contains(&slot) && (at == 41 || (44..48).contains(&at)));
                assert!(ok, "slot {slot} byte {at}");
                differ += 1;
            }
        }
    }
    assert!(differ > 1000);
}

/// Three cases worked by hand from §6.4 and §6.5, literal values.
#[test]
fn three_cases_by_hand() {
    let k = RunConstants::new(&RunParams { accounts: A, start_day: JAN_1 as u32, days: DAYS as u32, approvals: N, issuers: I, rules_version: 2, run_tag: TAG }).unwrap();
    let day = |d: u64| (JAN_1 + d) * DAY; // d = 0: 1 January
    let rig = || { let t = StateTable::new(k.slot_count()); (t, Settlement::new(k), nc_gym_card::ops::chain(&k)) };
    let send = |t: &StateTable, chain: &mut Vec<Box<dyn nanocrick::Operator>>, r: WireRecord| {
        let mut r = r;
        for (i, op) in chain.iter_mut().enumerate() {
            let c = nanocrick::OpCtx { epoch_id: 0, op_index: i as u32, op_count: 3, abi_version: 1, _reserved: 0 };
            let own = op.info().owned_slot_bytes;
            let slot = t.slot(r.domain_id).with_owned(own);
            if op.apply(&c, &mut r, slot) != 0 { break; }
        }
    };
    let i64_at = |t: &StateTable, s: u32, at: usize| i64::from_le_bytes(t.read_slot(s)[at..at + 8].try_into().unwrap());
    let min = |t: &StateTable, s: u32| u32_at(&t.read_slot(s), 44);
    let open = |a: u32, d: u8| { let mut r = data(1, START - HOUR, 1 + a, 500_000); r.payload[0] = d; seal(r) };
    let clear = |a: u32, v: i64| { let mut r = data(4, START, F_AP + a * N, v); put32(&mut r, 0, 1 + a); put32(&mut r, 4, F_AP + a * N); seal(r) };
    let (l, s0, s1) = (1 + A, 1 + 2 * A, 2 + 2 * A);

    // 1. Cycle day 1, 1,800.00 owed: cut 2 January, minimum 2,500 (1% is 1,800), due 24 January. The payment stands
    //    before the TICK of 25 January 00:00: in time. One cent less: late.
    for (v, late) in [(2_500, 0u8), (2_499, 1)] {
        let (t, mut h, mut ch) = rig();
        send(&t, &mut ch, open(0, 1)); send(&t, &mut ch, clear(0, 180_000));
        h.on_tick(1, day(1), &t);
        assert_eq!((min(&t, s0), u32_at(&t.read_slot(s0), 32)), (2_500, 21_207));
        h.on_tick(2, day(23), &t);
        send(&t, &mut ch, pay(day(24) - 1, 0, 0, v));
        assert_eq!(t.read_slot(l)[56], 0);
        h.on_tick(3, day(24), &t);
        assert_eq!((t.read_slot(l)[56], i64_at(&t, l, 0), i64_at(&t, l, 48)), (late, 180_000 - v, v));
    }
    // 2. The same account; no TICK from 2 January to 10 March. The late step credits 2,499, closes 24 January (due) and
    //    1 February and 1 March: statement 1 has the payment and the mark, statement 2 neither; both cut on 10 March.
    let (t, mut h, mut ch) = rig();
    send(&t, &mut ch, open(0, 1)); send(&t, &mut ch, clear(0, 180_000));
    h.on_tick(1, day(1), &t);
    send(&t, &mut ch, pay(day(50), 0, 0, 2_499));
    h.on_tick(2, day(69), &t);
    assert_eq!((t.read_slot(s1)[41], i64_at(&t, s1, 48), i64_at(&t, s1, 16), min(&t, s1)), (1, 2_499, 177_501, 2_500));
    assert_eq!((t.read_slot(s1 + 1)[41], i64_at(&t, s1 + 1, 48), i64_at(&t, s1 + 1, 0)), (0, 0, 177_501));
    assert_eq!((t.read_slot(l)[56], i64_at(&t, l, 48), t.read_slot(l)[24]), (0, 0, 3));
    // 3. 1,700 owed: the minimum is the balance. 5,000 paid: credit balance -3,300, the next minimum is 0 and its due
    //    day marks nothing.
    let (t, mut h, mut ch) = rig();
    send(&t, &mut ch, open(0, 1)); send(&t, &mut ch, clear(0, 1_700));
    h.on_tick(1, day(1), &t);
    assert_eq!(min(&t, s0), 1_700);
    send(&t, &mut ch, pay(day(5), 0, 0, 5_000));
    h.on_tick(2, day(32), &t);
    assert_eq!((i64_at(&t, s1, 16), min(&t, s1), t.read_slot(s1)[41], i64_at(&t, 1, 8)), (-3_300, 0, 0, 503_300));
    h.on_tick(3, day(60), &t);
    assert_eq!(t.read_slot(l)[56], 0);
}

/// Slots of no stream, at the ends of the accepted run parameters: a debug build traps on any sum that is not
/// explicitly wrapping, so a step that ends here computes the same in a release build.
#[test]
fn extreme_slots_and_parameters_do_not_panic_and_payment_bytes_stay_in_bounds() {
    for (start_day, days) in [(1, 1), (1, 3_660), (60_000, 3_660), (60_000, 1)] {
        for rv in [1, 2] {
            let k = RunConstants::new(&RunParams { accounts: 2, start_day, days, approvals: 3, issuers: 1, rules_version: rv, run_tag: 1 }).unwrap();
            let c = k.statements();
            for fill in [0u8, 0x7F, 0x80, 0xFF, 0x01] {
                for cut in [0, 1, c] {
                    for last in [0, 1, k.start_ns(), k.end_ns() - 1] {
                        let t = StateTable::new(k.slot_count());
                        for s in 0..k.slot_count() as u32 { t.write_slot(s, &[fill; 64]); }
                        let mut w = [fill; 64];
                        w[8..16].copy_from_slice(&last.to_le_bytes());
                        t.write_slot(0, &w);
                        for a in 0..2 {
                            let mut s = [fill; 64];
                            s[2..4].copy_from_slice(&0u16.to_le_bytes());
                            s[4..6].copy_from_slice(&3u16.to_le_bytes());
                            (s[0], s[1]) = (1, 28 + a as u8 * 3);
                            t.write_slot(1 + a, &s);
                            let mut l = [fill; 64];
                            l[24..26].copy_from_slice(&(cut as u16).to_le_bytes());
                            t.write_slot(3 + a, &l);
                        }
                        let before = t.as_bytes().to_vec();
                        Settlement::new(k).on_tick(u64::MAX, k.end_ns(), &t);
                        for a in 0..2u32 {
                            let (x, y) = (&before[(3 + a as usize) * 64..][..64], t.read_slot(3 + a));
                            assert!(x[28..32] == y[28..32] && x[38..48] == y[38..48] && x[57..] == y[57..]);
                            if rv == 1 { assert!(x[28..] == y[28..]); } else { assert_eq!(y[32..38], [0; 6]); }
                        }
                    }
                }
            }
        }
    }
}

/// The bound of §2.3 in one window through the engine: all 65,535 payments of the greatest amount, then repeats,
/// then a step that closes a cycle over the credit balance.
#[test]
fn every_payment_an_account_can_make_in_one_window() {
    let mut s = vec![{ let mut r = data(1, START - HOUR, 2, 50_000); r.payload[0] = 1; seal(r) }, seal(blank(0xFC, START))];
    s.extend((0..=65_534).map(|m| pay(START + u64::from(m), 1, m, MAX)));
    s.extend([0, 65_533, 65_534, 65_535].map(|m| pay(START + HOUR, 1, m, 1)));
    s.extend([1, 24, 48].map(|d| seal(blank(0xFC, START + d * DAY))));
    s.push(pay(START + 49 * DAY, 1, 65_534, MAX));
    s.push(seal(blank(0xFC, START + 50 * DAY)));
    for (p, n) in [(&[1, 1, 1][..], 512), (&[3], 4096)] {
        let m = check(2, &s, p, n, "the bound");
        let c = &m.ac[1];
        assert_eq!((c.bal, c.st[0].pays, c.st[0].newb, c.st[0].min, c.pnext, m.dead.len()), (-6_553_499_934_465, 6_553_499_934_465, -6_553_499_934_465, 0, 65_535, 1));
    }
}
