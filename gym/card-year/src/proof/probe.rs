// lane: proof-kill
//! The probe: wrappers over the four seams and the tick handler that record commits, copy images, check
//! invariants and carry out one planned kill (`proof-design.md` §5.2). The one module of the crate that
//! may hold `unsafe` code, for the foreign calls `kill` and `clock_gettime`.

use super::args::EpochSelection;
use super::check::{at_version, check_image, kept_epochs, stream_notes_of, CheckInput, CheckReport, StreamNotes, Violation};
use super::epochs::{version_that_committed, EpochLine, Epochs, EpochsWriter, LifeLine, Mark};
use super::image::{self, check_belongs, Image};
use super::life::{Evidence, Phase};
use super::plan::{Cut, Kill, KillClass, KillIndex};
use super::schedule::{drawn_cut, CLOSING_SYNC};
use super::change::record::{LifePhase, LifeWriter};
use super::{rundir, ProofError};
use crate::run::change::Host;
use crate::run::error::IMAGE_FOREIGN;
use crate::run::{files, run_constants, Wrappers};
use crate::settle::Settlement;
use crate::wire::RunConstants;
use crate::world::{Kind, Manifest};
use nanocrick::savepoint::{FsStorage, OpenMode, Storage};
use nanocrick::{FileSink, FileSource, NcError, RunReport, SavepointHeader, Sink, Source, StateTable, TickHandler, WireRecord};
use nc_abi::{bytemuck, status};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::convert::Infallible;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) mod toy;

/// What the probe does besides forwarding (§5.2; PROOF-071 to PROOF-081).
#[derive(Clone, Debug, Default)]
pub struct ProbeOptions {
    /// The life's number; `None`: the count of `life` lines in `epochs.tsv` (PROOF-028).
    pub life: Option<u64>,
    /// The planned kill, and the evidence file `life-<j>.tsv` it is recorded in.
    pub kill: Option<(Kill, PathBuf)>,
    /// Ingress position of `--pause-at`.
    pub pause_at: Option<u64>,
    /// `--keep-images`; never [`EpochSelection::Last`].
    pub keep_images: Option<EpochSelection>,
    /// `--check-invariants`.
    pub check_invariants: bool,
    /// Record the instants the measurements read (§12.3).
    pub timed: bool,
    /// The file of the life record (§9.7).
    pub life_record: Option<PathBuf>,
}

/// An instant recorded for `measure`, in nanoseconds of [`monotonic_raw_ns`] (§12.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timing {
    /// A pull returned; it started at this ingress position and delivered this many records.
    Pulled {
        /// Ingress position of the first record.
        at: u64,
        /// Records delivered.
        records: u64,
        /// The instant.
        ns: u64,
    },
    /// An egress push returned; the sink then held this many records.
    Pushed {
        /// Records in egress.
        records: u64,
        /// The instant.
        ns: u64,
    },
    /// The egress `sync` that opens a commit began.
    CommitOpened {
        /// The instant.
        ns: u64,
    },
    /// The commit closed.
    CommitClosed {
        /// The instant.
        ns: u64,
    },
    /// The settlement handler ran.
    Settled {
        /// The TICK's timestamp.
        timestamp_ns: u64,
        /// The duration.
        took_ns: u64,
    },
}

/// The epochs whose invariants were checked, each with the names of the invariants that were skipped there.
pub type Checks = BTreeMap<u64, BTreeSet<String>>;

/// The invariants evaluated at fewer epochs than were checked, by name, each with the number of epochs at which it was
/// evaluated (§4, §8).
// @spec NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-558, NC-GYM-CARD-PROOF-702
pub(crate) fn evaluated_less(checks: &Checks) -> Vec<(String, u64)> {
    let names: BTreeSet<&String> = checks.values().flatten().collect();
    names.into_iter().map(|name| (name.clone(), checks.values().filter(|skipped| !skipped.contains(name)).count() as u64)).collect()
}

/// What the probe saw in a life that ended by itself.
#[derive(Clone, Debug, Default)]
pub struct Observed {
    /// The epochs whose commits closed, in order.
    pub committed: Vec<EpochLine>,
    /// Epoch ids whose invariants were checked.
    pub checked: Vec<u64>,
    /// The same epochs with the invariants skipped at each.
    pub checks: Checks,
    /// The restored epoch, where it was judged by the version of the manifest for want of a record (PROOF-687).
    pub unrecorded: Option<u64>,
    /// Violations found, in order (PROOF-192, PROOF-193).
    pub violations: Vec<Violation>,
    /// Instants, with [`ProbeOptions::timed`].
    pub timings: Vec<Timing>,
}

/// Where the probe keeps its evidence, apart from the evidence file of a kill. A run directory's is
/// `epochs.tsv` with `images/` and the invariant checker; the seam lets a test keep its own or refuse a write.
/// An error of any method but `open` ends the process with 74 (PROOF-029, PROOF-033).
pub(crate) trait Records: Send {
    /// Opens the files, when the first wrapper is applied. Returns the number of `life` lines there (PROOF-028).
    fn open(&mut self) -> Result<u64, ProofError>;
    /// The constants the pipeline of this life was built with, told before its restore begins.
    fn applies(&mut self, _constants: &RunConstants) {}
    /// A restore ended (PROOF-024, PROOF-1251).
    fn life(&mut self, line: &LifeLine) -> Result<(), ProofError>;
    /// Whether an `epoch` line exists for this epoch id.
    fn has_epoch(&self, epoch_id: u64) -> bool;
    /// A commit closed, or a restore ended at an epoch without a line (PROOF-025, PROOF-026).
    fn epoch(&mut self, mark: Mark, life: u64, header: &SavepointHeader) -> Result<(), ProofError>;
    /// Whether a kept image exists for this epoch id.
    fn has_image(&self, epoch_id: u64) -> bool;
    /// Keeps a copy of the image file `image` (PROOF-030 to PROOF-032).
    fn keep(&mut self, image: &Path, epoch_id: u64) -> Result<(), ProofError>;
    /// Checks the invariants of the image file `image`.
    fn check(&mut self, image: &Path, header: &SavepointHeader) -> Result<CheckReport, ProofError>;
    /// The epoch that `check` judged by the version of the manifest because nothing records which version committed it.
    fn unrecorded(&self) -> Option<u64> {
        None
    }
}

