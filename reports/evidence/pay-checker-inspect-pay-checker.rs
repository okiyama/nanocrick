//! Inspector's tests: an evaluator of V2, V3, V4, V13, V19 to V23 and of "accepted PAYMENT" written from the rules
//! text alone, held against the checker over sound tables and over tables with planted damage.
use nanocrick::abi::bytemuck;
use nanocrick::SavepointHeader;
use nc_gym_card::proof::check::{check_image, stream_notes, CheckInput, Invariant, PaymentNote};
use nc_gym_card::wire::{RunConstants, RunParams};
use std::collections::{BTreeMap, BTreeSet};

const DAY: u64 = 86_400_000_000_000;
const START: u32 = 21_184; // 2028-01-01

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
    fn chance(&mut self, n: u64) -> bool { self.below(n) == 0 }
}

/// Day of month in 2028 (leap) for days from START.
fn dom(day: u32) -> u32 {
    let mut d = day - START;
    for len in [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31, 31, 28, 31] {
        if d < len { return d + 1; }
        d -= len;
    }
    panic!("past the calendar")
}

#[derive(Clone)]
struct T { r: u32, a: u32, c: u32, n: u32, b: Vec<u8> }
impl T {
    fn ledger(&self, a: u32) -> u32 { 1 + self.a + a }
    fn stmt(&self, a: u32, c: u32) -> u32 { 1 + 2 * self.a + a * self.c + c }
    fn appr(&self, a: u32, n: u32) -> u32 { 1 + self.a * (2 + self.c) + a * self.n + n }
    fn count(&self) -> u32 { 1 + self.a * (2 + self.c + self.n) }
    fn get(&self, slot: u32, at: usize, w: usize) -> u64 {
        let p = slot as usize * 64 + at;
        (0..w).map(|i| u64::from(self.b[p + i]) << (8 * i)).sum()
    }
    fn i(&self, slot: u32, at: usize) -> i128 { i128::from(self.get(slot, at, 8) as i64) }
    fn put(&mut self, slot: u32, at: usize, w: usize, v: i64) {
        let p = slot as usize * 64 + at;
        self.b[p..p + w].copy_from_slice(&v.to_le_bytes()[..w]);
    }
}

