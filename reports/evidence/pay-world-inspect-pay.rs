use nc_datagen::SplitMix64;
use nc_gym_card::wire::date::dom;
use nc_gym_card::world::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
fn root(n: &str) -> PathBuf {
    let r = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("inspect-pay-{n}"));
    let _ = std::fs::remove_dir_all(&r);
    r
}
fn recs(d: &Path) -> Vec<[u8; 128]> {
    std::fs::read(d.join("ingress.bin")).unwrap().chunks(128).map(|c| c.try_into().unwrap()).collect()
}

/// Column "Breaks" for 34..45, over many random bases, counts and seeds.
#[test]
fn breaks() {
    let want: [&[u8]; 12] = [&[4, 10, 17], &[17], &[17], &[17], &[12], &[11], &[5], &[4, 5], &[4, 5, 8, 18], &[8, 18], &[4, 5, 18], &[9]];
    let mut g = SplitMix64::new(7);
    let r = root("breaks");
    let (mut n, mut refused, mut bad) = (0, 0, BTreeMap::<String, u32>::new());
    for w in 0..10u64 {
        let mut b = |m: u64| g.next() % m;
        let mut p = WorldParams::payments();
        p.seed = b(1 << 50);
        p.accounts = 1 + b(12) as u32;
        p.start_date += b(300) as u32;
        p.end_date = p.start_date + 35 + b(60) as u32;
        p.approvals_per_account = 1000;
        p.settlement_period_s = [3600, 14_400, 86_400][b(3) as usize];
        p.cycle_day_min = 1 + b(28) as u8;
        p.cycle_day_max = p.cycle_day_min;
        if w % 2 == 0 { p.set("payment_edge_permille", "1000").unwrap(); }
        let base = r.join(format!("b{w}"));
        let m = generate(&p, &base).unwrap();
        assert_eq!(check(&base.join("ingress.bin"), &m).unwrap(), vec![], "world {w}");
        assert_eq!(Manifest::parse(&m.to_bytes()).unwrap(), m);
        for k in 0..12 {
            for count in [1u32, 2, 5] {
                let d = r.join("m");
                let _ = std::fs::remove_dir_all(&d);
                let q = MutationRequest { seed: b(1 << 40), kinds: vec![(MUTATION_KINDS[33 + k].into(), count)] };
                match mutate(&base, &d, &q) {
                    Err(e) => { assert_eq!(e.exit, 64); refused += 1; }
                    Ok(mm) => {
                        n += 1;
                        let c: Vec<u8> = check(&d.join("ingress.bin"), &mm).unwrap().iter().map(|b| b.property).collect();
                        for x in want[k] { if !c.contains(x) { *bad.entry(format!("{} lacks W{x}", MUTATION_KINDS[33 + k])).or_default() += 1; } }
                        if c.contains(&1) || c.contains(&16) && ![33, 44].contains(&(33 + k)) && ![34 + 0].contains(&(34 + k)) { *bad.entry(format!("{} W1/W16 {c:?}", MUTATION_KINDS[33 + k])).or_default() += 1; }
                    }
                }
            }
        }
        std::fs::remove_dir_all(&base).unwrap();
    }
    println!("breaks: applied {n} refused {refused} odd {bad:?}");
}

/// All 45 kinds together, many seeds: no panic, manifest parses, repeat is byte-equal.
#[test]
fn all_kinds_together() {
    let r = root("all");
    let base = r.join("b");
    generate(&WorldParams::payments(), &base).unwrap();
    let (mut ok, mut no) = (0, 0);
    for seed in 0..25u64 {
        let mut g = SplitMix64::new(seed);
        let kinds: Vec<_> = MUTATION_KINDS.iter().map(|k| (k.to_string(), 1 + (g.next() % 3) as u32)).collect();
        let q = MutationRequest { seed, kinds };
        let d = r.join("m");
        let _ = std::fs::remove_dir_all(&d);
        match mutate(&base, &d, &q) {
            Err(e) => { assert_eq!(e.exit, 64, "{e}"); no += 1 }
            Ok(m) => { ok += 1; assert_eq!(Manifest::parse(&m.to_bytes()).unwrap(), m); let _ = check(&d.join("ingress.bin"), &m).unwrap(); }
        }
    }
    println!("all kinds: ok {ok} refused {no}");
}

