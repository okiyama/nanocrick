// lane: proof-measure
//! The conditions a timed run waits for: the lock and the load (`proof-design.md` §12.3).

use crate::proof::ProofError;
use std::fs::{File, TryLockError};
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
    let (whole, cents) = text.split_whitespace().next()?.split_once('.')?;
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(cents) || cents.len() != 2 {
        return None;
    }
    whole.parse::<u32>().ok()?.checked_mul(100)?.checked_add(cents.parse().ok()?)
}

/// The lock is held, or the machine was too busy, for the whole wait: exit 2. The text says which.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TooBusy(pub String);

/// The exclusive lock and the load bound. Dropping it releases the lock.
#[derive(Debug)]
pub struct Gate {
    /// The open lock file; the kernel ties the lock to this handle.
    lock: File,
    max_load: u32,
    wait_s: u64,
    /// Highest loads, in hundredths: before a run was let start, and at the end of one.
    highest_waiting: u32,
    highest_after_runs: u32,
}

impl Gate {
    /// Takes the lock, trying again for `wait_s` seconds (PROOF-387, PROOF-520). Makes the file and its directory.
    // @spec NC-GYM-CARD-PROOF-387, NC-GYM-CARD-PROOF-520
    pub fn lock(path: &Path, max_load: u32, wait_s: u64, machine: &mut dyn Machine) -> Result<Result<Gate, TooBusy>, ProofError> {
        let failed = |e: std::io::Error| ProofError::new(74, format!("{}: {e}", path.display()));
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(failed)?;
        }
        // Not truncated: whatever the file holds is not ours.
        let file = File::options().read(true).write(true).create(true).truncate(false).open(path).map_err(failed)?;
        let taken = wait_for(wait_s, machine, |_| match file.try_lock() {
            Ok(()) => Ok(Some(())),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(e)) => Err(failed(e)),
        })?;
        Ok(match taken {
            Some(()) => Ok(Gate { lock: file, max_load, wait_s, highest_waiting: 0, highest_after_runs: 0 }),
            None => Err(TooBusy(format!("{}: the lock was held elsewhere for {wait_s} s", path.display()))),
        })
    }
    /// Returns once the load is at or below the bound; every call waits up to `wait_s` seconds of its own (PROOF-386, PROOF-520).
    // @spec NC-GYM-CARD-PROOF-386, NC-GYM-CARD-PROOF-520
    pub fn wait_until_quiet(&mut self, machine: &mut dyn Machine) -> Result<Result<(), TooBusy>, ProofError> {
        let (max_load, wait_s) = (self.max_load, self.wait_s);
        let mut last = 0;
        let quiet = wait_for(wait_s, machine, |machine| {
            last = machine.load()?;
            self.highest_waiting = self.highest_waiting.max(last);
            Ok((last <= max_load).then_some(()))
        })?;
        Ok(quiet.ok_or_else(|| {
            TooBusy(format!("the load average stayed above {} for {wait_s} s and was {} at last", hundredths(max_load), hundredths(last)))
        }))
    }
    /// Reads the load after a timed run, so that a machine that grew busy during the run shows in the report.
    pub fn observe(&mut self, machine: &mut dyn Machine) -> Result<(), ProofError> {
        self.highest_after_runs = self.highest_after_runs.max(machine.load()?);
        Ok(())
    }
    /// The highest load read at the end of a timed run, in hundredths.
    // @spec NC-GYM-CARD-PROOF-796
    pub fn highest_after_runs(&self) -> u32 {
        self.highest_after_runs
    }
    /// The highest load read before a timed run was let start, in hundredths.
    // @spec NC-GYM-CARD-PROOF-796
    pub fn highest_waiting(&self) -> u32 {
        self.highest_waiting
    }
}

/// Asks again each second until `ready` gives a value or `wait_s` seconds have passed.
fn wait_for<T>(
    wait_s: u64,
    machine: &mut dyn Machine,
    mut ready: impl FnMut(&mut dyn Machine) -> Result<Option<T>, ProofError>,
) -> Result<Option<T>, ProofError> {
    let start = machine.now_ns();
    loop {
        if let Some(value) = ready(machine)? {
            return Ok(Some(value));
        }
        if machine.now_ns().saturating_sub(start) >= wait_s.saturating_mul(1_000_000_000) {
            return Ok(None);
        }
        machine.pause();
    }
}

/// Hundredths as a decimal number with two places.
pub fn hundredths(value: u32) -> String {
    format!("{}.{:02}", value / 100, value % 100)
}

impl Drop for Gate {
    /// Unlocks instead of only closing the handle: a process that is being started holds a copy of it for a moment.
    fn drop(&mut self) {
        // Closing the handle, which follows, is all that is left to try.
        let _ = self.lock.unlock();
    }
}
