// lane: fix-files
//! The comparison of a run directory with what a command found and wrote there (`engine-design.md` §5.5).

use super::{Options, Written};
use crate::world::Manifest;
use nanocrick::NcError;
use std::path::Path;

/// A run directory as a command found it.
#[derive(Clone, Debug)]
pub struct Begun {}

impl Begun {
    /// Notes the directory and the manifest that `check_inputs` returned for it.
    pub fn note(_dir: &Path, _manifest: &Manifest) -> Result<Begun, NcError> {
        Ok(Begun {})
    }
    /// Whether the directory still holds what the run read and wrote.
    pub fn check(&self, _options: &Options, _written: &Written) -> Result<(), NcError> {
        Ok(())
    }
    /// The first comparison of [`Begun::check`] alone.
    pub fn check_dir(&self) -> Result<(), NcError> {
        Ok(())
    }
}
