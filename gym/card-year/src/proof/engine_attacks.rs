// lane: proof-attacks
//! Attacks N1 to N13, and those of them that payments change (`proof-design.md` §10).
//!
//! Each attack is made twice: raw, against the pipeline `assemble` builds, and guarded, against
//! `card-year run`. The two have verdicts of their own. A raw half fails when the engine no longer shows
//! the documented behaviour, because the entry in `BREAKS.md` is then stale.
//!
//! | Module | Holds |
//! |---|---|
//! | [`edit`] | the altered streams |
//! | [`sides`] | how a raw and a guarded run are made, and what each leaves |
//! | [`judge`] | the table of assertions, and the counts of how often each was evaluated |
//! | [`cases`] | the cases that run in one process |
//! | [`pair`] | two processes on one directory (N11) |
//! | [`payments`] | the cases on a table with payments (§10.1) |

pub mod cases;
pub mod edit;
pub mod judge;
pub mod pair;
pub mod payments;
pub mod sides;

use super::pool::{guarded, run_cases};
use super::{ProofError, SuiteContext, SuiteReport};
use cases::{Case, CASES};
use judge::CaseEnd;
use pair::Pairing;
use sides::CardYear;

/// `attack engine` (PROOF-301 to PROOF-341, PROOF-495 to PROOF-508, PROOF-651 to PROOF-653).
// @spec NC-GYM-CARD-PROOF-301, NC-GYM-CARD-PROOF-302, NC-GYM-CARD-PROOF-303, NC-GYM-CARD-PROOF-506, NC-GYM-CARD-PROOF-507, NC-GYM-CARD-PROOF-753
pub fn engine(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let only = context.case.as_deref();
    let wanted: Vec<&Case> = CASES.iter().filter(|c| only.is_none_or(|id| id == c.id)).collect();
    if wanted.is_empty() {
        let ids: Vec<&str> = CASES.iter().map(|c| c.id).collect();
        return Err(ProofError::usage(format!("engine has no case {:?}; its cases are {}", only.unwrap_or_default(), ids.join(", "))));
    }
    // Those with processes of their own run alone, so that no other case takes the processors from a pair.
    let (pairs, in_process): (Vec<&Case>, Vec<&Case>) = wanted.into_iter().partition(|c| c.processes);
    let mut ends = run_cases(in_process, |case| run_case(case, context));
    ends.extend(pairs.into_iter().map(|case| run_case(case, context)));
    Ok(judge::report(context.scale, &ends, only))
}

/// Runs one case in a directory of its own. An error or a panic ends the case, not the suite.
fn run_case(case: &Case, context: &SuiteContext) -> CaseEnd {
    let mut end = CaseEnd { case: case.id, checks: Vec::new(), rounds: None, error: None };
    if let Err(e) = guarded(|| make_case(case, context, &mut end)) {
        end.error = Some(e.to_string());
    }
    end
}

fn make_case(case: &Case, context: &SuiteContext, end: &mut CaseEnd) -> Result<(), ProofError> {
    let scratch = super::determinism::empty_dir(&context.scratch, case.id)?;
    let binary = &context.binary;
    let pairing = |name| match name {
        "raw" => Ok(Pairing::Raw),
        "runs" => Ok(Pairing::Runs),
        "lives" => Ok(Pairing::Lives),
        _ => Err(ProofError::new(70, format!("case {} is in the table and has no code", case.id))),
    };
    if let Some(name) = case.id.strip_prefix("n11-overlap-") {
        end.checks = pair::overlap(case.id, pairing(name)?, binary, &scratch)?;
    } else if let Some(name) = case.id.strip_prefix("n11-together-") {
        let rounds = pair::together(case.id, pairing(name)?, binary, &scratch)?;
        end.checks.clone_from(&rounds.checks);
        end.rounds = Some(rounds);
    } else {
        end.checks = cases::run(case.id, &mut CardYear { binary: binary.clone() }, &scratch)?;
    }
    Ok(())
}
