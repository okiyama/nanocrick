// lane: proof-matrix
//! The fixtures table, their streams and the committed goldens (`proof-design.md` §3).

use super::ProofError;
use crate::world::{Manifest, MutationRequest, WorldParams};
use std::path::{Path, PathBuf};

/// The streams of §3 that have a name of their own. `hostile-<kind>` is one name per mutation kind.
pub const NAMES: [&str; 7] = ["golden", "hostile", "short", "hostile-short", "dense", "dense-hostile", "slice"];

/// One fixture (§3; PROOF-247 to PROOF-256).
#[derive(Clone, Debug, PartialEq)]
pub struct Fixture {
    /// Its name.
    pub name: String,
    /// The parameters of the stream, or of the base when it is mutated.
    pub params: WorldParams,
    /// The one mutate request.
    pub mutations: Option<MutationRequest>,
}

/// The fixture of a name, `hostile-<kind>` included; `None` for an unknown name.
pub fn fixture(name: &str) -> Option<Fixture> {
    let _ = name;
    todo!()
}

/// As [`fixture`], with the given parameter set in the place of `WorldParams::slice()`.
pub fn fixture_over(slice: &WorldParams, name: &str) -> Option<Fixture> {
    let _ = (slice, name);
    todo!()
}

/// The names `hostile-<kind>`, in table order of the kinds.
pub fn hostile_kinds() -> Vec<String> {
    todo!()
}

/// Makes the stream of a fixture in `dir`, or finds it there. The base of a mutated one is made in `dir/base` and
/// kept (PROOF-531). Nothing outside `dir` is written and no lock is taken: the caller holds `command.lock` (PROOF-532).
pub fn make(fixture: &Fixture, dir: &Path) -> Result<Manifest, ProofError> {
    let _ = (fixture, dir);
    todo!()
}

/// The committed goldens of `golden` and `hostile` (§3, *Goldens*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Golden {
    /// `ingress.sha256`.
    pub ingress: [u8; 32],
    /// `egress.sha256`.
    pub egress: [u8; 32],
    /// `dlq.sha256`.
    pub dlq: [u8; 32],
    /// `export.sha256`.
    pub export: [u8; 32],
    /// `digest`.
    pub digest: [u8; 32],
}

impl Golden {
    /// `gym/card-year/fixtures/<name>/`.
    pub fn dir(name: &str) -> PathBuf {
        let _ = name;
        todo!()
    }
    /// Reads the five files of a committed fixture.
    pub fn read(name: &str) -> Result<Golden, ProofError> {
        let _ = name;
        todo!()
    }
    /// Reads the five files of `dir`. 66 for a missing file, 65 for one that is not 64 lowercase hexadecimal digits and an LF.
    pub fn read_from(dir: &Path) -> Result<Golden, ProofError> {
        let _ = dir;
        todo!()
    }
    /// Writes the five files into `dir`, which is made if it is missing (PROOF-265).
    pub fn write_golden_files(&self, dir: &Path) -> Result<(), ProofError> {
        let _ = dir;
        todo!()
    }
}
