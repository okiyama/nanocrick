// lane: world-gen
//! Rules version 4 in the generator (`world-design.md` §2.6, §4.4): what the term and the purchases never cleared change in
//! a stream and what they do not, the set `expiry` with the values held for it, and the *expiry floor*: every situation of
//! an expiry that a table made from this set has to hold, read from the oracle's table by the offsets of
//! `rules-design.md` §4.5 and §4.6.

use super::*;
use std::sync::OnceLock;

const DAY_NS: u64 = 86_400_000_000_000;

/// `p` at rules version 4 with other settings of §2.6.
fn with(p: &WorldParams, hold_days: u32, uncleared_permille: u32) -> WorldParams {
    let Rules::V4(payments, fees, _) = &p.rules else { panic!("a world of version 4") };
    WorldParams { rules: Rules::V4(payments.clone(), fees.clone(), HoldParams { hold_days, uncleared_permille }), ..p.clone() }
}

fn made(name: &str, p: &WorldParams) -> (Vec<u8>, Manifest) {
    let dir = fresh(name);
    let manifest = generate(p, &dir).unwrap();
    (std::fs::read(dir.join("ingress.bin")).unwrap(), manifest)
}

// @spec NC-GYM-CARD-WORLD-380
#[test]
fn without_a_purchase_never_cleared_versions_3_and_4_give_one_file_whatever_the_term() {
    for (name, p) in [("expiry", expiry()), ("payments", at_4(&payments(), 5, 0))] {
        let mut three = with(&p, 9, 0);
        three.set_rules_version(3).unwrap();
        let (file, manifest) = made(&format!("equal-{name}-3"), &three);
        assert!(manifest.world.clearings > 100 && manifest.world.clearings_beyond_range > 0);
        for hold_days in [p.clearing_lag_weights.len() as u32, 7, 3_660] {
            let (other, four) = made(&format!("equal-{name}-4-{hold_days}"), &with(&p, hold_days, 0));
            assert!(other == file, "{name}: a term of {hold_days} days changes the file");
            assert_eq!((&four.records, &four.world), (&manifest.records, &manifest.world));
            assert_ne!(four.identity(), manifest.identity());
        }
    }
}

// @spec NC-GYM-CARD-WORLD-387
#[test]
fn generate_gives_its_oracle_the_term_of_its_parameters() {
    let mut files = BTreeSet::new();
    for hold_days in [3, 4, 7, 3_660] {
        let p = with(&expiry(), hold_days, 200);
        let (file, manifest) = made(&format!("term-{hold_days}"), &p);
        // An oracle that the test builds approves the same requests, and one with another term does not.
        let expected = |term| {
            let mut oracle = oracle_of(4, term);
            let approved = file.as_chunks::<128>().0.iter().filter(|r| oracle.push(r).egress && r[20] == 2 && r[22] == 1).count();
            approved as u64
        };
        assert_eq!(expected(hold_days), manifest.world.requests_expected_approved, "{hold_days} days");
        assert_ne!(expected(if hold_days == 3 { 4 } else { 3 }), manifest.world.requests_expected_approved, "{hold_days} days");
        files.insert(file);
    }
    assert_eq!(files.len(), 4, "every term gives a file of its own");
}

// ---- the set `expiry`

/// `ingress_sha256` and stream identity of the set `expiry`, by generator version (`world-design.md` §3.4).
const EXPIRY_STREAM: &[(u32, &str, &str)] =
    &[(1, "c7bbd2d91f97245376b2799404496aa1afbaa3d3458c4454ce4ae0d5216c7697", "4b403aa9c9f91e95e1e6901919f69fbc60685b363de27ca0fa1c9e88a3f60f4d")];

/// The stream of the set `expiry`, made once for the tests of this file.
fn expiry_stream() -> &'static (Manifest, Vec<Rec>, PathBuf) {
    static STREAM: OnceLock<(Manifest, Vec<Rec>, PathBuf)> = OnceLock::new();
    STREAM.get_or_init(|| {
        let dir = fresh("expiry");
        let manifest = generate(&WorldParams::expiry(), &dir).unwrap();
        (manifest, read(&dir), dir)
    })
}

/// A new oracle for a run over the set `expiry` at this rules version. The numbers are written here, so that a generator
/// that loses one does not hide it.
fn oracle_of(rules_version: u32, hold_days: u32) -> nc_gym_card_oracle::Model {
    nc_gym_card_oracle::Model::new(&nc_gym_card_oracle::Params {
        accounts: 24,
        start_day: JAN_1,
        days: 70,
        approvals: 256,
        issuers: 4,
        rules_version,
        run_tag: 1,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days,
    })
    .unwrap()
}

