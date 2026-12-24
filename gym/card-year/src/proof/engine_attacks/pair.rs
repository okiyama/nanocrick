// lane: proof-attacks
//! N11: two processes on one run directory (`proof-design.md` §10).

use super::super::common::hex;
use super::super::determinism::run_command;
use super::super::epochs::{Epochs, FORMAT_LINE};
use super::super::life::{Evidence, Phase};
use super::super::plan::{Cut, Kill, KillClass, KillIndex};
use super::super::{fixtures, rundir, ProofError};
use super::cases::{committed, named, Base};
use super::judge::Check;
use super::sides::{changed, digest_of, life_args, snapshot, CardYear, Sides};
use crate::run::{error, files};
use nc_conformance::cell::{run_limited, Finished};
use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Barrier;
use std::time::Duration;

/// Rounds to land for each guarded pairing (PROOF-507).
pub const ROUNDS: u64 = 20;
/// Rounds of two raw processes, at every scale (PROOF-506). They are counted, not judged.
pub const RAW_ROUNDS: u64 = 20;
/// Rounds started for each one planned before the suite gives up (PROOF-508).
pub const TRIES: u64 = 10;

/// What every line about processes started at once says: a seed cannot bring them back.
const AT_ONCE: &str = "two processes started at once, not replayable";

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

impl Pairing {
    /// What the two are, in words.
    pub const fn name(self) -> &'static str {
        match self {
            Pairing::Runs => "two card-year run",
            Pairing::Lives => "two lives",
            Pairing::Raw => "two raw processes",
        }
    }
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
    following.as_ref() == Ok(reference)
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
        match self.pairing {
            Pairing::Raw => self.started >= self.planned,
            _ => self.landed >= self.planned && self.broken.is_empty(),
        }
    }
    /// The line to print, with the words `not replayable` (PROOF-338, PROOF-506).
    // @spec NC-GYM-CARD-PROOF-338, NC-GYM-CARD-PROOF-506
    pub fn line(&self) -> String {
        let Rounds { pairing, planned, started, landed, wrong, .. } = self;
        let pairing = pairing.name();
        match self.pairing {
            Pairing::Raw => format!("{pairing} started at once: {started} rounds, {wrong} left outputs other than the reference's; not replayable"),
            _ => format!("{pairing} started at once: {started} rounds, {landed} of {planned} landed, {wrong} left outputs other than the reference's; not replayable"),
        }
    }
}

/// Makes rounds until the planned number has landed or [`TRIES`] times as many were started (PROOF-337, PROOF-507, PROOF-508).
// @spec NC-GYM-CARD-PROOF-335, NC-GYM-CARD-PROOF-336, NC-GYM-CARD-PROOF-337, NC-GYM-CARD-PROOF-507, NC-GYM-CARD-PROOF-508
pub fn rounds(case: &'static str, pairing: Pairing, planned: u64, round: &mut dyn FnMut(u64) -> Result<Round, ProofError>) -> Result<Rounds, ProofError> {
    let mut r = Rounds { pairing, planned, started: 0, landed: 0, wrong: 0, broken: Vec::new(), checks: Vec::new() };
    let most = if pairing == Pairing::Raw { planned } else { planned.saturating_mul(TRIES) };
    while r.started < most && r.landed < planned {
        let number = r.started;
        let Round { exits, right } = round(number)?;
        r.started = r.started.wrapping_add(1);
        r.wrong = r.wrong.wrapping_add(u64::from(!right));
        if pairing == Pairing::Raw {
            continue;
        }
        let found = format!("round {number} of {AT_ONCE}: exits {:?} and {:?}", exits[0], exits[1]);
        if exits.iter().any(|exit| ![Some(0), Some(75)].contains(exit)) {
            r.broken.push(format!("{found}, required 0 or 75 of each"));
        }
        if exits.contains(&Some(75)) {
            r.landed = r.landed.wrapping_add(1);
            let verdict = if exits.contains(&Some(0)) { Ok(()) } else { Err(format!("{found}, required 0 beside the 75")) };
            r.checks.push(Check::of(case, "PROOF-335", verdict));
        }
        let verdict = if right { Ok(()) } else { Err(format!("{found}: the run that followed did not have the reference digest")) };
        r.checks.push(Check::of(case, "PROOF-336", verdict));
    }
    Ok(r)
}

