// lane: proof-attacks
//! The assertions of the engine attacks, and the proof that each was evaluated (`proof-design.md` §1.3, §10).

use super::super::evidence::breaks;
use super::super::{Scale, Suite, SuiteReport};
use super::cases::CASES;
use super::pair::{Pairing, Rounds};
use std::collections::BTreeMap;

/// How one case ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseEnd {
    /// The case id.
    pub case: &'static str,
    /// What it evaluated, the checks of its rounds included.
    pub checks: Vec<Check>,
    /// The rounds of two processes started at once, when it makes any.
    pub rounds: Option<Rounds>,
    /// Why it could not be made to its end.
    pub error: Option<String>,
}

/// Which half of an attack an assertion judges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// The pipeline of `assemble` alone.
    Raw,
    /// `card-year run`, or a life that goes through `start`.
    Guarded,
}

impl Side {
    const fn name(self) -> &'static str {
        match self {
            Side::Raw => "raw",
            Side::Guarded => "guarded",
        }
    }
}

/// One assertion of the suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Assertion {
    /// Its requirement line, `PROOF-<n>`; also its name in the report.
    pub spec: &'static str,
    /// The half it belongs to.
    pub side: Side,
    /// What it requires, in words.
    pub requires: &'static str,
    /// How often a whole run of the suite evaluates it, at the least: its floor.
    pub evaluations: u64,
    /// The entry of `BREAKS.md` it reproduces. When it fails, that entry is stale.
    pub reproduces: Option<&'static str>,
}

const fn raw(spec: &'static str, evaluations: u64, requires: &'static str) -> Assertion {
    Assertion { spec, side: Side::Raw, requires, evaluations, reproduces: None }
}

const fn guarded(spec: &'static str, evaluations: u64, requires: &'static str) -> Assertion {
    Assertion { side: Side::Guarded, ..raw(spec, evaluations, requires) }
}

/// A raw assertion that shows an entry of `BREAKS.md`.
const fn shows(entry: &'static str, spec: &'static str, evaluations: u64, requires: &'static str) -> Assertion {
    Assertion { reproduces: Some(entry), ..raw(spec, evaluations, requires) }
}

