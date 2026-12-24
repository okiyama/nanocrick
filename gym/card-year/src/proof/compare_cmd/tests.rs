// lane: proof-compare
use super::*;
use crate::proof::compare::{Difference, SinkName};
use crate::wire::SlotId;

fn good() -> Comparison {
    Comparison { compared: vec![1, 3], not_committed: vec![], sinks_whole: Some(true), ..Comparison::default() }
}

// @spec NC-GYM-CARD-PROOF-224, NC-GYM-CARD-PROOF-223, NC-GYM-CARD-PROOF-476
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
    let params = crate::wire::RunParams { accounts: 2, start_day: 21_184, days: 31, approvals: 4, issuers: 3, rules_version: 1, run_tag: 77 };
    let expected = nc_gym_card_oracle::Params { accounts: 2, start_day: 21_184, days: 31, approvals: 4, issuers: 3, rules_version: 1, run_tag: 77 };
    assert_eq!(crate::proof::predict::oracle_params(&params), expected);
}