/// Runs a command to its end, or to the time limit of a life.
fn finish(mut command: Command, limit: Duration) -> Result<Finished, ProofError> {
    run_limited(&mut command, Some(limit)).map_err(|why| ProofError::new(1, format!("{command:?}: {why}")))
}

/// One process of a pairing.
fn process(binary: &Path, pairing: Pairing, dir: &Path, pause_at: Option<u64>, kill: Option<Kill>) -> Command {
    if pairing != Pairing::Runs {
        return life_args(dir, pairing == Pairing::Raw, pause_at, kill).command(binary);
    }
    let mut command = Command::new(binary);
    command.arg("run").arg("--dir").arg(dir);
    if let Some(position) = pause_at {
        command.arg("--pause-at").arg(position.to_string());
    }
    command
}

/// Makes a directory.
fn fresh(dir: &Path) -> Result<PathBuf, ProofError> {
    std::fs::create_dir_all(dir).map_err(|e| ProofError::new(74, format!("{}: {e}", dir.display())))?;
    Ok(dir.to_owned())
}

/// The stream `short` in the directory `reference`, run undisturbed, and its digest.
fn reference(binary: &Path, scratch: &Path) -> Result<(PathBuf, Base, [u8; 32]), ProofError> {
    let dir = fresh(&scratch.join("reference"))?;
    let mut sides = CardYear { binary: binary.to_owned() };
    let manifest = sides.stream(&named("short")?, &dir)?;
    let base = Base::read(&dir, manifest)?;
    sides.whole(&dir)?;
    let digest = digest_of(&dir)?;
    Ok((dir, base, digest))
}

/// N11 (b): rounds of real processes of `binary`, number `n` in the directory `round-<n>` of `scratch`.
// @spec NC-GYM-CARD-PROOF-506, NC-GYM-CARD-PROOF-507
pub fn together(case: &'static str, pairing: Pairing, binary: &Path, scratch: &Path) -> Result<Rounds, ProofError> {
    let (stream, _, reference) = reference(binary, scratch)?;
    let limit = rundir::life_time_limit(None)?;
    let planned = if pairing == Pairing::Raw { RAW_ROUNDS } else { ROUNDS };
    rounds(case, pairing, planned, &mut |number| {
        let dir = fresh(&scratch.join(format!("round-{number}")))?;
        rundir::link_stream(&stream, &dir)?;
        let line = Barrier::new(2);
        let one = || {
            let command = process(binary, pairing, &dir, None, None);
            line.wait();
            finish(command, limit)
        };
        let [first, second] = std::thread::scope(|scope| {
            let threads = [scope.spawn(one), scope.spawn(one)];
            threads.map(|t| t.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
        });
        // A process that hit the time limit has no exit code; the rest of the round tells what it left.
        let exits = [first, second].map(|ended| ended.ok().and_then(|f| f.status.code()));
        if !some_run_worked(&dir, pairing)? {
            return Err(ProofError::new(1, format!("round {number} of {AT_ONCE}: neither ran, exits {exits:?}")));
        }
        Ok(Round { exits, right: right(&following(binary, pairing, &dir, limit), &reference) })
    })
}

/// The probe's evidence of a round of raw processes, set aside before the run that follows.
pub const EVIDENCE_OF_PAIR: &str = "epochs-of-the-pair.tsv";

/// Whether a process of the round got as far as a `life` line.
///
/// Two raw processes write `epochs.tsv` over each other, and a garbled one would stop the run that follows, although
/// it is no output of the engine. It is moved out of the way.
fn some_run_worked(dir: &Path, pairing: Pairing) -> Result<bool, ProofError> {
    if pairing != Pairing::Raw {
        return Ok(!Epochs::read(dir)?.lives.is_empty());
    }
    let (from, to) = (dir.join(rundir::EPOCHS), dir.join(EVIDENCE_OF_PAIR));
    std::fs::rename(&from, &to).map_err(|e| ProofError::new(74, format!("{}: {e}", from.display())))?;
    Ok(fixtures::read(&to)?.len() > FORMAT_LINE.len().wrapping_add(1))
}

/// The digest after one more run of the directory, alone: the same command, or for raw processes a raw one.
fn following(binary: &Path, pairing: Pairing, dir: &Path, limit: Duration) -> Result<[u8; 32], String> {
    if pairing != Pairing::Raw {
        return run_command(binary, dir, &[]);
    }
    let ended = finish(process(binary, pairing, dir, None, None), limit).map_err(|e| e.message)?;
    if !ended.status.success() {
        return Err(format!("{}: {}", ended.status, ended.stderr));
    }
    digest_of(dir).map_err(|e| e.to_string())
}

/// Runs a paused process of the pairing with `meanwhile` during its pause, then lets it go on to its end.
fn around_a_pause<T>(command: Command, dir: &Path, limit: Duration, meanwhile: impl FnOnce() -> Result<T, ProofError>) -> Result<(Finished, T), ProofError> {
    let go_on = || std::fs::write(dir.join(rundir::CONTINUE), []).map_err(|e| ProofError::new(74, format!("{}: {e}", dir.display())));
    std::thread::scope(|scope| {
        let paused = scope.spawn(|| finish(command, limit));
        // The process's own time limit bounds the wait.
        while !dir.join(rundir::PAUSED).exists() && !paused.is_finished() {
            std::thread::sleep(Duration::from_millis(5));
        }
        let was_paused = !paused.is_finished();
        let result = if was_paused { meanwhile() } else { Err(ProofError::new(1, "the first process ended before its pause")) };
        // Whatever became of the second, the first must not wait for ever.
        go_on()?;
        let ended = paused.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))?;
        match result {
            Ok(value) => Ok((ended, value)),
            Err(e) if was_paused => Err(e),
            Err(e) => Err(ProofError::new(1, format!("{}: {} {}", e.message, ended.status, ended.stderr))),
        }
    })
}

