// lane: proof-core
//! Savepoint images and exports read as bytes, for every command and judge (`proof-design.md` §1.1, §2, §9.2).

use super::check::io_error;
use super::common::code;
use super::epochs::{EpochLine, Epochs, Mark};
use super::rundir::{self, EPOCHS};
use super::ProofError;
use crate::run::error::{refusal, IMAGE_FOREIGN, INGRESS_MISMATCH};
use crate::run::{files, run_constants};
use crate::wire::{RunConstants, WorldSlot, PROFILE_ID};
use crate::world::Manifest;
use nanocrick::abi::bytemuck;
use nanocrick::savepoint::{self, CommitHeader};
use nanocrick::{NcError, SavepointHeader, StateTable};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{ErrorKind, Read};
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
        let header = savepoint::validate_bytes(file).map_err(invalid)?;
        // A valid file holds all its slots, so their length fits.
        let slots = file[SLOTS_AT..].chunks_exact(64).take(header.slot_count as usize).flatten().copied().collect();
        Ok(Image { header, slots })
    }
    /// Reads a file. `Ok(None)` when it does not exist, `Ok(Some(Err(…)))` when it is no valid image, 74 when it cannot be read.
    pub fn read(path: &Path) -> Result<Option<Result<Image, String>>, ProofError> {
        Image::read_for(path, None)
    }
    /// [`Image::read`]; an image whose header is not one of the run of `manifest` is refused as foreign before its slots are read.
    pub fn read_for(path: &Path, manifest: Option<&Manifest>) -> Result<Option<Result<Image, String>>, ProofError> {
        Ok(match read_file(path, manifest)? {
            FileState::Absent => None,
            FileState::Invalid(why) => Some(Err(why)),
            FileState::Foreign(e) => return Err(e),
            FileState::Valid(whole) => Some(Ok(whole.into_image())),
        })
    }
    /// The 64 bytes of a slot. Panics at or above `slot_count`.
    pub fn slot(&self, slot: u32) -> &[u8; 64] {
        &self.slots.as_chunks::<64>().0[slot as usize]
    }
}

fn invalid(why: savepoint::Invalid) -> String {
    format!("not a valid savepoint image: {why:?}")
}

/// A valid image file as it lies on disk: what `savepoint export` writes (§2).
pub struct Whole {
    /// Its header.
    pub header: SavepointHeader,
    /// The whole file.
    pub bytes: Vec<u8>,
}

impl Whole {
    /// The slots, without a second copy of the table.
    fn into_image(self) -> Image {
        let Whole { header, bytes: mut slots } = self;
        // A valid file holds all its slots, so their length fits.
        let length = (header.slot_count as usize).wrapping_mul(64);
        slots.copy_within(SLOTS_AT..SLOTS_AT.wrapping_add(length), 0);
        slots.truncate(length);
        Image { header, slots }
    }
}

/// What a file that should hold an image is.
enum FileState {
    Absent,
    /// Why it is no valid image.
    Invalid(String),
    /// A sound header of another run, with the refusal.
    Foreign(ProofError),
    Valid(Whole),
}

