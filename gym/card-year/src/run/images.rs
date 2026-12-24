// lane: run-assemble
//! `check_images`, step 7 of a start (`engine-design.md` §5.4).

use crate::world::Manifest;
use nanocrick::savepoint::Storage;
use nanocrick::{NcError, Source};
use std::path::Path;

/// What the image check found. A failed check is an error (§5.1; RUN-048, RUN-049, RUN-108).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Images {
    /// Neither file exists.
    Absent,
    /// At least one file exists and none is valid.
    Invalid,
    /// At least one image is valid, and every valid one belongs to the run.
    Valid,
}

/// Checks that every valid image of the pair at `base` belongs to the run of `manifest` over `ingress`
/// (§5.4; RUN-048 to RUN-062, RUN-108 to RUN-111). Writes nothing.
pub fn check_images<St: Storage>(
    storage: &mut St,
    base: &Path,
    manifest: &Manifest,
    ingress: &mut dyn Source,
) -> Result<Images, NcError> {
    let _ = (storage, base, manifest, ingress);
    todo!()
}

/// What an image must name to belong to a run (§5.4, step 7).
#[allow(dead_code)] // used by `check_images` once that is implemented
#[derive(Clone, Copy, Debug)]
struct RunKey {
    /// The slot count derived from the manifest's parameters.
    slot_count: u64,
    /// `RUN_TAG`.
    run_tag: u64,
}

/// Why the check failed; [`check_images`] gives each its code name of §5.6.
#[allow(dead_code)] // used by `check_images` once that is implemented
#[derive(Debug)]
enum Refusal {
    /// `CARD-E-IMAGE-FOREIGN`, with the message.
    Foreign(String),
    /// `CARD-E-IMAGE-UNTAGGED`, with the message.
    Untagged(String),
    /// An error of the engine's own naming, `NC-E-IO`.
    Engine(NcError),
}

/// [`check_images`] for a run already reduced to its key.
#[allow(dead_code)] // called by `check_images` once that is implemented
fn judge_pair<St: Storage>(storage: &mut St, base: &Path, run: RunKey, ingress: &mut dyn Source) -> Result<Images, Refusal> {
    let _ = (storage, base, run, ingress);
    todo!()
}

#[cfg(test)]
#[path = "images_tests.rs"]
mod tests;
