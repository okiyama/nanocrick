// lane: run-assemble
//! `assemble`, the one place where a card-year pipeline is built (`engine-design.md` §2, §5.1).

use super::Options;
use crate::settle::Settlement;
use crate::world::Manifest;
use nanocrick::savepoint::Storage;
use nanocrick::{NcError, Operator, Pipeline, Sink, Source, TickHandler};
use std::path::Path;

/// The four file seams of a pipeline (§5.1; RUN-012).
pub struct Seams<S, E, D, St> {
    /// The ingress.
    pub source: S,
    /// The egress sink.
    pub egress: E,
    /// The dead-letter sink.
    pub dlq: D,
    /// The savepoint store's file operations.
    pub storage: St,
}

/// Builds the pipeline of §2 and returns it. Opens no file, checks no file and takes no lock (§5.1;
/// RUN-001 to RUN-019, RUN-098 to RUN-100). `base` is the savepoint base path. `wrap_tick` is called once
/// with the run's `Settlement`; a caller without a wrapper passes `Ok`.
pub fn assemble<S, E, D, St, T, F>(
    manifest: &Manifest,
    options: &Options,
    base: &Path,
    seams: Seams<S, E, D, St>,
    wrap_tick: F,
) -> Result<Pipeline, NcError>
where
    S: Source + 'static,
    E: Sink + 'static,
    D: Sink + 'static,
    St: Storage + Send + 'static,
    T: TickHandler,
    F: FnOnce(Settlement) -> Result<T, NcError>,
{
    let _ = (manifest, options, base, wrap_tick);
    let Seams { source: _, egress: _, dlq: _, storage: _ } = seams;
    todo!()
}

/// The builder calls of §2 for a chain and a handler that are already made. [`assemble`] is the one caller
/// outside tests, which hand in a chain of their own.
#[allow(dead_code)] // called by `assemble` once that is implemented
fn build_with<S, E, D, St, T>(
    slot_count: u64,
    operators: Vec<Box<dyn Operator>>,
    options: &Options,
    base: &Path,
    seams: Seams<S, E, D, St>,
    tick: T,
) -> Result<Pipeline, NcError>
where
    S: Source + 'static,
    E: Sink + 'static,
    D: Sink + 'static,
    St: Storage + Send + 'static,
    T: TickHandler,
{
    let _ = (slot_count, operators, options, base, tick);
    let Seams { source: _, egress: _, dlq: _, storage: _ } = seams;
    todo!()
}

#[cfg(test)]
#[path = "assemble_tests.rs"]
mod tests;