/// Reads a file as an image (§2, *Reading an image*): the header page first, which gives the length the file must have. No
/// memory is asked for in proportion to a length that the header does not give, and a refused request is 74.
// @spec NC-GYM-CARD-PROOF-1018, NC-GYM-CARD-PROOF-1019
fn read_file(path: &Path, manifest: Option<&Manifest>) -> Result<FileState, ProofError> {
    let failed = |e: std::io::Error| ProofError::from(NcError::io(path.display(), e));
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(FileState::Absent),
        Err(e) => return Err(failed(e)),
    };
    let mut bytes = Vec::with_capacity(SLOTS_AT);
    Read::by_ref(&mut file).take(SLOTS_AT as u64).read_to_end(&mut bytes).map_err(failed)?;
    // Of a page alone the engine's checks reach the file size only when the page passes all of its own.
    match savepoint::validate_bytes(&bytes) {
        Err(savepoint::Invalid::FileSize) => {}
        Err(why) => return Ok(FileState::Invalid(invalid(why))),
        Ok(_) => return Ok(FileState::Invalid("not a valid savepoint image: a header page alone".into())),
    }
    let header: SavepointHeader = bytemuck::pod_read_unaligned(&bytes[..128]);
    let (required, found) = (savepoint::file_size(header.slot_count), file.metadata().map_err(failed)?.len());
    if found != required {
        return Ok(FileState::Invalid(format!("{}, {found} bytes where its header requires {required}", invalid(savepoint::Invalid::FileSize))));
    }
    if let Some(manifest) = manifest {
        if let Err(e) = check_header(&header, &run_constants(manifest)?) {
            return Ok(FileState::Foreign(e));
        }
    }
    let rest = usize::try_from(required).ok().and_then(|all| all.checked_sub(bytes.len()));
    let no_memory = |why: &dyn std::fmt::Display| failed(std::io::Error::new(ErrorKind::OutOfMemory, format!("{required} bytes: {why}")));
    let rest = rest.ok_or_else(|| no_memory(&"larger than the address space"))?;
    // One byte more, so that reading to the end finds the end without asking for more memory.
    bytes.try_reserve_exact(rest.saturating_add(1)).map_err(|e| no_memory(&e))?;
    // Never past the length: a file that grows meanwhile is cut here, and one that shrinks is too short below.
    file.take(rest as u64).read_to_end(&mut bytes).map_err(failed)?;
    Ok(match savepoint::validate_bytes(&bytes) {
        Ok(header) => FileState::Valid(Whole { header, bytes }),
        Err(why) => FileState::Invalid(invalid(why)),
    })
}

/// What a command that speaks of a run directory asks for (§2, *The last recorded state*).
#[derive(Clone, Copy)]
pub struct Wanted<'a> {
    /// `--epoch ID`; `None` is the last recorded state.
    pub epoch: Option<u64>,
    /// The manifest every image is held against; `export` has none.
    pub manifest: Option<&'a Manifest>,
    /// Whether an image older than the last recorded epoch is returned, as [`Standing::Older`], and not refused.
    pub older: bool,
    /// How the user names one image to the command, for the message of a refusal.
    pub by_name: &'static str,
}

/// How the image chosen stands to `epochs.tsv`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It is the last recorded state.
    Last,
    /// `epochs.tsv` records this later epoch.
    Older(u64),
    /// It was asked for by its epoch.
    Asked,
}

/// The image a command speaks of.
pub struct Chosen {
    /// Its file.
    pub path: PathBuf,
    /// The file's content.
    pub whole: Whole,
    /// Whether it is the last recorded state.
    pub standing: Standing,
}

impl Chosen {
    /// Its file, its header and slots, and its standing.
    pub fn into_image(self) -> (PathBuf, Image, Standing) {
        (self.path, self.whole.into_image(), self.standing)
    }
}

/// What [`choose`] found.
pub struct Choice {
    /// The savepoint files that exist and are no valid image, each with the reason.
    pub damaged: Vec<(PathBuf, String)>,
    /// The image, or the refusal, which comes after the damaged files are named.
    pub chosen: Result<Chosen, ProofError>,
}

/// The savepoint pair of a directory, read once.
struct Pair {
    valid: Vec<(PathBuf, Whole)>,
    damaged: Vec<(PathBuf, String)>,
    foreign: Option<ProofError>,
}

fn read_pair(dir: &Path, manifest: Option<&Manifest>) -> Result<Pair, ProofError> {
    let mut pair = Pair { valid: Vec::new(), damaged: Vec::new(), foreign: None };
    for path in [files::IMAGE_A, files::IMAGE_B].map(|name| dir.join(name)) {
        match read_file(&path, manifest)? {
            FileState::Absent => {}
            FileState::Invalid(why) => pair.damaged.push((path, why)),
            FileState::Foreign(e) => pair.foreign = pair.foreign.or(Some(e)),
            FileState::Valid(whole) => pair.valid.push((path, whole)),
        }
    }
    Ok(pair)
}

