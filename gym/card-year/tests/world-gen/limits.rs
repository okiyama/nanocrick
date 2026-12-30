// lane: world-gen
//! Rules version 5 in the generator (`world-design.md` §2.7, §4.7): what the request limits change in a stream and what
//! they do not, the set `limits` with the values held for it, and the *limit floor*: every situation of a limit that a
//! table made from this set has to hold, read from the oracle's table by the offsets of `rules-design.md` §4.

use super::*;
use std::sync::OnceLock;

const DAY_NS: u64 = 86_400_000_000_000;
/// 2028-07-01, 2028-08-01.
const JULY: std::ops::Range<u64> = (JAN_1 as u64 + 182) * DAY_NS..(JAN_1 as u64 + 213) * DAY_NS;

fn made(name: &str, p: &WorldParams) -> (Vec<Rec>, Manifest) {
    let dir = fresh(name);
    let manifest = generate(p, &dir).unwrap();
    (read(&dir), manifest)
}

/// `p` at another rules version, by the setter that a caller uses.
fn at(p: &WorldParams, version: u32) -> WorldParams {
    let mut p = p.clone();
    p.set_rules_version(version).unwrap();
    p
}

/// The set `payments` at version 5: a limit of 1 to 9 requests for every account, on the days 20 to 39.
fn busy_and_limited() -> WorldParams {
    at_5(&at_4(&payments(), 7, 10), limit_settings(1_000, (1, 9), 20, 20))
}

// @spec NC-GYM-CARD-WORLD-421
#[test]
fn with_a_limit_for_no_account_versions_4_and_5_give_one_file() {
    for (name, p) in [("expiry", expiry()), ("payments", at_4(&payments(), 5, 100))] {
        let (file, four) = made(&format!("no-limit-{name}-4"), &p);
        for (i, set) in [limit_settings(0, (1, 1), 0, 1), limit_settings(0, (10, 40), 14, 14)].into_iter().enumerate() {
            let five = at_5(&p, set);
            assert_eq!(at(&five, 4), p);
            let (other, manifest) = made(&format!("no-limit-{name}-5-{i}"), &five);
            assert!(other == file, "{name}: version 5 changes the file");
            assert_eq!((&manifest.records, &manifest.world), (&four.records, &four.world));
            assert_ne!(manifest.identity(), four.identity());
        }
    }
}

// @spec NC-GYM-CARD-WORLD-419, NC-GYM-CARD-WORLD-420
#[test]
fn before_its_first_limit_a_version_5_file_is_that_of_version_4_and_every_purchase_is_attempted_as_there() {
    /// Account, time, merchant, amount and approval slot of every request.
    fn attempts(file: &[Rec]) -> Vec<(u32, u64, u64, i64, u64)> {
        of_kind(file, (REQUEST, 2)).iter().map(|r| (r.domain(), r.at_ns(), r.int(72, 4), r.value(), r.int(68, 4))).collect()
    }
    for (name, five) in [("limits", limits()), ("payments", busy_and_limited())] {
        let (file, manifest) = made(&format!("prefix-{name}-5"), &five);
        let (before, four) = made(&format!("prefix-{name}-4"), &at(&five, 4));
        let first = file.iter().position(|r| r.kind().0 == LIMIT).expect("a limit");
        assert!(first > 1_000 && file.len() > first + 1_000, "{name}: {first}");
        assert!(file[..first] == before[..first], "{name}");
        assert!(file[first] != before[first], "{name}");
        assert_eq!(attempts(&file), attempts(&before), "{name}");
        // The limits decline requests, and what is declined is not cleared.
        assert!(manifest.world.requests_expected_declined > four.world.requests_expected_declined + 100, "{name}");
        assert!(manifest.world.clearings < four.world.clearings, "{name}");
    }
}

// ---- the set `limits`

/// `ingress_sha256` and stream identity of the set `limits`, by generator version (`world-design.md` §3.4).
const LIMITS_STREAM: &[(u32, &str, &str)] = &[(
    1,
    "09e71b758550ade4e348a5b7874e45c25383f33392806e00420f5efea64d1556",
    "2a22d35db7eeca92510dcdebcac6cf375b29d5ef5411f0475440d21277b0a66b",
)];