/// The nine invariants from the text of rules-specs.md. (invariant, slot).
fn mine(t: &T, clean: bool, taken: &[(u32, i128)], previous: Option<&T>) -> BTreeSet<(u8, u32)> {
    let mut v = BTreeSet::new();
    let two = t.r == 2;
    let days_closed = t.get(0, 20, 4);
    let last_settle = u128::from(t.get(0, 8, 8));
    for a in 0..t.a {
        let l = t.ledger(a);
        let closed = t.get(l, 24, 2) as u32;
        let m = closed.min(t.c);
        let pays = |c: u32| if two { t.i(t.stmt(a, c), 48) } else { 0 };
        let cycle = if two { t.i(l, 48) } else { 0 };
        let on_statements: i128 = (0..m).map(pays).sum();
        let posted: i128 = (0..t.n).map(|n| i128::from(t.get(t.appr(a, n), 56, 4))).sum();
        if t.i(l, 0) != posted - on_statements - cycle { v.insert((2, l)); }
        if closed > t.c { v.insert((3, l)); }
        for c in 0..m {
            let s = t.stmt(a, c);
            let before = if c == 0 { 0 } else { t.i(t.stmt(a, c - 1), 16) };
            if t.get(s, 40, 1) != 1 || t.get(s, 38, 2) != u64::from(c) || t.i(s, 0) != before || t.i(s, 16) != t.i(s, 0) + t.i(s, 8) - pays(c) {
                v.insert((3, s));
            }
        }
        let last = if m == 0 { 0 } else { t.i(t.stmt(a, m - 1), 16) };
        if t.i(l, 0) != last + t.i(l, 16) - cycle { v.insert((4, l)); }
        if !two { continue; }
        for c in 0..m {
            let s = t.stmt(a, c);
            let b = t.i(s, 16);
            let min = if b <= 0 { 0 } else { b.min(99_999_999).min((b / 100).max(2_500)) };
            if i128::from(t.get(s, 44, 4)) != min { v.insert((19, s)); }
            let f = t.get(s, 41, 1);
            let mut ok = f <= 1 && !(c == 0 && f != 0);
            if c > 0 {
                let z = t.stmt(a, c - 1);
                let before = t.get(z, 32, 4) < t.get(s, 24, 4);
                let zmin = i128::from(t.get(z, 44, 4));
                if f == 1 && !(before && zmin > 0) { ok = false; }
                if before && t.i(s, 48) < zmin && f != 1 { ok = false; }
            }
            if !ok { v.insert((20, s)); }
        }
        let p = t.get(l, 56, 1);
        let mut ok = p <= 1 && !(closed == 0 && p != 0);
        if m > 0 {
            let z = t.stmt(a, m - 1);
            let (due, zmin) = (t.get(z, 32, 4), i128::from(t.get(z, 44, 4)));
            let before = due < u64::from(START) + days_closed;
            if p == 1 && !(before && zmin > 0) { ok = false; }
            if before && cycle < zmin && p != 1 { ok = false; }
            if last_settle == (u128::from(due) + 1) * u128::from(DAY) && (p == 1) != (cycle < zmin) { ok = false; }
        }
        if !ok { v.insert((20, l)); }
        let window = i128::from(t.get(l, 32, 6));
        if clean && window != 0 { v.insert((21, l)); }
        let (next, sum) = taken[a as usize];
        if t.get(l, 38, 2) != u64::from(next) || window + cycle + on_statements != sum { v.insert((22, l)); }
        if let Some(p) = previous {
            if p.get(l, 24, 2) == t.get(l, 24, 2) && p.get(l, 56, 1) == 1 && t.get(l, 56, 1) == 0 { v.insert((23, l)); }
        }
    }
    for slot in 0..t.count() {
        let zero: Vec<(usize, usize)> = if slot == 0 { vec![(32, 64)] }
            else if slot < t.ledger(0) { vec![(6, 8), (32, 64)] }
            else if slot < t.stmt(0, 0) { if two { vec![(28, 32), (40, 48), (57, 64)] } else { vec![(28, 64)] } }
            else if slot < t.appr(0, 0) { if two { vec![(42, 44), (56, 64)] } else { vec![(41, 64)] } }
            else { vec![(1, 2), (24, 48), (51, 52)] };
        if zero.iter().any(|&(from, to)| (from..to).any(|at| t.get(slot, at, 1) != 0)) { v.insert((13, slot)); }
    }
    v
}

fn crc(b: &[u8; 128]) -> u32 {
    let mut c = !0u32;
    for (at, &x) in b.iter().enumerate() {
        c ^= u32::from(if (40..44).contains(&at) { 0 } else { x });
        for _ in 0..8 { c = if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }; }
    }
    !c
}
fn seal(b: &mut [u8; 128]) { let c = crc(b); b[40..44].copy_from_slice(&c.to_le_bytes()); }
fn put(b: &mut [u8; 128], at: usize, v: &[u8]) { b[at..at + v.len()].copy_from_slice(v); }
fn num(b: &[u8; 128], at: usize, w: usize) -> u64 { (0..w).map(|i| u64::from(b[at + i]) << (8 * i)).sum() }

/// Rules §3.3, in order: None when dead-lettered, else whether it is control.
fn host(b: &[u8; 128], slots: u64, last_epoch: &mut u64) -> Option<bool> {
    if b[44] & 1 == 1 && crc(b) as u64 != num(b, 40, 4) { return None; }
    let status = b[22];
    if ![0x01, 0xFC, 0xFE, 0xFF].contains(&status) { return None; }
    if b[44] & 0xFE != 0 || b[45..64].iter().any(|&x| x != 0) { return None; }
    if status != 1 {
        if b[23] != 0 || b[16..22].iter().chain(&b[24..40]).chain(&b[64..]).any(|&x| x != 0) { return None; }
        if status == 0xFF {
            if num(b, 0, 8) <= *last_epoch { return None; }
            *last_epoch = num(b, 0, 8);
        }
        return Some(true);
    }
    (b[23] == 0xA0 && num(b, 16, 4) < slots).then_some(false)
}
/// Rules §3.4 for a PAYMENT at version 2.
fn payment(b: &[u8; 128], t: &T, days: u32) -> Option<(u32, u16, i64)> {
    let ts = num(b, 8, 8);
    let (domain, account_slot, number) = (num(b, 16, 4), num(b, 64, 4), num(b, 68, 2));
    let amount = num(b, 24, 8) as i64;
    let ok = b[44] & 1 == 1
        && ts >= u64::from(START - 1) * DAY && ts < u64::from(START + days) * DAY
        && num(b, 20, 2) == 5
        && domain >= u64::from(t.ledger(0)) && domain < u64::from(t.stmt(0, 0))
        && (1..=99_999_999).contains(&amount) && num(b, 32, 8) == 0
        && account_slot + u64::from(t.a) == domain && number <= 65_534
        && b[70..].iter().all(|&x| x == 0);
    ok.then(|| ((domain - u64::from(t.ledger(0))) as u32, number as u16, amount))
}

