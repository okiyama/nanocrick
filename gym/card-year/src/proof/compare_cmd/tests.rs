// lane: proof-compare
use super::*;
use crate::proof::compare::{Difference, SinkName};
use crate::wire::SlotId;

fn good() -> Comparison {
    Comparison { compared: vec![1, 3], not_committed: vec![], sinks_whole: Some(true), ..Comparison::default() }
}

// @spec NC-GYM-CARD-PROOF-224, NC-GYM-CARD-PROOF-223, NC-GYM-CARD-PROOF-476, NC-GYM-CARD-PROOF-560, NC-GYM-CARD-PROOF-564
#[test]
fn every_kind_of_difference_is_a_failed_check_also_beside_an_epoch_that_was_not_committed() {
    for difference in [
        Difference::Slot {
            epoch_id: 3,
            position: 11,
            slot: 1,
            id: SlotId::Auth { account: 0 },
            field: "status",
            bytes: (0, 1),
            engine: 0,
            oracle: 1,
            slots: vec![1],
            addressed: vec![],
            last_tick: None,
        },
        Difference::StateRoot { epoch_id: 3 },
        Difference::EpochLines { epoch_id: 3 },
        Difference::NotABarrier { epoch_id: 3 },
        Difference::Offset { epoch_id: 3, offset: "egress", engine: 1, oracle: 2 },
        Difference::BadImage { epoch_id: 3, detail: "images/epoch-3.img: Magic".into() },
    ] {
        for not_committed in [vec![], vec![7]] {
            let end = command_end(&Comparison { difference: Some(difference.clone()), sinks_whole: None, not_committed, ..good() });
            assert_eq!(end.failed.len(), 1);
            assert!(end.failed[0].contains("epoch 3"), "{end:?}");
        }
    }
    for sink in [SinkName::Egress, SinkName::Dlq] {
        let difference = Difference::Sink { sink, index: 4, engine: vec![], oracle: None, position: None };
        let end = command_end(&Comparison { difference: Some(difference), ..good() });
        assert!(end.failed.len() == 1 && end.failed[0].contains("record 4"), "{end:?}");
    }
    let end = command_end(&Comparison { difference: Some(Difference::BadImage { epoch_id: 3, detail: "images/epoch-3.img: Magic".into() }), ..good() });
    assert!(end.failed[0].contains("images/epoch-3.img"), "{end:?}");
}

