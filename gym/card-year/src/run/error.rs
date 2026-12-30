// lane: run-start
//! The code names of this leaf (`engine-design.md` §5.6). Every function of `run` fails with the engine's
//! `NcError`; `NcError::new` knows only the engine's codes, so errors named here are made by [`refusal`].

use nanocrick::NcError;

/// The lock on the run directory is held; exit 75.
pub const LOCKED: &str = "CARD-E-LOCKED";
/// The manifest is not acceptable; exit 65.
pub const MANIFEST: &str = "CARD-E-MANIFEST";
/// `ingress.bin` is not the file the manifest describes; exit 65.
pub const INGRESS_MISMATCH: &str = "CARD-E-INGRESS-MISMATCH";
/// The stream does not end with a CHECKPOINT and END_OF_STREAM; exit 65.
pub const STREAM_END: &str = "CARD-E-STREAM-END";
/// A valid savepoint image belongs to another run; exit 65.
pub const IMAGE_FOREIGN: &str = "CARD-E-IMAGE-FOREIGN";
/// A valid savepoint image does not show which run it belongs to; exit 65.
pub const IMAGE_UNTAGGED: &str = "CARD-E-IMAGE-UNTAGGED";
/// A sink file is gone whose records a valid image counts; exit 65.
pub const SINK_MISSING: &str = "CARD-E-SINK-MISSING";

/// A file is no regular file, or one a run writes is a symbolic link or has a second name; exit 65.
pub const FILE_KIND: &str = "CARD-E-FILE-KIND";
/// Something changed the files of the directory under a run; exit 65.
pub const CHANGED: &str = "CARD-E-CHANGED";

/// The process is asked to apply a rules version that the manifest does not admit, or the version before without a barrier
/// at which that may end (§5.7); exit 64.
pub const VERSION: &str = "CARD-E-VERSION";

/// An `NcError` with a code name of this leaf and the exit code §5.6 gives it.
pub fn refusal(code: &'static str, detail: impl Into<String>) -> NcError {
    let exit_code = match code {
        LOCKED => 75,
        VERSION => 64,
        _ => 65,
    };
    NcError { exit_code, ..NcError::new(code, detail) }
}
