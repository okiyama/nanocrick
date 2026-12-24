// lane: proof-evidence
//! Kills from outside the process; not replayable (`proof-design.md` §5.7).
//!
//! [`drive`] holds the rules of one run and sees the lives through [`Lives`]; [`Processes`] is the
//! implementation over real `card-year run` processes. No clock is read here: the length of an uninterrupted
//! run is the wall time `nc_conformance::cell::run_limited` returns, and a delay is slept, not measured.

use super::attack_cmd::ended_by;
use super::compare::payments::calendar;
use super::epochs::{EpochLine, Epochs, Mark};
use super::pool::guarded;
use super::suite::AssertionCount;
use super::{fixtures, image, rundir, ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::files;
use nc_conformance::cell::{kill_group, one_line, run_limited, spawn_in_group, time_limit};
use nc_datagen::SplitMix64;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// The streams, the same at every scale (PROOF-359).
pub const STREAMS: [&str; 5] = ["hostile", "dense", "payments", "hostile-payments", CALENDAR];
/// The stream that is no fixture: payment case after payment case, one cycle day each (`proof-design.md` §9.3).
const CALENDAR: &str = "calendar";
/// The stream with fewer epochs than a run has planned kills. It counts towards no floor of first epochs.
const SHORT_STREAM: &str = "dense";
/// The run number of `<stream>-restore`, the run that cuts a restore short (PROOF-915).
pub const RESTORE_RUN: u32 = 0;
/// Runs over each stream (PROOF-359).
pub const RUNS_PER_STREAM: u32 = 2;
/// Kills that must land in a run (PROOF-359).
pub const PLANNED_KILLS: u32 = 10;
/// Draws a run may make for each planned kill (PROOF-362).
pub const DRAWS_PER_KILL: u32 = 10;
/// What the output says of the suite (PROOF-368).
pub const LABEL: &str = "not replayable";

/// The planned kills landed within the bound of draws (PROOF-362); once per run.
pub const KILLS_LANDED: &str = "the planned kills landed";
/// A life that got past its restore resumed at the survivor (PROOF-363); conditional.
pub const RESUME_POINT: &str = "resumed at the survivor";
/// The survivor's offsets and root are the reference's (PROOF-364); conditional.
pub const SURVIVOR_HEADER: &str = "the surviving header equals the reference";
/// The first epoch a life committed follows the survivor (PROOF-365); conditional.
pub const NEXT_EPOCH: &str = "the first epoch committed follows the survivor";
/// A kill landed after the first commit (PROOF-366); once per run.
pub const PAST_FIRST_COMMIT: &str = "a kill landed after the first commit";
/// The life after the last kill reached END_OF_STREAM with the reference digest (PROOF-367); once per run.
pub const FINISHED: &str = "the last life finished with the reference digest";

/// A kill ended a life with an image before its restore was complete (PROOF-915, PROOF-916); once per restore run.
pub const CUT_RESTORE: &str = "a kill cut a restore short";
/// That kill left both image files as they were (PROOF-917); once per restore run.
pub const IMAGES_KEPT: &str = "the images are as before the cut restore";
/// The run reached its numbers of checks (PROOF-1129, PROOF-1130); once per run with planned kills.
pub const OFTEN_ENOUGH: &str = "the run made each check often enough";

/// Epochs that a stream must exceed for its runs to owe a number of first epochs (PROOF-1128, PROOF-1129).
pub const FEW_EPOCHS: usize = 10;

/// The rules version of a stream of the suite.
pub fn rules_version(stream: &str) -> u32 {
    if stream == CALENDAR {
        return calendar::calendar().rules_version;
    }
    fixtures::fixture(stream).map_or(0, |fixture| fixture.params.rules.version())
}

/// The name under which the report counts a check over the streams of one rules version.
pub fn of_version(check: &str, rules_version: u32) -> String {
    format!("{check}, rules version {rules_version}")
}

/// How often a run with planned kills has to evaluate each conditional assertion (PROOF-1129): a quarter, half and a
/// quarter of its planned kills, rounded up.
const PER_RUN: [(&str, u64); 3] = [(RESUME_POINT, 3), (SURVIVOR_HEADER, 5), (NEXT_EPOCH, 3)];

/// The assertions with a condition, each with the floors it needs in [`super::scale::FLOORS`]: the sums over both
/// rules versions, 10 runs with planned kills and, for the first epochs, the 8 of them that are not over `dense`.
pub const CONDITIONAL: [(&str, [u64; 3]); 3] = [(RESUME_POINT, [30; 3]), (SURVIVOR_HEADER, [50; 3]), (NEXT_EPOCH, [24; 3])];

/// One run of the suite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalCase {
    /// One of [`STREAMS`].
    pub stream: &'static str,
    /// The run over it, from 1, or [`RESTORE_RUN`].
    pub run: u32,
    /// The seed of its delays.
    pub seed: u64,
}

