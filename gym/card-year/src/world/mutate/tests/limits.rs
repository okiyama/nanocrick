// lane: world-mutate
//! Tests of the kinds that only rules version 5 has, 47 to 53, and of what the other kinds make of a limit, by the same
//! model as the other kinds.

use super::payments::{dead_letters, rejected_records, BREAKS};
use super::*;
use crate::world::LimitParams;

const REQUESTS: [usize; 5] = [5, 8, 13, 18, 24];
const CLEARINGS: [usize; 4] = [12, 21, 27, 30];
const LIMITS: [usize; 3] = [7, 10, 32];

/// The targets of kind `k` in the stream `fixture::limited`, read off its table, each with what it touches.
pub fn targets_of_limited(k: usize) -> Vec<(usize, Vec<usize>)> {
    let alone = |at: &[usize]| at.iter().map(|&t| (t, vec![t])).collect::<Vec<_>>();
    let pairs = |at: &[(usize, usize)]| at.iter().map(|&(a, b)| (a, vec![a, b])).collect::<Vec<_>>();
    match k {
        1 | 13 | 14 | 15 => alone(&[0, 1, 2, 5, 7, 8, 10, 12, 13, 17, 18, 21, 24, 27, 30, 32]),
        // No limit.
        2 | 12 | 22 => alone(&[5, 8, 12, 13, 18, 21, 24, 27, 30]),
        3 | 4 | 16 | 18 | 19 | 31 => alone(&REQUESTS),
        // The account's limits between the two are passed over.
        5 => pairs(&[(5, 12), (8, 21), (12, 18), (13, 24), (18, 30), (24, 27)]),
        // Also 8, behind which a limit stands in its window.
        6 => alone(&[8, 13, 18, 24]),
        7 => alone(&[13]),
        8 | 11 | 23..=28 => [
            (0, 0), (1, 1), (2, 2), (5, 5), (6, 5), (7, 7), (8, 8), (9, 8), (10, 10), (12, 12), (13, 13), (14, 13),
            (17, 17), (18, 18), (19, 18), (21, 21), (24, 24), (25, 24), (27, 27), (30, 30), (32, 32),
        ]
        .iter()
        .map(|&(at, message)| (at, vec![message]))
        .collect(),
        9 => alone(&[11, 15, 20, 22, 26, 28, 31, 33]),
        10 | 29 => alone(&[4, 16, 23, 29]),
        17 => pairs(&[(18, 5), (24, 13)]),
        20 => alone(&[24]),
        21 => pairs(&[(12, 5), (21, 8), (27, 13), (30, 18)]),
        30 => alone(&[4, 11, 15, 16, 20, 22, 23, 26, 28, 29, 31, 33]),
        32 => alone(&CLEARINGS),
        33 => alone(&[0, 1, 2]),
        34 | 36..=41 | 44 | 45 => alone(&[17]),
        35 => Vec::new(),
        42 | 43 => pairs(&[(17, 0)]),
        // The three terms that end with TICK 72 h; that of 30 ends with the last TICK.
        46 => alone(&[12, 21, 27]),
        47..=51 => alone(&LIMITS),
        52 => pairs(&[(7, 1), (10, 0), (32, 2)]),
        // Not 7, before which its account has made no request; for 32 the later of two requests.
        53 => pairs(&[(10, 5), (32, 24)]),
        _ => unreachable!(),
    }
}