/// One seam call as the probe placed it, for the tests that hold the tables of §5.3 against the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SeenCall {
    /// `Restore` up to and including `restore_sidecar`, `Commit` within a commit, else the seam's own phase.
    pub phase: Phase,
    /// As the field `epoch` of the evidence file.
    pub epoch_id: u64,
    /// The number of the call in its restore or commit; 0 in every other phase.
    pub ordinal: u64,
    /// The method's name; `header` for a `write_at` at offset 0, and `sync_header` for the `sync_data` after the
    /// header write of a commit in place.
    pub call: &'static str,
    /// The file's name, `-` when the call has none.
    pub file: String,
}

/// The start of a stderr line with an epoch whose invariants a life of a kill run checked (PROOF-554).
pub(super) const CHECKED: &str = "checked epoch ";
/// The start of a stderr line with a violation that such a life found.
pub(super) const VIOLATED: &str = "violated epoch ";
/// Begins a line that names the invariants a numbered life skipped at an epoch it checked: `<id>: <name>, …`.
pub(super) const SKIPPED: &str = "skipped epoch ";

/// The seam a call comes through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seam {
    Source,
    Egress,
    Dlq,
    Storage,
    Tick,
}

/// Where in the life the next call falls (§5.2, *The probe recognises phases from the calls alone*).
enum Stage {
    Restoring(Restoring),
    Running,
    Committing(Committing),
}

#[derive(Default)]
struct Restoring {
    calls: u64,
    /// `sequence_id` of the last record pulled.
    pulled: Option<u64>,
    /// The target of the last `seek`, and `pulled` as it stood then: the resume point.
    sought: Option<(u64, Option<u64>)>,
    /// The headers read from the images.
    images: Vec<(PathBuf, SavepointHeader)>,
}

struct Committing {
    epoch_id: u64,
    calls: u64,
    /// The file that got the header, and the header.
    header: Option<(PathBuf, SavepointHeader)>,
    /// The target of the rename.
    renamed: Option<PathBuf>,
}

/// State shared by all wrappers of one life.
struct Shared {
    dir: PathBuf,
    options: ProbeOptions,
    records: Box<dyn Records>,
    /// The life's number, known once the records are open.
    life: u64,
    /// Hold the lock during every call: with a kill or a pause planned, a call of another thread must not be under way
    /// when the planned one has been performed.
    exclusive: bool,
    stage: Stage,
    /// The last epoch restored or committed.
    last: u64,
    /// Ingress position of the next pull.
    position: u64,
    host: Host,
    /// Accepted CHECKPOINTs pulled and not yet committed, by epoch id.
    barriers: VecDeque<u64>,
    /// Accepted TICKs pulled and not yet handled, by position.
    ticks: VecDeque<u64>,
    /// The planned index lies past the end of the commit or restore that just finished: its epoch and its calls.
    past: Option<(u64, u64)>,
    paused: bool,
    /// What the life writes down about itself, where it was asked to.
    account: Option<LifeWriter>,
    trace: Option<Vec<SeenCall>>,
    clock: Box<dyn FnMut() -> u64 + Send>,
    observed: Observed,
}

/// A call as the probe placed it.
struct Placed {
    phase: Phase,
    epoch_id: u64,
    ordinal: u64,
    call: &'static str,
}

/// Prints an error of the probe's own evidence and ends the process (§5.2, *Evidence that cannot be written*).
// @spec NC-GYM-CARD-PROOF-029, NC-GYM-CARD-PROOF-033, NC-GYM-CARD-PROOF-542
fn cannot(what: impl std::fmt::Display) -> ! {
    // A closed stderr must not turn this into a panic, which the engine would catch.
    let _ = writeln!(std::io::stderr(), "NC-E-IO: {what}");
    std::process::exit(74)
}

/// Unwraps what the records return. An earlier image of another run is refused with its own code, not as evidence
/// that cannot be written.
fn recorded<T>(result: Result<T, ProofError>) -> T {
    result.unwrap_or_else(|e| {
        if e.code == Some(IMAGE_FOREIGN) {
            let _ = writeln!(std::io::stderr(), "{IMAGE_FOREIGN}: {}", e.message);
            std::process::exit(e.exit);
        }
        cannot(e.message)
    })
}

/// Sends `SIGKILL` to this process.
pub(super) fn kill_this_process() -> ! {
    extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }
    const SIGKILL: i32 = 9;
    // SAFETY: a plain system call on this process; no memory is passed.
    unsafe { kill(std::process::id() as i32, SIGKILL) };
    loop {
        std::thread::park();
    }
}

fn header_of(bytes: &[u8]) -> Option<SavepointHeader> {
    bytes.get(..128).map(bytemuck::pod_read_unaligned)
}

fn epoch_line(mark: Mark, life: u64, h: &SavepointHeader) -> EpochLine {
    EpochLine {
        mark,
        life,
        epoch_id: h.epoch_id,
        ingress: h.ingress_record_offset,
        egress: h.egress_record_offset,
        dlq: h.dlq_record_offset,
        state_root: h.state_root,
        header: bytemuck::cast(*h),
    }
}

impl Shared {
    /// The epoch evidence gives outside a commit, with the phase of the seam's own calls.
    fn own(&self, seam: Seam, call: &'static str) -> Placed {
        let phase = match seam {
            Seam::Source => Phase::Source,
            Seam::Egress => Phase::Egress,
            Seam::Dlq => Phase::Dlq,
            Seam::Tick => Phase::Tick,
            // The engine makes none outside a restore and a commit.
            Seam::Storage => Phase::After,
        };
        Placed { phase, epoch_id: self.last, ordinal: 0, call }
    }

