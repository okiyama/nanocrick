// lane: world-params
//! The refusal of `approvals_per_account` after the pre-pass, tested without a pre-pass: a world whose busiest
//! account needs more slots than the id plan has would take billions of draws to generate.

use super::WorldParams;

fn plan(accounts: u32, approvals: u32) -> WorldParams {
    WorldParams { accounts, approvals_per_account: approvals, ..WorldParams::slice() }
}

fn message(params: &WorldParams, largest: u64) -> String {
    let refusal = params.check_approvals(largest).expect_err("too few approvals are refused");
    assert_eq!(refusal.exit, 64, "{refusal:?}");
    assert!(refusal.message.contains("approvals_per_account"), "{refusal:?}");
    refusal.message
}

// @spec NC-GYM-CARD-WORLD-009
#[test]
#[ignore = "needs lane wire"]
fn approvals_equal_to_the_busiest_account_are_enough_and_one_fewer_are_refused() {
    assert_eq!(plan(10, 60).check_approvals(0), Ok(()));
    assert_eq!(plan(10, 60).check_approvals(59), Ok(()));
    assert_eq!(plan(10, 60).check_approvals(60), Ok(()));
    message(&plan(10, 60), 61);
}

// @spec NC-GYM-CARD-WORLD-010
#[test]
#[ignore = "needs lane wire"]
fn the_refusal_names_the_busiest_accounts_count_up_to_the_last_value_the_bounds_accept() {
    // The largest accepted value of the parameter itself.
    let m = message(&plan(10, 60), 65_535);
    assert!(m.contains("65535") && !m.contains("no accepted value suffices"), "{m}");
    // One statement slot each: 1 + 65,536 * (2 + 1 + 65,532) = 4,294,901,761 slots fit.
    let m = message(&plan(65_536, 60), 65_532);
    assert!(m.contains("65532") && !m.contains("no accepted value suffices"), "{m}");
}

// @spec NC-GYM-CARD-WORLD-011
#[test]
#[ignore = "needs lane wire"]
fn the_refusal_says_that_no_accepted_value_suffices_beyond_either_bound() {
    for (accounts, largest) in [
        (10, 65_536),
        (10, u64::MAX),
        // 1 + 65,536 * (2 + 1 + 65,533) = 2^32 + 1 slots.
        (65_536, 65_533),
        // 1 + 65,537 * (2 + 1 + 65,532) = 2^32 slots, one more than the limit.
        (65_537, 65_532),
    ] {
        let m = message(&plan(accounts, 60), largest);
        assert!(m.contains("no accepted value suffices"), "{accounts} accounts, {largest}: {m}");
    }
}
