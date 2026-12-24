use nc_datagen::{splitmix64_once as once, SplitMix64};
use nc_gym_card::wire::date::dom;
use nc_gym_card::wire::record::{from_bytes, reseal, to_bytes};
use nc_gym_card::world::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
fn root(n: &str) -> PathBuf {
    let r = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("inspect-pay2-{n}"));
    let _ = std::fs::remove_dir_all(&r);
    std::fs::create_dir_all(&r).unwrap();
    r
}
/// Accepts everything; its statements are pseudo-random and extreme.
struct Wild { day: u32, odd: Option<(u32, u32, u8)> }
fn wild(a: u32, c: u32) -> StatementAsked {
    let h = once(u64::from(a) << 32 | u64::from(c));
    let b = [0, -1, i64::MIN, 1, 2, 3, 2_499, 99_999_998, 99_999_999, 100_000_000, i64::MAX - 1, i64::MAX, (h >> 30) as i64 % 900_000 + 1][(h % 13) as usize];
    let m = if b <= 0 { [0, 7][(h >> 9) as usize % 2] } else { [1, 2, 2_500, 99_999_999, 100_000_001, u32::MAX][(h >> 9) as usize % 6] };
    StatementAsked { closing_day: c, due_day: c + 22 + (h >> 17) as u32 % 10, new_balance: b, minimum_due: m }
}
impl ReferenceModel for Wild {
    fn push(&mut self, r: &[u8; 128]) -> ModelAnswer {
        let r = from_bytes(r);
        if r.status_flag == 0xFC { self.day = (r.timestamp_ns / 86_400_000_000_000) as u32; }
        ModelAnswer { egress: true, dead_lettered: false }
    }
    fn last_statement(&self, a: u32) -> Option<StatementAsked> {
        let s = wild(a, self.day - 1);
        match self.odd {
            Some((oa, od, k)) if (oa, od) == (a, self.day - 1) => match k {
                0 => None,
                1 => Some(StatementAsked { closing_day: s.closing_day - 1, ..s }),
                2 => Some(StatementAsked { due_day: s.closing_day + 21, ..s }),
                3 => Some(StatementAsked { due_day: s.closing_day + 32, ..s }),
                _ => Some(StatementAsked { new_balance: i64::MAX, minimum_due: 0, ..s }),
            },
            _ => Some(s),
        }
    }
}
fn st(seed: u64, k: &[u64]) -> SplitMix64 { SplitMix64::new(k.iter().fold(once(seed), |s, v| once(s ^ v))) }
fn w(g: &mut SplitMix64, t: &[u32]) -> u64 {
    let mut x = g.next() % t.iter().map(|v| u64::from(*v)).sum::<u64>();
    for (i, v) in t.iter().enumerate() { if x < u64::from(*v) { return i as u64; } x -= u64::from(*v); }
    unreachable!()
}
const D: u64 = 86_400_000;
fn cycle(p: &WorldParams, a: u32) -> u8 { p.cycle_day_min + (st(p.seed, &[2, a.into()]).next() % u64::from(p.cycle_day_max - p.cycle_day_min + 1)) as u8 }

