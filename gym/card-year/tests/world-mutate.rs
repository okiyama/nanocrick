// lane: world-mutate
//! `mutate` on a generated stream, judged by the stream checker. The reference stream is the one whose mutated
//! digest `tests/world-gen.rs` holds. The tests of every edit's exact bytes stand beside the module.

use nc_gym_card::world::{check, generate, mutate, mutation_kinds, MutationRequest, WorldParams, GENERATOR_VERSION};
use std::path::{Path, PathBuf};

/// The column "Breaks" of `world-design.md` §8.3, by kind number.
const BREAKS: [&[u8]; 33] = [
    &[9], &[4, 10], &[9], &[9], &[4], &[9], &[9], &[2], &[2], &[2], &[2], &[12], &[3], &[11], &[11], &[11], &[10],
    &[10], &[11], &[10], &[4], &[5], &[3], &[3], &[3], &[3], &[3], &[3], &[4, 6], &[3], &[11], &[14], &[8],
];

fn fresh(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("world-mutate").join(test);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("old directory");
    }
    dir
}

/// The reference stream of `world-design.md` §3.4 in `dir`.
fn generate_reference(dir: &Path) {
    let start = WorldParams::slice().start_date;
    let params = WorldParams {
        accounts: 24,
        end_date: start + 7,
        settlement_period_s: 14_400,
        approvals_per_account: 64,
        burst_permille: 100,
        cycle_day_min: 5,
        cycle_day_max: 7,
        ..WorldParams::slice()
    };
    let manifest = generate(&params, dir).expect("the reference stream");
    assert_eq!(check(&dir.join("ingress.bin"), &manifest), Ok(Vec::new()), "the base is well formed");
}

/// The properties `check` finds broken after these kinds, once each under mutation seed `seed`.
fn broken_by(base: &Path, dir: &Path, seed: u64, kinds: &[&str]) -> Vec<u8> {
    let request = MutationRequest { seed, kinds: kinds.iter().map(|k| (k.to_string(), 1)).collect() };
    let manifest = mutate(base, dir, &request).expect("mutate");
    let broken = check(&dir.join("ingress.bin"), &manifest).expect("check");
    broken.iter().map(|b| b.property).collect()
}

// @spec NC-GYM-CARD-WORLD-151
#[test]
fn each_kind_alone_breaks_on_a_generated_stream_what_the_design_names() {
    let root = fresh("each-kind");
    let base = root.join("base");
    generate_reference(&base);
    for (kind, named) in mutation_kinds(1).iter().zip(BREAKS) {
        for seed in 1..=8 {
            let broken = broken_by(&base, &root.join(format!("{kind}-{seed}")), seed, &[kind]);
            println!("{kind} {seed}: {broken:?}");
            assert!(named.iter().all(|w| broken.contains(w)), "{kind}, seed {seed}: {broken:?} without {named:?}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-206
#[test]
fn the_mutated_reference_stream_breaks_every_property_a_kind_is_aimed_at() {
    let root = fresh("all-kinds");
    let base = root.join("base");
    generate_reference(&base);
    let broken = broken_by(&base, &root.join("mutated"), 1, mutation_kinds(1));
    println!("all kinds: {broken:?}");
    let mut named = BREAKS.concat();
    named.sort_unstable();
    named.dedup();
    assert!(named.iter().all(|w| broken.contains(w)), "{broken:?} without one of {named:?}");
}

/// The column "Breaks" of `world-design.md` §8.3 for the kinds 34 to 45.
const PAYMENT_BREAKS: [&[u8]; 12] = [
    &[4, 10, 17], &[17], &[17], &[17], &[12], &[11], &[5], &[4, 5], &[4, 5, 8, 18], &[8, 18], &[4, 5, 18], &[9],
];

/// `ingress_sha256` of the parameter set `payments` with every kind of rules version 2 once under mutation
/// seed 1, by generator version. The digest of a version is entered here when `mutate` first makes the stream.
const MUTATED_PAYMENTS: &[(u32, &str)] = &[];

// @spec NC-GYM-CARD-WORLD-151, NC-GYM-CARD-WORLD-289
#[test]
#[ignore = "needs lane world-gen"]
fn each_kind_alone_breaks_on_the_generated_payments_what_the_design_names() {
    let root = fresh("each-kind-of-version-2");
    let base = root.join("base");
    let manifest = generate(&WorldParams::payments(), &base).expect("the payments");
    assert_eq!(check(&base.join("ingress.bin"), &manifest), Ok(Vec::new()), "the base is well formed");
    let breaks = [&BREAKS[..], &PAYMENT_BREAKS[..]].concat();
    assert_eq!(mutation_kinds(2).len(), breaks.len());
    for (kind, named) in mutation_kinds(2).iter().zip(breaks) {
        for seed in 1..=4 {
            let broken = broken_by(&base, &root.join("mutated"), seed, &[kind]);
            std::fs::remove_dir_all(root.join("mutated")).expect("this test's stream");
            assert!(named.iter().all(|w| broken.contains(w)), "{kind}, seed {seed}: {broken:?} without {named:?}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-248
#[test]
#[ignore = "needs lane world-gen"]
fn the_payments_with_every_mutation_of_version_2_once_have_the_digest_held_for_this_generator_version() {
    let root = fresh("payments-digest");
    generate(&WorldParams::payments(), &root.join("base")).expect("the payments");
    let kinds = mutation_kinds(2).iter().map(|k| (k.to_string(), 1)).collect();
    let mutated = mutate(&root.join("base"), &root.join("mutated"), &MutationRequest { seed: 1, kinds }).expect("mutate");
    let digest: String = mutated.ingress_sha256.iter().map(|b| format!("{b:02x}")).collect();
    println!("ingress_sha256 = {digest}");
    let held = MUTATED_PAYMENTS.iter().find(|(version, _)| *version == GENERATOR_VERSION);
    let held = held.expect("a digest is held for the current GENERATOR_VERSION").1;
    assert_eq!(digest, held, "raise GENERATOR_VERSION when the bytes change");
}