    /// Places a call that begins now.
    // @spec NC-GYM-CARD-PROOF-078, NC-GYM-CARD-PROOF-079, NC-GYM-CARD-PROOF-080, NC-GYM-CARD-PROOF-546, NC-GYM-CARD-PROOF-549
    fn begin(&mut self, seam: Seam, call: &'static str, file: &str) -> Placed {
        if matches!(self.stage, Stage::Running) && (seam, call) == (Seam::Egress, "sync") {
            // The terminal stage syncs egress once for each accepted CHECKPOINT and once more at the end of the stream.
            if let Some(epoch_id) = self.barriers.pop_front() {
                self.stage = Stage::Committing(Committing { epoch_id, calls: 0, header: None, renamed: None });
                self.write_down(|account| account.phase(LifePhase::Commit(epoch_id)));
                if self.options.timed {
                    let ns = (self.clock)();
                    self.observed.timings.push(Timing::CommitOpened { ns });
                }
            }
        }
        let placed = match &mut self.stage {
            Stage::Restoring(restore) => {
                restore.calls += 1;
                Placed { phase: Phase::Restore, epoch_id: 0, ordinal: restore.calls - 1, call }
            }
            Stage::Committing(commit) if !matches!(seam, Seam::Source | Seam::Tick) => {
                commit.calls += 1;
                // A creation writes its header to the temporary file, and the sync after it closes nothing.
                let in_place = commit.header.as_ref().is_some_and(|(path, _)| path.extension().is_none_or(|e| e != "tmp"));
                let call = if call == "sync_data" && in_place { CLOSING_SYNC } else { call };
                Placed { phase: Phase::Commit, epoch_id: commit.epoch_id, ordinal: commit.calls - 1, call }
            }
            _ => self.own(seam, call),
        };
        if let Some(trace) = &mut self.trace {
            trace.push(SeenCall { phase: placed.phase, epoch_id: placed.epoch_id, ordinal: placed.ordinal, call: placed.call, file: file.to_owned() });
        }
        placed
    }

    /// Whether the planned kill of a commit or restore is at this call.
    fn is_planned(&self, placed: &Placed) -> bool {
        self.options.kill.as_ref().is_some_and(|(kill, _)| {
            kill.index == KillIndex::At(placed.ordinal)
                && match kill.class {
                    KillClass::Commit => placed.phase == Phase::Commit && placed.epoch_id == kill.epoch_id,
                    KillClass::Restore => placed.phase == Phase::Restore,
                    _ => false,
                }
        })
    }

    /// The index of a planned kill of `class`, when the calls of the restore are over and nothing is past its end.
    fn planned_at(&self, class: KillClass) -> Option<(u64, Cut)> {
        let (kill, _) = self.options.kill.as_ref()?;
        match kill.index {
            KillIndex::At(n) if kill.class == class && self.past.is_none() && !matches!(self.stage, Stage::Restoring(_)) => Some((n, kill.cut)),
            _ => None,
        }
    }

    /// Dies when the call just performed is the planned one, or the first after a commit or restore that was shorter
    /// than the planned index.
    // @spec NC-GYM-CARD-PROOF-072, NC-GYM-CARD-PROOF-089, NC-GYM-CARD-PROOF-455
    fn die_if_planned(&mut self, placed: &Placed, file: &str, write: Option<(u64, u64, u64)>) {
        if let Some((epoch_id, calls)) = self.past {
            // FORK: a push or write that happens to come next is performed, and yet the evidence gives no bytes, since §5.5
            // wants none in the phase `after`; the table of §5.2 would have the bytes of every write.
            let (call, file) = (placed.call.to_owned(), file.to_owned());
            self.die(&Evidence { phase: Phase::After, epoch_id, ordinal: calls, call, file, write: None, calls: Some(calls) });
        }
        if self.is_planned(placed) {
            self.die_at(placed, file, write);
        }
    }

    fn die_at(&mut self, placed: &Placed, file: &str, write: Option<(u64, u64, u64)>) -> ! {
        let Placed { phase, epoch_id, ordinal, call } = *placed;
        self.die(&Evidence { phase, epoch_id, ordinal, call: call.to_owned(), file: file.to_owned(), write, calls: None })
    }

    /// Adds to the life record, where there is one. What cannot be written there ends the process.
    // @spec NC-GYM-CARD-PROOF-1304
    fn write_down(&mut self, what: impl FnOnce(&mut LifeWriter) -> std::io::Result<()>) {
        let Some(account) = &mut self.account else { return };
        if let Err(e) = what(account) {
            cannot(format!("{}: {e}", account.path().display()));
        }
    }

    /// Writes and syncs the evidence and kills the process. The caller holds the lock, which is never released, so no
    /// call of another thread completes (§5.2, *A kill at a call*).
    // @spec NC-GYM-CARD-PROOF-073, NC-GYM-CARD-PROOF-074, NC-GYM-CARD-PROOF-433
    fn die(&mut self, evidence: &Evidence) -> ! {
        // A restore applies no record, whatever it pulls to find its place.
        let reached = if matches!(self.stage, Stage::Restoring(_)) { 0 } else { self.position };
        self.write_down(|account| account.reached(reached));
        let Some((_, path)) = &self.options.kill else { unreachable!("only a planned kill gets here") };
        let written = File::create(path).and_then(|mut f| {
            f.write_all(evidence.to_text().as_bytes())?;
            f.sync_all()
        });
        if let Err(e) = written {
            cannot(format!("{}: {e}", path.display()));
        }
        kill_this_process()
    }

