//! `nc-ants`: two ant colonies in nanocrick slots (ants-design).
//!
//! Every ant is one 64-byte slot of a `nanocrick` `StateTable`. The simulation is one
//! `Pipeline` whose single operator applies viewer and generator commands, and whose tick handler
//! (`AntRules`) runs the rule stages over the whole table; the savepoint is the whole simulation.
#![allow(clippy::new_without_default)]

pub mod cli;
pub mod command;
pub mod consts;
pub mod controls;
pub mod dvr;
pub mod frames;
pub mod grid;
pub mod prng;
pub mod render;
pub mod rules;
pub mod slots;
pub mod source;
pub mod zoo;

pub use consts::{Params, RuleSet, RunConsts};
pub use controls::Controls;
pub use slots::{AntSlot, WorldSlot};
