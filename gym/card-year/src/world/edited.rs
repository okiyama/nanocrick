// lane: world-mutate
//! `manifest_for_edited` (`world-design.md` §8.4, §11).

use super::files::{FileFacts, Files};
use super::{Manifest, WorldError};
use std::io::Read;
use std::path::Path;

#[cfg(test)]
mod tests;

/// Where the `records_…` lines of an edited stream come from (§8.4; WORLD-190 to WORLD-192).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordCountChoice {
    /// The base manifest's values.
    Base,
    /// The file as it stands.
    File,
}

/// Describes the edited `ingress.bin` that `dir` holds: writes its manifest beside it and returns it
/// (§8.4; WORLD-186 to WORLD-197, WORLD-233, WORLD-234).
pub fn manifest_for_edited(
    base: &Manifest,
    dir: &Path,
    label: &str,
    counts: RecordCountChoice,
) -> Result<Manifest, WorldError> {
    let _ = (base, dir, label, counts);
    todo!()
}

/// As [`manifest_for_edited`], writing through the given seam (§5.4).
pub(crate) fn manifest_for_edited_with(
    files: &mut dyn Files,
    base: &Manifest,
    dir: &Path,
    label: &str,
    counts: RecordCountChoice,
) -> Result<Manifest, WorldError> {
    let _ = (files, base, dir, label, counts);
    todo!()
}

/// The manifest of an edited stream with these facts, whose bytes `stream` gives (§8.4). 64 for the label,
/// then 65 for the base, before `stream` is read; 74 when it cannot be read.
pub(crate) fn describe_edited(
    base: &Manifest,
    label: &str,
    counts: RecordCountChoice,
    facts: FileFacts,
    stream: &mut dyn Read,
) -> Result<Manifest, WorldError> {
    let _ = (base, label, counts, facts, stream);
    todo!()
}
