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
