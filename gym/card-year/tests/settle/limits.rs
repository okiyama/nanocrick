// lane: settle
//! Rules version 5 in the settlement step (`mid-year-rule-design.md` §6): a cycle close sets the count of requests of its
//! account to 0, and nothing else differs from version 4. Every TICK that a test of this binary applies at version 4 is
//! also held against version 5, with bytes `40..48` of the AUTH slots filled (`Run::tick_at_4_and_5`).

use super::index::run_with;
use super::*;
use nc_gym_card::wire::record::{account_open, checkpoint, end_of_stream, limit_set, tick};
use nanocrick::StopReason;

impl Run {
    pub(super) fn at_version_5(self) -> Run {
        self.at_version(5)
    }
    fn limited(&self, a: u32, request_limit: u16, cycle_requests: u16, limit_next: u16) {
        let s = self.auth(a);
        self.set_all(&[(s, "request_limit", request_limit.into()), (s, "cycle_requests", cycle_requests.into()), (s, "limit_next", limit_next.into())]);
    }

    /// Applies the TICK at version 4 and holds more runs against it, in which bytes `40..48` of every AUTH slot are filled:
    /// version 4 leaves them, and version 5 sets `cycle_requests` to 0 where a cycle closed. All else is equal.
    ///
    /// Each account in turn has a count above its limit, a count without a limit and a count below its limit. The first
    /// two come from no stream: the settlement step is not to look at the limit.
    // @spec NC-GYM-CARD-ENGINE-TICK-037, NC-GYM-CARD-ENGINE-TICK-038, NC-GYM-CARD-ENGINE-TICK-036
    pub(super) fn tick_at_4_and_5(&self, timestamp_ns: u64) {
        let closed = |bytes: &[u8]| -> Vec<i128> { (0..self.accounts).map(|a| read(&bytes[self.ledger(a) as usize * 64..][..64], self.field(self.ledger(a), "cycles_closed"))).collect() };
        // `request_limit`, `cycle_requests`, `limit_next` and the two bytes after them.
        const FILLS: [[u16; 4]; 3] = [[3, 0x5152, 0x6162, 0x7172], [0, 7, 9, 1], [0x8182, 2, 65_535, 0]];
        let filled = |mut bytes: Vec<u8>, turn: usize| {
            for a in 0..self.accounts {
                let fill = FILLS[(a as usize + turn) % FILLS.len()].map(u16::to_le_bytes);
                bytes[self.auth(a) as usize * 64 + 40..][..8].copy_from_slice(fill.as_flattened());
            }
            bytes
        };
        let before = self.bytes();
        let step = |r: &Run| catch_unwind(AssertUnwindSafe(|| Settlement::new(r.constants).on_tick(1, timestamp_ns, &r.table)));
        let call = step(self);
        let after = self.bytes();
        let set_back: Vec<Change> = (0..self.accounts).filter(|&a| closed(&before)[a as usize] != closed(&after)[a as usize]).map(|a| (self.auth(a), "cycle_requests", 0)).collect();
        for turn in 0..FILLS.len() {
            let (fourth, fifth) = (self.copy(), self.copy().at_version_5());
            for r in [&fourth, &fifth] {
                r.load(&filled(before.clone(), turn));
                assert_eq!(step(r).is_err(), call.is_err(), "versions 4 and 5 panic at the same tables");
            }
            let want = filled(after.clone(), turn);
            fourth.assert_changed(&want, &[]);
            fifth.assert_changed(&want, &set_back);
        }
        call.unwrap_or_else(|panic| std::panic::resume_unwind(panic));
    }
}

/// Three accounts of January and February with the cycle days 5, 6 and 5. The third is without a limit.
fn three_accounts() -> Run {
    let r = Run::new(3, JAN_1, 60, 8).at_version_5();
    for (a, day) in [(0, 5), (1, 6), (2, 5)] {
        r.open(a, 50_000, day);
    }
    r.limited(0, 9, 7, 12);
    r.limited(1, 3, 3, 65_535);
    r
}

/// What a cycle close writes for an account with nothing on its books, by §6.4, without the count of requests.
fn closing(r: &Run, a: u32, c: u32, closing_day: u32, cut_day: u32, due_day: u32) -> Vec<Change> {
    let s = r.statement(a, c);
    vec![
        (s, "closing_day", closing_day.into()),
        (s, "cut_day", cut_day.into()),
        (s, "due_day", due_day.into()),
        (s, "cycle_index", c.into()),
        (s, "status", 1),
        (r.ledger(a), "cycles_closed", i128::from(c) + 1),
    ]
}

// @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-040, NC-GYM-CARD-ENGINE-TICK-035, NC-GYM-CARD-ENGINE-TICK-036
#[test]
fn a_cycle_close_sets_the_count_of_its_account_to_0_and_leaves_limit_and_next_number() {
    let r = three_accounts();
    // An hourly step, and the midnights around: only the step that closes 5 January closes a cycle of accounts 0 and 2.
    for ts in [at(JAN_1 + 4, 0), at(JAN_1 + 4, 13), at(JAN_1 + 4, 23)] {
        r.settles(ts, &[]);
    }
    let (day, due) = (JAN_1 + 4, date(2028, 1, 28));
    let mut changes = closing(&r, 0, 0, day, day + 1, due);
    changes.extend(closing(&r, 2, 0, day, day + 1, due));
    changes.push((r.auth(0), "cycle_requests", 0));
    r.settles(at(JAN_1 + 5, 0), &changes);
    // Account 1 a day later, late in the day.
    let mut changes = closing(&r, 1, 0, day + 1, day + 2, date(2028, 2, 1));
    changes.push((r.auth(1), "cycle_requests", 0));
    r.settles(at(JAN_1 + 6, 9), &changes);
}

