// lane: proof-core
//! Savepoint images and exports read as bytes, for every command and judge (`proof-design.md` §1.1, §2, §9.2).

use super::ProofError;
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
