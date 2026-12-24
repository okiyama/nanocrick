// lane: proof-measure
//! The conditions a timed run waits for: the lock and the load (`proof-design.md` §12.3).

use crate::proof::ProofError;
use std::fs::File;
use std::path::Path;

/// The lock file without `--lock`, from the current directory.
pub const DEFAULT_LOCK: &str = "target/card-year/measure.lock";
/// The load bound without `--max-load`, in hundredths.
pub const DEFAULT_MAX_LOAD: u32 = 100;
/// The wait without `--wait`, in seconds.
pub const DEFAULT_WAIT_S: u64 = 600;

/// What the gate asks of the machine.
pub trait Machine {
    /// The one-minute load average, in hundredths.
    fn load(&mut self) -> Result<u32, ProofError>;
    /// `CLOCK_MONOTONIC_RAW` in nanoseconds.
    fn now_ns(&mut self) -> u64;
    /// Sleeps at most one second.
    fn pause(&mut self);
}

/// The first field of `/proc/loadavg` in hundredths.
pub fn parse_loadavg(text: &str) -> Option<u32> {
    let _ = text;
    todo!()
}

/// The lock is held, or the machine was too busy, for the whole wait: exit 2. The text says which.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TooBusy(pub String);

/// The exclusive lock and the load bound. Dropping it releases the lock.
#[derive(Debug)]
pub struct Gate {
    _lock: File,
    max_load: u32,
    wait_s: u64,
    highest: u32,
}

impl Gate {
    /// Takes the lock, trying again for `wait_s` seconds (PROOF-387, PROOF-520). Makes the file and its directory.
    pub fn lock(path: &Path, max_load: u32, wait_s: u64, machine: &mut dyn Machine) -> Result<Result<Gate, TooBusy>, ProofError> {
        let _ = (path, max_load, wait_s, machine);
        todo!()
    }
    /// Returns once the load is at or below the bound; every call waits up to `wait_s` seconds of its own (PROOF-386, PROOF-520).
    pub fn wait_until_quiet(&mut self, machine: &mut dyn Machine) -> Result<Result<(), TooBusy>, ProofError> {
        let _ = (machine, self.max_load, self.wait_s);
        todo!()
    }
    /// Reads the load after a timed run, so that a machine that grew busy during the run shows in the report.
    pub fn observe(&mut self, machine: &mut dyn Machine) -> Result<(), ProofError> {
        let _ = machine;
        todo!()
    }
    /// The highest load read so far, waits included, in hundredths.
    pub fn highest_load(&self) -> u32 {
        self.highest
    }
}