fn control(status: u8, seq: u64, ts: u64) -> [u8; 128] {
    let mut b = [0u8; 128];
    put(&mut b, 0, &seq.to_le_bytes()); put(&mut b, 8, &ts.to_le_bytes());
    b[22] = status; b[44] = 1; seal(&mut b); b
}
fn random_payment(g: &mut Rng, t: &T, days: u32) -> [u8; 128] {
    let mut b = [0u8; 128];
    let a = g.below(t.a.into()) as u32;
    let edge = [u64::from(START - 1) * DAY, u64::from(START + days) * DAY - 1, u64::from(START + 3) * DAY];
    put(&mut b, 8, &edge[g.below(3) as usize].to_le_bytes());
    put(&mut b, 16, &t.ledger(a).to_le_bytes()); put(&mut b, 20, &5u16.to_le_bytes());
    b[22] = 1; b[23] = 0xA0; b[44] = 1;
    let amount = match g.below(5) { 0 => 1, 1 => 99_999_999, 2 => 2_500, _ => 1 + g.below(99_999_999) };
    put(&mut b, 24, &amount.to_le_bytes());
    put(&mut b, 64, &(1 + a).to_le_bytes());
    let number = match g.below(12) { 0 => 65_534, 1 => 65_533, 2 => 0, _ => g.below(60) };
    put(&mut b, 68, &(number as u16).to_le_bytes());
    let mut sealed = true;
    if g.chance(4) {
        match g.below(16) {
            0 => put(&mut b, 24, &0u64.to_le_bytes()),
            1 => put(&mut b, 24, &100_000_000u64.to_le_bytes()),
            2 => put(&mut b, 24, &u64::MAX.to_le_bytes()),
            3 => put(&mut b, 68, &u16::MAX.to_le_bytes()),
            4 => put(&mut b, 8, &(u64::from(START + days) * DAY).to_le_bytes()),
            5 => put(&mut b, 8, &(u64::from(START - 1) * DAY - 1).to_le_bytes()),
            6 => put(&mut b, 16, &(1 + a).to_le_bytes()),
            7 => put(&mut b, 16, &(t.stmt(0, 0)).to_le_bytes()),
            8 => put(&mut b, 64, &(1 + (a + 1) % (t.a + 1)).to_le_bytes()),
            9 => { let at = g.below(128) as usize; b[at] ^= 1 << g.below(8); }
            10 => { let at = 70 + g.below(58) as usize; b[at] = 1; }
            11 => b[32 + g.below(8) as usize] = 1,
            12 => b[44] = 0,
            13 => sealed = false,
            14 => b[20] = 4,
            _ => b[22] = [0x02, 0xEE, 0, 0x77][g.below(4) as usize],
        }
    }
    if sealed { seal(&mut b); }
    b
}

/// A sound table and its ingress, offset of the image and what was taken.
struct World { t: T, days: u32, ingress: Vec<u8>, offset: u64, taken: Vec<(u32, i128)>, clean: bool }

