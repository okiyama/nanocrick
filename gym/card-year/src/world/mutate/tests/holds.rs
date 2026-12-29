// lane: world-mutate
//! Tests of the kind that only rules version 4 has, `clearing_after_expiry`, by the same model as the other kinds.

use super::payments::{dead_letters, BREAKS};
use super::*;
use crate::world::{HoldParams, LateFeeParams};

/// The targets of kind `k` in the stream `fixture::expiring`, for the kinds these tests combine, read off its table.
pub fn targets_of_expiring(k: usize) -> Vec<(usize, Vec<usize>)> {
    let alone = |at: &[usize]| at.iter().map(|&t| (t, vec![t])).collect::<Vec<_>>();
    let pairs = |at: &[(usize, usize)]| at.iter().map(|&(a, b)| (a, vec![a, b])).collect::<Vec<_>>();
    match k {
        2 => alone(&[5, 8, 12, 16, 19, 21, 22, 25, 30, 32, 34, 37]),
        3 => alone(&[5, 8, 16, 19, 25, 30]),
        10 | 29 => alone(&[4, 11, 15, 24, 29, 36]),
        21 => pairs(&[(12, 5), (21, 16), (22, 8), (32, 25), (34, 19), (37, 30)]),
        32 => alone(&[12, 21, 22, 32, 34, 37]),
        // Not 32, whose term ends with the last TICK, and not 37, whose term ends beyond the range.
        46 => alone(&[12, 21, 22, 34]),
        _ => unreachable!("the targets of kind {k} are not listed"),
    }
}

/// Moves the clearing at `t` of `fixture::expiring` or, at version 4, of `fixture::paid` behind the TICK its table names.
pub(super) fn edit(x: &mut Expected, t: usize) {
    let tick = match t {
        12 | 22 => 23,
        21 | 34 => 35,
        // `paid`: requests of the window that TICK 12 h ends, so with two days the first midnight from 60 h on.
        10 | 19 => 30,
        _ => unreachable!("no target"),
    };
    assert_eq!((x.base[tick].status_flag, x.base[tick + 1].status_flag), (0xFC, 0xFF));
    let leg = x.places[t].remove(0);
    x.gaps[tick + 1].push(leg);
}

/// `fixture::expiring` with another term, whose targets the tests name themselves.
fn with_term(hold_days: u32) -> Base {
    let mut base = expiring();
    let Rules::V4(.., holds) = &mut base.manifest.params.rules else { unreachable!() };
    holds.hold_days = hold_days;
    base
}

#[test]
fn the_hand_built_base_of_version_4_is_well_formed_and_the_oracle_takes_it() {
    let base = expiring();
    let file = scratch("expiring").join("ingress.bin");
    std::fs::write(&file, file_bytes(&base.records)).expect("stream");
    assert_eq!(check(&file, &base.manifest), Ok(Vec::new()));
    assert_eq!(dead_letters(&base, &base.records), BTreeSet::new());
}

// @spec NC-GYM-CARD-WORLD-390, NC-GYM-CARD-WORLD-391
#[test]
fn clearing_after_expiry_moves_a_clearing_unchanged_between_the_tick_that_ends_its_term_and_the_checkpoint() {
    one_application_on(&expiring(), 46);
    let base = expiring();
    for seed in 0..50 {
        // Two that land behind one TICK keep the order of their applications, and a fifth has no target.
        assert!(agrees(&base, seed, &[(46, 4)]));
        assert!(!agrees(&base, seed, &[(46, 5)]));
    }
}