#[test]
fn retold_from_the_lines() {
    let r = root("retold");
    let mut rng = SplitMix64::new(99);
    let (mut paid, mut out, mut overtaken) = (0, 0, 0);
    for world in 0..14u32 {
        let mut b = |n: u64| rng.next() % n;
        let mut p = WorldParams::payments();
        p.seed = b(u64::MAX); p.accounts = 60; p.start_date = 11_000 + b(36_000) as u32; p.end_date = p.start_date + 60 + b(200) as u32;
        p.activity_classes = vec![ActivityClass { weight: 1, rate: 0 }]; p.burst_permille = 0; p.candidates_per_day = 1; p.merchants = 1;
        p.settlement_period_s = [21_600, 86_400][b(2) as usize]; p.approvals_per_account = 1;
        p.cycle_day_min = 1; p.cycle_day_max = 28;
        let set = |p: &mut WorldParams, k: &str, v: u64| p.set(k, &v.to_string()).unwrap();
        set(&mut p, "payment_late_max_days", 1 + b(31)); set(&mut p, "payment_stop_max", b(6));
        set(&mut p, "payment_over_max", [1, 50_000, 99_999_999][b(3) as usize]);
        set(&mut p, "payment_edge_permille", [0, 400, 1000][b(3) as usize]); set(&mut p, "payment_split_permille", [0, 500, 1000][b(3) as usize]);
        if world >= 10 { p.set("payer_classes", "late:1").unwrap(); set(&mut p, "payment_late_max_days", 31); set(&mut p, "payment_edge_permille", 100); }
        let Rules::V2(s) = p.rules.clone() else { panic!() };
        let end = u64::from(p.end_date + 1) * D;
        let mut want = Vec::new(); // (t, account, closing, half, amount)
        let mut beyond = 0;
        for a in 0..p.accounts {
            let mut g = st(p.seed, &[10, a.into()]);
            let k = s.payer_classes[w(&mut g, &s.payer_classes.iter().map(|c| c.weight).collect::<Vec<_>>()) as usize].behaviour;
            let pays = g.next() % (u64::from(s.payment_stop_max) + 1);
            let mut before = 0;
            for c in (p.start_date..=p.end_date).filter(|d| dom(*d) == cycle(&p, a)) {
                let q = wild(a, c); let n = before; before += 1;
                if q.new_balance <= 0 { continue; }
                let mut g = st(p.seed, &[11, a.into(), c.into()]);
                let bal = i128::from(q.new_balance); let min = i128::from(q.minimum_due);
                let x = match k {
                    Behaviour::Full | Behaviour::Late => bal, Behaviour::Minimum => min, Behaviour::Short => min - 1,
                    Behaviour::Part => 1 + i128::from(g.next()) % bal, Behaviour::Over => bal + 1 + i128::from(g.next()) % i128::from(s.payment_over_max),
                    Behaviour::Stop => if n < pays { bal } else { 0 },
                }.min(99_999_999) as i64;
                if x == 0 { continue; }
                let day = if k == Behaviour::Late { u64::from(q.due_day) + 1 + g.next() % u64::from(s.payment_late_max_days) } else { u64::from(q.due_day) - w(&mut g, &s.payment_lead_weights) };
                let t = if g.next() % 1000 < u64::from(s.payment_edge_permille) {
                    let nx = (c + 1..).find(|d| dom(*d) == dom(c)).unwrap();
                    match g.next() % 4 { 0 => (u64::from(q.due_day) + 1) * D - 1, 1 => (u64::from(q.due_day) + 1) * D, 2 => (u64::from(nx) + 1) * D - 1, _ => (u64::from(nx) + 1) * D }
                } else { let h = w(&mut g, &p.hour_weights); day * D + h * 3_600_000 + g.next() % 3_600_000 };
                let split = g.next() % 1000 < u64::from(s.payment_split_permille) && x >= 2;
                let halves = if split { vec![x / 2, x - x / 2] } else { vec![x] };
                for (i, h) in halves.into_iter().enumerate() { if t >= end { beyond += 1 } else { want.push((t, a, c, i, h)) } }
            }
        }
        want.sort();
        let mut nums = BTreeMap::<u32, (u16, u32)>::new();
        let want: Vec<_> = want.into_iter().map(|(t, a, c, _, x)| { let e = nums.entry(a).or_insert((0, 0)); let n = e.0; e.0 += 1; if c < e.1 { overtaken += 1 } e.1 = e.1.max(c); (t * 1_000_000, a, n, x) }).collect();
        let d = r.join(format!("{world}"));
        let m = generate_with(&p, &d, &mut Wild { day: 0, odd: None }).unwrap();
        let bytes = std::fs::read(d.join("ingress.bin")).unwrap();
        let mut seq = 0;
        let mut got = Vec::new();
        for c in bytes.chunks(128) {
            let q = from_bytes(c.try_into().unwrap());
            if q.status_flag != 1 { continue; }
            seq += 1; assert_eq!(q.sequence_id, seq);
            if q.category_code == 5 {
                let a = u32::from_le_bytes(q.payload[..4].try_into().unwrap()) - 1;
                assert_eq!(q.domain_id, p.accounts + 1 + a);
                assert!(q.payload[6..].iter().all(|b| *b == 0));
                got.push((q.timestamp_ns, a, u16::from_le_bytes(q.payload[4..6].try_into().unwrap()), q.primary_value));
            }
        }
        assert_eq!(got, want, "world {world}");
        assert_eq!((m.world.payments, m.world.payments_beyond_range), (want.len() as u64, beyond));
        assert_eq!(check(&d.join("ingress.bin"), &m).unwrap(), vec![], "world {world}");
        paid += want.len(); out += beyond;
    }
    println!("retold: payments {paid}, beyond {out}, written after a later statement's {overtaken}");
}