    /// Creates `paused` and waits for `continue`, holding the lock.
    // @spec NC-GYM-CARD-PROOF-075
    fn pause(&mut self) {
        self.paused = true;
        let path = self.dir.join(rundir::PAUSED);
        if let Err(e) = File::create(&path) {
            cannot(format!("{}: {e}", path.display()));
        }
        let go_on = self.dir.join(rundir::CONTINUE);
        while !go_on.exists() {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Notes the control records of a pull that the host accepts, as it will judge them.
    // @spec NC-GYM-CARD-PROOF-094
    fn scan(&mut self, at: u64, records: &[WireRecord]) {
        for (position, record) in (at..).zip(records) {
            match self.host.accept(record) {
                Some(status::CHECKPOINT) => self.barriers.push_back(record.sequence_id),
                Some(status::TICK) => self.ticks.push_back(position),
                _ => {}
            }
        }
    }

    /// The restore ended: the resume point, and what a life that died before the close of its commit left undone.
    // @spec NC-GYM-CARD-PROOF-024, NC-GYM-CARD-PROOF-026, NC-GYM-CARD-PROOF-032, NC-GYM-CARD-PROOF-191
    fn restored(&mut self) {
        let Stage::Restoring(restore) = std::mem::replace(&mut self.stage, Stage::Running) else { return };
        let (ingress, epoch_id) = restore.sought.unwrap_or_default();
        self.last = epoch_id.unwrap_or(0);
        self.host.accepted = self.last;
        recorded(self.records.life(&LifeLine { life: self.life, epoch_id: self.last, ingress }));
        let mut table = None;
        if let Some(id) = epoch_id {
            let resumed_from = |(_, h): &&(PathBuf, SavepointHeader)| (h.epoch_id, h.ingress_record_offset) == (id, ingress);
            let Some((path, header)) = restore.images.iter().find(resumed_from) else {
                cannot(format!("the run resumed at record {ingress} of epoch {id}, and no image it read has that header"));
            };
            let unrecorded = !self.records.has_epoch(id);
            if unrecorded {
                recorded(self.records.epoch(Mark::Restored, self.life, header));
            }
            if self.keeps(id) && !self.records.has_image(id) {
                recorded(self.records.keep(path, id));
            }
            if unrecorded {
                self.check(path, header);
            }
            if self.account.is_some() {
                table = Some(recorded(image_of(path, id)).slots);
            }
        }
        let last = self.last;
        self.write_down(|account| account.restored(last, ingress, table.as_deref()));
        self.finished(KillClass::Restore, self.last, restore.calls);
    }

    /// The commit closed: its line, its copy and its check.
    // @spec NC-GYM-CARD-PROOF-025, NC-GYM-CARD-PROOF-030, NC-GYM-CARD-PROOF-031, NC-GYM-CARD-PROOF-081, NC-GYM-CARD-PROOF-190
    fn closed(&mut self) {
        if self.options.timed {
            let ns = (self.clock)();
            self.observed.timings.push(Timing::CommitClosed { ns });
        }
        let Stage::Committing(commit) = std::mem::replace(&mut self.stage, Stage::Running) else { return };
        let Some((path, header)) = commit.header else {
            cannot(format!("the commit of epoch {} closed without a header", commit.epoch_id));
        };
        let path = commit.renamed.unwrap_or(path);
        self.last = commit.epoch_id;
        recorded(self.records.epoch(Mark::Closed, self.life, &header));
        self.observed.committed.push(epoch_line(Mark::Closed, self.life, &header));
        if self.keeps(commit.epoch_id) {
            recorded(self.records.keep(&path, commit.epoch_id));
        }
        self.check(&path, &header);
        self.write_down(|account| account.reached(header.ingress_record_offset).and_then(|()| account.phase(LifePhase::Reading)));
        self.finished(KillClass::Commit, commit.epoch_id, commit.calls);
    }

    fn keeps(&self, epoch_id: u64) -> bool {
        match &self.options.keep_images {
            Some(EpochSelection::All) => true,
            Some(EpochSelection::Ids(ids)) => ids.contains(&epoch_id),
            Some(EpochSelection::Last) | None => false,
        }
    }

    // @spec NC-GYM-CARD-PROOF-192, NC-GYM-CARD-PROOF-554
    fn check(&mut self, image: &Path, header: &SavepointHeader) {
        if !self.options.check_invariants {
            return;
        }
        let CheckReport { violations, evaluated, skipped } = recorded(self.records.check(image, header));
        // An epoch at which no invariant was evaluated does not count as checked.
        if evaluated.is_empty() {
            return;
        }
        let skipped: BTreeSet<String> = skipped.iter().map(|(invariant, _)| invariant.name()).collect();
        // A numbered life is one of a kill run. It may die before it can report anything at its end.
        if self.options.life.is_some() {
            let mut text = String::new();
            for v in &violations {
                text += &format!("{VIOLATED}{}: {v}\n", header.epoch_id);
            }
            if !skipped.is_empty() {
                let names: Vec<&str> = skipped.iter().map(String::as_str).collect();
                text += &format!("{SKIPPED}{}: {}\n", header.epoch_id, names.join(", "));
            }
            // Last, so that a life that reports an epoch as checked has said what it skipped there.
            text += &format!("{CHECKED}{}\n", header.epoch_id);
            if let Err(e) = std::io::stderr().write_all(text.as_bytes()) {
                cannot(format!("stderr: {e}"));
            }
        }
        self.observed.unrecorded = self.records.unrecorded();
        self.observed.checked.push(header.epoch_id);
        self.observed.checks.insert(header.epoch_id, skipped);
        self.observed.violations.extend(violations);
    }

    /// A commit or restore ended after `calls` calls. When the plan has a later index, the next call is the last.
    fn finished(&mut self, class: KillClass, epoch_id: u64, calls: u64) {
        let past = self.options.kill.as_ref().is_some_and(|(kill, _)| {
            kill.class == class
                && (class == KillClass::Restore || kill.epoch_id == epoch_id)
                && match kill.index {
                    KillIndex::After => true,
                    KillIndex::At(n) => n >= calls,
                }
        });
        if past {
            self.past = Some((epoch_id, calls));
        }
    }
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Performs a call of the wrapped object, under the lock in a life with a kill or a pause planned, else without it.
fn perform<'a, T>(shared: &'a Mutex<Shared>, guard: MutexGuard<'a, Shared>, run: impl FnOnce() -> T) -> (T, MutexGuard<'a, Shared>) {
    if guard.exclusive {
        return (run(), guard);
    }
    drop(guard);
    let result = run();
    (result, lock(shared))
}

/// Forwards a call that no plan changes. `after` runs when it succeeded and was not the planned one.
fn forward<T, E>(
    shared: &Mutex<Shared>,
    (seam, call, file): (Seam, &'static str, &str),
    run: impl FnOnce() -> Result<T, E>,
    after: impl FnOnce(&mut Shared, &Placed, &T),
) -> Result<T, E> {
    let mut guard = lock(shared);
    let placed = guard.begin(seam, call, file);
    let (result, mut guard) = perform(shared, guard, run);
    if let Ok(value) = &result {
        guard.die_if_planned(&placed, file, None);
        after(&mut guard, &placed, value);
    }
    result
}

/// [`forward`] for a call that cannot fail.
fn forward_value<T>(shared: &Mutex<Shared>, what: (Seam, &'static str, &str), run: impl FnOnce() -> T) -> T {
    match forward(shared, what, || Ok::<T, Infallible>(run()), |_, _, _| {}) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

/// Lets [`forward`] take "no such file" as the ordinary answer it is while the store looks for images and removes
/// temporary files: the call was made, and a kill planned there lands. Any other error is no call that took effect.
fn answered<T>(result: std::io::Result<T>) -> std::io::Result<std::io::Result<T>> {
    match result {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Err(e)),
        other => other.map(Ok),
    }
}

/// Copies an image file under a temporary name beside `to` and renames it to `to` (PROOF-423).
// @spec NC-GYM-CARD-PROOF-423
pub(crate) fn copy_image(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut temporary = to.as_os_str().to_owned();
    temporary.push(".tmp");
    let copied = std::fs::copy(from, &temporary).and_then(|_| std::fs::rename(&temporary, to));
    if copied.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    copied
}

/// The records of a run directory: `epochs.tsv`, `images/`, and the invariant checker.
struct RunRecords {
    dir: PathBuf,
    manifest: Manifest,
    /// Those the operators were built with; until the handler is wrapped, those of the manifest.
    constants: RunConstants,
    well_formed: bool,
    writer: Option<EpochsWriter>,
    /// The epoch ids that have a line.
    known: BTreeSet<u64>,
    /// The barriers and the accepted payments of the ingress; read at the first check.
    notes: Option<StreamNotes>,
    /// Epoch and slots of the last image checked, or before the first check of the latest earlier one on disk.
    previous: Option<(u64, Vec<u8>)>,
    /// The epoch this life resumed at, 0 on a fresh start.
    resumed: u64,
    /// The restored epoch, judged without a record of who committed it.
    unrecorded: Option<u64>,
}

fn unreadable(path: &Path, why: impl std::fmt::Display) -> ProofError {
    ProofError::new(74, format!("{}: {why}", path.display()))
}

/// The image of this epoch in this file.
fn image_of(path: &Path, epoch_id: u64) -> Result<Image, ProofError> {
    match Image::read(path)? {
        Some(Ok(image)) if image.header.epoch_id == epoch_id => Ok(image),
        Some(Ok(image)) => Err(unreadable(path, format_args!("holds epoch {}, not {epoch_id}", image.header.epoch_id))),
        Some(Err(why)) => Err(unreadable(path, why)),
        None => Err(unreadable(path, "no such file")),
    }
}

/// Epoch and slots of the latest image before `epoch_id` that a run directory holds, in `images/` or in the savepoint
/// pair. A savepoint file may be torn by a kill, and is then none; a kept image is never torn (PROOF-423), so a damaged
/// one is an error, and so is one of another run.
// @spec NC-GYM-CARD-PROOF-185, NC-GYM-CARD-PROOF-754
fn latest_before(dir: &Path, manifest: &Manifest, epoch_id: u64) -> Result<Option<(u64, Vec<u8>)>, ProofError> {
    let mut latest: Option<Image> = None;
    for file in [files::IMAGE_A, files::IMAGE_B] {
        if let Some(Ok(image)) = Image::read(&dir.join(file))? {
            let epoch = image.header.epoch_id;
            if epoch < epoch_id && latest.as_ref().is_none_or(|l| l.header.epoch_id < epoch) {
                latest = Some(image);
            }
        }
    }
    let in_pair = latest.as_ref().map_or(0, |l| l.header.epoch_id);
    if let Some(kept) = kept_epochs(dir)?.into_iter().rfind(|&e| in_pair < e && e < epoch_id) {
        latest = Some(image_of(&rundir::image_path(dir, kept), kept)?);
    }
    if let Some(image) = &latest {
        check_belongs(image, manifest)?;
    }
    Ok(latest.map(|image| (image.header.epoch_id, image.slots)))
}

impl RunRecords {
    fn writer(&mut self) -> Result<&mut EpochsWriter, ProofError> {
        self.writer.as_mut().ok_or_else(|| ProofError::new(74, "epochs.tsv is not open"))
    }
}

impl Records for RunRecords {
    fn open(&mut self) -> Result<u64, ProofError> {
        self.writer = Some(EpochsWriter::open(&self.dir)?);
        let recorded = Epochs::read(&self.dir)?;
        self.known = recorded.epochs.iter().map(|e| e.epoch_id).collect();
        Ok(recorded.lives.len() as u64)
    }
    fn applies(&mut self, constants: &RunConstants) {
        self.constants = *constants;
    }
    fn life(&mut self, line: &LifeLine) -> Result<(), ProofError> {
        self.resumed = line.epoch_id;
        let applied = Some(self.constants.rules_version()).filter(|version| *version != self.manifest.rules_version());
        self.writer()?.life(line, applied)
    }
    fn has_epoch(&self, epoch_id: u64) -> bool {
        self.known.contains(&epoch_id)
    }
    fn epoch(&mut self, mark: Mark, life: u64, header: &SavepointHeader) -> Result<(), ProofError> {
        self.writer()?.epoch(&epoch_line(mark, life, header))?;
        self.known.insert(header.epoch_id);
        Ok(())
    }
    fn has_image(&self, epoch_id: u64) -> bool {
        rundir::image_path(&self.dir, epoch_id).exists()
    }
    fn keep(&mut self, image: &Path, epoch_id: u64) -> Result<(), ProofError> {
        let to = rundir::image_path(&self.dir, epoch_id);
        std::fs::create_dir_all(self.dir.join(rundir::IMAGES))
            .and_then(|()| copy_image(image, &to))
            .map_err(|e| ProofError::new(74, format!("{}: {e}", to.display())))
    }
    // @spec NC-GYM-CARD-PROOF-185, NC-GYM-CARD-PROOF-1277
    fn check(&mut self, image: &Path, header: &SavepointHeader) -> Result<CheckReport, ProofError> {
        let read = image_of(image, header.epoch_id)?;
        if self.previous.is_none() {
            self.previous = latest_before(&self.dir, &self.manifest, header.epoch_id)?;
        }
        if self.notes.is_none() {
            self.notes = Some(stream_notes_of(&self.dir, &self.constants)?);
        }
        let path = self.dir.join(files::EGRESS);
        let egress = std::fs::read(&path).map_err(|e| unreadable(&path, &e))?;
        let position = read.header.ingress_record_offset.wrapping_sub(1);
        // The life that restored an image did not commit it.
        let constants = if header.epoch_id == self.resumed {
            let committed = version_that_committed(&self.dir, &read.header, &self.manifest)?;
            self.unrecorded = committed.is_none().then_some(header.epoch_id);
            at_version(&self.constants, committed.unwrap_or(self.manifest.rules_version()))?
        } else {
            self.constants
        };
        let report = check_image(&CheckInput {
            constants: &constants,
            well_formed: self.well_formed,
            header: &read.header,
            slots: &read.slots,
            clean: self.notes.as_ref().and_then(|n| n.barriers.get(&position)).map(|b| b.clean),
            egress: Some(&egress),
            previous: self.previous.as_ref().filter(|(epoch, _)| *epoch < header.epoch_id).map(|(_, slots)| &slots[..]),
            notes: self.notes.as_ref(),
        });
        self.previous = Some((header.epoch_id, read.slots));
        Ok(report)
    }
    fn unrecorded(&self) -> Option<u64> {
        self.unrecorded
    }
}

/// The probe of one life. `start` applies it as [`Wrappers`]; `card-year life --raw` applies the same methods
/// around `assemble` (§5.2, §10).
pub struct Probe {
    shared: Arc<Mutex<Shared>>,
}

impl Probe {
    /// A probe for the run in `dir`. Opens no file before `start` applies the first wrapper, so under `lock` (§2.1).
    pub fn new(dir: &Path, manifest: &Manifest, options: ProbeOptions) -> Result<Probe, ProofError> {
        let records = RunRecords {
            dir: dir.to_path_buf(),
            manifest: manifest.clone(),
            constants: run_constants(manifest)?,
            well_formed: manifest.kind() == Kind::WellFormed,
            writer: None,
            known: BTreeSet::new(),
            notes: None,
            previous: None,
            resumed: 0,
            unrecorded: None,
        };
        Ok(Probe::with_records(dir, options, Box::new(records)))
    }
    /// A probe that keeps its evidence in `records`; the kill's evidence file and `paused` stay plain files.
    pub(crate) fn with_records(dir: &Path, options: ProbeOptions, records: Box<dyn Records>) -> Probe {
        let shared = Shared {
            dir: dir.to_path_buf(),
            exclusive: options.kill.is_some() || options.pause_at.is_some(),
            account: options.life_record.as_deref().map(LifeWriter::new),
            options,
            records,
            life: 0,
            stage: Stage::Restoring(Restoring::default()),
            last: 0,
            position: 0,
            host: Host::default(),
            barriers: VecDeque::new(),
            ticks: VecDeque::new(),
            past: None,
            paused: false,
            trace: None,
            clock: Box::new(monotonic_raw_ns),
            observed: Observed::default(),
        };
        Probe { shared: Arc::new(Mutex::new(shared)) }
    }
    /// Reads instants from another clock.
    #[cfg(test)]
    fn set_clock(&mut self, clock: Box<dyn FnMut() -> u64 + Send>) {
        lock(&self.shared).clock = clock;
    }
    /// Remembers every call from here on, for [`Probe::calls`].
    #[cfg(test)]
    pub(crate) fn trace_calls(&mut self) {
        lock(&self.shared).trace = Some(Vec::new());
    }
    /// The calls seen since [`Probe::trace_calls`], in order.
    #[cfg(test)]
    pub(crate) fn calls(&self) -> Vec<SeenCall> {
        lock(&self.shared).trace.clone().unwrap_or_default()
    }
    /// Wraps an ingress and opens the records.
    // @spec NC-GYM-CARD-PROOF-028
    pub(crate) fn wrap_source<S: Source>(&mut self, inner: S) -> Result<ProbeSource<S>, NcError> {
        let mut shared = lock(&self.shared);
        let lives = shared.records.open().map_err(|e| NcError { exit_code: e.exit, ..NcError::new(e.code.unwrap_or("NC-E-IO"), e.message) })?;
        shared.life = shared.options.life.unwrap_or(lives);
        Ok(ProbeSource { inner, shared: self.shared.clone() })
    }
    /// Wraps the sink that appends to the file `egress.bin` of the run directory.
    pub(crate) fn wrap_egress<K: Sink>(&mut self, inner: K) -> ProbeSink<K> {
        ProbeSink { inner, seam: Seam::Egress, file: files::EGRESS, held: 0, shared: self.shared.clone() }
    }
    /// Wraps the sink that appends to the file `dlq.bin` of the run directory.
    pub(crate) fn wrap_dlq<K: Sink>(&mut self, inner: K) -> ProbeSink<K> {
        ProbeSink { inner, seam: Seam::Dlq, file: files::DLQ, held: 0, shared: self.shared.clone() }
    }
    /// Wraps the savepoint store's file operations.
    pub(crate) fn wrap_storage<St: Storage>(&mut self, inner: St) -> ProbeStorage<St> {
        ProbeStorage { inner, shared: self.shared.clone() }
    }
    /// Wraps a tick handler.
    pub(crate) fn wrap_tick<T: TickHandler>(&mut self, inner: T) -> ProbeTick<T> {
        ProbeTick { inner, shared: self.shared.clone() }
    }
    /// Writes the orderly end of the run into the life record.
    // @spec NC-GYM-CARD-PROOF-1304
    pub fn ended(&self, report: &RunReport) {
        let mut shared = lock(&self.shared);
        let position = shared.position;
        shared.write_down(|account| account.ended(report, position));
    }
    /// What was observed so far; called after `start` returned.
    pub fn observed(&self) -> Observed {
        lock(&self.shared).observed.clone()
    }
}

impl Wrappers for Probe {
    type Source = ProbeSource;
    type Egress = ProbeSink;
    type Dlq = ProbeSink;
    type Storage = ProbeStorage;
    type Tick = ProbeTick;
    fn source(&mut self, inner: FileSource) -> Result<ProbeSource, NcError> {
        self.wrap_source(inner)
    }
    fn egress(&mut self, inner: FileSink) -> Result<ProbeSink, NcError> {
        Ok(self.wrap_egress(inner))
    }
    fn dlq(&mut self, inner: FileSink) -> Result<ProbeSink, NcError> {
        Ok(self.wrap_dlq(inner))
    }
    fn storage(&mut self, inner: FsStorage) -> Result<ProbeStorage, NcError> {
        Ok(self.wrap_storage(inner))
    }
    // What a life applied is read from what it was built with, not from what it was asked for (§9.7).
    // @spec NC-GYM-CARD-PROOF-1251
    fn tick(&mut self, inner: Settlement) -> Result<ProbeTick, NcError> {
        let mut shared = lock(&self.shared);
        shared.records.applies(inner.constants());
        if shared.account.is_some() {
            let on_disk = recorded(image::newest(&shared.dir)).map_or(0, |(_, image)| image.header.epoch_id);
            shared.write_down(|account| account.begins(inner.constants(), on_disk));
        }
        drop(shared);
        Ok(self.wrap_tick(inner))
    }
}

/// The wrapped ingress.
pub struct ProbeSource<S = FileSource> {
    inner: S,
    shared: Arc<Mutex<Shared>>,
}

// @spec NC-GYM-CARD-PROOF-071
impl<S: Source> Source for ProbeSource<S> {
    // @spec NC-GYM-CARD-PROOF-090, NC-GYM-CARD-PROOF-436, NC-GYM-CARD-PROOF-437
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let mut shared = lock(&self.shared);
        let placed = shared.begin(Seam::Source, "pull", files::INGRESS);
        let (at, running) = (shared.position, placed.phase == Phase::Source);
        let killed_at = shared.planned_at(KillClass::Source).map(|(p, _)| p);
        let paused_at = shared.options.pause_at.filter(|_| running && !shared.paused);
        // A pull that would cross a planned position ends there; it keeps at least one record.
        let ends = [killed_at, paused_at].into_iter().flatten().filter(|&p| p > at).map(|p| p - at);
        let length = ends.fold(buf.len() as u64, u64::min) as usize;
        let inner = &mut self.inner;
        let (result, mut shared) = perform(&self.shared, shared, || inner.pull(&mut buf[..length]));
        let pulled = result?;
        let records = &buf[..pulled];
        shared.position = at.wrapping_add(pulled as u64);
        if let Stage::Restoring(restore) = &mut shared.stage {
            restore.pulled = records.last().map(|r| r.sequence_id).or(restore.pulled);
        }
        if running {
            if pulled > 0 {
                shared.write_down(|account| account.first(at));
            }
            shared.scan(at, records);
            if shared.options.timed {
                let ns = (shared.clock)();
                shared.observed.timings.push(Timing::Pulled { at, records: pulled as u64, ns });
            }
        }
        shared.die_if_planned(&placed, files::INGRESS, None);
        if pulled > 0 && killed_at == Some(at) {
            shared.die_at(&Placed { ordinal: at, ..placed }, files::INGRESS, None);
        }
        if pulled > 0 && paused_at == Some(at) {
            shared.pause();
        }
        Ok(pulled)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        forward(&self.shared, (Seam::Source, "seek", files::INGRESS), || self.inner.seek(record_index), |shared, _, ()| {
            shared.position = record_index;
            if let Stage::Restoring(restore) = &mut shared.stage {
                restore.sought = Some((record_index, restore.pulled));
            }
        })
    }
    fn len_records(&self) -> Option<u64> {
        forward_value(&self.shared, (Seam::Source, "len_records", files::INGRESS), || self.inner.len_records())
    }
    fn sidecar_offset(&self) -> u64 {
        forward_value(&self.shared, (Seam::Source, "sidecar_offset", files::INGRESS), || self.inner.sidecar_offset())
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        let what = (Seam::Source, "restore_sidecar", files::INGRESS);
        forward(&self.shared, what, || self.inner.restore_sidecar(committed), |shared, _, ()| shared.restored())
    }
}

/// A wrapped sink, egress or DLQ.
pub struct ProbeSink<K = FileSink> {
    inner: K,
    seam: Seam,
    file: &'static str,
    /// Records in the file, known from the restore's `truncate` on.
    held: u64,
    shared: Arc<Mutex<Shared>>,
}

// @spec NC-GYM-CARD-PROOF-071
impl<K: Sink> Sink for ProbeSink<K> {
    // @spec NC-GYM-CARD-PROOF-077, NC-GYM-CARD-PROOF-091
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        let mut shared = lock(&self.shared);
        let placed = shared.begin(self.seam, "push", self.file);
        let class = if self.seam == Seam::Egress { KillClass::Egress } else { KillClass::Dlq };
        let held = self.held;
        let hit = shared.planned_at(class).filter(|(n, _)| (held..held + recs.len() as u64).contains(n));
        if let Some((index, cut)) = hit {
            let (before, rest) = recs.split_at((index - held) as usize);
            if !before.is_empty() {
                self.inner.push(before)?;
            }
            let record = bytemuck::bytes_of(&rest[0]);
            // The grammar gives a sink kill a cut of 0 to 127 bytes, never a drawn one.
            let written = if let Cut::Bytes(n) = cut { n.min(128) } else { 128 };
            // A `Sink` takes whole records, so these bytes go through a handle of the probe's own.
            let path = shared.dir.join(self.file);
            let torn = std::fs::OpenOptions::new().create(true).append(true).open(&path);
            if let Err(e) = torn.and_then(|mut f| f.write_all(&record[..written as usize])) {
                cannot(format!("{}: {e}", path.display()));
            }
            shared.die_at(&Placed { ordinal: index, ..placed }, self.file, Some((index.wrapping_mul(128), 128, written)));
        }
        let inner = &mut self.inner;
        let (result, mut shared) = perform(&self.shared, shared, || inner.push(recs));
        result?;
        self.held += recs.len() as u64;
        if self.seam == Seam::Egress && shared.options.timed {
            let ns = (shared.clock)();
            shared.observed.timings.push(Timing::Pushed { records: self.held, ns });
        }
        shared.die_if_planned(&placed, self.file, None);
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        forward(&self.shared, (self.seam, "sync", self.file), || self.inner.sync(), |_, _, _| {})
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        forward(&self.shared, (self.seam, "truncate", self.file), || self.inner.truncate(record_count), |_, _, ()| {})?;
        self.held = record_count;
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        forward(&self.shared, (self.seam, "len_records", self.file), || self.inner.len_records(), |_, _, _| {})
    }
}

/// The wrapped file system.
pub struct ProbeStorage<St = FsStorage> {
    inner: St,
    shared: Arc<Mutex<Shared>>,
}

/// An open savepoint file, with its path.
pub struct ProbeFile<F = File> {
    /// The file.
    pub inner: F,
    /// Its path.
    pub path: PathBuf,
}

/// The file's name, as the evidence gives it.
fn name(path: &Path) -> String {
    path.file_name().map_or_else(|| "-".to_owned(), |n| n.to_string_lossy().into_owned())
}

// @spec NC-GYM-CARD-PROOF-071
impl<St: Storage> Storage for ProbeStorage<St> {
    type File = ProbeFile<St::File>;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File> {
        let inner = forward(&self.shared, (Seam::Storage, "open", &name(path)), || answered(self.inner.open(path, mode)), |_, _, _| {})??;
        Ok(ProbeFile { inner, path: path.to_path_buf() })
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        forward(&self.shared, (Seam::Storage, "exists", &name(path)), || self.inner.exists(path), |_, _, _| {})
    }
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64> {
        forward(&self.shared, (Seam::Storage, "len", &name(&f.path)), || self.inner.len(&mut f.inner), |_, _, _| {})
    }
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()> {
        forward(&self.shared, (Seam::Storage, "set_len", &name(&f.path)), || self.inner.set_len(&mut f.inner, len), |_, _, ()| {})
    }
    // @spec NC-GYM-CARD-PROOF-076
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        let (call, file) = (if offset == 0 { "header" } else { "write_at" }, name(&f.path));
        let mut shared = lock(&self.shared);
        let placed = shared.begin(Seam::Storage, call, &file);
        let length = buf.len() as u64;
        let cut = shared.options.kill.as_ref().filter(|_| shared.past.is_none() && shared.is_planned(&placed)).map(|(kill, _)| kill.cut);
        let written = match cut {
            Some(Cut::Bytes(n)) => n.min(length),
            Some(Cut::Drawn(d3)) => drawn_cut(d3, call, length).unwrap_or(length),
            Some(Cut::Whole) | None => length,
        };
        let inner = &mut self.inner;
        let (result, mut shared) = perform(&self.shared, shared, || match written {
            0 if length > 0 => Ok(()),
            _ => inner.write_at(&mut f.inner, offset, &buf[..written as usize]),
        });
        result?;
        shared.die_if_planned(&placed, &file, Some((offset, length, written)));
        if let (Stage::Committing(commit), true) = (&mut shared.stage, offset == 0) {
            commit.header = header_of(buf).map(|h| (f.path.clone(), h));
        }
        Ok(())
    }
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        let read = || {
            self.inner.read_at(&mut f.inner, offset, buf)?;
            Ok(if offset == 0 { header_of(buf) } else { None })
        };
        forward(&self.shared, (Seam::Storage, "read_at", &name(&f.path)), read, |shared, _, header| {
            if let (Stage::Restoring(restore), Some(header)) = (&mut shared.stage, header) {
                restore.images.push((f.path.clone(), *header));
            }
        })
        .map(|_| ())
    }
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        forward(&self.shared, (Seam::Storage, "sync_data", &name(&f.path)), || self.inner.sync_data(&mut f.inner), |shared, placed, ()| {
            if placed.call == CLOSING_SYNC {
                shared.closed();
            }
        })
    }
    fn start_writeback(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        forward(&self.shared, (Seam::Storage, "start_writeback", &name(&f.path)), || self.inner.start_writeback(&mut f.inner), |_, _, ()| {})
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        forward(&self.shared, (Seam::Storage, "rename", &name(to)), || self.inner.rename(from, to), |shared, _, ()| {
            if let Stage::Committing(commit) = &mut shared.stage {
                commit.renamed = Some(to.to_path_buf());
            }
        })
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        forward(&self.shared, (Seam::Storage, "sync_dir", "-"), || self.inner.sync_dir(dir), |shared, _, ()| {
            if matches!(&shared.stage, Stage::Committing(commit) if commit.renamed.is_some()) {
                shared.closed();
            }
        })
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        forward(&self.shared, (Seam::Storage, "remove", &name(path)), || answered(self.inner.remove(path)), |_, _, _| {})?
    }
}

