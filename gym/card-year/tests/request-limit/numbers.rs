// lane: limit
//! Request numbers on both sides of 32,768 and up to 65,534, the greatest there is. No worked example and no stream of
//! the third model goes that far, so the values here are counted by hand from `mid-year-rule-design.md` §5.2.

use crate::host::{the_engine_agrees, Fate, Host};
use crate::invariants::Watched;
use nanocrick::WireRecord;
use nc_gym_card::wire::record::{account_open, checkpoint, end_of_stream, limit_set, tick};
use nc_gym_card::wire::{response, Leg, RunConstants, RunParams};

const HOUR: u64 = 3_600_000_000_000;

enum Step {
    /// A leg of an account with this request number, and the account's `cycle_requests` and `limit_next` after it.
    Leg(u32, u32, [i64; 2]),
    /// A TICK an hour on, which closes the window.
    Tick,
    Checkpoint,
}
use Step::*;

/// Account 0 has a limit of 7 and account 1 one of 2.
const STEPS: [Step; 23] = [
    Leg(0, 1, [1, 2]),
    Tick,
    Leg(0, 32_766, [2, 32_767]),
    Tick,
    Leg(0, 32_767, [3, 32_768]),
    Leg(0, 32_768, [4, 32_769]),
    // Overtaken, from the other side of 32,768.
    Leg(0, 32_766, [4, 32_769]),
    Leg(0, 32_772, [5, 32_773]),
    Leg(0, 32_770, [5, 32_773]),
    Checkpoint,
    Tick,
    // From 0 by more than 32,768 at once.
    Leg(1, 40_000, [1, 40_001]),
    Leg(1, 1, [1, 40_001]),
    Leg(0, 65_533, [6, 65_534]),
    Checkpoint,
    Tick,
    Leg(0, 65_534, [7, 65_535]),
    Leg(0, 65_534, [7, 65_535]),
    Leg(0, 1, [7, 65_535]),
    Leg(1, 65_000, [2, 65_001]),
    // The limit is used up.
    Leg(1, 65_534, [2, 65_535]),
    Tick,
    Checkpoint,
];

/// The response in the approval slot after the last TICK.
const RESPONSES: [(u32, u32, u8); 13] = [
    (0, 1, response::APPROVED),
    (0, 32_766, response::UNLOGGED),
    (0, 32_767, response::APPROVED),
    (0, 32_768, response::APPROVED),
    (0, 32_769, response::UNLOGGED),
    (0, 32_770, response::DECLINED_LIMIT),
    (0, 32_771, response::UNLOGGED),
    (0, 32_772, response::APPROVED),
    (0, 65_533, response::UNLOGGED),
    (0, 65_534, response::APPROVED),
    (1, 1, response::DECLINED_LIMIT),
    (1, 40_000, response::UNLOGGED),
    (1, 65_534, response::UNLOGGED),
];

fn records(k: &RunConstants) -> Vec<WireRecord> {
    let (mut now, mut ticks, mut epochs) = (k.start_ns(), 0, 0);
    let mut records = Vec::new();
    for (a, limit) in [(0, 7), (1, 2)] {
        records.push(account_open(1 + u64::from(a), now, k.auth(a), 1_000_000, 20));
        records.push(limit_set(3 + u64::from(a), now, k.auth(a), limit));
    }
    for step in &STEPS {
        records.push(match *step {
            Leg(a, n, _) => {
                let sequence_id = 10 + records.len() as u64;
                let (account_slot, approval_slot, issuer) = (k.auth(a), k.approval(a, n), k.issuer_of(a));
                Leg { sequence_id, timestamp_ns: now + 1, amount: 100, account_slot, approval_slot, merchant: 77, mcc: 5_411, issuer }.auth_decide()
            }
            Tick => {
                (now, ticks) = (now + HOUR, ticks + 1);
                tick(ticks, now)
            }
            Checkpoint => {
                epochs += 1;
                checkpoint(epochs, now)
            }
        });
    }
    records.push(end_of_stream(now));
    records
}

// @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024, NC-GYM-CARD-RULES-LIMIT-027
#[test]
fn request_numbers_across_32768_and_up_to_65534_are_compared_as_numbers() {
    let params = RunParams { accounts: 2, start_day: 21_184, days: 31, approvals: 65_535, issuers: 1, rules_version: 5, late_fee_first: 3_000, late_fee_repeat: 4_100, hold_days: 7, run_tag: 9 };
    let k = RunConstants::new(&params).unwrap();
    let records = records(&k);
    let (mut host, mut watched) = (Host::new(k), Watched::new(k));
    let first = records.len() - 1 - STEPS.len();
    for (i, r) in records.iter().enumerate() {
        let fate = host.apply(r);
        assert!(!matches!(fate, Fate::Dead(..)), "record {i}: {fate:?}");
        watched.after(&host, r, fate);
        if let Some(Leg(a, n, want)) = i.checked_sub(first).and_then(|i| STEPS.get(i)) {
            assert_eq!(["cycle_requests", "limit_next"].map(|name| host.get(k.auth(*a), name)), *want, "step {}: request {n} of account {a}", i - first);
        }
    }
    assert_eq!(watched.barriers, 3);
    for (a, n, want) in RESPONSES {
        assert_eq!(host.get(k.approval(a, n), "response"), i64::from(want), "request {n} of account {a}");
    }
    the_engine_agrees("request numbers up to 65,534", &k, &records, &[1, 1, 1, 1]);
}