/// Every assertion of the suite.
pub const ASSERTIONS: &[Assertion] = &[
    guarded("PROOF-304", 2, "a stream with other amounts is refused with CARD-E-IMAGE-FOREIGN"),
    shows("B-002", "PROOF-305", 2, "the bare engine goes on over a stream with other amounts"),
    shows("B-002", "PROOF-497", 1, "and leaves the sinks of neither stream"),
    guarded("PROOF-306", 3, "a flipped bit in a committed sink shows in the digest alone"),
    guarded("PROOF-307", 2, "zeros in a committed sink show in the digest alone"),
    guarded("PROOF-308", 5, "compare names the first damaged record"),
    shows("B-003", "PROOF-498", 5, "the bare engine keeps the damaged bytes and returns success"),
    raw("PROOF-309", 1, "a forged epoch with a stale CRC is dead-lettered and later epochs commit"),
    shows("B-004", "PROOF-310", 2, "an accepted epoch of 2^63 dead-letters every later CHECKPOINT"),
    raw("PROOF-311", 4, "a restart after epoch 2^63 commits nothing"),
    guarded("PROOF-312", 3, "a forged epoch in the middle fails the last epoch or the barrier list"),
    guarded("PROOF-313", 3, "a forged last epoch fails the last epoch or the barrier list"),
    raw("PROOF-499", 1, "a stale forged last CHECKPOINT leaves the epoch before it as the last"),
    raw("PROOF-500", 2, "an accepted forged last CHECKPOINT leaves 2^63 as the last epoch"),
    guarded("PROOF-314", 1, "lost images are refused with CARD-E-IMAGES-LOST"),
    shows("B-006", "PROOF-315", 1, "without images the bare engine starts over to the right outputs"),
    guarded("PROOF-316", 2, "lost images over a shortened ingress are refused with CARD-E-IMAGES-LOST"),
    shows("B-006", "PROOF-317", 1, "without images and the consumed ingress the committed egress is gone"),
    guarded("PROOF-318", 2, "one remaining image is resumed to the right outputs"),
    raw("PROOF-501", 2, "the bare engine resumes from the remaining image to the right outputs"),
    guarded("PROOF-319", 1, "a stream with another N is refused with CARD-E-IMAGE-FOREIGN"),
    raw("PROOF-320", 1, "the bare engine refuses another N with NC-E-SAVEPOINT-CONFIG"),
    guarded("PROOF-321", 2, "a short sink is refused with NC-E-SINK-SHORT"),
    raw("PROOF-502", 2, "the bare engine refuses a short sink with NC-E-SINK-SHORT"),
    guarded("PROOF-322", 2, "a stream without its final CHECKPOINT is refused with CARD-E-STREAM-END"),
    raw("PROOF-323", 1, "without the final CHECKPOINT egress runs ahead of the export"),
    guarded("PROOF-324", 1, "a cut ingress is refused with CARD-E-STREAM-END"),
    raw("PROOF-325", 1, "the bare engine ends a cut ingress with NC-E-INPUT-TRUNCATED"),
    shows("B-007", "PROOF-326", 1, "a leg without its CRC is dead-lettered with reason 11"),
    guarded("PROOF-503", 1, "the leg without its CRC gives the outputs of the bare run"),
    shows("B-007", "PROOF-327", 1, "a TICK that goes back is ignored and counted"),
    guarded("PROOF-504", 1, "the TICK that goes back gives the outputs of the bare run"),
    shows("B-008", "PROOF-328", 1, "an END_OF_STREAM in the middle ends the bare run with success"),
    guarded("PROOF-329", 1, "an END_OF_STREAM in the middle fails the check RecordsRead"),
    raw("PROOF-330", 12, "the oracle agrees on every slot at every barrier and on both sinks"),
    shows("B-001", "PROOF-331", 1, "two bare processes leave egress with records twice and others missing"),
    raw("PROOF-505", 2, "every bare process that ends returns success"),
    guarded("PROOF-332", 1, "a second run beside a paused one exits 75 and changes nothing"),
    guarded("PROOF-333", 1, "the paused run finishes with the reference digest"),
    guarded("PROOF-334", 1, "a second life is refused by the lock of start and changes nothing"),
    guarded("PROOF-751", 1, "the paused life finishes with the reference digest"),
    guarded("PROOF-335", 40, "of two processes started at once the one not refused exits 0"),
    guarded("PROOF-336", 40, "the run after a round has the reference digest"),
    shows("B-009", "PROOF-339", 1, "the bare engine resumes from an untagged image"),
    guarded("PROOF-340", 1, "an untagged image is refused with CARD-E-IMAGE-UNTAGGED, which names --fresh"),
    guarded("PROOF-341", 1, "run --fresh gives what the oracle predicts"),
    shows("B-012", "PROOF-651", 1, "the bare engine resumes from an image of epoch 0 to the right outputs"),
    shows("B-012", "PROOF-652", 1, "with a moved offset too, and the approval jumped over is not in egress"),
    guarded("PROOF-653", 4, "an image of epoch 0 is refused with CARD-E-IMAGE-FOREIGN"),
    shows("B-012", "PROOF-920", 1, "a payment jumped over is credited nowhere and marks the account, and the sinks are right"),
    shows("B-012", "PROOF-921", 1, "a payment read again changes nothing"),
    shows("B-002", "PROOF-922", 1, "a payment waiting in the image of another stream shows in the table and in neither sink"),
    raw("PROOF-923", 1, "a payment after the last CHECKPOINT is lost, and the sinks are as long as the export says"),
    shows("B-006", "PROOF-1133", 1, "without images and the consumed ingress a payment is gone, and the sinks are right"),
];

fn assertion(spec: &str) -> Option<&'static Assertion> {
    ASSERTIONS.iter().find(|a| a.spec == spec)
}

