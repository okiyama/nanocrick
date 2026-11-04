//! nanocrick: a small, deterministic stream-processing and state engine.
//!
//! Records are fixed-width 128-byte [`WireRecord`]s and keyed state lives in 64-byte
//! [`StateSlot`]s, both laid out by the ABI in [`abi`]. A [`Pipeline`] validates every ingress
//! record, runs a chain of [`Operator`]s split into one or more stages joined by bounded rings,
//! writes egress and dead letters in input order, and commits the state at each CHECKPOINT record
//! into alternating A/B savepoint files verified by a SHA-256 Merkle tree, so a process killed at
//! any point resumes from the last committed epoch. The same input gives byte-identical egress,
//! dead letters and savepoints for every stage split, batch size and ring capacity. (The
//! repository also holds unreleased Go and Elixir reference runtimes that write the same bytes for
//! the built-in layouts.)
//!
//! This crate is the one to depend on. It re-exports the two crates that implement it:
//! `nanocrick-abi` (library name `nc_abi`, here [`abi`]) and `nanocrick-core` (library name
//! `nc_core`, whose modules appear here under the same names).
//!
//! # Quickstart
//!
//! An operator declares the layout and slot profile it handles, the slot bytes and `op_scratch`
//! bytes it owns, and returns a verdict per record:
//!
//! ```
//! use nanocrick::abi::{layout, profile, NC_ABI_VERSION};
//! use nanocrick::prelude::*;
//!
//! /// Sums each account's spend and emits the record that takes the total past a limit.
//! struct SpendLimit {
//!     limit_cents: i64,
//! }
//!
//! impl Operator for SpendLimit {
//!     fn info(&self) -> OpInfo {
//!         OpInfo {
//!             name: "example.spend_limit",
//!             abi_version: NC_ABI_VERSION,
//!             layout_id: layout::FRAUD_AUTH,
//!             profile_id: profile::ACCOUNT,
//!             // `total_spend_cents` (bytes 0..7) and `risk_flags[0]` (byte 32).
//!             owned_slot_bytes: 0x0000_0001_0000_00FF,
//!             owned_scratch_bytes: 0,
//!             algebra: Algebra::default(),
//!         }
//!     }
//!
//!     fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
//!         let account = slot.account();
//!         let total = account.total_spend_cents().wrapping_add(rec.primary_value);
//!         account.set_total_spend_cents(total);
//!         if total > self.limit_cents && account.risk_flag(0) == 0 {
//!             account.set_risk_flag(0, 1);
//!             EMIT
//!         } else {
//!             DROP
//!         }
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
//!     .layout(layout::FRAUD_AUTH)
//!     .profile(profile::ACCOUNT)
//!     .slot_count(1024)
//!     .operators(vec![Box::new(SpendLimit { limit_cents: 10_000 })])
//!     .build()?;
//! let report = pipeline.run()?;
//! assert_eq!(report.stop, StopReason::EndOfInput);
//! # std::fs::remove_dir_all(&dir)?;
//! # Ok(())
//! # }
//! ```
//!
//! `examples/quickstart.rs` runs this operator over a file of records with a CHECKPOINT and
//! verifies the savepoint it commits.
//!
//! # Features
//!
//! - `fs` (default): the file-backed A/B savepoint store, [`FileSource`] and [`FileSink`],
//!   savepoint `verify`, `inspect` and `export`, and the threaded [`Pipeline`]. Without it the
//!   crate builds for `wasm32-unknown-unknown` and keeps the in-memory subset: [`StateTable`] and
//!   dirty bitmaps, host [`validate`]ion, the DLQ and egress record [`forms`], Merkle hashing and
//!   in-memory savepoint images (`savepoint::image`, `savepoint::validate_bytes`).
#![warn(missing_docs)]

pub use nc_abi as abi;

pub use nc_core::{error, forms, savepoint, state, validate, NcError};

#[cfg(feature = "fs")]
pub use nc_core::{cadence, pipeline, restore};

pub use nc_abi::{OpCtx, SavepointHeader, StateSlot, WireRecord};
pub use nc_core::state::{DirtyBitmap, StateTable};

#[cfg(feature = "fs")]
pub use nc_core::pipeline::{
    AccountRef, Algebra, FileSink, FileSource, OpInfo, Operator, Pipeline, PipelineBuilder, RunReport, Sink, SlotRef,
    Source, StopReason, TickHandler, Verdict, DROP, EMIT, PASS, REJECT,
};

/// The items a pipeline program needs: `use nanocrick::prelude::*;`.
pub mod prelude {
    pub use crate::{NcError, OpCtx, StateSlot, StateTable, WireRecord};

    #[cfg(feature = "fs")]
    pub use crate::{
        Algebra, FileSink, FileSource, OpInfo, Operator, Pipeline, RunReport, Sink, SlotRef, Source, StopReason,
        TickHandler, Verdict, DROP, EMIT, PASS, REJECT,
    };
}