#[test]
fn unbelievable() {
    let r = root("odd");
    let mut p = WorldParams::payments(); p.accounts = 40; p.cycle_day_min = 1; p.cycle_day_max = 28;
    let mut n = 0;
    for a in [0, 39] {
        let days: Vec<u32> = (p.start_date..=p.end_date).filter(|d| dom(*d) == cycle(&p, a)).collect();
        for c in [days[0], *days.last().unwrap()] { for k in 0..5 {
            let e = generate_with(&p, &r.join("x/y"), &mut Wild { day: 0, odd: Some((a, c, k)) }).unwrap_err();
            assert_eq!(e.exit, 70, "{e}"); assert_eq!(std::fs::read_dir(&r).unwrap().count(), 0); n += 1;
        } }
    }
    // The last TICK closes a cycle too.
    p.end_date = p.start_date + 9; p.cycle_day_min = 10; p.cycle_day_max = 10;
    let e = generate_with(&p, &r.join("z"), &mut Wild { day: 0, odd: Some((39, p.end_date, 0)) }).unwrap_err();
    assert_eq!((e.exit, std::fs::read_dir(&r).unwrap().count()), (70, 0));
    println!("unbelievable: {n} + 1 refused with 70, nothing left; {}", e.message);
}

#[test]
fn single_breaks() {
    let r = root("single");
    let mut p = WorldParams::payments(); p.accounts = 40; p.end_date = p.start_date + 80; p.set("payer_classes", "full:1").unwrap(); p.activity_classes = vec![ActivityClass { weight: 1, rate: 300 }]; p.burst_permille = 0; p.cycle_day_min = 1; p.cycle_day_max = 28; p.approvals_per_account = 600;
    let base = r.join("b");
    let m = generate(&p, &base).unwrap();
    let recs: Vec<_> = std::fs::read(base.join("ingress.bin")).unwrap().chunks(128).map(|c| from_bytes(c.try_into().unwrap())).collect();
    let judge = |v: &[nanocrick::WireRecord]| {
        let d = r.join("e"); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("ingress.bin"), v.iter().flat_map(|x| *to_bytes(x)).collect::<Vec<u8>>()).unwrap();
        let em = manifest_for_edited(&m, &d, "e", RecordCountChoice::File).unwrap();
        check(&d.join("ingress.bin"), &em).unwrap().into_iter().map(|b| (b.property, b.position)).collect::<Vec<_>>()
    };
    let acc = |x: &nanocrick::WireRecord| u32::from_le_bytes(x.payload[..4].try_into().unwrap()) - 1;
    let pays: Vec<usize> = (0..recs.len()).filter(|i| recs[*i].status_flag == 1 && recs[*i].category_code == 5).collect();
    let (mut w17, mut w11, mut w18) = (0, 0, 0);
    for &i in pays.iter().step_by(4) {
        let mut v = recs.clone(); v[i].payload[4] += 1; reseal(&mut v[i]);
        let f = judge(&v);
        // A split partner at the same instant can break W15 as well.
        assert!(f.contains(&(17, Some(i as u64))) && f.iter().all(|x| [15, 17].contains(&x.0)), "{f:?}"); w17 += 1;
        let mut v = recs.clone(); v[i].domain_id = p.accounts + 1 + (acc(&v[i]) + 1) % p.accounts; reseal(&mut v[i]);
        assert_eq!(judge(&v), [(11, Some(i as u64))]); w11 += 1;
    }
    for a in 0..p.accounts { for day in [1u8, 14, 22, 28] {
        let mut v = recs.clone();
        let o = v[a as usize]; let at = o.payload.iter().position(|b| *b != 0).unwrap();
        assert_eq!(o.payload[at], cycle(&p, a));
        v[a as usize].payload[at] = day; reseal(&mut v[a as usize]);
        let close = (p.start_date..).find(|d| dom(*d) == u32::from(day) as _).unwrap();
        let tick = recs.iter().position(|x| x.status_flag == 0xFC && x.timestamp_ns == u64::from(close + 1) * D * 1_000_000).unwrap();
        let want: Vec<_> = pays.iter().filter(|i| acc(&recs[**i]) == a && **i < tick).take(1).map(|i| (18, Some(*i as u64))).collect();
        w18 += want.len(); assert_eq!(judge(&v), want, "account {a} day {day}");
    } }
    println!("single: W17 {w17}, W11 {w11}, W18 {w18}");
}
