// lane: world-mutate
//! Tests of `mutate` on streams of rules versions 2 to 5, by the same model as version 1's. `super::mutated` tries every
//! base of version 2 at the later versions as well; what version 4 adds is in `holds` and what version 5 adds in `limits`.

use super::*;
use nc_abi::bytemuck;

const REQUESTS: [usize; 6] = [5, 7, 14, 24, 27, 36];
const CLEARINGS: [usize; 3] = [10, 19, 33];
const PAYMENTS: [usize; 9] = [13, 16, 17, 22, 23, 29, 32, 35, 38];

/// The targets of kind `k` in the stream `fixture::paid`, read off its table, each with what it touches.
pub fn targets_of_paid(k: usize) -> Vec<(usize, Vec<usize>)> {
    let alone = |at: &[usize]| at.iter().map(|&t| (t, vec![t])).collect::<Vec<_>>();
    let pairs = |at: &[(usize, usize)]| at.iter().map(|&(a, b)| (a, vec![a, b])).collect::<Vec<_>>();
    match k {
        1 | 13 | 14 | 15 => alone(&[0, 1, 2, 5, 7, 10, 13, 14, 16, 17, 19, 22, 23, 24, 27, 29, 32, 33, 35, 36, 38]),
        // No payment.
        2 | 12 | 22 => alone(&[5, 7, 10, 14, 19, 24, 27, 33, 36]),
        3 | 4 | 16 | 19 | 31 => alone(&REQUESTS),
        // The account's payments between the two are passed over.
        5 => pairs(&[(5, 10), (7, 19), (10, 24), (14, 36), (19, 27), (24, 33)]),
        6 => alone(&[7, 14, 24, 27, 36]),
        7 => alone(&[27]),
        8 | 11 | 23..=28 => [
            (0, 0), (1, 1), (2, 2), (5, 5), (6, 5), (7, 7), (8, 7), (10, 10), (13, 13), (14, 14), (15, 14), (16, 16),
            (17, 17), (19, 19), (22, 22), (23, 23), (24, 24), (25, 24), (27, 27), (28, 27), (29, 29), (32, 32),
            (33, 33), (35, 35), (36, 36), (37, 36), (38, 38),
        ]
        .iter()
        .map(|&(at, message)| (at, vec![message]))
        .collect(),
        9 => alone(&[9, 11, 18, 20, 26, 30, 34, 39]),
        10 | 29 => alone(&[4, 12, 21, 31]),
        17 => pairs(&[(24, 5), (27, 7), (36, 14)]),
        18 => alone(&REQUESTS),
        // Not 36, in the last window.
        20 => alone(&[14, 27]),
        21 => pairs(&[(10, 5), (19, 7), (33, 24)]),
        30 => alone(&[4, 9, 11, 12, 18, 20, 21, 26, 30, 31, 34, 39]),
        32 => alone(&CLEARINGS),
        33 => alone(&[0, 1, 2]),
        34 | 36..=41 | 45 => alone(&PAYMENTS),
        // 16 and 17 share a timestamp, which keeps neither out.
        35 => pairs(&[(13, 16), (16, 17), (17, 23), (22, 29), (23, 38), (29, 35)]),
        42 => pairs(&[(13, 0), (22, 1), (32, 2)]),
        43 => pairs(&[(13, 0), (16, 0), (17, 0), (22, 1), (23, 0), (29, 1), (32, 2), (35, 1), (38, 0)]),
        44 => alone(&[13, 22, 32]),
        _ => unreachable!(),
    }
}

/// As [`targets_of_paid`], for `fixture::paid_with_high_numbers`.
pub fn targets_of_paid_with_high_numbers(k: usize) -> Vec<(usize, Vec<usize>)> {
    let alone = |at: &[usize]| at.iter().map(|&t| (t, vec![t])).collect::<Vec<_>>();
    match k {
        // Not 22 (65,519) and 29 (65,534); 38 has 65,518.
        36 => alone(&[13, 16, 17, 23, 32, 35, 38]),
        // 16 has 65,491 and 17 has 65,492.
        45 => alone(&[13, 16, 32, 35]),
        _ => targets_of_paid(k),
    }
}

