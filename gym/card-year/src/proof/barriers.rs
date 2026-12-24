// lane: proof-barriers
//! The suite `barriers`: exhaustive kills of commits (`proof-design.md` §5.6).
//!
//! A case is a chain of three lives over a copy of a prepared run directory: one killed at a call of a commit, one
//! killed at a call of its restore, one that finishes. The whole-call kills of an attack find out which calls the
//! commit makes and how long its writes are; only then are the torn writes planned. Everything the suite asks of the
//! pipeline goes through [`Target`], so that the plan, the counts and the verdict are tested without a process.

use super::args::EpochSelection;
use super::compare::payments::{calendar::calendar, payment_cases};
use super::digest::{digest, StateCounts};
use super::epochs::{EpochLine, Epochs, LifeLine, Mark};
use super::fixtures::{fixture, make};
use super::image::{export_bytes, newest, Image};
use super::life::{Evidence, LifeArgs, Phase};
use super::parent::{accepted_ticks, barrier_list, check_disk, check_epochs, check_landed, check_next_life, run_life, Checked, Ended};
use super::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use super::pool::{guarded, run_cases};
use super::predict::Barrier;
use super::rundir::{image_path, life_path, life_time_limit, link_stream};
use super::scale::constants;
use super::schedule::{commit_kind, predicted_survivor, CommitKind, Timeline, CLOSING_SYNC};
use super::suite::{AssertionCount, FaultCount};
use super::{ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::{files, run_constants};
use crate::world::Manifest;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

pub mod parts;
pub mod situations;
#[cfg(test)]
mod tests;

use parts::Part;
use situations::Situation;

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
    /// The length of an image file.
    pub image_bytes: u64,
}

