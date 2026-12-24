// lane: world-params
//! The error type of the module (`world-design.md` §1, *Exit codes*).

/// Exit code (§1) and message of a refusal or failure.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldError {
    /// 64 a request that is wrong or cannot be met, 65 a stream or manifest that is not what it must be,
    /// 66 an input that does not exist, 70 a disagreement inside the program, 74 a failed file operation.
    pub exit: i32,
    /// `CARD-E-MANIFEST` when the manifest reader refused, else `None`.
    pub code: Option<&'static str>,
    /// What went wrong, naming the parameter, position or directory the requirement asks for.
    pub message: String,
}

impl WorldError {
    /// A refusal by the manifest reader: 65, `CARD-E-MANIFEST` (§1; WORLD-326).
    // @spec NC-GYM-CARD-WORLD-326
    pub(super) fn manifest(message: impl Into<String>) -> WorldError {
        WorldError { exit: 65, code: Some(crate::run::error::MANIFEST), message: message.into() }
    }
    /// An error with this exit code and message, without a code name.
    // @spec NC-GYM-CARD-WORLD-338
    pub fn new(exit: i32, message: impl Into<String>) -> WorldError {
        WorldError { exit, code: None, message: message.into() }
    }
}

impl std::fmt::Display for WorldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for WorldError {}