impl ExternalCase {
    /// `<stream>-<run>` or `<stream>-restore`, the id `--case` takes.
    pub fn id(&self) -> String {
        if self.run == RESTORE_RUN {
            return format!("{}-restore", self.stream);
        }
        format!("{}-{}", self.stream, self.run)
    }
}

/// The runs of the suite, the same at every scale: those with planned kills, then those that cut a restore short.
// @spec NC-GYM-CARD-PROOF-359, NC-GYM-CARD-PROOF-915
pub fn cases(_scale: Scale) -> Vec<ExternalCase> {
    let planned = STREAMS.iter().flat_map(|&stream| (1..=RUNS_PER_STREAM).map(move |run| (stream, run)));
    let restores = STREAMS.iter().map(|&stream| (stream, RESTORE_RUN));
    planned.chain(restores).zip(1..).map(|((stream, run), seed)| ExternalCase { stream, run, seed }).collect()
}

/// The seeded delays of a run, each below the length of the uninterrupted run (PROOF-360).
pub struct Delays {
    rng: SplitMix64,
    window_ns: u64,
}

impl Delays {
    /// The delays of a seed.
    pub fn new(seed: u64, uninterrupted: Duration) -> Delays {
        Delays { rng: SplitMix64::new(seed), window_ns: u64::try_from(uninterrupted.as_nanos()).unwrap_or(u64::MAX).max(1) }
    }
    /// The next delay below the length halved this many times (PROOF-1131).
    // @spec NC-GYM-CARD-PROOF-1131
    fn below(&mut self, halvings: u32) -> Duration {
        let bound = self.window_ns.checked_shr(halvings).unwrap_or(0).max(1);
        Duration::from_nanos(self.rng.next() % bound)
    }
}

impl Iterator for Delays {
    type Item = Duration;
    fn next(&mut self) -> Option<Duration> {
        Some(self.below(0))
    }
}

/// How a life met its kill.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    /// It died of signal 9: the kill landed.
    Killed,
    /// It had exited with 0 before the kill.
    Finished,
    /// It had ended in any other way before the kill; the text says how.
    Failed(String),
}

/// The savepoint pair after a kill.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnDisk {
    /// Neither image exists.
    Nothing,
    /// The newest valid image.
    Image {
        /// Its epoch id.
        epoch_id: u64,
        /// Ingress records consumed.
        ingress: u64,
        /// Egress records.
        egress: u64,
        /// Dead letters.
        dlq: u64,
        /// The Merkle root.
        state_root: [u8; 32],
    },
    /// An image exists and none is valid.
    Invalid(String),
}

/// The uninterrupted run.
#[derive(Clone, Debug)]
pub struct Reference {
    /// Its `epochs.tsv`.
    pub epochs: Epochs,
    /// The digits of its digest.
    pub digest: String,
    /// How long it took.
    pub wall: Duration,
}

/// One run directory and the lives in it, one at a time.
pub trait Lives {
    /// Starts a life and kills its process group `delay` after its start; returns when it has ended.
    fn kill_after(&mut self, delay: Duration) -> Result<Ending, ProofError>;
    /// Reads the savepoint pair.
    fn on_disk(&mut self) -> Result<OnDisk, ProofError>;
    /// Starts a life and kills its process group once the life has recorded a commit; returns when it has ended.
    fn kill_after_first_commit(&mut self) -> Result<Ending, ProofError>;
    /// The bytes of the two image files, `None` for one that does not exist.
    fn image_files(&mut self) -> Result<[Option<Vec<u8>>; 2], ProofError>;
    /// Reads `epochs.tsv`.
    fn epochs(&mut self) -> Result<Epochs, ProofError>;
    /// Removes everything but the ingress and its manifest.
    fn clear(&mut self) -> Result<(), ProofError>;
    /// Runs one life to its end. `Ok(Ok(digest))` when it reached END_OF_STREAM, `Ok(Err(why))` when not.
    fn finish(&mut self) -> Result<Result<String, String>, ProofError>;
}

