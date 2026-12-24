// lane: proof-compare
use super::*;
use crate::proof::compare::Difference;

fn good() -> Comparison {
    Comparison { compared: vec![1, 3], not_committed: vec![], sinks_whole: Some(true), trailing_bytes: 0, difference: None }
}

// @spec NC-GYM-CARD-PROOF-224, NC-GYM-CARD-PROOF-223, NC-GYM-CARD-PROOF-476
#[test]
fn every_kind_of_difference_is_a_failed_check_also_beside_an_epoch_that_was_not_committed() {
    for difference in [
        Difference::StateRoot { epoch_id: 3 },
        Difference::BadImage { epoch_id: 3, detail: "images/epoch-3.img: Magic".into() },
    ] {
        for not_committed in [vec![], vec![7]] {
            let end = command_end(&Comparison { difference: Some(difference.clone()), sinks_whole: None, not_committed, ..good() });
            assert_eq!(end.failed.len(), 1);
            assert!(end.failed[0].contains("epoch 3"), "{end:?}");
        }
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
    let end = command_end(&Comparison::default());
    assert!(end.failed.is_empty() && !end.unavailable.is_empty(), "{end:?}");
}
