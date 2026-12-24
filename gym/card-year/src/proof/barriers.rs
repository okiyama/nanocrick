// lane: proof-barriers
//! The suite `barriers`: exhaustive kills of commits (`proof-design.md` §5.6).
//!
//! A case is a chain of three lives over a copy of a prepared run directory: one killed at a call of a commit, one
//! killed at a call of its restore, one that finishes. The whole-call kills of an attack find out which calls the
//! commit makes and how long its writes are; only then are the torn writes planned. Everything the suite asks of the
//! pipeline goes through [`Target`], so that the plan, the counts and the verdict are tested without a process.

use super::args::EpochSelection;
use super::digest::{digest, StateCounts};
use super::epochs::{EpochLine, Epochs, LifeLine, Mark};
use super::fixtures::{fixture, make};
use super::image::{export_bytes, newest, Image};
use super::life::{Evidence, LifeArgs, Phase};
use super::parent::{accepted_ticks, barrier_list, check_disk, check_epochs, check_landed, check_next_life, run_life, Checked, Ended};
use super::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use super::pool::run_cases;
use super::predict::Barrier;
use super::rundir::{image_path, life_path, life_time_limit, link_stream};
use super::scale::constants;
use super::schedule::{predicted_survivor, Timeline};
use super::suite::{AssertionCount, FaultCount};
use super::{ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::{files, run_constants};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

#[cfg(test)]
mod tests;

pub use super::parent::assertion;
use assertion::*;

/// One evaluated check. A check whose condition did not hold is in no list of these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// A name of [`assertion`].
    pub assertion: &'static str,
    /// `None` when it held.
    pub failure: Option<String>,
}

impl From<Checked> for Check {
    fn from(c: Checked) -> Check {
        Check { assertion: c.assertion, failure: c.failure }
    }
}

/// What the suite has to know of a stream. Epochs are positions in the barrier list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// From the uninterrupted run.
    pub timeline: Timeline,
    /// The first epoch whose image holds a statement.
    pub first_statement: Option<u64>,
}

/// What a life left behind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// Its evidence file.
    pub evidence: Option<Evidence>,
    /// Its own `life` line; `None` when it died in its restore.
    pub resumed: Option<LifeLine>,
    /// The first `epoch` line it marked `closed` itself.
    pub first_closed: Option<EpochLine>,
}

/// The savepoint files of a run directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Images {
    /// How many of `sp.a` and `sp.b` exist.
    pub files: u64,
    /// How many of them are valid images.
    pub valid: u64,
}