/// Applies one of the kinds 34 to 45 to the payment at `t`, by the table of §8.3; `A = 3`.
pub(super) fn edit(k: usize, x: &mut Expected, t: usize, d: &mut Draws) {
    let account = get_u32(&x.base[t], 0) - 1;
    let number = get_u16(&x.base[t], 4);
    let partner = |x: &Expected| (x.of.targets)(k).iter().find(|c| c.0 == t).expect("a target").1[1];
    match k {
        34 => {
            let place = x.next(t, 0xFC) + 1;
            let copy = x.places[t][0];
            x.gaps[place].push(copy);
        }
        35 => {
            let next = partner(x);
            let theirs = get_u16(&x.base[next], 4);
            x.change(t, |r| put_u16(r, 4, theirs));
            x.change(next, |r| put_u16(r, 4, number));
        }
        36 => {
            let v = d.below(16) as u16;
            x.change(t, |r| put_u16(r, 4, number + 1 + v));
        }
        37 => x.change(t, |r| put_u16(r, 4, 65_535)),
        38 => {
            let v = [0, -1, 100_000_000, i64::MAX, i64::MIN][d.below(5) as usize];
            x.change(t, |r| r.primary_value = v);
        }
        39 => {
            let b = other(d.below(2), account);
            x.change(t, |r| r.domain_id = 4 + b);
        }
        40 => {
            let v = [0, x.of.start - 24 * HOUR - 1, x.of.end, u64::MAX][d.below(4) as usize];
            x.change(t, |r| r.timestamp_ns = v);
        }
        41 | 42 | 44 => {
            let place = match k {
                41 => x.next(t, 0xFC) + 1,
                42 => partner(x),
                _ => x.next(0, 0xFF) + 1,
            };
            let leg = x.places[t].remove(0);
            x.gaps[place].push(leg);
        }
        43 => {
            let opening = partner(x);
            x.places[opening].clear();
        }
        45 => {
            for i in 1..=43 {
                let mut r = x.base[t];
                r.primary_value = 99_999_999;
                put_u16(&mut r, 4, number + i);
                x.gaps[t + 1].push((t, sealed(r)));
            }
        }
        _ => unreachable!(),
    }
}

/// The column "Breaks" of `world-design.md` §8.3, by kind number.
pub(super) const BREAKS: [&[u8]; 53] = [
    &[9], &[4, 10], &[9], &[9], &[4], &[9], &[9], &[2], &[2], &[2], &[2], &[12], &[3], &[11], &[11], &[11], &[10],
    &[10], &[11], &[10], &[4], &[5], &[3], &[3], &[3], &[3], &[3], &[3], &[4, 6], &[3], &[11], &[14], &[8],
    &[4, 10, 17], &[17], &[17], &[17], &[12], &[11], &[5], &[4, 5], &[4, 5, 8, 18], &[8, 18], &[4, 5, 18], &[9], &[4, 5, 6, 19],
    &[4, 10, 20], &[4, 10, 20], &[20], &[5], &[3], &[4, 5, 8, 20], &[4, 10],
];

/// Every kind of versions 2 and 3 once.
fn all_kinds() -> Vec<(usize, u32)> {
    (1..=45).map(|k| (k, 1)).collect()
}

/// The records of this stream that the oracle dead-letters, each with its reason.
pub(super) fn rejected_records(base: &Base, records: &[WireRecord]) -> Vec<(WireRecord, u16)> {
    let p = &base.manifest.params;
    let (late_fee_first, late_fee_repeat) = match &p.rules {
        Rules::V3(_, fees) | Rules::V4(_, fees, _) | Rules::V5(_, fees, ..) => (fees.late_fee_first, fees.late_fee_repeat),
        _ => (0, 0),
    };
    let hold_days = if let Rules::V4(.., holds) | Rules::V5(.., holds, _) = &p.rules { holds.hold_days } else { 0 };
    let mut model = nc_gym_card_oracle::Model::new(&nc_gym_card_oracle::Params {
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
    })
    .expect("accepted parameters");
    let mut rejected = Vec::new();
    for r in records {
        let mut bytes = [0; 128];
        bytes.copy_from_slice(bytemuck::bytes_of(r));
        rejected.extend(model.push(&bytes).dead_letter.map(|d| (*r, d.reason)));
    }
    rejected
}

/// The reasons of the oracle's dead letters over this stream.
pub(super) fn dead_letters(base: &Base, records: &[WireRecord]) -> BTreeSet<u16> {
    rejected_records(base, records).iter().map(|r| r.1).collect()
}