// @spec NC-GYM-CARD-WORLD-395, NC-GYM-CARD-WORLD-386, NC-GYM-CARD-WORLD-106
#[test]
fn the_set_expiry_has_the_digest_and_the_identity_held_for_this_generator_version() {
    let p = expiry();
    assert_eq!(p, WorldParams::expiry());
    let (manifest, file, dir) = expiry_stream();
    // The values pin bytes; that these are the right ones is shown by the second telling under the oracle's answers.
    let (approved, bills) = replayed(&p, file);
    let (events, beyond) = events_with(&p, &|a, n| approved.contains(&(a, n)), &|a, closing| bills[&(a, closing)]);
    assert!(file.iter().map(|r| r.0).eq(records(&p, &events)), "the file is not the expected stream");
    let world = &manifest.world;
    assert_eq!((world.requests_expected_approved, [world.clearings_beyond_range, world.payments_beyond_range]), (approved.len() as u64, beyond));
    let never = requests(&p).iter().filter(|(x, n)| approved.contains(&(x.account, *n)) && never_cleared(&p, x)).count() as u64;
    assert_eq!(world.approvals_never_cleared, never);
    assert_eq!(world.requests_expected_approved, world.clearings + world.clearings_beyond_range + never);
    assert_eq!(check(&dir.join("ingress.bin"), manifest), Ok(Vec::new()));
    let got = (hex(&manifest.ingress_sha256), hex(&manifest.identity()));
    println!("ingress_sha256 = {}, identity = {}, {} records, {world:?}", got.0, got.1, manifest.records.total);
    let held = EXPIRY_STREAM.iter().find(|(version, ..)| *version == GENERATOR_VERSION).expect("values are held for the current GENERATOR_VERSION");
    assert_eq!((got.0.as_str(), got.1.as_str()), (held.1, held.2), "raise GENERATOR_VERSION when the bytes change");
}

/// An approval slot of the oracle's table with what the stream says of its request.
#[derive(Clone, Copy, Debug)]
struct Approval {
    account: u32,
    state: u8,
    response: u8,
    settled_s: u64,
    /// Nanoseconds of the TICK that ended the window of the request.
    confirmed_ns: u64,
}

/// A statement slot of the oracle's table.
#[derive(Clone, Copy, Debug)]
struct Cut {
    closing_day: u32,
    late_fee: u16,
}

struct Table {
    approvals: Vec<Approval>,
    /// By account, in the order of the cycles.
    statements: Vec<Vec<Cut>>,
}

const CLEARED: u8 = 2;
const EXPIRED: u8 = 4;
/// The term of the set.
const TERM_S: u64 = 259_200;

/// The stored second (`rules-design.md` §2) of an instant: whole seconds since one day before the range.
fn stored(at_ns: u64) -> u64 {
    (at_ns - (u64::from(JAN_1) - 1) * DAY_NS) / 1_000_000_000
}

/// The stored second of the TICK that ends this day.
fn end_of(day: u32) -> u64 {
    stored((u64::from(day) + 1) * DAY_NS)
}

/// The oracle's table after the set `expiry` at this rules version.
fn table(rules_version: u32) -> Table {
    let file = &expiry_stream().1;
    let mut oracle = oracle_of(rules_version, if rules_version == 4 { 3 } else { 0 });
    let mut confirmed: BTreeMap<u64, u64> = BTreeMap::new();
    let mut open = Vec::new();
    for (i, r) in file.iter().enumerate() {
        assert!(oracle.push(&r.0).dead_letter.is_none(), "record {i}");
        match r.kind() {
            (REQUEST, 2) => open.push(r.int(68, 4)),
            (TICK, _) => open.drain(..).for_each(|slot| assert!(confirmed.insert(slot, r.at_ns()).is_none())),
            _ => {}
        }
    }
    assert!(open.is_empty(), "a TICK follows every request");
    let table = oracle.slots();
    // 1 WORLD, 24 AUTH and 24 LEDGER slots, 3 statements and 256 approvals for each account.
    assert_eq!(table.len(), 64 * (1 + 24 * (2 + 3 + 256)));
    let slot = |id: usize| &table[id * 64..][..64];
    let int = |id: usize, at: usize, width: usize| slot(id)[at..at + width].iter().rev().fold(0, |v, b| v << 8 | u64::from(*b));
    let approvals = confirmed
        .into_iter()
        .map(|(id, confirmed_ns)| {
            let i = id as usize;
            Approval { account: (i as u32 - 121) / 256, state: slot(i)[48], response: slot(i)[49], settled_s: int(i, 60, 4), confirmed_ns }
        })
        .collect();
    let statement = |a: usize, c: usize| 49 + 3 * a + c;
    let cut = |id: usize| Cut { closing_day: int(id, 24, 4) as u32, late_fee: int(id, 42, 2) as u16 };
    let statements: Vec<Vec<Cut>> = (0..24).map(|a| (0..3).map(|c| statement(a, c)).filter(|id| slot(*id)[40] == 1).map(cut).collect()).collect();
    assert!(statements.iter().all(|account| account.len() == 3), "every account closes three cycles");
    Table { approvals, statements }
}

