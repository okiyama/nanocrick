//! Error construction: the stable codes of this crate and their exit codes (`ingress-design.md` §8).
use nc_core::NcError;

/// The sysexits code of `code`: the runtime's table (`nc_core::error::exit_code_of`) plus the
/// ingress codes `NC-E-MAPPING` (64) and `NC-E-INGEST-SCHEMA` (65).
pub fn exit_code(code: &str) -> i32 {
    match code {
        "NC-E-MAPPING" => 64,
        "NC-E-INGEST-SCHEMA" => 65,
        other => nc_core::error::exit_code_of(other),
    }
}

/// An `NcError` with `code`, its exit code from `exit_code` and `detail`.
pub fn nc_err(code: &'static str, detail: impl Into<String>) -> NcError {
    let mut e = NcError::new(code, detail);
    e.exit_code = exit_code(code);
    e
}

/// `NC-E-IO` for an I/O failure on `what`.
pub fn io_err(what: impl std::fmt::Display, e: std::io::Error) -> NcError {
    NcError::io(what, e)
}