#[test]
fn the_oracle_takes_every_record_of_the_hand_built_bases() {
    for base in [paid(), wide_paid(8), wide_paid(1), at_version_3(paid()), at_version_3(wide_paid(8)), at_version_4(paid()), at_version_4(wide_paid(8)), at_version_5(paid()), wide_limited(12)] {
        assert_eq!(dead_letters(&base, &base.records), BTreeSet::new());
        assert!(base.manifest.records.payment >= 9);
    }
}

// @spec NC-GYM-CARD-WORLD-287, NC-GYM-CARD-WORLD-443
#[test]
fn version_1_has_the_first_33_kinds_versions_2_and_3_the_first_45_version_4_46_version_5_all_53_and_no_other_version_any() {
    let added = [
        "payment_repeated",
        "payment_numbers_exchanged",
        "payment_number_ahead",
        "payment_number_unusable",
        "payment_amount_out_of_range",
        "payment_wrong_account",
        "payment_bad_timestamp",
        "payment_after_tick",
        "payment_before_opening",
        "payment_without_opening",
        "payment_before_statement",
        "payment_flood",
    ];
    assert_eq!(mutation_kinds(1).len(), 33);
    assert_eq!((mutation_kinds(1)[0], mutation_kinds(1)[32]), ("duplicate_leg", "drop_opening"));
    assert_eq!(mutation_kinds(2), [mutation_kinds(1), &added[..]].concat());
    assert_eq!(mutation_kinds(3), mutation_kinds(2));
    assert_eq!(mutation_kinds(4), [mutation_kinds(3), &["clearing_after_expiry"]].concat());
    let of_limits = [
        "limit_repeated",
        "limit_changed",
        "limit_out_of_range",
        "limit_bad_timestamp",
        "limit_payload_nonzero",
        "limit_before_opening",
        "request_repeated_after_limit",
    ];
    assert_eq!(mutation_kinds(5), [mutation_kinds(4), &of_limits[..]].concat());
    for version in [0, 6, 7, 261, 258, 259, 260, u32::MAX] {
        assert!(mutation_kinds(version).is_empty(), "version {version}");
    }
}

// @spec NC-GYM-CARD-WORLD-289
#[test]
fn kinds_that_choose_any_message_or_a_data_record_choose_payments_too() {
    for k in [1, 14, 15, 8, 11].into_iter().chain(23..=28) {
        one_application_on(&paid(), k);
    }
}

// @spec NC-GYM-CARD-WORLD-164, NC-GYM-CARD-WORLD-289
#[test]
fn an_unknown_kind_is_0_or_65535_or_6_at_versions_2_to_4_and_7_at_version_5_and_never_the_code_of_a_known_kind() {
    one_application_on(&paid(), 13);
    one_application_on(&at_version_4(paid()), 13);
    one_application_on(&at_version_5(paid()), 13);
    one_application_on(&limited(), 13);
}

// @spec NC-GYM-CARD-WORLD-165, NC-GYM-CARD-WORLD-289
#[test]
fn a_payment_addressed_to_a_wrong_slot_kind_goes_to_any_slot_but_a_ledger_slot() {
    let base = paid();
    let mut slots = BTreeSet::new();
    for seed in 0..3_000 {
        assert!(agrees(&base, seed, &[(14, 1)]));
        let found = apply(&base, &request(seed, &[(14, 1)]));
        let at = found.applied[0].position as usize;
        if PAYMENTS.contains(&at) {
            slots.insert(found.records[at].domain_id);
        }
    }
    assert!(slots.iter().all(|s| !(4..=6).contains(s) && *s < 112), "{slots:?}");
    assert!(slots.contains(&3) && slots.contains(&7), "both neighbours of the LEDGER block are reached: {slots:?}");
}

// @spec NC-GYM-CARD-WORLD-153, NC-GYM-CARD-WORLD-156, NC-GYM-CARD-WORLD-163, NC-GYM-CARD-WORLD-173
#[test]
fn the_kinds_for_requests_and_clearings_leave_payments_alone_and_look_past_them() {
    for k in [2, 5, 12, 22] {
        one_application_on(&paid(), k);
    }
}