/// The image of `dir` that a command speaks of: the last recorded state, or the epoch asked for. The order of the refusals
/// is that of §2, *Which refusal comes first*.
// @spec NC-GYM-CARD-PROOF-1000, NC-GYM-CARD-PROOF-1003, NC-GYM-CARD-PROOF-1004, NC-GYM-CARD-PROOF-1005, NC-GYM-CARD-PROOF-1016, NC-GYM-CARD-PROOF-417, NC-GYM-CARD-PROOF-418, NC-GYM-CARD-PROOF-1154, NC-GYM-CARD-PROOF-1156
pub fn choose(dir: &Path, wanted: &Wanted<'_>) -> Result<Choice, ProofError> {
    let (evidence, pair) = match wanted.epoch {
        Some(_) => (None, read_pair(dir, wanted.manifest)?),
        None => {
            // An unreadable `epochs.tsv` is judged after the images, but compared like any other reading.
            let evidence = || Ok(Epochs::read(dir).and_then(|epochs| Ok((epochs, ends_in_an_epoch_line(dir)?))));
            let (evidence, pair) = between_two_readings(evidence, || read_pair(dir, wanted.manifest))?;
            (Some(evidence), pair)
        }
    };
    let Pair { mut valid, damaged, foreign } = pair;
    let named: String = damaged.iter().map(|(path, _)| format!("; {} is no valid image", path.display())).collect();
    let refuse = |code, why: String| Err(NcError::new(code, why).into());
    let chosen = (|| {
        if let Some(e) = foreign {
            return Err(e);
        }
        if let Some(manifest) = wanted.manifest {
            let constants = run_constants(manifest)?;
            for (_, whole) in &valid {
                belongs(&whole.header, &whole.bytes[SLOTS_AT..][..64], &constants)?;
            }
        }
        if let [(a, first), (b, second)] = &valid[..] {
            if first.header.epoch_id == second.header.epoch_id {
                return refuse("NC-E-INVARIANT", format!("{} and {} both hold epoch {}", a.display(), b.display(), first.header.epoch_id));
            }
        }
        if let Some(epoch) = wanted.epoch {
            let (path, whole) = match valid.iter().position(|(_, whole)| whole.header.epoch_id == epoch) {
                Some(at) => valid.swap_remove(at),
                None => kept(dir, epoch, wanted.manifest, &named)?,
            };
            return Ok(Chosen { path, whole, standing: Standing::Asked });
        }
        let Some((path, whole)) = valid.into_iter().max_by_key(|(_, whole)| whole.header.epoch_id) else {
            return match damaged.is_empty() {
                true => refuse("NC-E-INPUT-MISSING", format!("{}: no savepoint image", dir.display())),
                false => refuse("NC-E-SAVEPOINT-INVALID", format!("{}: no savepoint image is valid{named}", dir.display())),
            };
        };
        // With `--epoch` the evidence is not read, and that case has returned.
        let (epochs, unfinished) = evidence.unwrap_or_else(|| Ok(Default::default()))?;
        let standing = stands(&whole.header, &epochs, unfinished, wanted).map_err(|why| ProofError::refusal(code::NOT_LAST, format!("{}: {why}{named}", path.display())))?;
        Ok(Chosen { path, whole, standing })
    })();
    Ok(Choice { damaged, chosen })
}

/// `images/epoch-<epoch>.img` for an epoch that no savepoint file holds.
fn kept(dir: &Path, epoch: u64, manifest: Option<&Manifest>, named: &str) -> Result<(PathBuf, Whole), ProofError> {
    let path = rundir::image_path(dir, epoch);
    let invalid = |why: String| Err(NcError::new("NC-E-SAVEPOINT-INVALID", format!("{}: {why}", path.display())).into());
    match read_file(&path, manifest)? {
        FileState::Absent => Err(NcError::new("NC-E-INPUT-MISSING", format!("{}: no savepoint file and no kept image holds epoch {epoch}{named}", dir.display())).into()),
        FileState::Invalid(why) => invalid(why),
        FileState::Foreign(e) => Err(e),
        FileState::Valid(whole) if whole.header.epoch_id != epoch => invalid(format!("expected epoch {epoch}, found {}", whole.header.epoch_id)),
        FileState::Valid(whole) => Ok((path, whole)),
    }
}