/// What one run found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunResult {
    /// The case id.
    pub id: String,
    /// The stream.
    pub stream: &'static str,
    /// Whether the stream has more than [`FEW_EPOCHS`] epochs.
    pub many_epochs: bool,
    /// Kills planned, 0 for a run that cuts a restore short.
    pub planned: u32,
    /// Kills drawn, those that came too late included.
    pub drawn: u32,
    /// Kills that landed, the waiting ones aside.
    pub landed: u32,
    /// Evaluations and failures by assertion; the floors are the suite's.
    pub assertions: BTreeMap<&'static str, AssertionCount>,
    /// How often each conditional assertion had to be evaluated, by what the lives did (PROOF-918, PROOF-1125,
    /// PROOF-1126).
    pub due: BTreeMap<&'static str, u64>,
    /// Waiting kills that landed (PROOF-1129).
    pub waited: u32,
    /// Lives that resumed above record 0.
    pub lives_resumed: u64,
    /// Lives that started at record 0.
    pub lives_fresh: u64,
    /// The failed checks.
    pub failures: Vec<String>,
}

impl RunResult {
    /// The conditional assertions that were evaluated less often than what happened calls for, one line each.
    // @spec NC-GYM-CARD-PROOF-918, NC-GYM-CARD-PROOF-1125, NC-GYM-CARD-PROOF-1126
    pub fn skipped(&self) -> Vec<String> {
        let fewer = self.due.iter().filter(|(check, due)| self.evaluated(check) < **due);
        fewer.map(|(check, due)| format!("{}: {check}: skipped, evaluated {} of {due} times", self.id, self.evaluated(check))).collect()
    }
    fn evaluated(&self, check: &str) -> u64 {
        self.assertions.get(check).map_or(0, |count| count.evaluated)
    }
    /// The numbers of [`PER_RUN`] that the run has not reached, one text each.
    fn short(&self) -> Vec<String> {
        let asked = PER_RUN.iter().filter(|(check, _)| *check != NEXT_EPOCH || self.many_epochs);
        let short = asked.filter(|(check, least)| self.evaluated(check) < *least);
        short.map(|(check, least)| format!("{check}: {} of {least}", self.evaluated(check))).collect()
    }
    /// Notes which checks a life after a landed kill calls for, from how it ended and the lines it added to
    /// `epochs.tsv`: its resume point unless a kill came before the end of its restore, and its first epoch if it
    /// committed one.
    // @spec NC-GYM-CARD-PROOF-918, NC-GYM-CARD-PROOF-1126
    fn note_life(&mut self, before: &Epochs, after: &Epochs, killed: bool) {
        if !killed || after.lives.len() > before.lives.len() {
            *self.due.entry(RESUME_POINT).or_default() += 1;
        }
        if closed(after) > closed(before) {
            *self.due.entry(NEXT_EPOCH).or_default() += 1;
        }
    }
    /// A run of which nothing has been done yet.
    fn of(case: &ExternalCase) -> RunResult {
        let planned = if case.run == RESTORE_RUN { 0 } else { PLANNED_KILLS };
        RunResult { id: case.id(), stream: case.stream, planned, ..RunResult::default() }
    }
    /// Enters one evaluation of an assertion and, when it failed, what was found. Returns `holds`.
    fn assert(&mut self, assertion: &'static str, holds: bool, detail: impl FnOnce() -> String) -> bool {
        let count = self.assertions.entry(assertion).or_default();
        count.evaluated += 1;
        if !holds {
            count.failed += 1;
            self.fail(format!("{assertion}: {}", detail()));
        }
        holds
    }
    fn fail(&mut self, what: String) {
        self.failures.push(format!("{}, draw {}: {what}", self.id, self.drawn));
    }
    /// Judges what a life left in `epochs.tsv`, where `before` lives had left a line. `survivor` is the epoch id
    /// and the ingress offset on disk after the kill before it, `None` when it follows no kill. Returns whether
    /// the life got past its restore.
    // @spec NC-GYM-CARD-PROOF-363, NC-GYM-CARD-PROOF-365
    fn judge_life(&mut self, epochs: &Epochs, before: usize, survivor: Option<(u64, u64)>, reference: &Epochs) -> bool {
        let Some(life) = epochs.lives.get(before) else { return false };
        *(if life.ingress == 0 { &mut self.lives_fresh } else { &mut self.lives_resumed }) += 1;
        let Some((epoch_id, ingress)) = survivor else { return true };
        let resumed = self.assert(RESUME_POINT, life.ingress == ingress, || {
            format!("life {} resumed at record {}, required {ingress}, the offset of epoch {epoch_id} on disk", life.life, life.ingress)
        });
        if !resumed {
            return true;
        }
        if let Some(first) = epochs.epochs.iter().find(|e| e.life == life.life && e.mark == Mark::Closed) {
            let next = next_epoch(reference, epoch_id);
            self.assert(NEXT_EPOCH, next == Some(first.epoch_id), || {
                format!("life {} committed epoch {} first, required {next:?} after epoch {epoch_id}", life.life, first.epoch_id)
            });
        }
        true
    }
    /// Judges the images after a landed kill and returns the survivor, 0 at record 0 without one.
    // @spec NC-GYM-CARD-PROOF-364
    fn judge_disk(&mut self, disk: OnDisk, reference: &Epochs) -> (u64, u64) {
        let (epoch_id, ingress, found) = match disk {
            OnDisk::Nothing => return (0, 0),
            OnDisk::Invalid(why) => {
                self.fail(format!("no image is valid after the kill: {why}"));
                return (0, 0);
            }
            OnDisk::Image { epoch_id, ingress, egress, dlq, state_root } => (epoch_id, ingress, (ingress, egress, dlq, state_root)),
        };
        let required = reference.epochs.iter().find(|e| e.epoch_id == epoch_id).map(offsets_and_root);
        self.assert(SURVIVOR_HEADER, required == Some(found), || format!("epoch {epoch_id}: required {required:?}, found {found:?}"));
        (epoch_id, ingress)
    }
}