/// What is attacked, and every question asked about it: the card year, or a model of a savepoint pair in a test.
/// Epochs here are epoch ids, 0 for the state before the first commit, except where a line says position.
pub trait Target: Sync {
    /// Runs every job, on several threads, and returns the results in the order of the jobs (PROOF-413).
    fn run_all<J: Send, R: Send>(&self, jobs: Vec<J>, run: impl Fn(J) -> R + Sync) -> Vec<R>;
    /// Makes the stream and its uninterrupted run.
    fn facts(&self, stream: &'static str) -> Result<Facts, ProofError>;
    /// Makes the run directory that ends at the epoch `from`, by [`stopping_life`]; for 0 one without a savepoint.
    fn prepare(&self, stream: &'static str, from: u64) -> Result<(), ProofError>;
    /// A copy of a prepared directory, for one case.
    fn copy(&self, stream: &'static str, from: u64, case: &str) -> Result<PathBuf, ProofError>;
    /// Runs life `life` with a kill planned. The check is `LANDED`; `before` is the survivor before, a position.
    fn kill(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan, before: u64) -> Result<(Check, Seen), ProofError>;
    /// Runs life `life` to the end of the stream. The check is `FINISHED`.
    fn finish(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan) -> Result<(Check, Seen), ProofError>;
    /// The savepoint files in `dir`.
    fn images(&self, dir: &Path) -> Result<Images, ProofError>;
    /// Checks 2 and 3 of §5.5 on the images in `dir`; `survivor` is the predicted one, a position.
    fn check_disk(&self, stream: &'static str, dir: &Path, survivor: u64) -> Result<Vec<Check>, ProofError>;
    /// Checks 4 and 5 of §5.5 on the life after a kill; `survivor` is a position.
    fn check_next_life(&self, stream: &'static str, survivor: u64, seen: &Seen) -> Vec<Check>;
    /// Digest and epoch lines of a finished directory against the uninterrupted run (PROOF-164).
    fn compare(&self, stream: &'static str, dir: &Path) -> Result<Vec<Check>, ProofError>;
    /// Removes the directory of a case that passed.
    fn discard(&self, dir: &Path);
}

/// The stream whose epochs the scale `fast` names and over which the full product is run.
const SHORT: &str = "short";
/// Every stream of the suite.
const STREAMS: [&str; 3] = [SHORT, "golden", "hostile"];
/// The epoch of `short` for the full product, a position: the first one committed in place (PROOF-163).
const PRODUCT_EPOCH: u64 = 3;
/// The name evidence gives a header write (PROOF-546).
const HEADER: &str = "header";

/// The streams of a scale (PROOF-160 to PROOF-162).
// @spec NC-GYM-CARD-PROOF-160, NC-GYM-CARD-PROOF-161, NC-GYM-CARD-PROOF-162
pub(crate) fn streams(scale: Scale) -> &'static [&'static str] {
    match scale {
        Scale::Fast | Scale::Release => &STREAMS[..1],
        Scale::Long => &STREAMS,
    }
}

/// One epoch attacked from one starting epoch, both positions in the barrier list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Attack {
    /// The epoch whose commit is attacked.
    pub epoch: u64,
    /// The epoch the killed life starts from, 0 for none.
    pub from: u64,
}

/// The attacks on one stream at a scale (PROOF-157, PROOF-160 to PROOF-162).
// @spec NC-GYM-CARD-PROOF-157, NC-GYM-CARD-PROOF-160, NC-GYM-CARD-PROOF-161, NC-GYM-CARD-PROOF-162
pub(crate) fn attacks(scale: Scale, stream: &str, epochs: u64, first_statement: Option<u64>) -> Vec<Attack> {
    let targets: BTreeSet<u64> = match scale {
        Scale::Fast if stream == SHORT => [1, 2, 3, epochs].into_iter().chain(first_statement).filter(|&g| (1..=epochs).contains(&g)).collect(),
        Scale::Fast => BTreeSet::new(),
        Scale::Release | Scale::Long => (1..=epochs).collect(),
    };
    targets.into_iter().flat_map(|epoch| starts(epoch).map(move |from| Attack { epoch, from })).collect()
}

/// The epochs from which the commit of `epoch` is attacked, positions: two before it for a commit from the leaf
/// cache, one before it for a rewrite. Epochs 1 and 2 are created, whatever the life started from.
fn starts(epoch: u64) -> std::ops::Range<u64> {
    epoch - if epoch > 2 { 2 } else { 1 }..epoch
}

/// The numbers of bytes at which a write named `call` of `length` bytes is torn, ascending and each once
/// (PROOF-154 to PROOF-156).
// @spec NC-GYM-CARD-PROOF-154, NC-GYM-CARD-PROOF-155, NC-GYM-CARD-PROOF-156
pub(crate) fn cuts(call: &str, length: u64, scale: Scale) -> Vec<u64> {
    let mut cuts = BTreeSet::from([1, length / 2, length.saturating_sub(1)]);
    if call == HEADER {
        cuts.extend((0..=128).step_by(constants(scale).header_tear_step as usize));
    }
    cuts.into_iter().filter(|&c| c < length).collect()
}

/// One case. Epochs are epoch ids.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Case {
    /// A life from the epoch `from` is killed at the first call after its restore. Its evidence tells how many calls
    /// the restore makes, so that no number is assumed.
    Restore {
        /// The fixture.
        stream: &'static str,
        /// The epoch restored.
        from: u64,
    },
    /// Three lives.
    Chain {
        /// The fixture.
        stream: &'static str,
        /// The epoch whose commit is attacked.
        epoch: u64,
        /// The epoch the first life starts from.
        from: u64,
        /// The call of the commit.
        call: u64,
        /// Bytes written of a torn write.
        cut: Option<u64>,
        /// The call of the second life's restore; `None` until [`rotation`] has settled it.
        restore: Option<u64>,
    },
}

impl Case {
    /// The id `--case` takes, for example `short-epoch3-from2-call9-cut57-restore4`, `…-call9-whole-restore4` and
    /// `short-from2-restore`. A restore call that is not settled is left out.
    pub(crate) fn id(&self) -> String {
        match self {
            Case::Restore { stream, from } => format!("{stream}-from{from}-restore"),
            Case::Chain { stream, epoch, from, call, cut, restore } => {
                let cut = cut.map_or("whole".into(), |c| format!("cut{c}"));
                let restore = restore.map_or(String::new(), |r| format!("-restore{r}"));
                format!("{stream}-epoch{epoch}-from{from}-call{call}-{cut}{restore}")
            }
        }
    }
    /// Reads an id whose restore call is settled; `None` for any other text.
    pub(crate) fn parse(id: &str) -> Option<Case> {
        let parts: Vec<&str> = id.split('-').collect();
        let stream = STREAMS.into_iter().find(|s| *s == parts[0])?;
        let number = |part: &str, name: &str| part.strip_prefix(name)?.parse::<u64>().ok();
        let case = match parts[1..] {
            [from, "restore"] => Case::Restore { stream, from: number(from, "from")? },
            [epoch, from, call, cut, restore] => Case::Chain {
                stream,
                epoch: number(epoch, "epoch")?,
                from: number(from, "from")?,
                call: number(call, "call")?,
                cut: if cut == "whole" { None } else { Some(number(cut, "cut")?) },
                restore: Some(number(restore, "restore")?),
            },
            _ => return None,
        };
        // A number has one spelling, so a case has one id.
        (case.id() == id).then_some(case)
    }
    /// How many kills the case plans.
    pub(crate) fn kills(&self) -> u64 {
        match self {
            Case::Restore { .. } => 1,
            Case::Chain { .. } => 2,
        }
    }
    fn stream(&self) -> &'static str {
        match self {
            Case::Restore { stream, .. } | Case::Chain { stream, .. } => stream,
        }
    }
    fn from(&self) -> u64 {
        match self {
            Case::Restore { from, .. } | Case::Chain { from, .. } => *from,
        }
    }
    /// The case with this restore call; a [`Case::Restore`] has none to set.
    fn with_restore(&self, to: Option<u64>) -> Case {
        let mut case = self.clone();
        if let Case::Chain { restore, .. } = &mut case {
            *restore = to;
        }
        case
    }
}

/// The restore call at which the second life of a chain is killed, below `calls`. A function of the case alone, so a
/// case is the same at every scale (PROOF-158, PROOF-159, PROOF-457).
// @spec NC-GYM-CARD-PROOF-159
pub(crate) fn rotation(epoch: u64, from: u64, call: u64, cut: Option<u64>, calls: u64) -> u64 {
    [epoch, from, call].iter().fold(cut.unwrap_or(0), |sum, &n| sum.wrapping_add(n)) % calls
}

/// A kill that happened: its check 1 of §5.5 held, or it could not be judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Landed {
    /// What the probe observed.
    pub evidence: Evidence,
    /// The predicted survivor, a position. `None` when the evidence fits the plan but names a call that the commit
    /// cannot make: a failed check, and the kill counts neither as landed nor as not landed (PROOF-552).
    pub survivor: Option<u64>,
    /// For a kill in a restore, the savepoint files the restore found.
    pub images: Option<Images>,
}

/// What a case came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CaseResult {
    /// The case, its restore call settled.
    pub case: Case,
    /// The kills that happened, in order.
    pub kills: Vec<Landed>,
    /// Every check that was evaluated, in order.
    pub checks: Vec<Check>,
    /// Ingress offsets at which its lives resumed, of those that got past their restore.
    pub resumed: Vec<u64>,
    /// An error that ended the case.
    pub error: Option<String>,
}

