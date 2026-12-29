// lane: world-gen
//! Rules version 3 in the generator (`world-design.md` §2.5): what the late fee amounts change in a stream and what they
//! do not, the set `fees` with the values held for it, and the *fee floor*: every situation of the late fee that a table
//! made from this set has to hold, read from the oracle's table by the offsets of `rules-design.md` §4.5.

use super::*;
use std::sync::OnceLock;

// @spec NC-GYM-CARD-WORLD-348
#[test]
fn under_equal_answers_of_the_model_versions_2_and_3_and_every_two_amounts_give_one_file() {
    let bill = |a, closing| Some(billed(a, closing));
    let write = |name: &str, p: &WorldParams| {
        let dir = fresh(&format!("equal-answers-{name}"));
        let manifest = generate_with(p, &dir, &mut Stub { bill: Some(&bill), ..Stub::new(p, &mixed) }).unwrap();
        (std::fs::read(dir.join("ingress.bin")).unwrap(), manifest)
    };
    let (file, two) = write("2", &paying());
    assert!(two.world.payments > 10);
    let mut identities = BTreeSet::from([two.identity()]);
    for (first, repeat) in [(0, 0), (3_000, 4_100), (3_000, 4_101), (65_535, 0)] {
        let p = at_3(&paying(), first, repeat);
        let (other, three) = write(&format!("3-{first}-{repeat}"), &p);
        assert!(other == file, "late fees of {first} and {repeat} change the file");
        assert_eq!((&three.records, &three.world, &three.params), (&two.records, &two.world, &p));
        identities.insert(three.identity());
    }
    assert_eq!(identities.len(), 5, "the streams differ in their identity alone");
}

// @spec NC-GYM-CARD-WORLD-349
#[test]
fn generate_gives_its_oracle_the_rules_version_and_the_late_fee_amounts() {
    let p = fees();
    let Rules::V3(set, _) = &p.rules else { unreachable!() };
    let amounts = |late_fee_first, late_fee_repeat| {
        let rules = Rules::V3(set.clone(), LateFeeParams { late_fee_first, late_fee_repeat });
        WorldParams { rules, ..p.clone() }
    };
    let two = WorldParams { rules: Rules::V2(set.clone()), ..p.clone() };
    let mut files = BTreeMap::new();
    for (name, p) in [("version 2", two), ("none", amounts(0, 0)), ("first", amounts(2_000, 0)), ("repeat", amounts(0, 2_900)), ("both", amounts(2_000, 2_900))] {
        let (dir, by_hand) = (fresh(&format!("amounts-{name}")), fresh(&format!("amounts-{name}-by-hand")));
        let manifest = generate(&p, &dir).unwrap();
        assert_eq!(generate_with(&p, &by_hand, &mut OracleModel::new(&p).unwrap()), Ok(manifest), "{name}");
        let file = std::fs::read(dir.join("ingress.bin")).unwrap();
        assert!(file == std::fs::read(by_hand.join("ingress.bin")).unwrap(), "{name}");
        files.insert(name, file);
    }
    // What a cardholder pays follows the statement, and so the fee on it.
    for (one, other) in [("first", "none"), ("first", "version 2"), ("both", "none"), ("both", "version 2"), ("both", "first")] {
        assert!(files[one] != files[other], "{one} and {other} give one file");
    }
    assert!(files["repeat"] == files["none"], "without a first fee no fee is a repeat one");
}

// ---- the set `fees`

/// `ingress_sha256` and stream identity of the set `fees`, by generator version (`world-design.md` §3.4).
const FEES_STREAM: &[(u32, &str, &str)] = &[(
    1,
    "0782b09435cc908c9a9f7571a103b73a9d5cfe28f823c048ab1add5edcddc14e",
    "46e13971c2c4b17956fa9e27edf6d68dc272907b2ef87dadc7548de0f6de3ca5",
)];

/// The stream of the set `fees`, made once for the tests of this file.
fn fees_stream() -> &'static (Manifest, PathBuf) {
    static STREAM: OnceLock<(Manifest, PathBuf)> = OnceLock::new();
    STREAM.get_or_init(|| {
        let dir = fresh("fees");
        (generate(&WorldParams::fees(), &dir).unwrap(), dir)
    })
}