/// One evaluation of an assertion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// The case id.
    pub case: &'static str,
    /// [`Assertion::spec`].
    pub assertion: &'static str,
    /// Whether it held.
    pub holds: bool,
    /// Required and found, when it did not. For a raw half that names a break it says that the entry is stale.
    pub detail: String,
}

impl Check {
    /// The evaluation of `spec`, `Err` being what was required and what was found.
    pub(super) fn of(case: &'static str, spec: &'static str, verdict: Result<(), String>) -> Check {
        let detail = match (&verdict, assertion(spec)) {
            (Ok(()), _) => String::new(),
            (Err(why), Some(Assertion { reproduces: Some(entry), .. })) => {
                format!("{why}; the bare engine does not show {entry} here, so that entry of BREAKS.md is stale")
            }
            (Err(why), _) => why.clone(),
        };
        Check { case, assertion: spec, holds: verdict.is_ok(), detail }
    }
}

/// The assertions a case evaluated less often than its row of [`super::cases::CASES`] says, each with the case and both numbers.
pub fn missing(checks: &[Check]) -> Vec<String> {
    CASES.iter().flat_map(|case| missing_of(case.id, checks)).collect()
}

fn missing_of(id: &str, checks: &[Check]) -> Vec<String> {
    let wanted = CASES.iter().filter(|c| c.id == id).flat_map(|c| c.assertions);
    let made = |spec: &str| checks.iter().filter(|c| c.case == id && c.assertion == spec).count() as u64;
    wanted.filter(|(spec, n)| made(spec) < *n).map(|(spec, n)| format!("{id}: {spec} required {n} times, evaluated {} times", made(spec))).collect()
}

/// The verdict of each half of each case, one line per half that was evaluated: case id, `raw` or `guarded`,
/// `ok` or `FAILED`, the counts, and the entry of `BREAKS.md` it shows, or does not show when it failed.
// @spec NC-GYM-CARD-PROOF-827
pub fn halves(checks: &[Check]) -> Vec<String> {
    let mut lines = Vec::new();
    for case in CASES {
        for side in [Side::Raw, Side::Guarded] {
            let of_half = |c: &&Check| c.case == case.id && assertion(c.assertion).is_some_and(|a| a.side == side);
            let half: Vec<&Check> = checks.iter().filter(of_half).collect();
            if half.is_empty() {
                continue;
            }
            let held = half.iter().filter(|c| c.holds).count();
            let verdict = if held == half.len() { "ok" } else { "FAILED" };
            let shows = if held == half.len() { "shows" } else { "does not show" };
            let entry = half.iter().find_map(|c| assertion(c.assertion)?.reproduces).map_or(String::new(), |entry| format!(", {shows} {entry} of BREAKS.md"));
            lines.push(format!("{} {}: {verdict}, {held} of {} checks held{entry}", case.id, side.name(), half.len()));
        }
    }
    lines
}

/// What the `Reproduce` fields of `BREAKS.md` cite wrongly: a case that this suite does not have or that does not
/// show the entry it stands in, and a printed `shows B-nnn` that names no entry or another one.
// @spec NC-GYM-CARD-PROOF-825, NC-GYM-CARD-PROOF-826
pub fn dangling(text: &str) -> Vec<String> {
    let entries = breaks(text);
    let mut wrong = Vec::new();
    for entry in &entries {
        let words: Vec<&str> = entry.fields.get("Reproduce").map_or("", String::as_str).split_whitespace().map(|w| w.trim_matches(['`', ',', ';', '.', '(', ')'])).collect();
        let mut suite = Suite::Engine.name();
        for pair in words.windows(2) {
            match pair[0] {
                "attack" => suite = pair[1],
                // The other suites have cases of their own.
                "--case" if suite == Suite::Engine.name() => match CASES.iter().find(|case| case.id == pair[1]) {
                    None => wrong.push(format!("{}: `attack engine` has no case {}", entry.id, pair[1])),
                    Some(case) if !case.assertions.iter().any(|(spec, _)| assertion(spec).and_then(|a| a.reproduces) == Some(entry.id.as_str())) => {
                        wrong.push(format!("{}: the case {} does not show this entry", entry.id, case.id));
                    }
                    Some(_) => {}
                },
                "shows" if pair[1].starts_with("B-") && pair[1] != entry.id => {
                    let what = if entries.iter().any(|e| e.id == pair[1]) { "another entry" } else { "no entry" };
                    wrong.push(format!("{}: `shows {}` names {what}", entry.id, pair[1]));
                }
                _ => {}
            }
        }
    }
    wrong
}

