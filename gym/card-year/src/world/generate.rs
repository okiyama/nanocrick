// lane: world-gen
//! `generate` (`world-design.md` §4, §5, §11).

use super::{Manifest, ReferenceModel, WorldError, WorldParams};
use std::path::Path;

/// Raised whenever equal parameters produce different bytes (§3.4; WORLD-205).
pub const GENERATOR_VERSION: u32 = 1;

/// Writes the well-formed stream of `params` and its manifest into `dir`, or finds them there, and returns
/// the manifest (§1, §4, §5; WORLD-003 to WORLD-105, WORLD-198 to WORLD-213). The model is a new
/// [`OracleModel`](super::OracleModel) (WORLD-052).
pub fn generate(params: &WorldParams, dir: &Path) -> Result<Manifest, WorldError> {
    let _ = (params, dir);
    todo!()
}

/// As [`generate`], with the given model, which must not have seen a record (§4.5; WORLD-051 to WORLD-063).
pub fn generate_with(params: &WorldParams, dir: &Path, model: &mut dyn ReferenceModel) -> Result<Manifest, WorldError> {
    let _ = (params, dir, model);
    todo!()
}
