//! Two oracles side by side, `base` and `new`, on pseudo-random streams.
//!
//! Part 1: rules versions 1 to 4, with well-formed records of kind 6 among the others. Outcome of every
//! record, table after every TICK and at the end. Part 2: refusals. Part 3: `base` at version 4 beside
//! `new` at version 5 on streams in which no record of kind 6 is accepted.

use base as _;
use new as _;

type Record = [u8; 128];
const DAY_NS: u64 = 86_400_000_000_000;
const S: u64 = 1_000_000_000;

struct Mix(u64);
impl Mix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len() as u64) as usize]
    }
}

#[derive(Clone, Copy, Debug)]
struct World {
    a: u32,
    start: u32,
    days: u32,
    n: u32,
    i: u32,
    c: u32,
    r: u32,
    tag: u64,
    fees: [u32; 2],
    hold_days: u32,
}

fn base_params(w: &World) -> base::Params {
    base::Params {
        accounts: w.a,
        start_day: w.start,
        days: w.days,
        approvals: w.n,
        issuers: w.i,
        rules_version: w.r,
        run_tag: w.tag,
        late_fee_first: w.fees[0],
        late_fee_repeat: w.fees[1],
        hold_days: w.hold_days,
    }
}
fn new_params(w: &World, r: u32) -> new::Params {
    new::Params {
        accounts: w.a,
        start_day: w.start,
        days: w.days,
        approvals: w.n,
        issuers: w.i,
        rules_version: r,
        run_tag: w.tag,
        late_fee_first: w.fees[0],
        late_fee_repeat: w.fees[1],
        hold_days: w.hold_days,
    }
}

fn months(start: u32, days: u32) -> u32 {
    let month = |day: u32| {
        let (mut left, mut y, mut k) = (day, 1970, 0);
        loop {
            let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
            for len in [31, 28 + u32::from(leap), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
                if left < len {
                    return k;
                }
                left -= len;
                k += 1;
            }
            y += 1;
        }
    };
    month(start + days - 1) - month(start) + 1
}

