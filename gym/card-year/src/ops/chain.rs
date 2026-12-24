// lane: ops
//! The intake chain in its order (`engine-design.md` §2, §3).

use crate::wire::RunConstants;
use nanocrick::Operator;

/// Number of operators in the chain, which a partition splits (§2).
pub const CHAIN_LEN: usize = 3;

/// `[card.edge, card.network, card.issuer]`, each with its copy of the run constants (§2, §3; OPS-001).
/// `run::assemble` is the one caller outside tests.
pub fn chain(constants: &RunConstants) -> Vec<Box<dyn Operator>> {
    let _ = constants;
    todo!()
}
