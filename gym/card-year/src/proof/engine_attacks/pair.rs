// lane: proof-attacks
//! N11: two processes on one run directory (`proof-design.md` §10).

use super::super::life::Evidence;
use super::super::ProofError;
use super::judge::Check;
use std::path::Path;

/// Rounds to land for each guarded pairing (PROOF-507).
pub const ROUNDS: u64 = 0;
/// Rounds of two raw processes, at every scale (PROOF-506). They are counted, not judged.
pub const RAW_ROUNDS: u64 = 0;
/// Rounds started for each one planned before the suite gives up (PROOF-508).
pub const TRIES: u64 = 0;

/// Which two processes meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pairing {
    /// Two `card-year run`, at `command.lock`.
    Runs,
    /// Two lives, at the lock of `start`.
    Lives,
    /// Two raw lives, which meet at nothing.
    Raw,
}

/// One round of two processes started at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Round {
    /// The exit codes; `None` for a process a signal or the time limit ended.
    pub exits: [Option<i32>; 2],
    /// Whether the outputs are the reference's after a following run that was alone: [`right`].
    pub right: bool,
}

/// Whether the run that followed a round, alone, ended with exit 0 and the reference digest. `following` is its
/// digest, or why there is none.
pub fn right(following: &Result<[u8; 32], String>, reference: &[u8; 32]) -> bool {
    let _ = (following, reference);
    todo!()
}

/// The rounds of one pairing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rounds {
    /// The pairing.
    pub pairing: Pairing,
    /// Rounds to land; for [`Pairing::Raw`] rounds to make.
    pub planned: u64,
    /// Rounds started.
    pub started: u64,
    /// Rounds in which one process was refused with 75.
    pub landed: u64,
    /// Rounds that left other outputs than the reference's.
    pub wrong: u64,
    /// Guarded rounds with an exit other than 0 and 75, each with both exits. Any of them fails the suite.
    pub broken: Vec<String>,
    /// PROOF-335 and PROOF-336 of each round; none for [`Pairing::Raw`], whose rounds are counted only.
    pub checks: Vec<Check>,
}

impl Rounds {
    /// Whether the planned number landed and none was broken; of [`Pairing::Raw`], whether the planned number was made.
    pub fn complete(&self) -> bool {
        todo!()
    }
    /// The line to print, with the words `not replayable` (PROOF-338, PROOF-506).
    pub fn line(&self) -> String {
        todo!()
    }
}

/// Makes rounds until the planned number has landed or [`TRIES`] times as many were started (PROOF-337, PROOF-507, PROOF-508).
pub fn rounds(case: &'static str, pairing: Pairing, planned: u64, round: &mut dyn FnMut(u64) -> Result<Round, ProofError>) -> Result<Rounds, ProofError> {
    let _ = (case, pairing, planned, round);
    todo!()
}

/// N11 (b): rounds of real processes of `binary`, number `n` in the directory `round-<n>` of `scratch`.
pub fn together(case: &'static str, pairing: Pairing, binary: &Path, scratch: &Path) -> Result<Rounds, ProofError> {
    let _ = (case, pairing, binary, scratch);
    todo!()
}

/// N11 (a): the overlap built from pause points, in the directory `run` of `scratch`, beside an undisturbed `reference`.
pub fn overlap(case: &'static str, pairing: Pairing, binary: &Path, scratch: &Path) -> Result<Vec<Check>, ProofError> {
    let _ = (case, pairing, binary, scratch);
    todo!()
}

/// What the overlap of raw lives left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overlap {
    /// Exit codes of the first process and of the third.
    pub ended: [Option<i32>; 2],
    /// Whether the second died by its planned kill after a later commit, with egress records between the two.
    pub landed: bool,
    /// The final egress.
    pub egress: Vec<u8>,
    /// The egress of an undisturbed run.
    pub reference: Vec<u8>,
}

/// PROOF-331 and PROOF-505 on a raw overlap. One that did not land gives no check of PROOF-331.
pub fn judge_raw(case: &'static str, overlap: &Overlap) -> Vec<Check> {
    let _ = (case, overlap);
    todo!()
}

/// What the overlap of two guarded processes left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// Exit code of the second process.
    pub exit: Option<i32>,
    /// What it printed to stderr.
    pub stderr: String,
    /// The files that differ after it ended.
    pub changed: Vec<String>,
    /// The digest of the first process after it went on, or why it has none.
    pub first: Result<[u8; 32], String>,
    /// The digest of an undisturbed run.
    pub reference: [u8; 32],
}

/// PROOF-332 and PROOF-333 on two runs, PROOF-334 on two lives. The 75 has to come from the lock where the two meet.
pub fn judge_refused(case: &'static str, pairing: Pairing, refused: &Refused) -> Vec<Check> {
    let _ = (case, pairing, refused);
    todo!()
}

/// Whether the second process of the raw overlap died where it was to: by `SIGKILL`, as its evidence says after the
/// commit of the epoch `second`, which is later than `first` and has more egress records. Each is the epoch id and the
/// egress record offset of an image header.
pub fn killed_later(signal: Option<i32>, evidence: Option<&Evidence>, first: (u64, u64), second: (u64, u64)) -> bool {
    let _ = (signal, evidence, first, second);
    todo!()
}