/// Whether the newest valid image is the last recorded state; `Err` says which condition failed and names the ways out.
// @spec NC-GYM-CARD-PROOF-1000, NC-GYM-CARD-PROOF-1002, NC-GYM-CARD-PROOF-1021
fn stands(header: &SavepointHeader, epochs: &Epochs, unfinished: bool, wanted: &Wanted<'_>) -> Result<Standing, String> {
    let epoch = header.epoch_id;
    let by_name = wanted.by_name;
    let go_on = |why: String| Err(format!("{why}; `card-year run` goes on from this image, and {by_name} takes it as it is"));
    let Some(last) = epochs.epochs.iter().map(|line| line.epoch_id).max() else {
        return go_on(format!("the newest valid image is of epoch {epoch}, and {EPOCHS} records none"));
    };
    let own = EpochLine::from_header(Mark::Closed, 0, header).header;
    if epochs.epochs.iter().any(|line| line.epoch_id == epoch && line.header != own) {
        return Err(format!(
            "the newest valid image is of epoch {epoch}, and {EPOCHS}, whose last is epoch {last}, records another header for it; {by_name} takes the image as it is, and `card-year run --fresh` starts over"
        ));
    }
    if epoch < last {
        return match wanted.older {
            true => Ok(Standing::Older(last)),
            false => go_on(format!("the newest valid image is of epoch {epoch}, and {EPOCHS} records epoch {last}")),
        };
    }
    if epoch > last {
        return go_on(format!("the newest valid image is of epoch {epoch}, and the last that {EPOCHS} records is epoch {last}"));
    }
    if unfinished {
        return go_on(format!("the newest valid image is of epoch {epoch}, the last whole line of {EPOCHS} is of epoch {last}, and an unfinished line after it records one more commit"));
    }
    Ok(Standing::Last)
}

/// Whether `epochs.tsv` ends in a line without its LF that begins like an `epoch` line.
fn ends_in_an_epoch_line(dir: &Path) -> Result<bool, ProofError> {
    let path = dir.join(EPOCHS);
    match std::fs::read(&path) {
        Ok(bytes) => Ok(bytes.rsplit(|&b| b == b'\n').next().is_some_and(|end| end.starts_with(b"e"))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io_error(&path, &e)),
    }
}

/// How often [`between_two_readings`] reads before it gives up.
const TRIES: u32 = 5;

/// What `images` returns, with an `evidence` that was the same before and after it; five tries, then `CARD-E-LOCKED`
/// (§2, *Beside a run that is alive*).
// @spec NC-GYM-CARD-PROOF-1024
pub fn between_two_readings<E: PartialEq, T>(
    mut evidence: impl FnMut() -> Result<E, ProofError>,
    mut images: impl FnMut() -> Result<T, ProofError>,
) -> Result<(E, T), ProofError> {
    for _ in 0..TRIES {
        let before = evidence()?;
        let found = images()?;
        if evidence()? == before {
            return Ok((before, found));
        }
    }
    Err(ProofError::refusal(code::LOCKED, format!("{EPOCHS} changed each of the {TRIES} times it was read: a run is working in the directory")))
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
    belongs(&image.header, &image.slots[..64], &run_constants(manifest)?)
}

fn foreign<T>(header: &SavepointHeader, what: &str, required: &dyn std::fmt::Display, found: &dyn std::fmt::Display) -> Result<T, ProofError> {
    Err(refusal(IMAGE_FOREIGN, format!("the image of epoch {} is of another run: its {what} is {found}, the manifest gives {required}", header.epoch_id)).into())
}

/// The part of [`check_belongs`] that needs the header alone.
fn check_header(header: &SavepointHeader, constants: &RunConstants) -> Result<(), ProofError> {
    if header.slot_count != constants.slot_count() {
        return foreign(header, "slot count", &constants.slot_count(), &header.slot_count);
    }
    if header.profile_id != PROFILE_ID {
        return foreign(header, "profile", &format_args!("{PROFILE_ID:#06x}"), &format_args!("{:#06x}", header.profile_id));
    }
    Ok(())
}

/// [`check_belongs`] of a header and the 64 bytes of slot 0.
fn belongs(header: &SavepointHeader, world: &[u8], constants: &RunConstants) -> Result<RunTag, ProofError> {
    check_header(header, constants)?;
    let world: &[u8; 64] = world.try_into().expect("slot 0 has 64 bytes");
    match WorldSlot(world).run_tag() {
        0 => Ok(RunTag::Absent),
        tag if tag == constants.run_tag() => Ok(RunTag::Own),
        tag => foreign(header, "run tag", &format_args!("{:016x}", constants.run_tag()), &format_args!("{tag:016x}")),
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