// @spec NC-GYM-CARD-WORLD-154, NC-GYM-CARD-WORLD-155, NC-GYM-CARD-WORLD-157, NC-GYM-CARD-WORLD-158, NC-GYM-CARD-WORLD-160, NC-GYM-CARD-WORLD-161, NC-GYM-CARD-WORLD-167, NC-GYM-CARD-WORLD-168, NC-GYM-CARD-WORLD-169, NC-GYM-CARD-WORLD-170, NC-GYM-CARD-WORLD-171, NC-GYM-CARD-WORLD-172, NC-GYM-CARD-WORLD-180, NC-GYM-CARD-WORLD-181, NC-GYM-CARD-WORLD-182, NC-GYM-CARD-WORLD-183, NC-GYM-CARD-WORLD-184
#[test]
fn the_other_kinds_of_version_1_choose_and_edit_at_version_2_as_before() {
    for k in [3, 4, 6, 7, 9, 10, 16, 17, 18, 19, 20, 21, 29, 30, 31, 32, 33] {
        one_application_on(&paid(), k);
    }
}

// @spec NC-GYM-CARD-WORLD-290
#[test]
fn payment_repeated_inserts_a_copy_directly_after_the_next_tick() {
    one_application_on(&paid(), 34);
}

// @spec NC-GYM-CARD-WORLD-291
#[test]
fn payment_numbers_exchanged_takes_the_accounts_next_payment_by_position_whatever_the_timestamps() {
    one_application_on(&paid(), 35);
    one_application_on(&paid_with_high_numbers(), 35);
}

// @spec NC-GYM-CARD-WORLD-292
#[test]
fn payment_number_ahead_jumps_1_to_16_numbers_and_never_past_65534() {
    one_application_on(&paid(), 36);
    one_application_on(&paid_with_high_numbers(), 36);
}

// @spec NC-GYM-CARD-WORLD-293
#[test]
fn payment_number_unusable_sets_65535() {
    one_application_on(&paid(), 37);
}

// @spec NC-GYM-CARD-WORLD-294
#[test]
fn payment_amount_out_of_range_sets_the_drawn_amount() {
    one_application_on(&paid(), 38);
}

// @spec NC-GYM-CARD-WORLD-295
#[test]
fn payment_wrong_account_addresses_another_accounts_ledger_slot_and_keeps_the_payload() {
    one_application_on(&paid(), 39);
}

// @spec NC-GYM-CARD-WORLD-296
#[test]
fn payment_bad_timestamp_stamps_the_payment_outside_the_accepted_range() {
    one_application_on(&paid(), 40);
}

// @spec NC-GYM-CARD-WORLD-297
#[test]
fn payment_after_tick_moves_a_payment_between_the_next_tick_and_a_checkpoint_there() {
    one_application_on(&paid(), 41);
    let base = paid();
    for seed in 0..50 {
        // Two payments that land behind one TICK keep the order of their applications.
        assert!(agrees(&base, seed, &[(41, 9)]));
    }
}

// @spec NC-GYM-CARD-WORLD-298
#[test]
fn payment_before_opening_moves_an_accounts_first_payment_to_directly_before_its_opening() {
    one_application_on(&paid(), 42);
}

// @spec NC-GYM-CARD-WORLD-299
#[test]
fn payment_without_opening_removes_the_opening_of_the_payments_account() {
    one_application_on(&paid(), 43);
}

// @spec NC-GYM-CARD-WORLD-300
#[test]
fn payment_before_statement_moves_an_accounts_first_payment_to_directly_after_the_first_checkpoint() {
    one_application_on(&paid(), 44);
}

// @spec NC-GYM-CARD-WORLD-301
#[test]
fn payment_flood_inserts_43_payments_of_the_greatest_amount_with_the_following_numbers() {
    one_application_on(&paid(), 45);
    one_application_on(&paid_with_high_numbers(), 45);
}

// @spec NC-GYM-CARD-WORLD-302
#[test]
fn with_one_account_no_payment_can_go_to_another_account() {
    let base = wide_paid(1);
    let refused = mutate_records(&base.records, &base.manifest.params, &request(1, &[(39, 1)]));
    assert_eq!(refused.expect_err("no other account").exit, 64);
    for k in (34..=45).filter(|k| *k != 39) {
        apply(&base, &request(1, &[(k, 1)]));
    }
}

