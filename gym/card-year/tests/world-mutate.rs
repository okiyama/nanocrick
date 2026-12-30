// lane: world-mutate
//! `mutate` on a generated stream, judged by the stream checker. The reference stream is the one whose mutated
//! digest `tests/world-gen.rs` holds. The tests of every edit's exact bytes stand beside the module.

use nc_gym_card::world::{
    check, generate, manifest_for_edited, mutate, mutation_kinds, HoldParams, LateFeeParams, LimitParams, Manifest, MutationRequest,
    RecordCountChoice, Rules, WorldParams, GENERATOR_VERSION,
};
use std::collections::BTreeMap;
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

    assert_eq!(reasons_in(&WorldParams::payments(), &root.join("mutated")), (1..=11).collect::<Vec<u16>>());
}

/// A new oracle for a run over the stream of these parameters.
fn oracle(p: &WorldParams) -> nc_gym_card_oracle::Model {
    let (late_fee_first, late_fee_repeat) = match &p.rules {
        Rules::V3(_, fees) | Rules::V4(_, fees, _) | Rules::V5(_, fees, ..) => (fees.late_fee_first, fees.late_fee_repeat),
        _ => (0, 0),
    };
    let hold_days = if let Rules::V4(.., holds) | Rules::V5(.., holds, _) = &p.rules { holds.hold_days } else { 0 };
    let run = nc_gym_card_oracle::Params {
        accounts: p.accounts,
        start_day: p.start_date,
        days: p.end_date - p.start_date + 1,
        approvals: p.approvals_per_account,
        issuers: p.issuers,
        rules_version: p.rules.version(),
        run_tag: 1,
        late_fee_first,
        late_fee_repeat,
        hold_days,
    };
    nc_gym_card_oracle::Model::new(&run).expect("accepted parameters")
}

fn records_in(dir: &Path) -> Vec<[u8; 128]> {
    std::fs::read(dir.join("ingress.bin")).expect("a stream").as_chunks::<128>().0.to_vec()
}

/// The reasons of the oracle's dead letters over the stream in `dir`, each once and in order.
fn reasons_in(p: &WorldParams, dir: &Path) -> Vec<u16> {
    let mut model = oracle(p);
    let mut reasons: Vec<u16> = records_in(dir).iter().filter_map(|r| model.push(r).dead_letter.map(|d| d.reason)).collect();
    reasons.sort_unstable();
    reasons.dedup();
    reasons
}

/// The set `payments` at version 3 with these late fee amounts.
fn payments_at_3(late_fee_first: u32, late_fee_repeat: u32) -> WorldParams {
    let Rules::V2(payments) = WorldParams::payments().rules else { unreachable!() };
    WorldParams { rules: Rules::V3(payments, LateFeeParams { late_fee_first, late_fee_repeat }), ..WorldParams::payments() }
}

// @spec NC-GYM-CARD-WORLD-151, NC-GYM-CARD-WORLD-232, NC-GYM-CARD-WORLD-364
#[test]
fn every_kind_once_breaks_on_a_version_3_stream_what_the_design_names_and_draws_every_reason() {
    let root = fresh("all-kinds-of-version-3");
    for (name, params) in [("payments", payments_at_3(3_000, 4_100)), ("fees", WorldParams::fees())] {
        let (base, dir) = (root.join(name), root.join(format!("{name}-mutated")));
        generate(&params, &base).expect("the base");
        let broken = broken_by(&base, &dir, 1, mutation_kinds(3));
        let named = [&BREAKS[..], &PAYMENT_BREAKS[..]].concat().concat();
        assert!(named.iter().all(|w| broken.contains(w)), "{name}: {broken:?} without one of {named:?}");
        assert_eq!(reasons_in(&params, &dir), (1..=11).collect::<Vec<u16>>(), "{name}");
        assert_eq!(Manifest::read(&dir.join("ingress.manifest")).expect("the manifest").params, params, "{name}");
    }
}

