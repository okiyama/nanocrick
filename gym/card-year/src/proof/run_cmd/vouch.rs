// lane: fix-files
//! What a run does before it vouches for its result: the comparisons of `proof-design.md` §2.2, step 5, and the mark a
//! failed one leaves.

use super::super::epochs::{EpochLine, EpochsWriter};
use super::super::image::Image;
use super::super::{rundir, ProofError};
use super::Finished;
use crate::run::error::{refusal, CHANGED};
use crate::run::{kind, Begun, Options};
use nanocrick::{NcError, SavepointHeader};
use std::path::Path;

/// Compares the directory with what the run found and wrote there, then the state its result is made of, which `state`
/// reads, with the last commit of the run. A difference that is found marks the directory (PROOF-988, PROOF-989,
/// PROOF-992, PROOF-993).
// @spec NC-GYM-CARD-PROOF-988, NC-GYM-CARD-PROOF-989, NC-GYM-CARD-PROOF-992, NC-GYM-CARD-PROOF-993
pub(super) fn vouch(
    dir: &Path,
    begun: &Begun,
    options: &Options,
    finished: &Finished,
    state: impl FnOnce() -> Result<Option<SavepointHeader>, ProofError>,
) -> Result<(), ProofError> {
    let compared = begun.check(options, &finished.outcome.written).map_err(ProofError::from);
    compared.and_then(|()| same_state(dir, finished.last_commit.as_ref(), state()?)).map_err(|e| marked(dir, begun, e))
}

/// The error of a `start` that found a change itself marks the directory in the same way (PROOF-993).
// @spec NC-GYM-CARD-PROOF-993
pub(super) fn start_failed(dir: &Path, begun: &Begun, e: NcError) -> ProofError {
    let found = e.code == CHANGED;
    let e = super::explain(e);
    if found && !crate::plant(3) { marked(dir, begun, e) } else { e }
}

/// `found` is the header of the state the result is made of, `None` when the run has no valid image and so no result.
fn same_state(dir: &Path, last: Option<&EpochLine>, found: Option<SavepointHeader>) -> Result<(), ProofError> {
    let (Some(last), Some(found)) = (last, found) else { return Ok(()) };
    if found.epoch_id == last.epoch_id && (crate::plant(4) || found.state_root == last.state_root) {
        return Ok(());
    }
    let what = if found.epoch_id == last.epoch_id { "another state of that epoch".to_owned() } else { format!("epoch {}", found.epoch_id) };
    Err(refusal(CHANGED, format!("{}: the last commit of the run is epoch {}, and its images now give {what}", dir.display(), last.epoch_id)).into())
}

/// The header of `export.bin` as it stands on disk.
pub(super) fn exported(dir: &Path) -> Result<Option<SavepointHeader>, ProofError> {
    let path = dir.join(rundir::EXPORT);
    let why = match Image::read(&path)? {
        Some(Ok(image)) => return Ok(Some(image.header)),
        Some(Err(why)) => why,
        None => "it is gone".to_owned(),
    };
    Err(refusal(CHANGED, format!("{}: {why}", path.display())).into())
}

/// Appends the line `changed` to `epochs.tsv`, unless the error says only that a file could not be read or the
/// directory is not the one the run began in. Where the line cannot be written, or something else stands at the name of
/// the file, the error says so.
fn marked(dir: &Path, begun: &Begun, mut e: ProofError) -> ProofError {
    if e.exit == 74 && !crate::plant(5) || begun.check_dir().is_err() {
        return e;
    }
    let plain = if crate::plant(6) { Ok(()) } else { kind::plain(&dir.join(rundir::EPOCHS)).map_err(ProofError::from) };
    e.message += match plain.and_then(|()| EpochsWriter::open(dir)).and_then(|mut epochs| epochs.changed()) {
        Ok(()) => "; the results in this directory are not to be trusted, and `card-year run --fresh` starts over",
        Err(_) => "; the results in this directory are not to be trusted, and epochs.tsv could not be marked; start over with `card-year run --fresh`",
    };
    e
}