/// Applies one of the kinds 46 to 53 to the target at `t` of `fixture::limited`, by the table of §8.3.
pub(super) fn edit(k: usize, x: &mut Expected, t: usize, d: &mut Draws) {
    let partner = |x: &Expected| (x.of.targets)(k).iter().find(|c| c.0 == t).expect("a target").1[1];
    match k {
        46 => {
            let leg = x.places[t].remove(0);
            x.gaps[29].push(leg);
        }
        47 => {
            let place = x.next(t, 0xFC) + 1;
            let copy = x.places[t][0];
            x.gaps[place].push(copy);
        }
        48 => {
            let v = 1 + d.below(65_534) as i64;
            let mut copy = x.base[t];
            copy.primary_value = if v < copy.primary_value { v } else { v + 1 };
            let place = x.next(t, 0xFC) + 1;
            x.gaps[place].push((t, sealed(copy)));
        }
        49 => {
            let v = [0, -1, 65_536, i64::MAX, i64::MIN][d.below(5) as usize];
            x.change(t, |r| r.primary_value = v);
        }
        50 => {
            let v = [0, x.of.start - 24 * HOUR - 1, x.of.end, u64::MAX][d.below(4) as usize];
            x.change(t, |r| r.timestamp_ns = v);
        }
        51 => {
            let byte = d.below(64) as usize;
            x.change(t, |r| r.payload[byte] = 1);
        }
        52 => {
            let opening = partner(x);
            let leg = x.places[t].remove(0);
            x.gaps[opening].push(leg);
        }
        53 => {
            let request = partner(x);
            let place = x.next(t, 0xFC) + 1;
            for leg in [request, request + 1] {
                let copy = x.places[leg][0];
                x.gaps[place].push(copy);
            }
        }
        _ => unreachable!(),
    }
}

#[test]
fn the_hand_built_bases_of_version_5_are_well_formed_and_the_oracle_takes_them() {
    for (i, base) in [limited(), limited_from_1_to_65_535(), wide_limited(12)].iter().enumerate() {
        let file = scratch(&format!("limited-{i}")).join("ingress.bin");
        std::fs::write(&file, file_bytes(&base.records)).expect("stream");
        assert_eq!(check(&file, &base.manifest), Ok(Vec::new()), "base {i}");
        assert_eq!(dead_letters(base, &base.records), BTreeSet::new(), "base {i}");
    }
}

// @spec NC-GYM-CARD-WORLD-445, NC-GYM-CARD-WORLD-164
#[test]
fn kinds_that_choose_any_message_or_a_data_record_choose_limits_too() {
    for k in [1, 13, 14, 15, 8, 11].into_iter().chain(23..=28) {
        assert!(LIMITS.iter().all(|at| targets_of_limited(k).iter().any(|t| t.0 == *at)));
        one_application_on(&limited(), k);
    }
}

// @spec NC-GYM-CARD-WORLD-165, NC-GYM-CARD-WORLD-445
#[test]
fn a_limit_addressed_to_a_wrong_slot_kind_goes_to_any_slot_but_an_auth_slot() {
    let base = limited();
    let mut slots = BTreeSet::new();
    for seed in 0..3_000 {
        let found = apply(&base, &request(seed, &[(14, 1)]));
        let at = found.applied[0].position as usize;
        if LIMITS.contains(&at) {
            slots.insert(found.records[at].domain_id);
        }
    }
    assert!(slots.iter().all(|s| !(1..=3).contains(s) && *s < 112), "{slots:?}");
    assert!(slots.contains(&0) && slots.contains(&4), "both neighbours of the AUTH block are reached: {slots:?}");
}

// @spec NC-GYM-CARD-WORLD-153, NC-GYM-CARD-WORLD-156, NC-GYM-CARD-WORLD-157, NC-GYM-CARD-WORLD-163, NC-GYM-CARD-WORLD-173
#[test]
fn every_other_kind_of_the_lower_versions_leaves_limits_alone_and_looks_past_them() {
    for k in (1..=46).filter(|k| ![1, 13, 14, 15, 8, 11, 35].contains(k) && !(23..=28).contains(k)) {
        assert!(LIMITS.iter().all(|at| targets_of_limited(k).iter().all(|t| !t.1.contains(at))));
        one_application_on(&limited(), k);
    }
    assert_eq!(mutated(&limited(), &request(1, &[(35, 1)])).expect_err("the account pays once").exit, 64);
}

// @spec NC-GYM-CARD-WORLD-448, NC-GYM-CARD-WORLD-455
#[test]
fn limit_repeated_inserts_a_copy_directly_after_the_next_tick() {
    one_application_on(&limited(), 47);
}