impl CaseResult {
    fn new(case: Case) -> CaseResult {
        CaseResult { case, kills: Vec::new(), checks: Vec::new(), resumed: Vec::new(), error: None }
    }
    /// Whether no error and no failed check ended it. What it left out is for [`judge`].
    fn unbroken(&self) -> bool {
        self.error.is_none() && self.checks.iter().all(|c| c.failure.is_none())
    }
    fn landed(&self) -> u64 {
        self.kills.iter().filter(|k| k.survivor.is_some()).count() as u64
    }
    fn not_judged(&self) -> u64 {
        self.kills.len() as u64 - self.landed()
    }
    /// The checks that were due, by the kills that landed and the epochs the stream has.
    fn owed(&self, epochs: u64) -> BTreeMap<&'static str, u64> {
        let mut owed: Vec<&'static str> = Vec::new();
        for survivor in self.kills.iter().filter_map(|k| k.survivor) {
            owed.extend([LANDED, SURVIVOR]);
            owed.extend(if survivor == 0 { &[NO_IMAGE][..] } else { &[SURVIVOR_INGRESS, SURVIVOR_HEADER] });
        }
        if self.unbroken() && self.kills.len() as u64 == self.case.kills() {
            owed.extend([FINISHED, RESUMED_AT, DIGEST, EPOCHS]);
            if self.kills.last().and_then(|k| k.survivor) < Some(epochs) {
                owed.push(FIRST_EPOCH);
            }
        }
        count(owed)
    }
    fn made(&self) -> BTreeMap<&'static str, u64> {
        count(self.checks.iter().map(|c| c.assertion))
    }
}

fn count<K: Ord>(of: impl IntoIterator<Item = K>) -> BTreeMap<K, u64> {
    let mut counts = BTreeMap::new();
    for key in of {
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}

/// What a run of the suite came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    /// The scale.
    pub scale: Scale,
    /// The cases planned, chains without their restore call unless it was planned with them.
    pub planned: Vec<Case>,
    /// The results.
    pub results: Vec<CaseResult>,
    /// The number of epochs of each stream.
    pub epochs: BTreeMap<&'static str, u64>,
    /// Calls of a restore that finds two images, from the evidence.
    pub restore_calls: Option<u64>,
    /// `--case`: one case was run, and nothing is asked of the others.
    pub single_case: bool,
}

/// Calls of a restore by the number of image files it finds, as far as they are known.
type RestoreCalls = [Option<u64>; 3];

/// The lives of a chain are 1 to 3, also in a directory without a savepoint: life 0 is the one that prepared the
/// directory, and its lines stand in the same `epochs.tsv`.
const FIRST_LIFE: u64 = 1;

/// A plan of this suite: the default topology and no tail, so the case id alone names the kill.
fn plan(kill: Option<Kill>) -> Plan {
    Plan { kill, topology: PlanTopology::default(), tail: Tail::default() }
}

/// The target with what is known of its streams.
struct Attacker<'a, T> {
    target: &'a T,
    facts: BTreeMap<&'static str, Facts>,
}

