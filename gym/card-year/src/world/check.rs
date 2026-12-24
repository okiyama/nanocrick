// lane: world-check
//! The stream checker (`world-design.md` §7, §11). A function of a file and a manifest: this file names
//! neither the generator nor a model (WORLD-107).

use super::{Manifest, WorldError};
use std::path::Path;

/// A well-formed property by its number in §7, 1 to 16, and the position of §7.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Broken {
    /// 1 to 16 for W1 to W16.
    pub property: u8,
    /// `None` for W1 and W16 (WORLD-110, WORLD-224).
    pub position: Option<u64>,
}

/// Every property the stream file `ingress` breaks, in ascending order; empty means well formed.
/// 66, 74 (§7; WORLD-106 to WORLD-129, WORLD-223 to WORLD-225).
pub fn check(ingress: &Path, manifest: &Manifest) -> Result<Vec<Broken>, WorldError> {
    let _ = (ingress, manifest);
    todo!()
}