// @spec NC-GYM-CARD-WORLD-347, NC-GYM-CARD-WORLD-106
#[test]
fn the_set_fees_has_the_digest_and_the_identity_held_for_this_generator_version() {
    let p = fees();
    assert_eq!(p, WorldParams::fees());
    let (manifest, dir) = fees_stream();
    // The values pin bytes; that these are the right ones is shown by the second telling under the oracle's answers.
    let file = read(dir);
    let (approved, bills) = replayed(&p, &file);
    let (events, beyond) = events_with(&p, &|a, n| approved.contains(&(a, n)), &|a, closing| bills[&(a, closing)]);
    assert!(file.iter().map(|r| r.0).eq(records(&p, &events)), "the file is not the expected stream");
    let world = &manifest.world;
    assert_eq!((world.requests_expected_approved, [world.clearings_beyond_range, world.payments_beyond_range]), (approved.len() as u64, beyond));
    assert_eq!(check(&dir.join("ingress.bin"), manifest), Ok(Vec::new()));
    let got = (hex(&manifest.ingress_sha256), hex(&manifest.identity()));
    println!("ingress_sha256 = {}, identity = {}, {} records", got.0, got.1, manifest.records.total);
    let held = FEES_STREAM.iter().find(|(version, ..)| *version == GENERATOR_VERSION).expect("values are held for the current GENERATOR_VERSION");
    assert_eq!((got.0.as_str(), got.1.as_str()), (held.1, held.2), "raise GENERATOR_VERSION when the bytes change");
}

/// What a statement of the oracle's table shows, as far as the late fee goes.
#[derive(Clone, Copy, Debug)]
struct Cut {
    closing_day: u64,
    late_fee: u64,
    minimum_due: u64,
    payments: i64,
}

/// Every statement of every account in the oracle's table after the set `fees`, in the order of the cycles.
fn cut_statements() -> &'static Vec<Vec<Cut>> {
    static CUT: OnceLock<Vec<Vec<Cut>>> = OnceLock::new();
    CUT.get_or_init(|| {
        // The amounts are written here, so that a generator that loses them does not hide it.
        let mut oracle = nc_gym_card_oracle::Model::new(&nc_gym_card_oracle::Params {
            accounts: 48,
            start_day: JAN_1 + 152,
            days: 365,
            approvals: 128,
            issuers: 4,
            rules_version: 3,
            run_tag: 1,
            late_fee_first: 2_000,
            late_fee_repeat: 2_900,
            hold_days: 0,
        })
        .unwrap();
        for (i, r) in read(&fees_stream().1).iter().enumerate() {
            assert!(oracle.push(&r.0).dead_letter.is_none(), "record {i}");
        }
        let table = oracle.slots();
        let statement = |a: usize, c: usize| &table[(1 + 2 * 48 + a * 12 + c) * 64..][..64];
        let int = |slot: &[u8], at: usize, width: usize| slot[at..at + width].iter().rev().fold(0, |v, b| v << 8 | u64::from(*b));
        let all: Vec<Vec<Cut>> = (0..48)
            .map(|a| {
                let slots = (0..12).map(|c| statement(a, c)).take_while(|slot| slot[40] == 1);
                slots
                    .map(|slot| Cut { closing_day: int(slot, 24, 4), late_fee: int(slot, 42, 2), minimum_due: int(slot, 44, 4), payments: int(slot, 48, 8).cast_signed() })
                    .collect()
            })
            .collect();
        assert!(all.iter().all(|account| account.len() == 12), "every account closes twelve cycles");
        let fees = all.iter().flatten().filter(|s| s.late_fee != 0).count();
        println!("late fees on the statements of the set: {fees}");
        all
    })
}

/// A statement behind the first one of its account, with the one directly before it.
struct Case<'a> {
    this: Cut,
    before: Cut,
    /// The account's statements before `this`, the latest first.
    earlier: Vec<&'a Cut>,
}

impl Case<'_> {
    /// Whether one of the statements before, at most six, has a fee.
    fn fee_on_the_six_before(&self) -> bool {
        self.earlier.iter().take(6).any(|s| s.late_fee != 0)
    }
    /// Whether the last fee before this statement stands exactly `cycles` before it.
    fn last_fee_is_before(&self, cycles: usize) -> bool {
        self.earlier.iter().position(|s| s.late_fee != 0) == Some(cycles - 1)
    }
}

