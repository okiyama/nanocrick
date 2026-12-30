// lane: limit
//! VL1 to VL5 (`mid-year-rule-design.md` §7), computed from the table and the records before the barrier, and the two
//! statements of §2 on what version 5 and a limit may not change.

use crate::host::{value, Fate, Host};
use crate::vectors::{all, Vector};
use nanocrick::WireRecord;
use nc_abi::status;
use nc_gym_card::wire::record::reseal;
use nc_gym_card::wire::{Leg, RunConstants, DAY_NS};

#[derive(Default)]
struct Account {
    /// The value of the first accepted `LIMIT_SET`, 0 for none.
    limit: i64,
    /// `(place in the stream, request number)` of the accepted `AUTH_DECIDE` records after it.
    requests: Vec<(usize, i64)>,
    /// `request_limit`, `cycle_requests`, `limit_next` and `cycles_closed` at the last barrier.
    last: [i64; 4],
}

/// What a run gave, record by record, held against its table at every barrier.
pub struct Watched {
    k: RunConstants,
    accounts: Vec<Account>,
    /// Place in the stream, timestamp.
    effective: Vec<(usize, u64)>,
    place: usize,
    pub barriers: u32,
    /// Accounts at barriers with a limit, with a count that a cycle close set back, and approvals of code 5.
    pub seen: [u32; 3],
}

impl Watched {
    pub fn new(k: RunConstants) -> Watched {
        let accounts = (0..k.accounts()).map(|_| Account::default()).collect();
        Watched { k, accounts, effective: Vec::new(), place: 0, barriers: 0, seen: [0; 3] }
    }

    pub fn after(&mut self, host: &Host, r: &WireRecord, fate: Fate) {
        self.place += 1;
        match fate {
            Fate::Tick => {
                let ts = r.timestamp_ns;
                if (self.k.start_ns()..=self.k.end_ns()).contains(&ts) && self.effective.last().is_none_or(|(_, last)| *last < ts) {
                    self.effective.push((self.place, ts));
                }
            }
            Fate::Dropped | Fate::Emitted if r.category_code == 6 => {
                let a = &mut self.accounts[r.domain_id as usize - 1];
                if a.limit == 0 {
                    a.limit = r.primary_value;
                }
            }
            Fate::Dropped | Fate::Emitted if r.category_code == 2 => {
                let first = self.k.approval(r.domain_id - 1, 0);
                let a = &mut self.accounts[r.domain_id as usize - 1];
                if a.limit != 0 {
                    a.requests.push((self.place, i64::from(Leg::read(r).approval_slot - first)));
                }
            }
            Fate::Barrier => {
                self.barriers += 1;
                for a in 0..self.k.accounts() {
                    self.holds(host, a);
                }
            }
            _ => {}
        }
    }

    // @spec NC-GYM-CARD-RULES-LIMIT-043, NC-GYM-CARD-RULES-LIMIT-044, NC-GYM-CARD-RULES-LIMIT-045, NC-GYM-CARD-RULES-LIMIT-046, NC-GYM-CARD-RULES-LIMIT-047
    fn holds(&mut self, host: &Host, a: u32) {
        let k = self.k;
        let auth = |name| host.get(k.auth(a), name);
        let [limit, count, next] = ["request_limit", "cycle_requests", "limit_next"].map(auth);
        if k.rules_version() < 5 {
            assert_eq!([limit, count, next], [0; 3], "account {a} below version 5");
            return;
        }
        let closed = host.get(k.ledger(a), "cycles_closed");
        let what = format!("account {a} at barrier {}: limit {limit}, count {count}, next {next}", self.barriers);

        assert!(limit != 0 || (count, next) == (0, 0), "VL1, {what}");
        assert!(count <= limit && count <= next && next <= auth("window_next"), "VL2, {what}");

        let of_code_5 = |n: i64| assert!(limit != 0 && auth("status") == 1 && n < next, "VL3, request {n}, {what}");
        for n in 0..k.approvals() {
            if host.get(k.approval(a, n), "response") == 5 {
                of_code_5(i64::from(n));
                self.seen[2] += 1;
            }
        }
        for i in (0..16).filter(|i| auth("decision_log") as u64 >> (4 * i) & 0xF == 5) {
            of_code_5(auth("window_base") + i);
        }

        let account = &mut self.accounts[a as usize];
        let [old_limit, old_count, old_next, old_closed] = account.last;
        assert!(old_limit == 0 || old_limit == limit, "VL4, {what}");
        assert!(old_next <= next && (old_closed != closed || old_count <= count), "VL4, {what}");
        account.last = [limit, count, next, closed];

        // The step that closed the account's last cycle.
        let step = if closed == 0 {
            0
        } else {
            let slot = k.statement(a, closed as u32 - 1);
            let day = value(&k, &host.slot(slot), slot, "cut_day") as u64;
            self.effective.iter().find(|(_, ts)| ts / DAY_NS == day).expect("a TICK on the day of the cut").0
        };
        let (mut greatest, mut counting) = (-1, 0);
        let mut before_the_step = 0;
        for &(place, n) in &account.requests {
            if n > greatest {
                greatest = n;
                if place > step {
                    counting += 1;
                } else {
                    before_the_step += 1;
                }
            }
        }
        assert_eq!([limit, count, next], [account.limit, counting.min(account.limit), greatest + 1], "VL5, account {a} at barrier {}", self.barriers);
        self.seen[0] += u32::from(limit != 0);
        self.seen[1] += u32::from(before_the_step > 0);
    }
}