// @spec NC-GYM-CARD-PROOF-471
#[test]
fn an_epoch_that_was_not_committed_is_unavailable_and_no_failure() {
    let end = command_end(&Comparison { not_committed: vec![7, 9], ..good() });
    assert!(end.failed.is_empty());
    for id in ["7", "9"] {
        assert!(end.unavailable.iter().any(|u| u.contains(&format!("epoch {id}"))), "{end:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-224
#[test]
fn a_pass_ends_clean_and_a_comparison_of_nothing_does_not() {
    assert_eq!(command_end(&good()), CommandEnd::default());
    for (compared, sinks_whole) in [(vec![], None), (vec![], Some(false)), (vec![], Some(true)), (vec![1], None)] {
        let end = command_end(&Comparison { compared, sinks_whole, ..Comparison::default() });
        assert!(end.failed.is_empty() && !end.unavailable.is_empty(), "{end:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-216
#[test]
fn every_parameter_reaches_the_oracle_under_its_own_name() {
    let params = crate::wire::RunParams { accounts: 2, start_day: 21_184, days: 31, approvals: 4, issuers: 3, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 77 };
    let expected = nc_gym_card_oracle::Params { accounts: 2, start_day: 21_184, days: 31, approvals: 4, issuers: 3, rules_version: 1, run_tag: 77, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0 };
    assert_eq!(crate::proof::predict::oracle_params(&params), expected);
}

// @spec NC-GYM-CARD-PROOF-732
#[test]
fn a_lost_final_state_is_a_failed_check_although_nothing_differs() {
    let end = command_end(&Comparison { lost: Some(3), ..good() });
    assert!(end.failed.len() == 1 && end.failed[0].contains("epoch 3"), "{end:?}");
}

/// The files of the scratch directory that hold an image or part of one.
fn images_in(scratch: &Path) -> Vec<PathBuf> {
    let mut found = vec![];
    for entry in std::fs::read_dir(scratch).into_iter().flatten() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(images_in(&path));
        } else if path.file_name().unwrap().to_str().unwrap().starts_with("sp.") || path.extension().is_some_and(|e| e == "img") {
            found.push(path);
        }
    }
    found
}

/// Looks into the scratch directory each time an image has been handed over.
struct Watched {
    run: RunDir,
    most: usize,
    served: Vec<u64>,
}

impl Subject for Watched {
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError> {
        self.run.ingress()
    }
    fn epochs(&self) -> &Epochs {
        self.run.epochs()
    }
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError> {
        let image = self.run.image(epoch_id)?;
        self.most = self.most.max(images_in(&self.run.dir.join(AGAIN)).len());
        self.served.push(epoch_id);
        Ok(image)
    }
    fn egress(&self) -> Result<Vec<u8>, ProofError> {
        self.run.egress()
    }
    fn dlq(&self) -> Result<Vec<u8>, ProofError> {
        self.run.dlq()
    }
}

// `golden` has 32 barriers, and no image of 30 of them is in the directory.
// @spec NC-GYM-CARD-PROOF-222, NC-GYM-CARD-PROOF-730, NC-GYM-CARD-PROOF-734
#[test]
fn a_run_made_again_for_many_epochs_holds_at_most_two_images_at_any_time() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/proof-compare-bound");
    let _ = std::fs::remove_dir_all(&dir);
    let manifest = crate::proof::fixtures::make(&crate::proof::fixtures::fixture("golden").unwrap(), &dir).unwrap();
    crate::proof::run_cmd::run_directory(&dir, &Options::default(), Default::default()).unwrap();
    let (mut model, constants) = (predict::model(&manifest).unwrap(), run_constants(&manifest).unwrap());
    let mut subject = Watched { run: RunDir::open(&dir, manifest, &EpochSelection::All).unwrap(), most: 0, served: vec![] };
    let c = compare_with(&mut model, &constants, &mut subject, &EpochSelection::All).unwrap();
    assert!(c.passed(), "{c:?}");
    assert_eq!(subject.served, (1..=32).collect::<Vec<u64>>());
    assert!((1..=2).contains(&subject.most), "{} images at once", subject.most);
    drop(subject);
    assert!(!dir.join(AGAIN).exists());
}

// @spec NC-GYM-CARD-PROOF-731
#[test]
fn only_requested_epochs_without_an_image_in_the_directory_are_wanted_of_a_run_made_again() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/proof-compare-missing");
    let _ = std::fs::remove_dir_all(&dir);
    let manifest = crate::proof::fixtures::make(&crate::proof::fixtures::fixture("short").unwrap(), &dir).unwrap();
    crate::proof::run_cmd::run_directory(&dir, &Options::default(), Default::default()).unwrap();
    std::fs::create_dir_all(dir.join("images")).unwrap();
    std::fs::copy(dir.join(files::IMAGE_A), image_path(&dir, 4)).unwrap();
    let missing = |selection: EpochSelection, first| {
        RunDir::open(&dir, manifest.clone(), &selection).unwrap().missing(first).unwrap().into_iter().collect::<Vec<u64>>()
    };
    // The pair holds the epochs 8 and 9.
    assert_eq!(missing(EpochSelection::All, 1), [1, 2, 3, 5, 6, 7]);
    assert_eq!(missing(EpochSelection::Ids(vec![2, 4, 7, 9]), 3), [7]);
    assert_eq!(missing(EpochSelection::Last, 3), [3]);
}