/// Asserts that the table holds a statement of this kind, and says how many.
#[track_caller]
fn holds(situation: &str, of_this_kind: impl Fn(&Case) -> bool) {
    let mut found = 0;
    for account in cut_statements() {
        for c in 1..account.len() {
            let case = Case { this: account[c], before: account[c - 1], earlier: account[..c].iter().rev().collect() };
            found += usize::from(of_this_kind(&case));
        }
    }
    println!("{situation}: {found}");
    assert!(found > 0, "no statement of the set shows this: {situation}");
}

// @spec NC-GYM-CARD-WORLD-350
#[test]
fn the_set_fees_holds_a_first_fee_in_full() {
    holds("first fee in full", |s| s.this.late_fee == 2_000 && !s.fee_on_the_six_before() && s.before.minimum_due > 2_000);
}

// @spec NC-GYM-CARD-WORLD-351
#[test]
fn the_set_fees_holds_a_first_fee_capped_by_the_minimum() {
    holds("first fee capped", |s| (1..=1_999).contains(&s.this.late_fee) && s.this.late_fee == s.before.minimum_due && !s.fee_on_the_six_before());
}

// @spec NC-GYM-CARD-WORLD-352
#[test]
fn the_set_fees_holds_a_repeat_fee_in_full() {
    holds("repeat fee in full", |s| s.this.late_fee == 2_900 && s.fee_on_the_six_before() && s.before.minimum_due > 2_900);
}

// @spec NC-GYM-CARD-WORLD-353
#[test]
fn the_set_fees_holds_a_repeat_fee_capped_by_the_minimum() {
    holds("repeat fee capped", |s| (2_001..=2_899).contains(&s.this.late_fee) && s.this.late_fee == s.before.minimum_due && s.fee_on_the_six_before());
}

// @spec NC-GYM-CARD-WORLD-354
#[test]
fn the_set_fees_holds_a_repeat_fee_six_cycles_after_the_last_one() {
    holds("six cycles apart", |s| s.this.late_fee > 2_000 && s.last_fee_is_before(6));
}

// @spec NC-GYM-CARD-WORLD-355
#[test]
fn the_set_fees_holds_a_first_fee_seven_cycles_after_the_last_one() {
    holds("seven cycles apart", |s| s.this.late_fee == 2_000 && s.last_fee_is_before(7) && s.before.minimum_due > 2_000);
}

// @spec NC-GYM-CARD-WORLD-356
#[test]
fn the_set_fees_holds_a_fee_for_one_cent_too_little() {
    holds("one cent short", |s| s.this.late_fee != 0 && s.this.payments == i64::try_from(s.before.minimum_due).unwrap() - 1);
}

// @spec NC-GYM-CARD-WORLD-365
#[test]
fn the_set_fees_holds_a_minimum_met_to_the_cent_without_a_fee() {
    holds("minimum met exactly", |s| s.this.late_fee == 0 && s.before.minimum_due > 0 && s.this.payments == i64::try_from(s.before.minimum_due).unwrap());
}

// @spec NC-GYM-CARD-WORLD-366
#[test]
fn the_set_fees_holds_a_fee_although_the_minimum_was_paid_after_the_due_day() {
    holds("paid too late", |s| s.this.late_fee != 0 && s.this.payments >= i64::try_from(s.before.minimum_due).unwrap());
}

// @spec NC-GYM-CARD-WORLD-357
#[test]
fn the_set_fees_holds_an_account_with_fees_in_two_calendar_years() {
    // 2028-12-31 is the day JAN_1 + 365.
    let last_of_2028 = u64::from(JAN_1) + 365;
    let both = cut_statements().iter().filter(|account| {
        let fee = |s: &&Cut| s.late_fee != 0;
        account.iter().filter(fee).any(|s| s.closing_day <= last_of_2028) && account.iter().filter(fee).any(|s| s.closing_day > last_of_2028)
    });
    let both = both.count();
    println!("in two years: {both} accounts");
    assert!(both > 0, "no account of the set has fees in 2028 and in 2029");
}