fn crc(record: &Record) -> u32 {
    let mut crc = u32::MAX;
    for &b in record {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}
fn seal(mut r: Record) -> Record {
    r[40..44].fill(0);
    let c = crc(&r);
    r[40..44].copy_from_slice(&c.to_le_bytes());
    r
}
fn control(status: u8, seq: u64, ts: u64) -> Record {
    let mut r = [0; 128];
    r[..8].copy_from_slice(&seq.to_le_bytes());
    r[8..16].copy_from_slice(&ts.to_le_bytes());
    r[22] = status;
    r[44] = 1;
    seal(r)
}
fn data(kind: u16, slot: u32, amount: i64, ts: u64, payload: &[u8]) -> Record {
    let mut r = [0; 128];
    r[..8].copy_from_slice(&7_u64.to_le_bytes());
    r[8..16].copy_from_slice(&ts.to_le_bytes());
    r[16..20].copy_from_slice(&slot.to_le_bytes());
    r[20..22].copy_from_slice(&kind.to_le_bytes());
    r[22] = 1;
    r[23] = 0xA0;
    r[24..32].copy_from_slice(&amount.to_le_bytes());
    r[44] = 1;
    r[64..64 + payload.len()].copy_from_slice(payload);
    seal(r)
}

fn stream(mix: &mut Mix, w: &World, limits: bool) -> Vec<Record> {
    let start = u64::from(w.start) * DAY_NS;
    let end = start + u64::from(w.days) * DAY_NS;
    let first = 1 + 2 * w.a + w.a * w.c;
    let mut out = Vec::new();
    let mut amounts = vec![0_i64; (w.a * w.n) as usize];
    let mut next = vec![0_u32; w.a as usize];
    let mut pay = vec![0_u16; w.a as usize];
    let mut ts = start - DAY_NS / 2;
    let mut epoch = 0;
    for a in 0..w.a {
        if !mix.one_in(8) {
            let limit = 1 + mix.below(100_000) as i64;
            out.push(data(1, 1 + a, limit, start - S, &[1 + mix.below(28) as u8]));
        }
    }
    // Between one TICK an hour and one every few days.
    let pace = mix.pick(&[3_600, 14_400, 43_200, 86_400, 200_000]);
    while ts < end {
        for _ in 0..mix.below(6) {
            let a = mix.below(w.a.into()) as u32;
            let usual = next[a as usize].min(w.n - 1);
            let n = match mix.below(8) {
                0 => mix.below(w.n.into()) as u32,
                1..=3 => usual.saturating_sub(mix.below(6) as u32),
                _ => usual,
            };
            let k = (a * w.n + n) as usize;
            if amounts[k] == 0 || mix.one_in(20) {
                let most = if mix.one_in(20) { 99_999_999 } else { 20_000 };
                amounts[k] = 1 + mix.below(most) as i64;
            }
            let amount = amounts[k];
            let mut payload = [0_u8; 16];
            payload[..4].copy_from_slice(&(1 + a).to_le_bytes());
            payload[4..8].copy_from_slice(&(first + a * w.n + n).to_le_bytes());
            payload[8..12].copy_from_slice(&(mix.next() as u32).to_le_bytes());
            payload[12..14].copy_from_slice(&(mix.next() as u16).to_le_bytes());
            let issuer = if mix.one_in(20) { mix.next() as u16 } else { (1 + a % w.i) as u16 };
            payload[14..16].copy_from_slice(&issuer.to_le_bytes());
            let at = ts.min(end - 1);
            let mut some = Vec::new();
            match mix.below(12) {
                0..=4 => {
                    next[a as usize] = next[a as usize].max(n + 1);
                    if !mix.one_in(10) {
                        some.push(data(2, 1 + a, amount, at, &payload));
                    }
                    if !mix.one_in(10) {
                        some.push(data(3, first + a * w.n + n, amount, at, &payload));
                    }
                    if mix.one_in(3) {
                        some.push(data(4, first + a * w.n + n, amount, at, &payload));
                    }
                }
                5 => some.push(data(2, 1 + a, amount, at, &payload)),
                6 => some.push(data(3, first + a * w.n + n, amount, at, &payload)),
                7 | 8 => {
                    let amount = if mix.one_in(4) { amount + 5 } else { amount };
                    some.push(data(4, first + a * w.n + n, amount, at, &payload));
                }
                9 | 10 => {
                    let seen = &mut pay[a as usize];
                    let number = match mix.below(4) {
                        0 => seen.saturating_sub(mix.below(9) as u16),
                        1 => *seen + mix.below(4) as u16,
                        _ => *seen,
                    };
                    *seen = (*seen).max(number + 1);
                    let mut p = [0_u8; 6];
                    p[..4].copy_from_slice(&(1 + a).to_le_bytes());
                    p[4..].copy_from_slice(&number.to_le_bytes());
                    some.push(data(5, 1 + w.a + a, 1 + mix.below(9_000) as i64, at, &p));
                }
                _ => {
                    let mut r = data(1 + mix.below(8) as u16, mix.below(first as u64 + 9) as u32, amount, at, &payload);
                    r[mix.below(128) as usize] ^= 1 << mix.below(8);
                    some.push(if mix.one_in(2) { seal(r) } else { r });
                }
            }
            if limits && mix.one_in(6) {
                some.push(data(6, 1 + a, 1 + mix.below(9) as i64, at, &[]));
            }
            for mut r in some {
                if mix.one_in(60) {
                    r[mix.below(128) as usize] = mix.next() as u8;
                    if !mix.one_in(3) {
                        r = seal(r);
                    }
                }
                out.push(r);
            }
        }
        ts += (1 + mix.below(2 * pace)) * S + mix.below(3) * 499_999_999;
        if mix.one_in(4) {
            ts = ts / DAY_NS * DAY_NS + DAY_NS;
        }
        let stamp = match mix.below(20) {
            0 => ts.saturating_sub(mix.below(3 * DAY_NS)),
            1 => mix.next(),
            _ => ts.min(end),
        };
        out.push(control(0xFC, 1, stamp));
        if mix.one_in(3) {
            epoch += u64::from(!mix.one_in(9));
            out.push(control(0xFF, epoch, stamp));
        }
    }
    out.push(control(0xFC, 1, end));
    if mix.one_in(2) {
        out.push(control(0xFE, 0, end));
        out.push(control(0xFC, 1, end));
        out.push(data(1, 1, 5, start, &[3]));
    }
    out
}

fn world(mix: &mut Mix) -> World {
    let start = mix.pick(&[21_184, 21_215, 21_458, 21_519, 47_500, 1, 11_000]) + mix.below(40) as u32;
    let most = if mix.one_in(4) { 300 } else { 70 };
    let days = 1 + mix.below(most) as u32;
    let fee = |mix: &mut Mix| mix.pick(&[0, 1, 3_000, 4_100, 65_535]);
    World {
        a: 1 + mix.below(4) as u32,
        start,
        days,
        n: 1 + mix.below(40) as u32,
        i: 1 + mix.below(3) as u32,
        c: months(start, days),
        r: 1 + mix.below(4) as u32,
        tag: mix.next() | 1,
        fees: [fee(mix), fee(mix)],
        hold_days: 7,
    }
}

fn hold_days(mix: &mut Mix) -> u32 {
    let any = mix.next() as u32;
    mix.pick(&[0, 1, 2, 7, 3_660, 3_661, u32::MAX, any])
}

#[derive(Default, Debug)]
struct Count {
    streams: [u64; 5],
    records: u64,
    outcomes: [u64; 4],
    tables: u64,
    states: [u64; 5],
    old_open: u64,
    marks: u64,
}

fn compare(w: &World, r_new: u32, records: &[Record], count: &mut Count, label: &str) {
    let mut old = base::Model::new(&base_params(w)).expect("base accepts");
    let mut new = new::Model::new(&new_params(w, r_new)).expect("new accepts");
    assert_eq!(old.slot_count(), new.slot_count(), "{label}");
    let first = (1 + 2 * w.a + w.a * w.c) as usize;
    for (k, record) in records.iter().enumerate() {
        let (x, y) = (old.push(record), new.push(record));
        let x = (x.egress, x.dead_letter.map(|d| (d.reason, d.op_index)), x.checkpoint);
        let y = (y.egress, y.dead_letter.map(|d| (d.reason, d.op_index)), y.checkpoint);
        assert_eq!(x, y, "{label}: record {k}, {w:?}");
        count.records += 1;
        count.outcomes[match x {
            (true, ..) => 0,
            (_, Some(_), _) => 1,
            (_, _, true) => 2,
            _ => 3,
        }] += 1;
        if record[22] == 0xFC || k + 1 == records.len() {
            let (s, t) = (old.slots(), new.slots());
            if let Some(at) = (0..s.len()).find(|&at| s[at] != t[at]) {
                panic!("{label}: record {k}, slot {} byte {}: {} and {}, {w:?}", at / 64, at % 64, s[at], t[at]);
            }
            count.tables += 1;
            for a in 0..w.a {
                let x = old.last_statement(a).map(|z| (z.cycle, z.closing_day, z.due_day, z.new_balance, z.minimum_due));
                let y = new.last_statement(a).map(|z| (z.cycle, z.closing_day, z.due_day, z.new_balance, z.minimum_due));
                assert_eq!(x, y, "{label}: last statement");
            }
            if k + 1 == records.len() {
                assert_eq!(s.len(), t.len());
                let word = |at: usize| u32::from_le_bytes([s[at], s[at + 1], s[at + 2], s[at + 3]]);
                let now = w.days as u64 * 86_400 + 86_400;
                for slot in first..s.len() / 64 {
                    let state = s[64 * slot + 48] as usize;
                    count.states[state] += 1;
                    count.old_open += u64::from(state == 1 && now - u64::from(word(64 * slot + 60)) > 8 * 86_400);
                }
                count.marks += (0..w.a * w.c).filter(|&z| s[64 * (1 + 2 * w.a + z) as usize + 41] == 1).count() as u64;
            }
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<u64>().expect("a number"));
    let streams = args.next().unwrap_or(20_000);
    let seed = args.next().unwrap_or(1);

    let mut count = Count::default();
    for k in 0..streams {
        let mix = &mut Mix(seed << 32 | k);
        let mut w = world(mix);
        let records = stream(mix, &w, true);
        w.hold_days = if w.r == 4 { mix.pick(&[1, 2, 7, 30]) } else { hold_days(mix) };
        compare(&w, w.r, &records, &mut count, &format!("stream {k}"));
        count.streams[w.r as usize] += 1;
    }
    println!("versions 1 to 4: equal\n{count:?}");

    let mut refused = [0_u64; 5];
    let wild = |mix: &mut Mix, usual: u32| {
        let any = mix.next() as u32;
        if mix.one_in(4) { mix.pick(&[0, 1, 3_660, 3_661, 60_000, 60_001, 65_535, 65_536, u32::MAX, any]) } else { usual }
    };
    for k in 0..200_000 {
        let mix = &mut Mix(seed << 40 | k);
        let mut w = world(mix);
        w.a = wild(mix, w.a);
        w.start = wild(mix, w.start);
        w.days = wild(mix, w.days);
        w.n = wild(mix, w.n);
        w.i = wild(mix, w.i);
        w.fees = [wild(mix, 0), wild(mix, 0)];
        w.hold_days = hold_days(mix);
        if mix.one_in(10) {
            w.tag = 0;
        }
        // Keep what would be accepted small.
        if u64::from(w.a).saturating_mul(2 + 122 + u64::from(w.n)) > 100_000 && u64::from(w.a) * u64::from(w.n) < 1 << 32 {
            continue;
        }
        match (base::Model::new(&base_params(&w)), new::Model::new(&new_params(&w, w.r))) {
            (Ok(_), Ok(_)) => refused[0] += 1,
            (Err(x), Err(y)) => {
                assert_eq!(x, y, "{w:?}");
                refused[w.r as usize] += 1;
            }
            (x, y) => panic!("{w:?}: base {:?}, new {:?}", x.err(), y.err()),
        }
    }
    println!("parameters: accepted by both and refused with the same words at versions 1, 2, 3, 4: {refused:?}");

    let mut count = Count::default();
    for k in 0..streams / 4 {
        let mix = &mut Mix(seed << 48 | k);
        let mut w = world(mix);
        w.r = 4;
        w.hold_days = mix.pick(&[1, 2, 7, 30]);
        let mut records = stream(mix, &w, false);
        // The damaged records can have the kind 6 by chance: none of them is to be accepted.
        records.retain(|r| r[20..22] != [6, 0] || r[24..32] == [0; 8]);
        compare(&w, 5, &records, &mut count, &format!("version 4 beside 5, stream {k}"));
        count.streams[4] += 1;
    }
    println!("base at version 4, new at version 5 without a limit: equal\n{count:?}");
}