/// Commits recorded in `epochs.tsv`.
fn closed(epochs: &Epochs) -> usize {
    epochs.epochs.iter().filter(|line| line.mark == Mark::Closed).count()
}

/// What a surviving header has to share with the reference's line.
fn offsets_and_root(line: &EpochLine) -> (u64, u64, u64, [u8; 32]) {
    (line.ingress, line.egress, line.dlq, line.state_root)
}

/// The id of the reference's epoch after `epoch_id`, or its first for 0.
fn next_epoch(reference: &Epochs, epoch_id: u64) -> Option<u64> {
    let mut ids = reference.epochs.iter().map(|e| e.epoch_id);
    if epoch_id != 0 {
        ids.find(|&id| id == epoch_id)?;
    }
    ids.next()
}

/// Makes one run: kills until the planned number has landed and each check was made often enough, or until one has cut
/// a restore short, then one life to the end. The first failed check, or an error, ends the run, so that the directory
/// stays as the failure left it. An error is a failure of the run, which keeps what it had counted.
// @spec NC-GYM-CARD-PROOF-359, NC-GYM-CARD-PROOF-360, NC-GYM-CARD-PROOF-361, NC-GYM-CARD-PROOF-362, NC-GYM-CARD-PROOF-366, NC-GYM-CARD-PROOF-367, NC-GYM-CARD-PROOF-741, NC-GYM-CARD-PROOF-915, NC-GYM-CARD-PROOF-916, NC-GYM-CARD-PROOF-1129, NC-GYM-CARD-PROOF-1130
pub fn drive(case: &ExternalCase, reference: &Reference, lives: &mut dyn Lives) -> RunResult {
    let mut run = RunResult::of(case);
    run.many_epochs = reference.epochs.epochs.len() > FEW_EPOCHS;
    let mut driver = Driver { run, reference, lives, survivor: None, past_first_commit: false, cut: false };
    if let Err(e) = driver.kill_and_finish(case) {
        driver.run.fail(ended_by(&e));
    }
    let mut run = driver.run;
    if run.failures.is_empty() {
        run.failures = run.skipped();
    }
    run
}

/// When a kill comes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum KillAt {
    /// This long after the start of the life.
    Delay(Duration),
    /// When the life has recorded a commit.
    FirstCommit,
}

/// A run in the making.
struct Driver<'a> {
    run: RunResult,
    reference: &'a Reference,
    lives: &'a mut dyn Lives,
    /// Epoch id and ingress offset on disk after the kill before, 0 and 0 without an image; `None` when the next life
    /// follows no kill.
    survivor: Option<(u64, u64)>,
    past_first_commit: bool,
    /// A kill has cut a restore short.
    cut: bool,
}