fn table_4() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| table(4))
}

/// Asserts that the table holds an approval of this kind, and says how many.
#[track_caller]
fn holds(situation: &str, of_this_kind: impl Fn(&Approval) -> bool) {
    let found = table_4().approvals.iter().filter(|a| of_this_kind(a)).count();
    println!("{situation}: {found}");
    assert!(found > 0, "no approval of the set shows this: {situation}");
}

/// The stored second of the first TICK at 00:00 UTC that stands at least the term after the one that confirmed the request.
fn end_of_term(a: &Approval) -> u64 {
    stored((a.confirmed_ns + TERM_S * 1_000_000_000).div_ceil(DAY_NS) * DAY_NS)
}

// @spec NC-GYM-CARD-WORLD-397
#[test]
fn the_set_expiry_holds_a_term_that_is_over_within_a_day() {
    holds("term over within a day", |a| a.state == EXPIRED && a.confirmed_ns % DAY_NS != 0);
    holds("expired, all", |a| a.state == EXPIRED);
}

// @spec NC-GYM-CARD-WORLD-398
#[test]
fn the_set_expiry_holds_a_term_that_is_over_exactly_at_a_step() {
    holds("term over exactly at a step", |a| a.state == EXPIRED && a.settled_s == stored(a.confirmed_ns) + TERM_S);
}

// @spec NC-GYM-CARD-WORLD-399
#[test]
fn the_set_expiry_holds_a_clearing_at_the_last_step_in_time() {
    holds("cleared at the last step in time", |a| a.state == CLEARED && a.settled_s == end_of_term(a));
    // The same second is that of the step at which the others expire.
    let late = table_4().approvals.iter().filter(|a| a.state == EXPIRED && a.settled_s != end_of_term(a)).count();
    assert_eq!(late, 0, "an approval expired at another step than the first at which its term was over");
}

// @spec NC-GYM-CARD-WORLD-400
#[test]
fn the_set_expiry_holds_credit_that_an_expiry_released_and_a_later_request_used() {
    let three = table(3);
    assert_eq!(three.approvals.len(), table_4().approvals.len());
    let used = table_4().approvals.iter().zip(&three.approvals).filter(|(four, three)| four.response == 1 && three.response == 2).count();
    println!("credit released and used: {used}");
    assert!(used > 0, "no request of the set is approved through an expiry");
}

// @spec NC-GYM-CARD-WORLD-401
#[test]
fn the_set_expiry_holds_an_expiry_at_the_close_of_a_cycle() {
    let p = expiry();
    let closing: Vec<BTreeSet<u64>> = (0..24).map(|a| closings(&p, a).iter().map(|(day, _)| end_of(*day)).collect()).collect();
    holds("expiry at a close", |a| a.state == EXPIRED && closing[a.account as usize].contains(&a.settled_s));
}

// @spec NC-GYM-CARD-WORLD-402
#[test]
fn the_set_expiry_holds_an_expiry_in_a_cycle_with_a_late_fee() {
    let (mut fees, mut beside) = (0, 0);
    for (a, statements) in (0..).zip(&table_4().statements) {
        for pair in statements.windows(2).filter(|pair| pair[1].late_fee != 0) {
            let cycle = end_of(pair[0].closing_day) + 1..=end_of(pair[1].closing_day);
            fees += 1;
            beside += usize::from(table_4().approvals.iter().any(|x| x.account == a && x.state == EXPIRED && cycle.contains(&x.settled_s)));
        }
    }
    println!("late fees: {fees}, with an expiry in the cycle: {beside}");
    assert!(beside > 0, "no cycle of the set has a late fee and an expiry");
}

// @spec NC-GYM-CARD-WORLD-403
#[test]
fn no_approval_of_the_set_expiry_has_a_flag_at_any_checkpoint() {
    let mut oracle = oracle_of(4, 3);
    let mut checkpoints = 0;
    for r in &expiry_stream().1 {
        oracle.push(&r.0);
        if r.kind().0 == CHECKPOINT {
            checkpoints += 1;
            let table = oracle.slots();
            let flagged = (121..table.len() / 64).filter(|id| table[id * 64 + 50] != 0).count();
            assert_eq!(flagged, 0, "CHECKPOINT {checkpoints}");
        }
    }
    assert_eq!(checkpoints, 71);
}
