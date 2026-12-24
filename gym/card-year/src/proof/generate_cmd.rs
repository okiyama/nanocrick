// lane: proof-core
//! `card-year generate`, `mutate` and `check-stream` (`proof-design.md` §2).

use super::args::{GenerateArgs, MutateArgs, WorldChoice};
use super::{CommandEnd, ProofError};
use crate::world::Manifest;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The directory a choice of stream belongs to when `--dir` is not given (§2; PROOF-004, PROOF-005).
pub fn default_dir(world: &WorldChoice) -> Result<PathBuf, ProofError> {
    let _ = world;
    todo!()
}

/// Writes the chosen stream into `dir`, or finds it there; the caller holds `command.lock` (PROOF-002, PROOF-003, PROOF-046).
pub fn materialize(world: &WorldChoice, dir: &Path) -> Result<Manifest, ProofError> {
    let _ = (world, dir);
    todo!()
}

/// `card-year generate`.
pub fn generate(args: &GenerateArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, out);
    todo!()
}

/// `card-year mutate` (PROOF-006).
pub fn mutate(args: &MutateArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, out);
    todo!()
}

/// `card-year check-stream` (PROOF-007, PROOF-008).
pub fn check_stream(dir: &Path, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (dir, out);
    todo!()
}