impl Driver<'_> {
    fn kill_and_finish(&mut self, case: &ExternalCase) -> Result<(), ProofError> {
        let mut delays = Delays::new(case.seed, self.reference.wall);
        let sound = if case.run == RESTORE_RUN { self.cut_a_restore(&mut delays)? } else { self.planned_kills(&mut delays)? };
        if sound { self.finish() } else { Ok(()) }
    }

    /// Whether the run may draw another kill.
    fn may_draw(&self) -> bool {
        self.run.drawn < PLANNED_KILLS * DRAWS_PER_KILL
    }

    /// The kills of a run with planned kills. Returns whether every check held.
    fn planned_kills(&mut self, delays: &mut Delays) -> Result<bool, ProofError> {
        while self.run.landed < self.run.planned && self.may_draw() {
            if !self.kill(KillAt::Delay(delays.below(0)))? {
                return Ok(false);
            }
        }
        let (landed, planned, drawn) = (self.run.landed, self.run.planned, self.run.drawn);
        if !self.run.assert(KILLS_LANDED, landed == planned, || format!("{landed} of {planned} after {drawn} draws")) {
            return Ok(false);
        }
        // After a life that finished, the finishing life would follow no kill (PROOF-367).
        while (!self.run.short().is_empty() || self.survivor.is_none()) && self.may_draw() {
            if !self.kill(KillAt::FirstCommit)? {
                return Ok(false);
            }
        }
        // Without an image the numbers cannot be reached, so this check alone names that defect.
        if !self.run.assert(PAST_FIRST_COMMIT, self.past_first_commit, || "no kill left an image".into()) {
            return Ok(false);
        }
        let (mut short, drawn) = (self.run.short(), self.run.drawn);
        if self.survivor.is_none() {
            short.push("no kill landed after the last life that finished".into());
        }
        Ok(self.run.assert(OFTEN_ENOUGH, short.is_empty(), || format!("{} after {drawn} draws", short.join(", "))))
    }

    /// The kills of a run that cuts a restore short: each draw against a life with an image halves the bound of the next.
    fn cut_a_restore(&mut self, delays: &mut Delays) -> Result<bool, ProofError> {
        let mut halvings = 0;
        while !self.cut && self.may_draw() {
            let restores = self.has_image();
            let delay = delays.below(if restores { halvings } else { 0 });
            halvings += u32::from(restores);
            if !self.kill(KillAt::Delay(delay))? {
                return Ok(false);
            }
        }
        let (cut, drawn) = (self.cut, self.run.drawn);
        Ok(self.run.assert(CUT_RESTORE, cut, || format!("none of {drawn} draws ended a life with an image before its restore was complete")))
    }

    /// Whether the next life starts with a valid image.
    fn has_image(&self) -> bool {
        self.survivor.is_some_and(|(epoch_id, _)| epoch_id != 0)
    }

    /// One life and its kill. Returns whether every check held.
    // @spec NC-GYM-CARD-PROOF-361, NC-GYM-CARD-PROOF-917
    fn kill(&mut self, at: KillAt) -> Result<bool, ProofError> {
        let before = self.lives.epochs()?;
        let images = if self.run.planned == 0 && self.has_image() { Some(self.lives.image_files()?) } else { None };
        self.run.drawn += 1;
        let ending = match at {
            KillAt::Delay(delay) => self.lives.kill_after(delay)?,
            KillAt::FirstCommit => self.lives.kill_after_first_commit()?,
        };
        if let Ending::Failed(why) = &ending {
            self.run.fail(format!("the life ended by itself before its kill: {why}"));
            return Ok(false);
        }
        let killed = ending == Ending::Killed;
        let after = self.lives.epochs()?;
        if self.survivor.is_some() {
            self.run.note_life(&before, &after, killed);
        }
        let restored = self.run.judge_life(&after, before.lives.len(), self.survivor, &self.reference.epochs);
        if !self.run.failures.is_empty() {
            return Ok(false);
        }
        if !killed {
            self.lives.clear()?;
            self.survivor = None;
            return Ok(true);
        }
        *(if at == KillAt::FirstCommit { &mut self.run.waited } else { &mut self.run.landed }) += 1;
        if let (Some(images), false) = (images, restored) {
            self.cut = true;
            let found = self.lives.image_files()?;
            let lengths = |files: &[Option<Vec<u8>>; 2]| files.each_ref().map(|file| file.as_ref().map(Vec::len));
            self.run.assert(IMAGES_KEPT, found == images, || format!("the bytes changed, their lengths were {:?} and are {:?}", lengths(&images), lengths(&found)));
        }
        let disk = self.lives.on_disk()?;
        if matches!(disk, OnDisk::Image { .. }) {
            *self.run.due.entry(SURVIVOR_HEADER).or_default() += 1;
        }
        let found = self.run.judge_disk(disk, &self.reference.epochs);
        self.past_first_commit |= found.0 != 0;
        self.survivor = Some(found);
        Ok(self.run.failures.is_empty())
    }

    /// The life after the last kill.
    // @spec NC-GYM-CARD-PROOF-367
    fn finish(&mut self) -> Result<(), ProofError> {
        let before = self.lives.epochs()?;
        let end = self.lives.finish()?;
        let after = self.lives.epochs()?;
        if self.survivor.is_some() {
            self.run.note_life(&before, &after, false);
        }
        if !self.run.judge_life(&after, before.lives.len(), self.survivor, &self.reference.epochs) {
            self.run.fail("the last life left no line of its restore in epochs.tsv".into());
        }
        let digest = &self.reference.digest;
        self.run.assert(FINISHED, end.as_ref() == Ok(digest), || format!("required the digest {digest}, found {end:?}"));
        Ok(())
    }
}

