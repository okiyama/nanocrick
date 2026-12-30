// lane: limit
//! Rules version 5 from the first record to the last table: the intake chain and `Settlement` over whole streams
//! (`docs/intent/gym/card-year/rules/mid-year-rule-design.md`).
//!
//! | File | Exercises |
//! |---|---|
//! | `request-limit/examples.rs` | K1 to K33 of `mid-year-rule-examples.md`, read from the page: every value of every table |
//! | `request-limit/vectors.rs` | the 124 streams of the third model: every slot, egress, the dead letters and their digests |
//! | `request-limit/invariants.rs` | VL1 to VL5 at every barrier of all these streams, and what a limit may not change |
//! | `request-limit/numbers.rs` | request numbers on both sides of 32,768 and up to 65,534 |
//! | `request-limit/host.rs` | the host around chain and handler, record by record, and the engine over the same records |
//!
//! No accepted manifest names version 5, so the run constants are built directly.

#[path = "request-limit/examples.rs"]
mod examples;
#[path = "request-limit/host.rs"]
mod host;
#[path = "request-limit/invariants.rs"]
mod invariants;
#[path = "request-limit/numbers.rs"]
mod numbers;
#[path = "request-limit/vectors.rs"]
mod vectors;