impl<T: Target> Attacker<'_, T> {
    fn timeline(&self, stream: &str) -> &Timeline {
        &self.facts[stream].timeline
    }
    /// The epoch id of a position.
    fn id(&self, stream: &str, position: u64) -> u64 {
        position.checked_sub(1).map_or(0, |i| self.timeline(stream).epochs[i as usize].epoch_id)
    }
    /// The position of an epoch id, 0 for 0.
    fn position(&self, stream: &str, id: u64) -> Option<u64> {
        match id {
            0 => Some(0),
            _ => self.timeline(stream).epochs.iter().position(|e| e.epoch_id == id).map(|i| i as u64 + 1),
        }
    }

    /// One life with a kill, and the checks after it. The survivor when all of them held. `after_kill`: the life
    /// follows a kill, so checks 4 and 5 are made on it.
    // @spec NC-GYM-CARD-PROOF-462
    fn strike(&self, result: &mut CaseResult, dir: &Path, life: u64, kill: Kill, before: u64, after_kill: bool) -> Result<Option<u64>, ProofError> {
        let stream = result.case.stream();
        let images = if kill.class == KillClass::Restore { Some(self.target.images(dir)?) } else { None };
        let (mut landed, seen) = self.target.kill(stream, dir, life, &plan(Some(kill)), before)?;
        if seen.evidence.is_none() && landed.failure.is_none() {
            landed.failure = Some("the life left no evidence".into());
        }
        let evidence = match seen.evidence.clone() {
            Some(evidence) if landed.failure.is_none() => evidence,
            _ => {
                result.checks.push(landed);
                return Ok(None);
            }
        };
        let survivor = match predicted_survivor(&kill, &evidence, before, self.timeline(stream)) {
            Ok(survivor) => survivor,
            Err(e) => {
                result.checks.push(Check { assertion: SURVIVOR, failure: Some(e.message) });
                result.kills.push(Landed { evidence, survivor: None, images });
                return Ok(None);
            }
        };
        result.checks.push(landed);
        result.kills.push(Landed { evidence, survivor: Some(survivor), images });
        result.resumed.extend(seen.resumed.map(|l| l.ingress));
        if after_kill {
            result.checks.extend(self.target.check_next_life(stream, before, &seen));
        }
        result.checks.extend(self.target.check_disk(stream, dir, survivor)?);
        Ok(result.unbroken().then_some(survivor))
    }

    /// The lives of a case, until one of them fails.
    // @spec NC-GYM-CARD-PROOF-158, NC-GYM-CARD-PROOF-164, NC-GYM-CARD-PROOF-464
    fn lives(&self, result: &mut CaseResult, calls: &RestoreCalls) -> Result<(), ProofError> {
        let planned = result.case.clone();
        let (stream, from) = (planned.stream(), planned.from());
        let before = self.position(stream, from).expect("a planned case starts from an epoch of its stream");
        if let Case::Chain { epoch, call, cut, restore: None, .. } = planned {
            // Only for the id of a case that fails before its survivor is known.
            let calls = calls[before.min(2) as usize].unwrap_or(1);
            result.case = planned.with_restore(Some(rotation(epoch, from, call, cut, calls)));
        }
        let dir = self.target.copy(stream, from, &planned.id())?;
        let mut life = FIRST_LIFE;
        let restore = |survivor, index| Kill { class: KillClass::Restore, epoch_id: self.id(stream, survivor), index, cut: Cut::Whole };
        let survivor = match planned {
            Case::Restore { .. } => self.strike(result, &dir, life, restore(before, KillIndex::After), before, false)?,
            Case::Chain { epoch, call, cut, restore: given, .. } => {
                let kill = Kill { class: KillClass::Commit, epoch_id: epoch, index: KillIndex::At(call), cut: cut.map_or(Cut::Whole, Cut::Bytes) };
                let Some(survivor) = self.strike(result, &dir, life, kill, before, false)? else { return Ok(()) };
                let index = match given {
                    Some(index) => index,
                    None => {
                        let files = survivor.min(2);
                        let calls = calls[files as usize]
                            .ok_or_else(|| ProofError::new(1, format!("how many calls a restore with {files} images makes was not learned")))?;
                        rotation(epoch, from, call, cut, calls)
                    }
                };
                result.case = planned.with_restore(Some(index));
                life += 1;
                self.strike(result, &dir, life, restore(survivor, KillIndex::At(index)), survivor, true)?
            }
        };
        let Some(survivor) = survivor else { return Ok(()) };
        let (finished, seen) = self.target.finish(stream, &dir, life + 1, &plan(None))?;
        result.checks.push(finished);
        result.resumed.extend(seen.resumed.map(|l| l.ingress));
        result.checks.extend(self.target.check_next_life(stream, survivor, &seen));
        if result.unbroken() {
            result.checks.extend(self.target.compare(stream, &dir)?);
        }
        if result.unbroken() {
            self.target.discard(&dir);
        }
        Ok(())
    }

    /// Runs a case. An error ends the case and not the suite, and is part of its result.
    fn run(&self, case: Case, calls: &RestoreCalls) -> CaseResult {
        let mut result = CaseResult::new(case);
        if let Err(e) = self.lives(&mut result, calls) {
            result.error = Some(e.to_string());
        }
        result
    }

    /// Kills at call 0, 1, 2 … of a commit, up to the first kill past its end. A kill that did not land ends the
    /// count too: what comes after it is not known, and the run has failed.
    // @spec NC-GYM-CARD-PROOF-153
    fn count_up(&self, stream: &'static str, attack: Attack, calls: &RestoreCalls) -> Vec<CaseResult> {
        let (epoch, from) = (self.id(stream, attack.epoch), self.id(stream, attack.from));
        let mut results = Vec::new();
        for call in 0.. {
            let result = self.run(Case::Chain { stream, epoch, from, call, cut: None, restore: None }, calls);
            let more = result.kills.first().is_some_and(|k| k.evidence.phase == Phase::Commit);
            results.push(result);
            if !more {
                break;
            }
        }
        results
    }
}

/// The torn writes that follow from a whole kill: one case for each cut of the write it fell on.
fn tears(whole: &CaseResult, scale: Scale) -> Vec<Case> {
    let Case::Chain { stream, epoch, from, call, cut: None, .. } = whole.case else { return Vec::new() };
    let Some(Landed { evidence: Evidence { phase: Phase::Commit, call: name, write: Some((_, length, _)), .. }, .. }) = whole.kills.first() else {
        return Vec::new();
    };
    cuts(name, *length, scale).into_iter().map(|c| Case::Chain { stream, epoch, from, call, cut: Some(c), restore: None }).collect()
}