// @spec NC-GYM-CARD-WORLD-140, NC-GYM-CARD-WORLD-298, NC-GYM-CARD-WORLD-299
#[test]
fn payment_kinds_touch_the_opening_or_the_other_payment_they_change() {
    let base = paid();
    for seed in 0..100 {
        // One application per account uses up the openings.
        assert!(agrees(&base, seed, &[(43, 3)]));
        assert!(!agrees(&base, seed, &[(43, 4)]));
        assert!(!agrees(&base, seed, &[(33, 3), (43, 1)]));
        assert!(agrees(&base, seed, &[(33, 1), (42, 2)]));
        assert!(!agrees(&base, seed, &[(33, 1), (42, 3)]));
        assert!(!agrees(&base, seed, &[(37, 9), (45, 1)]));
        agrees(&base, seed, &[(35, 3), (37, 4)]);
    }
}

// @spec NC-GYM-CARD-WORLD-133, NC-GYM-CARD-WORLD-137, NC-GYM-CARD-WORLD-138, NC-GYM-CARD-WORLD-139, NC-GYM-CARD-WORLD-142, NC-GYM-CARD-WORLD-231
#[test]
fn requests_of_several_kinds_of_version_2_give_exactly_the_stream_the_design_prescribes() {
    let base = paid();
    let (mut met, mut refused) = (0, 0);
    for seed in 0..3_000u64 {
        // One to six kinds in table order, half of them from 34 on, one to three applications of each.
        let mut pick = SplitMix64::new(seed);
        let mut kinds = BTreeSet::new();
        for _ in 0..1 + pick.next() % 6 {
            let new = pick.next() % 2 == 0;
            kinds.insert(if new { 34 + (pick.next() % 12) as usize } else { 1 + (pick.next() % 33) as usize });
        }
        let kinds: Vec<(usize, u32)> = kinds.into_iter().map(|k| (k, 1 + (pick.next() % 3) as u32)).collect();
        if agrees(&base, seed, &kinds) {
            met += 1;
        } else {
            refused += 1;
        }
    }
    assert!(met > 300 && refused > 300, "{met} requests met, {refused} refused: both sides must be exercised");
}

// @spec NC-GYM-CARD-WORLD-136
#[test]
fn at_version_2_the_order_of_the_requested_kinds_changes_no_byte() {
    let base = wide_paid(8);
    let mut kinds = all_kinds();
    let first = apply(&base, &request(5, &kinds));
    for turn in [1, 34, 20] {
        kinds.rotate_left(turn);
        assert_eq!(apply(&base, &request(5, &kinds)), first);
    }
}

/// `super::touches`, with what the payment kinds touch besides the payment.
fn touches(base: &[WireRecord], kind: &str, at: usize) -> Vec<usize> {
    let slot = get_u32(&base[at], 0);
    let mut touched = match kind {
        // The older helper finds the next message of the account among requests and clearings.
        k if !k.starts_with("payment_") => return super::touches(base, kind, at),
        _ => vec![at],
    };
    match kind {
        "payment_numbers_exchanged" => {
            touched.extend((at + 1..base.len()).find(|&i| base[i].category_code == 5 && get_u32(&base[i], 0) == slot));
        }
        "payment_before_opening" | "payment_without_opening" => {
            touched.extend((0..at).find(|&i| base[i].category_code == 1 && base[i].domain_id == slot));
        }
        _ => {}
    }
    touched
}

// @spec NC-GYM-CARD-WORLD-137, NC-GYM-CARD-WORLD-140, NC-GYM-CARD-WORLD-143, NC-GYM-CARD-WORLD-144, NC-GYM-CARD-WORLD-145
#[test]
fn all_45_kinds_together_touch_no_message_twice_and_spare_the_first_tick_and_the_last_checkpoint() {
    let base = wide_paid(8);
    for seed in 0..100 {
        let found = apply(&base, &request(seed, &all_kinds()));
        let kinds: Vec<&str> = found.applied.iter().map(|a| a.kind.as_str()).collect();
        assert_eq!(kinds, mutation_kinds(2), "one application each, in table order");
        let mut touched = BTreeSet::new();
        for a in &found.applied {
            for message in touches(&base.records, &a.kind, a.position as usize) {
                assert!(touched.insert(message), "seed {seed}: {a:?} touches {message} again");
            }
        }
        let records = &found.records;
        assert_eq!(records.iter().filter(|r| !has_valid_crc(r)).count(), 4, "seed {seed}: kinds 8 to 11 only");
        let at = records.iter().position(|r| *r == base.records[8]).expect("the first TICK is unchanged");
        assert!(records[..at].iter().all(|r| !matches!(r.status_flag, 0xFC | 0xFE | 0xFF)), "seed {seed}");
        assert_eq!(records[records.len() - 2..], base.records[base.records.len() - 2..], "seed {seed}");
    }
}

