// lane: run-start
//! The start checks 2 to 6 as a function of their own (`engine-design.md` §5.1, §5.4).

use super::error::{refusal, INGRESS_MISMATCH, MANIFEST, STREAM_END};
use super::files::{self, RECORD_BYTES};
use super::lock::require_dir;
use super::{applied_constants, change, kind, Options};
use crate::wire::RULES_VERSIONS;
use crate::world::{manifest::stated_lines, Manifest, Rules};
use nanocrick::abi::status::{CHECKPOINT, END_OF_STREAM};
use nanocrick::NcError;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::path::Path;

#[cfg(test)]
mod tests;

/// The offset of `status_flag` in a record.
const STATUS_FLAG: usize = std::mem::offset_of!(nanocrick::WireRecord, status_flag);

/// Steps 2 to 6 of §5.4: the options, the two input files, the manifest and the stream. Takes no
/// lock, creates and changes nothing, starts nothing. Returns the parsed manifest. `start` performs
/// its steps 2 to 6 by these same checks. A manifest from which no run constants follow is refused here, because a
/// caller may remove files on the answer.
// @spec NC-GYM-CARD-ENGINE-RUN-187, NC-GYM-CARD-ENGINE-RUN-033, NC-GYM-CARD-ENGINE-RUN-034, NC-GYM-CARD-ENGINE-RUN-035, NC-GYM-CARD-ENGINE-RUN-037, NC-GYM-CARD-ENGINE-RUN-044, NC-GYM-CARD-ENGINE-RUN-045, NC-GYM-CARD-ENGINE-RUN-106, NC-GYM-CARD-ENGINE-RUN-136, NC-GYM-CARD-ENGINE-RUN-137, NC-GYM-CARD-ENGINE-RUN-138, NC-GYM-CARD-ENGINE-RUN-139, NC-GYM-CARD-ENGINE-RUN-140, NC-GYM-CARD-ENGINE-RUN-216, NC-GYM-CARD-ENGINE-RUN-225, NC-GYM-CARD-RULES-LIFE-004
pub fn check_inputs(dir: &Path, options: &Options) -> Result<Manifest, NcError> {
    options.validate()?;
    require_dir(dir)?;
    let manifest_path = dir.join(files::MANIFEST);
    let mut manifest_file = open_input(&manifest_path)?;
    let mut ingress = open_input(&dir.join(files::INGRESS))?;
    let mut text = Vec::new();
    manifest_file.read_to_end(&mut text).map_err(|e| NcError::io(manifest_path.display(), e))?;
    let manifest = Manifest::parse(&text).map_err(|e| unread(&manifest_path, &text, &e.message))?;
    check_lines(&manifest, manifest.params.statements_per_account(), manifest.params.slot_count())?;
    let applied = applied_constants(&manifest, options)?.rules_version();
    change::check_stop_is_given(manifest.rules_version(), options)?;
    options.fits(applied)?;
    check_stream(&mut ingress, &manifest)?;
    change::check_stream_allows(&mut ingress, manifest.rules_version(), options)?;
    Ok(manifest)
}

/// The refusal of a manifest that the world leaf's reader refused with `why`. When the text states
/// its own hash and has an unknown rules version, the message names that, whatever line the reader stopped at.
// @spec NC-GYM-CARD-ENGINE-RUN-035, NC-GYM-CARD-PROOF-666
pub(crate) fn unread(path: &Path, text: &[u8], why: &str) -> NcError {
    let text = String::from_utf8_lossy(stated_lines(text).unwrap_or_default());
    let version = text.lines().find_map(|line| line.strip_prefix("rules_version = "));
    let unknown = version.filter(|v| !v.parse().is_ok_and(is_followed));
    let why = unknown.map_or(why.to_owned(), unknown_version);
    refusal(MANIFEST, format!("{}: {why}", path.display()))
}

/// Whether this program runs a stream whose manifest has this rules version: the rules know it, and a manifest can state
/// its parameters.
fn is_followed(rules_version: u32) -> bool {
    RULES_VERSIONS.contains(&rules_version) && !matches!(Rules::of(rules_version), Rules::Unknown(_))
}