/// The wrapped settlement handler.
pub struct ProbeTick<T = Settlement> {
    inner: T,
    shared: Arc<Mutex<Shared>>,
}

// @spec NC-GYM-CARD-PROOF-071
impl<T: TickHandler> TickHandler for ProbeTick<T> {
    // @spec NC-GYM-CARD-PROOF-092
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        let mut shared = lock(&self.shared);
        let placed = shared.begin(Seam::Tick, "on_tick", "-");
        let position = shared.ticks.pop_front();
        let began = if shared.options.timed { (shared.clock)() } else { 0 };
        let inner = &mut self.inner;
        let ((), mut shared) = perform(&self.shared, shared, || inner.on_tick(tick_id, timestamp_ns, state));
        if shared.options.timed {
            let took_ns = (shared.clock)().saturating_sub(began);
            shared.observed.timings.push(Timing::Settled { timestamp_ns, took_ns });
        }
        shared.die_if_planned(&placed, "-", None);
        if let Some((planned, _)) = shared.planned_at(KillClass::Tick) {
            if position == Some(planned) {
                shared.die_at(&Placed { ordinal: planned, ..placed }, "-", None);
            }
        }
    }
}

/// The numbers of the two clocks in Linux's `time.h`.
const CLOCK_MONOTONIC: i32 = 1;
const CLOCK_MONOTONIC_RAW: i32 = 4;

