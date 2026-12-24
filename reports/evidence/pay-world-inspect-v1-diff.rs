// Prints, for many version 1 worlds and mutations, the digests of manifest and stream.
use nc_datagen::SplitMix64;
use nc_gym_card::world::*;
use sha2::{Digest, Sha256};
use std::path::Path;
#[test]
fn v1_digests() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("inspect-v1");
    let mut g = SplitMix64::new(20261224);
    let mut out = String::new();
    let mut ok = 0;
    for w in 0..120u32 {
        let _ = std::fs::remove_dir_all(&root);
        let mut b = |n: u64| g.next() % n;
        let mut p = WorldParams::slice();
        p.seed = b(u64::MAX);
        p.accounts = 1 + b(12) as u32;
        p.start_date = 21_184 + b(400) as u32;
        p.end_date = p.start_date + b(45) as u32;
        p.settlement_period_s = [600, 3600, 14_400, 43_200, 86_400][b(5) as usize];
        p.approvals_per_account = 2_000;
        p.issuers = 1 + b(4) as u32;
        p.merchants = 1 + b(40) as u32;
        p.cycle_day_min = 1 + b(28) as u8;
        p.cycle_day_max = p.cycle_day_min + b(29 - u64::from(p.cycle_day_min)) as u8;
        p.burst_permille = [0, 5, 300, 1000][b(4) as usize];
        p.prompt_permille = [0, 20, 1000][b(3) as usize];
        let base = root.join("base");
        let line = match generate(&p, &base) {
            Err(e) => format!("{w} generate {} {}\n", e.exit, e.message),
            Ok(m) => {
                ok += 1;
                let mut l = format!("{w} {} {}\n", hx(m.to_bytes()), hx(std::fs::read(base.join("ingress.bin")).unwrap()));
                l += &format!("   check {:?}\n", check(&base.join("ingress.bin"), &m).unwrap());
                for t in 0..4 {
                    let mut kinds = Vec::new();
                    for k in &MUTATION_KINDS[..33] {
                        if t == 0 || b(3) == 0 { kinds.push((k.to_string(), 1 + b(3) as u32)); }
                    }
                    if kinds.is_empty() { continue; }
                    let dir = root.join(format!("m{t}"));
                    match mutate(&base, &dir, &MutationRequest { seed: b(1 << 40), kinds }) {
                        Err(e) => l += &format!("   mutate {} {}\n", e.exit, e.message),
                        Ok(m) => {
                            let bytes = std::fs::read(dir.join("ingress.bin")).unwrap();
                            let c = check(&dir.join("ingress.bin"), &m).unwrap();
                            let e = manifest_for_edited(&m, &dir, "x", RecordCountChoice::File).unwrap();
                            l += &format!("   mutated {} {} {} {c:?}\n", hx(m.to_bytes()), hx(bytes), hx(e.to_bytes()));
                        }
                    }
                }
                l
            }
        };
        out += &line;
    }
    std::fs::write(std::env::var("INSPECT_OUT").unwrap(), &out).unwrap();
    println!("worlds ok {ok}, mutated {}, refused {}", out.matches("   mutated").count(), out.matches("   mutate 6").count());
}
fn hx(b: Vec<u8>) -> String { Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect() }
