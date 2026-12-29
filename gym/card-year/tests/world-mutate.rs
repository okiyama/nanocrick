// lane: world-mutate
//! `mutate` on a generated stream, judged by the stream checker. The reference stream is the one whose mutated
//! digest `tests/world-gen.rs` holds. The tests of every edit's exact bytes stand beside the module.

use nc_gym_card::world::{
    check, generate, manifest_for_edited, mutate, mutation_kinds, MutationRequest, RecordCountChoice, WorldParams,
    GENERATOR_VERSION,
};
use std::io::Write;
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
/// seed 1, by generator version. The digest of a version is entered here once
/// `the_mutated_payments_break_every_property_a_kind_is_aimed_at` passes on that stream.
const MUTATED_PAYMENTS: &[(u32, &str)] = &[(1, "1d2d9f158079c623b01fa3522500b70df68682a2169f7a0ec61f604780d76d66")];

// @spec NC-GYM-CARD-WORLD-151, NC-GYM-CARD-WORLD-289
#[test]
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

// @spec NC-GYM-CARD-WORLD-151, NC-GYM-CARD-WORLD-232, NC-GYM-CARD-WORLD-248
#[test]
fn the_mutated_payments_break_every_property_a_kind_is_aimed_at() {
    let root = fresh("all-kinds-of-version-2");
    let base = root.join("base");
    generate(&WorldParams::payments(), &base).expect("the payments");
    let broken = broken_by(&base, &root.join("mutated"), 1, mutation_kinds(2));
    let named = [&BREAKS[..], &PAYMENT_BREAKS[..]].concat().concat();
    assert!(named.iter().all(|w| broken.contains(w)), "{broken:?} without one of {named:?}");

    let p = WorldParams::payments();
    let mut model = nc_gym_card_oracle::Model::new(&nc_gym_card_oracle::Params {
        accounts: p.accounts,
        start_day: p.start_date,
        days: p.end_date - p.start_date + 1,
        approvals: p.approvals_per_account,
        issuers: p.issuers,
        rules_version: 2,
        run_tag: 1,
        late_fee_first: 0,
        late_fee_repeat: 0,
    })
    .expect("accepted parameters");
    let stream = std::fs::read(root.join("mutated/ingress.bin")).expect("the mutated stream");
    let mut reasons: Vec<u16> =
        stream.as_chunks::<128>().0.iter().filter_map(|r| model.push(r).dead_letter.map(|d| d.reason)).collect();
    reasons.sort_unstable();
    reasons.dedup();
    assert_eq!(reasons, (1..=11).collect::<Vec<u16>>());
}

// @spec NC-GYM-CARD-WORLD-248
#[test]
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

/// Makes `path` a stream that is replaced while it is read: who opens it first reads `first` to its end, and by
/// then the name stands for a file that holds `second`. The first is a pipe, so its reader has it open before
/// the exchange, and it does not see the end of the bytes before the exchange is done.
fn replaced_while_read(path: &Path, first: &[u8], second: &[u8]) {
    std::fs::remove_file(path).expect("the stream that stood there");
    let made = std::process::Command::new("mkfifo").arg(path).status().expect("mkfifo");
    assert!(made.success(), "mkfifo {}", path.display());
    let next = path.with_extension("next");
    std::fs::write(&next, second).expect("the second stream");
    let (path, first) = (path.to_path_buf(), first.to_vec());
    std::thread::spawn(move || {
        // Opening a pipe for writing waits for its reader.
        let mut pipe = std::fs::OpenOptions::new().write(true).open(&path).expect("the pipe");
        std::fs::rename(&next, &path).expect("the exchange");
        pipe.write_all(&first).expect("the reader takes every byte");
    });
}

/// The reference stream in `root/base`, its bytes, and those of a stream of the same length that differs in every record.
fn two_streams(root: &Path) -> (PathBuf, Vec<u8>, Vec<u8>) {
    let base = root.join("base");
    generate_reference(&base);
    let first = std::fs::read(base.join("ingress.bin")).expect("the base stream");
    // Another `domain_id`: `mutate` finds messages by their payload, so it would edit this stream as readily.
    let second = first.chunks(128).flat_map(|r| [&r[..16], &[7; 4], &r[20..]].concat()).collect();
    (base, first, second)
}

// @spec NC-GYM-CARD-WORLD-320
#[test]
fn a_base_stream_replaced_after_mutate_opened_it_changes_nothing_in_what_mutate_writes() {
    let root = fresh("replaced-base");
    let (base, first, second) = two_streams(&root);
    let request = MutationRequest { seed: 3, kinds: vec![("swap_legs".to_string(), 2), ("control_nonzero".to_string(), 1)] };
    let expected = mutate(&base, &root.join("expected"), &request).expect("mutate");
    replaced_while_read(&base.join("ingress.bin"), &first, &second);
    let found = mutate(&base, &root.join("found"), &request).expect("the bytes that were read match the manifest");
    let stream = |dir: &str| std::fs::read(root.join(dir).join("ingress.bin")).expect("a mutated stream");
    assert!(stream("found") == stream("expected"), "the mutated bytes are not those that were hashed");
    assert_eq!(found, expected);
}

// @spec NC-GYM-CARD-WORLD-320
#[test]
fn an_edited_stream_replaced_after_it_was_opened_is_described_by_the_bytes_that_were_read() {
    let root = fresh("replaced-edited");
    let (dir, first, _) = two_streams(&root);
    let base = nc_gym_card::world::Manifest::read(&dir.join("ingress.manifest")).expect("the base manifest");
    let expected = manifest_for_edited(&base, &dir, "same", RecordCountChoice::File).expect("described");
    replaced_while_read(&dir.join("ingress.bin"), &first, &first[..3 * 128]);
    let found = manifest_for_edited(&base, &dir, "same", RecordCountChoice::File).expect("described");
    assert_eq!(found.records, expected.records, "the counts are not those of the bytes that were hashed");
    assert_eq!(found, expected);
}
