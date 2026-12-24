// lane: proof-kill
//! What every suite reports.

use super::super::scale::FLOORS;
use super::*;

const TABLE: [Floor; 1] = [Floor { suite: Suite::Kills, assertion: "conditional", floors: [2, 5, 9] }];

fn report(scale: Scale) -> SuiteReport {
    SuiteReport::new(Suite::Kills, scale)
}

fn times(r: &mut SuiteReport, assertion: &str, n: u64) {
    for _ in 0..n {
        r.assert(assertion, true, || unreachable!("no detail is asked for when it holds"));
    }
}

fn line<'a>(text: &'a str, word: &str) -> &'a str {
    text.lines().find(|l| l.contains(word)).unwrap_or_else(|| panic!("no line with {word:?} in:\n{text}"))
}

fn has_numbers(line: &str, numbers: &[u64]) {
    let found: Vec<u64> = line.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect();
    assert!(numbers.iter().all(|n| found.contains(n)), "{numbers:?} in {line:?}");
}

// @spec NC-GYM-CARD-PROOF-138, NC-GYM-CARD-PROOF-139, NC-GYM-CARD-PROOF-456
#[test]
fn faults_are_counted_planned_and_landed_by_kind_and_one_that_did_not_land_fails_the_suite() {
    let mut r = report(Scale::Fast);
    for _ in 0..37 {
        r.fault("commit", true);
    }
    r.fault("restore", true);
    r.cases_passed = 38;
    assert!(r.passed_with(&[]));
    r.fault("commit", false);
    assert_eq!(r.faults["commit"], FaultCount { planned: 38, landed: 37 });
    assert_eq!(r.faults["restore"], FaultCount { planned: 1, landed: 1 });
    assert_eq!((r.cases_passed, r.cases_failed), (38, 0), "counted apart from the cases");
    assert!(!r.passed_with(&[]) && !r.passed());
    has_numbers(line(&r.render(), "commit"), &[38, 37]);
    has_numbers(line(&r.render(), "restore"), &[1]);
}

// @spec NC-GYM-CARD-PROOF-140, NC-GYM-CARD-PROOF-142
#[test]
fn an_assertion_below_its_floor_of_the_scale_fails_the_suite_and_every_count_is_printed() {
    for (scale, floor) in [(Scale::Fast, 2), (Scale::Release, 5), (Scale::Long, 9)] {
        let mut r = report(scale);
        times(&mut r, "conditional", floor - 1);
        assert!(!r.passed_with(&TABLE), "{scale:?}");
        times(&mut r, "conditional", 1);
        assert!(r.passed_with(&TABLE), "{scale:?}");
        assert_eq!(r.assertions["conditional"].evaluated, floor);
        has_numbers(line(&r.render(), "conditional"), &[floor]);
    }
    // One that was never evaluated at all is below its floor too; another suite's row does not count.
    assert!(!report(Scale::Fast).passed_with(&TABLE));
    assert!(SuiteReport::new(Suite::Sim, Scale::Fast).passed_with(&TABLE));
    // `--case` runs one case without floors.
    let mut one = report(Scale::Fast);
    one.single_case = true;
    assert!(one.passed_with(&TABLE));
}

// @spec NC-GYM-CARD-PROOF-458, NC-GYM-CARD-PROOF-141
#[test]
fn an_assertion_without_a_condition_must_be_evaluated_in_every_case() {
    let mut r = report(Scale::Fast);
    r.floor("always", 3);
    times(&mut r, "always", 2);
    assert!(!r.passed_with(&[]));
    times(&mut r, "always", 1);
    assert!(r.passed_with(&[]));
    assert_eq!(r.assertions["always"], AssertionCount { evaluated: 3, failed: 0, floor: 3 });
    // Neither a row nor a floor: nobody said how often it had to be made, so it proves nothing.
    times(&mut r, "undeclared", 1);
    assert!(!r.passed_with(&[]));
}

// @spec NC-GYM-CARD-PROOF-140
#[test]
fn a_failed_assertion_a_failed_case_or_a_recorded_failure_fails_the_suite() {
    let mut r = report(Scale::Fast);
    r.floor("always", 1);
    r.assert("always", false, || "case x: required 1, found 2".into());
    assert_eq!(r.assertions["always"], AssertionCount { evaluated: 1, failed: 1, floor: 1 });
    assert!(r.failures.iter().any(|f| f.contains("case x: required 1, found 2")) && r.render().contains("case x: required 1, found 2"));
    assert!(!r.passed_with(&[]));
    let mut r = report(Scale::Fast);
    r.cases_failed = 1;
    assert!(!r.passed_with(&[]));
    let mut r = report(Scale::Fast);
    r.failures.push("case y".into());
    assert!(!r.passed_with(&[]));
}

// @spec NC-GYM-CARD-PROOF-144
#[test]
fn lives_that_resumed_are_printed_apart_from_lives_that_started_at_record_0() {
    let mut r = report(Scale::Fast);
    (r.lives_resumed, r.lives_fresh) = (71, 13);
    let text = r.render();
    has_numbers(line(&text, "resumed"), &[71]);
    has_numbers(line(&text, "started at record 0"), &[13]);
}

// @spec NC-GYM-CARD-PROOF-138, NC-GYM-CARD-PROOF-140
#[test]
fn the_reports_of_two_threads_add_up() {
    let (mut a, mut b) = (report(Scale::Fast), report(Scale::Fast));
    a.fault("commit", true);
    b.fault("commit", false);
    b.fault("tick", true);
    a.floor("always", 2);
    times(&mut a, "always", 1);
    times(&mut b, "always", 1);
    (a.cases_passed, b.cases_passed, b.cases_failed, b.lives_resumed, b.lives_fresh) = (2, 3, 1, 4, 5);
    b.failures.push("case z".into());
    b.notes.push("a note".into());
    a.merge(b);
    assert_eq!(a.faults["commit"], FaultCount { planned: 2, landed: 1 });
    assert_eq!(a.faults["tick"], FaultCount { planned: 1, landed: 1 });
    assert_eq!(a.assertions["always"], AssertionCount { evaluated: 2, failed: 0, floor: 2 });
    assert_eq!((a.cases_passed, a.cases_failed, a.lives_resumed, a.lives_fresh), (5, 1, 4, 5));
    assert_eq!((a.failures, a.notes), (vec!["case z".to_string()], vec!["a note".to_string()]));
}

// @spec NC-GYM-CARD-PROOF-143
#[test]
fn every_conditional_assertion_of_the_table_has_a_floor_of_at_least_1_and_the_kill_checks_are_in_it() {
    for f in FLOORS {
        assert!(f.floors.iter().all(|&n| n >= 1), "{} {}", f.suite.name(), f.assertion);
    }
    for name in super::super::parent::assertion::CONDITIONAL {
        assert!(FLOORS.iter().any(|f| f.suite == Suite::Kills && f.assertion == name), "{name} has no floor for the suite kills");
    }
}

#[test]
fn a_suite_is_found_by_its_name_and_all_is_no_suite() {
    for s in Suite::ALL_IN_PROCESS.into_iter().chain([Suite::External, Suite::Mutants]) {
        assert_eq!(Suite::from_name(s.name()), Some(s));
    }
    assert_eq!(Suite::from_name("all"), None);
}
