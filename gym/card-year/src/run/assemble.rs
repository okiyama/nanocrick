// lane: run-assemble
//! `assemble`, the one place where a card-year pipeline is built (`engine-design.md` §2, §5.1).

use super::{applied_constants, Options, Topology};
use crate::ops::chain;
use crate::settle::Settlement;
use crate::wire::{LAYOUT_ID, PROFILE_ID};
use crate::world::Manifest;
use nanocrick::savepoint::Storage;
use nanocrick::{NcError, Operator, Pipeline, Sink, Source, TickHandler};
use std::path::Path;

pub mod addressed;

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
/// with the run's `Settlement`; a caller without a wrapper passes `Ok`. The source is given to the engine inside
/// the wrapper that tells `Settlement` which approvals the records address (§4.1).
// @spec NC-GYM-CARD-ENGINE-RUN-001, NC-GYM-CARD-ENGINE-RUN-002, NC-GYM-CARD-ENGINE-RUN-003, NC-GYM-CARD-ENGINE-RUN-004, NC-GYM-CARD-ENGINE-RUN-011, NC-GYM-CARD-ENGINE-RUN-012, NC-GYM-CARD-ENGINE-RUN-013, NC-GYM-CARD-ENGINE-RUN-016, NC-GYM-CARD-ENGINE-RUN-018, NC-GYM-CARD-ENGINE-RUN-019, NC-GYM-CARD-ENGINE-RUN-098, NC-GYM-CARD-ENGINE-RUN-100, NC-GYM-CARD-ENGINE-RUN-143, NC-GYM-CARD-ENGINE-RUN-145, NC-GYM-CARD-ENGINE-RUN-210, NC-GYM-CARD-ENGINE-RUN-212, NC-GYM-CARD-ENGINE-RUN-214, NC-GYM-CARD-ENGINE-RUN-215, NC-GYM-CARD-ENGINE-RUN-221, NC-GYM-CARD-ENGINE-RUN-226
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
    assemble_witnessed(manifest, options, base, seams, wrap_tick).map(|(pipeline, _)| pipeline)
}

/// [`assemble`] with the topology the engine's builder was given, noted at the builder calls and not read from
/// `options`; `None` stands for the engine's default.
// @spec NC-GYM-CARD-PROOF-810
pub fn assemble_witnessed<S, E, D, St, T, F>(
    manifest: &Manifest,
    options: &Options,
    base: &Path,
    seams: Seams<S, E, D, St>,
    wrap_tick: F,
) -> Result<(Pipeline, Topology), NcError>
where
    S: Source + 'static,
    E: Sink + 'static,
    D: Sink + 'static,
    St: Storage + Send + 'static,
    T: TickHandler,
    F: FnOnce(Settlement) -> Result<T, NcError>,
{
    let constants = applied_constants(manifest, options)?;
    let Seams { source, egress, dlq, storage } = seams;
    let (source, settlement) = Settlement::with_source(constants, source);
    let tick = wrap_tick(settlement)?;
    build_with(constants.slot_count(), chain(&constants), options, base, Seams { source, egress, dlq, storage }, tick)
}

/// The builder calls of §2 for a chain and a handler that are already made, and the topology they passed on.
/// [`assemble_witnessed`] is the one caller outside tests, which hand in a chain of their own.
// @spec NC-GYM-CARD-ENGINE-RUN-007, NC-GYM-CARD-ENGINE-RUN-008, NC-GYM-CARD-ENGINE-RUN-009, NC-GYM-CARD-ENGINE-RUN-010, NC-GYM-CARD-ENGINE-RUN-014
fn build_with<S, E, D, St, T>(
    slot_count: u64,
    operators: Vec<Box<dyn Operator>>,
    options: &Options,
    base: &Path,
    seams: Seams<S, E, D, St>,
    tick: T,
) -> Result<(Pipeline, Topology), NcError>
where
    S: Source + 'static,
    E: Sink + 'static,
    D: Sink + 'static,
    St: Storage + Send + 'static,
    T: TickHandler,
{
    let topology = &options.topology;
    let verify_ownership = topology.verify_ownership;
    let mut given = Topology { verify_ownership, ..Topology::default() };
    let mut builder = Pipeline::builder()
        .layout(LAYOUT_ID)
        .profile(PROFILE_ID)
        .slot_count(slot_count)
        .operators(operators)
        .verify_ownership(verify_ownership)
        .tick_handler(tick)
        .source(seams.source)
        .sink(seams.egress)
        .dlq(seams.dlq)
        .storage(seams.storage)
        .savepoint(base);
    // A value not given is left to the engine, so its default is written down nowhere here.
    if let Some(sizes) = &topology.partition {
        builder = builder.partition(sizes);
        given.partition = Some(sizes.clone());
    }
    if let Some(records) = topology.batch_size {
        builder = builder.batch_size(records);
        given.batch_size = Some(records);
    }
    if let Some(records) = topology.ring_capacity {
        builder = builder.ring_capacity(records);
        given.ring_capacity = Some(records);
    }
    if let Some(epoch) = options.stop_at_epoch {
        builder = builder.stop_at_epoch(epoch);
    }
    Ok((builder.build()?, given))
}

#[cfg(test)]
#[path = "assemble_tests.rs"]
mod tests;
