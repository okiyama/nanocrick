//! `nc-petri`: a dish of cells laid over the display one to one (petri-design).
//!
//! Every cell of the `W × H` grid is one 64-byte slot of a `nanocrick` `StateTable`. The
//! simulation is one `Pipeline` whose single operator applies the viewer's `SEED` commands and
//! whose tick handler (`PetriRules`) spawns one creature per tick at the bottom-left corner and
//! runs the cell rules over the live cells in ascending slot order; the savepoint is the picture.
#![allow(clippy::new_without_default)]

pub mod bitmap;
pub mod cli;
pub mod colour;
pub mod command;
pub mod consts;
pub mod controls;
pub mod frames;
pub mod observe;
pub mod png;
pub mod prng;
pub mod render;
pub mod rules;
pub mod slots;
pub mod source;
pub mod zoo;

pub use slots::CellSlot;