fn world(g: &mut Rng, r: u32) -> World {
    let c = 1 + g.below(5) as u32;
    let days = [31, 60, 91, 121, 152][c as usize - 1];
    let (a, n) = (1 + g.below(4) as u32, 1 + g.below(6) as u32);
    let mut t = T { r, a, c, n, b: Vec::new() };
    t.b = vec![0; t.count() as usize * 64];
    let clean = g.chance(2);
    // Ingress.
    let mut records: Vec<[u8; 128]> = Vec::new();
    for _ in 0..g.below(25) {
        records.push(random_payment(g, &t, days));
        if g.chance(12) { let mut e = control(0xFE, 0, 0); e[24] = 1; seal(&mut e); records.push(e); }
        if g.chance(12) { let mut e = control(0xFE, 0, 0); e[0] = 1; records.push(e); }
    }
    let day = 1 + g.below(u64::from(days)) as u32;
    let mut settle = u64::from(START + day) * DAY + if g.chance(2) { 0 } else { DAY / 24 };
    records.push(control(0xFF, 1, 0));
    let offset = records.len() as u64;
    for _ in 0..g.below(4) { records.push(random_payment(g, &t, days)); }
    // What was taken, by my reading.
    let mut taken: Vec<(u32, i128)> = vec![(0, 0); a as usize];
    let (mut e, slots) = (0, u64::from(t.count()));
    for b in &records[..offset as usize - 1] {
        if host(b, slots, &mut e) != Some(false) { continue; }
        if let Some((a, number, amount)) = payment(b, &t, days) {
            let at = &mut taken[a as usize];
            if u32::from(number) >= at.0 { *at = (u32::from(number) + 1, at.1 + i128::from(amount)); }
        }
    }
    if r == 1 { taken.fill((0, 0)); }
    // Cycles per account.
    let mut exact = false;
    let plan: Vec<(u32, Vec<(u32, u32, u32)>)> = (0..a).map(|_| {
        let cycle_day = 1 + g.below(28) as u32;
        let e = if cycle_day <= 5 { cycle_day + 23 } else { cycle_day - 5 };
        let mut cycles = Vec::new();
        for d in START..START + day {
            if dom(d) == cycle_day {
                let cut = (d + 1 + if g.chance(4) { g.below(4) as u32 } else { 0 }).min(START + day);
                let due = (cut + 21..).find(|&x| dom(x) == e).unwrap();
                cycles.push((d, cut, due));
            }
        }
        (cycle_day, cycles)
    }).collect();
    if let Some(due) = plan.iter().filter_map(|p| p.1.last()).map(|z| z.2).find(|&due| due + 1 == START + day) {
        let _ = due; if !g.chance(3) { settle = u64::from(START + day) * DAY; exact = true; }
    }
    let _ = exact;
    t.put(0, 0, 8, 7); t.put(0, 8, 8, settle as i64); t.put(0, 20, 4, day.into());
    for x in 0..a {
        let (cycle_day, cycles) = &plan[x as usize];
        let (auth, l, m) = (1 + x, t.ledger(x), cycles.len() as u32);
        // Purchases by cycle.
        let mut bought = vec![0i64; m as usize + 1];
        for i in 0..n {
            if g.chance(3) { continue; }
            let k = match g.below(4) { 0 => 1, 1 => 99_999_999, 2 => 2_500, _ => 1 + g.below(5_000_000) as i64 };
            let s = t.appr(x, i);
            t.put(s, 0, 1, 2); t.put(s, 16, 4, k); t.put(s, 48, 1, 2); t.put(s, 50, 1, 1); t.put(s, 56, 4, k);
            let at = g.below(u64::from(m) + 1) as usize;
            bought[at] += k;
        }
        // Credits: cycles 0..m, then the window.
        let mut left = taken[x as usize].1 as i64;
        let mut credit = vec![0i64; m as usize + 1];
        for k in credit.iter_mut() {
            let part = match g.below(4) { 0 => 0, 1 => left, 2 => left.min(2_499 + g.below(3) as i64), _ => g.below(left as u64 + 1) as i64 };
            *k = part; left -= part;
        }
        if clean { credit[m as usize] += left; left = 0; }
        let mut balance = 0i64;
        let mut z: Option<(u32, i64)> = None;
        for (i, &(closing, cut, due)) in cycles.iter().enumerate() {
            let s = t.stmt(x, i as u32);
            t.put(s, 0, 8, balance); t.put(s, 8, 8, bought[i]);
            balance += bought[i] - credit[i];
            t.put(s, 16, 8, balance); t.put(s, 24, 4, closing.into()); t.put(s, 28, 4, cut.into()); t.put(s, 32, 4, due.into());
            t.put(s, 38, 2, i as i64); t.put(s, 40, 1, 1);
            let min = if balance <= 0 { 0 } else { balance.min(99_999_999).min((balance / 100).max(2_500)) };
            if r == 2 {
                t.put(s, 44, 4, min); t.put(s, 48, 8, credit[i]);
                if let Some((d, zmin)) = z { if d < closing && zmin > 0 && (credit[i] < zmin || g.chance(2)) { t.put(s, 41, 1, 1); } }
            }
            z = Some((due, min));
        }
        let open = credit[m as usize];
        t.put(l, 0, 8, balance + bought[m as usize] - open);
        t.put(l, 16, 8, bought[m as usize]); t.put(l, 24, 2, m.into());
        if r == 2 {
            t.put(l, 32, 6, left); t.put(l, 38, 2, taken[x as usize].0.into()); t.put(l, 48, 8, open);
            if let Some((due, zmin)) = z {
                let exact = settle == u64::from(due + 1) * DAY;
                if due < START + day && zmin > 0 && (open < zmin || (!exact && g.chance(2))) { t.put(l, 56, 1, 1); }
            }
        }
        t.put(auth, 0, 1, 1); t.put(auth, 1, 1, (*cycle_day).into());
        t.put(auth, 24, 4, 50_000); t.put(auth, 8, 8, 50_000 - (t.i(l, 0) as i64));
    }
    World { t, days, ingress: records.concat(), offset, taken, clean }
}