impl Facts {
    /// Dead letters committed up to a position.
    fn dead_letters(&self, position: u64) -> u64 {
        position.checked_sub(1).and_then(|i| self.timeline.epochs.get(i as usize)).map_or(0, |e| e.dlq)
    }
    /// The first epoch above 2 whose attack meets dead letters: some are committed in both epochs the killed life
    /// starts from, and some lie in the interval that the kill leaves uncommitted (PROOF-780).
    fn with_dead_letters(&self) -> Option<u64> {
        let on_disk = |&g: &u64| self.dead_letters(g - 2) > 0 && self.dead_letters(g) > self.dead_letters(g - 1);
        (3..=self.timeline.epochs.len() as u64).find(on_disk)
    }
    /// The epoch that the lines name by what is in it: PROOF-160 for `short`, PROOF-780 for `hostile-short`.
    fn named(&self, stream: &str) -> Option<u64> {
        if stream == HOSTILE_SHORT { self.with_dead_letters() } else { self.first_statement }
    }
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
    /// For a torn write whose file was read and holds what the tear leaves: whether that differs from what the whole
    /// write leaves. It does not where the bytes cut off were on disk before.
    pub tear_shows: Option<bool>,
    /// The topology it wrote before it called `start`; `None` when it wrote none (PROOF-1108).
    pub topology: Option<PlanTopology>,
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
    /// The positions of the epochs that have each payment situation; asked for a stream whose facts are known. A target
    /// that knows of none cannot be attacked at rules version 2.
    fn situations(&self, _stream: &'static str) -> Result<BTreeMap<Situation, BTreeSet<u64>>, ProofError> {
        Ok(BTreeMap::new())
    }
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
/// The stream with dead letters, of which one epoch is attacked at every scale (PROOF-780).
const HOSTILE_SHORT: &str = "hostile-short";
/// Every stream of the suite.
const STREAMS: [&str; 4] = [SHORT, HOSTILE_SHORT, "golden", "hostile"];
/// The epoch of `short` for the full product, a position: the first one committed in place (PROOF-163).
const PRODUCT_EPOCH: u64 = 3;
/// The name evidence gives a header write (PROOF-546).
const HEADER: &str = "header";

/// The streams of a scale (PROOF-160 to PROOF-162, PROOF-780).
// @spec NC-GYM-CARD-PROOF-160, NC-GYM-CARD-PROOF-161, NC-GYM-CARD-PROOF-162, NC-GYM-CARD-PROOF-780
pub(crate) fn streams(scale: Scale) -> &'static [&'static str] {
    match scale {
        Scale::Fast | Scale::Release => &STREAMS[..2],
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

/// The attacks on one stream at a scale (PROOF-157, PROOF-160 to PROOF-162, PROOF-780). `named`: [`Facts::named`].
// @spec NC-GYM-CARD-PROOF-157, NC-GYM-CARD-PROOF-160, NC-GYM-CARD-PROOF-161, NC-GYM-CARD-PROOF-162, NC-GYM-CARD-PROOF-780
pub(crate) fn attacks(scale: Scale, stream: &str, epochs: u64, named: Option<u64>) -> Vec<Attack> {
    let targets: BTreeSet<u64> = match scale {
        _ if stream == HOSTILE_SHORT => named.into_iter().collect(),
        Scale::Fast if stream == SHORT => [1, 2, 3, epochs].into_iter().chain(named).filter(|&g| (1..=epochs).contains(&g)).collect(),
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
        STREAMS.into_iter().chain(parts::PAID_STREAMS).find_map(|stream| Case::parse_of(stream, id))
    }
    /// Reads an id of a case over `stream`. One stream's name may begin another's.
    fn parse_of(stream: &'static str, id: &str) -> Option<Case> {
        let parts: Vec<&str> = id.strip_prefix(stream)?.strip_prefix('-')?.split('-').collect();
        let number = |part: &str, name: &str| part.strip_prefix(name)?.parse::<u64>().ok();
        let case = match parts[..] {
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
    /// [`Seen::tear_shows`].
    pub tear_shows: Option<bool>,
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
    /// The offset at which the finishing life resumed.
    pub finished_from: Option<u64>,
    /// The partition that each of its lives was seen to run in, in order; `None` for one that named none.
    pub partitions: Vec<Option<Vec<u64>>>,
    /// An error that ended the case.
    pub error: Option<String>,
}

impl CaseResult {
    fn new(case: Case) -> CaseResult {
        CaseResult { case, kills: Vec::new(), checks: Vec::new(), resumed: Vec::new(), finished_from: None, partitions: Vec::new(), error: None }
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
    /// Which part of the suite it is.
    pub part: Part,
    /// The epochs of its version 2 streams that have each payment situation, positions.
    pub situations: BTreeMap<&'static str, BTreeMap<Situation, BTreeSet<u64>>>,
    /// The cases planned, chains without their restore call unless it was planned with them.
    pub planned: Vec<Case>,
    /// The results.
    pub results: Vec<CaseResult>,
    /// What the uninterrupted run of each stream says.
    pub facts: BTreeMap<&'static str, Facts>,
    /// Calls of a restore that finds two images, from the evidence.
    pub restore_calls: Option<u64>,
    /// `--case`: one case was run, and nothing is asked of the others.
    pub single_case: bool,
}

impl Run {
    fn epochs(&self, stream: &str) -> u64 {
        self.facts[stream].timeline.epochs.len() as u64
    }
}

/// Calls of a restore by the number of image files it finds, as far as they are known.
type RestoreCalls = [Option<u64>; 3];

/// The lives of a chain are 1 to 3, also in a directory without a savepoint: life 0 is the one that prepared the
/// directory, and its lines stand in the same `epochs.tsv`.
const FIRST_LIFE: u64 = 1;

/// A plan in the default topology and without a tail.
fn plan(kill: Option<Kill>) -> Plan {
    Plan { kill, topology: PlanTopology::default(), tail: Tail::default() }
}

/// The position of an epoch id in a barrier list, 0 for 0.
fn position(timeline: &Timeline, id: u64) -> Option<u64> {
    match id {
        0 => Some(0),
        _ => timeline.epochs.iter().position(|e| e.epoch_id == id).map(|i| i as u64 + 1),
    }
}

/// The target with what is known of its streams.
struct Attacker<'a, T> {
    target: &'a T,
    facts: BTreeMap<&'static str, Facts>,
    part: Part,
}

impl<T: Target> Attacker<'_, T> {
    /// A plan of a case: the topology of the part and no tail, so the case id alone names the kill.
    fn plan(&self, kill: Option<Kill>) -> Plan {
        Plan { topology: self.part.topology(), ..plan(kill) }
    }
    fn timeline(&self, stream: &str) -> &Timeline {
        &self.facts[stream].timeline
    }
    /// The epoch id of a position.
    fn id(&self, stream: &str, position: u64) -> u64 {
        position.checked_sub(1).map_or(0, |i| self.timeline(stream).epochs[i as usize].epoch_id)
    }
    /// The position of an epoch id, 0 for 0.
    fn position(&self, stream: &str, id: u64) -> Option<u64> {
        position(self.timeline(stream), id)
    }

    /// One life with a kill, and the checks after it. The survivor when all of them held. `after_kill`: the life
    /// follows a kill, so checks 4 and 5 are made on it.
    // @spec NC-GYM-CARD-PROOF-462
    fn strike(&self, result: &mut CaseResult, dir: &Path, life: u64, kill: Kill, before: u64, after_kill: bool) -> Result<Option<u64>, ProofError> {
        let stream = result.case.stream();
        let images = if kill.class == KillClass::Restore { Some(self.target.images(dir)?) } else { None };
        let (mut landed, seen) = self.target.kill(stream, dir, life, &self.plan(Some(kill)), before)?;
        result.partitions.push(seen.topology.as_ref().map(|t| t.partition.clone()));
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
                result.kills.push(Landed { evidence, survivor: None, images, tear_shows: seen.tear_shows });
                return Ok(None);
            }
        };
        let past_restore = evidence.phase != Phase::Restore;
        result.checks.push(landed);
        result.kills.push(Landed { evidence, survivor: Some(survivor), images, tear_shows: seen.tear_shows });
        result.resumed.extend(seen.resumed.map(|l| l.ingress));
        if after_kill {
            result.checks.extend(self.target.check_next_life(stream, before, &seen));
        }
        // A life without a `life` line is passed over by `check_next_life`, and only one that died in its restore may be.
        if past_restore && seen.resumed.is_none() {
            let why = "the life died after its restore, and epochs.tsv has no line of it".into();
            result.checks.push(Check { assertion: RESUMED_AT, failure: Some(why) });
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
        let dir = self.target.copy(stream, from, &self.part.id(&planned))?;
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
        let (finished, seen) = self.target.finish(stream, &dir, life + 1, &self.plan(None))?;
        result.partitions.push(seen.topology.as_ref().map(|t| t.partition.clone()));
        result.finished_from = seen.resumed.as_ref().map(|l| l.ingress);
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
        if let Err(e) = guarded(|| self.lives(&mut result, calls)) {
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

    /// Makes the directories that cases start from.
    fn prepare(&self, bases: &BTreeSet<(&'static str, u64)>) -> Result<(), ProofError> {
        self.target.run_all(bases.iter().collect(), |&(s, from)| self.target.prepare(s, self.id(s, from))).into_iter().collect()
    }

    /// Kills at every call of each attack, then tears every write that this showed and runs the cases that `more`
    /// makes of a whole kill. Returns the plan and the results.
    fn chains(&self, plan: Vec<(&'static str, Attack)>, scale: Scale, calls: &RestoreCalls, more: impl Fn(&CaseResult) -> Vec<Case>) -> (Vec<Case>, Vec<CaseResult>) {
        let mut results: Vec<CaseResult> = self.target.run_all(plan, |(s, a)| self.count_up(s, a, calls)).into_iter().flatten().collect();
        let mut planned: Vec<Case> = results.iter().map(|r| r.case.with_restore(None)).collect();
        // From here on the number of kills is fixed.
        let mut cases: Vec<Case> = results.iter().flat_map(|r| tears(r, self.part, scale)).collect();
        cases.extend(results.iter().flat_map(more));
        planned.extend(cases.iter().cloned());
        results.extend(self.target.run_all(cases, |c| self.run(c, calls)));
        (planned, results)
    }
}

/// The torn writes that follow from a whole kill: one case for each cut of the write it fell on.
fn tears(whole: &CaseResult, part: Part, scale: Scale) -> Vec<Case> {
    let Case::Chain { stream, epoch, from, call, cut: None, .. } = whole.case else { return Vec::new() };
    let Some(Landed { evidence: Evidence { phase: Phase::Commit, call: name, write: Some((_, length, _)), .. }, .. }) = whole.kills.first() else {
        return Vec::new();
    };
    part.cuts(name, *length, scale).into_iter().map(|c| Case::Chain { stream, epoch, from, call, cut: Some(c), restore: None }).collect()
}

/// Runs the part over rules version 1 alone, or the one case `case` (PROOF-153 to PROOF-164, PROOF-462, PROOF-464).
#[cfg(test)]
pub(crate) fn drive<T: Target>(target: &T, scale: Scale, case: Option<&str>) -> Result<Run, ProofError> {
    if let Some(id) = case {
        return single(target, scale, id);
    }
    let streams = streams(scale);
    let facts = target.run_all(streams.to_vec(), |s| Ok((s, target.facts(s)?))).into_iter().collect::<Result<BTreeMap<_, _>, ProofError>>()?;
    Ok(base(target, scale, facts)?.0)
}

/// The part [`Part::Base`] over streams whose facts are known, and the calls of a restore, which the other parts need.
fn base<T: Target>(target: &T, scale: Scale, facts: BTreeMap<&'static str, Facts>) -> Result<(Run, RestoreCalls), ProofError> {
    let streams = streams(scale);
    let short = &facts[SHORT];
    if short.first_statement.is_none() || short.timeline.epochs.len() < 3 {
        return Err(ProofError::new(1, "the stream `short` lacks an epoch to attack: it needs three epochs and one with a statement"));
    }
    if facts.get(HOSTILE_SHORT).is_some_and(|f| f.with_dead_letters().is_none()) {
        return Err(ProofError::new(1, "the stream `hostile-short` lacks an epoch to attack: none has dead letters before it and in it"));
    }
    let attacker = Attacker { target, facts, part: Part::Base };
    let plan: Vec<(&'static str, Attack)> = streams
        .iter()
        .flat_map(|&s| attacks(scale, s, attacker.timeline(s).epochs.len() as u64, attacker.facts[s].named(s)).into_iter().map(move |a| (s, a)))
        .collect();

    let bases: BTreeSet<(&'static str, u64)> = plan.iter().map(|&(s, a)| (s, a.from)).collect();
    attacker.prepare(&bases)?;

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

    let (more_planned, more) = attacker.chains(plan, scale, &calls, |r| if scale == Scale::Long { product(r, attacker.id(SHORT, PRODUCT_EPOCH), calls[2]) } else { Vec::new() });
    planned.extend(more_planned);
    results.extend(more);
    let run = Run { scale, part: Part::Base, situations: BTreeMap::new(), planned, results, facts: attacker.facts, restore_calls: calls[2], single_case: false };
    Ok((run, calls))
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
    let (part, case) = Part::parse(id).ok_or_else(unknown)?;
    let stream = case.stream();
    let attacker = Attacker { target, facts: BTreeMap::from([(stream, target.facts(stream)?)]), part };
    let from = attacker.position(stream, case.from()).ok_or_else(unknown)?;
    if let Case::Chain { epoch, .. } = case {
        attacker.position(stream, epoch).filter(|&g| g > 0 && starts(g).contains(&from)).ok_or_else(unknown)?;
    }
    target.prepare(stream, case.from())?;
    let results = vec![attacker.run(case.clone(), &[None; 3])];
    Ok(Run { scale, part, situations: BTreeMap::new(), planned: vec![case], results, facts: attacker.facts, restore_calls: None, single_case: true })
}

/// Everything that makes the run a failure, each naming its case: a kill planned and not landed, a check that failed,
/// a check that was owed and not made, a commit call or a restore call never hit (PROOF-153, PROOF-159, PROOF-462, PROOF-463).
// @spec NC-GYM-CARD-PROOF-462, NC-GYM-CARD-PROOF-463
pub(crate) fn judge(run: &Run) -> Vec<String> {
    let mut failures = unplanned_and_missing(run);
    for result in &run.results {
        let id = run.part.id(&result.case);
        let again = format!("card-year attack barriers --scale {} --case {id}", run.scale.name());
        failures.extend(faults_of(run, result).into_iter().map(|what| format!("{id}: {what}; alone: {again}")));
    }
    if !run.single_case {
        failures.extend(attacks_missed(run));
        failures.extend(commit_calls_missed(run));
        if run.part == Part::Base {
            failures.extend(pairs_missed(run));
            failures.extend(restore_calls_missed(run));
        }
        failures.extend(parts::demands(run).into_iter().filter_map(|d| d.failure));
    }
    failures
}

/// Whether the lines ask for an attack on the epoch at position `g`. Written from PROOF-160 to PROOF-162 and PROOF-780
/// for the epochs of the uninterrupted run, and apart from [`attacks`], so that a plan that lost an epoch is noticed.
fn demanded(scale: Scale, stream: &str, g: u64, facts: &Facts) -> bool {
    match stream {
        SHORT => scale > Scale::Fast || g <= 3 || Some(g) == facts.first_statement || g == facts.timeline.epochs.len() as u64,
        HOSTILE_SHORT => Some(g) == facts.with_dead_letters(),
        _ => scale == Scale::Long,
    }
}

/// The attacks that the scale asks for and that were not made, and those made that it does not ask for.
// @spec NC-GYM-CARD-PROOF-781
fn attacks_missed(run: &Run) -> Vec<String> {
    let (mut due, mut failures) = if run.part == Part::Base { Default::default() } else { parts::attacks_due(run) };
    for stream in STREAMS.into_iter().filter(|_| run.part == Part::Base) {
        let Some(facts) = run.facts.get(stream) else {
            if run.scale == Scale::Long || [SHORT, HOSTILE_SHORT].contains(&stream) {
                failures.push(format!("{stream}: the scale asks for this stream, and it was not attacked"));
            }
            continue;
        };
        let ids: Vec<u64> = [0].into_iter().chain(facts.timeline.epochs.iter().map(|e| e.epoch_id)).collect();
        for g in (1..ids.len()).filter(|&g| demanded(run.scale, stream, g as u64, facts)) {
            due.insert((stream, ids[g], ids[g - 1]));
            if g > 2 {
                due.insert((stream, ids[g], ids[g - 2]));
            }
        }
    }
    let made: BTreeSet<_> = run.results.iter().filter_map(|r| if let Case::Chain { stream, epoch, from, .. } = r.case { Some((stream, epoch, from)) } else { None }).collect();
    let name = |(stream, epoch, from): &(&str, u64, u64)| format!("{stream}-epoch{epoch}-from{from}{}", run.part.suffix());
    failures.extend(due.difference(&made).map(|a| format!("{}: the scale asks for this attack, and it was not made", name(a))));
    failures.extend(made.difference(&due).map(|a| format!("{}: this attack was made, and the scale does not ask for it", name(a))));
    failures
}

/// What is wrong with the calls of one commit, as the evidence of its whole kills names them, by ordinal: they have to
/// be those of the table in §5.3 for its kind, and the writes of a full image have to cover it. A call that the engine
/// leaves out, such as the `sync` of the DLQ, changes no byte that outlives a kill, so only its absence here shows it. What the file adapter does inside a call,
/// the evidence does not say.
// @spec NC-GYM-CARD-PROOF-782, NC-GYM-CARD-PROOF-783
fn misshapen(kind: CommitKind, calls: &BTreeMap<u64, &Evidence>, image_bytes: u64) -> Vec<String> {
    let mut want = vec!["sync egress.bin", "sync dlq.bin", "exists", "open"];
    want.extend(match kind {
        CommitKind::Creation => &["set_len", "write_at", HEADER, "sync_data", "rename", "sync_dir"][..],
        CommitKind::Rewrite => &["set_len", "set_len", "write_at", "start_writeback", "write_at", "sync_data", HEADER, CLOSING_SYNC],
        CommitKind::Cached => &["write_at", "start_writeback", "write_at", "sync_data", HEADER, CLOSING_SYNC],
    });
    let mut found: Vec<String> = calls.values().map(|e| if e.call == "sync" { format!("sync {}", e.file) } else { e.call.clone() }).collect();
    // How many writes the slots and the trailer take depends on the dirty pages.
    found.dedup_by(|a, b| a == b && a == "write_at");
    let mut failures = Vec::new();
    if found != want {
        failures.push(format!("a {kind:?} commit makes the calls {want:?}, and those killed were {found:?}"));
    }
    if kind != CommitKind::Cached {
        let mut writes: Vec<(u64, u64)> = calls.values().filter_map(|e| e.write).map(|(offset, length, _)| (offset, length)).collect();
        writes.sort_unstable();
        let end = writes.iter().try_fold(0, |end, &(offset, length)| (offset == end).then_some(offset + length));
        if end != Some(image_bytes) {
            failures.push(format!("the writes killed, (offset, length) {writes:?}, do not cover the {image_bytes} bytes of an image once"));
        }
    }
    failures
}

/// The pairs of PROOF-163 that no case ran, at the scale that asks for them.
// @spec NC-GYM-CARD-PROOF-787
fn pairs_missed(run: &Run) -> Vec<String> {
    let (Scale::Long, Some(facts), Some(restore_calls)) = (run.scale, run.facts.get(SHORT), run.restore_calls) else { return Vec::new() };
    let id = |g: u64| facts.timeline.epochs.get(g as usize - 1).map_or(0, |e| e.epoch_id);
    let mut failures = Vec::new();
    for start in [id(PRODUCT_EPOCH - 2), id(PRODUCT_EPOCH - 1)] {
        let mine = |r: &&CaseResult| matches!(r.case, Case::Chain { stream: SHORT, epoch, from, cut: None, .. } if (epoch, from) == (id(PRODUCT_EPOCH), start));
        let mut hit: BTreeMap<u64, BTreeSet<u64>> = BTreeMap::new();
        for result in run.results.iter().filter(mine) {
            if let [first, second] = &result.kills[..] {
                if first.evidence.phase == Phase::Commit {
                    hit.entry(first.evidence.ordinal).or_default().insert(second.evidence.ordinal);
                }
            }
        }
        if hit.is_empty() {
            failures.push(format!("short-from{start}: no pair of a commit call and a restore call was run"));
        }
        for (call, restores) in hit {
            failures.extend((0..restore_calls).filter(|r| !restores.contains(r)).map(|r| format!("short-from{start}: commit call {call} was never paired with restore call {r}")));
        }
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
            None => failures.push(format!("{}: was run and is not in the plan", run.part.id(&result.case))),
        }
    }
    failures.extend(open.iter().filter(|(_, &n)| n > 0).map(|(case, _)| format!("{}: was planned and has no result", run.part.id(case))));
    failures
}

/// What is wrong with one case.
fn faults_of(run: &Run, result: &CaseResult) -> Vec<String> {
    let stream = result.case.stream();
    let mut faults: Vec<String> = result.error.iter().map(|e| format!("ended in an error: {e}")).collect();
    faults.extend(result.checks.iter().filter_map(|c| Some(format!("{}: {}", c.assertion, c.failure.as_ref()?))));
    faults.extend(parts::partition_fault(result, run.part));
    // What the last life says it loaded is held to the prediction, also where the check above was not made.
    if let (Some(found), Some(survivor)) = (result.finished_from, result.kills.last().and_then(|k| k.survivor)) {
        let want = survivor.checked_sub(1).map_or(0, |i| run.facts[stream].timeline.epochs[i as usize].ingress);
        if found != want && result.unbroken() {
            faults.push(format!("{RESUMED_AT}: the finishing life resumed at {found}, and the image of the survivor ends at {want}"));
        }
    }
    let (landed, planned) = (result.landed(), result.case.kills());
    if landed != planned && result.not_judged() == 0 {
        faults.push(format!("{landed} of {planned} kills landed, the others did not land"));
    }
    // @spec NC-GYM-CARD-PROOF-784
    if matches!(result.case, Case::Chain { cut: Some(_), .. }) && result.kills.first().is_some_and(|k| k.evidence.phase == Phase::Commit && k.tear_shows.is_none()) {
        faults.push("nobody looked at the file that the torn write left".into());
    }
    // @spec NC-GYM-CARD-PROOF-158
    for kill in result.kills.iter().filter(|k| k.images.is_some()) {
        let want = if matches!(result.case, Case::Restore { .. }) { Phase::After } else { Phase::Restore };
        if kill.evidence.phase != want {
            faults.push(format!("the kill of the restore landed in the phase {:?} and not in {want:?}", kill.evidence.phase));
        }
    }
    let made = result.made();
    for (name, due) in result.owed(run.epochs(stream)) {
        let made = made.get(name).copied().unwrap_or(0);
        if made != due {
            faults.push(format!("the check {name:?} was due {due} times and made {made} times"));
        }
    }
    faults
}

/// The numbers of bytes at which the lines ask for a tear of a write. Written from PROOF-154 to PROOF-156 and apart from
/// [`cuts`], so that a plan that lost a cut is noticed.
// @spec NC-GYM-CARD-PROOF-830
fn tears_due(call: &str, length: u64, scale: Scale) -> Vec<u64> {
    let of_a_header = |c: &u64| call == HEADER && (scale != Scale::Fast || c % 8 == 0);
    let mut due: Vec<u64> = (0..=128).filter(of_a_header).chain([1, length / 2, length.saturating_sub(1)]).filter(|&c| c < length).collect();
    due.sort_unstable();
    due.dedup();
    due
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
        let name = format!("{stream}-epoch{epoch}-from{from}{}", run.part.suffix());
        let first = |torn: bool| {
            let of = results.iter().filter(move |r| matches!(r.case, Case::Chain { cut, .. } if cut.is_some() == torn));
            of.filter_map(|r| r.kills.first()).map(|k| &k.evidence)
        };
        let Some(calls) = first(false).filter(|e| e.phase == Phase::After).find_map(|e| e.calls) else {
            failures.push(format!("{name}: no kill past the end of the commit, so the number of its calls is not known"));
            continue;
        };
        let hit: BTreeMap<u64, &Evidence> = first(false).filter(|e| e.phase == Phase::Commit).map(|e| (e.ordinal, e)).collect();
        let facts = &run.facts[stream];
        if let (Some(g), Some(before)) = (position(&facts.timeline, epoch), position(&facts.timeline, from)) {
            failures.extend(misshapen(commit_kind(before, g), &hit, facts.image_bytes).into_iter().map(|why| format!("{name}: {why}")));
        }
        failures.extend((0..calls).filter(|n| !hit.contains_key(n)).map(|n| format!("{name}: commit call {n} of {calls} was never killed")));
        let torn: BTreeSet<(u64, u64)> = first(true).filter_map(|e| Some((e.ordinal, e.write?.2))).collect();
        let mut shown: BTreeMap<u64, bool> = BTreeMap::new();
        for kill in results.iter().filter(|r| matches!(r.case, Case::Chain { cut: Some(_), .. })).filter_map(|r| r.kills.first()) {
            *shown.entry(kill.evidence.ordinal).or_default() |= kill.tear_shows == Some(true);
        }
        // @spec NC-GYM-CARD-PROOF-786
        failures.extend(shown.iter().filter(|(_, &shows)| !shows).map(|(n, _)| format!("{name}: no tear of commit call {n} left other bytes than the whole write")));
        for (n, evidence) in &hit {
            let due = evidence.write.map_or(Vec::new(), |(_, length, _)| run.part.tears_due(&evidence.call, length, run.scale));
            failures.extend(due.iter().filter(|&&c| !torn.contains(&(*n, c))).map(|c| format!("{name}: the tear of commit call {n} after {c} bytes was never made")));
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

/// The checks that every case makes, whose floor is the number of cases.
const IN_EVERY_CASE: [&str; 5] = [LANDED, SURVIVOR, FINISHED, DIGEST, EPOCHS];

/// The report of a run: counts per kind of fault, the cases in which each check was made, lives, and every line of
/// [`judge`], which also holds each case to the number of times it owes a check.
// @spec NC-GYM-CARD-PROOF-463, NC-GYM-CARD-PROOF-140, NC-GYM-CARD-PROOF-458
pub(crate) fn report(run: &Run) -> SuiteReport {
    let mut faults: BTreeMap<String, FaultCount> = BTreeMap::new();
    // From the plan, so that a case without a result is planned all the same.
    for kind in run.planned.iter().flat_map(fault_kinds) {
        faults.entry(kind.to_string()).or_default().planned += 1;
    }
    let mut assertions: BTreeMap<String, AssertionCount> = BTreeMap::new();
    let mut failed = 0;
    for result in &run.results {
        let epochs = run.epochs(result.case.stream());
        for (kill, kind) in result.kills.iter().zip(fault_kinds(&result.case)) {
            let count = faults.entry(kind.to_string()).or_default();
            match kill.survivor {
                Some(_) => count.landed += 1,
                None => count.planned = count.planned.saturating_sub(1),
            }
        }
        for name in result.made().into_keys() {
            let count = assertions.entry(name.into()).or_default();
            count.evaluated += 1;
            count.failed += u64::from(result.checks.iter().any(|c| c.assertion == name && c.failure.is_some()));
        }
        let owed = result.owed(epochs).into_keys().filter(|name| !IN_EVERY_CASE.contains(name));
        for name in owed.chain(IN_EVERY_CASE) {
            assertions.entry(name.into()).or_default().floor += 1;
        }
        failed += u64::from(!faults_of(run, result).is_empty());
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
    if let Some(calls) = run.restore_calls.filter(|_| run.part == Part::Base) {
        let (sound, damaged) = (covered(run, |v| v == 2).len(), covered(run, |v| v == 1).len());
        notes.push(format!("restore calls killed: {sound} of {calls} with two valid images, {damaged} of {calls} with one of them damaged"));
    }
    let torn = || run.results.iter().filter(|r| matches!(r.case, Case::Chain { cut: Some(_), .. })).filter_map(|r| r.kills.first()?.tear_shows);
    let (shown, looked_at) = (torn().filter(|&shows| shows).count(), torn().count());
    // @spec NC-GYM-CARD-PROOF-785
    notes.push(format!("torn writes: {shown} of {looked_at} left other bytes in the file than the whole write leaves"));
    match run.results.iter().map(CaseResult::not_judged).sum::<u64>() {
        0 => {}
        n => notes.push(format!("{n} kills named a call their commit cannot make and count neither as landed nor as not landed")),
    }
    match run.part {
        Part::Partition(_) => notes.into_iter().map(|n| format!("{}: {n}", run.part.suffix().trim_start_matches('-'))).collect(),
        _ => notes,
    }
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
    /// Runs a life in its own process and returns how it ended, with the last lines of its stderr and the topology it
    /// named there.
    // @spec NC-GYM-CARD-PROOF-1108
    fn run(&self, life: &LifeArgs) -> Result<(Ended, String, Option<PlanTopology>), ProofError> {
        let (ended, stderr) = run_life(&mut life.command(&self.binary), life_time_limit(Some(self.scale))?)?;
        let said: Vec<&str> = stderr.lines().collect();
        let topology = parts::topology_of(&stderr);
        Ok((ended, format!("the life {ended}: {}", said[said.len().saturating_sub(5)..].join(" | ")), topology))
    }
    /// Runs a life that has to end by itself with exit 0.
    fn must_finish(&self, life: &LifeArgs) -> Result<(), ProofError> {
        match self.run(life)? {
            (Ended::Exit(0), ..) => Ok(()),
            (_, ending, _) => Err(ProofError::new(1, format!("{}: {ending}", life.dir.display()))),
        }
    }
    /// The lines that life `life` itself wrote.
    fn seen(dir: &Path, life: u64, evidence: Option<Evidence>) -> Result<Seen, ProofError> {
        let lines = Epochs::read(dir)?;
        Ok(Seen {
            evidence,
            tear_shows: None,
            topology: None,
            resumed: lines.lives.iter().find(|l| l.life == life).copied(),
            first_closed: lines.epochs.into_iter().find(|e| (e.mark, e.life) == (Mark::Closed, life)),
        })
    }
    /// Whether the file that a killed write went to holds what the evidence says: the bytes written, as the
    /// uninterrupted run's image has them, and from there on what stood in the file before the commit. `Ok(true)` when
    /// a whole write would have left other bytes; `Err` is why the write was not cut there.
    // @spec NC-GYM-CARD-PROOF-784
    fn write_left(&self, stream: &str, dir: &Path, kill: &Kill, before: u64, evidence: &Evidence) -> Result<Result<bool, String>, ProofError> {
        let Some((offset, length, written)) = evidence.write else { return Ok(Ok(false)) };
        let read = |path: PathBuf| -> Result<Vec<u8>, ProofError> {
            let bytes = std::fs::read(&path).map_err(|e| io(&path, e))?;
            let part = bytes.get(offset as usize..(offset + length) as usize);
            part.map(<[u8]>::to_vec).ok_or_else(|| ProofError::new(1, format!("{}: has no bytes {offset} to {}", path.display(), offset + length)))
        };
        let barriers = &self.reference(stream).barriers;
        let target = barriers.iter().position(|b| b.epoch_id == kill.epoch_id).map_or(0, |i| i as u64 + 1);
        let whole = read(image_path(&self.at(stream, "reference"), kill.epoch_id))?;
        // A creation and a rewrite begin with a file of zeros; only a commit from the cache writes over an older image.
        let old = match commit_kind(before, target) {
            CommitKind::Cached => read(self.base(stream, barriers[before as usize - 1].epoch_id).join(&evidence.file))?,
            _ => vec![0; length as usize],
        };
        let found = read(dir.join(&evidence.file))?;
        let cut = written as usize;
        // FORK: a cut that leaves what the whole write leaves, as behind the 128 bytes of a header, lands: PROOF-154 to
        // PROOF-156 ask for it. The other reading, that it tore nothing and did not land, would strike those cuts.
        if found[..cut] == whole[..cut] && found[cut..] == old[cut..] {
            return Ok(Ok(whole[cut..] != old[cut..]));
        }
        let what = if found == whole { "all of its bytes are there" } else { "the file holds neither the old nor the new bytes" };
        Ok(Err(format!("the write of {length} bytes at {offset} of {} was to end after {written}, and {what}", evidence.file)))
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

/// The image of an epoch that the uninterrupted run kept.
fn kept_image(dir: &Path, epoch_id: u64) -> Result<Image, ProofError> {
    let path = image_path(dir, epoch_id);
    let image = Image::read(&path)?.unwrap_or_else(|| Err("it does not exist".into()));
    image.map_err(|why| ProofError::new(1, format!("{}: {why}", path.display())))
}

/// Writes a stream of the suite: a payment case, the calendar or a fixture.
fn write_stream(stream: &str, dir: &Path) -> Result<Manifest, ProofError> {
    if stream == "calendar" {
        return calendar().write(dir, stream);
    }
    if let Some(case) = payment_cases().into_iter().find(|case| case.id == stream) {
        return case.stream.write(dir, &stream.to_lowercase());
    }
    make(&fixture(stream).ok_or_else(|| ProofError::new(70, format!("no fixture is named {stream}")))?, dir)
}

impl Target for CardYear {
    fn run_all<J: Send, R: Send>(&self, jobs: Vec<J>, run: impl Fn(J) -> R + Sync) -> Vec<R> {
        run_cases(jobs, run)
    }
    fn facts(&self, stream: &'static str) -> Result<Facts, ProofError> {
        let (source, dir) = (self.at(stream, "stream"), self.at(stream, "reference"));
        let manifest = write_stream(stream, &source)?;
        link_stream(&source, &dir)?;
        self.must_finish(&LifeArgs { keep_images: Some(EpochSelection::All), ..life_args(&dir, None, &plan(None)) })?;
        let barriers = barrier_list(&source)?;
        let epochs = Epochs::read(&dir)?;
        let line = |b: &Barrier| epochs.epoch(b.epoch_id).cloned().ok_or_else(|| ProofError::new(1, format!("the reference has no line for epoch {}", b.epoch_id)));
        let lines = barriers.iter().map(line).collect::<Result<Vec<_>, _>>()?;
        let constants = run_constants(&manifest)?;
        let mut first_statement = None;
        for (g, barrier) in (1..).zip(&barriers) {
            let image = kept_image(&dir, barrier.epoch_id)?;
            if StateCounts::of(&image, &constants).statements > 0 {
                first_statement = Some(g);
                break;
            }
        }
        let (ticks, records) = accepted_ticks(&source.join(files::INGRESS))?;
        let reference = Reference { barriers, digest: CardYear::digest_of(&dir)?, epochs };
        self.references.lock().unwrap_or_else(PoisonError::into_inner).insert(stream, Arc::new(reference));
        let image = self.at(stream, "reference").join(files::IMAGE_A);
        let image_bytes = std::fs::metadata(&image).map_err(|e| io(&image, e))?.len();
        Ok(Facts { timeline: Timeline { epochs: lines, ticks, records }, first_statement, image_bytes })
    }
    // @spec NC-GYM-CARD-PROOF-890, NC-GYM-CARD-PROOF-891
    fn situations(&self, stream: &'static str) -> Result<BTreeMap<Situation, BTreeSet<u64>>, ProofError> {
        let dir = self.at(stream, "reference");
        let constants = run_constants(&Manifest::read(&dir.join(files::MANIFEST))?)?;
        let mut found: BTreeMap<Situation, BTreeSet<u64>> = BTreeMap::new();
        let mut before = Vec::new();
        for (g, barrier) in (1..).zip(&self.reference(stream).barriers) {
            let after = kept_image(&dir, barrier.epoch_id)?.slots;
            for situation in situations::situations(&before, &after, &constants) {
                found.entry(situation).or_default().insert(g);
            }
            before = after;
        }
        Ok(found)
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
        let (ended, ending, topology) = self.run(&LifeArgs { evidence: Some(path.clone()), ..life_args(dir, Some(life), plan) })?;
        let (evidence, unreadable) = match Evidence::read(&path) {
            Ok(evidence) => (evidence, None),
            Err(e) => (None, Some(e.message)),
        };
        let landed = check_landed(&kill, ended, evidence.as_ref(), before, &self.reference(stream).barriers);
        // The probe's word that it cut a write is no proof that the file was cut.
        let looked = match (&landed, &evidence) {
            (Ok(()), Some(evidence)) if kill.class == KillClass::Commit => self.write_left(stream, dir, &kill, before, evidence)?,
            _ => Ok(false),
        };
        let tear_shows = looked.as_ref().ok().copied().filter(|_| landed.is_ok() && matches!(kill.cut, Cut::Bytes(_)));
        let failure = landed.and(looked).err().map(|why| format!("{}; plan {plan}; {ending}", unreadable.unwrap_or(why)));
        Ok((Check { assertion: LANDED, failure }, Seen { tear_shows, topology, ..CardYear::seen(dir, life, evidence)? }))
    }
    fn finish(&self, _: &'static str, dir: &Path, life: u64, plan: &Plan) -> Result<(Check, Seen), ProofError> {
        let (ended, ending, topology) = self.run(&life_args(dir, Some(life), plan))?;
        let failure = (ended != Ended::Exit(0)).then_some(ending);
        Ok((Check { assertion: FINISHED, failure }, Seen { topology, ..CardYear::seen(dir, life, None)? }))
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

/// `attack barriers` (PROOF-153 to PROOF-164, PROOF-462 to PROOF-464, PROOF-780 to PROOF-787, PROOF-890 to PROOF-899, PROOF-1105 to PROOF-1109).
pub fn barriers(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    parts::attack(&CardYear::new(context)?, context.scale, context.case.as_deref())
}