// @spec NC-GYM-CARD-WORLD-449, NC-GYM-CARD-WORLD-455
#[test]
fn limit_changed_inserts_a_copy_with_any_other_amount_directly_after_the_next_tick() {
    one_application_on(&limited(), 48);
    let base = limited_from_1_to_65_535();
    let mut amounts: Vec<BTreeSet<i64>> = vec![BTreeSet::new(); 3];
    for seed in 0..2_000 {
        assert!(agrees(&base, seed, &[(48, 1)]));
        let found = apply(&base, &request(seed, &[(48, 1)]));
        let at = found.applied[0].position as usize;
        let copy = found.records.iter().zip(&base.records).find(|(found, base)| found != base).expect("a copy").0;
        assert_eq!((copy.category_code, copy.domain_id), (6, base.records[at].domain_id));
        amounts[LIMITS.iter().position(|limit| *limit == at).unwrap()].insert(copy.primary_value);
    }
    for (seen, own) in amounts.iter().zip([1, 30_000, 65_535]) {
        assert!(seen.iter().all(|v| (1..=65_535).contains(v) && *v != own), "{own}");
        assert!(own == 1 || seen.iter().any(|v| *v < own), "{own}: an amount below it");
        assert!(own == 65_535 || seen.iter().any(|v| *v > own), "{own}: an amount above it");
    }
}

/// The amount beside the limit's own, which a draw over all 65,534 values meets once in as many seeds.
// @spec NC-GYM-CARD-WORLD-449
#[test]
fn limit_changed_steps_over_the_limits_own_amount() {
    let base = limited_from_1_to_65_535();
    let of = |v: u64, at: usize| (0..).find(|seed| {
        let mut d = Draws::new(*seed, 48, 0);
        LIMITS[d.below(3) as usize] == at && d.below(65_534) == v
    });
    // The limit at 10 is 30,000: the draw 29,998 gives 29,999 and the draw 29,999 gives 30,001.
    for (at, v, amount) in [(10, 29_998, 29_999), (10, 29_999, 30_001), (7, 0, 2), (32, 65_533, 65_534)] {
        let seed = of(v, at).unwrap();
        let found = apply(&base, &request(seed, &[(48, 1)]));
        assert_eq!(found.applied[0].position as usize, at);
        assert!(found.records.iter().any(|r| r.category_code == 6 && r.primary_value == amount), "seed {seed}: {amount}");
        assert!(agrees(&base, seed, &[(48, 1)]));
    }
}

// @spec NC-GYM-CARD-WORLD-450, NC-GYM-CARD-WORLD-455
#[test]
fn limit_out_of_range_gives_the_limit_one_of_five_amounts_that_no_limit_can_have() {
    one_application_on(&limited(), 49);
}

// @spec NC-GYM-CARD-WORLD-451, NC-GYM-CARD-WORLD-455
#[test]
fn limit_bad_timestamp_gives_the_limit_one_of_four_times_outside_the_range() {
    one_application_on(&limited(), 50);
}

// @spec NC-GYM-CARD-WORLD-452, NC-GYM-CARD-WORLD-455
#[test]
fn limit_payload_nonzero_sets_one_payload_byte_to_1() {
    one_application_on(&limited(), 51);
    let base = limited();
    let bytes: BTreeSet<usize> = (0..2_000).flat_map(|seed| {
        let found = apply(&base, &request(seed, &[(51, 1)]));
        let payload = found.records[found.applied[0].position as usize].payload;
        (0..64).filter(move |i| payload[*i] == 1).collect::<Vec<_>>()
    }).collect();
    assert_eq!(bytes.len(), 64, "every byte is reached");
}

// @spec NC-GYM-CARD-WORLD-453, NC-GYM-CARD-WORLD-455
#[test]
fn limit_before_opening_moves_the_limit_unchanged_to_directly_before_its_accounts_opening() {
    one_application_on(&limited(), 52);
}

// @spec NC-GYM-CARD-WORLD-454, NC-GYM-CARD-WORLD-455
#[test]
fn request_repeated_after_limit_copies_the_accounts_last_request_before_the_limit_behind_the_next_tick_after_it() {
    one_application_on(&limited(), 53);
}