fn constants(w: &World) -> RunConstants {
    RunConstants::new(&RunParams { accounts: w.t.a, start_day: START, days: w.days, approvals: w.t.n, issuers: 1, rules_version: w.t.r, run_tag: 7 }).unwrap()
}
fn theirs(w: &World, t: &T, notes: &[PaymentNote], previous: Option<&T>) -> (BTreeSet<(u8, u32)>, Vec<String>) {
    let c = constants(w);
    assert_eq!(c.slot_count(), u64::from(t.count()));
    let mut h: SavepointHeader = bytemuck::Zeroable::zeroed();
    h.epoch_id = 1; h.slot_count = c.slot_count(); h.ingress_record_offset = w.offset;
    let report = check_image(&CheckInput { constants: &c, well_formed: false, header: &h, slots: &t.b, clean: Some(w.clean), egress: Some(&[]), previous: previous.map(|p| &p.b[..]), payments: Some(notes) });
    let set = report.violations.iter().filter_map(|x| match x.invariant {
        Invariant::V(n) if [2, 3, 4, 13].contains(&n) || (19..=23).contains(&n) => Some((n, x.slot)),
        _ => None,
    }).collect();
    (set, report.violations.iter().map(ToString::to_string).collect())
}

#[test]
fn sound_tables_are_silent_and_damaged_ones_are_judged_as_the_text_says() {
    let mut g = Rng(1);
    // Per version and invariant: tables on which it was violated, and on which it was the only one of the nine.
    let mut seen: BTreeMap<(u32, u8), (u64, u64)> = BTreeMap::new();
    let (mut credit_balance, mut zero_minimum, mut next_65535, mut unpaid, mut marks) = (0, 0, 0, 0, 0);
    for round in 0..12_000u32 {
        let w = world(&mut g, if round % 5 == 0 { 1 } else { 2 });
        let notes = stream_notes(&mut &w.ingress[..], &constants(&w)).unwrap().payments;
        let (none, all) = theirs(&w, &w.t, &notes, Some(&w.t));
        assert!(none.is_empty() && all.is_empty(), "round {round}: false alarm {all:?}");
        assert!(mine(&w.t, w.clean, &w.taken, Some(&w.t)).is_empty(), "round {round}: my table is not sound");
        for a in 0..w.t.a {
            let l = w.t.ledger(a);
            credit_balance += u64::from(w.t.i(l, 0) < 0);
            next_65535 += u64::from(w.t.get(l, 38, 2) == 65_535);
            unpaid += u64::from(w.t.get(l, 38, 2) == 0);
            marks += w.t.get(l, 56, 1);
            for c in 0..w.t.get(l, 24, 2) as u32 { zero_minimum += u64::from(w.t.get(w.t.stmt(a, c), 16, 8) == 0); }
        }
        for _ in 0..12 {
            let mut t = w.t.clone();
            for _ in 0..1 + g.below(3) {
                let x = g.below(t.a.into()) as u32;
                let fields: [(u32, &[(usize, usize)]); 4] = [
                    (t.ledger(x), &[(0, 8), (16, 8), (24, 2), (32, 6), (38, 2), (48, 8), (56, 1)]),
                    (t.stmt(x, g.below(t.c.into()) as u32), &[(0, 8), (8, 8), (16, 8), (24, 4), (32, 4), (38, 2), (40, 1), (41, 1), (44, 4), (48, 8)]),
                    (t.appr(x, g.below(t.n.into()) as u32), &[(56, 4)]),
                    (0, &[(8, 8), (20, 4)]),
                ];
                let (slot, list) = fields[[0, 0, 1, 1, 1, 2, 3][g.below(7) as usize]];
                let (at, width) = list[g.below(list.len() as u64) as usize];
                let old = t.get(slot, at, width);
                let new = match g.below(12) {
                    0 => 0, 1 => 1, 2 => old.wrapping_add(1), 3 => old.wrapping_sub(1), 4 => u64::MAX,
                    5 => 1 << (8 * width - 1), 6 => (1 << (8 * width - 1)) - 1, 7 => old.wrapping_neg(),
                    8 => old ^ 1 << g.below(8 * width as u64), 9 => old.wrapping_add(1 << 32), 10 => old ^ 1 << (8 * width - 8),
                    _ => g.next(),
                };
                if g.chance(8) {
                    // Due days next to the days they are compared with.
                    let z = g.below(t.c.into()) as u32;
                    let near = if g.chance(2) && z + 1 < t.c { t.get(t.stmt(x, z + 1), 24, 4) } else { u64::from(START) + t.get(0, 20, 4) };
                    t.put(t.stmt(x, z), 32, 4, (near + g.below(3)) as i64 - 1);
                } else if g.chance(8) { let s = g.below(t.count().into()) as u32; t.put(s, g.below(64) as usize, 1, 1 << g.below(8)); } else { t.put(slot, at, width, new as i64); }
            }
            let previous = if g.chance(2) { (&w.t, &t) } else { (&t, &w.t) };
            let (before, now) = previous;
            let (got, text) = theirs(&w, now, &notes, Some(before));
            let want = mine(now, w.clean, &w.taken, Some(before));
            assert_eq!(got, want, "round {round} (theirs, mine): {text:#?}");
            let which: BTreeSet<u8> = want.iter().map(|x| x.0).collect();
            for &n in &which {
                let e = seen.entry((w.t.r, n)).or_default();
                e.0 += 1;
                e.1 += u64::from(which.len() == 1);
            }
        }
    }
    println!("violated, alone: {seen:?}");
    println!("sound: credit {credit_balance}, balance 0 {zero_minimum}, next 65535 {next_65535}, unpaid {unpaid}, marks {marks}");
    // V21 cannot be alone here: a changed window breaks V22 as well. See the test below.
    for n in [2, 3, 4, 13, 19, 20, 22, 23] { assert!(seen[&(2, n)].1 > 100, "V{n}"); }
    for n in [2, 3, 4, 13] { assert!(seen[&(1, n)].1 > 100, "V{n}"); }
    assert!(!seen.keys().any(|k| k.0 == 1 && k.1 > 18));
    assert!([credit_balance, zero_minimum, next_65535, unpaid, marks].iter().all(|&n| n > 1_000));
}

