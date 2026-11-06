//! nanocrick zero-ETL ingress (`NC-INGRESS`, `docs/intent/ingress/ingress-design.md`).
//!
//! A declarative [`Mapping`] (`mapping.yaml`) turns each JSON Lines line ([`JsonlSource`]) or
//! Parquet row ([`ParquetSource`]) into one 128-byte `WireRecord`. Strings become fixed-width
//! integers (xxHash64, or a dense interner persisted in `interner.bin`), and with `coat_check`
//! every accepted unit's bytes go to an append-only `slab.bin`, the record carrying a 16-byte
//! [`CoatTicket`]. [`ClaimTicketEgress`] turns the engine's egress back into the original
//! objects with a `"nanocrick"` member. Both adapters implement `nc_core::pipeline::Source`.

#![warn(missing_docs)]

pub mod cli;
mod egress;
mod engine;
mod error;
mod eval;
mod json;
mod jsonl;
mod mapping;
mod parquet;
pub mod storage;
mod ticket;

pub use egress::{Claim, ClaimTicketEgress, EmitStats};
pub use engine::{IngestStats, IngressConfig};
pub use error::exit_code;
pub use eval::{rfc3339_ns, xxh64};
pub use jsonl::{JsonlInput, JsonlSource};
pub use mapping::{IntTy, Mapping, TsUnit};
pub use parquet::ParquetSource;
pub use ticket::CoatTicket;
