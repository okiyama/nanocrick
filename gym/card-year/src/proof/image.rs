// lane: proof-core
//! Savepoint images and exports read as bytes, for every command and judge (`proof-design.md` §1.1, §2, §9.2).

use super::check::io_error;
use super::ProofError;
use crate::run::error::{refusal, IMAGE_FOREIGN, INGRESS_MISMATCH};
use crate::run::{files, run_constants};
use crate::wire::{WorldSlot, PROFILE_ID};
use crate::world::Manifest;
use nanocrick::savepoint::{self, CommitHeader};
use nanocrick::{NcError, SavepointHeader, StateTable};
use sha2::{Digest, Sha256};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Where the slots begin in an image file: after the header page.
const SLOTS_AT: usize = 4_096;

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
        let header = savepoint::validate_bytes(file).map_err(|why| format!("not a valid savepoint image: {why:?}"))?;
        // A valid file holds all its slots, so their length fits.
        let slots = file[SLOTS_AT..].chunks_exact(64).take(header.slot_count as usize).flatten().copied().collect();
        Ok(Image { header, slots })
    }
    /// Reads a file. `Ok(None)` when it does not exist, `Ok(Some(Err(…)))` when it is no valid image, 74 when it cannot be read.
    pub fn read(path: &Path) -> Result<Option<Result<Image, String>>, ProofError> {
        match std::fs::read(path) {
            Ok(bytes) => Ok(Some(Image::from_bytes(&bytes))),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(NcError::io(path.display(), e).into()),
        }
    }
    /// The 64 bytes of a slot. Panics at or above `slot_count`.
    pub fn slot(&self, slot: u32) -> &[u8; 64] {
        &self.slots.as_chunks::<64>().0[slot as usize]
    }
}

/// The newest valid image of the savepoint pair of `dir` and its file, `None` when none is valid: the survivor on disk (§1.1).
///
/// Two valid images of one epoch are an error, as they are for the engine.
pub fn newest(dir: &Path) -> Result<Option<(PathBuf, Image)>, ProofError> {
    let mut found: Option<(PathBuf, Image)> = None;
    for name in [files::IMAGE_A, files::IMAGE_B] {
        let path = dir.join(name);
        let Some(Ok(image)) = Image::read(&path)? else { continue };
        match &found {
            Some((other, newer)) if newer.header.epoch_id == image.header.epoch_id => {
                let why = format!("{} and {} both hold epoch {}", other.display(), path.display(), image.header.epoch_id);
                return Err(NcError::new("NC-E-INVARIANT", why).into());
            }
            Some((_, newer)) if newer.header.epoch_id > image.header.epoch_id => {}
            _ => found = Some((path, image)),
        }
    }
    Ok(found)
}

/// The files of the savepoint pair of `dir` that exist and are no valid image, each with the reason. [`newest`]
/// passes over them without a word.
pub fn damaged(dir: &Path) -> Result<Vec<(PathBuf, String)>, ProofError> {
    let mut found = Vec::new();
    for path in [files::IMAGE_A, files::IMAGE_B].map(|name| dir.join(name)) {
        if let Some(Err(why)) = Image::read(&path)? {
            found.push((path, why));
        }
    }
    Ok(found)
}

/// What `images` returns, with an `evidence` that was the same before and after it; five tries, then `CARD-E-LOCKED`
/// (§2, *Beside a run that is alive*).
pub fn between_two_readings<E: PartialEq, T>(
    _evidence: impl FnMut() -> Result<E, ProofError>,
    _images: impl FnMut() -> Result<T, ProofError>,
) -> Result<(E, T), ProofError> {
    todo!()
}

/// `savepoint export` of an image as bytes: what [`super::digest::digest`] takes (§4).
pub fn export_bytes(image: &Image) -> Vec<u8> {
    let h = &image.header;
    let table = StateTable::new(h.slot_count);
    table.load(&image.slots);
    let header = CommitHeader {
        epoch_id: h.epoch_id,
        ingress_record_offset: h.ingress_record_offset,
        egress_record_offset: h.egress_record_offset,
        dlq_record_offset: h.dlq_record_offset,
        barrier_timestamp_ns: h.barrier_timestamp_ns,
        slab_write_offset: h.slab_write_offset,
    };
    savepoint::image(&table, h.profile_id, &header)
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
// @spec NC-GYM-CARD-PROOF-536, NC-GYM-CARD-PROOF-537, NC-GYM-CARD-PROOF-538
pub fn check_belongs(image: &Image, manifest: &Manifest) -> Result<RunTag, ProofError> {
    let constants = run_constants(manifest)?;
    let foreign = |what: &str, required: &dyn std::fmt::Display, found: &dyn std::fmt::Display| {
        Err(refusal(IMAGE_FOREIGN, format!("the image of epoch {} is of another run: its {what} is {found}, the manifest gives {required}", image.header.epoch_id)).into())
    };
    if image.header.slot_count != constants.slot_count() {
        return foreign("slot count", &constants.slot_count(), &image.header.slot_count);
    }
    if image.header.profile_id != PROFILE_ID {
        return foreign("profile", &format_args!("{PROFILE_ID:#06x}"), &format_args!("{:#06x}", image.header.profile_id));
    }
    match WorldSlot(image.slot(0)).run_tag() {
        0 => Ok(RunTag::Absent),
        tag if tag == constants.run_tag() => Ok(RunTag::Own),
        tag => foreign("run tag", &format_args!("{:016x}", constants.run_tag()), &format_args!("{tag:016x}")),
    }
}

/// Whether an ingress file read beside a manifest is the one it describes, by length and SHA-256. Any other is
/// refused with `CARD-E-INGRESS-MISMATCH`, exit 65 (§2; PROOF-535).
// @spec NC-GYM-CARD-PROOF-535
pub fn check_ingress(ingress: &Path, manifest: &Manifest) -> Result<(), ProofError> {
    let mut hash = Sha256::new();
    let mut file = std::fs::File::open(ingress).map_err(|e| io_error(ingress, &e))?;
    let mut buffer = vec![0; 1 << 16];
    let mut length = 0u64;
    loop {
        match std::io::Read::read(&mut file, &mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                hash.update(&buffer[..n]);
                length = length.wrapping_add(n as u64);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(io_error(ingress, &e)),
        }
    }
    let refuse = |why: String| Err(refusal(INGRESS_MISMATCH, format!("{}: {why}", ingress.display())).into());
    if length != manifest.ingress_bytes {
        return refuse(format!("it has {length} bytes, its manifest says {}", manifest.ingress_bytes));
    }
    if <[u8; 32]>::from(hash.finalize()) != manifest.ingress_sha256 {
        return refuse("its SHA-256 is not the one in its manifest".into());
    }
    Ok(())
}
