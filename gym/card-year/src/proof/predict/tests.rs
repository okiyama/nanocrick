// lane: proof-compare
use super::*;
use crate::proof::compare::fakes::*;
use nc_gym_card_oracle::DeadLetter;
use std::path::PathBuf;

fn file(name: &str, bytes: &[u8]) -> PathBuf {
    // CARGO_TARGET_TMPDIR exists for integration tests only; this is the same place below the worktree.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/proof-compare-predict");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

// @spec NC-GYM-CARD-PROOF-217
#[test]
fn a_prediction_lists_barriers_egress_dead_letters_and_ticks_by_ingress_position() {
    let path = file("whole.bin", &stream().concat());
    let p = predict(&mut FakeModel::new(), &path).unwrap();
    let dead = |position, reason, op_index| (position, DeadLetter { reason, op_index });
    assert_eq!(
        p,
        Prediction {
            barriers: vec![
                Barrier { position: 4, epoch_id: 1 },
                Barrier { position: 11, epoch_id: 3 },
                Barrier { position: 17, epoch_id: 7 },
            ],
            egress: vec![1, 6, 12, 14],
            dead_letters: vec![dead(5, 11, 0), dead(13, 9, 0xFF), dead(15, 11, 0)],
            ticks: vec![3, 8, 9, 10, 16],
            records: 19,
        }
    );
}

// @spec NC-GYM-CARD-PROOF-469
#[test]
fn a_prediction_takes_the_complete_records_only() {
    let mut bytes = stream().concat();
    bytes.extend([CHECKPOINT; 127]);
    let mut model = FakeModel::new();
    let p = predict(&mut model, &file("partial.bin", &bytes)).unwrap();
    assert_eq!((p.records, model.pushed, p.barriers.len()), (19, 19, 3));
}

// @spec NC-GYM-CARD-PROOF-217
#[test]
fn a_record_after_the_end_of_the_stream_is_no_barrier_and_no_tick() {
    let stream = [tick(5), checkpoint(1), end(), tick(9), checkpoint(2)];
    let p = predict(&mut FakeModel::new(), &file("ended.bin", &stream.concat())).unwrap();
    assert_eq!(p.ticks, [0]);
    assert_eq!(p.barriers, [Barrier { position: 1, epoch_id: 1 }]);
}

// @spec NC-GYM-CARD-PROOF-217
#[test]
fn an_ingress_that_cannot_be_read_is_an_error_and_not_an_empty_prediction() {
    let path = file("gone.bin", &[]).with_file_name("no-such.bin");
    let e = predict(&mut FakeModel::new(), &path).unwrap_err();
    assert_ne!(e.exit, 0);
}

// @spec NC-GYM-CARD-PROOF-216
#[test]
fn the_model_has_the_parameters_and_the_run_tag_of_the_manifest() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/proof-compare-model");
    let _ = std::fs::remove_dir_all(&dir);
    let manifest = crate::proof::fixtures::make(&crate::proof::fixtures::fixture("short").unwrap(), &dir).unwrap();
    let mut model = model(&manifest).unwrap();
    assert_eq!(PaymentModel::slot_count(&model), manifest.params.slot_count());
    // The first accepted TICK copies the run tag into WORLD.
    for record in std::fs::read(dir.join(crate::run::files::INGRESS)).unwrap().chunks_exact(128) {
        PaymentModel::push(&mut model, record.try_into().unwrap());
        if record[22] == TICK {
            break;
        }
    }
    assert_eq!(PaymentModel::slots(&model)[..8], crate::run::run_tag(&manifest).to_le_bytes());
}

// @spec NC-GYM-CARD-PROOF-206, NC-GYM-CARD-PROOF-216
#[test]
fn the_oracle_is_given_every_parameter_the_rules_version_among_them() {
    for (rules_version, late_fee_first, late_fee_repeat, hold_days) in [(1, 0, 0, 0), (2, 0, 0, 0), (3, 1_234, 567, 0), (4, 1_234, 567, 8), (5, 1_234, 567, 8)] {
        let params = RunParams { accounts: 2, start_day: 21_184, days: 60, approvals: 4, issuers: 3, rules_version, late_fee_first, late_fee_repeat, hold_days, run_tag: 9 };
        assert_eq!(oracle_params(&params), Params { accounts: 2, start_day: 21_184, days: 60, approvals: 4, issuers: 3, rules_version, run_tag: 9, late_fee_first, late_fee_repeat, hold_days });
    }
}