/// The set `payments` at version 4 with this term and this share never cleared.
fn payments_at_4(hold_days: u32, uncleared_permille: u32) -> WorldParams {
    let Rules::V3(payments, fees) = payments_at_3(3_000, 4_100).rules else { unreachable!() };
    WorldParams { rules: Rules::V4(payments, fees, HoldParams { hold_days, uncleared_permille }), ..WorldParams::payments() }
}

/// The column "Breaks" of `world-design.md` §8.3 for kind 46.
const HOLD_BREAKS: [&[u8]; 1] = [&[4, 5, 6, 19]];

/// `ingress_sha256` of the parameter set `expiry` with every kind of rules version 4 once under mutation seed 1, by
/// generator version. The digest of a version is entered here once
/// `every_kind_once_breaks_on_a_version_4_stream_what_the_design_names_and_draws_every_reason` passes on that stream.
const MUTATED_EXPIRY: &[(u32, &str)] = &[(1, "b4f4161514d74eab569c204356ef72eb973f0961517b74c3896f25d0a1ca5200")];

// @spec NC-GYM-CARD-WORLD-151, NC-GYM-CARD-WORLD-232, NC-GYM-CARD-WORLD-394
#[test]
fn every_kind_once_breaks_on_a_version_4_stream_what_the_design_names_and_draws_every_reason() {
    let root = fresh("all-kinds-of-version-4");
    for (name, params) in [("payments", payments_at_4(5, 100)), ("expiry", WorldParams::expiry())] {
        let (base, dir) = (root.join(name), root.join(format!("{name}-mutated")));
        let of_base = generate(&params, &base).expect("the base");
        assert!(of_base.world.approvals_never_cleared > 0);
        let broken = broken_by(&base, &dir, 1, mutation_kinds(4));
        let named = [&BREAKS[..], &PAYMENT_BREAKS[..], &HOLD_BREAKS[..]].concat().concat();
        assert!(named.iter().all(|w| broken.contains(w)), "{name}: {broken:?} without one of {named:?}");
        assert_eq!(reasons_in(&params, &dir), (1..=11).collect::<Vec<u16>>(), "{name}");
        let written = Manifest::read(&dir.join("ingress.manifest")).expect("the manifest");
        assert_eq!((written.params, written.world), (params, of_base.world), "{name}");
    }
}

