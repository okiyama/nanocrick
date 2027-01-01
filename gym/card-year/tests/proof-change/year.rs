// lane: proof-change
//! A stream of 365 days beside Z: what it has to have by itself, and what the report then claims.
use super::comparison::{made, maker};
use super::judged::{complete, lines};
use super::*;
use nc_gym_card::proof::change::judge::{judge, outcome, Compared, Comparison, Outcome};
use nc_gym_card::proof::change::report::report;
use nc_gym_card::proof::compare::payments::limit;
use nc_gym_card::proof::compare::payments::limits::{At, LimitExample, Ticks, What};

const JUN: u32 = 21_335;
const JUL: u32 = 21_365;

fn year(records: &'static [(At, What)]) -> EdgeStream {
    let z = nc_gym_card::proof::compare::payments::limits::EXAMPLES.iter().find(|example| example.id == "Y16").unwrap();
    limit::stream(&LimitExample { id: "year", days: 365, ticks: Ticks::Halves, records, ..*z })
}

/// After the limit: three requests within it, and one that is refused.
macro_rules! limited {
    ($($row:expr),* $(,)?) => {
        &[
            $($row,)*
            ((JUL + 20, 9, 0, 0), What::Limit(0, 3)),
            ((JUL + 21, 10, 5, 0), What::Request(0, 3, 1_000)),
            ((JUL + 21, 10, 6, 0), What::Request(0, 4, 1_000)),
            ((JUL + 22, 10, 5, 0), What::Request(0, 5, 1_000)),
            ((JUL + 22, 10, 6, 0), What::Request(0, 6, 1_000)),
        ]
    };
}

/// The history that the example Y17 gives account 0.
const WITH_HISTORY: &[(At, What)] = limited![
    ((JUN + 5, 9, 30, 0), What::Request(0, 0, 600_000)),
    ((JUN + 5, 15, 15, 0), What::Clearing(0, 0, 600_000)),
    ((JUL + 2, 10, 5, 0), What::Request(0, 1, 7_000)),
    ((JUL + 7, 10, 5, 0), What::Request(0, 2, 50_000)),
    ((JUL + 12, 15, 5, 0), What::Clearing(0, 2, 50_000)),
];
/// Its first request follows every change that can be made in July.
const WITHOUT: &[(At, What)] = limited![];

fn beside_z(d: &Path, records: &'static [(At, What)]) -> Comparison {
    let maker = maker(d);
    let z: Compared = complete(&maker, &made(d, "Z", &example("Y16")));
    Comparison { streams: vec![z, complete(&maker, &made(d, "year", &year(records)))] }
}

// @spec NC-GYM-CARD-RULES-SWITCH-048, NC-GYM-CARD-RULES-SWITCH-050, NC-GYM-CARD-RULES-SWITCH-025, NC-GYM-CARD-PROOF-1307
#[test]
fn a_year_with_a_history_beside_z_passes_and_the_report_claims_the_year() {
    let comparison = beside_z(&scratch("year"), WITH_HISTORY);
    let facts = &comparison.streams[1].facts;
    // The CHECKPOINT of 8 July.
    let eighth = facts.barriers.iter().find(|b| b.timestamp_ns / 86_400_000_000_000 == u64::from(JUL + 8)).unwrap().epoch;
    assert!([16, 19, 51].iter().all(|case| facts.stands(*case, eighth)), "{facts:?}");
    let findings = judge(&comparison);
    assert_eq!(findings, []);
    let claims = |c: &Comparison| report(c, &judge(c)).contains(&"the claim is shown for a year".to_owned());
    assert!(claims(&comparison));
    // Not without the change in July, nor for a comparison that has not passed, nor for 364 days.
    let mut without = comparison.clone();
    let july = without.streams[1].runs.iter().filter(|run| matches!(run.id, nc_gym_card::proof::change::runs::RunId::T1(e) if without.streams[1].facts.in_july(e))).count();
    assert_eq!(july, 2, "one where the cases stand, and the last offered one, of 20 July");
    let last = *without.streams[1].facts.offered.last().unwrap();
    without.streams[1].runs.retain(|run| !matches!(run.id, nc_gym_card::proof::change::runs::RunId::T1(e) if e != last && e != 1));
    assert_eq!(lines(&judge(&without)), ["SWITCH-048"]);
    assert!(!claims(&without));
    let mut shorter = comparison.clone();
    shorter.streams[1].facts.days = 364;
    assert_eq!(judge(&shorter), []);
    assert!(!claims(&shorter));
}

// @spec NC-GYM-CARD-PROOF-1309, NC-GYM-CARD-RULES-SWITCH-048
#[test]
fn a_year_whose_first_request_follows_its_change_in_july_is_no_year() {
    let comparison = beside_z(&scratch("empty-year"), WITHOUT);
    let findings = judge(&comparison);
    assert_eq!((outcome(&findings), lines(&findings)), (Outcome::Incomplete, vec!["SWITCH-048"]), "{findings:?}");
}
