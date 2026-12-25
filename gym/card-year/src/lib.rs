// lane: coordinator
//! The card year: a seeded, replayable year of synthetic US credit card accounts on nanocrick
//! (`docs/intent/gym/card-year/card-year-design.md`).
//!
//! | Module | Leaf | Holds |
//! |---|---|---|
//! | [`wire`] | `rules/` | codecs of the record and slot layouts, the id plan, constants |
//! | [`limits`] | `engine/`, `proof/` | what a process finds out before it works: standard output, memory, threads |
//! | [`ops`] | `engine/` | the intake operators |
//! | [`settle`] | `engine/` | the settlement tick handler |
//! | [`run`] | `engine/` | pipeline assembly, binding a run to its stream, start and resume |
//! | [`world`] | `world/` | the seeded generator, the manifest, `check` and `mutate` |
//! | [`proof`] | `proof/` | the digest, the probe, the kill schedule, sweeps, matrix, checker, comparison |

/// plant
pub fn plant(n: u32) -> bool { std::env::var("NC_PLANT").is_ok_and(|v| v == n.to_string()) }
pub mod limits;
pub mod ops;
pub mod proof;
pub mod run;
pub mod settle;
pub mod wire;
pub mod world;
