// lane: ops
//! The intake operators `card.edge`, `card.network`, `card.limit` and `card.issuer` (`engine-design.md` §3) against
//! facet OPS of the engine leaf, the application checks of facet WIRE and facet AUTH of the rules leaf.
//!
//! | File | Exercises |
//! |---|---|
//! | `ops/declarations.rs` | the chain, the declarations, what the sources may not contain |
//! | `ops/edge.rs` | `card.edge`: each application check, one deviation at a time |
//! | `ops/network.rs` | `card.network`: the route result |
//! | `ops/issuer.rs` | `card.issuer` called directly: slot writes, verdicts, wrapping, exact bounds |
//! | `ops/intake.rs` | the three of versions 1 to 4 in their order, one leg at a time: facet AUTH |
//! | `ops/payments.rs` | rules version 2: a `PAYMENT` in each operator, in the chain and in the engine; what version 1 makes of it |
//! | `ops/expiry.rs` | rules version 4: nothing of it is decided at intake |
//! | `ops/limit.rs` | rules version 5: the request limit in each operator, in the chain of four and in the engine |
//! | `ops/obligations.rs` | what holds for every operator on any record and any slot |
//! | `ops/pipeline.rs` | the chain in the engine: egress, dead letters, ownership verification |
//! | `ops/support.rs` | records, slots and the id plan, written out from the rules and not taken from `wire` |

#[path = "ops/declarations.rs"]
mod declarations;
#[path = "ops/edge.rs"]
mod edge;
#[path = "ops/expiry.rs"]
mod expiry;
#[path = "ops/intake.rs"]
mod intake;
#[path = "ops/issuer.rs"]
mod issuer;
#[path = "ops/limit.rs"]
mod limit;
#[path = "ops/network.rs"]
mod network;
#[path = "ops/obligations.rs"]
mod obligations;
#[path = "ops/overtaken.rs"]
mod overtaken;
#[path = "ops/payments.rs"]
mod payments;
#[path = "ops/pipeline.rs"]
mod pipeline;
#[path = "ops/support.rs"]
mod support;