/// The suite's report. `only` is `--case`: then no other case is missed.
// @spec NC-GYM-CARD-PROOF-338, NC-GYM-CARD-PROOF-506, NC-GYM-CARD-PROOF-508, NC-GYM-CARD-PROOF-524, NC-GYM-CARD-PROOF-750, NC-GYM-CARD-PROOF-753
pub fn report(scale: Scale, ends: &[CaseEnd], only: Option<&str>) -> SuiteReport {
    let mut report = SuiteReport::new(Suite::Engine, scale);
    let mut floors: BTreeMap<&str, u64> = BTreeMap::new();
    for case in CASES.iter().filter(|c| only.is_none_or(|id| id == c.id)) {
        for (spec, n) in case.assertions {
            let floor = floors.entry(spec).or_default();
            *floor = floor.wrapping_add(*n);
        }
        let again = format!("card-year attack engine --case {}", case.id);
        let mut wrong = Vec::new();
        match ends.iter().find(|end| end.case == case.id) {
            None => wrong.push(format!("{}: the case was not run; {again}", case.id)),
            Some(end) => {
                for check in &end.checks {
                    report.assert(check.assertion, check.holds, || format!("{}: {}: {}; {again}", case.id, check.assertion, check.detail));
                }
                wrong.extend(end.error.iter().map(|e| format!("{}: ended by an error: {e}; {again}", case.id)));
                wrong.extend(missing_of(case.id, &end.checks).into_iter().map(|m| format!("{m}; {again}")));
                wrong.extend(judge_rounds(&mut report, case.id, end.rounds.as_ref()));
            }
        }
        if wrong.is_empty() && ends.iter().any(|end| end.case == case.id && end.checks.iter().all(|c| c.holds)) {
            report.cases_passed = report.cases_passed.wrapping_add(1);
        } else {
            report.cases_failed = report.cases_failed.wrapping_add(1);
        }
        report.failures.extend(wrong);
    }
    report.single_case = only.is_some();
    if only.is_none() {
        for (spec, n) in floors {
            report.floor(spec, n);
        }
    }
    let checks: Vec<Check> = ends.iter().flat_map(|end| end.checks.iter().cloned()).collect();
    report.notes.extend(halves(&checks));
    report
}

/// Counts the rounds of a case as faults and gives what is wrong with them as a whole.
fn judge_rounds(report: &mut SuiteReport, id: &str, rounds: Option<&Rounds>) -> Vec<String> {
    let overlap = id.strip_prefix("n11-overlap-");
    if let Some(pairing) = overlap {
        let landed = report.assertions.contains_key(if pairing == "raw" { "PROOF-331" } else if pairing == "runs" { "PROOF-332" } else { "PROOF-334" });
        report.fault(&format!("overlap of two processes, {pairing}"), landed);
    }
    if !id.starts_with("n11-together-") {
        return Vec::new();
    }
    let Some(rounds) = rounds else { return vec![format!("{id}: no round of two processes started at once was made")] };
    report.notes.push(rounds.line());
    let mut wrong: Vec<String> = rounds.broken.iter().map(|b| format!("{id}: {b}")).collect();
    if rounds.planned == 0 || !rounds.complete() {
        wrong.push(format!("{id}: {} rounds were planned: {}", rounds.planned, rounds.line()));
    }
    if rounds.pairing != Pairing::Raw {
        for n in 0..rounds.planned {
            report.fault(&format!("two processes at once, {}", rounds.pairing.name()), n < rounds.landed);
        }
    }
    wrong
}
