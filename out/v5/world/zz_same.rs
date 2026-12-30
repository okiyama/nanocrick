//! Digests of streams and manifests of rules versions 1 to 4, to compare two states of the program.
use nc_gym_card::world::{generate, mutate, mutation_kinds, MutationRequest, WorldParams};
use sha2::{Digest, Sha256};
use std::path::Path;
fn hash(p: &Path) -> String {
    Sha256::digest(std::fs::read(p).unwrap()).iter().map(|b| format!("{b:02x}")).collect()
}
#[test]
fn print() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("zz-same");
    let _ = std::fs::remove_dir_all(&root);
    let small = |mut p: WorldParams| {
        p.accounts = p.accounts.min(40);
        p
    };
    let sets = [("slice", small(WorldParams::slice())), ("year", WorldParams { accounts: 6, ..WorldParams::year() }), ("payments", WorldParams::payments()), ("fees", WorldParams::fees()), ("expiry", WorldParams::expiry())];
    for (name, set) in sets {
        for version in 1..=4 {
            for seed in [set.seed, 1, 2, 3, u64::MAX] {
                let mut p = WorldParams { seed, ..set.clone() };
                p.set_rules_version(version).unwrap();
                let base = root.join(format!("{name}-{version}-{seed}"));
                match generate(&p, &base) {
                    Err(e) => println!("same {name} {version} {seed} refused {} {}", e.exit, e.message),
                    Ok(_) => {
                        println!("same {name} {version} {seed} {} {}", hash(&base.join("ingress.bin")), hash(&base.join("ingress.manifest")));
                        for m in 1..=3 {
                            let dir = root.join("m");
                            let kinds = mutation_kinds(version).iter().map(|k| (k.to_string(), 1)).collect();
                            match mutate(&base, &dir, &MutationRequest { seed: m, kinds }) {
                                Err(e) => println!("same {name} {version} {seed} m{m} refused {} {}", e.exit, e.message),
                                Ok(_) => println!("same {name} {version} {seed} m{m} {} {}", hash(&dir.join("ingress.bin")), hash(&dir.join("ingress.manifest"))),
                            }
                            let _ = std::fs::remove_dir_all(&dir);
                        }
                    }
                }
                let _ = std::fs::remove_dir_all(&base);
            }
        }
    }
}