/// Starts `command` in a process group of its own, kills the group after `delay` and waits for the child.
/// Whether the kill landed is read from how the child ended: one that has ended is not collected before the
/// signal is sent, so its group number cannot belong to another process by then.
// @spec NC-GYM-CARD-PROOF-360, NC-GYM-CARD-PROOF-361
pub fn kill_life(command: &mut Command, delay: Duration) -> Result<Ending, ProofError> {
    let child = start_life(command)?;
    std::thread::sleep(delay);
    kill_group(child.id());
    ending_of(child)
}

fn start_life(command: &mut Command) -> Result<Child, ProofError> {
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    spawn_in_group(command).map_err(|e| ProofError::new(74, format!("{}: {e}", command.get_program().to_string_lossy())))
}

fn ending_of(child: Child) -> Result<Ending, ProofError> {
    let end = child.wait_with_output().map_err(|e| ProofError::new(74, format!("waiting for a life: {e}")))?;
    Ok(match (end.status.signal(), end.status.code()) {
        (Some(9), _) => Ending::Killed,
        (_, Some(0)) => Ending::Finished,
        _ => Ending::Failed(format!("{}: {}", end.status, one_line(&String::from_utf8_lossy(&end.stderr)))),
    })
}

fn io_error(path: &Path, e: &std::io::Error) -> ProofError {
    ProofError::new(74, format!("{}: {e}", path.display()))
}

/// Removes a directory and everything in it; one that does not exist is no error.
pub(super) fn remove_directory(dir: &Path) -> Result<(), ProofError> {
    match std::fs::remove_dir_all(dir) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(io_error(dir, &e)),
        _ => Ok(()),
    }
}

/// Removes every entry of a run directory but `ingress.bin` and `ingress.manifest` (PROOF-361).
// @spec NC-GYM-CARD-PROOF-361
pub fn clear_directory(dir: &Path) -> Result<(), ProofError> {
    for entry in std::fs::read_dir(dir).map_err(|e| io_error(dir, &e))? {
        let entry = entry.map_err(|e| io_error(dir, &e))?;
        if [files::INGRESS, files::MANIFEST].iter().any(|keep| entry.file_name() == *keep) {
            continue;
        }
        let path = entry.path();
        if entry.file_type().map_err(|e| io_error(&path, &e))?.is_dir() {
            remove_directory(&path)?;
        } else {
            std::fs::remove_file(&path).map_err(|e| io_error(&path, &e))?;
        }
    }
    Ok(())
}

/// Lives as `card-year run --dir DIR` processes.
#[derive(Clone, Debug)]
pub struct Processes {
    /// The `card-year` binary.
    pub binary: PathBuf,
    /// The run directory.
    pub dir: PathBuf,
}

impl Processes {
    fn command(&self) -> Command {
        let mut command = Command::new(&self.binary);
        command.arg("run").arg("--dir").arg(&self.dir);
        command
    }
    /// Runs one life to its end: its digest and how long it took, or why it did not reach the end.
    fn uninterrupted(&self) -> Result<Result<(String, Duration), String>, ProofError> {
        let limit = time_limit().map_err(ProofError::usage)?;
        let end = match run_limited(&mut self.command(), Some(limit)) {
            Ok(end) => end,
            Err(why) => return Ok(Err(why)),
        };
        if !end.status.success() {
            return Ok(Err(format!("{}: {}", end.status, one_line(&end.stderr))));
        }
        // Exit 0 says that `start` stopped at END_OF_STREAM with every end check passed.
        let path = self.dir.join(rundir::DIGEST);
        let text = std::fs::read_to_string(&path).map_err(|e| io_error(&path, &e))?;
        let digest = text.lines().last().and_then(|line| line.strip_prefix("digest ")).map(|d| d.trim().to_owned());
        Ok(digest.map(|d| (d, end.wall)).ok_or_else(|| format!("{}: its last line is no digest", path.display())))
    }
}