fn unknown_version(version: impl std::fmt::Display) -> String {
    let last = RULES_VERSIONS.rev().find(|v| is_followed(*v)).unwrap_or_default();
    format!("rules_version is {version}, this program follows {} to {last}", RULES_VERSIONS.start())
}

/// Opens an input file once it is known to be a regular one: a FIFO would wait for its other end, and a directory opens
/// on Linux and fails at the first read, where it is to be reported at step 3 (RUN-044, RUN-106, RUN-158).
fn open_input(path: &Path) -> Result<File, NcError> {
    kind::input(path)?;
    File::open(path).map_err(|e| NcError::io(path.display(), e))
}

/// The part of step 4 that the world leaf's reader leaves to a program: the rules version, then the lines
/// `statements_per_account` and `slot_count` against the values derived from the parameters
/// (RUN-036, RUN-038).
// @spec NC-GYM-CARD-ENGINE-RUN-036, NC-GYM-CARD-ENGINE-RUN-038
fn check_lines(manifest: &Manifest, statements: u32, slot_count: u64) -> Result<(), NcError> {
    let refuse = |why: String| Err(refusal(MANIFEST, format!("{}: {why}", files::MANIFEST)));
    let rules_version = manifest.rules_version();
    if !is_followed(rules_version) {
        return refuse(unknown_version(rules_version));
    }
    if manifest.statements_per_account != statements {
        return refuse(format!("statements_per_account is {}, its parameters give {statements}", manifest.statements_per_account));
    }
    if manifest.slot_count != slot_count {
        return refuse(format!("slot_count is {}, its parameters give {slot_count}", manifest.slot_count));
    }
    Ok(())
}

/// Steps 5 and 6 on the opened stream: length, SHA-256, whole records, the last two status flags
/// (RUN-039 to RUN-042, RUN-107).
// @spec NC-GYM-CARD-ENGINE-RUN-039, NC-GYM-CARD-ENGINE-RUN-040, NC-GYM-CARD-ENGINE-RUN-041, NC-GYM-CARD-ENGINE-RUN-042, NC-GYM-CARD-ENGINE-RUN-043, NC-GYM-CARD-ENGINE-RUN-107
fn check_stream<R: Read + Seek>(ingress: &mut R, manifest: &Manifest) -> Result<(), NcError> {
    let io = |e| NcError::io(files::INGRESS, e);
    let refuse = |code, why: String| Err(refusal(code, format!("{}: {why}", files::INGRESS)));
    let len = ingress.seek(SeekFrom::End(0)).map_err(io)?;
    if len != manifest.ingress_bytes {
        return refuse(INGRESS_MISMATCH, format!("it has {len} bytes, its manifest says {}", manifest.ingress_bytes));
    }
    ingress.rewind().map_err(io)?;
    if sha256_of(ingress).map_err(io)? != manifest.ingress_sha256 {
        return refuse(INGRESS_MISMATCH, "its SHA-256 is not the one in its manifest".to_string());
    }
    if len % RECORD_BYTES != 0 {
        return refuse(STREAM_END, format!("{} bytes follow its last whole record", len % RECORD_BYTES));
    }
    if len < 2 * RECORD_BYTES {
        return refuse(STREAM_END, "it holds fewer than two records".to_string());
    }
    let mut last_two = [[0u8; RECORD_BYTES as usize]; 2];
    ingress.seek(SeekFrom::Start(len - 2 * RECORD_BYTES)).map_err(io)?;
    for record in &mut last_two {
        ingress.read_exact(record).map_err(io)?;
    }
    let flags = last_two.map(|record| record[STATUS_FLAG]);
    if flags != [CHECKPOINT, END_OF_STREAM] {
        return refuse(STREAM_END, format!("its last two records have status {:#04x} and {:#04x}, not CHECKPOINT and END_OF_STREAM", flags[0], flags[1]));
    }
    Ok(())
}

/// The SHA-256 of everything `reader` still yields.
fn sha256_of<R: Read>(reader: &mut R) -> std::io::Result<[u8; 32]> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0; 1 << 18];
    loop {
        match reader.read(&mut buf) {
            Ok(0) => return Ok(hasher.finalize().into()),
            Ok(n) => hasher.update(&buf[..n]),
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}
