// lane: coordinator
//! `ops`: the intake chain `card.edge`, `card.network`, `card.issuer`, from rules version 5 on with `card.limit` before the last
//! (`docs/intent/gym/card-year/engine/engine-design.md` §3).
//!
//! Short ids in this module: `OPS-001` is `NC-GYM-CARD-ENGINE-OPS-001`.

pub mod chain;
pub mod edge;
pub mod issuer;
pub mod limit;
pub mod network;

pub use chain::chain;
pub use edge::CardEdge;
pub use issuer::CardIssuer;
pub use limit::CardLimit;
pub use network::CardNetwork;
