// lane: proof-matrix
//! A run in memory: `assemble` over in-memory source, sinks and storage (`proof-design.md` §7). The suites
//! `matrix`, `invariants` and `oracle` use it.

use super::epochs::Epochs;
use super::image::Image;
use super::ProofError;
use crate::run::Topology;
use crate::world::Manifest;
use nanocrick::{RunReport, WireRecord};
use std::sync::Arc;

/// Everything a run in memory leaves.
#[derive(Clone)]
pub struct MemoryRun {
    /// The engine's report.
    pub report: RunReport,
    /// Egress bytes.
    pub egress: Vec<u8>,
    /// DLQ bytes.
    pub dlq: Vec<u8>,
    /// The export of the newest valid image, empty when there is none.
    pub export: Vec<u8>,
    /// One `closed` line per committed epoch, life 0.
    pub epochs: Epochs,
    /// Epoch id and image of every commit, when asked for.
    pub images: Vec<(u64, Image)>,
}

/// Runs a stream from record 0 to its end.
pub fn run_in_memory(
    manifest: &Manifest,
    ingress: Arc<[WireRecord]>,
    topology: &Topology,
    keep_images: bool,
) -> Result<MemoryRun, ProofError> {
    let _ = (manifest, ingress, topology, keep_images);
    todo!()
}