// @spec NC-GYM-CARD-WORLD-232
#[test]
fn a_version_2_3_or_4_stream_with_all_45_kinds_applied_holds_a_dead_letter_of_each_reason_from_1_to_11() {
    for base in [wide_paid(8), at_version_3(wide_paid(8)), at_version_4(wide_paid(8))] {
        for seed in 0..20 {
            let stream = apply(&base, &request(seed, &all_kinds())).records;
            assert_eq!(dead_letters(&base, &stream), (1..=11).collect::<BTreeSet<u16>>(), "seed {seed}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-146, NC-GYM-CARD-WORLD-149, NC-GYM-CARD-WORLD-150, NC-GYM-CARD-WORLD-394
#[test]
fn a_mutated_version_2_3_or_4_manifest_copies_every_count_of_the_world_and_counts_the_records_anew() {
    for base in [paid(), at_version_3(paid()), at_version_4(paid())] {
        copies_the_worlds_counts(&base);
    }
}

fn copies_the_worlds_counts(base: &Base) {
    let asked = request(1, &[(45, 1)]);
    let records = RecordCounts { total: 42 + 43, payment: 9 + 43, ..base.manifest.records.clone() };
    let stream = MutatedStream { records: Vec::new(), applied: Vec::new(), counts: records.clone() };
    let manifest = mutated_manifest(&base.manifest, &asked, &stream, facts());
    assert_eq!((manifest.world.payments, manifest.world.payments_beyond_range), (9, 2));
    assert_eq!(manifest.world, base.manifest.world);
    assert_eq!((manifest.records, manifest.params), (records.clone(), base.manifest.params.clone()));
    assert_eq!(apply(base, &asked).counts, records);
}

// @spec NC-GYM-CARD-WORLD-288, NC-GYM-CARD-WORLD-134
#[test]
fn a_payment_kind_over_a_version_1_base_is_refused_with_64_after_base_and_target_were_judged() {
    let (dir, base) = with_base("payment-kind-at-version-1");
    let bytes = file_bytes(&base.records);
    let mut foreign = base.manifest.clone();
    foreign.generator_version = 2;
    write_stream(&dir.join("foreign"), &bytes, &foreign);
    write_stream(&dir.join("other"), &bytes, &base.manifest);
    std::fs::create_dir(dir.join("damaged")).expect("directory");
    std::fs::write(dir.join("damaged/ingress.manifest"), "format = 1\n").expect("manifest");
    let of_target = refused(&dir, "base", "other", &request(3, &[(4, 1)]), 64);
    for k in 34..=45 {
        for asked in [request(3, &[(k, 1)]), request(3, &[(4, 1), (k, 1)])] {
            refused(&dir, "base", "target", &asked, 64);
            refused(&dir, "foreign", "target", &asked, 65);
            refused(&dir, "base", "damaged", &asked, 65);
            assert_eq!(refused(&dir, "base", "other", &asked, 64), of_target);
        }
    }
    assert!(!dir.join("target").exists());
}

// @spec NC-GYM-CARD-WORLD-132, NC-GYM-CARD-WORLD-134
#[test]
fn a_base_of_a_rules_version_other_than_1_to_5_is_refused_with_65() {
    let (dir, base) = with_base("rules-versions");
    for version in [0, 6, u32::MAX] {
        let mut manifest = base.manifest.clone();
        manifest.params.rules = Rules::of(version);
        let name = format!("rules-{version}");
        write_stream(&dir.join(&name), &file_bytes(&base.records), &manifest);
        refused(&dir, &name, "target", &request(3, &[(4, 1)]), 65);
    }
}

// @spec NC-GYM-CARD-WORLD-132, NC-GYM-CARD-WORLD-135, NC-GYM-CARD-WORLD-147, NC-GYM-CARD-WORLD-150, NC-GYM-CARD-WORLD-364, NC-GYM-CARD-WORLD-394, NC-GYM-CARD-WORLD-447
#[test]
fn mutate_accepts_a_base_of_rules_version_2_to_5_and_writes_its_stream_and_manifest() {
    for base in [paid(), at_version_3(paid()), at_version_4(paid()), at_version_5(paid())] {
        writes_stream_and_manifest(base);
    }
    // The amounts of the base stand in the text, each in its own line.
    let text = std::fs::read_to_string(scratch_path("version-3").join("target/ingress.manifest")).expect("the manifest");
    assert!(text.contains("\npayment_edge_permille = 100\nlate_fee_first = 2345\nlate_fee_repeat = 1234\nstatements_per_account"), "{text}");
    // So do the term, the share and the count of version 4.
    let text = std::fs::read_to_string(scratch_path("version-4").join("target/ingress.manifest")).expect("the manifest");
    assert!(text.contains("\nlate_fee_repeat = 1234\nhold_days = 2\nuncleared_permille = 333\nstatements_per_account"), "{text}");
    assert!(text.contains("\npayments_beyond_range = 2\napprovals_never_cleared = 5\ningress_bytes"), "{text}");
    // And the five settings and the count of version 5.
    let text = std::fs::read_to_string(scratch_path("version-5").join("target/ingress.manifest")).expect("the manifest");
    let settings = "\nuncleared_permille = 333\nrequest_limit_permille = 321\nrequest_limit_min = 9\nrequest_limit_max = 41\n\
                    request_limit_first_day = 3\nrequest_limit_spread_days = 5\nstatements_per_account";
    assert!(text.contains(settings) && text.contains("\napprovals_never_cleared = 5\nlimits_beyond_range = 4\ningress_bytes"), "{text}");
}

fn writes_stream_and_manifest(base: Base) {
    let dir = scratch(&format!("version-{}", base.manifest.rules_version()));
    write_stream(&dir.join("base"), &file_bytes(&base.records), &base.manifest);
    let before = snapshot(&dir.join("base"));
    let kinds = [(13, 1), (35, 2), (43, 1), (45, 1)];
    let manifest = mutate(&dir.join("base"), &dir.join("target"), &request(3, &kinds)).expect("mutate");
    assert_eq!(snapshot(&dir.join("base")), before);
    let (x, applied) = predict(&base, 3, &kinds).expect("met");
    let bytes = std::fs::read(dir.join("target/ingress.bin")).expect("the stream");
    assert_eq!(bytes, file_bytes(&x.records()));
    let derivation = Derivation::Mutated {
        base_ingress_sha256: base.manifest.ingress_sha256,
        request: request(3, &kinds),
        applied,
    };
    let expected = Manifest {
        records: x.counts(),
        ingress_bytes: bytes.len() as u64,
        ingress_sha256: sha256(&bytes),
        derivation,
        ..base.manifest
    };
    assert_eq!(manifest, expected);
    assert_eq!(Manifest::read(&dir.join("target/ingress.manifest")), Ok(manifest));
}

#[test]
fn a_version_2_base_with_a_payment_of_no_account_or_without_an_opening_is_refused_with_65() {
    let base = paid();
    let mut foreign = base.records.clone();
    put_u32(&mut foreign[22], 0, 4);
    foreign[22] = sealed(foreign[22]);
    let mut unopened = base.records.clone();
    unopened.remove(1);
    for records in [foreign, unopened] {
        let refused = mutate_records(&records, &base.manifest.params, &request(1, &[(4, 1)]));
        assert_eq!(refused.expect_err("no well-formed stream").exit, 65);
    }
}

// @spec NC-GYM-CARD-WORLD-151
#[test]
fn check_reports_the_property_each_kind_of_versions_2_4_and_5_is_said_to_break() {
    let dir = scratch("breaks-version-2");
    let file = dir.join("ingress.bin");
    for base in [wide_paid(1), wide_paid(8)] {
        std::fs::write(&file, file_bytes(&base.records)).expect("stream");
        assert_eq!(check(&file, &base.manifest), Ok(Vec::new()), "the hand-built base is well formed");
    }
    for (base, kinds) in [(paid(), 45), (at_version_4(paid()), 46), (limited(), 53)] {
        breaks_what_the_design_names(&file, &base, kinds);
    }
}

fn breaks_what_the_design_names(file: &Path, base: &Base, kinds: usize) {
    std::fs::write(file, file_bytes(&base.records)).expect("stream");
    assert_eq!(check(file, &base.manifest), Ok(Vec::new()), "the hand-built base is well formed");
    for k in 1..=kinds {
        for seed in 0..40 {
            for count in 1..=2 {
                let asked = request(seed, &[(k, count)]);
                let Ok(stream) = mutate_records(&base.records, &base.manifest.params, &asked) else {
                    // The stream with limits has one payment, and so none whose number can change places with the next.
                    assert!(count > 1 || (base.manifest.rules_version(), k) == (5, 35), "kind {k}");
                    continue;
                };
                let bytes = file_bytes(&stream.records);
                std::fs::write(file, &bytes).expect("stream");
                let facts = FileFacts { bytes: bytes.len() as u64, sha256: sha256(&bytes) };
                let manifest = mutated_manifest(&base.manifest, &asked, &stream, facts);
                let broken: Vec<u8> = check(file, &manifest).expect("check").iter().map(|b| b.property).collect();
                for property in BREAKS[k - 1] {
                    assert!(broken.contains(property), "kind {k}, seed {seed}: W{property} not in {broken:?}");
                }
            }
        }
    }
}

/// The reason for which the rules reject the record a kind damaged, where the kind promises one whatever the
/// draws (`rules-design.md` §3.3, §3.4).
pub(super) fn reason_of(k: usize) -> Option<u16> {
    match k {
        8..=10 => Some(4),
        11..=14 | 16 | 19 | 22 | 37..=40 | 49..=51 => Some(11),
        15 => Some(8),
        23 => Some(3),
        24 => Some(1),
        25 => Some(2),
        26 => Some(5),
        27 => Some(6),
        28 => Some(7),
        29 => Some(9),
        30 => Some(10),
        _ => None,
    }
}

/// Whether `r` is what kind `k` can have made of a record of the message, or of the control record, `target`.
pub(super) fn is_damaged(k: usize, target: &WireRecord, r: &WireRecord) -> bool {
    let is_control = |r: &WireRecord| matches!(r.status_flag, 0xFC | 0xFE | 0xFF);
    match k {
        8..=10 => {
            let pairs = bytemuck::bytes_of(target).iter().zip(bytemuck::bytes_of(r));
            pairs.map(|(a, b)| (a ^ b).count_ones()).sum::<u32>() == 1
        }
        29 | 30 => (r.sequence_id, r.status_flag) == (target.sequence_id, target.status_flag),
        _ => r.sequence_id == target.sequence_id && !is_control(r),
    }
}

// @spec NC-GYM-CARD-WORLD-151, NC-GYM-CARD-WORLD-232, NC-GYM-CARD-WORLD-248
#[test]
fn with_all_kinds_in_one_stream_each_shows_its_property_and_its_reason_at_its_own_record() {
    let dir = scratch("all-kinds-version-2");
    for (base, kinds) in [(wide_paid(8), 45), (at_version_4(wide_paid(8)), 46), (wide_limited(12), 53)] {
        each_kind_shows(&dir.join("ingress.bin"), &base, kinds);
    }
}

fn each_kind_shows(file: &Path, base: &Base, kinds: usize) {
    let mut named = BREAKS[..kinds].concat();
    named.sort_unstable();
    named.dedup();
    for seed in 0..20 {
        let asked = request(seed, &(1..=kinds).map(|k| (k, 1)).collect::<Vec<_>>());
        let stream = apply(base, &asked);
        let bytes = file_bytes(&stream.records);
        std::fs::write(file, &bytes).expect("stream");
        let facts = FileFacts { bytes: bytes.len() as u64, sha256: sha256(&bytes) };
        let manifest = mutated_manifest(&base.manifest, &asked, &stream, facts);
        let broken: Vec<u8> = check(file, &manifest).expect("check").iter().map(|b| b.property).collect();
        assert!(named.iter().all(|w| broken.contains(w)), "seed {seed}: {broken:?} without one of {named:?}");

        let rejected = rejected_records(base, &stream.records);
        for (k, applied) in (1..).zip(&stream.applied) {
            let Some(reason) = reason_of(k) else { continue };
            let target = &base.records[applied.position as usize];
            let found = rejected.iter().any(|(r, why)| *why == reason && is_damaged(k, target, r));
            assert!(found, "seed {seed}: the target of kind {k} is not rejected with reason {reason}");
        }
    }
}
