// lane: ops
//! The intake chain in its order (`engine-design.md` §2, §3).

use crate::ops::{CardEdge, CardIssuer, CardNetwork};
use crate::wire::RunConstants;
use nanocrick::Operator;

/// Number of operators in the chain, which a partition splits (§2).
pub const CHAIN_LEN: usize = 3;

/// `[card.edge, card.network, card.issuer]`, each with its copy of the run constants (§2, §3; OPS-001).
/// `run::assemble` is the one caller outside tests. None of the three reads the term of a hold (§3; OPS-055).
// @spec NC-GYM-CARD-ENGINE-OPS-001, NC-GYM-CARD-ENGINE-OPS-055
pub fn chain(constants: &RunConstants) -> Vec<Box<dyn Operator>> {
    vec![Box::new(CardEdge::new(*constants)), Box::new(CardNetwork::new(*constants)), Box::new(CardIssuer::new(*constants))]
}
