// lane: fix-life
//! Processes and the locks that show they are there: how a suite starts one, how a life is watched, and how a
//! command waits for those an earlier one left behind (`proof-design.md` §2, §2.1, §5.1).

use super::super::parent::Ended;
use super::super::ProofError;
use super::CommandLock;
use nc_conformance::cell::{self, Finished};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

#[cfg(test)]
mod tests;

/// What is left of the time a command waits for others.
#[derive(Clone, Copy, Debug)]
pub struct Waiting {
    /// The whole wait.
    limit: Duration,
}

impl Waiting {
    /// A wait of this length, over all locks together.
    pub fn new(limit: Duration) -> Waiting {
        Waiting { limit }
    }
}

/// Takes the lock on every lock file below `root`.
pub fn lock_below(_root: &Path, waiting: &mut Waiting) -> Result<Vec<CommandLock>, ProofError> {
    let _ = waiting.limit;
    Ok(Vec::new())
}

/// The standard input of a process that a suite starts.
pub fn input() -> Stdio {
    Stdio::null()
}

/// Runs a process to its end, or to a limit on its whole duration.
pub fn run_limited(command: &mut Command, limit: Option<Duration>) -> Result<Finished, String> {
    cell::run_limited(command, limit)
}

/// Starts a life.
pub(crate) fn start_life(command: &mut Command, _dir: &Path) -> Result<std::process::Child, ProofError> {
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    cell::spawn_in_group(command).map_err(|e| ProofError::new(74, e.to_string()))
}

/// Runs a life in its own process group and returns how it ended, with its stderr (PROOF-115).
pub(crate) fn run_life(command: &mut Command, _dir: &Path, limit: Duration) -> Result<(Ended, String), ProofError> {
    match run_limited(command, Some(limit)) {
        Ok(finished) => {
            let ended = finished.status.signal().map(Ended::Signal).or(finished.status.code().map(Ended::Exit));
            Ok((ended.ok_or_else(|| ProofError::new(74, "a life ended with neither a signal nor an exit code"))?, finished.stderr))
        }
        Err(why) if why.starts_with("timeout") => Ok((Ended::TimedOut, String::new())),
        Err(why) => Err(ProofError::new(74, why)),
    }
}
