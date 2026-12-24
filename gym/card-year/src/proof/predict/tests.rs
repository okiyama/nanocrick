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

// @spec NC-GYM-CARD-PROOF-052, NC-GYM-CARD-PROOF-053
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

// @spec NC-GYM-CARD-PROOF-052
#[test]
fn a_record_after_the_end_of_the_stream_is_no_barrier_and_no_tick() {
    let stream = [tick(5), checkpoint(1), end(), tick(9), checkpoint(2)];
    let p = predict(&mut FakeModel::new(), &file("ended.bin", &stream.concat())).unwrap();
    assert_eq!(p.ticks, [0]);
    assert_eq!(p.barriers, [Barrier { position: 1, epoch_id: 1 }]);
}

// @spec NC-GYM-CARD-PROOF-053
#[test]
fn an_ingress_that_cannot_be_read_is_an_error_and_not_an_empty_prediction() {
    let path = file("gone.bin", &[]).with_file_name("no-such.bin");
    let e = predict(&mut FakeModel::new(), &path).unwrap_err();
    assert_ne!(e.exit, 0);
}

// @spec NC-GYM-CARD-PROOF-216
#[test]
#[ignore = "needs lanes oracle-intake, oracle-settle, proof-matrix, run-assemble, world-gen, world-params"]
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
