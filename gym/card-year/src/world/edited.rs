// lane: world-mutate
//! `manifest_for_edited` (`world-design.md` §8.4, §11).

use super::files::{file_facts, write_manifest, FileFacts, Files, OsFiles};
use super::manifest::is_edit_label;
use super::{Derivation, Kind, Manifest, RecordCounts, WorldError};
use crate::run::files::INGRESS;
use crate::wire::record::{classify, from_bytes};
use std::fs::File;
use std::io::{self, BufReader, Read};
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
// @spec NC-GYM-CARD-WORLD-186, NC-GYM-CARD-WORLD-188
pub fn manifest_for_edited(
    base: &Manifest,
    dir: &Path,
    label: &str,
    counts: RecordCountChoice,
) -> Result<Manifest, WorldError> {
    manifest_for_edited_with(&mut OsFiles, base, dir, label, counts)
}

/// As [`manifest_for_edited`], writing through the given seam (§5.4).
// @spec NC-GYM-CARD-WORLD-189, NC-GYM-CARD-WORLD-197, NC-GYM-CARD-WORLD-234
pub(crate) fn manifest_for_edited_with(
    files: &mut dyn Files,
    base: &Manifest,
    dir: &Path,
    label: &str,
    counts: RecordCountChoice,
) -> Result<Manifest, WorldError> {
    base_kind_of(base, label)?;
    let path = dir.join(INGRESS);
    let facts = file_facts(&path)?;
    let mut stream = File::open(&path).map_err(|e| unreadable(&path.display().to_string(), &e))?;
    let manifest = describe_edited(base, label, counts, facts, &mut stream)?;
    write_manifest(files, dir, &manifest)?;
    Ok(manifest)
}

/// The manifest of an edited stream with these facts, whose bytes `stream` gives (§8.4). 64 for the label,
/// then 65 for the base, before `stream` is read; 74 when it cannot be read.
// @spec NC-GYM-CARD-WORLD-187, NC-GYM-CARD-WORLD-190, NC-GYM-CARD-WORLD-193, NC-GYM-CARD-WORLD-194
pub(crate) fn describe_edited(
    base: &Manifest,
    label: &str,
    counts: RecordCountChoice,
    facts: FileFacts,
    stream: &mut dyn Read,
) -> Result<Manifest, WorldError> {
    let base_kind = base_kind_of(base, label)?;
    let records = match counts {
        RecordCountChoice::Base => base.records.clone(),
        RecordCountChoice::File => count_records(stream, base.rules_version()).map_err(|e| unreadable("the edited stream", &e))?,
    };
    Ok(Manifest {
        records,
        ingress_bytes: facts.bytes,
        ingress_sha256: facts.sha256,
        derivation: Derivation::Edited {
            base_ingress_sha256: base.ingress_sha256,
            base_kind,
            label: label.to_string(),
        },
        ..base.clone()
    })
}

/// Judges label and base, in this order, and gives the `base_kind`.
// @spec NC-GYM-CARD-WORLD-195, NC-GYM-CARD-WORLD-196, NC-GYM-CARD-WORLD-233
fn base_kind_of(base: &Manifest, label: &str) -> Result<Kind, WorldError> {
    if !is_edit_label(label) {
        return Err(WorldError::new(64, format!("the label {label:?} is not 1 to 64 characters from a-z, 0-9 and -")));
    }
    match base.kind() {
        Kind::Edited => Err(WorldError::new(65, "the base manifest is itself of kind edited")),
        kind => Ok(kind),
    }
}

/// Counts the complete records of a stream; the bytes of an incomplete last one are not a record.
// @spec NC-GYM-CARD-WORLD-191, NC-GYM-CARD-WORLD-192
fn count_records(stream: &mut dyn Read, rules_version: u32) -> io::Result<RecordCounts> {
    let mut stream = BufReader::new(stream);
    let mut counts = RecordCounts::default();
    let mut record = [0; 128];
    let mut filled = 0;
    loop {
        match stream.read(&mut record[filled..]) {
            Ok(0) => return Ok(counts),
            Ok(n) => filled += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
        if filled == record.len() {
            counts.add(classify(&from_bytes(&record), rules_version));
            filled = 0;
        }
    }
}

fn unreadable(what: &str, e: &io::Error) -> WorldError {
    WorldError::new(74, format!("cannot read {what}: {e}"))
}