// @spec NC-GYM-CARD-WORLD-454, NC-GYM-CARD-WORLD-455, NC-GYM-CARD-WORLD-144
#[test]
fn a_limit_kind_touches_its_limit_and_two_of_them_the_opening_or_the_request_as_well() {
    let base = limited();
    for seed in 0..60 {
        for k in 47..=52 {
            assert!(agrees(&base, seed, &[(k, 3)]), "kind {k}");
            assert!(!agrees(&base, seed, &[(k, 4)]), "kind {k}: a fourth limit");
        }
        assert!(agrees(&base, seed, &[(53, 2)]));
        assert!(!agrees(&base, seed, &[(53, 3)]));
        // Limits taken by one kind are gone for the next.
        assert!(agrees(&base, seed, &[(47, 1), (48, 1), (51, 1)]));
        assert!(!agrees(&base, seed, &[(47, 2), (50, 2)]));
        // The openings and the requests are gone, and so is what needs them. The limits themselves are not.
        assert!(!agrees(&base, seed, &[(33, 3), (52, 1)]));
        assert!(!agrees(&base, seed, &[(3, 5), (53, 1)]));
        assert!(agrees(&base, seed, &[(3, 5), (33, 3), (47, 3)]));
        assert!(agrees(&base, seed, &[(4, 5), (52, 3)]));
        assert!(!agrees(&base, seed, &[(33, 1), (52, 3)]));
    }
}

// @spec NC-GYM-CARD-WORLD-142, NC-GYM-CARD-WORLD-138
#[test]
fn what_limit_kinds_insert_behind_one_tick_stands_in_the_order_of_the_applications() {
    let base = limited();
    let mut met = 0;
    for seed in 0..100 {
        assert!(agrees(&base, seed, &[(2, 2), (47, 1), (48, 1)]));
        // Kinds 13 and 14 can take the limits that kind 53 needs.
        met += u32::from(agrees(&base, seed, &[(13, 1), (14, 1), (47, 1), (53, 1)]));
        assert!(agrees(&base, seed, &[(29, 1), (46, 2), (49, 1), (50, 1), (51, 1)]));
    }
    assert!((50..100).contains(&met), "{met}");
}

// @spec NC-GYM-CARD-WORLD-131, NC-GYM-CARD-WORLD-134
#[test]
fn a_finished_target_that_differs_in_one_limit_setting_alone_is_refused_with_64() {
    let dir = scratch("target-of-other-limits");
    let base = limited();
    write_stream(&dir.join("base"), &file_bytes(&base.records), &base.manifest);
    let asked = request(3, &[(47, 1)]);
    let made = mutate(&dir.join("base"), &dir.join("target"), &asked).expect("mutate");
    assert_eq!(mutate(&dir.join("base"), &dir.join("target"), &asked), Ok(made.clone()), "the requested one is kept");
    let edits: [(&str, fn(&mut LimitParams)); 5] = [
        ("request_limit_permille", |limits| limits.request_limit_permille += 1),
        ("request_limit_min", |limits| limits.request_limit_min += 1),
        ("request_limit_max", |limits| limits.request_limit_max += 1),
        ("request_limit_first_day", |limits| limits.request_limit_first_day += 1),
        ("request_limit_spread_days", |limits| limits.request_limit_spread_days += 1),
    ];
    for (name, edit) in edits {
        let mut other = made.clone();
        let Rules::V5(.., limits) = &mut other.params.rules else { unreachable!() };
        edit(limits);
        std::fs::write(dir.join("target/ingress.manifest"), other.to_bytes()).expect("manifest");
        assert_eq!(Manifest::read(&dir.join("target/ingress.manifest")), Ok(other), "the reader accepts it");
        let e = refused(&dir, "base", "target", &asked, 64);
        assert!(e.message.contains(dir.join("target").to_str().expect("UTF-8")), "{name}: {e}");
    }
}

// @spec NC-GYM-CARD-WORLD-447, NC-GYM-CARD-WORLD-435
#[test]
fn a_mutated_manifest_of_version_5_counts_the_limits_of_the_base_and_the_copies() {
    let dir = scratch("limit-counts");
    let base = limited();
    write_stream(&dir.join("base"), &file_bytes(&base.records), &base.manifest);
    // A limit whose kind another one replaces is still counted under the kind of its base record.
    let asked = request(5, &[(1, 1), (47, 1), (48, 1)]);
    let made = mutate(&dir.join("base"), &dir.join("target"), &asked).expect("mutate");
    assert_eq!(made.records.limit_set, predict(&base, 5, &[(1, 1), (47, 1), (48, 1)]).expect("met").0.counts().limit_set);
    assert!(made.records.limit_set >= 5);
    assert_eq!((&made.params, &made.world), (&base.manifest.params, &base.manifest.world));
    assert_eq!(made.world.limits_beyond_range, 4);
}

