// lane: coordinator
//! `settle`: the settlement step as the engine's tick handler
//! (`docs/intent/gym/card-year/engine/engine-design.md` §4).
//!
//! Short ids in this module: `TICK-001` is `NC-GYM-CARD-ENGINE-TICK-001`.

pub mod settlement;

pub use settlement::Settlement;