// @spec NC-GYM-CARD-WORLD-151, NC-GYM-CARD-WORLD-289
#[test]
fn each_kind_alone_breaks_on_the_set_expiry_what_the_design_names() {
    let root = fresh("each-kind-of-version-4");
    let base = root.join("base");
    generate(&WorldParams::expiry(), &base).expect("the set expiry");
    let breaks = [&BREAKS[..], &PAYMENT_BREAKS[..], &HOLD_BREAKS[..]].concat();
    assert_eq!(mutation_kinds(4).len(), breaks.len());
    for (kind, named) in mutation_kinds(4).iter().zip(breaks) {
        for seed in 1..=4 {
            let broken = broken_by(&base, &root.join("mutated"), seed, &[kind]);
            std::fs::remove_dir_all(root.join("mutated")).expect("this test's stream");
            assert!(named.iter().all(|w| broken.contains(w)), "{kind}, seed {seed}: {broken:?} without {named:?}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-393
#[test]
fn one_request_of_kinds_1_to_45_over_equal_streams_of_versions_3_and_4_gives_one_file() {
    let root = fresh("versions-3-and-4");
    let (three, four) = (root.join("3"), root.join("4"));
    generate(&payments_at_3(3_000, 4_100), &three).expect("the payments at version 3");
    generate(&payments_at_4(5, 0), &four).expect("the payments at version 4");
    assert!(records_in(&three) == records_in(&four), "without a purchase never cleared both versions make one stream");
    let each = mutation_kinds(3).iter().map(|kind| vec![*kind]);
    for (i, kinds) in each.chain([mutation_kinds(3).to_vec()]).enumerate() {
        for seed in 1..=3 {
            let request = MutationRequest { seed, kinds: kinds.iter().map(|k| (k.to_string(), 1)).collect() };
            let made = [&three, &four].map(|base| {
                let dir = root.join(format!("mutated-{i}-{seed}-{}", base.file_name().unwrap().display()));
                mutate(base, &dir, &request).expect("mutate");
                let records = records_in(&dir);
                std::fs::remove_dir_all(&dir).expect("this test's stream");
                records
            });
            assert!(made[0] == made[1], "seed {seed}: {kinds:?}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-404, NC-GYM-CARD-WORLD-390
#[test]
fn one_clearing_after_expiry_on_the_set_expiry_leaves_exactly_one_approval_posted_after_its_end() {
    let root = fresh("after-expiry");
    let (base, params) = (root.join("base"), WorldParams::expiry());
    generate(&params, &base).expect("the set expiry");
    let before = records_in(&base);
    for seed in 0..25 {
        let dir = root.join(format!("{seed}"));
        let request = MutationRequest { seed, kinds: vec![("clearing_after_expiry".to_owned(), 1)] };
        mutate(&base, &dir, &request).expect("mutate");
        let after = records_in(&dir);
        let mut model = oracle(&params);
        for r in &after {
            assert!(model.push(r).dead_letter.is_none(), "seed {seed}");
        }
        // 1 WORLD, 24 AUTH, 24 LEDGER and 72 STATEMENT slots; `state` is byte 48 and `flags` byte 50 of an APPROVAL slot.
        let table = model.slots();
        let flagged: Vec<&[u8]> = table[121 * 64..].as_chunks::<64>().0.iter().map(|s| &s[..]).filter(|s| s[50] & 4 != 0).collect();
        assert_eq!(flagged.len(), 1, "seed {seed}");
        assert_eq!((flagged[0][48], flagged[0][50]), (4, 4), "seed {seed}: it stays EXPIRED");
        assert_ne!(flagged[0][56..60], [0; 4], "seed {seed}: it is posted");
        // One record has moved, to directly behind a TICK at 00:00 UTC, and none has changed.
        let (mut sorted, mut same) = (before.clone(), after.clone());
        sorted.sort_unstable();
        same.sort_unstable();
        assert!(sorted == same, "seed {seed}");
        let from = (0..before.len()).find(|i| before[*i] != after[*i]).expect("the clearing has moved");
        let to = after.iter().position(|r| *r == before[from]).expect("it stands elsewhere");
        assert_eq!((before[from][20], after[to - 1][22], after[to + 1][22]), (4, 0xFC, 0xFF), "seed {seed}");
        assert!(before[from + 1..=to] == after[from..to] && before[to + 1..] == after[to + 1..], "seed {seed}");
    }
}

// @spec NC-GYM-CARD-WORLD-396
#[test]
fn the_set_expiry_with_every_mutation_of_version_4_once_has_the_digest_held_for_this_generator_version() {
    let root = fresh("expiry-digest");
    generate(&WorldParams::expiry(), &root.join("base")).expect("the set expiry");
    let kinds = mutation_kinds(4).iter().map(|k| (k.to_string(), 1)).collect();
    let mutated = mutate(&root.join("base"), &root.join("mutated"), &MutationRequest { seed: 1, kinds }).expect("mutate");
    let digest: String = mutated.ingress_sha256.iter().map(|b| format!("{b:02x}")).collect();
    println!("ingress_sha256 = {digest}, {} records", mutated.records.total);
    let held = MUTATED_EXPIRY.iter().find(|(version, _)| *version == GENERATOR_VERSION);
    let held = held.expect("a digest is held for the current GENERATOR_VERSION").1;
    assert_eq!(digest, held, "raise GENERATOR_VERSION when the bytes change");
}

/// The set `payments` at version 5 with this term, this share never cleared and this share of accounts given a limit of 3
/// to 30 requests, on the days 20 to 39.
fn payments_at_5(hold_days: u32, uncleared_permille: u32, request_limit_permille: u32) -> WorldParams {
    let Rules::V4(payments, fees, holds) = payments_at_4(hold_days, uncleared_permille).rules else { unreachable!() };
    let limits = LimitParams {
        request_limit_permille,
        request_limit_min: 3,
        request_limit_max: 30,
        request_limit_first_day: 20,
        request_limit_spread_days: 20,
    };
    WorldParams { rules: Rules::V5(payments, fees, holds, limits), ..WorldParams::payments() }
}

/// The column "Breaks" of `world-design.md` §8.3 for the kinds 47 to 53.
const LIMIT_BREAKS: [&[u8]; 7] = [&[4, 10, 20], &[4, 10, 20], &[20], &[5], &[3], &[4, 5, 8, 20], &[4, 10]];

/// `ingress_sha256` of the parameter set `limits` with every kind of rules version 5 once under mutation seed 1, by
/// generator version. The digest of a version is entered here once
/// `every_kind_once_breaks_on_a_version_5_stream_what_the_design_names_and_draws_every_reason` passes on that stream.
const MUTATED_LIMITS: &[(u32, &str)] = &[(1, "53f633ce74669f99114aea52ff7226706abd3aa2370488a4f6db6775bfbef6ad")];

fn breaks_of_version_5() -> Vec<&'static [u8]> {
    [&BREAKS[..], &PAYMENT_BREAKS[..], &HOLD_BREAKS[..], &LIMIT_BREAKS[..]].concat()
}

/// A stream of the set `limits` in `dir`, mutated as asked.
fn limits_mutated(base: &Path, dir: &Path, seed: u64, kinds: &[(&str, u32)]) -> (Manifest, Vec<[u8; 128]>) {
    let request = MutationRequest { seed, kinds: kinds.iter().map(|(k, n)| (k.to_string(), *n)).collect() };
    let manifest = mutate(base, dir, &request).expect("mutate");
    let records = records_in(dir);
    std::fs::remove_dir_all(dir).expect("this test's stream");
    (manifest, records)
}

// @spec NC-GYM-CARD-WORLD-151, NC-GYM-CARD-WORLD-232, NC-GYM-CARD-WORLD-447
#[test]
fn every_kind_once_breaks_on_a_version_5_stream_what_the_design_names_and_draws_every_reason() {
    let root = fresh("all-kinds-of-version-5");
    for (name, params) in [("payments", payments_at_5(5, 100, 800)), ("limits", WorldParams::limits())] {
        let (base, dir) = (root.join(name), root.join(format!("{name}-mutated")));
        let of_base = generate(&params, &base).expect("the base");
        assert!(of_base.records.limit_set > 7);
        let broken = broken_by(&base, &dir, 1, mutation_kinds(5));
        assert!(breaks_of_version_5().concat().iter().all(|w| broken.contains(w)), "{name}: {broken:?}");
        assert_eq!(reasons_in(&params, &dir), (1..=11).collect::<Vec<u16>>(), "{name}");
        let written = Manifest::read(&dir.join("ingress.manifest")).expect("the manifest");
        assert_eq!((written.params, written.world), (params, of_base.world), "{name}");
    }
}

// @spec NC-GYM-CARD-WORLD-151, NC-GYM-CARD-WORLD-289, NC-GYM-CARD-WORLD-445
#[test]
fn each_kind_alone_breaks_on_the_set_limits_what_the_design_names() {
    let root = fresh("each-kind-of-version-5");
    let base = root.join("base");
    generate(&WorldParams::limits(), &base).expect("the set limits");
    let breaks = breaks_of_version_5();
    assert_eq!(mutation_kinds(5).len(), breaks.len());
    for (kind, named) in mutation_kinds(5).iter().zip(breaks) {
        for seed in 1..=4 {
            let broken = broken_by(&base, &root.join("mutated"), seed, &[kind]);
            std::fs::remove_dir_all(root.join("mutated")).expect("this test's stream");
            assert!(named.iter().all(|w| broken.contains(w)), "{kind}, seed {seed}: {broken:?} without {named:?}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-446, NC-GYM-CARD-WORLD-164
#[test]
fn one_request_of_kinds_1_to_46_over_equal_streams_of_versions_4_and_5_gives_one_file_but_for_unknown_kind() {
    let root = fresh("versions-4-and-5");
    let (four, five) = (root.join("4"), root.join("5"));
    generate(&payments_at_4(5, 100), &four).expect("the payments at version 4");
    generate(&payments_at_5(5, 100, 0), &five).expect("the payments at version 5");
    assert!(records_in(&four) == records_in(&five), "without a limit both versions make one stream");
    let known: Vec<&str> = mutation_kinds(4).iter().copied().filter(|kind| *kind != "unknown_kind").collect();
    assert_eq!(known.len(), 45);
    let both = |name: &str, seed: u64, kinds: &[&str]| {
        [&four, &five].map(|base| {
            let request = MutationRequest { seed, kinds: kinds.iter().map(|k| (k.to_string(), 1)).collect() };
            let dir = root.join(format!("{name}-{seed}-{}", base.file_name().unwrap().display()));
            mutate(base, &dir, &request).expect("mutate");
            let records = records_in(&dir);
            std::fs::remove_dir_all(&dir).expect("this test's stream");
            records
        })
    };
    for (i, kinds) in known.iter().map(|kind| vec![*kind]).chain([known.clone()]).enumerate() {
        for seed in 1..=3 {
            let made = both(&format!("mutated-{i}"), seed, &kinds);
            assert!(made[0] == made[1], "seed {seed}: {kinds:?}");
        }
    }
    // `unknown_kind` offers one above the highest kind: 6 at version 4 and 7 at version 5, and else the same.
    let mut codes = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let [of_4, of_5] = both("unknown-kind", seed, &["unknown_kind"]);
        let base = records_in(&four);
        let at = (0..base.len()).find(|i| of_4[*i] != base[*i]).expect("a changed record");
        let code = |r: &[u8; 128]| u16::from_le_bytes([r[20], r[21]]);
        codes.insert((code(&of_4[at]), code(&of_5[at])));
        assert!((0..base.len()).all(|i| i == at || (of_4[i] == base[i] && of_5[i] == base[i])), "seed {seed}");
    }
    assert_eq!(codes.into_iter().collect::<Vec<_>>(), [(0, 0), (6, 7), (65_535, 65_535)]);
}

// @spec NC-GYM-CARD-WORLD-463
#[test]
fn a_limit_repeated_or_changed_leaves_every_table_and_the_egress_as_they_were_and_no_dead_letter() {
    let root = fresh("limits-without-effect");
    let (base, params) = (root.join("base"), WorldParams::limits());
    let limits = generate(&params, &base).expect("the set limits").records.limit_set as u32;
    let before = records_in(&base);
    for kind in ["limit_repeated", "limit_changed"] {
        for (seed, count) in [(1, 1), (2, 3), (3, limits)] {
            let (_, after) = limits_mutated(&base, &root.join("mutated"), seed, &[(kind, count)]);
            assert_eq!(after.len(), before.len() + count as usize);
            let (mut of_base, mut of_mutated) = (oracle(&params), oracle(&params));
            // Both up to and with their next CHECKPOINT, side by side.
            let mut rest = after.iter();
            let mut barriers = 0;
            for r in &before {
                let was = of_base.push(r);
                assert!(was.dead_letter.is_none());
                loop {
                    let next = rest.next().expect("the mutated stream is the longer one");
                    let is = of_mutated.push(next);
                    assert!(is.dead_letter.is_none(), "{kind}, seed {seed}");
                    if next == r {
                        assert_eq!(is.egress, was.egress, "{kind}, seed {seed}");
                        break;
                    }
                    assert!(next[20..22] == [6, 0] && !is.egress, "{kind}, seed {seed}: only copies of limits are new, and none is in egress");
                }
                if r[22] == 0xFF {
                    barriers += 1;
                    assert!(of_base.slots() == of_mutated.slots(), "{kind}, seed {seed}: CHECKPOINT {barriers}");
                }
            }
            assert_eq!((barriers, rest.next()), (367, None));
        }
    }
}

// @spec NC-GYM-CARD-WORLD-464
#[test]
fn a_damaged_limit_is_the_one_dead_letter_and_its_account_has_no_limit() {
    let root = fresh("damaged-limits");
    let (base, params) = (root.join("base"), WorldParams::limits());
    generate(&params, &base).expect("the set limits");
    let before = records_in(&base);
    // `request_limit` is bytes 40 and 41 of the AUTH slot 1 + a.
    let limits_of = |table: &[u8]| (1..=24).map(|slot| u16::from_le_bytes([table[slot * 64 + 40], table[slot * 64 + 41]])).collect::<Vec<_>>();
    let mut model = oracle(&params);
    before.iter().for_each(|r| assert!(model.push(r).dead_letter.is_none()));
    let of_base = limits_of(&model.slots());
    for kind in ["limit_out_of_range", "limit_bad_timestamp", "limit_payload_nonzero"] {
        for seed in 0..12 {
            let (_, after) = limits_mutated(&base, &root.join("mutated"), seed, &[(kind, 1)]);
            let changed: Vec<usize> = (0..before.len()).filter(|i| before[*i] != after[*i]).collect();
            assert_eq!((after.len(), changed.len()), (before.len(), 1), "{kind}, seed {seed}");
            let mut model = oracle(&params);
            let dead: Vec<(usize, u16)> = (0..).zip(&after).filter_map(|(i, r)| model.push(r).dead_letter.map(|d| (i, d.reason))).collect();
            assert_eq!(dead, [(changed[0], 11)], "{kind}, seed {seed}");
            let account = u32::from_le_bytes(before[changed[0]][16..20].try_into().unwrap()) as usize - 1;
            let mut expected = of_base.clone();
            assert_ne!(std::mem::take(&mut expected[account]), 0);
            assert_eq!(limits_of(&model.slots()), expected, "{kind}, seed {seed}");
        }
    }
}

/// The stream the proof leaf attacks the count of a limit with: three requests repeated, under mutation seed 1.
// @spec NC-GYM-CARD-WORLD-454
#[test]
fn a_request_from_before_a_limit_that_is_repeated_after_it_is_counted_for_one_of_three_accounts_at_least() {
    let root = fresh("requests-counted-again");
    let (base, params) = (root.join("base"), WorldParams::limits());
    generate(&params, &base).expect("the set limits");
    let (manifest, records) = limits_mutated(&base, &root.join("mutated"), 1, &[("request_repeated_after_limit", 3)]);
    println!("{:?}", manifest.derivation);
    let mut model = oracle(&params);
    // Request numbers by account before its first accepted limit, and the accounts that have one.
    let mut before: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    let mut limited = std::collections::BTreeSet::new();
    let (mut repeated, mut counted) = (Vec::new(), Vec::new());
    for r in &records {
        let slot = u32::from_le_bytes(r[16..20].try_into().unwrap()) as usize;
        let count = |model: &nc_gym_card_oracle::Model| {
            let table = model.slots();
            u16::from_le_bytes([table[slot * 64 + 42], table[slot * 64 + 43]])
        };
        match (r[22], r[20]) {
            (1, 6) => {
                assert!(model.push(r).dead_letter.is_none());
                limited.insert(slot);
            }
            (1, 2) => {
                let number = u32::from_le_bytes(r[68..72].try_into().unwrap());
                let again = limited.contains(&slot) && before.get(&slot).is_some_and(|of| of.contains(&number));
                let was = if again { count(&model) } else { 0 };
                assert!(model.push(r).dead_letter.is_none());
                if again {
                    repeated.push(slot - 1);
                    if count(&model) == was + 1 {
                        counted.push(slot - 1);
                    }
                } else if !limited.contains(&slot) {
                    before.entry(slot).or_default().push(number);
                }
            }
            _ => {
                model.push(r);
            }
        }
    }
    println!("repeated for the accounts {repeated:?}, counted for {counted:?}");
    assert_eq!(repeated.len(), 3);
    assert!(!counted.is_empty(), "no repeated request is counted: {repeated:?}");
}

// @spec NC-GYM-CARD-WORLD-442
#[test]
fn the_set_limits_with_every_mutation_of_version_5_once_has_the_digest_held_for_this_generator_version() {
    let root = fresh("limits-digest");
    generate(&WorldParams::limits(), &root.join("base")).expect("the set limits");
    let kinds = mutation_kinds(5).iter().map(|k| (k.to_string(), 1)).collect();
    let mutated = mutate(&root.join("base"), &root.join("mutated"), &MutationRequest { seed: 1, kinds }).expect("mutate");
    let digest: String = mutated.ingress_sha256.iter().map(|b| format!("{b:02x}")).collect();
    println!("ingress_sha256 = {digest}, {} records", mutated.records.total);
    let held = MUTATED_LIMITS.iter().find(|(version, _)| *version == GENERATOR_VERSION);
    let held = held.expect("a digest is held for the current GENERATOR_VERSION").1;
    assert_eq!(digest, held, "raise GENERATOR_VERSION when the bytes change");
}

// @spec NC-GYM-CARD-WORLD-363
#[test]
fn one_request_over_equal_streams_of_versions_2_and_3_gives_one_file() {
    let root = fresh("versions-2-and-3");
    let (two, three) = (root.join("2"), root.join("3"));
    generate(&WorldParams::payments(), &two).expect("the payments");
    generate(&payments_at_3(0, 0), &three).expect("the payments at version 3");
    assert!(records_in(&two) == records_in(&three), "without a fee both versions make one stream");
    let each_payment_kind = mutation_kinds(3)[33..].iter().map(|kind| vec![*kind]);
    for (i, kinds) in each_payment_kind.chain([mutation_kinds(3).to_vec(), vec!["unknown_kind"], vec!["duplicate_leg"]]).enumerate() {
        for seed in 1..=3 {
            let request = MutationRequest { seed, kinds: kinds.iter().map(|k| (k.to_string(), 1)).collect() };
            let made = [&two, &three].map(|base| {
                let dir = root.join(format!("mutated-{i}-{seed}-{}", base.file_name().unwrap().display()));
                mutate(base, &dir, &request).expect("mutate");
                records_in(&dir)
            });
            assert!(made[0] == made[1], "seed {seed}: {kinds:?}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-367
#[test]
fn payment_numbers_exchanged_leaves_one_accepted_payment_directly_below_the_highest_number_before_it() {
    let root = fresh("overtaken");
    for (name, params) in [("payments", payments_at_3(3_000, 4_100)), ("fees", WorldParams::fees())] {
        let base = root.join(name);
        generate(&params, &base).expect("the base");
        for seed in 0..25 {
            let dir = root.join(format!("{name}-{seed}"));
            let request = MutationRequest { seed, kinds: vec![("payment_numbers_exchanged".to_owned(), 1)] };
            mutate(&base, &dir, &request).expect("mutate");
            let mut model = oracle(&params);
            // By account, the numbers of its accepted payments so far, in stream order.
            let mut accepted: BTreeMap<[u8; 4], Vec<u16>> = BTreeMap::new();
            let mut below = Vec::new();
            for r in records_in(&dir) {
                let dead = model.push(&r).dead_letter.is_some();
                if dead || r[22] != 1 || r[20..22] != [5, 0] {
                    continue;
                }
                let number = u16::from_le_bytes([r[68], r[69]]);
                let before = accepted.entry([r[64], r[65], r[66], r[67]]).or_default();
                if let Some(highest) = before.iter().copied().max().filter(|highest| number < *highest) {
                    below.push((number, highest, before.contains(&number)));
                }
                before.push(number);
            }
            let &[(number, highest, stood)] = &below[..] else { panic!("{name}, seed {seed}: {below:?} is not one payment") };
            assert_eq!((number, stood), (highest - 1, false), "{name}, seed {seed}");
        }
    }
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