/// The set `expiry`, whose term of three days is not the default. Its parameters are written here, so that a value lost on the
/// way from the manifest does not hide.
// @spec NC-GYM-CARD-PROOF-206, NC-GYM-CARD-PROOF-216, NC-GYM-CARD-PROOF-1234
#[test]
fn the_model_of_a_manifest_of_version_4_ends_holds_by_the_term_of_the_manifest() {
    the_term_of_expiry_reaches_the_model(4);
}

// @spec NC-GYM-CARD-PROOF-206, NC-GYM-CARD-PROOF-216, NC-GYM-CARD-PROOF-1234
#[test]
fn the_model_of_a_manifest_of_version_5_ends_holds_by_the_term_of_the_manifest() {
    the_term_of_expiry_reaches_the_model(5);
}

fn the_term_of_expiry_reaches_the_model(rules_version: u32) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../target/tmp/proof-compare-model-{rules_version}"));
    let _ = std::fs::remove_dir_all(&dir);
    let mut params = crate::world::WorldParams::expiry();
    if let (5, crate::world::Rules::V4(payments, late_fees, holds)) = (rules_version, params.rules.clone()) {
        params.rules = crate::world::Rules::V5(payments, late_fees, holds, crate::world::LimitParams::default());
    }
    let manifest = crate::world::generate(&params, &dir).unwrap();
    assert_eq!(manifest.rules_version(), rules_version);
    let ingress = dir.join(crate::run::files::INGRESS);
    let of = |hold_days| {
        let run_tag = crate::run::run_tag(&manifest);
        Params { accounts: 24, start_day: 21_184, days: 70, approvals: 256, issuers: 4, rules_version, run_tag, late_fee_first: 3_000, late_fee_repeat: 4_100, hold_days }
    };
    let table = |model: &mut nc_gym_card_oracle::Model| {
        predict(model, &ingress).unwrap();
        PaymentModel::slots(model)
    };
    let got = table(&mut model(&manifest).unwrap());
    let [three, seven] = [3, 7].map(|hold_days| table(&mut nc_gym_card_oracle::Model::new(&of(hold_days)).unwrap()));
    assert!(got == three, "the table under a term of three days");
    assert!(got != seven, "a term of seven days gives another table");
}

// @spec NC-GYM-CARD-PROOF-211
#[test]
fn a_prediction_enters_an_accepted_payment_nowhere_and_a_rejected_one_as_a_dead_letter() {
    let case = crate::proof::compare::payments::payment_cases().into_iter().find(|c| c.id == "P1").unwrap();
    let bytes: Vec<u8> = case.stream.records.iter().flat_map(crate::wire::record::to_bytes).copied().collect();
    let path = file("payment.bin", &bytes);
    let paid = case.stream.records.iter().position(|r| r.category_code == 5).unwrap() as u64;
    let at_version = |rules_version| {
        let mut model = nc_gym_card_oracle::Model::new(&Params { accounts: 2, start_day: 21_184, days: 60, approvals: 4, issuers: 4, rules_version, run_tag: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0 }).unwrap();
        predict(&mut model, &path).unwrap()
    };
    let (one, two) = (at_version(1), at_version(2));
    assert_eq!(two.dead_letters, []);
    assert_eq!(one.dead_letters, [(paid, DeadLetter { reason: 11, op_index: 0 })]);
    assert_eq!((one.egress.len(), &one.egress, &one.barriers, &one.ticks), (1, &two.egress, &two.barriers, &two.ticks));
}

// @spec NC-GYM-CARD-PROOF-216
#[test]
fn the_model_of_a_manifest_of_version_2_takes_payments() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/proof-compare-model-2");
    let _ = std::fs::remove_dir_all(&dir);
    let case = crate::proof::compare::payments::payment_cases().into_iter().find(|c| c.id == "P1").unwrap();
    let manifest = case.stream.write(&dir, "p1").unwrap();
    let mut model = model(&manifest).unwrap();
    let p = predict(&mut model, &dir.join(crate::run::files::INGRESS)).unwrap();
    assert_eq!(p.dead_letters, []);
    assert_eq!(PaymentModel::slots(&model)[..8], crate::run::run_tag(&manifest).to_le_bytes());
}