// @spec NC-GYM-CARD-WORLD-391
#[test]
fn the_targets_of_clearing_after_expiry_follow_the_term_of_the_manifest() {
    // With 3 days the terms of 12 and 22 end at 96 h, with 4 days at 120 h, and the others with the last TICK or beyond it.
    for (hold_days, tick) in [(3, 28), (4, 35)] {
        let base = with_term(hold_days);
        let mut reached = BTreeSet::new();
        for seed in 0..40 {
            let found = apply(&base, &request(seed, &[(46, 1)]));
            let at = found.applied[0].position as usize;
            reached.insert(at);
            let mut expected = base.records.clone();
            let clearing = expected.remove(at);
            // Behind the TICK, which has moved up by the one record taken out before it.
            expected.insert(tick, clearing);
            assert_same_records(&found.records, &expected, &format!("{hold_days} days, seed {seed}"));
        }
        assert_eq!(reached.into_iter().collect::<Vec<_>>(), [12, 22], "{hold_days} days");
        assert_eq!(mutated(&base, &request(1, &[(46, 3)])).expect_err("two targets").exit, 64);
    }
    // With 5 days both end with the last TICK, with more beyond it.
    for hold_days in [5, 6, 3_660] {
        assert_eq!(mutated(&with_term(hold_days), &request(1, &[(46, 1)])).expect_err("no target").exit, 64, "{hold_days} days");
    }
}

/// `mutate` reads its base's manifest, so only a caller inside the crate can come with such a term.
#[test]
fn a_base_with_a_term_that_no_manifest_can_state_is_refused() {
    for hold_days in [0, 3_661] {
        let e = mutated(&with_term(hold_days), &request(1, &[(46, 1)])).expect_err("no such term");
        assert!(e.exit == 65 && e.message.contains("HOLD_DAYS"), "{hold_days} days: {e}");
    }
}

// @spec NC-GYM-CARD-WORLD-390, NC-GYM-CARD-WORLD-391, NC-GYM-CARD-WORLD-231
#[test]
fn clearing_after_expiry_touches_the_clearing_alone() {
    let base = expiring();
    for seed in 0..50 {
        // Every request has lost a leg, and still each of the four clearings can move.
        assert!(agrees(&base, seed, &[(3, 6), (46, 4)]));
        // A clearing that another application touched cannot.
        assert!(!agrees(&base, seed, &[(32, 6), (46, 1)]));
        assert!(agrees(&base, seed, &[(29, 3), (46, 2)]));
        assert!(agrees(&base, seed, &[(2, 2), (21, 1), (46, 1)]));
    }
    // At version 4 the stream of the other tests has the kind as well.
    let mut paid = at_version_4(paid());
    paid.targets = |k| if k == 46 { vec![(10, vec![10]), (19, vec![19])] } else { payments::targets_of_paid(k) };
    one_application_on(&paid, 46);
    for seed in 0..50 {
        assert!(agrees(&paid, seed, &[(29, 2), (34, 2), (41, 2), (46, 2)]));
    }
}

// @spec NC-GYM-CARD-WORLD-138
#[test]
fn clearing_after_expiry_draws_its_targets_under_its_number_46() {
    let base = expiring();
    let clearings = [12u64, 21, 22, 34];
    for seed in 0..100 {
        let first = clearings[Draws::new(seed, 46, 0).below(4) as usize];
        let left: Vec<u64> = clearings.into_iter().filter(|at| *at != first).collect();
        let second = left[Draws::new(seed, 46, 1).below(3) as usize];
        let found = apply(&base, &request(seed, &[(46, 2)]));
        assert_eq!([found.applied[0].position, found.applied[1].position], [first, second], "seed {seed}");
    }
}