#[test]
fn a_payment_is_accepted_exactly_as_the_rules_text_says() {
    let mut g = Rng(99);
    let (mut accepted, mut refused, mut repeated, mut ended) = (0u64, 0u64, 0u64, 0u64);
    for round in 0..10_000 {
        let mut w = world(&mut g, 2);
        w.ingress.clear();
        let mut records = Vec::new();
        for _ in 0..g.below(40) {
            records.push(match g.below(30) {
                0 => control(0xFE, g.below(3), g.next()),
                1 => { let mut b = control(0xFE, 0, 0); let at = g.below(128) as usize; b[at] ^= 1; if g.chance(2) { seal(&mut b); } b }
                2 => { let mut b = control(0xFE, 0, 0); b[44] = 0; if g.chance(2) { b[40..44].fill(9); } b }
                3 => control(0xFF, g.below(5), 0),
                4 => control(0xFC, 1, g.next()),
                _ => random_payment(&mut g, &w.t, w.days),
            });
        }
        let mut want = Vec::new();
        let (mut epoch, mut highest) = (0, BTreeMap::new());
        for (position, b) in records.iter().enumerate() {
            match host(b, w.t.count().into(), &mut epoch) {
                None => refused += 1,
                Some(true) if b[22] == 0xFE => { ended += 1; break; }
                Some(true) => {}
                Some(false) => match payment(b, &w.t, w.days) {
                    None => refused += 1,
                    Some((account, number, amount)) => {
                        let taken = highest.get(&account).is_none_or(|&h| number > h);
                        if taken { highest.insert(account, number); } else { repeated += 1; }
                        accepted += 1;
                        want.push(PaymentNote { position: position as u64, account, number, amount, taken });
                    }
                },
            }
        }
        let mut bytes = records.concat();
        bytes.extend(vec![1; g.below(128) as usize]);
        assert_eq!(stream_notes(&mut &bytes[..], &constants(&w)).unwrap().payments, want, "round {round}");
    }
    println!("accepted {accepted}, refused {refused}, not taken {repeated}, ended {ended}");
    assert!([accepted, refused, repeated, ended].iter().all(|&n| n > 1_000));
}

