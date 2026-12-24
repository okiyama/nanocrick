// lane: proof-core
//! Argument parsing by hand, and dispatch (`proof-design.md` §2).

use super::args::Command;
use super::ProofError;

/// The usage text. It names neither `life` nor `--pause-at` (PROOF-013).
pub fn usage() -> String {
    todo!()
}

/// Parses the arguments after the program name. Touches no file; every refusal is a usage error (§2; PROOF-001,
/// PROOF-002, PROOF-064).
pub fn parse(args: &[String]) -> Result<Command, ProofError> {
    let _ = args;
    todo!()
}

/// Runs the command and prints what §2 says: the command's text to stdout, failed checks and the error, code
/// name and message last, to stderr. Returns the exit code (§2; PROOF-014 to PROOF-016, PROOF-419 to PROOF-421).
pub fn dispatch(command: Command) -> i32 {
    let _ = command;
    todo!()
}

/// The line that ends stderr when an error ended a command: code name and message on one line (§2; PROOF-016, PROOF-485).
pub fn error_line(error: &ProofError) -> String {
    let _ = error;
    todo!()
}

/// All of `src/main.rs`: parse, dispatch, exit code.
pub fn main() -> i32 {
    todo!()
}
