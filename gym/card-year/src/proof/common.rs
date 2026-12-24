// lane: proof-core
//! The error and the ending every command and suite shares (`proof-design.md` §2, *Exit codes*).

use crate::world::WorldError;
use nanocrick::NcError;

/// An error that ends a command (§2; PROOF-419). A failed check is no error; see [`CommandEnd`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofError {
    /// The exit code: that of the error it was made from, 64 for a usage error, 65, 74 or 75 for a refusal of this leaf.
    pub exit: i32,
    /// The code name, where the error has one (PROOF-016, PROOF-485).
    pub code: Option<&'static str>,
    /// The message.
    pub message: String,
}

impl ProofError {
    /// An error without a code name.
    pub fn new(exit: i32, message: impl Into<String>) -> ProofError {
        ProofError { exit, code: None, message: message.into() }
    }
    /// A refusal of this leaf with a code name of [`code`].
    pub fn refusal(code: &'static str, message: impl Into<String>) -> ProofError {
        let _ = (code, message.into());
        todo!()
    }
    /// A usage error, exit 64 (§2; PROOF-001).
    pub fn usage(message: impl Into<String>) -> ProofError {
        ProofError::new(64, message)
    }
}

/// Code names of the refusals of `run` itself (§2, second table of exit codes; PROOF-485).
pub mod code {
    /// `command.lock` is held; exit 75.
    pub const LOCKED: &str = "CARD-E-LOCKED";
    /// The flags ask for another stream than the manifest's; exit 65.
    pub const STREAM_DIFFERS: &str = "CARD-E-STREAM-DIFFERS";
    /// A savepoint image or an `epoch` line exists and no manifest; exit 65.
    pub const STREAM_LOST: &str = "CARD-E-STREAM-LOST";
    /// `epochs.tsv` does not begin with `format 1`; exit 65.
    pub const EVIDENCE: &str = "CARD-E-EVIDENCE";
    /// An `epoch` line exists and no savepoint image; exit 65.
    pub const IMAGES_LOST: &str = "CARD-E-IMAGES-LOST";
}

impl std::fmt::Display for ProofError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.code {
            Some(code) => write!(f, "{code}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for ProofError {}

/// Keeps exit code, code name and message.
impl From<NcError> for ProofError {
    fn from(e: NcError) -> ProofError {
        ProofError { exit: e.exit_code, code: Some(e.code), message: e.detail }
    }
}

/// Keeps exit code and message.
impl From<WorldError> for ProofError {
    fn from(e: WorldError) -> ProofError {
        ProofError { exit: e.exit, code: None, message: e.message }
    }
}

/// How a command ended when no error ended it (§2; PROOF-014, PROOF-015, PROOF-420).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandEnd {
    /// Failed checks, each with the value required and the value found; printed to stderr. Any of them means exit 1.
    pub failed: Vec<String>,
    /// What was asked for and could not be done. Any of it means exit 2 when nothing failed.
    pub unavailable: Vec<String>,
}

impl CommandEnd {
    /// 1, 2 or 0, by the first row of §2 that applies.
    pub fn exit_code(&self) -> i32 {
        todo!()
    }
}

/// Lowercase hexadecimal digits of `bytes`.
pub fn hex(bytes: &[u8]) -> String {
    let _ = bytes;
    todo!()
}

/// The bytes of an even number of lowercase hexadecimal digits, `None` for any other text.
pub fn unhex(text: &str) -> Option<Vec<u8>> {
    let _ = text;
    todo!()
}