// @spec NC-GYM-CARD-WORLD-131, NC-GYM-CARD-WORLD-134
#[test]
fn a_finished_target_that_differs_in_one_setting_of_versions_3_and_4_alone_is_refused_with_64() {
    let dir = scratch("target-of-another-term");
    let base = expiring();
    write_stream(&dir.join("base"), &file_bytes(&base.records), &base.manifest);
    let asked = request(3, &[(46, 1)]);
    let made = mutate(&dir.join("base"), &dir.join("target"), &asked).expect("mutate");
    assert_eq!(mutate(&dir.join("base"), &dir.join("target"), &asked), Ok(made.clone()), "the requested one is kept");
    let edits: [(&str, fn(&mut LateFeeParams, &mut HoldParams)); 4] = [
        ("hold_days", |_, holds| holds.hold_days += 1),
        ("uncleared_permille", |_, holds| holds.uncleared_permille += 1),
        ("late_fee_first", |fees, _| fees.late_fee_first += 1),
        ("late_fee_repeat", |fees, _| fees.late_fee_repeat += 1),
    ];
    for (name, edit) in edits {
        let mut other = made.clone();
        let Rules::V4(_, fees, holds) = &mut other.params.rules else { unreachable!() };
        edit(fees, holds);
        std::fs::write(dir.join("target/ingress.manifest"), other.to_bytes()).expect("manifest");
        assert_eq!(Manifest::read(&dir.join("target/ingress.manifest")), Ok(other), "the reader accepts it");
        let e = refused(&dir, "base", "target", &asked, 64);
        assert!(e.message.contains(dir.join("target").to_str().expect("UTF-8")), "{name}: {e}");
    }
}

// @spec NC-GYM-CARD-WORLD-151, NC-GYM-CARD-WORLD-388, NC-GYM-CARD-WORLD-389
#[test]
fn clearing_after_expiry_breaks_what_the_design_names_and_nothing_else() {
    let base = expiring();
    let file = scratch("after-expiry-breaks").join("ingress.bin");
    for seed in 0..40 {
        for count in 1..=4 {
            let asked = request(seed, &[(46, count)]);
            let stream = apply(&base, &asked);
            let bytes = file_bytes(&stream.records);
            std::fs::write(&file, &bytes).expect("stream");
            let manifest = mutated_manifest(&base.manifest, &asked, &stream, FileFacts { bytes: bytes.len() as u64, sha256: sha256(&bytes) });
            let broken: Vec<u8> = check(&file, &manifest).expect("check").iter().map(|b| b.property).collect();
            // No message stands between 22 or 34 and its TICK. The other two pass one, so the message numbers no longer rise.
            let passes = stream.applied.iter().any(|a| [12, 21].contains(&a.position));
            let expected: &[u8] = if passes { &[4, 5, 6, 10, 19] } else { &[4, 5, 6, 19] };
            assert_eq!(broken, expected, "seed {seed}, count {count}");
            assert!(BREAKS[45].iter().all(|w| broken.contains(w)));
            assert_eq!(dead_letters(&base, &stream.records), BTreeSet::new(), "the rules accept every record");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-392, NC-GYM-CARD-WORLD-134
#[test]
fn clearing_after_expiry_over_a_base_of_a_lower_version_is_refused_with_64_after_base_and_target_were_judged() {
    for base in [small(), paid(), at_version_3(paid())] {
        let dir = scratch(&format!("kind-46-at-version-{}", base.manifest.rules_version()));
        let bytes = file_bytes(&base.records);
        write_stream(&dir.join("base"), &bytes, &base.manifest);
        write_stream(&dir.join("other"), &bytes, &base.manifest);
        let mut foreign = base.manifest.clone();
        foreign.generator_version = 2;
        write_stream(&dir.join("foreign"), &bytes, &foreign);
        std::fs::create_dir(dir.join("damaged")).expect("directory");
        std::fs::write(dir.join("damaged/ingress.manifest"), "format = 1\n").expect("manifest");
        let of_target = refused(&dir, "base", "other", &request(3, &[(4, 1)]), 64);
        for asked in [request(3, &[(46, 1)]), request(3, &[(4, 1), (46, 1)])] {
            refused(&dir, "base", "target", &asked, 64);
            refused(&dir, "foreign", "target", &asked, 65);
            refused(&dir, "base", "damaged", &asked, 65);
            assert_eq!(refused(&dir, "base", "other", &asked, 64), of_target);
        }
        assert!(!dir.join("target").exists());
    }
}