/// Runs the suite, or the one case `case` (PROOF-153 to PROOF-164, PROOF-462, PROOF-464).
pub(crate) fn drive<T: Target>(target: &T, scale: Scale, case: Option<&str>) -> Result<Run, ProofError> {
    if let Some(id) = case {
        return single(target, scale, id);
    }
    let streams = streams(scale);
    let facts = target.run_all(streams.to_vec(), |s| Ok((s, target.facts(s)?))).into_iter().collect::<Result<BTreeMap<_, _>, ProofError>>()?;
    let short = &facts[SHORT];
    if short.first_statement.is_none() || short.timeline.epochs.len() < 3 {
        return Err(ProofError::new(1, "the stream `short` lacks an epoch to attack: it needs three epochs and one with a statement"));
    }
    let epochs: BTreeMap<_, _> = facts.iter().map(|(&s, f)| (s, f.timeline.epochs.len() as u64)).collect();
    let attacker = Attacker { target, facts };
    let plan: Vec<(&'static str, Attack)> = streams
        .iter()
        .flat_map(|&s| attacks(scale, s, epochs[s], attacker.facts[s].first_statement).into_iter().map(move |a| (s, a)))
        .collect();

    let bases: BTreeSet<(&'static str, u64)> = plan.iter().map(|&(s, a)| (s, a.from)).collect();
    let prepare = |&(s, from): &(&'static str, u64)| target.prepare(s, attacker.id(s, from));
    target.run_all(bases.iter().collect(), prepare).into_iter().collect::<Result<(), ProofError>>()?;

    // The epochs 0, 1 and 2 of `short` leave no, one and two image files.
    let measured: Vec<Case> = (0..3).filter(|&n| bases.contains(&(SHORT, n))).map(|n| Case::Restore { stream: SHORT, from: attacker.id(SHORT, n) }).collect();
    let mut planned = measured.clone();
    let mut results = target.run_all(measured, |c| attacker.run(c, &[None; 3]));
    let mut calls: RestoreCalls = [None; 3];
    for kill in results.iter().flat_map(|r| &r.kills) {
        if let Some(images) = kill.images {
            calls[images.files as usize] = kill.evidence.calls;
        }
    }

    let whole: Vec<CaseResult> = target.run_all(plan, |(s, a)| attacker.count_up(s, a, &calls)).into_iter().flatten().collect();
    planned.extend(whole.iter().map(|r| r.case.with_restore(None)));
    // From here on the number of kills is fixed.
    let mut cases: Vec<Case> = whole.iter().flat_map(|r| tears(r, scale)).collect();
    if scale == Scale::Long {
        cases.extend(whole.iter().flat_map(|r| product(r, attacker.id(SHORT, PRODUCT_EPOCH), calls[2])));
    }
    planned.extend(cases.iter().cloned());
    results.extend(whole);
    results.extend(target.run_all(cases, |c| attacker.run(c, &calls)));
    Ok(Run { scale, planned, results, epochs, restore_calls: calls[2], single_case: false })
}

/// The cases that pair the commit call of a whole kill of `short` at `epoch` with every restore call but the one the
/// kill already had, both as a rewrite and from the cache (PROOF-163).
// @spec NC-GYM-CARD-PROOF-163
fn product(whole: &CaseResult, epoch: u64, restore_calls: Option<u64>) -> Vec<Case> {
    let had = match whole.case {
        Case::Chain { stream: SHORT, epoch: e, restore, .. } if e == epoch => restore,
        _ => return Vec::new(),
    };
    let inside = whole.kills.first().is_some_and(|k| k.evidence.phase == Phase::Commit);
    let calls = if inside { restore_calls.unwrap_or(0) } else { 0 };
    (0..calls).map(Some).filter(|r| *r != had).map(|r| whole.case.with_restore(r)).collect()
}

/// `--case`: the case of an id, as any scale would run it.
fn single<T: Target>(target: &T, scale: Scale, id: &str) -> Result<Run, ProofError> {
    let unknown = || ProofError::usage(format!("the suite barriers has no case {id:?}"));
    let case = Case::parse(id).ok_or_else(unknown)?;
    let stream = case.stream();
    let attacker = Attacker { target, facts: BTreeMap::from([(stream, target.facts(stream)?)]) };
    let from = attacker.position(stream, case.from()).ok_or_else(unknown)?;
    if let Case::Chain { epoch, .. } = case {
        attacker.position(stream, epoch).filter(|&g| g > 0 && starts(g).contains(&from)).ok_or_else(unknown)?;
    }
    target.prepare(stream, case.from())?;
    let epochs = BTreeMap::from([(stream, attacker.timeline(stream).epochs.len() as u64)]);
    let results = vec![attacker.run(case.clone(), &[None; 3])];
    Ok(Run { scale, planned: vec![case], results, epochs, restore_calls: None, single_case: true })
}

/// Everything that makes the run a failure, each naming its case: a kill planned and not landed, a check that failed,
/// a check that was owed and not made, a commit call or a restore call never hit (PROOF-153, PROOF-159, PROOF-462, PROOF-463).
// @spec NC-GYM-CARD-PROOF-462, NC-GYM-CARD-PROOF-463
pub(crate) fn judge(run: &Run) -> Vec<String> {
    let mut failures = unplanned_and_missing(run);
    for result in &run.results {
        let id = result.case.id();
        let again = format!("card-year attack barriers --scale {} --case {id}", run.scale.name());
        failures.extend(faults_of(result, run.epochs[result.case.stream()]).into_iter().map(|what| format!("{id}: {what}; alone: {again}")));
    }
    if !run.single_case {
        failures.extend(commit_calls_missed(run));
        failures.extend(restore_calls_missed(run));
    }
    failures
}

/// Whether the cases run are those planned, each once.
fn unplanned_and_missing(run: &Run) -> Vec<String> {
    if run.planned.is_empty() {
        return vec!["no case was planned".into()];
    }
    let mut open = count(run.planned.iter().cloned());
    let mut failures = Vec::new();
    for result in &run.results {
        let keys = [result.case.clone(), result.case.with_restore(None)];
        match keys.iter().find(|k| open.get(k).is_some_and(|&n| n > 0)) {
            Some(key) => *open.get_mut(key).expect("just found") -= 1,
            None => failures.push(format!("{}: was run and is not in the plan", result.case.id())),
        }
    }
    failures.extend(open.iter().filter(|(_, &n)| n > 0).map(|(case, _)| format!("{}: was planned and has no result", case.id())));
    failures
}

/// What is wrong with one case.
fn faults_of(result: &CaseResult, epochs: u64) -> Vec<String> {
    let mut faults: Vec<String> = result.error.iter().map(|e| format!("ended in an error: {e}")).collect();
    faults.extend(result.checks.iter().filter_map(|c| Some(format!("{}: {}", c.assertion, c.failure.as_ref()?))));
    let (landed, planned) = (result.landed(), result.case.kills());
    if landed != planned && result.not_judged() == 0 {
        faults.push(format!("{landed} of {planned} kills landed, the others did not land"));
    }
    // @spec NC-GYM-CARD-PROOF-158
    for kill in result.kills.iter().filter(|k| k.images.is_some()) {
        let want = if matches!(result.case, Case::Restore { .. }) { Phase::After } else { Phase::Restore };
        if kill.evidence.phase != want {
            faults.push(format!("the kill of the restore landed in the phase {:?} and not in {want:?}", kill.evidence.phase));
        }
    }
    let made = result.made();
    for (name, due) in result.owed(epochs) {
        let made = made.get(name).copied().unwrap_or(0);
        if made != due {
            faults.push(format!("the check {name:?} was due {due} times and made {made} times"));
        }
    }
    faults
}

/// Calls of an attacked commit without a whole kill, and cuts of its writes without a tear, by the evidence.
// @spec NC-GYM-CARD-PROOF-153, NC-GYM-CARD-PROOF-154
fn commit_calls_missed(run: &Run) -> Vec<String> {
    let mut attacks: BTreeMap<(&'static str, u64, u64), Vec<&CaseResult>> = BTreeMap::new();
    for result in &run.results {
        if let Case::Chain { stream, epoch, from, .. } = result.case {
            attacks.entry((stream, epoch, from)).or_default().push(result);
        }
    }
    let mut failures = Vec::new();
    for ((stream, epoch, from), results) in attacks {
        let name = format!("{stream}-epoch{epoch}-from{from}");
        let first = |torn: bool| {
            let of = results.iter().filter(move |r| matches!(r.case, Case::Chain { cut, .. } if cut.is_some() == torn));
            of.filter_map(|r| r.kills.first()).map(|k| &k.evidence)
        };
        let Some(calls) = first(false).filter(|e| e.phase == Phase::After).find_map(|e| e.calls) else {
            failures.push(format!("{name}: no kill past the end of the commit, so the number of its calls is not known"));
            continue;
        };
        let hit: BTreeSet<u64> = first(false).filter(|e| e.phase == Phase::Commit).map(|e| e.ordinal).collect();
        failures.extend((0..calls).filter(|n| !hit.contains(n)).map(|n| format!("{name}: commit call {n} of {calls} was never killed")));
        let torn: BTreeSet<(u64, u64)> = first(true).filter_map(|e| Some((e.ordinal, e.write?.2))).collect();
        for result in &results {
            for case in tears(result, run.scale) {
                if matches!(case, Case::Chain { call, cut: Some(cut), .. } if !torn.contains(&(call, cut))) {
                    failures.push(format!("{}: this tear was never made", case.id()));
                }
            }
        }
    }
    failures
}

/// The restore calls that were killed when the restore found two image files, `valid` of them valid.
fn covered(run: &Run, valid: impl Fn(u64) -> bool) -> BTreeSet<u64> {
    let kills = run.results.iter().flat_map(|r| &r.kills).filter(|k| k.evidence.phase == Phase::Restore);
    kills.filter(|k| k.images.is_some_and(|i| i.files == 2 && valid(i.valid))).map(|k| k.evidence.ordinal).collect()
}

// @spec NC-GYM-CARD-PROOF-159
fn restore_calls_missed(run: &Run) -> Vec<String> {
    let Some(calls) = run.restore_calls else {
        return vec!["how many calls a restore with 2 images makes was not learned".into()];
    };
    let hit = covered(run, |_| true);
    (0..calls).filter(|n| !hit.contains(n)).map(|n| format!("restore call {n} of {calls} with two images was never killed")).collect()
}

/// The kind of fault of each kill a case plans, as the report counts them.
fn fault_kinds(case: &Case) -> &'static [&'static str] {
    match case {
        Case::Restore { .. } => &["restore"],
        Case::Chain { cut: None, .. } => &["commit", "restore"],
        Case::Chain { cut: Some(_), .. } => &["torn write", "restore"],
    }
}

/// The report of a run: counts per kind of fault, checks with the number owed as their floor, lives, and every line
/// of [`judge`].
// @spec NC-GYM-CARD-PROOF-463
pub(crate) fn report(run: &Run) -> SuiteReport {
    let mut faults: BTreeMap<String, FaultCount> = BTreeMap::new();
    // From the plan, so that a case without a result is planned all the same.
    for kind in run.planned.iter().flat_map(fault_kinds) {
        faults.entry(kind.to_string()).or_default().planned += 1;
    }
    let mut assertions: BTreeMap<String, AssertionCount> = BTreeMap::new();
    let mut failed = 0;
    for result in &run.results {
        let epochs = run.epochs[result.case.stream()];
        for (kill, kind) in result.kills.iter().zip(fault_kinds(&result.case)) {
            let count = faults.entry(kind.to_string()).or_default();
            match kill.survivor {
                Some(_) => count.landed += 1,
                None => count.planned = count.planned.saturating_sub(1),
            }
        }
        for check in &result.checks {
            let count = assertions.entry(check.assertion.into()).or_default();
            count.evaluated += 1;
            count.failed += u64::from(check.failure.is_some());
        }
        for (name, due) in result.owed(epochs) {
            assertions.entry(name.into()).or_default().floor += due;
        }
        failed += u64::from(!faults_of(result, epochs).is_empty());
    }
    let resumed = || run.results.iter().flat_map(|r| &r.resumed);
    SuiteReport {
        suite: Suite::Barriers,
        scale: run.scale,
        cases_passed: run.results.len() as u64 - failed,
        cases_failed: failed,
        faults,
        assertions,
        lives_resumed: resumed().filter(|&&at| at > 0).count() as u64,
        lives_fresh: resumed().filter(|&&at| at == 0).count() as u64,
        failures: judge(run),
        notes: notes(run),
        unavailable: None,
        single_case: run.single_case,
    }
}

/// The epochs attacked, the restore calls covered, and the kills that could not be judged.
fn notes(run: &Run) -> Vec<String> {
    let mut attacked: BTreeMap<&'static str, BTreeSet<u64>> = BTreeMap::new();
    for case in &run.planned {
        if let Case::Chain { stream, epoch, .. } = case {
            attacked.entry(stream).or_default().insert(*epoch);
        }
    }
    let list = |ids: BTreeSet<u64>| ids.iter().map(u64::to_string).collect::<Vec<_>>().join(", ");
    let mut notes: Vec<String> = attacked.into_iter().map(|(stream, ids)| format!("{stream}: epochs {}", list(ids))).collect();
    if let Some(calls) = run.restore_calls {
        let (sound, damaged) = (covered(run, |v| v == 2).len(), covered(run, |v| v == 1).len());
        notes.push(format!("restore calls killed: {sound} of {calls} with two valid images, {damaged} of {calls} with one of them damaged"));
    }
    match run.results.iter().map(CaseResult::not_judged).sum::<u64>() {
        0 => {}
        n => notes.push(format!("{n} kills named a call their commit cannot make and count neither as landed nor as not landed")),
    }
    notes
}

/// A life of this suite: nothing but its directory, its number and its plan.
fn life_args(dir: &Path, life: Option<u64>, plan: &Plan) -> LifeArgs {
    LifeArgs {
        dir: dir.into(),
        life,
        plan: plan.clone(),
        evidence: None,
        pause_at: None,
        stop_at_epoch: None,
        check_invariants: false,
        keep_images: None,
        raw: false,
    }
}

/// The life that leaves a run directory at the epoch `epoch_id` (PROOF-464).
// @spec NC-GYM-CARD-PROOF-464
pub(crate) fn stopping_life(dir: &Path, epoch_id: u64) -> LifeArgs {
    LifeArgs { stop_at_epoch: Some(epoch_id), ..life_args(dir, None, &plan(None)) }
}

/// Copies a run directory: the ingress as a hard link, since no life writes it, and every other file as a copy. What
/// stood at `to` is removed first.
// @spec NC-GYM-CARD-PROOF-464
pub(crate) fn copy_run(from: &Path, to: &Path) -> Result<(), ProofError> {
    let copy = || -> std::io::Result<()> {
        if to.exists() {
            std::fs::remove_dir_all(to)?;
        }
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            let target = to.join(entry.file_name());
            if entry.file_name() == files::INGRESS {
                std::fs::hard_link(entry.path(), target)?;
            } else if entry.file_type()?.is_file() {
                std::fs::copy(entry.path(), target)?;
            }
        }
        Ok(())
    };
    copy().map_err(|e| ProofError::new(74, format!("copy of {} to {}: {e}", from.display(), to.display())))
}

/// What the uninterrupted run of a stream left.
struct Reference {
    barriers: Vec<Barrier>,
    epochs: Epochs,
    digest: [u8; 32],
}

/// The card year as the target: lives are processes of the binary, and the checks are those of `parent`.
///
/// Below `barriers/<stream>/` in the scratch directory: `stream/`, `reference/`, `from-<epoch id>/` for each prepared
/// directory, and `cases/<case>/` with the run directory `run/` and the evidence files of the case.
pub struct CardYear {
    binary: PathBuf,
    scale: Scale,
    root: PathBuf,
    references: Mutex<BTreeMap<&'static str, Arc<Reference>>>,
}

impl CardYear {
    /// Over the binary and the scratch directory of `context`.
    pub fn new(context: &SuiteContext) -> Result<CardYear, ProofError> {
        let root = context.scratch.join("barriers");
        remove(&root)?;
        Ok(CardYear { binary: context.binary.clone(), scale: context.scale, root, references: Mutex::default() })
    }
    fn at(&self, stream: &str, name: &str) -> PathBuf {
        self.root.join(stream).join(name)
    }
    fn base(&self, stream: &str, from: u64) -> PathBuf {
        self.at(stream, &format!("from-{from}"))
    }
    /// The uninterrupted run that [`Target::facts`] made.
    fn reference(&self, stream: &str) -> Arc<Reference> {
        let known = self.references.lock().unwrap_or_else(PoisonError::into_inner);
        known.get(stream).expect("the facts of a stream are asked for before anything else about it").clone()
    }
    /// Runs a life in its own process and returns how it ended, with the last lines of its stderr.
    fn run(&self, life: &LifeArgs) -> Result<(Ended, String), ProofError> {
        let (ended, stderr) = run_life(&mut life.command(&self.binary), life_time_limit(Some(self.scale))?)?;
        let said: Vec<&str> = stderr.lines().collect();
        Ok((ended, format!("the life {ended}: {}", said[said.len().saturating_sub(5)..].join(" | "))))
    }
    /// Runs a life that has to end by itself with exit 0.
    fn must_finish(&self, life: &LifeArgs) -> Result<(), ProofError> {
        match self.run(life)? {
            (Ended::Exit(0), _) => Ok(()),
            (_, ending) => Err(ProofError::new(1, format!("{}: {ending}", life.dir.display()))),
        }
    }
    /// The lines that life `life` itself wrote.
    fn seen(dir: &Path, life: u64, evidence: Option<Evidence>) -> Result<Seen, ProofError> {
        let lines = Epochs::read(dir)?;
        Ok(Seen {
            evidence,
            resumed: lines.lives.iter().find(|l| l.life == life).copied(),
            first_closed: lines.epochs.into_iter().find(|e| (e.mark, e.life) == (Mark::Closed, life)),
        })
    }
    fn digest_of(dir: &Path) -> Result<[u8; 32], ProofError> {
        let Some((_, image)) = newest(dir)? else { return Err(ProofError::new(65, format!("{}: no valid image", dir.display()))) };
        let read = |file: &str| std::fs::read(dir.join(file)).map_err(|e| io(&dir.join(file), e));
        Ok(digest(&read(files::EGRESS)?, &read(files::DLQ)?, &export_bytes(&image)))
    }
}

fn io(path: &Path, e: std::io::Error) -> ProofError {
    ProofError::new(74, format!("{}: {e}", path.display()))
}

/// Removes a directory that may be missing.
fn remove(dir: &Path) -> Result<(), ProofError> {
    match std::fs::remove_dir_all(dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(dir, e)),
        _ => Ok(()),
    }
}

impl Target for CardYear {
    fn run_all<J: Send, R: Send>(&self, jobs: Vec<J>, run: impl Fn(J) -> R + Sync) -> Vec<R> {
        run_cases(jobs, run)
    }
    fn facts(&self, stream: &'static str) -> Result<Facts, ProofError> {
        let (source, dir) = (self.at(stream, "stream"), self.at(stream, "reference"));
        let fixture = fixture(stream).ok_or_else(|| ProofError::new(70, format!("no fixture is named {stream}")))?;
        let manifest = make(&fixture, &source)?;
        link_stream(&source, &dir)?;
        self.must_finish(&LifeArgs { keep_images: Some(EpochSelection::All), ..life_args(&dir, None, &plan(None)) })?;
        let barriers = barrier_list(&source)?;
        let epochs = Epochs::read(&dir)?;
        let line = |b: &Barrier| epochs.epoch(b.epoch_id).cloned().ok_or_else(|| ProofError::new(1, format!("the reference has no line for epoch {}", b.epoch_id)));
        let lines = barriers.iter().map(line).collect::<Result<Vec<_>, _>>()?;
        let constants = run_constants(&manifest)?;
        let mut first_statement = None;
        for (g, barrier) in (1..).zip(&barriers) {
            let path = image_path(&dir, barrier.epoch_id);
            let image = Image::read(&path)?.unwrap_or_else(|| Err("it does not exist".into()));
            let image = image.map_err(|why| ProofError::new(1, format!("{}: {why}", path.display())))?;
            if StateCounts::of(&image, &constants).statements > 0 {
                first_statement = Some(g);
                break;
            }
        }
        let (ticks, records) = accepted_ticks(&source.join(files::INGRESS))?;
        let reference = Reference { barriers, digest: CardYear::digest_of(&dir)?, epochs };
        self.references.lock().unwrap_or_else(PoisonError::into_inner).insert(stream, Arc::new(reference));
        Ok(Facts { timeline: Timeline { epochs: lines, ticks, records }, first_statement })
    }
    fn prepare(&self, stream: &'static str, from: u64) -> Result<(), ProofError> {
        let dir = self.base(stream, from);
        remove(&dir)?;
        link_stream(&self.at(stream, "stream"), &dir)?;
        if from == 0 {
            return Ok(());
        }
        self.must_finish(&stopping_life(&dir, from))?;
        let found = newest(&dir)?.map_or(0, |(_, image)| image.header.epoch_id);
        if found != from {
            return Err(ProofError::new(1, format!("{}: a life told to stop at epoch {from} left epoch {found}", dir.display())));
        }
        Ok(())
    }
    fn copy(&self, stream: &'static str, from: u64, case: &str) -> Result<PathBuf, ProofError> {
        let dir = self.at(stream, "cases").join(case).join("run");
        copy_run(&self.base(stream, from), &dir)?;
        Ok(dir)
    }
    fn kill(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan, before: u64) -> Result<(Check, Seen), ProofError> {
        let kill = plan.kill.ok_or_else(|| ProofError::new(70, "a life to be killed has no kill in its plan"))?;
        let path = life_path(dir.parent().unwrap_or(dir), life);
        let (ended, ending) = self.run(&LifeArgs { evidence: Some(path.clone()), ..life_args(dir, Some(life), plan) })?;
        let (evidence, unreadable) = match Evidence::read(&path) {
            Ok(evidence) => (evidence, None),
            Err(e) => (None, Some(e.message)),
        };
        let landed = check_landed(&kill, ended, evidence.as_ref(), before, &self.reference(stream).barriers);
        let failure = landed.err().map(|why| format!("{}; plan {plan}; {ending}", unreadable.unwrap_or(why)));
        Ok((Check { assertion: LANDED, failure }, CardYear::seen(dir, life, evidence)?))
    }
    fn finish(&self, _: &'static str, dir: &Path, life: u64, plan: &Plan) -> Result<(Check, Seen), ProofError> {
        let (ended, ending) = self.run(&life_args(dir, Some(life), plan))?;
        let failure = (ended != Ended::Exit(0)).then_some(ending);
        Ok((Check { assertion: FINISHED, failure }, CardYear::seen(dir, life, None)?))
    }
    fn images(&self, dir: &Path) -> Result<Images, ProofError> {
        let mut images = Images { files: 0, valid: 0 };
        for file in [files::IMAGE_A, files::IMAGE_B] {
            let found = Image::read(&dir.join(file))?;
            images.files += u64::from(found.is_some());
            images.valid += u64::from(found.is_some_and(|image| image.is_ok()));
        }
        Ok(images)
    }
    fn check_disk(&self, stream: &'static str, dir: &Path, survivor: u64) -> Result<Vec<Check>, ProofError> {
        let reference = self.reference(stream);
        let header = newest(dir)?.map(|(_, image)| image.header);
        let checks = check_disk(header.as_ref(), self.images(dir)?.files > 0, survivor, &reference.barriers, &reference.epochs);
        Ok(checks.into_iter().map(Check::from).collect())
    }
    fn check_next_life(&self, stream: &'static str, survivor: u64, seen: &Seen) -> Vec<Check> {
        let checks = check_next_life(survivor, &self.reference(stream).barriers, seen.resumed.as_ref(), seen.first_closed.as_ref());
        checks.into_iter().map(Check::from).collect()
    }
    fn compare(&self, stream: &'static str, dir: &Path) -> Result<Vec<Check>, ProofError> {
        let reference = self.reference(stream);
        let found = CardYear::digest_of(dir)?;
        let failure = (found != reference.digest).then(|| format!("the digest must be {:02x?}, found {found:02x?}", reference.digest));
        let epochs = check_epochs(&reference.epochs, &Epochs::read(dir)?, &reference.barriers);
        Ok(vec![Check { assertion: DIGEST, failure }, epochs.into()])
    }
    fn discard(&self, dir: &Path) {
        // A directory that stays behind costs space and proves nothing, so a failure here is no failure of the case.
        let _ = remove(dir.parent().unwrap_or(dir));
    }
}

/// `attack barriers` (PROOF-153 to PROOF-164, PROOF-462 to PROOF-464).
pub fn barriers(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    Ok(report(&drive(&CardYear::new(context)?, context.scale, context.case.as_deref())?))
}
