//! Digests of streams, manifests, egress, dead letters and tables of rules versions 1 to 4, to compare two states of the program.
use nc_gym_card::world::{generate, mutate, mutation_kinds, MutationRequest, WorldParams};
use nc_gym_card::{proof::memory::run_in_memory, run::Topology, wire::record, world::Manifest};
use sha2::{Digest, Sha256};
use std::path::Path;
fn hash(p: &Path) -> String {
    Sha256::digest(std::fs::read(p).unwrap()).iter().map(|b| format!("{b:02x}")).collect()
}
/// The digests of a run in two topologies, which are equal.
fn ran(dir: &Path) -> String {
    let manifest = match Manifest::read(&dir.join("ingress.manifest")) { Ok(m) => m, Err(e) => return format!("no manifest {e}") };
    let records: std::sync::Arc<[nanocrick::WireRecord]> = std::fs::read(dir.join("ingress.bin")).unwrap().chunks_exact(128).map(|c| record::from_bytes(c.try_into().unwrap())).collect();
    let of = |partition: Vec<usize>| match run_in_memory(&manifest, records.clone(), &Topology { partition: Some(partition), ..Topology::default() }, false) {
        Err(e) => format!("run refused {} {}", e.exit, e.message),
        Ok(run) => [&run.egress, &run.dlq, &run.export].map(|b| Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect::<String>()).join(" "),
    };
    let (one, three) = (of(vec![3]), of(vec![1, 1, 1]));
    assert_eq!(one, three);
    one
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
                        println!("same {name} {version} {seed} ran {}", ran(&base));
                        for m in 1..=3 {
                            let dir = root.join("m");
                            let kinds = mutation_kinds(version).iter().map(|k| (k.to_string(), 1)).collect();
                            match mutate(&base, &dir, &MutationRequest { seed: m, kinds }) {
                                Err(e) => println!("same {name} {version} {seed} m{m} refused {} {}", e.exit, e.message),
                                Ok(_) => println!("same {name} {version} {seed} m{m} {} {} ran {}", hash(&dir.join("ingress.bin")), hash(&dir.join("ingress.manifest")), ran(&dir)),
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
