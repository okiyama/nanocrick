//! nanocrick: a small, deterministic stream-processing and state engine.
//!
//! Records are fixed-width 128-byte [`WireRecord`]s and keyed state lives in 64-byte
//! [`StateSlot`]s, both laid out by the ABI in [`abi`]. A [`Pipeline`] validates every ingress
//! record, runs a chain of [`Operator`]s split into one or more stages joined by bounded rings,
//! writes egress and dead letters in input order, and commits the state at each CHECKPOINT record
//! into alternating A/B savepoint files verified by a SHA-256 Merkle tree, so a process killed at
//! any point resumes from the last committed epoch. The same input gives byte-identical egress,
//! dead letters and savepoints for every stage split, batch size and ring capacity, and a
//! savepoint restores under any stage split, and any operator chain, of its profile and slot count.
//!
//! This crate is the one to depend on. It re-exports the two crates that implement it:
//! `nanocrick-abi` (library name `nc_abi`, here [`abi`]) and `nanocrick-core` (library name
//! `nc_core`, whose modules appear here under the same names).
//!
//! # Quickstart
//!
//! A program brings its own records and state: an application layout id (`0x80..=0xFF`) names
//! its record payload and an application profile id (`0x8000..=0xFFFF`) its slot contents, and the
//! library carries both as opaque bytes. An operator declares the layout and profile it handles,
//! the slot bytes and `op_scratch` bytes it owns, and returns a verdict per record:
//!
//! ```
//! use bytemuck::{Pod, Zeroable};
//! use nanocrick::abi::{layout, profile, NC_ABI_VERSION};
//! use nanocrick::prelude::*;
//!
//! const ORDERS: u8 = layout::APP_FIRST; // payload bytes 0..4: units ordered (u32)
//! const CUSTOMER: u16 = profile::APP_FIRST; // the slot below
//!
//! #[repr(C)]
//! #[derive(Clone, Copy, Pod, Zeroable)]
//! struct Customer {
//!     orders: u64,
//!     units: u64,
//!     _unused: [u8; 48],
//! }
//!
//! /// Counts each customer's orders and units; emits the order that takes them past 100 units.
//! struct Loyalty;
//!
//! impl Operator for Loyalty {
//!     fn info(&self) -> OpInfo {
//!         OpInfo {
//!             name: "example.loyalty",
//!             abi_version: NC_ABI_VERSION,
//!             layout_id: ORDERS,
//!             profile_id: CUSTOMER,
//!             owned_slot_bytes: 0xFFFF, // slot bytes 0..16: `orders` and `units`
//!             owned_scratch_bytes: 0,
//!             algebra: Algebra::default(),
//!         }
//!     }
//!
//!     fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
//!         let units = u64::from(rec.payload_u32(0));
//!         let crossed = slot.update(|c: &mut Customer| {
//!             c.orders += 1;
//!             c.units += units;
//!             c.units > 100 && c.units - units <= 100
//!         });
//!         if crossed { EMIT } else { DROP }
//!     }
//! }
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let dir = std::env::temp_dir().join(format!("nanocrick-doc-{}", std::process::id()));
//! # std::fs::create_dir_all(&dir)?;
//! # std::fs::write(dir.join("in.bin"), [0u8; 0])?;
//! let pipeline = Pipeline::builder()
//!     .source(FileSource::open(&dir.join("in.bin"))?)
//!     .sink(FileSink::open(&dir.join("egress.bin"))?)
//!     .dlq(FileSink::open(&dir.join("dlq.bin"))?)
//!     .savepoint(dir.join("sp"))
//!     .layout(ORDERS)
//!     .profile(CUSTOMER)
//!     .slot_count(1024)
//!     .operators(vec![Box::new(Loyalty)])
//!     .build()?;
//! let report = pipeline.run()?;
//! assert_eq!(report.stop, StopReason::EndOfInput);
//! # std::fs::remove_dir_all(&dir)?;
//! # Ok(())
//! # }
//! ```
//!
//! `examples/quickstart.rs` runs this kind of operator over a file of records with a CHECKPOINT,
//! verifies the savepoint it commits and restarts from it. The catalogue layouts and profiles the
//! copybooks define (for example the fraud `ACCOUNT` profile, with typed accessors on
//! `SlotRef::account`) work the same way.
//!
//! # Features
//!
//! - `fs` (default): the file-backed A/B savepoint store, [`FileSource`] and [`FileSink`],
//!   savepoint `verify`, `inspect` and `export`, and the threaded [`Pipeline`]; it needs a Unix
//!   target (developed and tested on Linux x86-64). Without it the
//!   crate builds for `wasm32-unknown-unknown` and keeps the in-memory subset: [`StateTable`] and
//!   dirty bitmaps, host [`validate`]ion, the DLQ and egress record [`forms`], Merkle hashing and
//!   in-memory savepoint images (`savepoint::image`, `savepoint::validate_bytes`).
#![warn(missing_docs)]

// @spec NC-CORE-RT-060, NC-CORE-RT-061
pub use nc_abi as abi;

pub use nc_core::{error, forms, savepoint, state, validate, NcError};

#[cfg(feature = "fs")]
pub use nc_core::{cadence, pipeline, restore};

pub use nc_abi::{OpCtx, SavepointHeader, StateSlot, WireRecord};
pub use nc_core::state::{DirtyBitmap, StateTable};

#[cfg(feature = "fs")]
pub use nc_core::pipeline::{
    AccountRef, Algebra, FileSink, FileSource, MarkingTable, MarkingTickHandler, OpInfo, Operator, Pipeline,
    PipelineBuilder, RunReport, Sink, SlotRef, Source, StopReason, TickHandler, Verdict, DROP, EMIT, PASS, REJECT,
};

/// The crate README's code blocks, compiled as doctests (its quickstart is `no_run`: it reads
/// files from the working directory).
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

/// The items a pipeline program needs: `use nanocrick::prelude::*;`.
pub mod prelude {
    pub use crate::{NcError, OpCtx, StateSlot, StateTable, WireRecord};

    #[cfg(feature = "fs")]
    pub use crate::{
        Algebra, FileSink, FileSource, MarkingTable, MarkingTickHandler, OpInfo, Operator, Pipeline, RunReport,
        Sink, SlotRef, Source, StopReason, TickHandler, Verdict, DROP, EMIT, PASS, REJECT,
    };
}