/// A payment that waits at a barrier called clean is V21 and nothing else, for each account that has one.
#[test]
fn a_payment_left_waiting_at_a_clean_barrier_is_v21_alone() {
    let (mut g, mut found) = (Rng(5), 0u64);
    for _ in 0..5_000 {
        let mut w = world(&mut g, 2);
        w.clean = true;
        let notes = stream_notes(&mut &w.ingress[..], &constants(&w)).unwrap().payments;
        let waiting: Vec<u32> = (0..w.t.a).map(|a| w.t.ledger(a)).filter(|&l| w.t.get(l, 32, 6) != 0).collect();
        let (_, text) = theirs(&w, &w.t, &notes, None);
        assert_eq!(text.len(), waiting.len());
        for (line, l) in text.iter().zip(&waiting) {
            assert!(line.starts_with(&format!("V21: epoch 1, slot {l}, field payments_window: expected 0")), "{line}");
        }
        found += waiting.len() as u64;
    }
    assert!(found > 1_000, "{found}");
}

/// The simulation's judge given a report without V21 and V22: the case passes and no line of it names them.
#[test]
fn the_sim_judge_passes_a_case_whose_report_skipped_invariants_and_does_not_say_so() {
    use nanocrick::{RunReport, StopReason};
    use nc_dst::scenario::Outputs;
    use nc_gym_card::proof::sim::judge::{judge_finish, Observed, INVARIANTS};
    use nc_gym_card::proof::sim::{runner::Ending, tally::CaseResult};
    let w = world(&mut Rng(3), 2);
    let c = constants(&w);
    let mut h: SavepointHeader = bytemuck::Zeroable::zeroed();
    h.epoch_id = 1; h.slot_count = c.slot_count(); h.ingress_record_offset = w.offset;
    let report = check_image(&CheckInput { constants: &c, well_formed: false, header: &h, slots: &w.t.b, clean: None, egress: Some(&[]), previous: None, payments: None });
    for n in [14, 15, 16, 18, 21, 22, 23] { assert!(report.skipped.iter().any(|s| s.0 == Invariant::V(n)), "V{n}"); }
    let run = RunReport { records_in: 0, records_out: 0, records_dlq: 0, records_dropped: 0, records_control: 0, epochs_committed: 0, last_epoch: 1, stop: StopReason::EndOfStream };
    let outputs = Outputs { egress: vec![], dlq: vec![], export: vec![] };
    let mut result = CaseResult::new("case", &[INVARIANTS]);
    judge_finish(&outputs, &Observed { ending: Ending::Returned(run), last_seek: None, outputs: outputs.clone(), checked: Some(report) }, &mut result);
    println!("passed {}, notes {:?}, checks {:?}", result.passed(), result.notes, result.checks);
    assert!(result.passed() && result.notes.is_empty());
}

/// V20's text where the two halves of the rule contradict each other because `days_closed` is damaged.
#[test]
fn the_text_of_v20_when_the_step_ended_the_due_day_and_days_closed_denies_it() {
    let mut g = Rng(11);
    loop {
        let w = world(&mut g, 2);
        let l = w.t.ledger(0);
        let m = w.t.get(l, 24, 2) as u32;
        if m == 0 { continue; }
        let z = w.t.stmt(0, m - 1);
        if w.t.get(0, 8, 8) != (w.t.get(z, 32, 4) + 1) * DAY || w.t.get(l, 56, 1) != 1 { continue; }
        let mut t = w.t.clone();
        t.put(0, 20, 4, 0);
        let notes = stream_notes(&mut &w.ingress[..], &constants(&w)).unwrap().payments;
        println!("minimum_due {}, cycle_payments {}: {:#?}", w.t.get(z, 44, 4), w.t.i(l, 48), theirs(&w, &t, &notes, None).1);
        return;
    }
}