/// The properties that `check` finds broken after this request, and the reasons of the oracle's dead letters.
fn outcome(base: &Base, file: &Path, asked: &MutationRequest) -> (Vec<u8>, Vec<(WireRecord, u16)>, MutatedStream) {
    let stream = apply(base, asked);
    let bytes = file_bytes(&stream.records);
    std::fs::write(file, &bytes).expect("stream");
    let manifest = mutated_manifest(&base.manifest, asked, &stream, FileFacts { bytes: bytes.len() as u64, sha256: sha256(&bytes) });
    let broken = check(file, &manifest).expect("check").iter().map(|b| b.property).collect();
    let rejected = rejected_records(base, &stream.records);
    (broken, rejected, stream)
}

// @spec NC-GYM-CARD-WORLD-151
#[test]
fn each_limit_kind_breaks_what_the_design_names_and_the_rules_reject_the_damaged_limit_alone() {
    let base = limited();
    let file = scratch("limit-breaks").join("ingress.bin");
    for k in 47..=53 {
        for seed in 0..40 {
            let (broken, rejected, stream) = outcome(&base, &file, &request(seed, &[(k, 1)]));
            assert!(BREAKS[k - 1].iter().all(|w| broken.contains(w)), "kind {k}, seed {seed}: {broken:?}");
            let at = stream.applied[0].position as usize;
            let reasons: Vec<(u32, u16)> = rejected.iter().map(|(r, why)| (r.domain_id, *why)).collect();
            let expected = if (49..=51).contains(&k) { vec![(base.records[at].domain_id, 11)] } else { Vec::new() };
            assert_eq!(reasons, expected, "kind {k}, seed {seed}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-444, NC-GYM-CARD-WORLD-134
#[test]
fn a_limit_kind_over_a_base_of_a_lower_version_is_refused_with_64_after_base_and_target_were_judged() {
    for base in [small(), paid(), at_version_3(paid()), at_version_4(paid())] {
        let dir = scratch(&format!("limit-kinds-at-version-{}", base.manifest.rules_version()));
        let bytes = file_bytes(&base.records);
        write_stream(&dir.join("base"), &bytes, &base.manifest);
        write_stream(&dir.join("other"), &bytes, &base.manifest);
        let mut foreign = base.manifest.clone();
        foreign.generator_version = 2;
        write_stream(&dir.join("foreign"), &bytes, &foreign);
        std::fs::create_dir(dir.join("damaged")).expect("directory");
        std::fs::write(dir.join("damaged/ingress.manifest"), "format = 1\n").expect("manifest");
        let of_target = refused(&dir, "base", "other", &request(3, &[(4, 1)]), 64);
        for k in 47..=53 {
            for asked in [request(3, &[(k, 1)]), request(3, &[(4, 1), (k, 1)])] {
                refused(&dir, "base", "target", &asked, 64);
                refused(&dir, "foreign", "target", &asked, 65);
                refused(&dir, "base", "damaged", &asked, 65);
                assert_eq!(refused(&dir, "base", "other", &asked, 64), of_target);
            }
        }
        assert!(!dir.join("target").exists());
    }
}

// @spec NC-GYM-CARD-WORLD-132
#[test]
fn a_version_5_base_with_a_limit_of_no_account_or_without_an_opening_is_refused_with_65() {
    let base = limited();
    let mut foreign = base.records.clone();
    foreign[10].domain_id = 4;
    foreign[10] = sealed(foreign[10]);
    let mut unopened = base.records.clone();
    unopened.remove(1);
    for records in [foreign, unopened] {
        let refused = mutate_records(&records, &base.manifest.params, &request(1, &[(4, 1)]));
        assert_eq!(refused.expect_err("no well-formed stream").exit, 65);
    }
}