// @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-040, NC-GYM-CARD-ENGINE-TICK-035
#[test]
fn an_account_that_is_not_open_or_has_all_its_statements_keeps_its_count() {
    let r = three_accounts();
    r.set(r.auth(0), "status", 0);
    r.set(r.ledger(2), "cycles_closed", 2);
    r.limited(2, 4, 4, 9);
    r.set(WORLD, "last_settle_ns", at(JAN_1 + 4, 23));
    r.settles(at(JAN_1 + 5, 0), &[]);
    // An ignored TICK on the day after a cycle day.
    r.ignores(at(JAN_1 + 5, 0));
    r.ignores(at(JAN_1 + 4, 0));
}

/// The step after thirty-two days without one.
// @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-ENGINE-TICK-035
#[test]
fn a_step_that_closes_two_cycles_of_an_account_leaves_a_count_of_0() {
    let r = three_accounts();
    r.set(WORLD, "last_settle_ns", at(JAN_1 + 4, 23));
    r.tick(at(date(2028, 2, 6), 0));
    for (a, closed, count) in [(0, 2, 0), (1, 1, 0), (2, 2, 0)] {
        assert_eq!((r.get(r.ledger(a), "cycles_closed"), r.get(r.auth(a), "cycle_requests")), (closed, count), "account {a}");
    }
    assert_eq!((r.get(r.auth(0), "request_limit"), r.get(r.auth(0), "limit_next")), (9, 12));
}

/// Refused with the limit used up: the code goes to the approval, the state follows the record, and no hold does.
// @spec NC-GYM-CARD-RULES-LIMIT-038, NC-GYM-CARD-RULES-LIMIT-013
#[test]
fn a_decision_of_code_5_is_confirmed_as_a_decline_with_its_code() {
    let r = Run::new(1, JAN_1, 31, 4).at_version_5();
    r.open(0, 50_000, 20);
    r.limited(0, 1, 1, 3);
    for (n, code) in [(0, response::APPROVED), (1, response::DECLINED_LIMIT), (2, response::DECLINED_LIMIT)] {
        r.decide(0, n, code, 700);
    }
    r.record(0, 1, 700);
    r.tick(at(JAN_1, 1));
    let read = |r: &Run, n| ["response", "state", "hold"].map(|name| r.get(r.approval(0, n), name));
    assert_eq!([read(&r, 1), read(&r, 2)], [[5, state::DECLINED.into(), 0], [5, 0, 0]]);
    // The record comes a window later, and with it a clearing, which is posted in full.
    r.record(0, 2, 700);
    r.clear(0, 2, 650);
    r.tick(at(JAN_1, 2));
    assert_eq!(read(&r, 2), [5, state::DECLINED.into(), 0]);
    assert_eq!((r.get(r.approval(0, 2), "posted"), r.get(r.ledger(0), "posted_balance")), (650, 650));
    assert_eq!(["request_limit", "cycle_requests", "limit_next"].map(|name| r.get(r.auth(0), name)), [1, 1, 3]);
}

/// The new process reads no record of the account before the step that closes its cycle.
// @spec NC-GYM-CARD-ENGINE-TICK-035, NC-GYM-CARD-ENGINE-OPS-074
#[test]
fn a_resumed_process_sets_back_a_count_that_an_earlier_one_made() {
    let r = Run::new(3, JAN_1, 31, 12).at_version_5();
    let request = |n| Leg {
        sequence_id: 9,
        timestamp_ns: at(JAN_1, 1),
        amount: 100,
        account_slot: r.auth(1),
        approval_slot: r.approval(1, n),
        merchant: 7,
        mcc: 5_411,
        issuer: 2,
    };
    let records = [
        account_open(1, at(JAN_1, 0) - 1, r.auth(1), 90_000, 1),
        limit_set(2, at(JAN_1, 0) - 1, r.auth(1), 2),
        tick(1, at(JAN_1, 1)),
        request(0).auth_decide(),
        request(1).auth_decide(),
        request(2).auth_decide(),
        checkpoint(1, at(JAN_1, 1)),
        tick(2, at(JAN_1, 23)),
        tick(3, at(JAN_1 + 1, 0)),
        checkpoint(2, at(JAN_1 + 1, 0)),
        end_of_stream(at(JAN_1 + 1, 0)),
    ];
    let shapes: [(&[usize], usize, usize); 3] = [(&[4], 4_096, 1_024), (&[2, 2], 3, 2), (&[1, 1, 1, 1], 1, 1)];
    for shape in shapes {
        let sim = SimWorld::new();
        let first = run_with(&r, &sim, &records, vec![1, 2], true, shape, Some(1));
        assert_eq!(first.stop, StopReason::StopAtEpoch(1));
        let resumed = run_with(&r, &sim, &records, vec![2], true, shape, None);
        let fields = |table: &[u8]| ["request_limit", "cycle_requests", "limit_next", "decision_log"].map(|name| read(&table[r.auth(1) as usize * 64..][..64], r.field(r.auth(1), name)));
        // The step at 23:00 is the first of the process and shows what the image held.
        assert_eq!(fields(&resumed.tables[0].1), [2, 2, 3, 0], "{shape:?}");
        assert_eq!(fields(&resumed.tables[1].1), [2, 0, 3, 0], "{shape:?}");
        let whole = run_with(&r, &SimWorld::new(), &records, vec![1, 2], false, shape, None);
        assert!(resumed.tables[..] == whole.tables[1..] && resumed.sinks == whole.sinks, "{shape:?}: the run that was never stopped");
    }
}
