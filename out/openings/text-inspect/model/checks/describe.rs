// describe DIR R ACCOUNTS START DAYS N PERIOD_S : writes the manifest of the ingress.bin that DIR holds.
use nc_gym_card::world::{manifest_for_edited, Derivation, Manifest, RecordCountChoice, RecordCounts, WorldCounts, WorldParams, GENERATOR_VERSION};
use sha2::{Digest, Sha256};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize| a[i].parse::<u32>().unwrap();
    let mut p = WorldParams::slice();
    p.set_rules_version(n(2)).unwrap();
    p.accounts = n(3); p.start_date = n(4); p.end_date = n(4) + n(5) - 1; p.approvals_per_account = n(6); p.settlement_period_s = n(7);
    let base = Manifest { generator_version: GENERATOR_VERSION, statements_per_account: p.statements_per_account(), slot_count: p.slot_count(), params: p,
        records: RecordCounts::default(), world: WorldCounts::default(), ingress_bytes: 0, ingress_sha256: Sha256::digest([]).into(), derivation: Derivation::None };
    manifest_for_edited(&base, std::path::Path::new(&a[1]), "inspector", RecordCountChoice::File).unwrap();
}