/// The table at every barrier, the outputs, and whether a request got code 5.
fn outcome(k: RunConstants, records: &[WireRecord]) -> (Vec<Vec<u8>>, Host, bool) {
    let mut host = Host::new(k);
    let (mut barriers, mut refused) = (Vec::new(), false);
    for r in records {
        let log = |h: &Host| if r.category_code == 2 && r.status_flag == status::NORMAL && (1..=k.accounts()).contains(&r.domain_id) { h.get(r.domain_id, "decision_log") as u64 } else { 0 };
        let before = log(&host);
        let fate = host.apply(r);
        let given = before ^ log(&host);
        refused |= (0..16).any(|i| given >> (4 * i) & 0xF == 5);
        if fate == Fate::Barrier {
            barriers.push(host.slots().to_vec());
        }
    }
    (barriers, host, refused)
}

/// The table with bytes 40 to 45 of every AUTH slot zero.
fn without_the_limit(k: &RunConstants, table: &[u8]) -> Vec<u8> {
    let mut table = table.to_vec();
    for a in 0..k.accounts() {
        table[k.auth(a) as usize * 64 + 40..][..6].fill(0);
    }
    table
}

fn is_accepted_limit(v: &Vector, r: &WireRecord) -> bool {
    Host::new(v.at(5)).apply(r) == Fate::Dropped && r.category_code == 6
}

// @spec NC-GYM-CARD-RULES-LIMIT-002, NC-GYM-CARD-ENGINE-TICK-037
#[test]
fn without_an_accepted_limit_version_5_leaves_every_barrier_and_output_of_version_4() {
    let (mut barriers, mut refused_limits) = (0, 0);
    for v in all() {
        let records: Vec<_> = v.records.iter().copied().filter(|r| !is_accepted_limit(&v, r)).collect();
        refused_limits += records.iter().filter(|r| r.category_code == 6 && r.status_flag == status::NORMAL).count();
        let ((at_4, four, _), (at_5, five, _)) = (outcome(v.at(4), &records), outcome(v.at(5), &records));
        assert!(at_4 == at_5 && four.slots() == five.slots(), "{}: the table", v.name);
        assert!(four.egress == five.egress && four.dead == five.dead, "{}: the outputs", v.name);
        barriers += at_4.len();
    }
    assert!(barriers > 1_000 && refused_limits > 10, "{barriers} barriers, {refused_limits} limits that are refused");
}

// @spec NC-GYM-CARD-RULES-LIMIT-003
#[test]
fn a_limit_that_refuses_no_request_changes_bytes_40_to_45_of_auth_slots_alone() {
    let (mut compared, mut left_out, mut differ) = (0, 0, 0);
    for v in all() {
        let with: Vec<_> = v
            .records
            .iter()
            .map(|r| {
                let mut r = *r;
                if is_accepted_limit(&v, &r) {
                    r.primary_value = 65_535;
                    reseal(&mut r);
                }
                r
            })
            .collect();
        let without: Vec<_> = with.iter().copied().filter(|r| !is_accepted_limit(&v, r)).collect();
        let k = v.at(5);
        let (at_with, host_with, refused) = outcome(k, &with);
        if refused || with.len() == without.len() {
            left_out += 1;
            continue;
        }
        let (at_without, host_without, _) = outcome(k, &without);
        assert!(host_with.egress == host_without.egress && host_with.dead == host_without.dead, "{}: the outputs", v.name);
        assert_eq!(at_with.len(), at_without.len());
        for (a, b) in at_with.iter().zip(&at_without) {
            assert!(without_the_limit(&k, a) == *b, "{}: a table", v.name);
            differ += u32::from(a != b);
        }
        compared += 1;
    }
    assert!(compared >= 10 && differ >= 100, "{compared} streams compared, {left_out} left out, {differ} tables with a limit");
}
