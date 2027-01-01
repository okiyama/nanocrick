// lane: run-assemble
//! `check_images`, step 7 of a start (`engine-design.md` §5.4).

use super::error::{refusal, IMAGE_FOREIGN, IMAGE_UNTAGGED};
use super::run_constants;
use crate::wire::{WorldSlot, PROFILE_ID};
use crate::world::Manifest;
use nanocrick::savepoint::{validate_bytes, OpenMode, Storage};
use nanocrick::{NcError, SavepointHeader, Source, WireRecord};
use nc_abi::bytemuck::Zeroable;
use std::io;
use std::path::{Path, PathBuf};

/// Where the slots begin in an image file: after the header page.
const SLOTS_AT: usize = 4_096;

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
/// (§5.4; RUN-048 to RUN-062, RUN-108 to RUN-111, RUN-141, RUN-155, RUN-156). Writes nothing.
// @spec NC-GYM-CARD-ENGINE-RUN-048, NC-GYM-CARD-ENGINE-RUN-049, NC-GYM-CARD-ENGINE-RUN-050, NC-GYM-CARD-ENGINE-RUN-051, NC-GYM-CARD-ENGINE-RUN-052, NC-GYM-CARD-ENGINE-RUN-053, NC-GYM-CARD-ENGINE-RUN-054, NC-GYM-CARD-ENGINE-RUN-055, NC-GYM-CARD-ENGINE-RUN-056, NC-GYM-CARD-ENGINE-RUN-057, NC-GYM-CARD-ENGINE-RUN-058, NC-GYM-CARD-ENGINE-RUN-059, NC-GYM-CARD-ENGINE-RUN-060, NC-GYM-CARD-ENGINE-RUN-061, NC-GYM-CARD-ENGINE-RUN-062, NC-GYM-CARD-ENGINE-RUN-108, NC-GYM-CARD-ENGINE-RUN-109, NC-GYM-CARD-ENGINE-RUN-110, NC-GYM-CARD-ENGINE-RUN-111, NC-GYM-CARD-ENGINE-RUN-141, NC-GYM-CARD-ENGINE-RUN-155, NC-GYM-CARD-ENGINE-RUN-156, NC-GYM-CARD-ENGINE-RUN-147, NC-GYM-CARD-ENGINE-RUN-148, NC-GYM-CARD-ENGINE-RUN-201
pub fn check_images<St: Storage>(
    storage: &mut St,
    base: &Path,
    manifest: &Manifest,
    ingress: &mut dyn Source,
) -> Result<Images, NcError> {
    read_images(storage, base, manifest, ingress).map(|(images, _)| images)
}

/// [`check_images`] with the headers of the valid images.
pub(super) fn read_images<St: Storage>(
    storage: &mut St,
    base: &Path,
    manifest: &Manifest,
    ingress: &mut dyn Source,
) -> Result<(Images, Vec<SavepointHeader>), NcError> {
    let constants = run_constants(manifest)?;
    let run = RunKey { slot_count: constants.slot_count(), run_tag: constants.run_tag() };
    judge_pair(storage, base, run, ingress).map_err(|r| match r {
        Refusal::Foreign(message) => refusal(IMAGE_FOREIGN, message),
        Refusal::Untagged(message) => refusal(IMAGE_UNTAGGED, message),
        Refusal::Engine(e) => e,
    })
}

/// What an image must name to belong to a run (§5.4, step 7).
#[derive(Clone, Copy, Debug)]
struct RunKey {
    /// The slot count derived from the manifest's parameters.
    slot_count: u64,
    /// `RUN_TAG`.
    run_tag: u64,
}

/// Why the check failed; [`check_images`] gives each its code name of §5.6.
#[derive(Debug)]
enum Refusal {
    /// `CARD-E-IMAGE-FOREIGN`, with the message.
    Foreign(String),
    /// `CARD-E-IMAGE-UNTAGGED`, with the message.
    Untagged(String),
    /// An error of the engine's own naming, `NC-E-IO`.
    Engine(NcError),
}

/// What the check needs of a valid image.
struct ValidImage {
    path: PathBuf,
    header: SavepointHeader,
    /// Slot 0, from the bytes that were validated.
    world: [u8; 64],
}