/// `CLOCK_MONOTONIC_RAW` in nanoseconds; used by the probe's timings and by `measure` only (§12.3).
pub fn monotonic_raw_ns() -> u64 {
    clock_ns(CLOCK_MONOTONIC_RAW)
}

/// `CLOCK_MONOTONIC` in nanoseconds, whose rate the kernel adjusts; `measure` sets it beside the raw clock and times
/// nothing with it (§12.3).
pub fn monotonic_adjusted_ns() -> u64 {
    clock_ns(CLOCK_MONOTONIC)
}

/// A clock of `clock_gettime(2)`, by its number, in nanoseconds.
fn clock_ns(clock: i32) -> u64 {
    #[repr(C)]
    struct Timespec {
        seconds: i64,
        nanoseconds: i64,
    }
    extern "C" {
        fn clock_gettime(clock: i32, time: *mut Timespec) -> i32;
    }
    let mut time = Timespec { seconds: 0, nanoseconds: 0 };
    // SAFETY: the pointer is to a live value with the layout of the C `struct timespec` on 64-bit Linux.
    let failed = unsafe { clock_gettime(clock, &mut time) };
    assert_eq!(failed, 0, "Linux has had both clocks since 2.6.28");
    (time.seconds as u64).wrapping_mul(1_000_000_000).wrapping_add(time.nanoseconds as u64)
}