/// The stream of the set `limits`, made once for the tests of this file.
fn limits_stream() -> &'static (Manifest, Vec<Rec>, PathBuf) {
    static STREAM: OnceLock<(Manifest, Vec<Rec>, PathBuf)> = OnceLock::new();
    STREAM.get_or_init(|| {
        let dir = fresh("limits");
        let manifest = generate(&WorldParams::limits(), &dir).unwrap();
        (manifest, read(&dir), dir)
    })
}

/// A new oracle for a run over the set `limits` at rules version 4 or 5. The numbers are written here, so that a generator
/// that loses one does not hide it.
fn oracle_of(rules_version: u32) -> nc_gym_card_oracle::Model {
    nc_gym_card_oracle::Model::new(&nc_gym_card_oracle::Params {
        accounts: 24,
        start_day: JAN_1,
        days: 366,
        approvals: 256,
        issuers: 4,
        rules_version,
        run_tag: 1,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
    })
    .unwrap()
}

// @spec NC-GYM-CARD-WORLD-441, NC-GYM-CARD-WORLD-387, NC-GYM-CARD-WORLD-349, NC-GYM-CARD-WORLD-106
#[test]
fn the_set_limits_has_the_digest_and_the_identity_held_for_this_generator_version() {
    let p = limits();
    assert_eq!(p, WorldParams::limits());
    let (manifest, file, dir) = limits_stream();
    // The values pin bytes; that these are the right ones is shown by the second telling under the answers of an oracle
    // whose parameters are written in this file.
    let mut oracle = oracle_of(5);
    let (mut approved, mut bills) = (BTreeSet::new(), BTreeMap::new());
    for (i, r) in file.iter().enumerate() {
        let answer = oracle.push(&r.0);
        assert!(answer.dead_letter.is_none(), "record {i}");
        if r.kind() == (REQUEST, 2) && answer.egress {
            let account = r.domain() - 1;
            approved.insert((account, r.int(68, 4) as u32 - approval(&p, account, 0)));
        }
        if r.kind().0 == TICK {
            for (a, s) in (0..24).filter_map(|a| oracle.last_statement(a).map(|s| (a, s))) {
                bills.insert((a, s.closing_day), Bill { closing: s.closing_day, due: s.due_day, balance: s.new_balance, minimum: s.minimum_due });
            }
        }
    }
    let (events, beyond) = events_with(&p, &|a, n| approved.contains(&(a, n)), &|a, closing| bills[&(a, closing)]);
    assert!(file.iter().map(|r| r.0).eq(records(&p, &events)), "the file is not the expected stream");
    let world = &manifest.world;
    assert_eq!((world.requests_expected_approved, [world.clearings_beyond_range, world.payments_beyond_range]), (approved.len() as u64, beyond));
    assert_eq!((manifest.records.limit_set, world.limits_beyond_range), (of_kind(file, (LIMIT, 6)).len() as u64, 0));
    assert_eq!(check(&dir.join("ingress.bin"), manifest), Ok(Vec::new()));
    let got = (hex(&manifest.ingress_sha256), hex(&manifest.identity()));
    println!("ingress_sha256 = {}, identity = {}, {:?}, {world:?}", got.0, got.1, manifest.records);
    let held = LIMITS_STREAM.iter().find(|(version, ..)| *version == GENERATOR_VERSION).expect("values are held for the current GENERATOR_VERSION");
    assert_eq!((got.0.as_str(), got.1.as_str()), (held.1, held.2), "raise GENERATOR_VERSION when the bytes change");
}

// ---- the limit floor

const OPENED: u8 = 1;
const CLEARED: u8 = 2;
const EXPIRED: u8 = 4;
/// Response codes: approved, declined for funds, declined at the limit.
const APPROVED: u8 = 1;
const FUNDS: u8 = 2;
const AT_LIMIT: u8 = 5;

/// The table of a run over the set: 1 WORLD, 24 AUTH, 24 LEDGER, 24 × 12 STATEMENT and 24 × 256 APPROVAL slots.
struct Table(Vec<u8>);