/// [`check_images`] for a run already reduced to its key. Both files are read before either is judged, so a
/// failed read decides whatever the other image holds.
fn judge_pair<St: Storage>(storage: &mut St, base: &Path, run: RunKey, ingress: &mut dyn Source) -> Result<(Images, Vec<SavepointHeader>), Refusal> {
    let mut exists = false;
    let mut valid = Vec::with_capacity(2);
    for suffix in [".a", ".b"] {
        let mut path = base.as_os_str().to_owned();
        path.push(suffix);
        let path = PathBuf::from(path);
        let Some(bytes) = read_file(storage, &path).map_err(|e| Refusal::Engine(NcError::io(path.display(), e)))? else {
            continue;
        };
        exists = true;
        if let Ok(header) = validate_bytes(&bytes) {
            let mut world = [0; 64];
            world.copy_from_slice(&bytes[SLOTS_AT..SLOTS_AT + 64]);
            valid.push(ValidImage { path, header, world });
        }
    }
    for image in &valid {
        judge(image, run, ingress)?;
    }
    let images = match (exists, valid.is_empty()) {
        (false, _) => Images::Absent,
        (true, true) => Images::Invalid,
        (true, false) => Images::Valid,
    };
    Ok((images, valid.iter().map(|image| image.header).collect()))
}

/// The whole file, `None` when there is none.
fn read_file<St: Storage>(storage: &mut St, path: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut file = match storage.open(path, OpenMode::Read) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let len = storage.len(&mut file)?;
    let len = usize::try_from(len).map_err(|_| io::Error::new(io::ErrorKind::OutOfMemory, "larger than the address space"))?;
    // `vec![0; len]` would end the process when the memory cannot be had.
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(len).map_err(|e| io::Error::new(io::ErrorKind::OutOfMemory, format!("{len} bytes: {e}")))?;
    bytes.resize(len, 0);
    storage.read_at(&mut file, 0, &mut bytes)?;
    Ok(Some(bytes))
}

/// The four checks of one valid image, in the order of §5.4; the first failure is returned.
fn judge(image: &ValidImage, run: RunKey, ingress: &mut dyn Source) -> Result<(), Refusal> {
    let (path, header) = (image.path.display(), &image.header);
    let foreign = |why: String| Err(Refusal::Foreign(format!("{path} belongs to another run: {why}")));
    if header.slot_count != run.slot_count || header.profile_id != PROFILE_ID {
        return foreign(format!(
            "it has {} slots of profile {:#06x}, this run {} of profile {PROFILE_ID:#06x}",
            header.slot_count, header.profile_id, run.slot_count
        ));
    }
    if header.epoch_id == 0 {
        // Restore would resume from it without looking at the barrier record.
        return foreign("it has epoch 0, and the first commit of a run is epoch 1 or later".to_string());
    }
    let Some(barrier) = header.ingress_record_offset.checked_sub(1) else {
        return foreign("it covers no ingress record".to_string());
    };
    match record_at(ingress, barrier).map_err(Refusal::Engine)? {
        None => return foreign(format!("the ingress has no record {barrier}")),
        Some(record) if record.timestamp_ns != header.barrier_timestamp_ns => {
            return foreign(format!(
                "its barrier time is {}, that of ingress record {barrier} is {}",
                header.barrier_timestamp_ns, record.timestamp_ns
            ));
        }
        Some(_) => {}
    }
    match WorldSlot(&image.world).run_tag() {
        0 => Err(Refusal::Untagged(format!(
            "{path} was committed before settlement handled a TICK and does not show which run it belongs to; \
             the run directory must be started over from the first record"
        ))),
        tag if tag != run.run_tag => foreign(format!("its run tag is {tag:#018x}, this run's {:#018x}", run.run_tag)),
        _ => Ok(()),
    }
}

/// The ingress record at `index`, `None` when the ingress ends before it. Any other failure of the source is
/// `NC-E-IO`, whatever code it came with.
fn record_at(ingress: &mut dyn Source, index: u64) -> Result<Option<WireRecord>, NcError> {
    let mut one = [WireRecord::zeroed()];
    match ingress.seek(index).and_then(|()| ingress.pull(&mut one)) {
        Ok(0) => Ok(None),
        Ok(_) => Ok(Some(one[0])),
        Err(e) if e.code == "NC-E-INPUT-TRUNCATED" => Ok(None),
        Err(e) if e.code == "NC-E-IO" => Err(e),
        Err(e) => Err(NcError::new("NC-E-IO", format!("ingress record {index}: {e}"))),
    }
}

#[cfg(test)]
#[path = "images_tests.rs"]
mod tests;
