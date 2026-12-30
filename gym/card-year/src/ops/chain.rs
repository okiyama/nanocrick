// lane: ops
//! The intake chain in its order (`engine-design.md` §2, §3).

use crate::ops::{CardEdge, CardIssuer, CardLimit, CardNetwork};
use crate::wire::RunConstants;
use nanocrick::Operator;

/// Number of operators in the chain of a rules version, which a partition splits (§2).
pub const fn chain_len(rules_version: u32) -> usize {
    if rules_version >= 5 {
        4
    } else {
        3
    }
}

/// `[card.edge, card.network, card.issuer]`, from rules version 5 on `[card.edge, card.network, card.limit, card.issuer]`,
/// each with its copy of the run constants (§2, §3; OPS-001, OPS-056). `run::assemble` is the one caller outside tests.
/// None of them reads the term of a hold (§3; OPS-055).
// @spec NC-GYM-CARD-ENGINE-OPS-001, NC-GYM-CARD-ENGINE-OPS-055, NC-GYM-CARD-ENGINE-OPS-056
pub fn chain(constants: &RunConstants) -> Vec<Box<dyn Operator>> {
    let mut operators: Vec<Box<dyn Operator>> = vec![Box::new(CardEdge::new(*constants)), Box::new(CardNetwork::new(*constants))];
    if constants.rules_version() >= 5 {
        operators.push(Box::new(CardLimit::new(*constants)));
    }
    operators.push(Box::new(CardIssuer::new(*constants)));
    operators
}