impl Lives for Processes {
    fn kill_after(&mut self, delay: Duration) -> Result<Ending, ProofError> {
        kill_life(&mut self.command(), delay)
    }
    fn on_disk(&mut self) -> Result<OnDisk, ProofError> {
        if let Some((_, image)) = image::newest(&self.dir)? {
            let h = &image.header;
            return Ok(OnDisk::Image {
                epoch_id: h.epoch_id,
                ingress: h.ingress_record_offset,
                egress: h.egress_record_offset,
                dlq: h.dlq_record_offset,
                state_root: h.state_root,
            });
        }
        let there: Vec<&str> = [files::IMAGE_A, files::IMAGE_B].into_iter().filter(|name| self.dir.join(name).exists()).collect();
        Ok(if there.is_empty() { OnDisk::Nothing } else { OnDisk::Invalid(there.join(", ")) })
    }
    // @spec NC-GYM-CARD-PROOF-1129
    fn kill_after_first_commit(&mut self) -> Result<Ending, ProofError> {
        const PAUSE: Duration = Duration::from_millis(1);
        let limit = time_limit().map_err(ProofError::usage)?;
        let before = closed(&self.epochs()?);
        let mut child = start_life(&mut self.command())?;
        let mut waited = Duration::ZERO;
        // A life that `try_wait` has not collected keeps its group number, so the signal cannot reach another process.
        loop {
            match child.try_wait() {
                Ok(None) => {}
                Ok(Some(_)) => break,
                Err(e) => {
                    kill_group(child.id());
                    ending_of(child)?;
                    return Err(io_error(&self.binary, &e));
                }
            }
            let committed = match self.epochs() {
                Ok(epochs) => closed(&epochs) > before,
                Err(e) => {
                    kill_group(child.id());
                    ending_of(child)?;
                    return Err(e);
                }
            };
            if committed {
                kill_group(child.id());
                break;
            }
            if waited >= limit {
                kill_group(child.id());
                ending_of(child)?;
                return Ok(Ending::Failed(format!("it neither committed nor ended in {} pauses of 1 ms", waited.as_millis())));
            }
            std::thread::sleep(PAUSE);
            waited = waited.saturating_add(PAUSE);
        }
        ending_of(child)
    }
    fn image_files(&mut self) -> Result<[Option<Vec<u8>>; 2], ProofError> {
        let read = |name| {
            let path = self.dir.join(name);
            match std::fs::read(&path) {
                Ok(bytes) => Ok(Some(bytes)),
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
                Err(e) => Err(io_error(&path, &e)),
            }
        };
        Ok([read(files::IMAGE_A)?, read(files::IMAGE_B)?])
    }
    fn epochs(&mut self) -> Result<Epochs, ProofError> {
        Epochs::read(&self.dir)
    }
    fn clear(&mut self) -> Result<(), ProofError> {
        clear_directory(&self.dir)
    }
    fn finish(&mut self) -> Result<Result<String, String>, ProofError> {
        Ok(self.uninterrupted()?.map(|(digest, _)| digest))
    }
}

/// Makes the runs one after another. The run directory of a run that failed is kept, that of any other
/// removed (PROOF-369, PROOF-414). `run` makes the run of a case in the given directory; when it cannot, that is a
/// failed run and the next one is made (PROOF-741).
// @spec NC-GYM-CARD-PROOF-369, NC-GYM-CARD-PROOF-414, NC-GYM-CARD-PROOF-741
pub fn run_all(
    cases: &[ExternalCase],
    scratch: &Path,
    run: &mut dyn FnMut(&ExternalCase, &Path) -> Result<RunResult, ProofError>,
) -> Vec<RunResult> {
    let mut one = |case: &ExternalCase| {
        let dir = scratch.join(case.id());
        let mut result = RunResult::of(case);
        let made = remove_directory(&dir).and_then(|()| {
            result = guarded(|| run(case, &dir))?;
            if result.failures.is_empty() { remove_directory(&dir) } else { Ok(()) }
        });
        if let Err(e) = made {
            result.fail(ended_by(&e));
        }
        if !result.failures.is_empty() {
            let kept = if dir.exists() { format!("its run directory is kept: {}", dir.display()) } else { "it has no run directory".into() };
            result.failures.push(format!("{}: {LABEL}; {kept}", case.id()));
        }
        result
    };
    cases.iter().map(&mut one).collect()
}