/// N11 (a): the overlap built from pause points, in the directory `run` of `scratch`, beside an undisturbed `reference`.
// @spec NC-GYM-CARD-PROOF-331, NC-GYM-CARD-PROOF-332, NC-GYM-CARD-PROOF-333, NC-GYM-CARD-PROOF-334, NC-GYM-CARD-PROOF-505
pub fn overlap(case: &'static str, pairing: Pairing, binary: &Path, scratch: &Path) -> Result<Vec<Check>, ProofError> {
    let (stream, base, reference) = reference(binary, scratch)?;
    let limit = rundir::life_time_limit(None)?;
    let dir = fresh(&scratch.join("run"))?;
    rundir::link_stream(&stream, &dir)?;
    // The first process holds at the record after the CHECKPOINT of an epoch `a`, which is committed by then.
    let barriers = &base.prediction.barriers;
    let nth = barriers.len() / 3;
    let pause_at = barriers[nth].position.wrapping_add(1);
    let first = process(binary, pairing, &dir, Some(pause_at), None);
    if pairing == Pairing::Raw {
        // Two epochs later there is egress between the two; `killed_later` sees to it.
        let later = barriers[nth.wrapping_add(2)].epoch_id;
        let kill = Kill { class: KillClass::Commit, epoch_id: later, index: KillIndex::After, cut: Cut::Whole };
        let (first, landed) = around_a_pause(first, &dir, limit, || {
            let at = |image: super::super::image::Image| (image.header.epoch_id, image.header.egress_record_offset);
            let before = at(committed(&dir)?);
            let second = finish(process(binary, pairing, &dir, None, Some(kill)), limit)?;
            let evidence = Evidence::read(&rundir::life_path(&dir, 1))?;
            Ok(killed_later(second.status.signal(), evidence.as_ref(), before, at(committed(&dir)?)))
        })?;
        let third = finish(process(binary, pairing, &dir, None, None), limit)?;
        let sink = |dir: &Path| fixtures::read(&dir.join(files::EGRESS));
        let ended = [first.status.code(), third.status.code()];
        return Ok(judge_raw(case, &Overlap { ended, landed, egress: sink(&dir)?, reference: sink(&stream)? }));
    }
    let (first, (second, changes)) = around_a_pause(first, &dir, limit, || {
        let before = snapshot(&dir)?;
        let second = finish(process(binary, pairing, &dir, None, None), limit)?;
        Ok((second, changed(&before, &snapshot(&dir)?)))
    })?;
    let digest = if first.status.success() { digest_of(&dir).map_err(|e| e.to_string()) } else { Err(format!("{}: {}", first.status, first.stderr)) };
    if let (Pairing::Lives, Err(why)) = (pairing, &digest) {
        // No line judges the outputs of the first life, but one that failed is no life that held the lock to its end.
        return Err(ProofError::new(1, format!("the first life: {why}")));
    }
    Ok(judge_refused(case, pairing, &Refused { exit: second.status.code(), stderr: second.stderr, changed: changes, first: digest, reference }))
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
// @spec NC-GYM-CARD-PROOF-331, NC-GYM-CARD-PROOF-505
pub fn judge_raw(case: &'static str, overlap: &Overlap) -> Vec<Check> {
    let mut checks = Vec::new();
    if overlap.landed {
        checks.push(Check::of(case, "PROOF-331", twice_and_missing(&overlap.egress, &overlap.reference)));
    }
    for (exit, which) in overlap.ended.iter().zip(["first", "third"]) {
        let verdict = if *exit == Some(0) { Ok(()) } else { Err(format!("the {which} raw process was to exit 0, found {exit:?}")) };
        checks.push(Check::of(case, "PROOF-505", verdict));
    }
    checks
}

/// Egress of the reference's length in which a record of the reference is there more than once and another not at all.
fn twice_and_missing(egress: &[u8], reference: &[u8]) -> Result<(), String> {
    let mut found: BTreeMap<&[u8], u64> = reference.chunks(128).map(|r| (r, 0)).collect();
    if found.len() != reference.len() / 128 {
        return Err("the records of the reference are not distinct, so none can be told to be there twice".into());
    }
    for record in egress.chunks(128) {
        if let Some(count) = found.get_mut(record) {
            *count = count.wrapping_add(1);
        }
    }
    let (twice, missing) = (found.values().filter(|n| **n > 1).count(), found.values().filter(|n| **n == 0).count());
    if egress.len() == reference.len() && twice > 0 && missing > 0 {
        return Ok(());
    }
    Err(format!(
        "egress was to have {} bytes with some records of the reference twice and others missing, found {} bytes, {twice} more than once, {missing} missing",
        reference.len(),
        egress.len()
    ))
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
// @spec NC-GYM-CARD-PROOF-332, NC-GYM-CARD-PROOF-333, NC-GYM-CARD-PROOF-334
pub fn judge_refused(case: &'static str, pairing: Pairing, refused: &Refused) -> Vec<Check> {
    let (spec, lock) = if pairing == Pairing::Runs { ("PROOF-332", rundir::COMMAND_LOCK) } else { ("PROOF-334", files::LOCK) };
    // Both messages name the lock file after its directory, so `/lock:` is not in `/command.lock:`.
    let of_lock = refused.stderr.contains(error::LOCKED) && refused.stderr.contains(&format!("/{lock}: "));
    let verdict = if refused.exit == Some(75) && of_lock && refused.changed.is_empty() {
        Ok(())
    } else {
        Err(format!("the second was to exit 75 at the file {lock} with every file unchanged, found exit {:?}, changes in {:?}, and {:?}", refused.exit, refused.changed, refused.stderr))
    };
    let mut checks = vec![Check::of(case, spec, verdict)];
    if pairing == Pairing::Runs {
        let verdict = match &refused.first {
            Ok(digest) if *digest == refused.reference => Ok(()),
            Ok(digest) => Err(format!("the first run was to have the digest {}, found {}", hex(&refused.reference), hex(digest))),
            Err(why) => Err(format!("the first run was to finish: {why}")),
        };
        checks.push(Check::of(case, "PROOF-333", verdict));
    }
    checks
}

/// Whether the second process of the raw overlap died where it was to: by `SIGKILL`, as its evidence says after the
/// commit of the epoch `second`, which is later than `first` and has more egress records. Each is the epoch id and the
/// egress record offset of an image header.
pub fn killed_later(signal: Option<i32>, evidence: Option<&Evidence>, first: (u64, u64), second: (u64, u64)) -> bool {
    let after_commit = evidence.is_some_and(|e| e.phase == Phase::After && e.epoch_id == second.0);
    signal == Some(9) && after_commit && second.0 > first.0 && second.1 > first.1
}
