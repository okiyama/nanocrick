// lane: fix-files
//! The comparison of a run directory with what a command found and wrote there (`engine-design.md` §5.5).

use super::error::{refusal, CHANGED};
use super::files::{self, RECORD_BYTES};
use super::{check_inputs, kind, Options, Written};
use crate::world::Manifest;
use nanocrick::NcError;
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// A run directory as a command found it.
#[derive(Clone, Debug)]
pub struct Begun {
    path: PathBuf,
    /// Device and inode of the directory.
    identity: (u64, u64),
    manifest: Manifest,
}

fn changed(path: &Path, why: &str) -> NcError {
    refusal(CHANGED, format!("{}: {why}", path.display()))
}

/// Which directory a path leads to; `None` when it leads to none.
fn identity(path: &Path) -> Result<Option<(u64, u64)>, NcError> {
    match std::fs::metadata(path) {
        Ok(found) => Ok(found.is_dir().then(|| (found.dev(), found.ino()))),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(None),
        Err(e) => Err(NcError::io(path.display(), e)),
    }
}

/// Refuses the file of a sink that has not exactly the bytes of `records` records.
pub(super) fn judge_length(path: &Path, records: u64) -> Result<(), NcError> {
    let required = u128::from(records).wrapping_mul(u128::from(RECORD_BYTES));
    match kind::entry(path)?.map(|found| found.len()) {
        Some(found) if u128::from(found) == required => Ok(()),
        Some(found) => Err(changed(path, &format!("the run wrote {required} bytes, and the file has {found}"))),
        None => Err(changed(path, &format!("the run wrote {required} bytes, and the file is gone"))),
    }
}

impl Begun {
    /// Notes the directory and the manifest that `check_inputs` returned for it.
    // @spec NC-GYM-CARD-ENGINE-RUN-172
    pub fn note(dir: &Path, manifest: &Manifest) -> Result<Begun, NcError> {
        let identity = identity(dir)?.ok_or_else(|| changed(dir, "the run directory is gone"))?;
        Ok(Begun { path: dir.to_path_buf(), identity, manifest: manifest.clone() })
    }

    /// Whether the directory still holds what the run read and wrote: the directory itself, the inputs, the manifest,
    /// the length of both sinks (RUN-167 to RUN-174). It reads the whole ingress.
    // @spec NC-GYM-CARD-ENGINE-RUN-168, NC-GYM-CARD-ENGINE-RUN-169, NC-GYM-CARD-ENGINE-RUN-170, NC-GYM-CARD-ENGINE-RUN-171, NC-GYM-CARD-ENGINE-RUN-172, NC-GYM-CARD-ENGINE-RUN-174
    pub fn check(&self, options: &Options, written: &Written) -> Result<(), NcError> {
        self.check_dir()?;
        if check_inputs(&self.path, options)? != self.manifest {
            return Err(changed(&self.path.join(files::MANIFEST), "it is not the manifest the run began with"));
        }
        for (sink, records) in [(files::EGRESS, written.egress), (files::DLQ, written.dead_letters)] {
            judge_length(&self.path.join(sink), records)?;
        }
        Ok(())
    }

    /// The first comparison of [`Begun::check`] alone: whether the path leads to the directory it led to (RUN-167).
    // @spec NC-GYM-CARD-ENGINE-RUN-167, NC-GYM-CARD-ENGINE-RUN-172
    pub fn check_dir(&self) -> Result<(), NcError> {
        match identity(&self.path)? {
            Some(found) if found == self.identity => Ok(()),
            Some(_) => Err(changed(&self.path, "another directory stands in the place of the run directory")),
            None => Err(changed(&self.path, "the run directory is gone")),
        }
    }
}