impl Table {
    fn of(oracle: &nc_gym_card_oracle::Model) -> Table {
        let table = Table(oracle.slots());
        assert_eq!(table.0.len(), 64 * (1 + 24 * (2 + 12 + 256)));
        table
    }
    fn int(&self, slot: u32, at: usize, width: usize) -> u64 {
        self.0[slot as usize * 64 + at..][..width].iter().rev().fold(0, |v, b| v << 8 | u64::from(*b))
    }
    fn request_limit(&self, a: u32) -> u64 {
        self.int(1 + a, 40, 2)
    }
    fn cycle_requests(&self, a: u32) -> u64 {
        self.int(1 + a, 42, 2)
    }
    fn cycles_closed(&self, a: u32) -> u64 {
        self.int(25 + a, 24, 2)
    }
    fn has_fee(&self, a: u32) -> bool {
        self.int(25 + a, 56, 1) == 1 && self.int(25 + a, 58, 2) > 0
    }
    /// `state` and `response` of every approval, by slot.
    fn approvals(&self) -> Vec<(u8, u8)> {
        self.0[337 * 64..].chunks(64).map(|slot| (slot[48], slot[49])).collect()
    }
}

/// A request of the stream with what the table and the calendar say of it.
#[derive(Clone, Copy, Debug)]
struct Asked {
    account: u32,
    /// Closing days of the account whose TICK stands before the request.
    cycle: usize,
    /// Whether the account's `LIMIT_SET` stands before it.
    limited: bool,
    response: u8,
    /// `request_limit` and `cycle_requests` directly after the request.
    limit: u64,
    counted: u64,
}

struct Replay {
    /// In stream order.
    asked: Vec<Asked>,
    /// The CHECKPOINTs of July that stand before the first limit.
    july: Vec<Table>,
    end: Table,
}

fn replay() -> &'static Replay {
    static REPLAY: OnceLock<Replay> = OnceLock::new();
    REPLAY.get_or_init(|| {
        let p = limits();
        let ends: Vec<Vec<u64>> = (0..24).map(|a| closings(&p, a).iter().map(|(day, _)| u64::from(day + 1) * DAY_NS).collect()).collect();
        let mut oracle = oracle_of(5);
        let (mut asked, mut slots, mut july, mut limited) = (Vec::new(), Vec::new(), Vec::new(), BTreeSet::new());
        for r in &limits_stream().1 {
            oracle.push(&r.0);
            match r.kind() {
                (REQUEST, 3) => {
                    let (account, table) = (r.int(64, 4) as u32 - 1, Table::of(&oracle));
                    slots.push(r.domain() - 337);
                    // A request at the instant of a TICK stands behind it.
                    let cycle = ends[account as usize].iter().filter(|end| **end <= r.at_ns()).count();
                    assert_eq!(table.cycles_closed(account), cycle as u64);
                    let (limit, counted) = (table.request_limit(account), table.cycle_requests(account));
                    asked.push(Asked { account, cycle, limited: limited.contains(&account), response: 0, limit, counted });
                }
                (LIMIT, _) => assert!(limited.insert(r.domain() - 1)),
                (CHECKPOINT, _) if JULY.contains(&r.at_ns()) && limited.is_empty() => july.push(Table::of(&oracle)),
                _ => {}
            }
        }
        let end = Table::of(&oracle);
        let approvals = end.approvals();
        for (asked, slot) in asked.iter_mut().zip(slots) {
            asked.response = approvals[slot as usize].1;
            assert!([APPROVED, FUNDS, AT_LIMIT].contains(&asked.response), "{asked:?}");
        }
        Replay { asked, july, end }
    })
}

/// The requests of the replay with this answer.
fn answered(response: u8) -> impl Iterator<Item = &'static Asked> {
    replay().asked.iter().filter(move |x| x.response == response)
}

#[track_caller]
fn found(situation: &str, count: usize) {
    println!("{situation}: {count}");
    assert!(count > 0, "the set does not show this: {situation}");
}

// @spec NC-GYM-CARD-WORLD-456
#[test]
fn the_set_limits_holds_a_checkpoint_of_july_before_every_limit_with_holds_of_both_ends_and_a_late_fee() {
    let Replay { july, end, .. } = replay();
    let last = end.approvals();
    println!("checkpoints of July before the first limit: {}", july.len());
    let shows = |table: &&Table| {
        let open: Vec<usize> = (0..).zip(table.approvals()).filter(|(_, (state, _))| *state == OPENED).map(|(i, _)| i).collect();
        let becomes = |state| open.iter().any(|i| last[*i].0 == state);
        let fee = (0..24).any(|a| table.has_fee(a) && end.cycles_closed(a) > table.cycles_closed(a));
        becomes(CLEARED) && becomes(EXPIRED) && fee
    };
    found("checkpoints of July with a hold cleared later, one expired later and a late fee", july.iter().filter(shows).count());
}

