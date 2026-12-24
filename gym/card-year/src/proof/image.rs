// lane: proof-core
//! Savepoint images and exports read as bytes, for every command and judge (`proof-design.md` §1.1, §2, §9.2).

use super::ProofError;
use crate::world::Manifest;
use nanocrick::SavepointHeader;
use std::path::{Path, PathBuf};

/// A valid image: a savepoint file, a kept copy or an export.
#[derive(Clone)]
pub struct Image {
    /// Its header.
    pub header: SavepointHeader,
    /// The slot region alone, `slot_count × 64` bytes.
    pub slots: Vec<u8>,
}

impl Image {
    /// Judges file bytes with the engine's `validate_bytes`; `Err` is why they are no valid image.
    pub fn from_bytes(file: &[u8]) -> Result<Image, String> {
        let _ = file;
        todo!()
    }
    /// Reads a file. `Ok(None)` when it does not exist, `Ok(Some(Err(…)))` when it is no valid image, 74 when it cannot be read.
    pub fn read(path: &Path) -> Result<Option<Result<Image, String>>, ProofError> {
        let _ = path;
        todo!()
    }
    /// The 64 bytes of a slot. Panics at or above `slot_count`.
    pub fn slot(&self, slot: u32) -> &[u8; 64] {
        let _ = slot;
        todo!()
    }
}

/// The newest valid image of the savepoint pair of `dir` and its file, `None` when none is valid: the survivor on disk (§1.1).
pub fn newest(dir: &Path) -> Result<Option<(PathBuf, Image)>, ProofError> {
    let _ = dir;
    todo!()
}

/// `savepoint export` of an image as bytes: what [`super::digest::digest`] takes (§4).
pub fn export_bytes(image: &Image) -> Vec<u8> {
    let _ = image;
    todo!()
}

/// What the `WORLD` slot of an accepted image says about its run (§2; PROOF-538).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunTag {
    /// The `RUN_TAG` of the manifest.
    Own,
    /// 0: committed before settlement handled any TICK. The command prints [`UNTAGGED`].
    Absent,
}

/// What `report`, `check` and `compare` print for an image with [`RunTag::Absent`] (PROOF-538).
pub const UNTAGGED: &str = "the image carries no run tag, so nothing in it shows that it belongs to this manifest";

/// Whether an image belongs to the run of a manifest: slot count and profile are the derived ones and the run
/// tag is the manifest's or 0. Any other image is refused with `CARD-E-IMAGE-FOREIGN`, exit 65 (§2; PROOF-536 to
/// PROOF-538). `report`, `check` and `compare` call it for every image they read, that of `--previous` included.
pub fn check_belongs(image: &Image, manifest: &Manifest) -> Result<RunTag, ProofError> {
    let _ = (image, manifest);
    todo!()
}

/// Whether an ingress file read beside a manifest is the one it describes, by length and SHA-256. Any other is
/// refused with `CARD-E-INGRESS-MISMATCH`, exit 65 (§2; PROOF-535).
pub fn check_ingress(ingress: &Path, manifest: &Manifest) -> Result<(), ProofError> {
    let _ = (ingress, manifest);
    todo!()
}