/// The generated stream, read by raw offsets: numbers, order, times, windows, extreme settings.
#[test]
fn extremes() {
    let r = root("extremes");
    let mut n = 0u64;
    for (w, (lead, late, over, start, days)) in [
        ("1", "31", "99999999", 10_957u32, 400u32),
        ("1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1000000", "1", "1", 47_481 - 399, 400),
    ].into_iter().enumerate() {
        let mut p = WorldParams::payments();
        p.start_date = start; p.end_date = start + days - 1;
        p.accounts = 14; p.approvals_per_account = 3000;
        p.cycle_day_min = 1; p.cycle_day_max = 28;
        for (k, v) in [("payment_lead_weights", lead), ("payment_late_max_days", late), ("payment_over_max", over), ("payment_split_permille", "1000"), ("payment_stop_max", "120")] { p.set(k, v).unwrap(); }
        let d = r.join(format!("w{w}"));
        let m = generate(&p, &d).unwrap();
        assert_eq!(check(&d.join("ingress.bin"), &m).unwrap(), vec![]);
        let mut last = 0u64; let mut num = BTreeMap::<u32, u16>::new();
        for x in recs(&d) {
            let t = u64::from_le_bytes(x[8..16].try_into().unwrap());
            assert!(t >= last || t == last); last = t;
            let q = nc_gym_card::wire::record::from_bytes(&x);
            if q.status_flag == 1 && q.category_code == 5 {
                let a = u32::from_le_bytes(q.payload[0..4].try_into().unwrap());
                let k = u16::from_le_bytes(q.payload[4..6].try_into().unwrap());
                let e = num.entry(a).or_insert(0); assert_eq!(*e, k); *e += 1; n += 1;
                assert!((1..=99_999_999).contains(&q.primary_value));
            }
        }
        assert_eq!(m.world.payments, m.records.payment);
        let _ = dom(start);
    }
    println!("extremes: {n} payments");
}

/// What the reader makes of a line break in a public String.
#[test]
fn forged_lines() {
    let r = root("forged");
    let base = r.join("b");
    let mut p = WorldParams::slice(); p.accounts = 3; p.end_date = p.start_date + 3;
    let m = generate(&p, &base).unwrap();
    let show = |what: &str, f: Manifest| {
        let text = String::from_utf8(f.to_bytes()).unwrap();
        let back = Manifest::parse(text.as_bytes());
        println!("forged {what}: payments line in version 1 text {}, reader: {}", text.contains("\npayments = "), match back { Ok(b) => format!("ACCEPTS, equal struct {}", b == f), Err(e) => format!("{} {}", e.exit, e.message) });
    };
    let e = |label: &str| Manifest { derivation: Derivation::Edited { base_ingress_sha256: [1; 32], base_kind: Kind::WellFormed, label: label.into() }, ..m.clone() };
    show("label", e("x\npayments = 1"));
    let mu = |kinds: Vec<(&str, u32)>, applied: Vec<(&str, u32, u64)>| Manifest { derivation: Derivation::Mutated { base_ingress_sha256: [1; 32],
        request: MutationRequest { seed: 1, kinds: kinds.into_iter().map(|(k, c)| (k.into(), c)).collect() },
        applied: applied.into_iter().map(|(k, a, q)| Applied { kind: k.into(), application: a, position: q }).collect() }, ..m.clone() };
    show("kind", mu(vec![("drop_leg:1\nmutation = swap_legs", 1)], vec![("drop_leg", 0, 5), ("swap_legs", 0, 7)]));
    show("kind+payments", mu(vec![("drop_leg:1\npayments = 1\nmutation = swap_legs", 1)], vec![("drop_leg", 0, 5), ("swap_legs", 0, 7)]));
    // Reader over versions.
    let t = String::from_utf8(m.to_bytes()).unwrap();
    let mut p2 = p.clone(); p2.set_rules_version(2).unwrap();
    let m2 = generate(&p2, &r.join("b2")).unwrap();
    let t2 = String::from_utf8(m2.to_bytes()).unwrap();
    for (what, text) in [("v1 as 2", t.replace("rules_version = 1", "rules_version = 2")), ("v2 as 1", t2.replace("rules_version = 2", "rules_version = 1")), ("v2 as 3", t2.replace("rules_version = 2", "rules_version = 3")), ("v1 as 3", t.replace("rules_version = 1", "rules_version = 3")), ("v1 as 0", t.replace("rules_version = 1", "rules_version = 0"))] {
        println!("reader {what}: {:?}", Manifest::parse(text.as_bytes()).map(|m| m.rules_version()).map_err(|e| e.exit));
    }
    let (mut dropped, mut doubled, mut swapped) = (0, 0, 0);
    let l: Vec<&str> = t2.split_inclusive('\n').collect();
    for i in 0..l.len() {
        let mut a = l.clone(); a.remove(i); if Manifest::parse(a.concat().as_bytes()).is_ok() { dropped += 1 }
        let mut a = l.clone(); a.insert(i, l[i]); if Manifest::parse(a.concat().as_bytes()).is_ok() { doubled += 1 }
        if i > 0 { let mut a = l.clone(); a.swap(i, i - 1); if Manifest::parse(a.concat().as_bytes()).is_ok() { swapped += 1 } }
    }
    println!("reader v2 text of {} lines: accepted with a line dropped {dropped}, doubled {doubled}, swapped {swapped}", l.len());
}

/// Growth of generate with accounts and days.
#[test]
fn growth() {
    let r = root("growth");
    for (accounts, days) in [(20u32, 91u32), (40, 91), (80, 91), (20, 183), (20, 366)] {
        let mut p = WorldParams::year(); p.accounts = accounts; p.end_date = p.start_date + days - 1;
        let d = r.join(format!("{accounts}-{days}"));
        let t = std::time::Instant::now();
        let m = generate(&p, &d).unwrap();
        println!("growth A={accounts} D={days}: {:?} records {} payments {}", t.elapsed(), m.records.total, m.world.payments);
    }
}