// @spec NC-GYM-CARD-WORLD-457
#[test]
fn the_set_limits_holds_a_request_refused_at_its_limit_that_version_4_approves() {
    let mut four = oracle_of(4);
    limits_stream().1.iter().for_each(|r| {
        four.push(&r.0);
    });
    let (five, four) = (replay().end.approvals(), Table::of(&four).approvals());
    println!("refused at the limit: {} of {} requests", answered(AT_LIMIT).count(), replay().asked.len());
    found("refused at the limit and approved by version 4", five.iter().zip(&four).filter(|(five, four)| five.1 == AT_LIMIT && four.1 == APPROVED).count());
}

// @spec NC-GYM-CARD-WORLD-458
#[test]
fn the_set_limits_holds_an_account_refused_at_its_limit_and_approved_after_a_later_close() {
    let accounts = (0..24).filter(|a| {
        answered(AT_LIMIT).filter(|x| x.account == *a).map(|x| x.cycle).min().is_some_and(|cycle| answered(APPROVED).any(|x| x.account == *a && x.cycle > cycle))
    });
    found("accounts refused at the limit and approved after a later close", accounts.count());
}

// @spec NC-GYM-CARD-WORLD-459
#[test]
fn the_set_limits_holds_the_last_request_within_the_limit_approved_and_a_later_one_of_its_cycle_refused() {
    let all = &replay().asked;
    let shows = |(i, x): &(usize, &Asked)| {
        // The request that brings the count there: the one before it left the count one lower.
        let brought = x.limit > 0 && x.counted == x.limit && x.response == APPROVED;
        let before = all[..*i].iter().rev().find(|y| y.account == x.account && y.cycle == x.cycle && y.limited).map_or(0, |y| y.counted);
        brought && before + 1 == x.counted && all[i + 1..].iter().any(|y| (y.account, y.cycle, y.response) == (x.account, x.cycle, AT_LIMIT))
    };
    found("cycles with the last request within the limit approved and a later one refused", all.iter().enumerate().filter(shows).count());
}

// @spec NC-GYM-CARD-WORLD-460
#[test]
fn the_set_limits_holds_an_account_limited_in_mid_cycle_whose_requests_before_the_limit_do_not_count() {
    let all = &replay().asked;
    let accounts: BTreeSet<u32> = (0..all.len())
        .filter(|i| {
            let x = all[*i];
            let earlier: Vec<&Asked> = all[..*i].iter().filter(|y| (y.account, y.cycle) == (x.account, x.cycle)).collect();
            x.limited && x.response == APPROVED && earlier.iter().any(|y| !y.limited) && earlier.len() as u64 >= x.limit
        })
        .map(|i| all[i].account)
        .collect();
    found("accounts approved after a limit in mid cycle although the whole cycle exceeds it", accounts.len());
}

// @spec NC-GYM-CARD-WORLD-461
#[test]
fn the_set_limits_holds_an_account_without_a_limit_that_is_approved_more_often_than_some_limit_allows() {
    let end = &replay().end;
    let lowest = (0..24).map(|a| end.request_limit(a)).filter(|limit| *limit > 0).min().expect("a limit");
    let mut cycles: BTreeMap<(u32, usize), u64> = BTreeMap::new();
    answered(APPROVED).filter(|x| end.request_limit(x.account) == 0).for_each(|x| *cycles.entry((x.account, x.cycle)).or_default() += 1);
    println!("accounts without a limit: {}, lowest limit: {lowest}", (0..24).filter(|a| end.request_limit(*a) == 0).count());
    found("cycles of an account without a limit with more approvals than the lowest limit", cycles.values().filter(|n| **n > lowest).count());
}

// @spec NC-GYM-CARD-WORLD-462
#[test]
fn the_set_limits_holds_a_cycle_with_a_refusal_for_funds_and_one_at_the_limit() {
    let of = |response| answered(response).filter(|x| x.limited).map(|x| (x.account, x.cycle)).collect::<BTreeSet<_>>();
    found("cycles refused for funds and at the limit, both after the limit came", of(FUNDS).intersection(&of(AT_LIMIT)).count());
}