/// `card-year check` over a run of `payments` whose newest image is changed and resealed, one field at a time.
#[test]
fn check_reports_a_planted_violation_in_a_resealed_image_of_a_run() {
    use nc_gym_card::proof::image::{export_bytes, newest};
    let exe = env!("CARGO_BIN_EXE_card-year");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("inspect-pay");
    let _ = std::fs::remove_dir_all(&dir);
    let run = |args: &[&str]| std::process::Command::new(exe).args(args).output().unwrap();
    let d = dir.to_str().unwrap();
    assert!(run(&["run", "--fixture", "payments", "--dir", d]).status.success());
    let (path, image) = newest(&dir).unwrap().unwrap();
    let manifest = nc_gym_card::world::Manifest::read(&dir.join("ingress.manifest")).unwrap();
    let c = nc_gym_card::run::run_constants(&manifest).unwrap();
    let last = c.accounts() - 1;
    let good = std::fs::read(&path).unwrap();
    for (slot, at, bytes, names) in [
        (c.ledger(last), 38usize, vec![0xFFu8, 0xFF], vec!["V22"]),
        (c.ledger(0), 37, vec![0x80], vec!["V21", "V22"]),
        (c.ledger(last), 56, vec![2], vec!["V20"]),
        (c.ledger(last), 63, vec![1], vec!["V13"]),
    ] {
        let mut bad = image.clone();
        let p = slot as usize * 64 + at;
        bad.slots[p..p + bytes.len()].copy_from_slice(&bytes);
        std::fs::write(&path, export_bytes(&bad)).unwrap();
        let o = run(&["check", d]);
        let err = String::from_utf8_lossy(&o.stderr).into_owned();
        println!("{err}");
        assert_eq!(o.status.code(), Some(1));
        let got: Vec<&str> = err.lines().filter_map(|l| l.strip_prefix("failed: ")?.split(':').next()).collect();
        assert_eq!(got, names, "slot {slot} byte {at}");
    }
    // A torn image is not judged and not taken for sound: the other one is, and the command fails.
    std::fs::write(&path, &good[..good.len() - 1]).unwrap();
    let o = run(&["check", d]);
    println!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert_eq!(o.status.code(), Some(1));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// All 65,535 payments of the greatest amount to the last account, in each split over cycle and window: the bound of
/// rules §2.3. Sound at the bound; a difference of 2^32 or 2^40 or of one cent is reported.
#[test]
fn the_greatest_sum_an_account_can_be_paid_is_judged_exactly() {
    let mut t = T { r: 2, a: 3, c: 1, n: 1, b: Vec::new() };
    t.b = vec![0; t.count() as usize * 64];
    t.put(0, 8, 8, (u64::from(START + 1) * DAY) as i64); t.put(0, 20, 4, 1);
    let l = t.ledger(2);
    let all = 65_535i64 * 99_999_999;
    let notes: Vec<PaymentNote> = (0..65_535u32).map(|n| PaymentNote { position: n.into(), account: 2, number: n as u16, amount: 99_999_999, taken: true }).collect();
    for window in [0, 1, 1 << 32, all] {
        let mut t = t.clone();
        t.put(l, 32, 6, window); t.put(l, 38, 2, 65_535); t.put(l, 48, 8, all - window); t.put(l, 0, 8, window - all);
        let w = World { t: t.clone(), days: 31, ingress: vec![], offset: 65_536, taken: vec![(0, 0), (0, 0), (65_535, all.into())], clean: false };
        let only = |t: &T| theirs(&w, t, &notes, None).0;
        assert!(only(&t).is_empty(), "{window}");
        for off in [1, 1 << 32, 1 << 40] {
            let mut bad = t.clone();
            bad.put(l, 32, 6, window + off);
            assert_eq!(only(&bad), BTreeSet::from([(22, l)]), "{window} {off}");
            bad = t.clone();
            bad.put(l, 0, 8, window - all + off);
            assert_eq!(only(&bad), BTreeSet::from([(2, l), (4, l)]), "{window} {off}");
        }
    }
}

/// Version 1: a byte of a payment field in a statement that is not cut yet.
#[test]
fn at_version_1_a_payment_byte_of_an_uncut_statement() {
    let mut t = T { r: 1, a: 1, c: 1, n: 1, b: Vec::new() };
    t.b = vec![0; t.count() as usize * 64];
    t.put(t.stmt(0, 0), 44, 1, 1);
    let w = World { t: t.clone(), days: 31, ingress: vec![], offset: 1, taken: vec![(0, 0)], clean: true };
    println!("{:#?}", theirs(&w, &t, &[], None).1);
}
