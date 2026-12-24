// lane: proof-core
//! `card-year attack`: runs suites one after another, prints their reports and records them
//! (`proof-design.md` §1.3, §2, §12.2).

use super::args::AttackArgs;
use super::suite::{Suite, SuiteContext, SuiteReport};
use super::{CommandEnd, ProofError};
use std::io::Write;

/// Runs one suite: the one place that maps a [`Suite`] to its function.
pub fn run_suite(suite: Suite, context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    match suite {
        Suite::Kills => super::kills::kills(context),
        Suite::Barriers => super::barriers::barriers(context),
        Suite::Sim => super::sim::sim(context),
        Suite::Power => super::power::power(context),
        Suite::Matrix => super::matrix::matrix(context),
        Suite::Invariants => super::check::invariants(context),
        Suite::Oracle => super::compare::oracle(context),
        Suite::Determinism => super::determinism::determinism(context),
        Suite::Engine => super::engine_attacks::engine(context),
        Suite::External => super::external::external(context),
        Suite::Mutants => super::mutants::mutants(context),
    }
}

/// `card-year attack SUITE…`.
pub fn attack(args: &AttackArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, out);
    todo!()
}