/// The suite's report over its runs; `floors` is false for a single `--case`.
// @spec NC-GYM-CARD-PROOF-368
pub fn report(scale: Scale, results: &[RunResult], floors: bool) -> SuiteReport {
    let mut report = SuiteReport::new(Suite::External, scale);
    report.single_case = !floors;
    report.notes.push(format!("{LABEL}: the delays are seeded, where the kills land is not"));
    for run in results {
        // A run says so itself; this holds the suite to it for every result it is given.
        let skipped = if run.failures.is_empty() { run.skipped() } else { Vec::new() };
        *(if run.failures.is_empty() && skipped.is_empty() { &mut report.cases_passed } else { &mut report.cases_failed }) += 1;
        for n in 0..run.planned {
            report.fault("kill from outside", n < run.landed);
        }
        for (&name, count) in &run.assertions {
            let sum = report.assertions.entry(name.to_owned()).or_default();
            sum.evaluated += count.evaluated;
            sum.failed += count.failed;
        }
        report.lives_resumed += run.lives_resumed;
        report.lives_fresh += run.lives_fresh;
        report.failures.extend(run.failures.iter().cloned().chain(skipped));
        let late = run.drawn.saturating_sub(run.landed).saturating_sub(run.waited);
        report.notes.push(if run.planned == 0 {
            format!("{}: {} kills landed on the way to one that cut a restore short, {late} further draws did not", run.id, run.landed)
        } else {
            format!("{}: {} of {} planned kills landed, {} waiting kills landed, {late} further draws did not", run.id, run.landed, run.planned, run.waited)
        });
    }
    if floors {
        let restores = results.iter().filter(|run| run.planned == 0).count();
        let planned = results.len().wrapping_sub(restores);
        for (runs, checks) in [(planned, &[KILLS_LANDED, PAST_FIRST_COMMIT, OFTEN_ENOUGH][..]), (restores, &[CUT_RESTORE, IMAGES_KEPT]), (results.len(), &[FINISHED])] {
            for check in checks {
                report.floor(check, (runs as u64).max(1));
            }
        }
        version_floors(&mut report, results);
    }
    report
}

/// Enters the checks of each rules version, those of the runs with planned kills alone, with their floors (PROOF-919,
/// PROOF-1127, PROOF-1128).
// @spec NC-GYM-CARD-PROOF-919, NC-GYM-CARD-PROOF-1127, NC-GYM-CARD-PROOF-1128
fn version_floors(report: &mut SuiteReport, results: &[RunResult]) {
    for (check, per_run) in PER_RUN {
        let counts = |stream: &str| check != NEXT_EPOCH || stream != SHORT_STREAM;
        for version in [1, 2] {
            let name = of_version(check, version);
            // From the plan and not from the results: a run that is missing leaves its number missing.
            let streams = STREAMS.iter().filter(|stream| rules_version(stream) == version && counts(stream)).count() as u64;
            report.floor(&name, streams * u64::from(RUNS_PER_STREAM) * per_run);
            let own = results.iter().filter(|run| run.planned > 0 && rules_version(run.stream) == version && counts(run.stream));
            for count in own.filter_map(|run| run.assertions.get(check)) {
                let sum = report.assertions.entry(name.clone()).or_default();
                sum.evaluated += count.evaluated;
                sum.failed += count.failed;
            }
        }
    }
}

/// The uninterrupted run over a stream of the suite, made in `scratch`; the stream stays in the first
/// directory returned.
fn reference_run(context: &SuiteContext, stream: &str) -> Result<(PathBuf, Reference), ProofError> {
    let (source, dir) = (context.scratch.join(format!("stream-{stream}")), context.scratch.join(format!("reference-{stream}")));
    remove_directory(&source)?;
    remove_directory(&dir)?;
    std::fs::create_dir_all(&source).map_err(|e| io_error(&source, &e))?;
    if stream == CALENDAR {
        calendar::calendar().write(&source, CALENDAR)?;
    } else {
        let fixture = fixtures::fixture(stream).ok_or_else(|| ProofError::usage(format!("no fixture {stream}")))?;
        fixtures::make(&fixture, &source)?;
    }
    rundir::link_stream(&source, &dir)?;
    let lives = Processes { binary: context.binary.clone(), dir: dir.clone() };
    let (digest, wall) = lives.uninterrupted()?.map_err(|why| ProofError::new(1, format!("the uninterrupted run over {stream} failed: {why}")))?;
    let epochs = Epochs::read(&dir)?;
    remove_directory(&dir)?;
    Ok((source, Reference { epochs, digest, wall }))
}

/// `attack external` (PROOF-359 to PROOF-369).
// @spec NC-GYM-CARD-PROOF-359, NC-GYM-CARD-PROOF-524, NC-GYM-CARD-PROOF-741
pub fn external(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let mut cases = cases(context.scale);
    if let Some(id) = &context.case {
        cases.retain(|case| case.id() == *id);
        if cases.is_empty() {
            return Err(ProofError::usage(format!("the suite external has no case {id}")));
        }
    }
    let mut references = BTreeMap::new();
    for case in &cases {
        if !references.contains_key(case.stream) {
            // Without one, every run over the stream is a failed case.
            references.insert(case.stream, reference_run(context, case.stream));
        }
    }
    let results = run_all(&cases, &context.scratch, &mut |case, dir| {
        let (source, reference) = references[case.stream].as_ref().map_err(ProofError::clone)?;
        rundir::link_stream(source, dir)?;
        Ok(drive(case, reference, &mut Processes { binary: context.binary.clone(), dir: dir.to_owned() }))
    });
    Ok(report(context.scale, &results, context.case.is_none()))
}
